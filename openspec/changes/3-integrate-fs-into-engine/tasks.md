# Tasks

## 1. Rename `FsTeamRepository` and Implement `CompiledTeamRepo` (`ynwa-repository`, `ynwa-integration-testing`, `ynwa-football`)

- [ ] 1.1 Rename `FsTeamRepository` to `LuaFixtureTeamRepository` in `ynwa-repository` and update `ynwa-integration-testing` to use `LuaFixtureTeamRepository`; export `DEFAULT_GRID_DIMENSIONS` from `ynwa-football`; verify `cargo test -p ynwa-integration-testing` passes
- [ ] 1.2 Stub `CompiledTeamRepo` implementing `ynwa_core::repository::TeamRepository` in `ynwa-repository/src/compiled_team_repo.rs` with `todo!()`, and write failing parameterized unit tests in `ynwa-repository/src/compiled_team_repo_tests.rs` covering loading all 4 seeded teams by name and UUID prefix, and rejecting a user team whose active version contains uncompilable FootballScript with formatted diagnostics; verify `cargo test -p ynwa-repository` is red
- [ ] 1.3 Implement `CompiledTeamRepo` in `ynwa-repository/src/compiled_team_repo.rs`; verify `cargo test -p ynwa-repository` is green

## 2. Switch `ynwa-football`, `ynwa-simulator`, and `ynwa-player` to SQLite + FootballScript

- [ ] 2.1 Update `ynwa-football` tests (`src/lib.rs`, `src/tests/world_builder_tests.rs`) to use `:memory:` `SqliteTeamStore` + `CompiledTeamRepo` with `DEFAULT_GRID_DIMENSIONS`; verify `cargo test -p ynwa-football` passes
- [ ] 2.2 Update `ynwa-simulator` CLI tests for `--db <path>`, `--list-teams`, required `--team-a`/`--team-b` (removing `--teams` and legacy `"team_a"`/`"team_b"` defaults), and conflict validation; verify `cargo test -p ynwa-simulator` is red
- [ ] 2.3 Implement `ynwa-simulator` CLI and runner changes using `SqliteTeamStore` + `CompiledTeamRepo` (with `ynwa_football::DEFAULT_GRID_DIMENSIONS`), and verify `cargo test -p ynwa-simulator` is green (including a real short match between `arsenal` and `derby`)
- [ ] 2.4 Update `ynwa-player` CLI tests for `--db <path>`, `--list-teams`, required `--team-a`/`--team-b` in `Play`/`Record` modes (removing positional `<teams_path>` and legacy `"team_a"`/`"team_b"` defaults), and conflict validation; verify `cargo test -p ynwa-player` is red
- [ ] 2.5 Implement `ynwa-player` CLI and world-loading changes, moving CLI parsing and `--list-teams` into plain `fn main()` before `macroquad::Window::from_config(...)` so `--list-teams` and CLI errors do not open a GUI window; verify `cargo test -p ynwa-player` is green

## 3. Final Verification

- [ ] 3.1 Run workspace quality checks (`cargo test`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check`) and confirm zero errors or warnings
