# Proposal

## Why

YNWA currently has only a temporary macroquad viewer (`ynwa-player`) and CLI tools, with no foundation for the target desktop application described in `context/arch/mvp-roadmap.md` (Stage 1, item 1). Establishing the Tauri v2 application shell, isolated async service layer (`TeamService`, `SimulationService`), and Home screen now creates the architectural boundary needed so later stages (SQLite, CRUD server, simulation server, auth) swap service implementations without rewriting UI or IPC contracts.

## What Changes

- Add a pure-Rust application service crate `ynwa-app-service` to the root Cargo workspace:
  - Define an async `TeamService` trait returning opaque `team_id` and `display_name` (`TeamSummary`) and implement `FsTeamService` backed by `ynwa_repository::FsTeamStorage`.
  - Define the async `SimulationService` trait interface and minimal batch request/replay contract types (no simulation runner implementation in this change).
- Add the Tauri v2 desktop application under `ynwa-app/`:
  - Exclude `ynwa-app/src-tauri` from the root Cargo workspace `members` so core and service crates build and test without Linux WebKitGTK/GTK dependencies.
  - Wire `AppState` holding `Arc<dyn TeamService>` and `Arc<dyn SimulationService>` (IPC commands and serialization DTOs will be added in Stage 1 item 2 when the UI first queries teams).
  - Resolve the teams directory from `YNWA_TEAMS_DIR` with `./teams` as default.
- Build the thin frontend in `ynwa-app/` using Vite + Svelte + TypeScript (with Vitest and Playwright):
  - Render the Home screen matching `context/prototypes/index.html` (`Football::Code` branding, pixel-art tactical pitch illustration, "Мои команды", "Матч", and "Как играть"; omitting the prototype team-count badge and prototype toggle button).
  - Implement the 4-slide "Как играть" guide modal (slide navigation via buttons, indicator dots, and `ArrowLeft`/`ArrowRight`; closing via close button, confirm button, `Escape`, or backdrop click).
  - Keep "Мои команды" and "Матч" button clicks as no-ops in this change.

## Capabilities

### New Capabilities
- `desktop-app`: Layered desktop application shell (`ynwa-app-service` async `TeamService`/`SimulationService` traits, Tauri v2 shell with `AppState` and teams directory configuration, Home screen, and the "Как играть" guide modal).

### Modified Capabilities
- `architecture`: Extend the Cargo workspace crate dependency graph to include `ynwa-app-service` in workspace members and `ynwa-app/src-tauri` as an excluded Tauri shell crate depending on `ynwa-app-service`.

### Spec Scenarios Added or Modified
- `architecture` (modified):
  - Updates `Acyclic Workspace Crate Dependency Graph` to cover `ynwa-app-service` and `ynwa-app/src-tauri`.
  - Adds scenario `Application service crate isolated from Tauri runtime`.
- `desktop-app` (new):
  - `Listing teams with opaque identifiers` (via `FsTeamService`).
  - `Handling missing or unreadable teams directory`.
  - `Simulation service contract exists without execution in shell stage`.
  - `Resolving teams directory from environment or default`.
  - `Home screen displays prototype layout`.
  - `Primary navigation buttons perform no action in shell stage`.
  - `Opening and navigating the How-to-Play guide modal`.
  - `Closing the How-to-Play guide modal`.

## Impact

- Root `Cargo.toml`: adds `ynwa-app-service` to `workspace.members` and `ynwa-app/src-tauri` to `workspace.exclude`.
- New crate `ynwa-app-service/` depending on `ynwa-repository`.
- New directory `ynwa-app/` containing Vite + Svelte + TypeScript frontend (`package.json`, `vite.config.ts`, `playwright.config.ts`, `src/`, `e2e/`) and Tauri v2 shell (`src-tauri/`).
- No changes to `ynwa-core`, `ynwa-football`, `ynwa-decisions`, `ynwa-fs-compiler`, `ynwa-repository`, `ynwa-player`, or `ynwa-simulator`.
