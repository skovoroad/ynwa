# Proposal

## Why

The FootballScript standard library currently exposes 16 `decision:` actions, many of which are monolithic combinations of a target and a primitive action (`run_to_{start,attack,defence}_position`, `kick_to_opponent_goal`, `pass_{ahead,behind,left,right}_to`). Meanwhile, `kick_to_opponent_goal` always aims at the exact center of the goal, creating a balance paradox where high-`shot_accuracy` strikers shoot predictably straight at the goalkeeper. Simplifying `stdlib` into orthogonal globals and actions cuts the action surface nearly in half while unlocking richer, more readable tactics and fixing goal-shot aiming.

## What Changes

- Add 3 read-only built-in globals of type `position` backed by the player's single-cell `[play_positions]` from `tactical.toml`:
  - `basic_position`
  - `attack_position`
  - `defence_position`
- **BREAKING** Remove `run_to_start_position`, `run_to_attack_position`, and `run_to_defence_position` from `stdlib.toml` and `stdlib.lua` (replaced by `decision: run_to basic_position`, `decision: run_to attack_position`, `decision: run_to defence_position`).
- **BREAKING** Replace `kick_to_opponent_goal` with a zero-argument `shoot_to_goal` action at `max_kick_speed`. In `ynwa-core`, shooting at the goal selects a deterministic-RNG aim point across the goal mouth (with post margin) before applying the player's `shot_accuracy` angular deviation, so higher `shot_accuracy` makes shots deadlier rather than more predictable.
- **BREAKING** Remove `pass_ahead_to`, `pass_behind_to`, `pass_left_to`, and `pass_right_to` from `stdlib.toml` and public `stdlib.lua` (replaced by `decision: kick_to position_{ahead,behind,left,right}(pos = p, dist = N)`; internal forward-lead logic remains a `local` helper in `stdlib.lua` for `default_set_piece_kick` and `default_goalkeeper_with_ball`).
- Clamp `kick_to(position)` targets with `PASS_FIELD_MARGIN` (`1.0` m inside touchlines and goal lines) so directional kicks near the sideline stay in play.
- Update `teams/`, `context/user-docs/template/`, `context/user-docs/`, `ynwa-script-tests`, `ynwa-fs-compiler` tests, and `ynwa-integration-testing` scenarios to the new `stdlib` API.

## Capabilities

### New Capabilities

### Modified Capabilities
- `football-script`: Update the builtin `StdlibRegistry` catalog (`ynwa-scripts/stdlib.toml`) to add `basic_position`, `attack_position`, `defence_position`, and `shoot_to_goal`, and remove the 8 retired actions.
  - Modifies scenario: *Builtin registry loads and covers the agreed stdlib catalog*.
- `scripting-and-protocols`: Update `stdlib.lua` public API, clamping rules, and `ynwa-script-tests` coverage for the new globals, `shoot_to_goal`, `kick_to` field margin, and removed actions.
  - Modifies scenarios: *Layer 2 `stdlib.lua` utilities, actions, and `make_decision()` dispatch*, *Unified `kick_to` for `position`, grid `region`, and named zone*, *Reference kick speed selection in `stdlib.lua`*, and *Directional lead-targeted pass actions* (removed).
- `core-simulation`: Add deterministic-RNG aim-point selection across the opponent goal mouth for goal shots before applying `shot_accuracy` angular spread, and allow `Decision::Shoot` on restart.
  - Adds scenario: *Goal shot selects an aim point inside the goal mouth before applying `shot_accuracy` deviation*.
  - Modifies scenario: *Restart stage executes only taker decision and falls back to nearest-teammate pass on non-Kick or error*.

## Impact

- Affected crates: `ynwa-scripts`, `ynwa-fs-compiler`, `ynwa-core`, `ynwa-decisions`, `ynwa-script-tests`, `ynwa-integration-testing`.
- Affected assets: `teams/`, `context/user-docs/`, `context/user-docs/template/`.
- Intended sequence: execute after `single-cell-tactical-positions`.

