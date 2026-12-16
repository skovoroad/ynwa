# Design

## Context

After `single-cell-tactical-positions`, every player has three single-cell play positions (`basic`, `attack`, `defence`) in `tactical.toml`. Currently `stdlib.toml` and `stdlib.lua` expose 16 `decision:` actions including three dedicated tactical-run actions (`run_to_{start,attack,defence}_position`), four cardinal pass actions (`pass_{ahead,behind,left,right}_to`), and `kick_to_opponent_goal` (which hardcodes the exact center of the goal as a Lua kick target). See `proposal.md` for motivation.

## Goals / Non-Goals

**Goals:**
- Reduce the FootballScript `actions` catalog from 16 to 9 orthogonal actions (`stop`, `chase_ball`, `run_to`, `kick_to`, `pass_to`, `shoot_to_goal`, plus the 3 default helpers).
- Expose `basic_position`, `attack_position`, and `defence_position` as `position` globals usable in `run_to`, `distance`, `position_*`, `count_*_around`, and `in`.
- Introduce `Decision::Shoot` so `shoot_to_goal` selects a deterministic-RNG aim point inside the opponent goal mouth before applying `shot_accuracy` spread, resolving the high-accuracy-predictability paradox without exposing goal-corner sniping to scripts.
- Clamp `kick_to(position)` with `PASS_FIELD_MARGIN = 1.0` m so directional passes composed via `kick_to position_{ahead,behind,left,right}(...)` stay inside the touchlines.

**Non-Goals:**
- Exposing `opponent_goal` or `own_goal` as FootballScript globals (not needed once `shoot_to_goal` is 0-arg, and avoids `distance` / `position_*` ambiguity on goal areas).
- Adding goalkeeper-aware shot placement (uniform deterministic-RNG sampling across the goal mouth is simple, balanced, and easy to tune later if desired).

## Decisions

### 1. Dedicated `Decision::Shoot` variant in `ynwa-core`
- **Decision:** Add `Decision::Shoot` to `ynwa-core::game::Decision` and `{ action = "shoot", reason? }` to `LuaDecision` in `ynwa-decisions`.
- **Rationale:**
  - `Decision::Shoot` is orientation-invariant for `Team::B` (like `Decision::Stop`), because `ActionSystem` resolves the opponent goal directly from `player_def.team` in Display Orientation (`goal_b` for `Team::A`, `goal_a` for `Team::B`).
  - Keeping goal-mouth aim sampling inside `ActionSystem` uses the match's deterministic `RngManager` (guaranteeing deterministic replay and `temperature == 0.0` reproducibility) without leaking RNG into Lua scripts.
  - Replay records `JournalEvent::KickOutcome { ball_velocity, ... }`, so replay remains unaffected by how `Decision::Shoot` samples its aim point.
- **Setup/Restart gating in `DecisionSystem`:**
  - `Setup(_)`: still rejects `Decision::Shoot` (allowlist remains `Run | Stop`).
  - `Restart(_)`: allows `Decision::Kick | Decision::Shoot` (so a taker could theoretically shoot on a restart).
- **Aim-point formula in `ActionSystem`:**
  - `GOAL_POST_MARGIN = 0.5` m inside each goal post (for a 7.32 m goal, aim span is `±3.16` m around center).
  - `half_span = ((goal.max_x - goal.min_x) / 2.0 - GOAL_POST_MARGIN).max(0.0)`.
  - `aim_x = center_x + rng.randomize_range(half_span)`, `aim_z = (goal.min_z + goal.max_z) / 2.0`.
  - At `temperature == 0.0`, `randomize_range` returns `0.0`, so `aim_x == center_x` deterministically.
  - Then launch with `kick_speed(shot_power)`, `kick_speed_spread(shot_accuracy)`, and `max_kick_deviation(shot_accuracy)` — sharing the exact same launch helper as `Decision::Kick`.

