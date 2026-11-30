# Tasks

## 1. End-to-end reproduction (`ynwa-integration-testing`)

- [x] 1.1 Red: add symmetric integration scenarios `ynwa-integration-testing/scenarios/chase_ball_carrier_team_a/` and `chase_ball_carrier_team_b/` (following `chase_moving_ball_intercept_team_a/b` and `lead_pass_moving_teammate_team_a/b`), where a moving ball carrier (`speed_rate = 50`, `tackle_rate = 10`) runs along Z and a perpendicular chaser (`speed_rate = 50`, `tackle_rate = 100`) waits one decision cycle so carrier velocity is active, then calls `chase_ball()` and intercepts (`PossessionChange`) at the friction-free lead point before timeout. Verify `YNWA_SCENARIO=chase_ball_carrier_team_a cargo test -p ynwa-integration-testing --test scenarios` and `YNWA_SCENARIO=chase_ball_carrier_team_b cargo test -p ynwa-integration-testing --test scenarios` both fail before the fix.

## 2. Sync possessed ball velocity in `PhysicsSystem`

- [x] 2.1 Red: update `test_ball_moves_with_player_when_possessed` in `ynwa-core/src/tests/physics_tests.rs` to assert that `ball_state.velocity` equals `player_states[0].velocity` (instead of zero) after `PhysicsSystem::update`. Verify `cargo test -p ynwa-core test_ball_moves_with_player_when_possessed` fails.
- [x] 2.2 Green: in `ynwa-core/src/systems/physics.rs`, assign `ball_state.velocity = game.state.player_states[player_index].velocity` in the possessed-ball branch. Verify `cargo test -p ynwa-core physics` passes.

## 3. Sync ball velocity on possession change in `BallPossessionSystem`

- [x] 3.1 Red: add a unit test in `ynwa-core/src/tests/ball_possession_tests.rs` where a moving player claims a fast-moving free ball and assert that `ball_state.velocity` immediately equals the winning player's velocity after `BallPossessionSystem::update` (before `PhysicsSystem` runs). Verify the new test fails under `cargo test -p ynwa-core ball_possession`.
- [x] 3.2 Green: in `ynwa-core/src/systems/ball_possession.rs`, when `new_possession` is `Some(player_idx)` on a possession change, set `game.state.ball_state.velocity = game.state.player_states[player_idx].velocity`. Verify `cargo test -p ynwa-core ball_possession` passes.

## 4. Skip free-ball friction cap in `chase_ball` for possessed balls

- [x] 4.1 Red: add tests in `ynwa-script-tests/tests/stdlib_functions.rs` for `chase_ball` against (a) a possessed moving ball with slow velocity where `t_stop_half` would otherwise truncate the lead (`possessed_by = Some(...)`, verifying lead uses `min(distance / AVG_PLAYER_SPEED, MAX_LEAD_TIME)` without friction) and (b) a stationary ball carrier (`possessed_by = Some(...)`, `ball_velocity == (0, 0)`, verifying target equals `ball_position()`). Verify `cargo test -p ynwa-script-tests --test stdlib_functions` fails on the possessed moving-ball test.
- [x] 4.2 Green: update `chase_ball` in `ynwa-scripts/preambles/stdlib.lua` to apply `t_stop_half` only when `ball_owner() == nil`. Verify `cargo test -p ynwa-script-tests --test stdlib_functions` passes, including all existing `chase_ball` free-ball lead tests.

## 5. End-to-end & Workspace Verification

- [x] 5.1 Green: run `cargo test -p ynwa-integration-testing` and confirm both `chase_ball_carrier_team_a` and `chase_ball_carrier_team_b` pass scenario assertions and `replay` lockstep checks.
- [x] 5.2 Run `cargo test --workspace`, `cargo clippy --workspace --all-targets`, and `cargo fmt --check` and confirm all tests pass with no warnings.

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
