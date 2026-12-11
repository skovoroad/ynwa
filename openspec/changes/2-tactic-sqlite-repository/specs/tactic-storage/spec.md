## Purpose

Defines the persistent `Team -> Tactic -> TacticVersion` storage model and database-agnostic `TeamStore` trait in `ynwa-repository`, the SQLite implementation (`SqliteTeamStore`), read-only template protection (`is_template`), CLI team resolution, readable tactic dumps, and built-in FootballScript seed teams.

## ADDED Requirements

### Requirement: TeamStore Domain Model and CRUD Operations

`ynwa-repository` SHALL expose a thread-safe (`Send + Sync`, `&self` methods), database-agnostic `TeamStore` trait over UUID-identified `Team`, `Tactic` (with nullable `team_id` to support standalone template tactics), and `TacticVersion` records supporting listing, reading, deep-copying templates/tactics, creating monotonic draft versions, validating static player attributes (`name` non-empty, rates in `10..=100`) on team save, saving uncompilable FootballScript edits on any non-template version, switching active tactic/version pointers, and safe deletion.

#### Scenario: Creating a team and tactic by deep-copying a template
- **WHEN** a caller creates a new team from a template team or creates a new tactic from a template tactic (team-owned or standalone `team_id = None`) or another tactic of the same team
- **THEN** `TeamStore` assigns new UUIDs and deep-copies the player attributes or `TacticPayload` (preamble, positions, and all 77 FootballScript handlers) with no foreign-key dependency on the source template, and rejects saving static player attributes with empty names or rates outside `10..=100`

#### Scenario: Creating and editing draft tactic versions
- **WHEN** a caller creates a new version of a tactic and edits either the new version or an older version (including saving FootballScript with syntax or semantic errors)
- **THEN** the new version copies the highest-numbered existing version with `version_number = max + 1`, edits to any non-template version persist without invoking the compiler, and `set_active_tactic` / `set_active_version` update the active pointers atomically

#### Scenario: Template records are read-only for user mutations
- **WHEN** a caller attempts to modify, delete, or add child tactics/versions to a `Team`, `Tactic`, or `TacticVersion` marked `is_template = true`
- **THEN** `TeamStore` rejects the mutation with an error leaving the template record unchanged

#### Scenario: Deleting the last or active tactic or version is rejected
- **WHEN** a caller attempts to delete a team's only tactic, a tactic's only version, the team's currently active tactic, or the tactic's currently active version
- **THEN** `TeamStore` rejects the deletion with an error and leaves the database unchanged; deleting a non-active tactic or version succeeds when at least one sibling remains

### Requirement: SQLite Storage Backend (`SqliteTeamStore`)

`ynwa-repository` SHALL implement `TeamStore` via `SqliteTeamStore` backed by `rusqlite` (`bundled`) wrapped in `Mutex<Connection>` (`Send + Sync`) with `PRAGMA foreign_keys = ON`. The schema MUST store relational metadata (`teams`, `tactics` with nullable `team_id`, `tactic_versions` with `is_template`) alongside JSON payload columns (`players_json`, `payload_json`) serialized via dedicated `Dto` structs, support both file-backed paths and `:memory:` databases, and expose a human-readable text dump of a tactic version for code inspection.

#### Scenario: Opening and auto-seeding a new SQLite database
- **WHEN** `SqliteTeamStore::open(path)` or `SqliteTeamStore::open_in_memory()` initializes an empty database
- **THEN** it creates the schema tables (`teams`, `tactics`, `tactic_versions`), seeds the 4 built-in template teams (`Arsenal`, `Bournemouth`, `Coventry`, `Derby`) with fixed deterministic UUIDs and `is_template = true`, and makes them immediately queryable

#### Scenario: Readable tactic version dump for inspection
- **WHEN** a caller formats a `TacticVersion` via the repository dump helper
- **THEN** it outputs human-readable text containing the preamble and all 11 players' positions and 7 FootballScript handlers

### Requirement: CLI Team Identifier Resolution

`TeamStore` SHALL provide a team resolver that accepts a string query and resolves it in priority order: (1) exact UUID match, (2) UUID prefix match (returning an ambiguity error immediately if multiple UUIDs match, without falling through to `display_name`), (3) exact case-insensitive `display_name` match. Ambiguous matches MUST fail with an error listing matching teams and their UUIDs.

#### Scenario: Resolving teams by display name, UUID prefix, or ambiguous query
- **WHEN** a caller resolves `"arsenal"`, a unique UUID prefix, an ambiguous UUID prefix matching two teams, or a `display_name` shared by two user teams
- **THEN** `"arsenal"` and the unique UUID prefix each return the single matching team, while both the ambiguous UUID prefix and the ambiguous `display_name` return an error listing all candidate teams with their UUIDs

### Requirement: Built-In FootballScript Seed Teams

`ynwa-repository` SHALL embed FootballScript definitions for the 4 built-in template teams (`Arsenal`, `Bournemouth`, `Coventry`, `Derby`) via `include_str!` with fixed deterministic UUIDs and `is_template = true`. Every seeded team MUST compile without errors via `ynwa-fs-compiler`'s `assemble_team`.

#### Scenario: All 4 seeded template teams compile cleanly via FootballScript team assembly
- **WHEN** the built-in seed teams (`Arsenal`, `Bournemouth`, `Coventry`, `Derby`) are loaded from `SqliteTeamStore` and passed to `ynwa_fs_compiler::team::assemble_team`
- **THEN** every team compiles with `Ok((CompiledTeam, _))` producing valid Lua preambles and 11 player scripts
