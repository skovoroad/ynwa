# Tasks

## 1. Forward-biased `pass_to` lead targeting

- [x] 1.1 (Red) Update `pass_to` and set-piece forward-lead expectations in `ynwa-script-tests/tests/stdlib_functions.rs` and `ynwa-script-tests/tests/team_orientation.rs`, and add an incoming-teammate edge-case test verifying that a short pass to a teammate running toward the passer keeps the target strictly between passer and teammate; confirm the new/updated tests fail via `cargo test -p ynwa-script-tests`.
- [x] 1.2 (Green) Implement `PASS_ESTIMATE_V0`, `PASS_LEAD_BIAS`, `MAX_PASS_LEAD_TIME`, `estimate_pass_time`, and two-step lead refinement in `pass_to_with_velocity` in `ynwa-scripts/preambles/stdlib.lua`; verify all `pass_to` and set-piece tests pass via `cargo test -p ynwa-script-tests`.

## 2. Forward-biased `chase_ball` lead targeting

- [x] 2.1 (Red) Update `chase_ball` expectations in `ynwa-script-tests/tests/stdlib_functions.rs` and `ynwa-script-tests/tests/team_orientation.rs`, and add an incoming free-ball edge-case test verifying that a player chasing a ball rolling toward them targets a point in front of or near themselves rather than retreating far behind; confirm the new/updated tests fail via `cargo test -p ynwa-script-tests`.
- [x] 2.2 (Green) Implement `CHASE_LEAD_BIAS`, `MAX_CHASE_LEAD_TIME`, `predict_ball_pos` (constant-deceleration free-ball kinematics capped at `ball_speed / BALL_FRICTION` and linear possessed-ball kinematics), and two-step lead refinement in `chase_ball` in `ynwa-scripts/preambles/stdlib.lua`; verify all script tests pass via `cargo test -p ynwa-script-tests`.

## 3. Integration scenarios and full verification

- [x] 3.1 (Red) Run `cargo test -p ynwa-integration-testing` to identify every scenario affected by the new forward-biased lead points (`chase_ball_carrier_*`, `chase_moving_ball_*`, `chase_moving_ball_intercept_*`, `lead_pass_moving_teammate_*`, `directional_lead_pass_kick_off_*`).
- [x] 3.2 (Green) Update the affected integration scenario expectations and descriptions in `ynwa-integration-testing/scenarios/` to reflect the forward-biased lead contract; confirm all scenarios pass via `cargo test -p ynwa-integration-testing`.
- [x] 3.3 Run the full workspace verification suite (`cargo test`, `cargo clippy --all-targets`, `cargo fmt --check`) and confirm zero failures or warnings.

