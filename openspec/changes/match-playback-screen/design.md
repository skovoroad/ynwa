# Design

## Context

Stage 1 items 1–3 delivered the Tauri shell (`ynwa-app/src-tauri`), `FsTeamService` (`ynwa-app-service`), the Home screen, `HowToPlayModal`, `MatchSetupModal`, and the presentation replay crates (`ynwa-replay-format` + `ynwa-recording::ReplaySampler`). However, `SimulationService` is still backed by `UnimplementedSimulationService` with an empty `SimulationReplay` stub, `src-tauri` exposes only `list_teams`, and `ynwa-app/src/App.svelte` has no screen routing.

This change closes the Stage 1 match loop by implementing `LocalSimulationService`, exposing `run_match` over Tauri IPC, and building the 2D tactical `MatchScreen` with paused-on-entry background loading, responsive full-height pitch geometry, and styled error/exit modals.

## Goals / Non-Goals

**Goals:**
- Implement `LocalSimulationService` in `ynwa-app-service` with a narrow client request contract (`{ team_a_id, team_b_id }`) returning `ynwa_replay_format::MatchReplay`.
- Keep the CPU-bound simulation off the async runtime thread via `tokio::task::spawn_blocking`.
- Keep `ynwa-app/src-tauri` decoupled from engine internals (`ynwa-core`, `ynwa-football`), depending only on `ynwa-app-service` and the zero-YNWA-dep `ynwa-replay-format`.
- Keep frontend components web-portable by isolating `run_match` in `src/api/simulation.ts` and separating pure replay math/rendering helpers from Svelte UI state.
- Deliver dense, deterministic, locale-independent automated test coverage across Rust unit/integration tests, Vitest unit/component tests, and Playwright E2E tests.

**Non-Goals:**
- Forward or backward timeline scrubbing, keyboard seek (`←`/`→`), or playback speed controls (deferred to a follow-up change).
- 3D/Realistic camera, team editor navigation, or populated match statistics panel.
- Ball height visualization (`ball.y_cm` is ignored in 2D tactical view).
- Binary/compressed network replay transport (Stage 5).

## Decisions

### 1. Narrow `SimulationRequest` and Configurable `LocalSimulationService`
- **Decision:** Replace `SimulationRequest` with `{ team_a_id: String, team_b_id: String }` and replace `SimulationReplay` with `ynwa_replay_format::MatchReplay` directly as the return type of `SimulationService::run_match`. Internal parameters (`duration_seconds = 120.0`, `timestep = 1.0 / 60.0`, `temperature = 0.7`, `seed = None`, `sample_rate_hz = 20`) live in a `LocalSimulationConfig` struct passed to `LocalSimulationService::with_config(...)` (with `LocalSimulationService::new(teams_dir, preambles_dir)` using production defaults).
- **Rationale:** The client must never know about `seed`, `temperature`, or `timestep`. Keeping them in `LocalSimulationConfig` preserves a clean future HTTP contract (Stage 6) while allowing fast, deterministic Rust tests (e.g., 1–2s seeded matches).
- **Execution:** `LocalSimulationService::run_match` moves paths, config, and team IDs into `tokio::task::spawn_blocking`, compiles teams via `FsCompiledTeamRepository`, builds `World` via `FootballWorldBuilder`, steps until `elapsed_time >= duration_seconds` calling `ReplaySampler::sample` after each step, and finishes via `ReplaySampler::finish`.

### 2. Temporary Repo-Relative Paths and IPC Error Surface
- **Decision:** Do not introduce a new environment variable for Lua preambles in `config.rs`; instead, pass `Path::new(env!("CARGO_MANIFEST_DIR")).join("../../ynwa-scripts/preambles")` when constructing `LocalSimulationService` in `ynwa-app/src-tauri/src/lib.rs`, and update `resolve_teams_dir` fallback in `config.rs` to `Path::new(env!("CARGO_MANIFEST_DIR")).join("../../teams")` (keeping `YNWA_TEAMS_DIR` override), both documented with inline comments as temporary local-storage/local-simulation paths. Add `ServiceError::Simulation(String)` mapped to `ApiErrorCode::SimulationError` (`"SIMULATION_ERROR"`). Add `#[tauri::command] pub async fn run_match(request: RunMatchRequestDto, state: State<'_, AppState>) -> Result<MatchReplay, ApiErrorDto>`.
- **Rationale:** Anchoring both default paths to `CARGO_MANIFEST_DIR` makes `npm run tauri dev` work out of the box from `ynwa-app/src-tauri/` without requiring environment variables. `MatchReplay` already derives `Serialize`/`Deserialize` in `ynwa-replay-format` with zero engine dependencies, so returning it directly avoids duplicate DTO mirroring in Rust while `ynwa-app/src/api/types.ts` mirrors the JSON contract for TypeScript.

