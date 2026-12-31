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
- `ynwa-utils` (hosting the `ynwa-simulator` and `ynwa-replay` binaries) -> `ynwa-core`, `ynwa-football`, `ynwa-recording`, `ynwa-replay-format`, `ynwa-repository`.
- `ynwa-integration-testing` -> `ynwa-core`, `ynwa-football`, `ynwa-recording`, `ynwa-repository`.
- `ynwa-script-tests` -> `ynwa-core`, `ynwa-football`, `ynwa-fs-compiler`, `ynwa-tasks`; system Lua assets and `stdlib.toml` live in `ynwa-scripts/`. Local `teams/` and `templates/` directories hold temporary application data (to be moved out of the repository / into a database) rather than specified source code.
- `ynwa-app/src-tauri` SHALL live outside the root Cargo workspace (`workspace.exclude`) and depend only on `ynwa-app-service` and `ynwa-replay-format` by local path without introducing reverse dependencies into any workspace crate or importing engine/simulation/task internals (`ynwa-core`, `ynwa-football`, `ynwa-decisions`, `ynwa-tasks`).

#### Scenario: Prohibiting reverse and cross-layer dependencies
- **WHEN** workspace dependencies are resolved by Cargo
- **THEN** every crate depends strictly on the allowed lower-layer crates listed above: standalone crates (`ynwa-decisions`, `ynwa-fs-compiler`, `ynwa-replay-format`) have zero YNWA dependencies, `ynwa-tasks` and `ynwa-fsc` depend only on `ynwa-fs-compiler`, `ynwa-player` is absent from the workspace, `ynwa-utils` provides both `ynwa-simulator` and `ynwa-replay`, and no lower-level crate depends on higher-level recording, sport, storage, service, or utility/test crates

#### Scenario: Application service crate isolated from Tauri runtime
- **WHEN** the root Cargo workspace is built or tested (`cargo test`)
- **THEN** `ynwa-app-service` compiles and runs its unit tests without requiring Tauri, WebKitGTK, or GTK system libraries, and `ynwa-app/src-tauri` is excluded from root workspace compilation

### Requirement: Sport, Storage, and UI Isolation of Core Engine

`ynwa-core` SHALL remain strictly sport-agnostic, storage-agnostic, codec/I/O-agnostic, and UI-agnostic. It MUST NOT contain football-specific concepts (goals, corners, throw-ins, match duration), filesystem team loaders, file or byte-stream recording codecs, or rendering dependencies. Sport rules MUST reside in `ynwa-football`, recording serialization and `MatchReplay` projection in `ynwa-recording`, filesystem persistence in `ynwa-repository`, and visualization in `ynwa-app` (including `ynwa-app/dev-replay/` reusing `ynwa-app/src/match/`).

#### Scenario: Adding or modifying sport-specific rules
- **WHEN** a football rule, pitch zone, or set-piece transition is added or changed
- **THEN** all changes are confined to `ynwa-football` and `ynwa-core` compiles unchanged without sport-specific symbols

#### Scenario: Loading teams via repository abstraction
- **WHEN** `ynwa-football` assembles a match `World`
- **THEN** team definitions are fetched exclusively through the `ynwa_core::repository::TeamRepository` trait without coupling to filesystem storage

#### Scenario: Recording codecs live outside core engine
- **WHEN** callers read or write JSON Lines `Record` files or project a simulation into `MatchReplay`
- **THEN** they use `ynwa-recording`, while `ynwa-core` retains only the in-memory `Record`, `RecordHeader`, `RecordFooter`, and `JournalSink` types without file or byte-stream codec modules
