# Design

## Context

See [proposal.md](proposal.md) for motivation and scope.

Currently the workspace contains engine, compiler, repository (`FsTeamStorage`, `FsCompiledTeamRepository`), CLI simulator (`ynwa-simulator`), and a temporary macroquad viewer (`ynwa-player`). There is no desktop application layer, no async service facade, and no Tauri shell. An interactive HTML/CSS/JS prototype exists in `context/prototypes/index.html` and defines the visual language for the Home screen and the 4-slide "Как играть" guide modal.

## Goals / Non-Goals

**Goals:**
- Introduce a pure-Rust application service crate (`ynwa-app-service`) in the root Cargo workspace with async `TeamService` and `SimulationService` traits.
- Keep `ynwa-app-service` independent of Tauri, WebKitGTK, and GTK so `cargo test` and `cargo clippy` in the root workspace remain fast and headless-friendly.
- Stand up the Tauri v2 shell (`ynwa-app/src-tauri`, excluded from root `Cargo.toml`) wired to `ynwa-app-service` via `AppState` and teams directory resolution.
- Stand up the thin Vite + Svelte + TypeScript frontend (`ynwa-app/`) rendering the Home screen and the 4-slide "Как играть" guide modal, covered by both Vitest component tests and Playwright browser E2E tests.

**Non-Goals:**
- Implementing Tauri IPC commands and serialization DTOs (`dto.rs`) or frontend IPC wrappers (deferred to Stage 1 item 2 when the UI first queries teams).
- Implementing `SimulationService` match execution (deferred to Stage 1 item 3).
- Implementing team selection modals, match setup, match playback, or team editor (deferred to Stage 1 items 2–8).
- Displaying a team count badge on the "Мои команды" button (intentionally omitted from the product UI).
- SQLite storage, PostgreSQL CRUD server, simulation server, authentication, or Dockerization.

## Decisions

### 1. Separate `ynwa-app-service` crate in root workspace vs embedding services in `src-tauri`
- **Decision:** Create `ynwa-app-service` in root `workspace.members` depending only on `ynwa-repository`.
- **Rationale:** Keeps domain/application service contracts and unit tests runnable via standard `cargo test` without WebKitGTK/GTK dependencies, and avoids polluting `ynwa-core` or `ynwa-repository` with application-level async facades.
- **Alternative considered:** Putting `TeamService` and `SimulationService` inside `ynwa-app/src-tauri` — rejected because every unit test for service logic would require Tauri and Linux GUI libraries.

### 2. Exclude `ynwa-app/src-tauri` from root `Cargo.toml` (`workspace.exclude`)
- **Decision:** Add `ynwa-app/src-tauri` to `workspace.exclude` and reference `ynwa-app-service` via local path (`path = "../../ynwa-app-service"`).
- **Rationale:** Preserves headless `cargo test --workspace` and `cargo clippy --workspace` on Linux machines/CI without `webkit2gtk-4.1` / `gtk+-3.0`, while `npm run tauri dev` and `npm run tauri build` inside `ynwa-app/` work natively with `src-tauri/Cargo.toml`.
- **Alternative considered:** Including `src-tauri` in `workspace.members` — rejected because it forces GTK/WebKitGTK on every workspace build.

### 3. Frontend stack: Vite + Svelte 5 + TypeScript (with Vitest + Playwright)
- **Decision:** Use Vite + Svelte + TypeScript in `ynwa-app/` (`npm` build-time only; `dist/` bundled into the native Tauri binary on `tauri build`), with Vitest + `@testing-library/svelte` for fast unit/component tests and Playwright for real-browser interaction tests.
- **Rationale:** Compact, readable templates for non-frontend reviewers, automatic DOM-to-state sync for upcoming editors and statistics tables without late-migration tech debt, static typing across the Tauri IPC DTO boundary, and early Playwright setup validated on the "Как играть" modal before `<canvas>` screens arrive.
- **Alternatives considered:**
  - Vanilla TS + Vite: lower initial syntax, but manual DOM synchronization grows error-prone in the team editor and tables.
  - Static HTML/JS (`withGlobalTauri`, no `npm`): loses TypeScript DTO checking and complicates integrating a code editor in Stage 1 item 6.
  - React + TS: higher review overhead (JSX/hooks boilerplate) for this project's needs.