### 3. Screen Navigation and Match Lifecycle State Machine
- **Decision:** Introduce a lightweight screen union in `App.svelte` (`{ kind: 'home' } | { kind: 'match'; homeTeam: TeamSummary; awayTeam: TeamSummary }`). `MatchSetupModal` emits `onstart({ homeTeam, awayTeam })`, which closes the modal and switches `App.svelte` to `MatchScreen`.
- **State machine inside `MatchScreen` (modeled cleanly with explicit phase + playback state):**
  - `loadState`: `'loading' | 'ready' | 'error'`
  - `playbackState`: `'paused' | 'playing' | 'finished'`
  - `requestCounter` guards against stale responses: every `loadSimulation()` call and unmount/exit increments `requestCounter`; settling promises with mismatched IDs are silently discarded.
  - On mount: `loadState = 'loading'`, `playbackState = 'paused'`, trigger `runMatch`.
  - On success: store `replay`, set `playTimeMs = 0`, `loadState = 'ready'`, `playbackState = 'paused'`, render frame `0`.
  - On failure: set `loadState = 'error'`, `playbackState = 'paused'`, open styled `MatchErrorModal` with localized message (mapped from `ApiErrorCode` or fallback). Closing the modal leaves `loadState = 'error'` with the Start button enabled; clicking Start triggers `loadSimulation()` again.
  - Clicking the primary button:
    - `loadState === 'loading'` → disabled (`Подготовка...`)
    - `loadState === 'error'` → retries `loadSimulation()` (`▶ Старт`)
    - `loadState === 'ready' && playbackState === 'paused'` → starts/resumes (`▶ Старт` when `playTimeMs === 0`, `▶ Продолжить` when `playTimeMs > 0`)
    - `loadState === 'ready' && playbackState === 'playing'` → pauses (`⏸ Пауза`)
    - `loadState === 'ready' && playbackState === 'finished'` → resets `playTimeMs = 0` and plays (`↺ Повтор`)
  - `Space` keydown handler calls `event.preventDefault()` and triggers the same toggle only when `loadState === 'ready'` and neither `errorModalOpen` nor `exitConfirmOpen` is true.
  - Clicking "Выход" always opens styled `ExitMatchModal` (Escape/backdrop/Cancel closes modal; Confirm stops rAF, invalidates `requestCounter`, and navigates back to `home`).

### 4. Pure Playback Engine, Score Lookup, and 2D Tactical Renderer
- **Decision:** Split pure logic into testable TypeScript modules under `ynwa-app/src/match/`:
  - `replay.ts`:
    - `sampleReplayAt(replay, playTimeMs)`: binary-searches `frames` for bracketing frames `[i, i+1]`, linearly interpolates player `(x_cm, z_cm)` and ball `(x_cm, z_cm)`, preserves `ball_owner` from the leading bracketing frame (so transitions stay discrete rather than blended), derives runner facing direction (`dir: 1 | -1`) and running phase from frame-to-frame horizontal displacement (defaulting to `+1` for Home / `-1` for Away when stationary), and clamps cleanly at `0` and `duration_ms`.
    - `scoreAt(replay, playTimeMs)`: binary-searches `events` (`StatsSnapshot`) for the last snapshot with `timestamp_ms <= playTimeMs` and returns `[homeScore, awayScore]` (`Math.floor(stats["score"] ?? 0)`).
    - `formatClock(ms)`: formats `MM:SS` deterministically.
  - `layout.ts`:
    - `computePitchSize(availW, availH, fieldWidthCm, fieldLengthCm)`: computes exact canvas CSS dimensions `{ width, height, padX, padY, pitchW, pitchH }` where the canvas aspect ratio preserves the regulation pitch (`length_cm / width_cm ≈ 40/26`) plus small internal padding for goals (`goal_depth`) and `1..40`/`A..Z` coordinate labels. Given `availW` and `availH` of `.match-main`:
      - `height = Math.min(availH, availW / totalAspect)`
      - `width = height * totalAspect`
      - Left `.match-stage` wraps the canvas tightly (`padding: 0`, `width: ${width}px`, centered vertically if `height < availH`); right `.match-sidebar` uses `flex: 1; min-width: 0; overflow: hidden`, so it absorbs all remaining width on wide viewports, collapses smoothly to `0 px` as the viewport narrows, and only after reaching `0 px` does `availW / totalAspect < availH` shrink the pitch proportionally.
  - `renderer2d.ts` + `sprites.ts`:
    - Maps canonical engine coordinates to horizontal canvas: `Z ∈ [0..length_cm]` → left-to-right (`Team A` defends left goal, `Team B` defends right goal); `X ∈ [0..width_cm]` → top-to-bottom.
    - Draws mowed stadium turf stripes, `40×26` tactical grid and `1..40`/`A..Z` edge labels, and regulation markings directly from `header.zones` (`Rectangle`, `Circle`, `Arc`, `Point`, plus left/right `goal` pixel nets). When `replay` is `null` (loading state), renders the empty regulation pitch at default `40×26` proportions.
    - Draws pixel-art runners (Home red `#ef4444`, Away blue `#38bdf8`, GK `#1` contrast colors `#eab308` / `#10b981`) and pixel-art ball (ignoring `ball.y_cm`). When `ball_owner !== null`, the ball is anchored to the owning player's interpolated position and offset slightly ahead at their feet along `dir` so the runner sprite does not obscure the ball; when `ball_owner === null`, the ball is drawn at its own interpolated `(x_cm, z_cm)` position.

