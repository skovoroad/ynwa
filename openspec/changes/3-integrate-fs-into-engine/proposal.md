# Proposal

## Why

With `1-fs-team-assembly` and `2-tactic-sqlite-repository` in place, the 4 built-in FootballScript teams (`Arsenal`, `Bournemouth`, `Coventry`, `Derby`) live in `SqliteTeamStore` and compile cleanly to Lua, while `ynwa-simulator`, `ynwa-player`, and `ynwa-football` tests still read raw Lua directories via `FsTeamRepository`. We now need to bridge `TeamStore` + `ynwa-fs-compiler` to the simulation engine, rename `FsTeamRepository` to `LuaFixtureTeamRepository` (avoiding the `fs` = FootballScript ambiguity), and switch the CLI runners and engine tests to SQLite + FootballScript (leaving `tools/` migration and legacy `teams/` removal to `4-migrate-tools-and-drop-legacy-teams`).

## What Changes

- **BREAKING** Rename `FsTeamRepository` to `LuaFixtureTeamRepository` in `ynwa-repository` and update `ynwa-integration-testing` to use `LuaFixtureTeamRepository` for its raw-Lua scenario fixtures.
- Add `CompiledTeamRepo` in `ynwa-repository` implementing `ynwa_core::repository::TeamRepository`: resolves a team via `TeamStore::resolve_team`, loads its active tactic's active version, compiles FootballScript via `ynwa_fs_compiler::team::assemble_team`, and returns a `TeamRecord` with ready-to-run Lua (failing with formatted compiler diagnostics if the active draft has errors). Export `DEFAULT_GRID_DIMENSIONS` from `ynwa-football` so callers pass pitch grid dimensions into `CompiledTeamRepo` without duplicating constants in `ynwa-repository`.
- **BREAKING** Switch `ynwa-simulator` and `ynwa-player` from `--teams <dir>` / `<teams_path>` to `--db <path>` (defaulting to a local SQLite database auto-seeded when absent), add `--list-teams` (`UUID | display_name`), remove obsolete default `"team_a"`/`"team_b"` values (making `--team-a` and `--team-b` required in match modes), and handle CLI parsing / `--list-teams` in `ynwa-player` before launching the `macroquad` window.
- Switch `ynwa-football` tests from `teams/` to `:memory:` `SqliteTeamStore` + `CompiledTeamRepo`, and remove the obsolete positional `<teams_path>` visual-review requirement from `integration-testing`.

## Capabilities

### New Capabilities

### Modified Capabilities
- `scripting-and-protocols`:
  - Modifies `TeamRepository Contract and Filesystem Team Layout` (`Player TOML schemas, tactical squad numbers, and custom play regions`, `Missing player script.lua fails team loading`, adds `CompiledTeamRepo compiles active FootballScript tactic into TeamRecord`).
  - Modifies `Team and Player Script Authoring Rules (Layers 3 and 4)` to scope raw-Lua authoring rules to fixture teams (`LuaFixtureTeamRepository`).
- `simulator-cli`:
  - Modifies `Headless Simulator CLI Flags and Validation` (`Default CLI execution and flag validation`, requiring `--team-a` and `--team-b` unless `--list-teams` is passed, adding `--db` and `--list-teams`).
- `player-client`:
  - Modifies `CLI Modes, Flag Validation, and Recording Paths` (`Mutually exclusive CLI flags and root shell wrappers`, `Selecting custom team directories in Play and Record modes`, requiring `--team-a` and `--team-b` in `Play`/`Record` modes, adding `--db` and `--list-teams` without opening a GUI window).
- `integration-testing`:
  - Removes `Scenario Team Sets as Canonical Visual Review Data` (superseded by `--replay` on saved scenario `.jsonl` recordings).

## Impact

- Modified crates: `ynwa-repository`, `ynwa-football`, `ynwa-simulator`, `ynwa-player`, `ynwa-integration-testing`.
- `ynwa-core` and `ynwa-decisions` remain unchanged and sport-agnostic.
- `teams/`, `tools/`, and legacy `teams/`-dependent tests in `ynwa-repository/src/player_tests.rs` are deferred to `4-migrate-tools-and-drop-legacy-teams`.
- Updated specs: `scripting-and-protocols`, `simulator-cli`, `player-client`, `integration-testing`.
