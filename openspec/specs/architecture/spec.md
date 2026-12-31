# Architecture Specification

## Purpose

Defines the Cargo workspace crate topology, strict acyclic dependency boundaries, hybrid parallel-array entity model, immutable-config versus mutable-state separation, synchronous poll simulation lifecycle, centralized randomness/journaling ownership, and SI base-unit serialization contracts for the YNWA simulation engine.

## Requirements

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

### Requirement: Sport, Storage, and UI Isolation of Core Engine

`ynwa-core` SHALL remain strictly sport-agnostic, storage-agnostic, codec/I/O-agnostic, and UI-agnostic. It MUST NOT contain football-specific concepts (goals, corners, throw-ins, match duration), filesystem team loaders, file or byte-stream recording codecs, or rendering dependencies. Sport rules MUST reside in `ynwa-football`, recording serialization and `MatchReplay` projection in `ynwa-recording`, filesystem persistence in `ynwa-repository`, and desktop visualization in `ynwa-player`.

#### Scenario: Adding or modifying sport-specific rules
- **WHEN** a football rule, pitch zone, or set-piece transition is added or changed
- **THEN** all changes are confined to `ynwa-football` and `ynwa-core` compiles unchanged without sport-specific symbols

#### Scenario: Loading teams via repository abstraction
- **WHEN** `ynwa-football` assembles a match `World`
- **THEN** team definitions are fetched exclusively through the `ynwa_core::repository::TeamRepository` trait without coupling to filesystem storage

#### Scenario: Recording codecs live outside core engine
- **WHEN** callers read or write JSON Lines `Record` files or project a simulation into `MatchReplay`
- **THEN** they use `ynwa-recording`, while `ynwa-core` retains only the in-memory `Record`, `RecordHeader`, `RecordFooter`, and `JournalSink` types without file or byte-stream codec modules

### Requirement: JSON-Only Boundary Around Decision Engine

`ynwa-decisions` SHALL be a standalone, game-agnostic Lua execution crate with zero dependencies on `ynwa-core` or `ynwa-football`. All configuration (`static_data`, preambles, scripts), per-tick state (`context`), and returned decisions MUST cross the `ynwa-core` <-> `ynwa-decisions` boundary exclusively as `serde_json::Value`.

#### Scenario: Invoking Lua decisions from core
- **WHEN** `ynwa-core` initializes or queries `ynwa-decisions`
- **THEN** domain types are serialized to and parsed from `serde_json::Value` inside `ynwa-core` without exposing domain structs to `ynwa-decisions`

### Requirement: Immutable GameConfig vs Mutable GameState Separation

`Game` SHALL separate match-invariant configuration (`GameConfig`, exposed read-only via `Game::config()`) from tick-mutable runtime state (`GameState`). `GameConfig` MUST NOT be mutated after `Game` creation, and both `GameConfig` and `GameState` MUST support deterministic `serde` serialization and equality comparison.

#### Scenario: Partition of invariant configuration and mutable match state
- **WHEN** systems inspect or update a `Game` during a simulation step
- **THEN** `game.config()` provides read-only pitch geometry, static entity definitions, and Lua preambles, while `game.state` holds mutable elapsed time, stage, entity kinematics/decisions, per-team and per-player `StatSet` counters (defaulting missing keys to `0.0`), and set-piece restart state

### Requirement: Parallel-Array Entity Indexing and Atomic State Replacement

Entity definitions and runtime states SHALL use `1:1` parallel `Vec` arrays indexed in `O(1)` by global `player_index` (`Team::A` at `0..N_a`, `Team::B` at `N_a..N_a + N_b`) without external ECS crates or a shared entity trait (`RefereeDef`/`RefereeState` are currently unsimulated structural stubs). Full state replacement via `Game::apply_state` MUST validate structural consistency against `GameConfig` atomically.

#### Scenario: Atomic rejection of inconsistent state snapshot
- **WHEN** `Game::apply_state(state)` receives a snapshot incompatible with `GameConfig` (mismatched parallel-array lengths, out-of-bounds ball possessor index, or stats referencing a team absent from config)
- **THEN** it returns `Err` and leaves the existing `GameState` completely unmodified

### Requirement: Synchronous Poll Loop and Centralized RNG/Journal Ownership

`World` SHALL advance simulation strictly via synchronous caller polling (`World::step(&mut self, timestep: f32)`) without internal threads, timers, or event loops. `Game` MUST own the sole randomness source `Box<dyn RngManager>` and a pluggable `Box<dyn JournalSink>` (defaulting to a zero-overhead no-op sink); simulation systems MUST NOT hold private RNG instances.

