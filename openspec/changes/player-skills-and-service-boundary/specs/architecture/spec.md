## ADDED Requirements

### Requirement: Service-Owned Application Service Boundary

`ynwa-app-service` SHALL own every type exposed in its public API (traits, parameters, return types, errors), with `ynwa_replay_format::MatchReplay` as the sole shared presentation contract. It MUST NOT publicly re-export (`pub use`) or expose types from `ynwa-core`, `ynwa-football`, `ynwa-repository`, `ynwa-recording`, `ynwa-decisions`, or `ynwa-fs-compiler`, enabling distributed deployments on hosts without engine crates.

#### Scenario: Application service public API exposes only service-owned types and MatchReplay
- **WHEN** the public surface of `ynwa-app-service` (re-exports, trait signatures, and public data types) is inspected
- **THEN** every public type other than `ynwa_replay_format::MatchReplay` is declared inside `ynwa-app-service`, with zero `pub use` re-exports or public field/parameter/return types from `ynwa-core`, `ynwa-football`, `ynwa-repository`, `ynwa-recording`, `ynwa-decisions`, or `ynwa-fs-compiler`

#### Scenario: Replacing core engine implementation does not alter ynwa-app-service public contract
- **WHEN** internal core engine types (such as `ynwa_core::SkillCostEntry` or `ynwa_core::PlayerSkills`) are refactored or replaced by a remote implementation of `TeamService` / `SimulationService`
- **THEN** `ynwa-app-service` callers (including `ynwa-app/src-tauri`) continue compiling against the unchanged service-owned contract without depending on or importing engine crates
