# Tasks

## 1. Domain Model, `TeamStore` Trait, and Dependencies (`ynwa-repository`)

- [ ] 1.1 Add `rusqlite` (`bundled`), `uuid` (`v4`), `serde_json`, and `ynwa-fs-compiler` dependencies to `ynwa-repository/Cargo.toml`, define the domain types (`Team`, `TeamSummary`, `Tactic`, `TacticVersion`, `TacticPayload`, `PlayerSlotTactic`, `StoreError`), thread-safe `&self` `TeamStore: Send + Sync` trait in `ynwa-repository/src/team_store.rs`, and separate serde JSON DTOs (`PlayerStaticDto`, `PlayerSlotTacticDto`, `TacticPayloadDto`) in `ynwa-repository/src/dto.rs` (wired into `lib.rs`); verify `cargo check -p ynwa-repository` succeeds

## 2. `SqliteTeamStore` Implementation and Tests (`ynwa-repository`)

- [ ] 2.1 Stub `SqliteTeamStore` (`Mutex<Connection>`, `open`, `open_in_memory`, `TeamStore` impl, `format_version_dump`) with `todo!()` in `ynwa-repository/src/sqlite_team_store.rs`, and write failing parameterized unit tests in `ynwa-repository/src/sqlite_team_store_tests.rs` covering schema init (nullable `tactics.team_id`, `tactic_versions.is_template`), CRUD, deep-copy from template/standalone template tactic/team tactic, static player attribute validation, monotonic version creation, editing older versions and uncompilable drafts, `set_active_tactic`/`set_active_version` validation, `is_template` read-only enforcement on teams/tactics/versions, rejecting deletion of last or active tactic/version, CLI `resolve_team` (exact UUID, unique prefix, ambiguous UUID prefix, case-insensitive name, ambiguous name, not-found), and readable version dump; verify `cargo test -p ynwa-repository` is red
- [ ] 2.2 Implement `SqliteTeamStore` (SQLite schema with `PRAGMA foreign_keys = ON`, `Mutex<Connection>`, transactional CRUD via `dto.rs`, `is_template` and delete guards, `resolve_team`, `format_version_dump`) in `ynwa-repository/src/sqlite_team_store.rs`; verify `cargo test -p ynwa-repository` is green

## 3. Built-In FootballScript Seed Teams (`Arsenal`, `Bournemouth`, `Coventry`, `Derby`)

- [ ] 3.1 Add failing seed tests in `ynwa-repository/src/sqlite_team_store_tests.rs` verifying that opening an empty `SqliteTeamStore` seeds all 4 built-in template teams (`Arsenal`, `Bournemouth`, `Coventry`, `Derby`) with fixed UUIDs and `is_template = true`, preserves idempotency on re-open, and that every seeded team compiles cleanly via `ynwa_fs_compiler::team::assemble_team`; verify tests are red
- [ ] 3.2 Translate the 4 existing teams (`Arsenal`, `Bournemouth`, `Coventry`, `Derby` — static attributes, tactical positions, and FootballScript preamble + 77 handlers based on `teams/` and `context/football-script/examples/*.dsl`) into embedded seed assets under `ynwa-repository/seeds/` loaded via `include_str!` and wired into `SqliteTeamStore` auto-seeding; verify `cargo test -p ynwa-repository` is green

## 4. Final Verification

- [ ] 4.1 Run workspace quality checks (`cargo test`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check`) and confirm zero errors or warnings

