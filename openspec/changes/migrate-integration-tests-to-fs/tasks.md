# Tasks

## 1. Partial-Roster Assembly in `ynwa-fs-compiler`

- [ ] 1.1 (Red) Add unit tests in `ynwa-fs-compiler` for `assemble_partial_team` covering valid `1`, `2`, `4`, and `11` player rosters, empty roster rejection (`0` players), duplicate player numbers, and out-of-range numbers, while confirming `assemble_team` still requires all 11 players. Confirm tests fail.
- [ ] 1.2 (Green) Implement `assemble_partial_team` in `ynwa-fs-compiler/src/team.rs` and confirm `cargo test -p ynwa-fs-compiler` passes.

## 2. Explicit `PartialFixture` Mode in `ynwa-repository`

- [ ] 2.1 (Red) Add unit tests in `ynwa-repository` for `FsTeamStorage::new_partial` and `FsCompiledTeamRepository` in `PartialFixture` mode (1–4 players, omitted `<HandlerKind>.fs` defaulting to `decision: stop`, optional `preamble.fs`, strict mode still rejecting < 11 players or missing handlers). Confirm tests fail.
- [ ] 2.2 (Green) Add `TeamLoadMode` (`Strict` / `PartialFixture`), `FsTeamStorage::new_partial`, and partial compilation support in `FsCompiledTeamRepository`. Confirm `cargo test -p ynwa-repository` passes.

## 3. Switch `ynwa-integration-testing` Loader and Migrate All Scenarios to FootballScript

- [ ] 3.1 (Red) Update `ynwa-integration-testing/src/tests/loader_tests.rs` and `tests/fixtures/` to expect FootballScript scenario teams compiled via `FsCompiledTeamRepository` in `PartialFixture` mode (including failing fast on FootballScript compile errors). Confirm tests fail.
- [ ] 3.2 (Green) Switch `ynwa-integration-testing/src/loader.rs` from `LuaFixtureTeamRepository` to `FsCompiledTeamRepository` in `PartialFixture` mode. Confirm loader unit tests pass.
- [ ] 3.3 Migrate the 86 straightforward scenarios in `ynwa-integration-testing/scenarios/` from `preamble.lua` / `script.lua` to `preamble.fs` / `<HandlerKind>.fs` (removing old `.lua` files).
- [ ] 3.4 Migrate the 10 raw-Lua gameplay scenarios (`ball_control_lost_empty_sector_*`, `kick_off_kick_*`, `kick_off_after_goal_kick_*`, `lead_pass_moving_teammate_*`, `throw_in_kick_*`), `decision_targets_{stop,run_region,run_point,kick_point}_team_{a,b}`, and `decision_symmetry_team_{a,b}` (3 players: `Point`, `Region`, `Kick`) to FootballScript, updating expected coordinates/timings where needed; delete `decision_targets_run_cell_team_a` and `decision_targets_run_cell_team_b`. Confirm `cargo test -p ynwa-integration-testing` passes all 106 scenarios.

## 4. Remove `LuaFixtureTeamRepository`

- [ ] 4.1 Port any remaining unique coverage from `ynwa-repository/src/player_tests.rs` to `FsTeamStorage` / `FsCompiledTeamRepository` tests, then delete `ynwa-repository/src/lua_fixture_team_repository.rs` and its export from `ynwa-repository/src/lib.rs`.
- [ ] 4.2 Run full workspace checks (`cargo test`, `cargo clippy --all-targets`, `cargo fmt --check`) and confirm zero errors or warnings.

