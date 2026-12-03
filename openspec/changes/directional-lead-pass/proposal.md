# Proposal

## Why

`pass_to(number, reason?)` computes its lead point from the receiver's current velocity (`tm_vel`). On set pieces (and whenever a teammate is momentarily stationary), every non-taker has `tm_vel = (0, 0)`, so `pass_to` kicks to the spot where the teammate was standing right before `Play` starts and they sprint toward their attack region. Adding explicit directional lead-pass helpers gives scripts direct control over leading a teammate in a chosen direction and lets default kick-off and goal-kick handlers lead teammates forward instead of passing behind them.

## What Changes

- Add four directional lead-pass actions to `ynwa-scripts/preambles/stdlib.lua`:
  - `pass_ahead_to(number, reason?)`
  - `pass_behind_to(number, reason?)`
  - `pass_left_to(number, reason?)`
  - `pass_right_to(number, reason?)`
  Each computes an explicit lead target in team orientation using `AVG_PLAYER_SPEED` along its cardinal direction (ignoring the teammate's current velocity), reuses the same flight-time estimate (`PASS_SPEED = 17.0` m/s, `BALL_FRICTION`, `MAX_LEAD_TIME`), field-margin clamping (`PASS_FIELD_MARGIN`), unknown-number error handling, and `compose_reason` convention (`"pass_<dir>_to_#" .. number`).
- Keep `pass_to(number, reason?)` unchanged (velocity-based lead).
- Update `default_set_piece_kick(reason?)` and `default_goalkeeper_with_ball(reason?)` to use `pass_ahead_to` when `is_kick_off() or is_goal_kick()` is true, and keep `pass_to` for all other restarts (`corner`, `throw in`) and regular `Play`.
- Add co-located unit tests and `Team::A`/`Team::B` symmetry tests in `ynwa-script-tests`.
- Add paired `Team::A`/`Team::B` integration scenarios in `ynwa-integration-testing/scenarios/` for visual verification of all four directional passes (`ahead`, `behind`, `left`, `right`) and default `kick off` forward-lead passing.
- Update `context/user-docs/scripting_player.md` to document the four new public `stdlib.lua` actions.

## Capabilities

### New Capabilities
<!-- None -->

### Modified Capabilities
- `scripting-and-protocols`:
  - Modifies `Engine Preamble Layer Boundaries (Layers 1 and 2)` (adds `pass_ahead_to`, `pass_behind_to`, `pass_left_to`, `pass_right_to` to the Layer 2 public action catalog; updates `default_set_piece_kick` and `default_goalkeeper_with_ball` behavior for `kick off` / `goal kick`; adds scenarios `Directional lead-targeted pass actions`, `Team B symmetry for directional lead passes`, and updates `Restart stage dispatches i_have_set_piece with nearest-teammate pass default` plus `Goalkeeper set-piece goal kick leads forward`).
  - Modifies `Reference kick speed selection in stdlib.lua` (includes `pass_ahead_to`, `pass_behind_to`, `pass_left_to`, `pass_right_to` alongside `pass_to` and `kick_to_region` at `PASS_SPEED = 17.0` m/s; updates scenario `Pass strikes at a constant reference speed`).

## Impact

- `ynwa-scripts/preambles/stdlib.lua` (internal shared pass helper, 4 new public functions, updated `default_set_piece_kick` and `default_goalkeeper_with_ball`)
- `ynwa-script-tests/tests/stdlib_functions.rs` and `ynwa-script-tests/tests/team_orientation.rs`
- `ynwa-integration-testing/scenarios/directional_lead_pass_{ahead,behind,left,right,kick_off}_team_{a,b}/`
- `context/user-docs/scripting_player.md`
- No changes to `ynwa-core`, `ynwa-football`, `ynwa-decisions`, JSON wire contracts, or existing team scripts.

