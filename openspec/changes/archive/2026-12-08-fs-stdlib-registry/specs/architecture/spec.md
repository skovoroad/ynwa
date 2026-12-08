## MODIFIED Requirements

### Requirement: Acyclic Workspace Crate Dependency Graph

The Rust 2021 Cargo workspace SHALL enforce a strictly acyclic crate graph:
- `ynwa-decisions` -> zero YNWA crates.
- `ynwa-fs-compiler` -> zero YNWA crates.
- `ynwa-core` -> `ynwa-decisions`.
- `ynwa-football` -> `ynwa-core` (`ynwa-repository` allowed in `[dev-dependencies]` only).
- `ynwa-repository` -> `ynwa-core`.
- `ynwa-player`, `ynwa-simulator`, and `ynwa-integration-testing` -> `ynwa-core`, `ynwa-football`, `ynwa-repository`.
- `ynwa-script-tests` -> `ynwa-core`, `ynwa-football`, `ynwa-fs-compiler`; Lua assets and `stdlib.toml` live in `ynwa-scripts/` and `teams/`.

#### Scenario: Prohibiting reverse dependencies across layers
- **WHEN** workspace dependencies are resolved by Cargo
- **THEN** lower-level crates (`ynwa-decisions`, `ynwa-fs-compiler`, `ynwa-core`) never depend on sport crates (`ynwa-football`), storage crates (`ynwa-repository`), or client/test crates (`ynwa-player`, `ynwa-simulator`, `ynwa-integration-testing`)

#### Scenario: Standalone FootballScript compiler crate
- **WHEN** `ynwa-fs-compiler` is compiled
- **THEN** it builds with zero dependencies on any other YNWA workspace crate and embeds `ynwa-scripts/stdlib.toml` without requiring runtime access to `ynwa-core`, `ynwa-football`, or `ynwa-decisions`

