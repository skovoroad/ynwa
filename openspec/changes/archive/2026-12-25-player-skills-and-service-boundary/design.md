# Design

## Context

`ynwa-core` currently defines `PlayerStatic` as a flat struct combining `name: String` with the five numeric skill rates, while `ynwa-repository` duplicates those five skill fields in `FsPlayerStaticUpdate` and `ynwa-core::skill_budget` accepts `&PlayerStatic` / `&[PlayerStatic]`. Meanwhile, `ynwa-app-service` currently leaks `ynwa_core::SkillCostEntry` via `pub use ynwa_core::SkillCostEntry;`, violating the intended isolation between the application service contract and the simulation engine.

## Goals / Non-Goals

**Goals:**
- Extract a single `PlayerSkills` value struct in `ynwa-core` and reuse it across `PlayerStatic`, `ynwa-core::skill_budget`, and `ynwa-repository` (`FsPlayerStaticUpdate` and rate validation helpers).
- Enforce `skill_budget` immutability at the repository boundary (`FsTeamStorage::save_team`) via a minimal `FsStorageError` so every repository caller is protected while preserving `ServiceError::InvalidInput` vs `ServiceError::Storage` classification.
- Eliminate the `pub use ynwa_core::SkillCostEntry;` leak in `ynwa-app-service` by declaring a service-owned `SkillCostEntry` struct mapped internally from `ynwa_core::SkillCostEntry`, remove redundant `10..=100` validation in `FsTeamService`, and structurally separate pure service contracts (`contracts.rs`) from local engine/storage adapters (`fs_team_service.rs`, `local_simulation_service.rs`).
- Codify the `ynwa-app-service` engine-isolation boundary in `openspec/specs/architecture/spec.md` and `openspec/config.yaml` rule #12 so future changes cannot reintroduce core-type leaks.

**Non-Goals:**
- Changing `ynwa-app-service`'s `PlayerStaticAttributes` to reuse `ynwa_core::PlayerSkills` (explicitly prohibited by the service-owned boundary).
- Adding a dedicated metadata-only read method (`load_team_meta` / `FsTeamMeta`) to the temporary filesystem storage (`FsTeamStorage`): reading via existing `load_team` is acceptable and avoids extra API surface.
- Splitting `ynwa-app-service` into separate contract and local-implementation crates yet (deferred to Stage 2 distributed deployment).
- Changing any TOML schema, IPC JSON shape, or frontend TypeScript code.

## Decisions

### 1. `PlayerSkills` in `ynwa-core::repository` (re-exported from `ynwa-core`)
Define in `ynwa-core/src/repository.rs`:
```rust
/// Five discrete player skill rates (`10..=100`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayerSkills {
    pub reaction_rate: u32,
    pub speed_rate: u32,
    pub tackle_rate: u32,
    pub shot_power: u32,
    pub shot_accuracy: u32,
}

/// Immutable player attributes — independent of tactics or formation.
pub struct PlayerStatic {
    pub name: String,
    pub skills: PlayerSkills,
}
```
Re-export `PlayerSkills` alongside `PlayerStatic` in `ynwa-core/src/lib.rs`.

**Rationale:** `PlayerSkills` is a small `Copy` value type belonging to the core domain. Composing `PlayerStatic { name, skills }` removes field duplication with `FsPlayerStaticUpdate` and lets `ynwa-core::skill_budget` (`player_cost`, `team_cost`, `validate_team_budget`) operate directly on `&PlayerSkills` / `&[PlayerSkills]` without requiring dummy player names.

### 2. Reuse `PlayerSkills` and enforce `skill_budget` immutability in `ynwa-repository`
Update `FsPlayerStaticUpdate` in `ynwa-repository/src/fs_team_storage.rs`:
```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FsPlayerStaticUpdate {
    pub number: u32,
    pub skills: PlayerSkills,
}
```
Simplify `validate_rates` and `validate_discrete_rates` to accept `(number: u32, skills: &PlayerSkills)` instead of 6 positional `u32` parameters; keep `validate_static(data: &PlayerStatic, number: u32)` as a thin wrapper delegating to `validate_rates(number, &data.skills)`.

Introduce a minimal typed error in `ynwa-repository`:
```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FsStorageError {
    InvalidInput(String),
    Storage(String),
}
```
(implementing `Display` and `std::error::Error`) and return `Result<(), FsStorageError>` from `FsTeamStorage::save_team`:
- If `team_dir.join("meta.toml")` already exists, read `MetaTomlDto` and return `Err(FsStorageError::InvalidInput(...))` if `existing.skill_budget != data.skill_budget`.
- If `meta.toml` does not exist yet (initial team creation), allow writing `meta.toml` normally.
- Return `FsStorageError::InvalidInput` for invalid `team_id`, roster size/numbers, or out-of-range static rates, and `FsStorageError::Storage` for filesystem I/O or TOML parse/serialize failures.

**Rationale:** `ynwa-repository` already depends on `ynwa-core` and owns `meta.toml` persistence; enforcing `skill_budget` immutability inside `FsTeamStorage::save_team` protects all repository callers without duplicating the check in `ynwa-app-service` and without adding a new `load_team_meta` API to temporary filesystem storage. `FsTeamService::save_team` maps `FsStorageError::InvalidInput -> ServiceError::InvalidInput` and `FsStorageError::Storage -> ServiceError::Storage`.

