# Tasks

## 1. Migrate Integration Scenarios to `tasks.toml` and Re-enable Integration Tests

- [ ] 1.1 Red: Remove `#[ignore = "pending migrate-integration-scenarios"]` from `ynwa-integration-testing/tests/scenarios.rs::run_all_scenarios` and `ynwa-integration-testing/tests/replay.rs::recorded_scenario_replays_equivalently`. Verify `cargo test -p ynwa-integration-testing --test scenarios --test replay` executes both tests and fails (red) with missing `tasks.toml` errors.
- [ ] 1.2 Green: Convert all 106 scenario trees (384 player directories, 2,688 `*.fs` files) under `ynwa-integration-testing/scenarios/` to `players/<NN>/tasks.toml` (`kind = "code"` with TOML 1.0 literal strings `'''...'''` in canonical `HandlerKind::ALL` order: `i_have_ball`, `ball_is_free`, `team_has_ball`, `opponent_has_ball`, `team_has_set_piece`, `opponent_has_set_piece`, `i_have_set_piece`), and delete all 2,688 obsolete `*.fs` files. Verify `find ynwa-integration-testing/scenarios -name '*.fs'` returns 0 files, `find ynwa-integration-testing/scenarios -name 'tasks.toml' | wc -l` is `384`, and `cargo test -p ynwa-integration-testing` passes all unit tests, all 106 scenarios in `run_all_scenarios`, and `recorded_scenario_replays_equivalently` with 0 ignored tests.

## 2. Update Crate Documentation

- [ ] 2.1 Update crate-level documentation in `ynwa-integration-testing/src/lib.rs` to describe `teams/` as the task-based `players/<NN>/tasks.toml` tree compiled in partial-fixture mode. Verify `cargo doc --no-deps -p ynwa-integration-testing` produces no warnings.

## 3. Workspace Verification

- [ ] 3.1 Run full Rust verification: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo fmt --all -- --check`. Verify zero `*.fs` files remain in the repository (`find . -name '*.fs' -not -path './target/*'`), zero tests remain `#[ignore]`d for scenario migration, and no files outside `ynwa-integration-testing/` and `openspec/` were modified.

