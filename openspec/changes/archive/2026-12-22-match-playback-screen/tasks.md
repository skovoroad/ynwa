# Tasks

## 1. Local Batch Simulation Service (`ynwa-app-service`)

- [x] 1.1 Red: Update `ynwa-app-service/Cargo.toml` dependencies (`ynwa-core`, `ynwa-football`, `ynwa-recording`, `ynwa-replay-format`, `tokio`), narrow `SimulationRequest` to `{ team_a_id, team_b_id }`, switch `SimulationService::run_match` to return `ynwa_replay_format::MatchReplay`, add `ServiceError::Simulation(String)` and a `todo!()` stub for `LocalSimulationService` + `LocalSimulationConfig`, and write failing tests in `ynwa-app-service/src/simulation_service_tests.rs` covering normal/mirror batch simulation, deterministic seed repeatability, and parameterized failure cases (missing team A, missing team B, invalid team script/TOML, missing preambles dir). Verify `cargo test -p ynwa-app-service` compiles and fails (red).
- [x] 1.2 Green: Implement `LocalSimulationService` (compiling teams via `FsCompiledTeamRepository`, building `World` via `FootballWorldBuilder`, running `ReplaySampler` at `20 Hz` inside `tokio::task::spawn_blocking`) and remove `UnimplementedSimulationService` / `SimulationReplay`. Verify `cargo test -p ynwa-app-service` passes (green).

## 2. Tauri `run_match` IPC and Wiring (`ynwa-app/src-tauri`)

- [x] 2.1 Red: Add `ynwa-replay-format` dependency to `ynwa-app/src-tauri/Cargo.toml`, add `todo!()` stubs for `ApiErrorCode::SimulationError`, `RunMatchRequestDto`, and `commands::run_match`, update `config_tests.rs` to assert the `CARGO_MANIFEST_DIR`-relative default `../../teams` fallback, and write failing parameterized tests in `dto_tests.rs` (exhaustive `ServiceError` -> `ApiErrorDto` serialization including `SIMULATION_ERROR`) and `commands_tests.rs` (`run_match` delegation returning `MatchReplay` or `ApiErrorDto`). Verify `cargo test --manifest-path ynwa-app/src-tauri/Cargo.toml` fails (red).
- [x] 2.2 Green: Update `resolve_teams_dir` fallback in `config.rs` (with temporary-solution comment), implement `ApiErrorCode::SimulationError`, `RunMatchRequestDto`, and `commands::run_match`, and wire `LocalSimulationService` (with temporary `CARGO_MANIFEST_DIR`-relative preambles path and explanatory comment) + `commands::run_match` in `ynwa-app/src-tauri/src/lib.rs`. Verify `cargo test --manifest-path ynwa-app/src-tauri/Cargo.toml` passes (green).

## 3. Frontend Simulation API and Pure Playback/Layout Modules (`ynwa-app/src/api`, `src/match`)

- [x] 3.1 Red: Add `MatchReplay` TypeScript types and `SIMULATION_ERROR` to `ynwa-app/src/api/types.ts`, create `src/api/simulation.ts` stub, and write failing Vitest tests in `src/api/simulation.test.ts` verifying `runMatch(teamAId, teamBId)` invokes `'run_match'` with `{ request: { team_a_id, team_b_id } }` and propagates structured/unstructured errors unchanged. Verify `npm test -- src/api/simulation.test.ts` fails (red).
- [x] 3.2 Green: Implement `runMatch` in `ynwa-app/src/api/simulation.ts`. Verify `npm test -- src/api/simulation.test.ts` passes (green).
- [x] 3.3 Red: Create `src/match/replay.ts` stub and write failing parameterized Vitest tests in `src/match/replay.test.ts` covering `sampleReplayAt` (clamping `< 0` and `>= duration_ms`, exact frame hits, linear mid-interval interpolation, single-frame replay, `ball_owner` propagation for possessed vs free ball, facing direction when moving vs stationary, ignoring `ball.y_cm`), `scoreAt` (initial `0:0`, step-function `StatsSnapshot` updates across timestamps), and `formatClock` (`00:00`, sub-minute, multi-minute rounding). Verify `npm test -- src/match/replay.test.ts` fails (red).
- [x] 3.4 Green: Implement `sampleReplayAt`, `scoreAt`, and `formatClock` in `src/match/replay.ts`. Verify `npm test -- src/match/replay.test.ts` passes (green).
- [x] 3.5 Red: Create `src/match/layout.ts` stub and write failing parameterized Vitest tests in `src/match/layout.test.ts` covering `computePitchSize` across wide 16:9 viewports (pitch fills 100% height, positive right panel width), exact collapse threshold (right panel width = 0, pitch = 100% height), narrow viewports (right panel = 0, pitch shrinks proportionally to fit width without overflow), and zero/tiny container bounds. Verify `npm test -- src/match/layout.test.ts` fails (red).
- [x] 3.6 Green: Implement `computePitchSize` in `src/match/layout.ts`. Verify `npm test -- src/match/layout.test.ts` passes (green).
- [x] 3.7 Red: Create `src/match/sprites.ts` and `src/match/renderer2d.ts` stubs and write failing Vitest tests in `src/match/renderer2d.test.ts` (using a mocked 2D canvas context) verifying empty-pitch rendering while loading, canonical `Z`-horizontal / `X`-vertical coordinate projection, zone-driven markings (`Rectangle`, `Circle`, `Arc`, `Point`, left/right `goal`), `40×26` grid and `1..40`/`A..Z` labels, fixed Home red / Away blue kit colors (plus GK contrast colors), and ball rendering anchored at the owner's feet (offset along `dir`) when `ball_owner !== null` versus free ball `(x_cm, z_cm)` when `ball_owner === null`. Verify `npm test -- src/match/renderer2d.test.ts` fails (red).
- [x] 3.8 Green: Implement `src/match/sprites.ts` and `src/match/renderer2d.ts` (pixel-art runners, ball ignoring `ball.y_cm`, zone-based pitch markings, `40×26` tactical grid, edge labels, and goal nets). Verify `npm test -- src/match/renderer2d.test.ts` passes (green).