### 4. Async trait design in `ynwa-app-service`
- **Decision:** Use `async_trait` for `TeamService` and `SimulationService` so `Arc<dyn TeamService>` and `Arc<dyn SimulationService>` are dyn-compatible for Tauri `State`:
  - `TeamSummary { pub team_id: String, pub display_name: String }`
  - `TeamService::list_teams(&self) -> Result<Vec<TeamSummary>, ServiceError>`
  - `FsTeamService` wraps `FsTeamStorage` and delegates `list_teams` directly inside the `async fn`, keeping `ynwa-app-service` runtime-agnostic (no `tokio` dependency in Stage 1) while preserving the `async` signature for Stage 4 HTTP clients.
  - `SimulationRequest { pub team_a_id: String, pub team_b_id: String, pub duration_seconds: f32, pub timestep: f32, pub seed: Option<u64>, pub temperature: f32 }`
  - `SimulationReplay` — minimal placeholder struct in Stage 1 item 1 (zero dependency on `ynwa-core`; its presentation-level frame stream + events schema will be added in the match serialization step prior to playback, keeping the client shell decoupled from `ynwa_core::Record`).
  - `SimulationService::run_match(&self, request: SimulationRequest) -> Result<SimulationReplay, ServiceError>`
  - `UnimplementedSimulationService` returns `Err(ServiceError::NotImplemented(...))` in Stage 1 item 1 so `AppState` holds a concrete `Arc<dyn SimulationService>` from day one.

### 5. Teams directory configuration & `AppState` in `ynwa-app/src-tauri`
- **Decision:** Keep a pure helper `resolve_teams_dir(env_value: Option<&str>) -> PathBuf` in `ynwa-app/src-tauri/src/config.rs` (returns `PathBuf::from("./teams")` when `None` or whitespace/empty, otherwise `PathBuf::from(val)`), easily unit-tested without mutating process env.
- **Decision:** Register `AppState { team_service: Arc<dyn TeamService>, simulation_service: Arc<dyn SimulationService> }` in Tauri's managed state. Defer `#[tauri::command]` handlers, IPC DTOs (`dto.rs`), and frontend `invoke` wrappers to Stage 1 item 2 (YAGNI, since the Home screen performs no backend queries in Stage 1 item 1).

### 6. Home screen, "Как играть" modal, and lightweight i18n scaffolding
- **Decision:** Port design tokens (`tokens.css`), shared button/modal styles (`components.css`), and Home/Guide styles (`screens.css`) from `context/prototypes/css/` into `ynwa-app/src/`.
- **Structure:** `App.svelte` renders `HomeScreen.svelte` (header `Football::Code`, `HeroPitchSvg.svelte`, "Мои команды", "Матч", "Как играть" — omitting `#home-team-count` and `#btn-proto-toggle-teams`) and `HowToPlayModal.svelte` (4 slides ported from `context/prototypes/index.html`, managed by a single `slideIndex` state in `0..4`, resetting to `0` on open, handling `ArrowLeft`/`ArrowRight`/`Escape` and backdrop clicks). Clicking "Мои команды" or "Матч" is a no-op in Stage 1 item 1.
- **Decision (i18n):** Store all user-facing UI strings (Home buttons, modal labels, and the 4 guide slides) in a zero-dependency typed dictionary `ynwa-app/src/i18n/ru.ts` re-exported from `ynwa-app/src/i18n/index.ts`, rather than hardcoding Russian literals directly in `.svelte` templates. Adding additional locales (e.g., `en.ts` typed against `typeof ru`) and a language switcher later requires no component refactoring or external i18n library migration.

## Test strategy

