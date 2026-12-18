# Tasks

## 1. Workspace & `ynwa-app-service` Crate

- [ ] 1.1 Add `ynwa-app-service` to root `Cargo.toml` `workspace.members` and `ynwa-app/src-tauri` to `workspace.exclude`, scaffold `ynwa-app-service/Cargo.toml` and `src/lib.rs` with stub types (`TeamSummary`, `ServiceError`, `TeamService`, `FsTeamService`, `SimulationRequest`, `SimulationReplay`, `SimulationService`, `UnimplementedSimulationService`), and verify `cargo check -p ynwa-app-service` compiles
- [ ] 1.2 [Red] Write failing unit tests in `ynwa-app-service/src/fs_team_service_tests.rs` covering sorted team listing with opaque `team_id` / `display_name` (with and without `meta.toml`), empty directory, and missing directory error, and verify `cargo test -p ynwa-app-service` fails on stubs
- [ ] 1.3 [Green] Implement `FsTeamService` over `ynwa_repository::FsTeamStorage` and verify `cargo test -p ynwa-app-service` passes all `fs_team_service_tests`
- [ ] 1.4 [Red] Write failing unit test in `ynwa-app-service/src/simulation_service_tests.rs` verifying `Arc<dyn SimulationService>` with `UnimplementedSimulationService` returns `Err(ServiceError::NotImplemented(_))`, and verify `cargo test -p ynwa-app-service` fails on stub
- [ ] 1.5 [Green] Implement `SimulationService` trait, request/replay types, and `UnimplementedSimulationService`, and verify `cargo test -p ynwa-app-service` and `cargo clippy -p ynwa-app-service --all-targets` pass with zero warnings

## 2. Tauri v2 Shell (`ynwa-app/src-tauri`)

- [ ] 2.1 Scaffold `ynwa-app/src-tauri` (`Cargo.toml`, `tauri.conf.json`, `build.rs`, `capabilities/default.json`, `src/lib.rs`, `src/main.rs`, `src/config.rs`) depending on `ynwa-app-service` by local path, with a stub for `resolve_teams_dir` and `AppState` (`Arc<dyn TeamService>`, `Arc<dyn SimulationService>`), and verify `cargo check --manifest-path ynwa-app/src-tauri/Cargo.toml` compiles
- [ ] 2.2 [Red] Write failing unit tests in `ynwa-app/src-tauri/src/config_tests.rs` for `resolve_teams_dir` (`None`, `Some("")`, `Some("   ")` -> `./teams`; `Some("/custom/teams")` -> `/custom/teams`), and verify `cargo test --manifest-path ynwa-app/src-tauri/Cargo.toml config` fails
- [ ] 2.3 [Green] Implement `resolve_teams_dir` and Tauri builder wiring with managed `AppState` in `ynwa-app/src-tauri/src/`, and verify `cargo test --manifest-path ynwa-app/src-tauri/Cargo.toml` and `cargo clippy --manifest-path ynwa-app/src-tauri/Cargo.toml --all-targets` pass

## 3. Thin Frontend (`ynwa-app/` — Vite + Svelte + TypeScript)

- [ ] 3.1 Initialize Vite + Svelte + TypeScript + Vitest + Playwright project in `ynwa-app/` (`package.json`, `tsconfig.json`, `vite.config.ts`, `playwright.config.ts`, `index.html`, `src/main.ts`, `src/i18n/ru.ts`, `src/i18n/index.ts`, stub `src/App.svelte`, `src/components/HomeScreen.svelte`, `src/components/HowToPlayModal.svelte`) and verify `npm install` and Chromium browser setup (`npx playwright install chromium`) succeed
- [ ] 3.2 [Red] Write failing Vitest component tests in `ynwa-app/src/components/HomeScreen.test.ts` verifying `Football::Code` header, pixel-art pitch SVG, three menu buttons ("Мои команды", "Матч", "Как играть"), and no-op clicks on "Мои команды" and "Матч"; verify `npm test` fails
- [ ] 3.3 [Green] Port design tokens/styles (`tokens.css`, Home screen styles from `components.css` and `screens.css`) from `context/prototypes/css/`, populate Home labels in `src/i18n/ru.ts`, implement `HeroPitchSvg.svelte` and `HomeScreen.svelte` reading strings from `src/i18n`, and verify `HomeScreen.test.ts` passes
- [ ] 3.4 [Red] Write failing Vitest component tests in `ynwa-app/src/components/HowToPlayModal.test.ts` covering opening on slide 1 (`1 / 4`, Prev disabled), navigating slides via buttons, indicator dots, and `ArrowLeft`/`ArrowRight`, clamping at slide 4 (Next disabled), closing via `✕`, confirm button, `Escape`, and backdrop click, and resetting to slide 1 on reopen; verify `npm test` fails
- [ ] 3.5 [Green] Populate the 4 guide slides and modal labels in `src/i18n/ru.ts`, implement `HowToPlayModal.svelte` (ported from `context/prototypes/index.html`, reading strings from `src/i18n`), wire it into `App.svelte` / `HomeScreen.svelte`, and verify `npm test`, `npm run check`, and `npm run build` pass
- [ ] 3.6 [Red] Write Playwright E2E test suite in `ynwa-app/e2e/home.spec.ts` covering Home screen rendering, no-op clicks on "Мои команды" and "Матч", and full "Как играть" modal interaction (open, button/keyboard navigation across all 4 slides, close via `Escape` and backdrop click, reset on reopen), and verify `npm run test:e2e` executes against Vite dev server
- [ ] 3.7 [Green] Fix any layout/keyboard/focus issues surfaced by Playwright and verify `npm run test:e2e` passes cleanly

## 4. End-to-End Integration Verification

- [ ] 4.1 Run `cargo test`, `cargo clippy --all-targets`, and `cargo fmt --check` in the repository root and verify the workspace builds and passes completely isolated from Tauri/WebKitGTK
- [ ] 4.2 Run `npm run tauri dev` in `ynwa-app/` against `./teams` (and with `YNWA_TEAMS_DIR` overridden) and verify the desktop window launches displaying the Home screen, working "Как играть" guide modal, and no-op "Мои команды" / "Матч" buttons
