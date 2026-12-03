# Design

## Context

See `proposal.md` for motivation. In `ynwa-scripts/preambles/stdlib.lua`, `pass_to(number, reason?)` computes a friction-aware lead point using `teammate_velocity(number)`, `PASS_SPEED = 17.0` m/s, `BALL_FRICTION`, `MAX_LEAD_TIME = 1.5` s, and `PASS_FIELD_MARGIN = 1.0` m. All coordinates and velocities in `core.lua` / `stdlib.lua` are already in Team Orientation (`+Z` ahead, `-Z` behind, `-X` left, `+X` right). `stdlib.lua` already exposes `AVG_PLAYER_SPEED` (from `GAME_DATA.physics.avg_player_speed`), `is_kick_off()`, and `is_goal_kick()`.

## Goals / Non-Goals

**Goals:**
- Provide four directional lead-pass primitives (`pass_ahead_to`, `pass_behind_to`, `pass_left_to`, `pass_right_to`) with uniform signature `(number, reason?)` and zero duplication with `pass_to`.
- Ensure default restart handlers (`default_set_piece_kick` and `default_goalkeeper_with_ball`) lead forward on `kick off` and `goal kick` without altering `corner`, `throw in`, or `Play` behavior.
- Maintain strict Layer 2 encapsulation (internal helper stays `local` inside `stdlib.lua`'s `do ... end` block) and full `Team::A`/`Team::B` symmetry.

**Non-Goals:**
- Receiver-side ball-trajectory interception or explicit pass-target metadata in `ynwa-core` / `context`.
- Changing `pass_to(number, reason?)` behavior or signature.
- Changing individual team `preamble.lua` / `script.lua` files.

## Decisions

### 1. Separate directional functions vs. optional direction parameter on `pass_to`
- **Decision:** Add `pass_ahead_to`, `pass_behind_to`, `pass_left_to`, `pass_right_to` with signature `(number, reason?)`.
- **Rationale:** Every decision-producing function in `stdlib.lua` accepts an optional trailing `reason` string. Adding an optional direction parameter to `pass_to` would conflict with existing `pass_to(number, "custom reason")` calls or break the trailing-`reason` convention. Four named functions match existing `stdlib.lua` naming (`position_{ahead,behind,left,right}`, `is_teammate_{ahead,behind,left,right}`) and map cleanly to the future DSL.
- **Alternatives considered:**
  - `pass_to(number, direction?, reason?)` — rejected due to string-argument ambiguity with `reason`.
  - `pass_to_lead(number, direction, reason?)` — rejected because `stdlib.lua` avoids string-enum direction arguments everywhere else.

### 2. Explicit directional velocity vs. velocity-fallback semantics
- **Decision:** `pass_<dir>_to` always computes the lead offset using `dir * AVG_PLAYER_SPEED` (`ahead`: `(0, +1)`, `behind`: `(0, -1)`, `left`: `(-1, 0)`, `right`: `(+1, 0)`), ignoring `teammate_velocity(number)`.
- **Rationale:** Gives each function a single unambiguous meaning: `pass_to` leads by observed velocity; `pass_<dir>_to` leads in the specified direction regardless of whether the teammate is stationary or currently moving elsewhere.
- **Alternatives considered:** Using `dir * AVG_PLAYER_SPEED` only when `|tm_vel| == 0` — rejected as surprising when called deliberately during `Play`.

### 3. Shared internal helper in `stdlib.lua`
- **Decision:** Extract a `local` helper `pass_to_with_velocity(number, vel, builtin_prefix, reason)` inside `stdlib.lua`'s `do ... end` block. `pass_to` passes `teammate_velocity(number)` and `"pass_to_#"`; each directional function passes `{x = ..., z = ...}` scaled by `AVG_PLAYER_SPEED` and `"pass_<dir>_to_#"`.
- **Rationale:** Guarantees identical `t_est` calculation, `PASS_SPEED`, `PASS_FIELD_MARGIN` clamping, unknown-teammate `error(...)`, and `compose_reason` formatting without leaking any helper into team preamble scope.

### 4. Scoped default set-piece forward lead
- **Decision:** In `default_set_piece_kick(reason?)` and `default_goalkeeper_with_ball(reason?)`, dispatch to `pass_ahead_to(target, reason)` when `is_kick_off() or is_goal_kick()`, and to `pass_to(target, reason)` otherwise.
- **Rationale:** On `kick off` and `goal kick`, teammates start deep and sprint forward into `attack` regions on the first `Play` tick. On `corner` and `throw in`, players are already near the box or already in their `attack` regions, so leading forward would overshoot; keeping `pass_to` avoids regressions while letting teams write custom `i_have_set_piece` handlers if desired. In `Play`, `stage_reason()` is `nil`, so `default_goalkeeper_with_ball` during live play is unaffected.

## Risks / Trade-offs

- [Fixed `AVG_PLAYER_SPEED` (6.79 m/s) over- or under-leads extreme `speed_rate` players] → Accepted; consistent with `chase_ball`, since Lua scripts intentionally do not observe player attributes.
- [Corner and throw-in defaults still kick to stationary position] → Accepted by design; teams needing custom corner/throw-in lead logic can override `i_have_set_piece` using `pass_{ahead,behind,left,right}_to` or `kick_to_region`.

## Test strategy

All tests live in `ynwa-script-tests` (timer-bypassed deterministic harness executing real `core.lua` + `stdlib.lua`):

1. **Directional lead math & velocity-independence (`ynwa-script-tests/tests/stdlib_functions.rs`)** — parameterized across all four directions (`ahead`, `behind`, `left`, `right`):
   - Stationary teammate: asserts exact `target` (`tm_pos + dir * AVG_PLAYER_SPEED * t_est`), `speed == 17.0`, and built-in reason `"pass_<dir>_to_#2"`.
   - Moving teammate (non-zero velocity in an orthogonal/opposite direction): asserts `tm_vel` is ignored and target matches the explicit directional lead.
   - `MAX_LEAD_TIME` cap on long distance (`d` large enough that `d / pass_estimate_speed(d) > 1.5`): asserts offset is capped at `AVG_PLAYER_SPEED * 1.5`.
   - Field-margin clamping near each boundary: asserts target stays within `[PASS_FIELD_MARGIN, width - PASS_FIELD_MARGIN] x [PASS_FIELD_MARGIN, length - PASS_FIELD_MARGIN]`.
   - Custom reason composition: asserts `"tag | pass_<dir>_to_#2"`.
   - Unknown teammate number: asserts Lua `error(...)` is raised.
   - Traces to: `Engine Preamble Layer Boundaries` (`Directional lead-targeted pass actions`), `Reference kick speed selection in stdlib.lua` (`Pass strikes at a constant reference speed`), `Stdlib actions accept a custom reason`, `Standard Library Test Coverage`.

2. **`Team::A` / `Team::B` symmetry (`ynwa-script-tests/tests/team_orientation.rs`)** — parameterized across all four directions:
   - Identical script on symmetric `Team::A` and `Team::B` setups produces exact 180-degree opposite Display Orientation offsets around `(W/2, L/2)`.
   - Traces to: `Engine Preamble Layer Boundaries` (`Team B symmetry for directional lead passes`).

3. **Default set-piece and goalkeeper dispatch (`ynwa-script-tests/tests/stdlib_functions.rs`)**:
   - `default_set_piece_kick` under `Restart("kick off")` and `Restart("goal kick")`: asserts forward-led target and reason `"pass_ahead_to_#<n>"` (with and without custom reason).
   - `default_set_piece_kick` under `Restart("corner")`, `Restart("throw in")`, and `Play`: asserts unchanged `pass_to` target and reason `"pass_to_#<n>"`.
   - `default_goalkeeper_with_ball` under `Restart("goal kick")` and `Restart("kick off")`: asserts forward-led target and reason `"pass_ahead_to_#<n>"` (with and without custom reason).
   - `default_goalkeeper_with_ball` under `Play` (and `Restart("corner")`): asserts unchanged `pass_to` target and reason `"pass_to_#<n>"`.
   - Traces to: `Engine Preamble Layer Boundaries` (`Restart stage dispatches i_have_set_piece with nearest-teammate pass default`, `Goalkeeper set-piece goal kick leads forward`).

4. **Internal helper encapsulation (`ynwa-script-tests/tests/stdlib_functions.rs`)**:
   - Asserts `pass_to_with_velocity == nil` in team preamble scope.
   - Traces to: `Engine Preamble Layer Boundaries` (`Layer 2 stdlib.lua utilities, actions, and make_decision() dispatch`).

5. **Integration scenarios for visual verification (`ynwa-integration-testing/scenarios/`)**:
   - `directional_lead_pass_{ahead,behind,left,right}_team_{a,b}` (8 scenarios, `Play`): the receiver starts stationary (`v = 0`) and sprints in the matching cardinal direction while the passer calls `pass_{ahead,behind,left,right}_to(2)` from **beside** the receiver's running line (12 m lateral offset, 2.67 m ahead along the run direction). With that lateral offset the kick is diagonal and the lead is decisive: the struck ball reaches the lead point exactly when the runner does, while a pass aimed at the receiver's current position would miss the runner by ~5.3 m and never re-enter the 1 m possession radius. Asserts `KickOutcome` and `PossessionChange` to the receiver on the run.
   - `directional_lead_pass_kick_off_team_{a,b}` (2 scenarios, `Setup("kick off") -> Restart("kick off") -> Play`): the taker uses `default_set_piece_kick` while the nearest teammate, starting beside and slightly behind the taker, sprints forward toward their `attack` region on `Play`; the diagonal restart pass only reaches the runner because of the forward lead. Asserts `DecisionAssigned` (`Kick`, `reason = "pass_ahead_to_#..."`), `KickOutcome`, and `PossessionChange` to the teammate on the run.
   - Each scenario persists `<home>/.ynwa/scenarios/<name>.jsonl` for visual inspection via `./tools/replay.sh` and `ynwa-player`.
   - Traces to: `Engine Preamble Layer Boundaries` (`Directional lead-targeted pass actions`, `Team B symmetry for directional lead passes`, `Restart stage dispatches i_have_set_piece with nearest-teammate pass default`) and `Scenario Team Sets as Canonical Visual Review Data`.

