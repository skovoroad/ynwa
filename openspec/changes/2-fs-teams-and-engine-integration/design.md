# Design

## Context

See `proposal.md`. `1-fs-team-assembly` provides `ynwa_fs_compiler::team::assemble_team(&TeamSource, &AnalysisConfig) -> Result<(CompiledTeam, Vec<TeamDiagnostic>), Vec<TeamDiagnostic>>`. Keeping `teams/` on disk in FootballScript format preserves fast IDE editing, `git diff`, and live match/tournament runs via `ynwa-player`, `ynwa-simulator`, and `tools/run_tournament.sh`, while exposing `FsTeamStorage` (`list_teams`, `load_team`, `save_team`) so the MVP UI (`ynwa-app-service` + Tauri v2) can start editing and saving teams immediately before SQLite storage is introduced later.

## Goals / Non-Goals

**Goals:**
- Rename `FsTeamRepository` → `LuaFixtureTeamRepository` across `ynwa-repository` and `ynwa-integration-testing`.
- Define a clean FootballScript filesystem layout under `teams/<id>/` with 7 named `<handler>.fs` files per player (reusing existing `meta.toml`, `static.toml`, `tactical.toml`).
- Separate filesystem persistence (`FsTeamStorage`: `list_teams`, `load_team`, `save_team` without compilation) from match compilation (`FsCompiledTeamRepository`: thin `TeamRepository` wrapper over `FsTeamStorage` + `assemble_team`).
- Export `DEFAULT_GRID_DIMENSIONS` from `ynwa-football` so callers pass pitch grid dimensions into `FsCompiledTeamRepository` without adding a `ynwa-repository -> ynwa-football` dependency.
- Migrate all 4 teams (`arsenal`, `bournemouth`, `coventry`, `derby`) in `teams/` to FootballScript and switch `ynwa-simulator`, `ynwa-player`, and `ynwa-football` tests to `FsCompiledTeamRepository`.

**Non-Goals:**
- Introducing SQLite, multi-tactic management, or tactic versioning (deferred until after MVP UI).
- Changing `ynwa-core`, `ynwa-decisions`, `ynwa-simulator` / `ynwa-player` CLI flags, or `tools/tournament.py`.
- Migrating `ynwa-integration-testing/scenarios/*/teams/` away from raw-Lua fixtures (tracked separately in `migrate-integration-tests-to-fs`).

## Decisions

### 1. FootballScript directory layout (`teams/<id>/`)
```text
teams/<id>/
  meta.toml
  preamble.fs
  players/
    01/
      static.toml
      tactical.toml
      i_have_ball.fs
      ball_is_free.fs
      team_has_ball.fs
      opponent_has_ball.fs
      team_has_set_piece.fs
      opponent_has_set_piece.fs
      i_have_set_piece.fs
    ...
    11/
```
- Reuses existing `meta.toml`, `static.toml`, and `tactical.toml` schemas unchanged (shared TOML DTO module in `ynwa-repository`).
- Requires exactly `11` players numbered `1..=11` (contiguous), `preamble.fs`, and all `7` `<HandlerKind::as_str()>.fs` files per player.
- Missing any required file returns a descriptive `Err(String)` naming the missing path.

### 2. `FsTeamStorage` (`ynwa-repository/src/fs_team_storage.rs`)
```rust
#[derive(Debug, Clone)]
pub struct FsTeamStorage {
    base: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FsTeamEntry {
    pub id: String,
    pub display_name: String,
}

pub struct FsPlayerData {
    pub static_data: PlayerStatic,
    pub tactical: PlayerTactical,
    pub handlers: PlayerSource, // [String; 7] indexed by HandlerKind
}

pub struct FsTeamData {
    pub display_name: String,
    pub preamble: String,
    pub players: [FsPlayerData; 11],
}
```
- `FsTeamStorage::new(base: impl Into<PathBuf>) -> Self` (`Clone` for cheap sharing between UI editing and `FsCompiledTeamRepository`).
- `list_teams(&self) -> Result<Vec<FsTeamEntry>, String>`: scans subdirectories of `base/`, reads optional `meta.toml` for `display_name` (defaulting to the directory name `id`), and returns entries sorted lexicographically by `id`.
- `load_team(&self, team_id: &str) -> Result<FsTeamData, String>`: reads `meta.toml`, `preamble.fs`, and all 11 player directories (`static.toml`, `tactical.toml`, 7 `<HandlerKind>.fs`) without invoking `ynwa-fs-compiler`.
- `save_team(&self, team_id: &str, data: &FsTeamData) -> Result<(), String>`: validates `team_id` (single path segment, no path traversal), validates static player attributes (`name` non-empty, rates in `10..=100`) and tactical numbers (`1..=11`), creates directories if needed, and writes `meta.toml`, `preamble.fs`, and `players/01..11/{static.toml, tactical.toml, <7 HandlerKind>.fs}` without invoking `ynwa-fs-compiler` (so uncompilable FootballScript drafts can be saved by the editor).

