# Proposal

## Why

Two architectural issues and one storage-boundary gap surfaced during the `team-skills-editor` implementation:
1. The five player skill fields (`reaction_rate`, `speed_rate`, `tackle_rate`, `shot_power`, `shot_accuracy`) are duplicated across `ynwa_core::repository::PlayerStatic` and `ynwa_repository::FsPlayerStaticUpdate`, and `ynwa_core::skill_budget` accepts `&PlayerStatic` / `&[PlayerStatic]`, forcing callers such as `TeamService::save_team_skills` to fabricate dummy `name: String::new()` values just to validate skills.
2. `ynwa-app-service` publicly re-exports `pub use ynwa_core::SkillCostEntry;`, leaking a core engine type through the application service boundary. In future distributed deployments, `ynwa-app-service` contracts and web/desktop clients will run on machines where engine crates (`ynwa-core`, `ynwa-football`, etc.) are not present, so the application service API must own all of its public types and this boundary must be explicitly enforced in specifications and project rules.
3. Immutability of a persisted team's `skill_budget` is currently checked only in `FsTeamService::save_team`, leaving `FsTeamStorage::save_team` unprotected for any other repository caller. Enforcing `skill_budget` immutability directly in `FsTeamStorage::save_team` with a typed `FsStorageError` establishes a single repository-level invariant without adding extra metadata-read APIs.

## What Changes

- **Core (`ynwa-core`) and repository/sport consumers (`ynwa-repository`, `ynwa-football`):**
  - **BREAKING** Introduce `PlayerSkills` (`reaction_rate`, `speed_rate`, `tackle_rate`, `shot_power`, `shot_accuracy`) in `ynwa-core::repository` (re-exported from `ynwa-core`) and compose `PlayerStatic { name: String, skills: PlayerSkills }`.
  - **BREAKING** Update `ynwa_core::skill_budget::{player_cost, team_cost, validate_team_budget}` to operate on `&PlayerSkills` and `&[PlayerSkills]` instead of `PlayerStatic`.
  - Update `ynwa_repository::FsPlayerStaticUpdate` to `{ number: u32, skills: PlayerSkills }` and simplify `FsTeamStorage` rate validation helpers to accept `&PlayerSkills`.
  - Introduce a minimal `FsStorageError` (`InvalidInput(String)` / `Storage(String)`) in `ynwa-repository` and enforce `skill_budget` immutability inside `FsTeamStorage::save_team` when `meta.toml` already exists (without adding a separate metadata-read API).
  - Update `ynwa-football` and `ynwa-app-service` internal conversions to use `PlayerStatic { name, skills }` and pass `&[PlayerSkills]` directly to `validate_team_budget` (removing dummy `name: String::new()` construction).
- **Application Service (`ynwa-app-service`):**
  - Remove `pub use ynwa_core::SkillCostEntry;` and replace it with a service-owned `pub struct SkillCostEntry` mapped internally from `ynwa_core::SkillCostEntry` inside `FsTeamService::get_skill_budget_rules()`.
  - Keep `PlayerStaticAttributes` strictly service-owned in `ynwa-app-service` (never re-exporting `ynwa_core::PlayerSkills`).
  - Remove the duplicate `skill_budget` immutability check and redundant `10..=100` rate validation loop (`validate_team_for_save`) from `FsTeamService::save_team`, relying on `validate_team_budget` and `FsStorageError -> ServiceError` mapping.
  - Split `ynwa-app-service/src/lib.rs` into `contracts.rs` (zero imports from engine, storage, recording, or compiler crates), `fs_team_service.rs`, and `local_simulation_service.rs`, keeping `lib.rs` as a thin re-export facade with unchanged public paths.
- **Architecture Specifications & Project Documentation (`openspec/specs/architecture/spec.md`, `openspec/config.yaml`):**
  - Strengthen `architecture` spec with an explicit requirement prohibiting `ynwa-app-service` from publicly re-exporting or exposing types from engine, storage, recording, or compiler crates (`ynwa-core`, `ynwa-football`, `ynwa-repository`, `ynwa-recording`, `ynwa-decisions`, `ynwa-fs-compiler`) in its public API.
  - Generalize rule #12 in `openspec/config.yaml` to reference `openspec/specs/architecture/spec.md` as the authoritative source of crate responsibilities and boundaries, and require explicit boundary verification during both planning (`proposal`/`design`) and implementation (`apply`/`verify`).

## Capabilities

### New Capabilities
<!-- None -->

### Modified Capabilities
- `skill-budget`: Operate `player_cost`, `team_cost`, and `validate_team_budget` directly over `PlayerSkills` instead of `PlayerStatic`.
- `architecture`: Add the `Service-Owned Application Service Boundary` requirement prohibiting `ynwa-app-service` from publicly re-exporting or exposing engine/storage/compiler types in its public API.

## Acceptance Scenarios

This change modifies and adds the following scenarios:
- Modified in `specs/skill-budget/spec.md`:
  - `Player cost sums all five static skills` (takes `&PlayerSkills`)
  - `Player cost propagates invalid skill error` (takes `&PlayerSkills`)
  - `Team cost sums all players in the roster` (takes `&[PlayerSkills]`)
  - `Budget validation passes when team cost is within or equal to numeric limit` (takes `&[PlayerSkills]`)
  - `Budget validation rejects team when cost exceeds numeric limit` (takes `&[PlayerSkills]`)
  - `Budget validation passes for unlimited budget with valid skills` (takes `&[PlayerSkills]`)
  - `Budget validation rejects invalid skills even when budget is unlimited` (takes `&[PlayerSkills]`)
- Added in `specs/architecture/spec.md`:
  - `Application service public API exposes only service-owned types and MatchReplay`
  - `Replacing core engine implementation does not alter ynwa-app-service public contract`

## Impact

- Affected crates/files: `ynwa-core`, `ynwa-repository`, `ynwa-football`, `ynwa-app-service`, `ynwa-app/src-tauri` (compile/test verification only; `dto.rs` continues importing `ynwa_app_service::SkillCostEntry`), `openspec/config.yaml`.
- No changes to match simulation physics, Lua scripting, TOML file formats, or frontend TypeScript/Svelte code.

