## MODIFIED Requirements

### Requirement: Acyclic Workspace Crate Dependency Graph

The Rust 2021 Cargo workspace SHALL enforce a strictly acyclic crate graph:
- `ynwa-decisions` -> zero YNWA crates.
- `ynwa-fs-compiler` -> zero YNWA crates.
- `ynwa-tasks` -> `ynwa-fs-compiler`.
- `ynwa-replay-format` -> zero YNWA crates.
- `ynwa-fsc` -> `ynwa-fs-compiler`.
- `ynwa-core` -> `ynwa-decisions`.
- `ynwa-recording` -> `ynwa-core`, `ynwa-replay-format`.
- `ynwa-football` -> `ynwa-core` (`ynwa-repository` and `ynwa-recording` allowed in `[dev-dependencies]` only).
- `ynwa-repository` -> `ynwa-core`, `ynwa-fs-compiler`, `ynwa-tasks`.
- `ynwa-app-service` -> `ynwa-core`, `ynwa-football`, `ynwa-fs-compiler`, `ynwa-recording`, `ynwa-replay-format`, `ynwa-repository`, `ynwa-tasks`.
- `ynwa-player`, `ynwa-simulator`, and `ynwa-integration-testing` -> `ynwa-core`, `ynwa-football`, `ynwa-recording`, `ynwa-repository`.
- `ynwa-script-tests` -> `ynwa-core`, `ynwa-football`, `ynwa-fs-compiler`, `ynwa-tasks`; Lua assets and `stdlib.toml` live in `ynwa-scripts/`, task templates live in `templates/`, and task-based teams live in `teams/`.
- `ynwa-app/src-tauri` SHALL live outside the root Cargo workspace (`workspace.exclude`) and depend only on `ynwa-app-service` and `ynwa-replay-format` by local path without introducing reverse dependencies into any workspace crate or importing engine/simulation/task internals (`ynwa-core`, `ynwa-football`, `ynwa-decisions`, `ynwa-tasks`).

#### Scenario: Prohibiting reverse dependencies across layers
- **WHEN** workspace dependencies are resolved by Cargo
- **THEN** lower-level crates (`ynwa-decisions`, `ynwa-fs-compiler`, `ynwa-tasks`, `ynwa-replay-format`, `ynwa-core`) never depend on recording crates (`ynwa-recording`), sport crates (`ynwa-football`), storage crates (`ynwa-repository`), application service crates (`ynwa-app-service`), or client/test crates (`ynwa-player`, `ynwa-simulator`, `ynwa-integration-testing`, `ynwa-fsc`, `ynwa-app/src-tauri`)

#### Scenario: Standalone FootballScript compiler crate
- **WHEN** `ynwa-fs-compiler` is compiled
- **THEN** it builds with zero dependencies on any other YNWA workspace crate and embeds `ynwa-scripts/stdlib.toml` without requiring runtime access to `ynwa-core`, `ynwa-football`, or `ynwa-decisions`

#### Scenario: Task template crate depends only on compiler crate
- **WHEN** `ynwa-tasks` is compiled
- **THEN** it depends only on `ynwa-fs-compiler` among workspace crates and never pulls `ynwa-core`, `ynwa-football`, `ynwa-repository`, `ynwa-decisions`, or `ynwa-app-service` into its dependency graph

#### Scenario: Standalone FootballScript CLI crate
- **WHEN** `ynwa-fsc` is compiled
- **THEN** it depends only on `ynwa-fs-compiler` among workspace crates and never pulls `ynwa-core`, `ynwa-football`, `ynwa-repository`, or `ynwa-decisions` into its dependency graph

#### Scenario: Standalone replay format crate
- **WHEN** `ynwa-replay-format` is compiled
- **THEN** it builds with zero dependencies on any other YNWA workspace crate and exposes `MatchReplay` presentation types without pulling `ynwa-core`, `ynwa-football`, `ynwa-recording`, `ynwa-decisions`, or `uom` into its dependency graph

#### Scenario: Application service crate isolated from Tauri runtime
- **WHEN** the root Cargo workspace is built or tested (`cargo test`)
- **THEN** `ynwa-app-service` compiles and runs its unit tests without requiring Tauri, WebKitGTK, or GTK system libraries, and `ynwa-app/src-tauri` is excluded from root workspace compilation

### Requirement: Service-Owned Application Service Boundary

`ynwa-app-service` SHALL own async application use-case contracts (`TeamService`, `TaskTemplateService`, `SimulationService`) and all public API types (except `ynwa_replay_format::MatchReplay`), delegating domain math to `ynwa-core`/`ynwa-football`, task validation to `ynwa-tasks`, persistence invariants to `ynwa-repository`, and transport DTOs to client shells. It MUST NOT publicly re-export (`pub use`) or expose types from engine, storage, recording, task, or compiler crates, enabling deployments without engine or compiler crates.

#### Scenario: Application service public API exposes only service-owned types and MatchReplay
- **WHEN** the public surface of `ynwa-app-service` (re-exports, trait signatures, and public data types) is inspected
- **THEN** every public type other than `ynwa_replay_format::MatchReplay` is declared inside `ynwa-app-service`, with zero `pub use` re-exports or public field/parameter/return types from `ynwa-core`, `ynwa-football`, `ynwa-repository`, `ynwa-recording`, `ynwa-decisions`, `ynwa-fs-compiler`, or `ynwa-tasks`

#### Scenario: Replacing core engine implementation does not alter ynwa-app-service public contract
- **WHEN** internal engine or task domain types (such as `ynwa_core::SkillCostEntry`, `ynwa_core::PlayerSkills`, or `ynwa_tasks::TaskTemplate`) are refactored or replaced by a remote implementation of `TeamService`, `TaskTemplateService`, or `SimulationService`
- **THEN** `ynwa-app-service` callers (including `ynwa-app/src-tauri`) continue compiling against the unchanged service-owned contract without depending on or importing engine or task crates

