# Design

## Context

With `scripted-setup-decisions` in place, `DecisionSystem` and `stdlib.lua` can execute `team_has_set_piece` / `opponent_has_set_piece` handlers during `GameStage::Setup(_)`. This change migrates `"throw in"` from fixed `tactical.toml` keys to those scripted handlers. See `proposal.md` for motivation.

## Goals / Non-Goals

**Goals:**
- Reduce mandatory `SET_PIECE_KEYS` from 16 to 8 fixed keys (`kick off`, `goal kick`, `corner`).
- Clamp `Touchline` `restart_position` to `[0, W] x [0, L]` so field-clamped `run_to_position(ball_position())` always reaches the ball.
- Delegate `"throw in"` initial positioning in `FootballGameManager` to `DecisionSystem` and update all existing teams and test scenarios so every team sends its closest player to the ball.

**Non-Goals:**
- Engine-enforced extra setup pass when a script sends no taker (handled by `floating-set-piece-taker-fallback`).
- Engine-enforced geometric defensive push-out `R_min` (handled by `set-piece-defensive-clearance`).
- `Decision::Kick` rejection in `Setup(_)` (handled by `reject-setup-kick-decisions`).

## Decisions

### 1. Clamp `Touchline` `restart_position` onto `[0, W] x [0, L]`

In `FootballGameManager::handle_event` for `FootballEvent::Touchline(pos, last)`, clamp `x` to `[0.0, W]` and `z` to `[0.0, L]` (`y = 0.0`).

Rationale: `check_touchline` triggers only when `x + 0.11 < 0.0` or `x - 0.11 > W`, so a ball placed on `x = 0.0` or `x = W` is legally in play upon `Setup -> Play`, and a taker calling `run_to_position(ball_position())` (which clamps to `[0, W] x [0, L]`) arrives within `0.5` m of the ball.

### 2. Request scripted decisions for `"throw in"` in `FootballGameManager`

In `FootballGameManager`, treat `"throw in"` as a floating set piece: instead of resolving a `tactical.toml` key, transition every player currently in `DecisionState::Idle` to `DecisionState::Requested` so `DecisionSystem` invokes their Lua script once (transitioning `Requested -> Pending(d)`).

### 3. Guarantee a taker in existing team preambles and `throw_in_*` scenarios

In `teams/*/preamble.lua`, `context/user-docs/template/preamble.lua`, and `ynwa-integration-testing/scenarios/throw_in_*/teams/*/preamble.lua`, define `team_has_set_piece` so the closest teammate (`count_teammates_around(ball_position(), distance(my_position(), ball_position())) == 0`) runs to `run_to_position(ball_position())` while others move to attack/defence positions; define `opponent_has_set_piece` to move outfield players to defence positions (`run_to_defence_position`). `goalkeeper_play` keeps the keeper off the ball (`team_has_set_piece` -> `run_to_defence_position`, `opponent_has_set_piece` -> `default_goalkeeper_cover_position`).

Rationale: ensures every existing team and all 25 `throw_in*` integration scenarios place a taker on the ball cleanly without needing the engine fallback pass yet.

## Risks / Trade-offs

- [Breaking `tactical.toml` schema change] Removing the 8 `"throw in ..."` keys requires updating `teams/`, `context/user-docs/template/`, `ynwa-script-tests/scenarios/`, and `ynwa-integration-testing/scenarios/` in one pass. → No backward compatibility shims per project convention; verified by `cargo test --workspace`.

## Migration Plan

Update all `tactical.toml` and `preamble.lua` files across `teams/`, `context/user-docs/template/`, `ynwa-script-tests/scenarios/`, and `ynwa-integration-testing/scenarios/` as part of this change.

## Test strategy

| Test | Boundary / edge case | Traces to |
|---|---|---|
| `ynwa-football` startup validation tests (`lib.rs`) | accepts 8 fixed `SET_PIECE_KEYS` (4 `own` with `on_ball`, 4 `opp` without `on_ball`), does not require `"throw in ..."` keys | `football-rules` / `Exact catalog of 8 mandatory fixed set-piece keys` |
| `ynwa-football` (`game_manager_tests.rs`) | `Touchline` event clamps `restart_position` to `[0, W] x [0, L]` (both `x < 0` and `x > W` boundaries) | `football-rules` / `Restart parameters for Goal, Touchline, Goal Kick, and Corner` |
| `ynwa-football` (`journal_integration_tests.rs`) | `RestartSet` records the clamped `restart_position` (out-of-bounds `x < 0` clamps to `0.0`) in `touchline_records_reset_restart_and_stage` | `football-rules` / `Restart parameters for Goal, Touchline, Goal Kick, and Corner` |
| `ynwa-football` (`game_manager_tests.rs`) | `Setup("throw in")` leaves initial `current_decision == None` so `DecisionSystem` runs scripts, and transitions to `Play` once all players reach `is_ready == true` | `football-rules` / `Floating set piece delegates initial positioning to DecisionSystem` |
| `ynwa-integration-testing` (`throw_in_*` scenarios) | all 25 `throw_in*` scenarios (awarded, placement, kick) pass end-to-end with scripted `team_has_set_piece` / `opponent_has_set_piece` and no `"throw in ..."` keys in `tactical.toml` | `football-rules` / `Floating set piece delegates initial positioning to DecisionSystem` |