### 5. Top Toolbar Layout
- **Decision:** Keep `.match-toolbar` at `46px` height with `justify-content: space-between`:
  - Left `.toolbar-group`: `.tv-scoreboard` (flush top-left, showing Home red kit bar + `display_name`, `scoreA : scoreB`, Away `display_name` + blue kit bar, clock) immediately followed by the `МАТЧ ЗАВЕРШЁН` badge when `playbackState === 'finished'`.
  - Right `.toolbar-group`: `Выход` button (`btn-ghost btn-ucl-back`) only.
  - No `Tactic/Realistic` toggle, no `✎ Редактор` button.

## Risks / Trade-offs

- **Local simulation latency in debug builds:** A 120-second match (7,200 steps with Lua) can take a few seconds in unoptimized debug builds. Running it in `spawn_blocking` keeps the UI responsive, and paused-on-entry background loading hides part of the wait naturally.
- **Large JSON payload over Tauri IPC:** A 120-second 20 Hz `MatchReplay` has ~2,401 frames (~600 KB–1 MB JSON). Deserialization in WebView takes tens of milliseconds, well within Stage 1 tolerance; binary + compressed transport is already planned for Stage 5.
- **Manual Rust ↔ TypeScript DTO sync:** `MatchReplay` types are mirrored in `ynwa-app/src/api/types.ts` with a boundary comment pointing to `ynwa-replay-format/src/lib.rs`, matching the existing `dto.rs` ↔ `types.ts` convention.

## Test strategy

Every layer has targeted unit, integration, and end-to-end tests tracing directly to spec requirements and scenarios:

1. **Rust `ynwa-app-service` (`simulation_service_tests.rs`):**
   - *Valid batch simulation (normal + mirror match):* `LocalSimulationService::with_config` with a short deterministic config (e.g., `duration = 1.0s`, fixed `seed`) against real teams in `teams/` and `ynwa-scripts/preambles` verifies `header` dimensions/zones/teams/players, `frames[0].timestamp_ms == 0`, final frame at `header.duration_ms`, 20 Hz sampling cadence, and initial `StatsSnapshot` at `0` (traces to `Async Batch Simulation Service Contract` / `Executing local batch simulation into MatchReplay`).
   - *Parameterized error cases:* missing team A, missing team B, broken FootballScript/TOML team in `TempDir`, and missing preambles directory all return `Err(ServiceError::Simulation(_))` without panicking (traces to `Reporting team loading or compilation failures as structured errors`).
   - *Deterministic seed repeatability:* two runs with the same seed produce identical `MatchReplay` (validates testability and `LocalSimulationConfig`).
2. **Rust `ynwa-app/src-tauri` (`config_tests.rs`, `dto_tests.rs`, `commands_tests.rs`):**
   - *Parameterized `resolve_teams_dir`:* `None`, `Some("")`, `Some("   ")` → `Path::new(env!("CARGO_MANIFEST_DIR")).join("../../teams")`; `Some("/custom/teams")` → `/custom/teams` (traces to `Teams Directory Resolution`).
   - *Exhaustive `ApiErrorDto` translation:* `ServiceError::Storage`, `ServiceError::Simulation`, `ServiceError::NotImplemented` serialize to `STORAGE_ERROR`, `SIMULATION_ERROR`, `NOT_IMPLEMENTED` (traces to `IPC Match Simulation Command` & `architecture` IPC boundary).
   - *`run_match` command delegation:* verifies `run_match` delegates `{ team_a_id, team_b_id }` to mock `SimulationService` and returns serialized `MatchReplay` or `ApiErrorDto` (traces to `Running a match through the run_match IPC command`).
