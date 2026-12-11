# Design

## Context

See `proposal.md` and `context/arch/compiler-integration-and-storage-plan.md` §§2–4. `ynwa-core` owns the read-only `TeamRepository` trait for the simulation engine; `ynwa-repository` will introduce the higher-level `TeamStore` trait for application/UI CRUD and SQLite persistence without modifying `ynwa-core` or breaking `FsTeamRepository` yet.

## Goals / Non-Goals

**Goals:**
- Provide a clean, database-agnostic `TeamStore` trait in `ynwa-repository` ready for Stage 1 (Tauri v2 + SQLite) and Stage 2 (`ynwa-server` + PostgreSQL).
- Implement `SqliteTeamStore` on `rusqlite` (`bundled`) with relational skeleton (`teams`, `tactics`, `tactic_versions`) + JSON columns (`players_json`, `payload_json`), `is_template` read-only protection, CLI team resolution, and readable tactic version dump.
- Migrate all 4 existing teams (`Arsenal`, `Bournemouth`, `Coventry`, `Derby`) from Lua (`teams/`) and draft examples (`context/football-script/examples/*.dsl`) into embedded FootballScript seed assets verified by `1-fs-team-assembly`.

**Non-Goals:**
- Wiring `SqliteTeamStore` into `ynwa-football`, `ynwa-simulator`, or `ynwa-player`, renaming `FsTeamRepository`, or deleting `teams/` (handled in `3-integrate-fs-into-engine`).
- User accounts, ownership (`owner_user_id`), or `visibility` columns (deferred until multi-user server stage; schema is designed to accept them via `ALTER TABLE`).

## Decisions

### 1. Relational skeleton + JSON payload in SQLite
```sql
CREATE TABLE IF NOT EXISTS teams (
    id TEXT PRIMARY KEY,
    display_name TEXT NOT NULL,
    is_template INTEGER NOT NULL DEFAULT 0,
    active_tactic_id TEXT NULL,
    players_json TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS tactics (
    id TEXT PRIMARY KEY,
    team_id TEXT NULL REFERENCES teams(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    is_template INTEGER NOT NULL DEFAULT 0,
    active_version_id TEXT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS tactic_versions (
    id TEXT PRIMARY KEY,
    tactic_id TEXT NOT NULL REFERENCES tactics(id) ON DELETE CASCADE,
    version_number INTEGER NOT NULL,
    is_template INTEGER NOT NULL DEFAULT 0,
    payload_json TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    UNIQUE(tactic_id, version_number)
);
```
- `tactics.team_id` is nullable (`TEXT NULL`) so standalone template tactics not bound to a specific team are representable without dummy team rows. Non-template tactics always belong to a team (`team_id IS NOT NULL`).
- `tactic_versions.is_template` stores template protection directly on version rows (so standalone template tactics and their versions are uniformly read-only without relying solely on parent team joins).
- `active_tactic_id` / `active_version_id` are verified inside transactions to belong to the owning `team_id` / `tactic_id`.
- Deleting the last remaining tactic of a team, the last remaining version of a tactic, or the currently active tactic (`teams.active_tactic_id`) / active version (`tactics.active_version_id`) is rejected with a domain error; callers must switch the active pointer before deleting a tactic or version.
- `source_kind` / `source_id` are omitted (YAGNI); template copies are independent.

### 2. Separate JSON DTO layer (`ynwa-repository/src/dto.rs`) and validation
- Per project style rule 10, `serde` representations for `players_json` and `payload_json` live in a dedicated `dto.rs` module with `Dto` suffixes (`PlayerStaticDto`, `PlayerSlotTacticDto`, `TacticPayloadDto`) rather than deriving `Serialize`/`Deserialize` on `ynwa_core::repository::PlayerStatic` or mixing storage formats into domain types.
- `players_json` serializes a 11-element array of `PlayerStaticDto` (tactical numbers `1..=11`); `payload_json` serializes `TacticPayloadDto { preamble_fs: String, players: [PlayerSlotTacticDto; 11] }` where each slot carries `play_positions`, `set_piece_positions`, and all 7 `HandlerKind` FootballScript strings.
- Saving a team validates static player invariants (exact count `11`, non-empty `name`, rates in `10..=100`). Saving a tactic version validates structural slot completeness (`11` slots × `7` handlers) without running `ynwa-fs-compiler`, so uncompilable FootballScript drafts persist cleanly.

### 3. Thread safety and `&self` API (`Send + Sync`)
- All `TeamStore` methods take `&self`, and `TeamStore: Send + Sync`:
  - `CompiledTeamRepo<S: TeamStore>` (in `3-integrate-fs-into-engine`) must implement `ynwa_core::repository::TeamRepository::load_team(&self, ...)`, which takes `&self`.
  - Stage 1 desktop UI (`Tauri v2`) and Stage 2 server (`ynwa-server`) share the store behind managed state (`Arc` / Tauri `State`), requiring `Send + Sync`.
