# Tasks

## 1. Backfill ynwa-core coverage before removing duplicates

- [x] 1.1 Add a `decision_parser.rs` unit test asserting an unknown `target_type` (specifically `"ball"`) is rejected with an `Unknown target_type` error, replacing `ynwa-script-tests`'s `test_run_to_ball_target_type_is_rejected`. Verify: `cargo test -p ynwa-core decision_parser`
- [x] 1.2 Add a `scripted_decision_maker.rs` unit test asserting the full `context` JSON field set (`me`, `teammates`, `opponents`, `ball`, `game`), replacing the direct-`context`-access Lua tests being removed. Verify: `cargo test -p ynwa-core scripted_decision_maker`

## 2. Narrow ynwa-script-tests

- [x] 2.1 Delete `ynwa-script-tests/scenarios/` and confirm no test references it (grep for `scenarios` in `ynwa-script-tests/**/*.rs` returns nothing). Verify: `cargo test -p ynwa-script-tests` still compiles
- [x] 2.2 In `tests/team_orientation.rs`, delete the six Rust-side coordinate orientation tests (`test_team_a_cell_unchanged`, `test_team_b_cell_flipped`, `test_team_a_region_unchanged`, `test_team_b_region_flipped`, `test_team_b_point_flipped`, `test_team_b_stop_unchanged`) and keep the five stdlib-level symmetry tests. Verify: `cargo test -p ynwa-script-tests` passes
- [x] 2.3 In `tests/basic_scripts.rs`, remove the JSON -> `Decision` parsing tests and the context-shape tests; move `test_kick_if_ball_owner` and `test_get_opponent_goal_returns_valid_zone` into `tests/stdlib_functions.rs`; move `test_run_to_ball_target_type_is_rejected` into `ynwa-core` (task 1.1); delete `tests/basic_scripts.rs`. Verify: `cargo test -p ynwa-script-tests` passes
- [x] 2.4 Prune now-unused helpers from `src/lib.rs` (`create_test_game_with_script`, `create_test_game_with_script_and_stage`). Verify: `cargo clippy -p ynwa-script-tests --all-targets` reports no dead-code warnings

## 3. Integration checks

- [x] 3.1 Run `cargo test -p ynwa-core -p ynwa-script-tests` and confirm the affected crates pass
- [x] 3.2 Run `cargo clippy --workspace --all-targets` and `cargo fmt --all -- --check` and confirm they are clean

## Workflow follow-up

- Archive the change after review to apply the spec deltas to `scripting-and-protocols` and `integration-testing`.
