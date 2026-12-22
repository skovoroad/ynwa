# Proposal

## Why

The desktop client can now select two teams in `MatchSetupModal`, and the engine already provides the presentation-ready `MatchReplay` format and single-pass `ReplaySampler`, but `SimulationService` is still an unimplemented stub and clicking "Начать матч" performs no action. Implementing local batch simulation alongside the 2D tactical match playback screen completes the end-to-end match loop for Stage 1 and lets us verify live simulations visually as well as programmatically.

## What Changes

- **Backend local batch simulation (`ynwa-app-service`):**
  - **BREAKING** Simplify `SimulationRequest` to `{ team_a_id, team_b_id }` and replace the empty `SimulationReplay` placeholder with `ynwa_replay_format::MatchReplay` so the client boundary never carries internal engine knobs (`duration`, `timestep`, `seed`, `temperature`).
  - Implement `LocalSimulationService` over `FsCompiledTeamRepository`, `FootballWorldBuilder`, and `ynwa_recording::ReplaySampler` (20 Hz), running the CPU-bound simulation on a blocking worker thread (`tokio::task::spawn_blocking`) with default match config (`duration = 120s`, `timestep = 1/60`, `temperature = 0.7`, random `seed`) injectable via a configuration struct for deterministic/fast tests.
  - Extend `ServiceError` with structured simulation/compilation failure variants.
- **Tauri IPC and wiring (`ynwa-app/src-tauri`):**
  - Update `resolve_teams_dir` fallback from `./teams` to the temporary `CARGO_MANIFEST_DIR`-relative `../../teams` path (keeping the `YNWA_TEAMS_DIR` override) so `npm run tauri dev` works without env vars.
  - Wire `LocalSimulationService` into `AppState` (passing the temporary repo-relative preambles path via `CARGO_MANIFEST_DIR`, documented as temporary until simulation moves to the server) and expose the async `run_match` IPC command returning `MatchReplay` or structured `ApiErrorDto` (adding `SIMULATION_ERROR`).
- **Frontend API, navigation, and 2D match playback screen (`ynwa-app`):**
  - Add typed `src/api/simulation.ts` (`runMatch`) and TypeScript `MatchReplay` DTO definitions in `src/api/types.ts` (preserving the web-portable `src/api/` boundary).
  - Add screen navigation (`home` ↔ `match`) in `App.svelte` and connect "Начать матч" in `MatchSetupModal` to open `MatchScreen` with the selected Home and Away teams.
  - Implement `MatchScreen` with four layout zones:
    - **Top toolbar (`46px`):** TV scoreboard strictly in the top-left corner (Home red kit / Away blue kit, `display_name`, live score from `ReplayEvent::StatsSnapshot`, match clock) with the "МАТЧ ЗАВЕРШЁН" badge placed right next to the scoreboard; "Выход" button in the top-right corner. No `Tactic/Realistic` toggle and no Editor button.
    - **Main middle area:** left 2D tactical `<canvas>` occupying 100% of the middle height with zero outer stage margins, rendering regulation markings from `header.zones`, the `40×26` tactical grid with `1..40` / `A..Z` labels, small internal goal padding, and pixel-art runners and ball (ignoring `ball.y_cm`); right empty auxiliary panel (`flex: 1; min-width: 0`) reserved for future stats, collapsing down to `0 px` on narrow windows before the pitch shrinks proportionally.
    - **Bottom controls:** single state-aware play button (`Подготовка...` disabled while loading → `▶ Старт` → `⏸ Пауза` / `▶ Продолжить` → `↺ Повтор`) and a non-interactive time progress bar (no forward or backward scrubbing in this change).
  - **Lifecycle, error recovery, and exit confirmation:** entering `MatchScreen` starts paused while `run_match` runs in the background; frame `0` renders once ready; playback runs at `1x` with linear frame interpolation and `Space` play/pause/replay shortcut; simulation failures open a styled error modal whose dismissal leaves the user on `MatchScreen` where clicking the Start button retries `run_match`; clicking "Выход" always opens a styled exit confirmation modal, and exiting or restarting discards any stale in-flight response.
- **Dense automated test coverage:** Rust unit and integration tests for `LocalSimulationService` and IPC error/command translation; Vitest unit/component tests for `runMatch`, replay interpolation/score lookup, responsive pitch sizing math, and all `MatchScreen` state transitions; Playwright E2E tests covering full Home → MatchSetup → MatchScreen flows (loading, pause/play/`Space`, completion/replay, error modal + retry, exit confirmation, narrow-window collapse).

## Capabilities

### New Capabilities

<!-- No new top-level capability is introduced; this change extends `architecture` and `desktop-app`. -->

### Modified Capabilities

- `architecture`:
  - Modifies `Acyclic Workspace Crate Dependency Graph` to permit `ynwa-app-service` to depend on `ynwa-core`, `ynwa-football`, `ynwa-recording`, `ynwa-replay-format`, and `ynwa-repository`, and `ynwa-app/src-tauri` to depend on `ynwa-app-service` and `ynwa-replay-format`.
- `desktop-app`:
  - Replaces `Async Batch Simulation Service Contract` with `Local Batch Simulation Service` (`SimulationRequest { team_a_id, team_b_id }` returning `MatchReplay`), adding scenarios `Executing local batch simulation into MatchReplay` and `Reporting team loading or compilation failures as structured errors`.
  - Replaces `Match Team Selection Modal` with `Match Team Selection and Launch`, updating the launch scenario to `Starting match navigates to the Match screen and closing works via all exit controls`.
  - Modifies `Teams Directory Resolution` scenario `Resolving teams directory from environment or default` to fall back to the repository `teams` directory resolved via `CARGO_MANIFEST_DIR` instead of `./teams`.
  - Adds `IPC Match Simulation Command` with scenario `Running a match through the run_match IPC command`.
  - Adds `Match Playback Screen Layout and Responsive Pitch Geometry` with scenarios:
    - `Top toolbar places scoreboard and full-time badge on the left and Exit on the right without camera or editor controls`
    - `Pitch occupies full middle height while auxiliary right panel collapses to zero before pitch shrinks`
    - `Pitch renders zones from MatchReplay header with 40x26 grid, coordinates, and fixed team kit colors`
  - Adds `Match Playback Lifecycle, Loading, Error Recovery, and Exit Confirmation` with scenarios:
    - `Match starts paused during background loading and renders frame 0 once ready`
    - `Playing at 1x speed updates clock, non-interactive progress bar, live score, and full-time replay state`
    - `Space toggles play, pause, and replay without triggering during loading or open modals`
    - `Simulation error displays a styled error modal and retries via the Start button`
    - `Exit button always opens a styled confirmation modal and discards in-flight simulation on confirm`

## Impact

- `ynwa-app-service`: adds dependencies on `ynwa-core`, `ynwa-football`, `ynwa-recording`, `ynwa-replay-format`, `tokio`; replaces `UnimplementedSimulationService` / `SimulationReplay` with `LocalSimulationService` and `MatchReplay`.
- `ynwa-app/src-tauri`: adds `ynwa-replay-format` dependency, `ApiErrorCode::SimulationError` in `dto.rs`, and `commands::run_match` in `commands.rs`/`lib.rs`.
- `ynwa-app`: adds `src/api/simulation.ts`, `MatchReplay` types in `src/api/types.ts`, match playback logic/renderers/modals/screen components, i18n copy in `src/i18n/ru.ts`, styles in `src/styles/match.css`, and Vitest + Playwright E2E test suites.
