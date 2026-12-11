# Design

## Context

See `proposal.md`. After `1-fs-team-assembly` and `2-tactic-sqlite-repository`, all 4 built-in teams exist in `SqliteTeamStore` as verified FootballScript. This change wires `TeamStore` + `ynwa-fs-compiler` into the match-execution pipeline via a thin `TeamRepository` adapter without touching `ynwa-core` or `ynwa-decisions`.

## Goals / Non-Goals

**Goals:**
- Rename `FsTeamRepository` → `LuaFixtureTeamRepository` across `ynwa-repository` and `ynwa-integration-testing`.
- Add `CompiledTeamRepo<S: TeamStore>` implementing `ynwa_core::repository::TeamRepository` (resolving team query → loading active tactic/version → compiling FootballScript via `assemble_team` → returning `TeamRecord`).
- Export `DEFAULT_GRID_DIMENSIONS` from `ynwa-football` so callers pass pitch grid dimensions into `CompiledTeamRepo` instead of hardcoding `26 × 40` in `ynwa-repository`.
- Switch `ynwa-simulator`, `ynwa-player`, and `ynwa-football` tests to `SqliteTeamStore` + `CompiledTeamRepo` with `--db <path>`, `--list-teams`, and required `--team-a`/`--team-b` (no legacy `"team_a"`/`"team_b"` defaults).
- Handle CLI parsing and `--list-teams` in `ynwa-player` before opening the `macroquad` window.

**Non-Goals:**
- Changing `ynwa-core` or `ynwa-decisions` (both stay strictly sport-agnostic and consume Lua `TeamRecord`).
- Migrating `ynwa-integration-testing/scenarios/*/teams/` away from raw-Lua fixture directories (they remain text fixtures loaded by `LuaFixtureTeamRepository`).
- Updating `tools/` (`tournament.py`, `run_tournament.sh`, `record_game.sh`), removing `teams/`-dependent tests in `ynwa-repository/src/player_tests.rs`, or deleting the legacy `teams/` directory (handled in `4-migrate-tools-and-drop-legacy-teams`).

## Decisions

### 1. `CompiledTeamRepo` adapter (`ynwa-repository/src/compiled_team_repo.rs`)
```rust
pub struct CompiledTeamRepo<S: TeamStore> {
    store: S,
    config: AnalysisConfig,
}
```
- `CompiledTeamRepo::new(store: S, config: AnalysisConfig) -> Self` takes an explicit `AnalysisConfig` (with `StdlibRegistry::builtin()` and `GridDimensions` provided by the caller from `ynwa_football::DEFAULT_GRID_DIMENSIONS`). `ynwa-repository` does not hardcode football grid constants and remains decoupled from `ynwa-football`.
- `TeamRepository::load_team(&self, query: &str) -> Result<TeamRecord, String>`:
  1. `let summary = self.store.resolve_team(query)` (maps error to `String`).
  2. Load `Team` + active `TacticVersion`.
  3. Build `TeamSource` from `version.payload` and call `assemble_team(&source, &self.config)`.
  4. On compilation failure, format all `TeamDiagnostic` entries (with `Preamble` or `player N / handler` location and `line:col`) into `Err(String)`.
  5. On success, assemble `TeamRecord { display_name, preamble: compiled.preamble_lua, players }` with `PlayerStatic` from `team.players` and `PlayerTactical` + compiled `script` from `version.payload` / `compiled.player_scripts`.

### 2. SQLite DB path, required team flags, and headless `--list-teams`
- When `--db <path>` is omitted, `ynwa-simulator` and `ynwa-player` default to `~/.ynwa/ynwa.db` (creating parent directories and auto-seeding the 4 built-in teams if the file does not exist).
- Legacy defaults `DEFAULT_TEAM_A_ID = "team_a"` and `DEFAULT_TEAM_B_ID = "team_b"` are removed:
  - In `ynwa-simulator`: `--team-a` and `--team-b` are required unless `--list-teams` is passed (and `--list-teams` cannot be combined with match execution flags like `--team-a`, `--team-b`, `--out`, `--seed`, `--duration`, `--timestep`, `--temperature`).
  - In `ynwa-player`: `--team-a` and `--team-b` are required in `Play` and `Record` modes, rejected in `Replay` mode; `--list-teams` is a standalone mode rejecting match/replay flags.
- In `ynwa-player/src/main.rs`, replace `#[macroquad::main(window_conf)]` with a plain `fn main()` that parses CLI args, handles validation errors (`exit(1)`) and `--list-teams` (`stdout` + `exit(0)`), and only then calls `macroquad::Window::from_config(window_conf(), run(cli))`. This prevents a GUI window from flashing or failing on headless systems during `--list-teams` or CLI error reporting.

### 3. `FsTeamRepository` → `LuaFixtureTeamRepository`
- Rename file/type cleanly (`fs_team_repository.rs` → `lua_fixture_team_repository.rs`, `FsTeamRepository` → `LuaFixtureTeamRepository`), keeping its implementation and tests intact for `ynwa-integration-testing`.

## Risks / Trade-offs

- **On-the-fly compilation per match load:** compiling 1 preamble + 77 handlers takes a few milliseconds, so no Lua caching column is needed in SQLite; if ever needed later, caching fits transparently inside `CompiledTeamRepo`.

## Test strategy

1. **`ynwa-repository/src/compiled_team_repo_tests.rs`**:
   - *Valid compiled team load* (traces to `CompiledTeamRepo compiles active FootballScript tactic into TeamRecord`): load each of the 4 seeded teams from `:memory:` `SqliteTeamStore` by name and by UUID prefix, verify `TeamRecord` contains 11 players with non-empty Lua scripts and preamble.
   - *Uncompilable draft rejection* (traces to `CompiledTeamRepo compiles active FootballScript tactic into TeamRecord`): create a user team, save an uncompilable FootballScript draft in its active version, verify `CompiledTeamRepo::load_team` returns `Err` containing the player/handler location and diagnostic message.
2. **`ynwa-football` tests (`world_builder_tests.rs`, `lib.rs`)**: switch to `:memory:` `SqliteTeamStore` + `CompiledTeamRepo` using `DEFAULT_GRID_DIMENSIONS` and run full match assembly/stepping tests.
3. **`ynwa-simulator` & `ynwa-player` CLI tests** (traces to `Default CLI execution and flag validation` and `Selecting custom team directories in Play and Record modes`): test `--db`, `--list-teams`, required `--team-a`/`--team-b` (rejecting missing team flags in match modes), invalid flag combinations, and a short real headless match (`ynwa-simulator --team-a arsenal --team-b derby --duration 5`) against a temporary SQLite DB; verify `ynwa-player --list-teams` exits `0` without opening a GUI window.
4. **`ynwa-integration-testing`**: verify all existing integration scenarios continue to pass unchanged via `LuaFixtureTeamRepository`.
