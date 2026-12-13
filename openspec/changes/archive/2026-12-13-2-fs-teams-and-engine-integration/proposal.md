# Proposal

## Why

With `1-fs-team-assembly` completed, `ynwa-fs-compiler` can compile a full 11×7 FootballScript team into runnable Lua, while `teams/` (`arsenal`, `bournemouth`, `coventry`, `derby`) still contains hand-written Lua scripts and `ynwa-simulator`, `ynwa-player`, and `ynwa-football` tests load them via `FsTeamRepository`. Translating `teams/` directly to FootballScript (`preamble.fs` + 7 named `<handler>.fs` files per player) and separating FootballScript filesystem persistence (`FsTeamStorage`: list, load, save) from compilation (`FsCompiledTeamRepository`) lets developers edit FootballScript tactics in their IDE, immediately run matches and tournaments with `ynwa-player` / `ynwa-simulator` / `tools/run_tournament.sh`, and start building the MVP UI directly on top of `FsTeamStorage` + `FsCompiledTeamRepository` before migrating to SQLite.

## What Changes

- **BREAKING** Rename `FsTeamRepository` to `LuaFixtureTeamRepository` in `ynwa-repository` (removing the `fs` = FootballScript ambiguity) and update `ynwa-integration-testing` to use `LuaFixtureTeamRepository` for its raw-Lua scenario fixtures.
- Add `ynwa-fs-compiler` dependency to `ynwa-repository`, export `DEFAULT_GRID_DIMENSIONS` from `ynwa-football`, and introduce two cleanly separated structs in `ynwa-repository`:
  - `FsTeamStorage`: pure FootballScript filesystem storage (`list_teams`, `load_team`, `save_team`) over `<base>/<team_id>/{meta.toml, preamble.fs, players/01..11/{static.toml, tactical.toml, <7 HandlerKind>.fs}}` without invoking the compiler (so the future MVP UI can list teams and save uncompilable FootballScript drafts).
  - `FsCompiledTeamRepository`: thin `ynwa_core::repository::TeamRepository` adapter wrapping `FsTeamStorage` and `AnalysisConfig`, compiling loaded FootballScript sources via `ynwa_fs_compiler::team::assemble_team` into `TeamRecord` (or returning formatted compiler diagnostics on error).
- Migrate the 4 teams in `teams/` (`arsenal`, `bournemouth`, `coventry`, `derby`) from Lua (`preamble.lua`, `script.lua`) to FootballScript (`preamble.fs` + 7 `<handler>.fs` files per player).
- Switch `ynwa-simulator`, `ynwa-player`, and `ynwa-football` tests from `FsTeamRepository` to `FsCompiledTeamRepository::new(FsTeamStorage::new(...), config)` (keeping existing CLI flags and `tools/tournament.py` / `tools/run_tournament.sh` working unchanged), and remove `teams/`-coupled tests from `ynwa-repository/src/player_tests.rs`.

## Capabilities

### New Capabilities

### Modified Capabilities
- `architecture`:
  - Modifies `Acyclic Workspace Crate Dependency Graph` to record `ynwa-repository -> ynwa-core, ynwa-fs-compiler`.
- `scripting-and-protocols`:
  - Modifies `TeamRepository Contract and Filesystem Team Layout` (`Player TOML schemas, tactical squad numbers, and custom play regions`, `Missing player script.lua fails team loading`, adds `FsTeamStorage lists, loads, and saves FootballScript team directories` and `FsCompiledTeamRepository loads and compiles a FootballScript team directory`).

## Impact

- Modified crates: `ynwa-repository`, `ynwa-football`, `ynwa-simulator`, `ynwa-player`, `ynwa-integration-testing`.
- Migrated team assets: `teams/{arsenal,bournemouth,coventry,derby}/` (Lua → FootballScript).
- `ynwa-core`, `ynwa-decisions`, and `tools/` remain unchanged and fully working.
- Updated specs: `openspec/specs/architecture/spec.md`, `openspec/specs/scripting-and-protocols/spec.md`.