### 3. Service-owned `SkillCostEntry` in `ynwa-app-service`
In `ynwa-app-service/src/lib.rs`:
- Remove `pub use ynwa_core::SkillCostEntry;`.
- Declare a service-owned struct:
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SkillCostEntry {
    pub value: u32,
    pub step_cost: u32,
    pub cumulative_cost: u32,
}
```
- Map `skill_cost_table()` entries into `ynwa_app_service::SkillCostEntry` inside `FsTeamService::get_skill_budget_rules()`.
- Update `FsTeamService::save_team` and `save_team_skills` to map `PlayerStaticAttributes` directly to `ynwa_core::PlayerSkills` for `validate_team_budget` and `FsPlayerStaticUpdate`.
- Remove the duplicate `skill_budget` immutability check and the redundant `10..=100` rate loop in `validate_team_for_save` from `FsTeamService::save_team`, delegating immutability to `FsTeamStorage::save_team` (mapped via `FsStorageError -> ServiceError`) and discrete skill/budget validation to `validate_team_budget`.
- Keep `PlayerStaticAttributes` strictly service-owned.
- Split `ynwa-app-service/src/lib.rs` into internal modules behind a thin `lib.rs` facade (preserving all existing `ynwa_app_service::*` public paths):
  - `src/contracts.rs`: all service traits, request/response structs, `ALLOWED_SKILL_BUDGETS`, `SkillCostEntry`, `SkillBudgetRules`, and `ServiceError`, importing only `std`, `async_trait`, and `ynwa_replay_format::MatchReplay` (zero engine/storage/recording/compiler imports).
  - `src/fs_team_service.rs`: `FsTeamService`, `player_handlers_from_source`, FS-to-contract conversions, and `fs_team_service_tests.rs`.
  - `src/local_simulation_service.rs`: `LocalSimulationConfig`, `LocalSimulationService`, local runner/compiler wiring, and `simulation_service_tests.rs`.
  - `src/handlers.rs`: shared private `player_source_from_handlers` conversion so `fs_team_service` and `local_simulation_service` do not import each other.
  - `src/roster_validation.rs`: shared private `validate_roster_numbers` used by `FsTeamService::save_team_skills` (which requires exactly 11 players) and `LocalSimulationService::check_team` (which must reject malformed rosters upfront even when the preamble has syntax errors, before `assemble_team` fail-fast preamble handling).

**Rationale:** Preserves binary/source independence of `ynwa-app-service`'s public contract from `ynwa-core` and makes the contract boundary structurally visible in `contracts.rs` ahead of Stage 2 distributed deployments where clients or web backends run on machines without engine crates. `ynwa-app/src-tauri/src/dto.rs` already references `ynwa_app_service::SkillCostEntry`, so IPC serialization stays unchanged.

### 4. Strengthen documentation and project rules
- Add the `Service-Owned Application Service Boundary` requirement to `openspec/specs/architecture/spec.md` (via delta spec in this change).
- Update rule #12 in `openspec/config.yaml` to remain a general architectural rule referencing `openspec/specs/architecture/spec.md` for crate responsibilities and boundaries, prohibiting public API / `pub use` leaks across layers, and requiring explicit boundary checks during both planning (`proposal`/`design`) and implementation (`apply`/`verify`).

## Risks / Trade-offs

- **Touch radius of `PlayerStatic` field access:** Changing `PlayerStatic` to `{ name, skills }` requires updating field accesses in `ynwa-football/src/lib.rs`, `ynwa-repository/src/fs_team_storage.rs`, `ynwa-app-service/src/lib.rs`, and their tests. All are compiler-checked in Rust (`cargo test --workspace`), so missed sites cannot compile silently.
- **Explicit mapping in `ynwa-app-service`:** Mapping `ynwa_core::SkillCostEntry -> ynwa_app_service::SkillCostEntry` adds ~5 lines of boilerplate, which is an intentional trade-off to prevent engine-type leaks across the service boundary.

## Test Strategy

1. **Core skill budget (`ynwa-core/src/skill_budget_tests.rs`):**
   - Update parameterized `player_cost`, `team_cost`, and `validate_team_budget` tests to pass `&PlayerSkills` / `&[PlayerSkills]` directly, verifying all valid discrete values, invalid skill error propagation, capped budget pass/overflow, and unlimited budget behavior.
   - Traces to: `skill-budget` (`Player and Team Cost Aggregation`, `Standalone Team Budget Validation`).
2. **Repository & sport integration (`ynwa-repository/src/fs_team_storage_tests.rs`, `ynwa-repository/src/fs_compiled_team_repository_tests.rs`, `ynwa-football/src/lib.rs`):**
   - Update fixtures to construct `PlayerStatic { name, skills: PlayerSkills { .. } }` and `FsPlayerStaticUpdate { number, skills: PlayerSkills { .. } }`, verifying `save_team_skills`, rate validation, and `FootballWorldBuilder` team loading remain intact.
   - Add tests verifying `FsTeamStorage::save_team` allows creating a new team with any valid `skill_budget`, rejects mutating `skill_budget` on an existing team with `FsStorageError::InvalidInput` without modifying files, and reports I/O or corrupted `meta.toml` failures as `FsStorageError::Storage`.
   - Traces to: `skill-budget` and existing `core-simulation` / `desktop-app` contracts.
3. **Application service boundary (`ynwa-app-service/src/fs_team_service_tests.rs`, `ynwa-app/src-tauri/src/commands_tests.rs`):**
   - Verify `get_skill_budget_rules()` returns service-owned `ynwa_app_service::SkillCostEntry` values matching the 10-entry progressive table, `save_team` / `save_team_skills` validate budgets using `PlayerSkills` without dummy names, and `save_team` preserves `ServiceError::InvalidInput` on `skill_budget` mutation via `FsStorageError` mapping.
   - Verify `ynwa-app-service/src/lib.rs` has zero `pub use` re-exports from engine/storage/compiler crates and `ynwa-app/src-tauri` compiles and passes tests without importing `ynwa-core`.
   - Traces to: `architecture` (`Service-Owned Application Service Boundary`).