#### Scenario: Single-platform deterministic execution
- **WHEN** two `World` instances with identical `GameConfig`, initial `GameStage`, and seeded `RngManager` execute the same `timestep` sequence on the same platform
- **THEN** both instances produce identical `GameState` snapshots and identical `JournalEvent` streams

### Requirement: SI Base-Unit Dimensional Quantities

Spatial and kinematic quantities in `ynwa-core` and `ynwa-football` SHALL use typed `uom` physical quantities (`Length`, `Velocity`, `Angle`) serialized in SI base units (`meter`, `meter_per_second`, `radian`), converting to raw `f32` only at JSON, TOML, or screen-rendering boundaries.

#### Scenario: Base SI unit serialization round-trip
- **WHEN** `Point3D`, `Velocity3D`, `Length`, or `Angle` values inside `GameConfig`, `GameState`, or `JournalEvent` are serialized and deserialized via `serde`
- **THEN** their numeric magnitudes represent `meter`, `meter_per_second`, and `radian` without unit-conversion drift

### Requirement: Web-Portable Frontend API Boundary

The frontend in `ynwa-app/` SHALL isolate all backend transport calls behind a typed `src/api/` module so UI components (`.svelte`) never import `@tauri-apps/api` or call `invoke` directly, and core user flows MUST NOT depend on Tauri-specific OS APIs (native file dialogs, filesystem paths, or OS window menus), preserving portability to a plain web SPA.

#### Scenario: UI components communicate only through the frontend API layer
- **WHEN** a `.svelte` component queries or mutates backend data
- **THEN** it calls typed async functions from `src/api/` without importing `@tauri-apps/api`, so switching transport from Tauri `invoke` to HTTP `fetch` requires changes only inside `src/api/`

### Requirement: IPC DTO and Structured Error Translation Boundary

`ynwa-app/src-tauri` SHALL translate `ynwa-app-service` types and `ServiceError` into transport DTOs (`*Dto` in `src/dto.rs`) and `ApiErrorDto { code, message }` via exhaustive Rust matching. Until type codegen (`ts-rs` / `tauri-specta`) is adopted, `src-tauri/src/dto.rs` and `ynwa-app/src/api/types.ts` SHALL document this manual Rust ↔ TypeScript sync boundary in code comments, and the frontend SHALL fall back safely on unknown error codes.

#### Scenario: Exhaustive Rust error translation to structured IPC DTO
- **WHEN** a `ServiceError` crosses the `ynwa-app/src-tauri` IPC boundary
- **THEN** it is mapped exhaustively to `ApiErrorDto` with a `SCREAMING_SNAKE_CASE` `code` and `message` without leaking internal service types

#### Scenario: Frontend fallback on unknown IPC error code
- **WHEN** the frontend receives an error whose `code` is unrecognized or unstructured
- **THEN** it displays a safe localized fallback error message without crashing

### Requirement: Service-Owned Application Service Boundary

`ynwa-app-service` SHALL own async application use-case contracts (`TeamService`, `TaskTemplateService`, `SimulationService`) and all public API types (except `ynwa_replay_format::MatchReplay`), delegating domain math to `ynwa-core`/`ynwa-football`, task validation to `ynwa-tasks`, persistence invariants to `ynwa-repository`, and transport DTOs to client shells. It MUST NOT publicly re-export (`pub use`) or expose types from engine, storage, recording, task, or compiler crates, enabling deployments without engine or compiler crates.

#### Scenario: Application service public API exposes only service-owned types and MatchReplay
- **WHEN** the public surface of `ynwa-app-service` (re-exports, trait signatures, and public data types) is inspected
- **THEN** every public type other than `ynwa_replay_format::MatchReplay` is declared inside `ynwa-app-service`, with zero `pub use` re-exports or public field/parameter/return types from `ynwa-core`, `ynwa-football`, `ynwa-repository`, `ynwa-recording`, `ynwa-decisions`, `ynwa-fs-compiler`, or `ynwa-tasks`

#### Scenario: Replacing core engine implementation does not alter ynwa-app-service public contract
- **WHEN** internal engine or task domain types (such as `ynwa_core::SkillCostEntry`, `ynwa_core::PlayerSkills`, or `ynwa_tasks::TaskTemplate`) are refactored or replaced by a remote implementation of `TeamService`, `TaskTemplateService`, or `SimulationService`
- **THEN** `ynwa-app-service` callers (including `ynwa-app/src-tauri`) continue compiling against the unchanged service-owned contract without depending on or importing engine or task crates