All Rust unit tests live in companion `*_tests.rs` files per project code style:
- **`ynwa-app-service/src/fs_team_service_tests.rs`** (traces to `desktop-app`: *Async Team Service with Opaque Identifiers*):
  - Multi-case test on a temp directory with teams containing `meta.toml` and teams without `meta.toml` -> verifies sorted `Vec<TeamSummary>` with distinct `team_id` and `display_name` (Scenario: *Listing teams with opaque identifiers*).
  - Empty teams directory -> returns `Ok(vec![])`.
  - Nonexistent teams directory -> returns `Err(ServiceError::Storage(...))` without panicking (Scenario: *Handling missing or unreadable teams directory*).
- **`ynwa-app-service/src/simulation_service_tests.rs`** (traces to `desktop-app`: *Async Batch Simulation Service Contract*):
  - Verifies `UnimplementedSimulationService` behind `Arc<dyn SimulationService>` compiles, accepts `SimulationRequest`, and returns `Err(ServiceError::NotImplemented(_))` (Scenario: *Simulation service contract exists without execution in shell stage*).
- **`ynwa-app/src-tauri/src/config_tests.rs`** (traces to `desktop-app`: *Teams Directory Resolution*):
  - Parameterized cases for `resolve_teams_dir`: `None` -> `./teams`, `Some("")` -> `./teams`, `Some("   ")` -> `./teams`, `Some("/custom/teams")` -> `/custom/teams` (Scenario: *Resolving teams directory from environment or default*).
- **Frontend unit/component tests (`ynwa-app/src/components/*.test.ts` via Vitest + `@testing-library/svelte`)** (traces to `desktop-app`: *Home Screen Layout*, *How-to-Play Guide Modal*):
  - `HomeScreen.test.ts`: verifies `Football::Code` header, pitch SVG, three menu buttons ("Мои команды", "Матч", "Как играть"), and no-op clicks on "Мои команды" and "Матч".
  - `HowToPlayModal.test.ts`: verifies opening on slide 1 (`1 / 4`, Prev disabled), navigating forward/backward via buttons, indicator dots, and `ArrowLeft`/`ArrowRight`, boundary clamping (Next disabled on slide 4), closing via `✕`, confirm button, `Escape`, and backdrop click, and resetting to slide 1 on reopen.
- **Browser E2E tests (`ynwa-app/e2e/home.spec.ts` via Playwright)** (traces to `desktop-app`: *Home Screen Layout*, *How-to-Play Guide Modal*):
  - Runs against the Vite dev server in a real headless browser: verifies Home screen visibility and layout, verifies "Мои команды" and "Матч" produce no modal/navigation, opens "Как играть", steps through all 4 slides with buttons and keyboard (`ArrowRight`/`ArrowLeft`), closes with `Escape` and backdrop click, and confirms reset to slide 1 on reopen.
- **Build & workspace isolation verification** (traces to `architecture`: *Application service crate isolated from Tauri runtime*):
  - `cargo test` and `cargo clippy --all-targets` in the repository root succeed without `webkit2gtk-4.1` / `gtk+-3.0`.
  - `npm run check`, `npm test`, `npm run test:e2e`, and `npm run build` in `ynwa-app/` succeed cleanly.

## Risks / Trade-offs

- **Linux system libraries required for `src-tauri`** -> `ynwa-app/src-tauri` requires `libwebkit2gtk-4.1-dev` and related Tauri v2 Linux packages on the host. Mitigation: `ynwa-app-service` and the Vite + Svelte frontend build and test independently; `src-tauri` compilation/launch is verified once packages are installed.
- **Two `Cargo.lock` files (root + `ynwa-app/src-tauri`)** -> Changes to `ynwa-app-service` public API are not compiled by root `cargo test` against `src-tauri`. Mitigation: explicit `cargo check --manifest-path ynwa-app/src-tauri/Cargo.toml` step in tasks and future CI.
- **Playwright browser binary download** -> Running Playwright requires installing Chromium (`npx playwright install chromium`). Mitigation: document installation in `ynwa-app/` setup task.
