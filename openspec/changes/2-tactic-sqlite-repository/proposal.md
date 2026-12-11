# Proposal

## Why

Teams are currently stored as read-only Lua directory trees without support for multiple tactics, editable draft versions, template cloning, or FootballScript sources. Before switching the simulation engine and building the Tauri v2 desktop UI, we need a persistent SQLite-backed team/tactic/version repository behind a database-agnostic `TeamStore` trait, seeded with the 4 existing teams (`Arsenal`, `Bournemouth`, `Coventry`, `Derby`) migrated to FootballScript.

## What Changes

- Define the new team/tactic/version domain model (`Team`, `TeamSummary`, `Tactic`, `TacticVersion`, `TacticPayload`, `PlayerSlotTactic`), separate serde DTO layer (`dto.rs`), and thread-safe (`&self`, `Send + Sync`) database-agnostic `TeamStore` trait in `ynwa-repository`, using UUID primary keys (`id`), separate `display_name` / `name` / `version_number` fields, nullable `tactics.team_id` (allowing standalone template tactics), and an `is_template` flag on `Team`, `Tactic`, and `TacticVersion`.
- Implement `SqliteTeamStore` in `ynwa-repository` on `rusqlite` (`bundled`) wrapped in `Mutex<Connection>` using a relational skeleton (`teams`, `tactics`, `tactic_versions` with `FOREIGN KEY` and `ON DELETE CASCADE`) plus JSON columns (`players_json`, `payload_json`), enforcing read-only protection on `is_template = true` records, forbidding deletion of the last or active tactic/version, validating static player attributes on save, and permitting uncompilable FootballScript drafts on save.
- Provide team lookup resolution for CLI consumers (exact UUID → UUID prefix with immediate ambiguity error → case-insensitive exact `display_name`, returning an ambiguity error listing candidates when multiple match) and a human-readable text dump of a tactic version for code inspection.
- Migrate the 4 existing teams (`Arsenal`, `Bournemouth`, `Coventry`, `Derby`) to FootballScript, embed them as seed assets (`include_str!`) with fixed deterministic UUIDs and `is_template = true`, auto-seed empty SQLite databases on initialization, and verify that all 4 seeded teams compile cleanly via `ynwa-fs-compiler`'s `assemble_team`.

## Capabilities

### New Capabilities
- `tactic-storage`:
  - Adds `TeamStore Domain Model and CRUD Operations` (`Creating a team and tactic by deep-copying a template`, `Creating and editing draft tactic versions`, `Template records are read-only for user mutations`, `Deleting the last or active tactic or version is rejected`).
  - Adds `SQLite Storage Backend (SqliteTeamStore)` (`Opening and auto-seeding a new SQLite database`, `Readable tactic version dump for inspection`).
  - Adds `CLI Team Identifier Resolution` (`Resolving teams by display name, UUID prefix, or ambiguous query`).
  - Adds `Built-In FootballScript Seed Teams` (`All 4 seeded template teams compile cleanly via FootballScript team assembly`).

### Modified Capabilities
- `architecture`:
  - Modifies `Acyclic Workspace Crate Dependency Graph` to record `ynwa-repository -> ynwa-core, ynwa-fs-compiler`.

## Impact

- Modified crates: `ynwa-repository` (new `rusqlite` and `uuid` dependencies, `ynwa-fs-compiler` dependency for `HandlerKind` and seed compilation tests, new `team_store` / `dto` / `sqlite_team_store` / `seed` modules).
- Existing `FsTeamRepository`, `ynwa-simulator`, `ynwa-player`, and `teams/` remain untouched in this change so existing matches continue working until `3-integrate-fs-into-engine`.
- New spec: `openspec/specs/tactic-storage/spec.md`; updated spec: `openspec/specs/architecture/spec.md`.