## 4. Screen Navigation, Match Playback UI, and Styled Modals (`ynwa-app/src/components`)

- [x] 4.1 Red: Add match playback i18n keys to `ynwa-app/src/i18n/ru.ts` and update `MatchSetupModal.test.ts` + add `App.test.ts` failing tests asserting that clicking "Начать матч" emits `{ homeTeam, awayTeam }`, closes the modal, and transitions `App.svelte` from Home to `MatchScreen`, and exiting returns to Home. Verify `npm test -- MatchSetupModal.test.ts App.test.ts` fails (red).
- [x] 4.2 Green: Wire `onstart` in `MatchSetupModal.svelte` and `HomeScreen.svelte`, and implement `home` ↔ `match` screen state in `App.svelte` with a minimal `MatchScreen.svelte` mount. Verify `npm test -- MatchSetupModal.test.ts App.test.ts` passes (green).
- [x] 4.3 Red: Write failing Vitest component tests in `src/components/MatchScreen.test.ts` (using `data-testid` selectors and `messages` from `src/i18n/`) covering:
  - 4-zone layout: top-left scoreboard + full-time badge slot beside scoreboard, top-right Exit button, no camera toggle and no editor button, empty right auxiliary panel, non-interactive progress bar (pointer clicks do not alter playback time);
  - paused-on-entry background loading (`Подготовка...` disabled → frame `0` rendered + `▶ Старт` enabled while still paused);
  - `1x` playback with mocked rAF/time updating clock, progress bar, live score from `StatsSnapshot`, full-time badge beside scoreboard + `↺ Повтор`, and replay restart from `00:00`;
  - `Space` shortcut toggling play/pause/replay when ready and ignored during loading or while any modal is open;
  - styled error modal on `SIMULATION_ERROR` and unknown errors (dismissible via button, `Escape`, backdrop), returning to `MatchScreen` with Start enabled, and retrying `runMatch` on Start click;
  - styled exit confirmation modal always shown on Exit (in loading, paused, playing, finished, and error states): Cancel (button, `Escape`, backdrop) keeps the current state and does not restart an in-flight `runMatch` (which still settles normally into ready or error); Confirm returns to Home and discards both late resolves and late rejects of in-flight requests (including mid-retry);
  - mid-load exit followed immediately by launching a second match in `App.test.ts`: stale first-match resolve/reject arriving before or after the second match is ignored;
  - window resize during `loading` redraws the empty pitch without errors.
  Verify `npm test -- MatchScreen.test.ts` fails (red).
- [x] 4.4 Green: Implement `MatchScreen.svelte`, `MatchErrorModal.svelte`, `ExitMatchModal.svelte`, and match screen styles in `src/styles/match.css` (full-height pitch with zero outer margins, `flex: 1; min-width: 0` empty right panel, top-left scoreboard + adjacent `МАТЧ ЗАВЕРШЁН`, top-right `Выход`, bottom controls). Verify `npm test -- MatchScreen.test.ts` passes (green).

## 5. Playwright E2E Coverage (`ynwa-app/e2e`)

- [x] 5.1 Red: Extend `ynwa-app/e2e/tauri-mock.ts` to support mocking `run_match` (with configurable delay, `MatchReplay` payload, sequential responses for retry, and structured errors) and write failing Playwright tests in `ynwa-app/e2e/match-playback.spec.ts` covering:
  - Home -> MatchSetupModal -> MatchScreen background loading, paused frame `0`, play/pause via button and `Space`, live score update, full-time badge beside scoreboard, and replay restart;
  - simulation failure styled error modal -> dismiss -> retry via Start button -> successful playback;
  - exit confirmation modal (cancel mid-load keeping the same in-flight request until ready, confirm mid-load discarding late resolve/reject, and mid-load exit followed by starting a second match);
  - responsive geometry on wide (`1280×720`) vs narrow (`900×720`) viewports verifying full-height pitch + positive right panel on wide viewport and `0 px` right panel + proportionally shrunk pitch on narrow viewport.
  Verify `npm run test:e2e -- match-playback.spec.ts` fails before mock/UI integration is finalized (red) or passes once wired.
- [x] 5.2 Green: Ensure `e2e/tauri-mock.ts`, existing `e2e/match-setup.spec.ts` (updating the previous "start is a no-op" expectation to match navigation), and `e2e/match-playback.spec.ts` all pass cleanly. Verify `npm run test:e2e` passes (green).

## 6. Final Verification

- [x] 6.1 Run full workspace and frontend quality gates: `cargo test`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check`, `cargo test --manifest-path ynwa-app/src-tauri/Cargo.toml`, `cargo clippy --manifest-path ynwa-app/src-tauri/Cargo.toml --all-targets -- -D warnings`, and inside `ynwa-app/`: `npm run check`, `npm test`, `npm run test:e2e`. Confirm zero failures and zero warnings.

