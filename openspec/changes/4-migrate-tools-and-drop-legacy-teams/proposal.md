# Proposal

## Why

After `3-integrate-fs-into-engine` switches `ynwa-simulator`, `ynwa-player`, and `ynwa-football` to SQLite (`--db <path>`) and removes `--teams` and default `"team_a"`/`"team_b"` values, the workspace still retains the legacy Lua `teams/` directory, team-specific tests in `ynwa-repository/src/player_tests.rs`, and shell/Python tooling (`tools/tournament.py`, `tools/run_tournament.sh`, `tools/record_game.sh`) that assume `--teams teams` and on-disk team folders. We need to migrate `tools/` to the SQLite CLI interface, drop the obsolete `teams/`-coupled unit tests, and remove the legacy `teams/` directory cleanly.

## What Changes

- **BREAKING** Migrate `tools/tournament.py` and `tools/run_tournament.sh` from `--teams <dir>` and filesystem folder checks to optional `--db <path>` forwarded to `ynwa-simulator`, validating team identifiers against `ynwa-simulator --list-teams` (instead of checking folders under `teams/`) and passing `--db` when provided.
- Update `tools/record_game.sh` comments/usage to reflect SQLite storage and required `--team-a` / `--team-b` flags.
- Remove the legacy tests in `ynwa-repository/src/player_tests.rs` that depend on concrete `teams/arsenal` and `teams/bournemouth` directories (keeping all fixture-based `LuaFixtureTeamRepository` unit tests).
- Delete the legacy `teams/` Lua team directory and update `openspec/specs/architecture/spec.md` so no crate, spec, or tool references `teams/`.

## Capabilities

### New Capabilities

### Modified Capabilities
- `tournament`:
  - Modifies `Tournament CLI Parameters and Defaults` (`Valid invocation with defaults`), replacing `--teams` with optional `--db <path>`.
  - Modifies `Tournament CLI Validation` (`Rejecting malformed input`), validating team identifiers against `ynwa-simulator --list-teams` instead of folders under `teams/`.
  - Modifies `Result File Output` (`Two aligned text reports`), clarifying that team identifiers in `results.txt` and `standings.txt` are the CLI team queries supplied to the tournament runner rather than `teams/` folder names.
- `architecture`:
  - Modifies `Acyclic Workspace Crate Dependency Graph` to remove the obsolete reference to `teams/` from the workspace asset layout.

## Impact

- Modified files: `tools/tournament.py`, `tools/run_tournament.sh`, `tools/record_game.sh`, `ynwa-repository/src/player_tests.rs`.
- Deleted legacy directory: `teams/`.
- Updated specs: `openspec/specs/tournament/spec.md`, `openspec/specs/architecture/spec.md`.

