# Proposal

## Why

The current single-step lead-target heuristics in `ynwa-scripts/preambles/stdlib.lua` (`pass_to` and `chase_ball`) systematically undershoot moving targets: passes arrive behind running teammates because `ActionSystem` applies downward-only speed spread (`randomize_below`) and lead time is estimated from the receiver's initial distance rather than the intercept point, while `chase_ball` sends players to a point the moving ball or ball carrier has already passed (and can even send receivers backward on incoming passes). Biasing the approximate lead heuristics forward—so passes land ahead of running teammates and chasers arrive ahead of the ball—keeps the math simple and intuitive while producing much more natural football behavior.

## What Changes

- Update `pass_to_with_velocity` in `ynwa-scripts/preambles/stdlib.lua` (used by `pass_to` and the internal set-piece forward-lead helper) to compute a two-step refined lead time using an effective pass speed below `PASS_SPEED` (accounting for downward `shot_accuracy` speed spread), a forward lead bias factor (`> 1.0`), and an increased `MAX_PASS_LEAD_TIME` cap, while still kicking at `PASS_SPEED = 17.0` m/s and clamping to `PASS_FIELD_MARGIN = 1.0` m.
- Update `chase_ball` in `ynwa-scripts/preambles/stdlib.lua` to predict free-ball positions with constant-deceleration kinematics (`v * t - 0.5 * a * t^2`, capped at the full stopping time `v / a`), refine `t_est` in a second step against the first-estimate target, and apply a forward lead bias factor (`> 1.0`) with an increased `MAX_CHASE_LEAD_TIME` cap.
- Update affected script tests in `ynwa-script-tests` and integration scenarios in `ynwa-integration-testing` to match the new forward-biased lead behavior and add edge-case coverage (incoming ball/teammate, perpendicular interception, forward-biased pass arrival).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `scripting-and-protocols`: Modifies the `Engine Preamble Layer Boundaries (Layers 1 and 2)` requirement's lead-targeting scenarios:
  - Modifies scenario `Lead-targeted chase_ball` to specify two-step refined, forward-biased lead targeting with constant-deceleration free-ball prediction (capped at stopping time `ball_speed / BALL_FRICTION`) and constant-velocity possessed-ball prediction.
  - Modifies scenario `Lead-targeted pass_to` to specify two-step refined, forward-biased velocity lead targeting using a friction-aware effective speed estimate below `PASS_SPEED` while keeping the emitted kick speed at `PASS_SPEED = 17.0` m/s and `PASS_FIELD_MARGIN = 1.0` m.

## Impact

- `ynwa-scripts/preambles/stdlib.lua`: lead-targeting constants and helpers (`pass_estimate_speed`, `pass_to_with_velocity`, `chase_ball`).
- `ynwa-script-tests/tests/stdlib_functions.rs` and `ynwa-script-tests/tests/team_orientation.rs`: updated expected target coordinates and new edge-case tests.
- `ynwa-integration-testing/scenarios/`: scenarios relying on exact `chase_ball` / `pass_to` / `pass_ahead_to_internal` lead points (`chase_ball_carrier_*`, `chase_moving_ball_*`, `chase_moving_ball_intercept_*`, `lead_pass_moving_teammate_*`, `directional_lead_pass_kick_off_*`).
- No engine (`ynwa-core`, `ynwa-football`), protocol (`core.lua`), compiler (`ynwa-fs-compiler`), or frontend (`ynwa-app`) changes required.

