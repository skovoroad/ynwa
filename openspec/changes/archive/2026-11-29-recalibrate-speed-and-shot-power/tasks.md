# Tasks

## 1. Calibration functions in `ynwa-core`

- [x] 1.1 Red: add failing tests in `physics_util_tests.rs` for `player_speed` anchors (`10 → 3.333`, `100 → 11.111`, linear midpoint `50 → 6.79` m/s) and clamping below `10`/above `100`; Green: implement `player_speed(speed_rate)` (linear) and the `MAX`/`AVG` speed constants in `physics_util.rs`. Verify `cargo test -p ynwa-core` passes.
- [x] 1.2 Red: add failing tests in `physics_util_tests.rs` for `kick_speed` anchors (`10 → 12.5`, `50 → 27.778`, `100 → 41.667` m/s) and clamping, plus `kick_speed_spread` (`100 → 0.05`, `10 → 0.25`, midpoint `55 → 0.15`); Green: implement `kick_speed(shot_power)`, `kick_speed_spread(shot_accuracy)`, and `MAX_KICK_SPEED` in `physics_util.rs`. Verify `cargo test -p ynwa-core` passes.

## 2. Run velocity (`ynwa-core`)

- [x] 2.1 Red: add a failing `movement_tests.rs` test asserting `calculate_velocity` magnitude equals `player_speed(speed_rate)` (`speed_rate = 50 → 6.79` m/s); Green: replace `(speed_rate as f32 / 100.0) * MAX_SPEED_METERS_PER_SECOND` in `movement.rs` with `player_speed(speed_rate)`. Verify `cargo test -p ynwa-core` passes.

## 3. Kick power carried in the decision (`ynwa-core`)

- [x] 3.1 Change `Decision::Kick(Point3D)` to `Decision::Kick { target: Point3D, speed: f32 }` in `game.rs`, and update every `match`/construction site (`action.rs`, `systems/decision/mod.rs`, `replay.rs`, `decision_parser.rs`, and their tests) so the workspace compiles. Verify `cargo build --workspace` succeeds.
- [x] 3.2 Red: add failing `decision_parser` tests for `{action="kick", target={x,z}, speed=17.0}` → `Kick { target, speed }`, and for missing / non-finite / non-positive `speed` → error; Green: parse and validate the kick `speed` in `decision_parser.rs`. Verify `cargo test -p ynwa-core` passes.
- [x] 3.3 Red: add failing `action_tests.rs` tests that a kick caps `decision.speed` to `kick_speed(shot_power)` and applies a downward-only `kick_speed_spread(shot_accuracy)` (within `[95%, 100%]` at accuracy `100`, `[75%, 100%]` at accuracy `10`, exact at `temperature = 0.0`), while `shot_accuracy` deviation is unchanged; Green: make `ActionSystem` use `min(decision.speed, kick_speed(shot_power))`, a downward-only `randomize` (new `RngManager::randomize_below` or inline `capped * (1.0 - temperature * next() * spread)`), and `max_kick_deviation(shot_accuracy)`. Verify `cargo test -p ynwa-core` passes.

## 4. Possession cooldown (`ynwa-core`)

- [x] 4.1 Red: add a failing `ball_possession_tests.rs` test that possession is allowed after `0.2 s` (not `1.0 s`) and that a two-player contest does not bounce; Green: change `POSSESSION_COOLDOWN` from `1.0` to `0.2` in `ball_possession.rs` and fix the cooldown comment. Verify `cargo test -p ynwa-core` passes.

## 5. `GAME_DATA` schema (`scripted_decision_maker.rs`)

- [x] 5.1 Red: add failing `scripted_decision_maker` tests asserting `GAME_DATA.physics` contains `max_kick_speed`, `max_player_speed`, `avg_player_speed`, and `ball_friction` matching the core constants, and no player stat is exposed; Green: update `build_config` to emit the new `physics` fields. Verify `cargo test -p ynwa-core` passes.

## 6. Kick actions in `stdlib.lua`

- [x] 6.1 Red: add failing `ynwa-script-tests` tests for `pass_to` returning `speed = 17.0` and `kick_to_position(pos, speed, reason)` producing `{action="kick", target, speed, reason}`; Green: add `local PASS_SPEED = 17.0`, change `kick_to_position(pos, speed, reason?)`, and lead the `pass_to` target with `t_est = min(distance / PASS_ESTIMATE_SPEED(distance), MAX_LEAD_TIME)`. Verify `cargo test -p ynwa-script-tests` passes.
- [x] 6.2 Red: add a failing `ynwa-script-tests` test for `kick_to_opponent_goal` returning `speed = GAME_DATA.physics.max_kick_speed`; Green: delegate `kick_to_opponent_goal` to `kick_to_position(goal_center, GAME_DATA.physics.max_kick_speed, ...)`. Verify `cargo test -p ynwa-script-tests` passes.

## 7. Fixtures and integration scenarios

- [x] 7.1 Update `ynwa-integration-testing/scenarios/pass_{intercepted,received}_{team_a,team_b}` player scripts from `kick_to_position(teammate_position(2), "pass_to_#2")` to `pass_to(2)`. Verify the scenarios pass.
- [x] 7.2 Update `ynwa-script-tests/scenarios/goal_kick_{teamA,teamB}_{left,right}` scripts to pass an explicit speed to `kick_to_position`. Verify `cargo test -p ynwa-script-tests` passes.
- [x] 7.3 Re-derive and update the `pass_received_*` `scenario.toml` reception-timing expectations under `PASS_SPEED = 17` and `POSSESSION_COOLDOWN = 0.2`. Verify the `pass_received_*` scenarios pass.
- [x] 7.4 Update `kick_off_*`/`throw_in_*` restart scripts from `kick_to_opponent_goal()` to a moderate kick into play (`kick_to_position({x=34, z=70}, 12.0)`), and re-derive `kick_off_after_goal_placement_*` final positions. Verify the scenarios pass.
- [x] 7.5 Add an explicit `speed = 17.0` to the raw-kick scenarios (`corner_kick_*`, `decision_targets_kick_point_*`, `decision_symmetry_*`) and set the `ynwa-football` replay/lockstep `DecisionMaker` reference speed to `20.0`. Verify `cargo test -p ynwa-integration-testing` and `cargo test -p ynwa-football` pass.
- [x] 7.6 Update the ball-contest serialization test expectation from `15` to `65` possession changes (the `0.2 s` cooldown cadence). Verify `cargo test -p ynwa-football` passes.

## 8. Ball friction retune and expectation re-derivation

- [x] 8.1 Change `BALL_FRICTION_DECELERATION` from `2.0` to `3.5 m/s²` in `physics_util.rs`. Verify `cargo test -p ynwa-core` reflects the new value.
- [x] 8.2 Re-derive expectations under friction `3.5`: `physics_tests.rs`/`replay_tests.rs` friction values, `chase_ball`/`pass_to` lead targets in `ynwa-script-tests`, and integration-scenario ball velocities/restart positions for the line-crossing scenarios. Verify `cargo test --workspace` passes.

## 9. Workspace verification

- [x] 9.1 Run `cargo test --workspace`, `cargo clippy --workspace`, and `cargo fmt --check` and confirm all pass with no warnings.