### 3. `FsCompiledTeamRepository` (`ynwa-repository/src/fs_compiled_team_repository.rs`)
```rust
pub struct FsCompiledTeamRepository {
    storage: FsTeamStorage,
    config: AnalysisConfig,
}
```
- `FsCompiledTeamRepository::new(storage: FsTeamStorage, config: AnalysisConfig) -> Self` takes an explicit `FsTeamStorage` and `AnalysisConfig` constructed by callers with `StdlibRegistry::builtin()` and `ynwa_football::DEFAULT_GRID_DIMENSIONS` (keeping `ynwa-repository` independent of `ynwa-football`).
- `TeamRepository::load_team(&self, team_id: &str) -> Result<TeamRecord, String>`:
  1. Calls `self.storage.load_team(team_id)?`.
  2. Builds `TeamSource` from `data.preamble` and `data.players` and invokes `ynwa_fs_compiler::team::assemble_team(&source, &self.config)`.
  3. On compiler errors, formats every `TeamDiagnostic` (location `preamble` or `player N / <handler>`, `line:col`, code, message) into `Err(String)`.
  4. On success, returns `TeamRecord { display_name, preamble: compiled.preamble_lua, players }` with each player's `PlayerStatic`, `PlayerTactical`, and `compiled.player_scripts[i]`.

### 4. `FsTeamRepository` → `LuaFixtureTeamRepository`
- Rename `fs_team_repository.rs` → `lua_fixture_team_repository.rs` and `FsTeamRepository` → `LuaFixtureTeamRepository`.
- Remove the 4 `teams/arsenal` / `teams/bournemouth`-dependent tests from `ynwa-repository/src/player_tests.rs` (keeping `tempfile`-based `LuaFixtureTeamRepository` tests, including `nonexistent_team_returns_error` against an empty `tempfile::tempdir()`).

## Risks / Trade-offs

- **On-the-fly compilation per match load:** compiling 1 preamble + 77 handlers takes a few milliseconds, negligible compared to match execution, while guaranteeing edited `.fs` files take effect immediately without a separate build step.
- **Uncompilable drafts on disk:** `FsTeamStorage::save_team` intentionally allows saving broken FootballScript so the future MVP UI never loses user work; `FsCompiledTeamRepository::load_team` blocks match launch with formatted diagnostics until fixed.

## Test strategy

1. **`ynwa-repository/src/fs_team_storage_tests.rs`**:
   - *List, load, save round-trip* (traces to `FsTeamStorage lists, loads, and saves FootballScript team directories`): save two synthetic teams (one with valid FootballScript, one with intentionally invalid FootballScript syntax) to a `tempfile::tempdir()`, verify `list_teams()` returns both sorted by `id` with `display_name`, and `load_team()` reproduces exact `FsTeamData` including the uncompilable draft.
   - *Validation and missing files* (traces to `FsTeamStorage lists, loads, and saves FootballScript team directories`): rejecting empty player name, rate outside `10..=100`, invalid `team_id` path traversal (`../x`), missing `preamble.fs`, missing `<handler>.fs`, or wrong player count/numbers.
2. **`ynwa-repository/src/fs_compiled_team_repository_tests.rs`**:
   - *Valid FootballScript team compilation* (traces to `FsCompiledTeamRepository loads and compiles a FootballScript team directory`): load a temporary synthetic 11×7 FootballScript team via `FsCompiledTeamRepository` and assert `TeamRecord` contains compiled preamble and 11 player Lua scripts.
   - *Compiler error reporting* (traces to `FsCompiledTeamRepository loads and compiles a FootballScript team directory`): save an uncompilable draft via `FsTeamStorage`, verify `FsCompiledTeamRepository::load_team` returns `Err(String)` containing the exact player/handler location and diagnostic message.
   - *All 4 workspace teams compile* (traces to `FsCompiledTeamRepository loads and compiles a FootballScript team directory`): parameterized test over `["arsenal", "bournemouth", "coventry", "derby"]` verifying each loads and compiles cleanly from `teams/`.
3. **`ynwa-football` tests (`lib.rs`, `world_builder_tests.rs`)**: switch to `FsCompiledTeamRepository` with `DEFAULT_GRID_DIMENSIONS` and run full match assembly/stepping tests.
4. **`ynwa-simulator` & `ynwa-player` & `ynwa-integration-testing`**: verify `cargo test`, a short headless match via `ynwa-simulator --team-a arsenal --team-b derby --duration 5`, and all 108 `ynwa-integration-testing` scenarios via `LuaFixtureTeamRepository`.
