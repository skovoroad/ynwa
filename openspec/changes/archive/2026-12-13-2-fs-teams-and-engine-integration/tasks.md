# Tasks

## 1. Rename `FsTeamRepository` and Export Pitch Grid Dimensions (`ynwa-repository`, `ynwa-integration-testing`, `ynwa-football`)

- [x] 1.1 Rename `FsTeamRepository` to `LuaFixtureTeamRepository` (`fs_team_repository.rs` → `lua_fixture_team_repository.rs`), remove the 4 `teams/`-coupled tests from `ynwa-repository/src/player_tests.rs` (keeping `tempfile`-based tests including `nonexistent_team_returns_error`), update `ynwa-integration-testing` to use `LuaFixtureTeamRepository`, and export `DEFAULT_GRID_DIMENSIONS` from `ynwa-football`; verify `cargo test -p ynwa-integration-testing` passes

## 2. Implement `FsTeamStorage` and `FsCompiledTeamRepository` (`ynwa-repository`)

- [x] 2.1 Add `ynwa-fs-compiler` dependency to `ynwa-repository/Cargo.toml`, stub `FsTeamStorage` (`list_teams`, `load_team`, `save_team`) and types (`FsTeamEntry`, `FsTeamData`, `FsPlayerData`) in `ynwa-repository/src/fs_team_storage.rs` with `todo!()`, and write failing parameterized unit tests in `ynwa-repository/src/fs_team_storage_tests.rs` covering `list_teams` ordering and `display_name`, save/load round-trip (including uncompilable FootballScript drafts), static attribute validation (`10..=100`, non-empty name), `team_id` path validation, missing `preamble.fs` / `<handler>.fs`, and invalid player count/numbers; verify `cargo test -p ynwa-repository` is red
- [x] 2.2 Implement `FsTeamStorage` (`list_teams`, `load_team`, `save_team` reusing shared TOML DTOs for `meta.toml`/`static.toml`/`tactical.toml`) in `ynwa-repository/src/fs_team_storage.rs`; verify `cargo test -p ynwa-repository` is green
- [x] 2.3 Stub `FsCompiledTeamRepository` (`ynwa-repository/src/fs_compiled_team_repository.rs`) wrapping `FsTeamStorage` and `AnalysisConfig` with `todo!()`, and write failing parameterized unit tests in `ynwa-repository/src/fs_compiled_team_repository_tests.rs` covering valid synthetic 11×7 compilation and formatted `TeamDiagnostic` error reporting on uncompilable FootballScript drafts; verify `cargo test -p ynwa-repository` is red
- [x] 2.4 Implement `FsCompiledTeamRepository` in `ynwa-repository/src/fs_compiled_team_repository.rs`; verify `cargo test -p ynwa-repository` is green

## 3. Migrate `teams/` to FootballScript and Switch Engine/CLI (`teams/`, `ynwa-football`, `ynwa-simulator`, `ynwa-player`)

- [x] 3.1 Add a failing parameterized test in `ynwa-repository/src/fs_compiled_team_repository_tests.rs` asserting that `arsenal`, `bournemouth`, `coventry`, and `derby` load and compile cleanly from `teams/`; verify the test is red
- [x] 3.2 Translate `teams/{arsenal,bournemouth,coventry,derby}/` from Lua (`preamble.lua`, `players/<NN>/script.lua`) to FootballScript (`preamble.fs`, `players/<NN>/<7 HandlerKind>.fs`) based on `teams/` and `context/football-script/examples/*.dsl`; verify `cargo test -p ynwa-repository` is green
- [x] 3.3 Switch `ynwa-football` tests (`src/lib.rs`, `src/tests/world_builder_tests.rs`), `ynwa-simulator`, and `ynwa-player` from `FsTeamRepository` to `FsCompiledTeamRepository::new(FsTeamStorage::new(...), config)` using `ynwa_football::DEFAULT_GRID_DIMENSIONS`; verify `cargo test` passes and run a short live headless match (`ynwa-simulator --team-a arsenal --team-b derby --duration 5`)

## 4. Final Verification

- [x] 4.1 Run workspace quality checks (`cargo test`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check`) and confirm zero errors or warnings