3. **Frontend pure logic unit tests (Vitest: `src/api/simulation.test.ts`, `src/match/replay.test.ts`, `src/match/layout.test.ts`):**
   - *`runMatch` API wrapper:* verifies exact `invoke('run_match', { request: { team_a_id, team_b_id } })` call and error propagation (traces to `IPC Match Simulation Command` & web-portability).
   - *`sampleReplayAt`, `scoreAt`, `formatClock` (parameterized):* boundary times (`< 0`, `0`, mid-interval interpolation, exact frame timestamp, `>= duration_ms`), single-frame replay, `ball_owner` propagation (possessed vs free ball), empty/multiple `StatsSnapshot` score transitions, stationary vs moving runner facing direction, `ball.y_cm` ignored (traces to `Playing at 1x speed...` and `Pitch renders zones...`).
   - *`renderer2d.ts` (mocked 2D canvas context):* empty-pitch loading render, canonical `Z`-horizontal / `X`-vertical projection, zone-driven markings, `40×26` grid/labels, fixed Home/Away/GK kit colors, and ball placement at owner's feet (offset along `dir`) when `ball_owner !== null` versus free ball coordinates when `ball_owner === null` (traces to `Pitch renders zones...`).
   - *`computePitchSize` (parameterized):* wide 16:9 viewport (pitch fills 100% height, positive sidebar remainder), exact threshold viewport (sidebar = 0, pitch = 100% height), narrow viewport (sidebar = 0, pitch shrinks proportionally to fit width), tiny/zero bounds safety (traces to `Pitch occupies full middle height while auxiliary right panel collapses to zero before pitch shrinks`).
4. **Frontend component tests (Vitest + Testing Library: `MatchSetupModal.test.ts`, `MatchScreen.test.ts`, `App.test.ts`):**
   - All selectors use `data-testid` / roles and reference `messages` from `src/i18n/` (locale-independent).
   - *`MatchSetupModal`:* clicking Start emits `{ homeTeam, awayTeam }` (traces to `Starting match navigates to the Match screen...`).
   - *`MatchScreen` layout & controls:* verifies top-left scoreboard + full-time badge slot, top-right Exit button, absence of camera toggle / editor button, empty right auxiliary panel, non-interactive progress bar (pointer click does not change time) (traces to `Match Playback Screen Layout and Responsive Pitch Geometry`).
   - *`MatchScreen` lifecycle:* starts paused with disabled `"Подготовка..."`, transitions to enabled `"▶ Старт"` on resolve while staying paused, advances at `1x` with mocked `requestAnimationFrame` / clock, updates live score on `StatsSnapshot`, reveals `"МАТЧ ЗАВЕРШЁН"` beside scoreboard + `"↺ Повтор"`, restarts on replay click (traces to `Match starts paused...` & `Playing at 1x speed...`).
   - *`Space` shortcut:* ignored while loading, toggles play/pause/replay when ready, ignored while error or exit modal is open (traces to `Space toggles play, pause, and replay...`).
   - *Error modal + retry:* rejected `runMatch` (both `SIMULATION_ERROR` and unknown error) opens styled error modal; closing via button, `Escape`, or backdrop returns to Match screen with Start enabled; clicking Start retries `runMatch` and succeeds (traces to `Simulation error displays a styled error modal and retries via the Start button`).
   - *Exit confirmation + full mid-load/async combinatorics:* clicking Exit in loading/paused/playing/finished/error opens styled confirmation modal; canceling (button, `Escape`, backdrop) stays on screen without restarting an in-flight `runMatch` (and the in-flight request still transitions to ready or opens error modal when it settles); confirming exits to Home and discards both late resolves and late rejects of in-flight `runMatch` (including after a retry); exiting mid-load and immediately launching a second match discards stale responses from the first match regardless of arrival order; window resize during `loading` updates the empty pitch cleanly without errors (traces to `Exit button always opens a styled confirmation modal and discards in-flight simulation on confirm` and `Match starts paused...`).
5. **Playwright E2E tests (`ynwa-app/e2e/match-playback.spec.ts`, extending `e2e/tauri-mock.ts`):**
   - Full browser flow with mocked `list_teams` and `run_match`: Home → MatchSetupModal → MatchScreen (verifies paused loading state, transition to ready, canvas non-empty rendering, play/pause via button and `Space`, live score update & full-time badge beside scoreboard, replay restart).
   - Error modal & retry flow end-to-end.
   - Exit confirmation modal (cancel & confirm back to Home) including exit while loading.
   - Responsive viewport test (1280×720 wide vs 900×720 narrow): asserts bounding boxes of pitch canvas and right auxiliary panel confirm 100% height + positive sidebar on wide viewport, and `0 px` sidebar + proportionally scaled pitch on narrow viewport.

