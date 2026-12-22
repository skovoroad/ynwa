## MODIFIED Requirements

### Requirement: Acyclic Workspace Crate Dependency Graph

The Rust 2021 Cargo workspace SHALL enforce a strictly acyclic crate graph:
- `ynwa-decisions` -> zero YNWA crates.
- `ynwa-fs-compiler` -> zero YNWA crates.
- `ynwa-replay-format` -> zero YNWA crates.
- `ynwa-fsc` -> `ynwa-fs-compiler`.
- `ynwa-core` -> `ynwa-decisions`.
- `ynwa-recording` -> `ynwa-core`, `ynwa-replay-format`.
- `ynwa-football` -> `ynwa-core` (`ynwa-repository` and `ynwa-recording` allowed in `[dev-dependencies]` only).
- `ynwa-repository` -> `ynwa-core`, `ynwa-fs-compiler`.
- `ynwa-app-service` -> `ynwa-repository`.
- `ynwa-player`, `ynwa-simulator`, and `ynwa-integration-testing` -> `ynwa-core`, `ynwa-football`, `ynwa-recording`, `ynwa-repository`.
- `ynwa-script-tests` -> `ynwa-core`, `ynwa-football`, `ynwa-fs-compiler`; Lua assets and `stdlib.toml` live in `ynwa-scripts/`, and FootballScript teams live in `teams/`.
- `ynwa-app/src-tauri` SHALL live outside the root Cargo workspace (`workspace.exclude`) and depend on `ynwa-app-service` by local path without introducing reverse dependencies into any workspace crate.

#### Scenario: Prohibiting reverse dependencies across layers
- **WHEN** workspace dependencies are resolved by Cargo
- **THEN** lower-level crates (`ynwa-decisions`, `ynwa-fs-compiler`, `ynwa-replay-format`, `ynwa-core`) never depend on recording crates (`ynwa-recording`), sport crates (`ynwa-football`), storage crates (`ynwa-repository`), application service crates (`ynwa-app-service`), or client/test crates (`ynwa-player`, `ynwa-simulator`, `ynwa-integration-testing`, `ynwa-fsc`, `ynwa-app/src-tauri`)

#### Scenario: Standalone FootballScript compiler crate
- **WHEN** `ynwa-fs-compiler` is compiled
- **THEN** it builds with zero dependencies on any other YNWA workspace crate and embeds `ynwa-scripts/stdlib.toml` without requiring runtime access to `ynwa-core`, `ynwa-football`, or `ynwa-decisions`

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

