# Proposal

## Why

`ynwa-integration-testing` currently runs its 108 deterministic match scenarios over hand-written raw Lua directories loaded via `LuaFixtureTeamRepository`. Because real teams are authored exclusively in FootballScript and compiled through `ynwa-fs-compiler`, keeping integration tests on raw Lua risks drift between Lua fixtures and FootballScript codegen, doubles maintenance whenever `stdlib` evolves, and keeps `LuaFixtureTeamRepository` alive solely for tests.

## What Changes

- Add an explicit partial-roster compilation entry point (`assemble_partial_team`) in `ynwa-fs-compiler` supporting `1..=11` players with full FootballScript parsing, semantic analysis, and Lua codegen, while keeping `assemble_team` strictly 11-player for production teams.
- Add an explicit `PartialFixture` loading mode (`FsTeamStorage::new_partial` / `FsCompiledTeamRepository::new_partial`) in `ynwa-repository` that allows `1..=11` players and fills omitted `<HandlerKind>.fs` files with `decision: stop`, while production `FsTeamStorage::new` / `FsCompiledTeamRepository::new` remain strictly 11×7.
- Migrate `ynwa-integration-testing` (`loader.rs` and all scenarios in `ynwa-integration-testing/scenarios/`) from raw Lua (`preamble.lua` / `script.lua`) to FootballScript (`preamble.fs` / `<HandlerKind>.fs`):
  - Rewrite all gameplay scenarios, `decision_targets_{stop,run_region,run_point,kick_point}_team_{a,b}`, and `decision_symmetry_team_{a,b}` (3 players: `Point`, `Region`, `Kick`) to FootballScript.
  - **BREAKING** Remove `decision_targets_run_cell_team_a` and `decision_targets_run_cell_team_b` (raw `target_type = "cell"` is unreachable from FootballScript and already covered by `ynwa-core`/`ynwa-decisions` unit tests).
- **BREAKING** Remove `LuaFixtureTeamRepository` from `ynwa-repository` so every team-loading path in the workspace compiles FootballScript.

## Capabilities

### New Capabilities

### Modified Capabilities
- `football-script`: Extend team assembly with `assemble_partial_team` for `1..=11` player test rosters while keeping `assemble_team` strictly 11-player.
  - Adds scenario: *Assembling a partial test roster compiles 1..=11 players with full validation*.
- `scripting-and-protocols`: Remove `LuaFixtureTeamRepository` and add explicit partial-fixture mode (`FsTeamStorage::new_partial` / `FsCompiledTeamRepository::new_partial`) with default `decision: stop` for omitted handler files.
  - Modifies scenarios under *TeamRepository Contract and Filesystem Team Layout* (replaces raw-Lua fixture repository with explicit partial-fixture FootballScript mode).
- `integration-testing`: Switch scenario `teams/` loading from `LuaFixtureTeamRepository` to `FsCompiledTeamRepository` in partial-fixture mode over FootballScript files.
  - Modifies scenario: *Team loading and tactical number uniqueness validation* (compiles FootballScript scenario teams with `preamble.fs` and `<HandlerKind>.fs`).

## Impact

- Affected crates: `ynwa-fs-compiler`, `ynwa-repository`, `ynwa-integration-testing`.
- Affected assets: `ynwa-integration-testing/scenarios/` (106 migrated scenarios, 2 removed `decision_targets_run_cell_*` scenarios).
- Intended sequence: execute **first**, before `single-cell-tactical-positions`, `simplify-stdlib-actions`, and `remove-decision-target-grid-cell`.