- Because `rusqlite::Connection` is `!Sync` and requires `&mut self` for transactions, `SqliteTeamStore` wraps `Connection` in `std::sync::Mutex<Connection>` internally (mapping poisoned-lock errors into `StoreError`).

### 4. Template protection and idempotent seeding
- Built-in templates (`Arsenal`, `Bournemouth`, `Coventry`, `Derby`) use fixed deterministic UUID constants and `is_template = true` on their `teams`, `tactics`, and `tactic_versions` rows.
- Seed assets live in `ynwa-repository/seeds/` (TOML or structured text containing static attributes, positions, preamble, and 77 handlers) and are embedded via `include_str!`.
- Seeding runs automatically when opening a fresh/empty DB (or via an explicit idempotent `seed_builtin_templates` call that upserts only `is_template = true` rows by their fixed UUIDs, never touching user rows).
- All mutating `TeamStore` methods (`update_team`, `create_tactic`, `save_version`, `create_version`, `set_active_*`, `delete_*`) enforce `is_template` guards on the target record and its owning parent (`team` / `tactic`) and return an error if any is a template.

### 5. CLI team resolver
- `resolve_team(&self, query: &str) -> Result<TeamSummary, StoreError>`:
  1. Exact UUID match on `teams.id`.
  2. Prefix match on `teams.id` (when `query` is a non-empty hex/hyphen prefix): if `1` team matches, return it; if `> 1` teams match, return `StoreError::AmbiguousTeam` immediately without falling through to `display_name`.
  3. Case-insensitive exact match on `teams.display_name`: if `1` team matches, return it; if `> 1` teams match, return `StoreError::AmbiguousTeam`.
  4. Otherwise return `StoreError::NotFound`.
  - `StoreError::AmbiguousTeam { query, candidates: Vec<TeamSummary> }` formats each candidate's `id` and `display_name`.

## Risks / Trade-offs

- **Seed parity with existing Lua teams:** migrating `arsenal`, `bournemouth`, `coventry`, and `derby` from `teams/` and `context/football-script/examples/*.dsl` requires ensuring every stdlib function used in the examples exists in `ynwa-scripts/stdlib.toml` (already verified in prior stdlib changes; enforced by the compilation test in this change).

## Test strategy

1. **`ynwa-repository/src/sqlite_team_store_tests.rs`** (all tests run on `:memory:` SQLite):
   - *CRUD & deep-copy* (traces to `Creating a team and tactic by deep-copying a template`): creating a user team from a template team, creating a tactic from a template tactic and from another user tactic, mutating the new copy and verifying the source is untouched.
   - *Versioning & uncompilable drafts* (traces to `Creating and editing draft tactic versions`): creating `v2` from `v1`, `v3` from `v2` (`version_number` monotonic), editing both `v1` (older version) and `v3` with invalid FootballScript syntax succeeds, switching `active_tactic_id` and `active_version_id` persists and rejects cross-team/cross-tactic IDs.
   - *Template immutability & delete guards* (traces to `Template records are read-only for user mutations` & `Deleting the last or active tactic or version is rejected`): attempting to edit/delete a template team, template tactic, or template version (or create a tactic/version under a template) returns an error and leaves DB state unchanged; deleting the last tactic/version or the currently active tactic/version returns an error until active is switched and another sibling exists; standalone template tactics with `team_id = NULL` can be listed and copied.
   - *Attribute validation* (traces to `Creating a team and tactic by deep-copying a template`): saving a team with empty player name or attribute rate outside `10..=100` returns a validation error.
   - *Auto-seeding & dump* (traces to `Opening and auto-seeding a new SQLite database` & `Readable tactic version dump for inspection`): opening fresh file-backed and `:memory:` DBs seeds all 4 teams idempotently; dump output contains preamble and all 11 players' handlers.
   - *CLI resolution* (traces to `Resolving teams by display name, UUID prefix, or ambiguous query`): exact UUID, unique prefix, ambiguous UUID prefix (returns `AmbiguousTeam` without falling through to `display_name`), case-insensitive `"arsenal"`, not-found error, and ambiguous error when two user teams share the same `display_name`.
   - *Seed compilation* (traces to `All 4 seeded template teams compile cleanly via FootballScript team assembly`): parameterized test over all 4 seeded teams loading active tactic/version from `SqliteTeamStore` and asserting `assemble_team` returns `Ok` with 11 compiled player scripts.

