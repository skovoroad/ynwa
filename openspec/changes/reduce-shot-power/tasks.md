# Tasks

## 1. Retune the kick-speed calibration

- [ ] 1.1 Red: update `ynwa-core/src/tests/physics_util_tests.rs` — `test_kick_speed_anchors` to `10 → 10.0`, `50 → 20.0`, `100 → 30.0` m/s, `test_kick_speed_clamps_to_rating_scale` to `0 → 10.0`, `200 → 30.0`, and add an assertion that `MAX_KICK_SPEED == kick_speed(100)`. Verify `cargo test -p ynwa-core --lib physics_util` fails on the updated tests.
- [ ] 1.2 Green: update `kick_speed` (anchors/slopes) and `MAX_KICK_SPEED` (41.667 → 30.0) in `ynwa-core/src/physics_util.rs`, and fix the doc comment. Verify `cargo test -p ynwa-core --lib physics_util` passes.

## 2. Verification

- [ ] 2.1 Run `cargo test --workspace` and re-derive any failing scenario expectations (notably `goal_kick_kick_goal_*` and `stdlib_kick_to_goal`, whose `kick_to_opponent_goal` shots are now capped at 30 m/s). Confirm all scenarios pass.
- [ ] 2.2 Run `cargo clippy --workspace --all-targets` and `cargo fmt --check` and confirm no warnings.

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
- This change builds on the in-flight `recalibrate-speed-and-shot-power` change (which introduces the `kick_speed` function); apply/archive it only after that change has been synced/archived.