### 2. Tactical position globals (`basic_position`, `attack_position`, `defence_position`)
- **Decision:** Add 3 `position` globals in `ynwa-scripts/stdlib.toml` backed by `basic_position()`, `attack_position()`, `defence_position()` in `stdlib.lua`, each reading `my_tactical_positions()[key]` (already `{x, y, z}` in Team Orientation after `single-cell-tactical-positions`) and returning it directly (or raising a descriptive Lua `error(...)` if missing). Remove the retired `run_to_{start,attack,defence}_position` actions together with their internal `local run_to_tactical_position` helper, and update `default_goalkeeper_cover_position` to use `defence_position().z` (falling back to `stop("no_defence_position")` if `"defence"` is absent rather than the retired `run_to_defence_position`).
- **Rationale:** Because `single-cell-tactical-positions` exposes `context.me.tactical_positions` as point values `{x, y, z}` directly, `basic_position` / `attack_position` / `defence_position` require zero midpoint math and compose cleanly with `run_to`, `distance`, `position_*`, `count_*_around`, and `in`.

### 3. Retiring `pass_{ahead,behind,left,right}_to` and updating `kick_to(position)` clamping
- **Decision:** Remove `pass_{ahead,behind,left,right}_to` from `stdlib.toml` and public `stdlib.lua`. Keep a `local function pass_ahead_to_internal(player, reason)` inside `stdlib.lua`'s private `do ... end` block for `default_set_piece_kick` and `default_goalkeeper_with_ball`. Change `kick_to(position)` clamping margin from `0.0` to `PASS_FIELD_MARGIN = 1.0` m.
- **Rationale:** Preserves existing kick-off and goal-kick restart defaults while eliminating 4 redundant public actions and protecting `kick_to position_left/right(...)` passes near the touchline from immediately rolling out of bounds.

## Risks / Trade-offs

- **Risk:** Removing 8 public actions touches `teams/*`, `context/user-docs/template/`, `ynwa-script-tests`, and `ynwa-integration-testing` scenarios.
  - **Mitigation:** `ynwa-fs-compiler` catches every stale action name across all FootballScript teams and integration scenarios at compile time.
- **Risk:** Adding `Decision::Shoot` changes `Decision` serialization in `ynwa-core` (`DecisionAssigned`).
  - **Mitigation:** Project rule 11 requires no backward compatibility with old replay files; update codec/journal unit tests alongside `Decision::Shoot`.

## Test Strategy

| Test | Location | Traces to |
|---|---|---|
| `StdlibRegistry::builtin()` contains `basic_position`, `attack_position`, `defence_position`, `shoot_to_goal` and omits all 8 retired actions | `ynwa-fs-compiler` registry tests | `football-script` / *Builtin registry loads and covers the simplified stdlib catalog* |
| `LuaDecision` parses `{action="shoot", reason?}` into `Decision::Shoot` | `ynwa-decisions` unit tests | `scripting-and-protocols` / *Valid Lua decision variants* |
| `ActionSystem` `Decision::Shoot` at `temperature = 0.0` aims at exact opponent goal center for both `Team::A` (`goal_b`) and `Team::B` (`goal_a`); at `temperature = 1.0` varies aim point across `[min_x + GOAL_POST_MARGIN, max_x - GOAL_POST_MARGIN]` before `shot_accuracy` deviation; no-op when not ball owner | `ynwa-core/src/tests/action_tests.rs` | `core-simulation` / *Goal shot selects an aim point inside the goal mouth before applying `shot_accuracy` deviation* |
| `DecisionSystem` rejects `Decision::Shoot` in `Setup(_)` (Stop fallback) and accepts `Decision::Shoot` in `Restart(_)` and `Play` without flipping `Team::B` | `ynwa-core/src/tests/decision_system_tests.rs` | `core-simulation` / *Decision System Arrival Check and Setup Guard* |
| `stdlib.lua` contract tests: `basic_position()`, `attack_position()`, `defence_position()` return `{x, y, z}` from `my_tactical_positions()` (and error if missing); `shoot_to_goal(reason?)` returns `Decision::Shoot`; `kick_to(position)` clamps with `1.0` m margin; all 8 retired actions evaluate to `nil`; `default_goalkeeper_with_ball` falls back to `Decision::Shoot`; `StdlibRegistry::builtin()` sync test passes | `ynwa-script-tests/tests/stdlib_functions.rs` | `scripting-and-protocols` / *Layer 2 `stdlib.lua` utilities, actions, and `make_decision()` dispatch*, *Unified `kick_to`*, *Declarative stdlib registry stays in sync with Lua preambles* |
| Full workspace test suite including all FootballScript teams (`teams/*`, `template/`) and `ynwa-integration-testing` scenarios | Workspace CI | All modified scenarios |

