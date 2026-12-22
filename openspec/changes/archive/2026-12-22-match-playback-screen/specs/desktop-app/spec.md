## MODIFIED Requirements

### Requirement: Teams Directory Resolution

The desktop shell SHALL resolve the filesystem teams directory from the `YNWA_TEAMS_DIR` environment variable when set and non-empty, falling back to the repository `teams` directory resolved via `CARGO_MANIFEST_DIR` (`../../teams`) otherwise.

#### Scenario: Resolving teams directory from environment or default
- **WHEN** the desktop shell resolves the teams directory with `YNWA_TEAMS_DIR` unset or empty
- **THEN** it selects `Path::new(env!("CARGO_MANIFEST_DIR")).join("../../teams")`; when `YNWA_TEAMS_DIR` is set to a non-empty path, it selects that path

## REMOVED Requirements

### Requirement: Async Batch Simulation Service Contract
**Reason**: Superseded by `Local Batch Simulation Service`, which narrows `SimulationRequest` to `{ team_a_id, team_b_id }`, returns `ynwa_replay_format::MatchReplay`, and executes local batch simulation instead of a shell-stage stub.
**Migration**: Callers construct `SimulationRequest { team_a_id, team_b_id }` and consume `MatchReplay` from `SimulationService::run_match`.

### Requirement: Match Team Selection Modal
**Reason**: Superseded by `Match Team Selection and Launch`, where clicking "Начать матч" navigates to the Match playback screen instead of performing a shell-stage no-op.
**Migration**: `MatchSetupModal` emits selected Home and Away team summaries on start so the application transitions to the Match playback screen.

## ADDED Requirements

### Requirement: Local Batch Simulation Service

The application service layer SHALL define an async `SimulationService::run_match` accepting `{ team_a_id, team_b_id }` and returning `ynwa_replay_format::MatchReplay`. `LocalSimulationService` SHALL run compiled filesystem teams and Lua preambles on a blocking worker thread via `ReplaySampler` (`20 Hz`) using service-owned defaults (`120 s`, `1/60 s`, `temperature = 0.7`, random `seed`) overridable in service config for deterministic tests.

#### Scenario: Executing local batch simulation into MatchReplay
- **WHEN** `LocalSimulationService::run_match` is invoked with valid `team_a_id` and `team_b_id` (including identical team IDs for a mirror match)
- **THEN** it compiles both teams, advances the football simulation to the configured duration on a blocking thread, and returns a `MatchReplay` whose `header` carries field dimensions, `zones`, both team summaries, and all players, whose `frames` include frame `0` at `timestamp_ms = 0` and the final frame at `header.duration_ms`, and whose `events` include at least the initial `StatsSnapshot` at `timestamp_ms = 0`

#### Scenario: Reporting team loading or compilation failures as structured errors
- **WHEN** `LocalSimulationService::run_match` is invoked with a nonexistent team ID, a team containing invalid FootballScript/TOML, or a missing preambles directory
- **THEN** it returns `Err(ServiceError::Simulation(...))` with a descriptive message without panicking

### Requirement: Match Team Selection and Launch

The Home screen SHALL open a Match Team Selection modal when the user clicks "Матч", loading teams on every open and displaying two side-by-side selectors labeled "Хозяева" (left) and "Гости" (right) with a centered swap (`⇄`) button between them, no "Настройка матча" header bar, a top-right `✕` close button, "Начать матч" on the left, and "Отмена" on the right.

#### Scenario: Loading and displaying selectable teams for Home and Away
- **WHEN** the user opens the Match Team Selection modal and the backend returns one or more teams
- **THEN** the modal fetches teams on open (disabling "Начать матч" and suppressing the empty-state message without an animated spinner while loading), renders each team's `display_name` only (no color swatches and no compilation-validity badges), auto-selects the first team for "Хозяева" and the second (or first if only one exists) for "Гости", and enables "Начать матч"

#### Scenario: Searching, selecting, swapping, and allowing mirror matches
- **WHEN** the user filters "Хозяева" and "Гости" independently via their search inputs, selects teams (including the same team on both sides), or clicks the centered swap (`⇄`) button
- **THEN** each search filters only its own list without clearing an already-selected team, selecting the same team for both sides keeps "Начать матч" enabled, and clicking `⇄` exchanges the selected Home and Away teams

#### Scenario: Handling empty team list and backend loading errors
- **WHEN** the backend returns an empty team list or returns a structured `ApiErrorDto`
- **THEN** the modal displays the empty state ("Нет доступных команд") or a localized error message respectively and keeps "Начать матч" disabled

#### Scenario: Starting match navigates to the Match screen and closing works via all exit controls
- **WHEN** the Match Team Selection modal is open with valid Home and Away selections and the user clicks "Начать матч", or closes via "Отмена", `✕`, `Escape`, or backdrop click
- **THEN** clicking "Начать матч" closes the modal and navigates to the Match playback screen with the selected Home and Away team summaries, while "Отмена", `✕`, `Escape`, and backdrop click close the modal and return focus to the Home screen

### Requirement: IPC Match Simulation Command

The Tauri shell SHALL expose an async `run_match` IPC command accepting `{ team_a_id, team_b_id }`, backed by `AppState.simulation_service`, that returns serialized `ynwa_replay_format::MatchReplay` on success or a structured `ApiErrorDto` (including `SIMULATION_ERROR`) on failure, consumed by the frontend exclusively through `runMatch()` in `src/api/simulation.ts`.

#### Scenario: Running a match through the run_match IPC command
- **WHEN** `run_match` is invoked against `AppState` with `team_a_id` and `team_b_id`
- **THEN** it delegates to `SimulationService::run_match` and returns serialized `MatchReplay` on success or `ApiErrorDto` (`SIMULATION_ERROR`, `STORAGE_ERROR`, or `NOT_IMPLEMENTED`) on failure

### Requirement: Match Playback Screen Layout and Responsive Pitch Geometry

The Match screen SHALL render four zones: a `46px` top toolbar (scoreboard and full-time badge on the left, "Выход" on the right, no camera toggle or editor button), a left 2D tactical `<canvas>` filling 100% of middle height with zero outer margins (zones, `40×26` grid/labels, goal padding, red/blue kits, ignoring `ball.y_cm`), an empty right panel collapsing to `0 px` before the pitch shrinks, and a bottom bar with one play button and a non-interactive progress bar.

#### Scenario: Top toolbar places scoreboard and full-time badge on the left and Exit on the right without camera or editor controls
- **WHEN** the Match playback screen is rendered
- **THEN** the top toolbar contains the scoreboard and full-time indicator slot in the left group and the "Выход" button in the right group, contains no camera view-mode toggle and no editor navigation button, and the right auxiliary panel is present and empty

#### Scenario: Pitch occupies full middle height while auxiliary right panel collapses to zero before pitch shrinks
- **WHEN** the viewport is wide (e.g., 16:9) and is then narrowed past the pitch's full-height width
- **THEN** in a wide viewport the pitch fills 100% of the middle zone height and the auxiliary panel occupies the remaining width; as the viewport narrows, the auxiliary panel shrinks down to `0 px` while the pitch stays at full height, and upon further narrowing the pitch shrinks proportionally to fit the viewport width without overflowing

#### Scenario: Pitch renders zones from MatchReplay header with 40x26 grid, coordinates, and fixed team kit colors
- **WHEN** a `MatchReplay` is loaded onto the Match playback screen
- **THEN** the 2D canvas maps canonical `Z` horizontally (Home defending left, Away defending right) and `X` vertically, draws pitch markings from `header.zones` alongside the `40×26` grid and `1..40`/`A..Z` labels, draws Home players in red kits and Away players in blue kits (with goalkeeper contrast colors), and draws the ball at the possessing player's feet (offset along the runner's facing direction) when `ball_owner` is present or at its own interpolated `(x_cm, z_cm)` coordinates when free (ignoring `ball.y_cm`)

### Requirement: Match Playback Lifecycle, Loading, Error Recovery, and Exit Confirmation

Entering the Match screen SHALL start paused while fetching `MatchReplay` in the background (disabled `"Подготовка..."` button, empty pitch), render frame `0` paused once ready, play at `1x` with linear interpolation, live `StatsSnapshot` score, and `Space` toggle, show a styled error modal with retry via Start on failure, and always show a styled exit confirmation modal that discards stale in-flight responses on confirm.

#### Scenario: Match starts paused during background loading and renders frame 0 once ready
- **WHEN** the user starts a match from `MatchSetupModal` while `runMatch` is pending, and `runMatch` subsequently resolves
- **THEN** the Match screen opens paused with the play button disabled ("Подготовка...") and empty pitch rendered; once `MatchReplay` resolves, playback remains paused, frame `0` is rendered, and the play button enables ("▶ Старт")

#### Scenario: Playing at 1x speed updates clock, non-interactive progress bar, live score, and full-time replay state
- **WHEN** the user clicks "▶ Старт" after `MatchReplay` is loaded and playback advances through a `StatsSnapshot` score change to `header.duration_ms`, then clicks "↺ Повтор"
- **THEN** the play button switches to "⏸ Пауза", elapsed time advances at `1x` speed, the progress bar reflects elapsed progress without responding to pointer scrubbing, the scoreboard updates to match the latest `StatsSnapshot` at or before the current playback time, reaching `duration_ms` reveals "МАТЧ ЗАВЕРШЁН" beside the scoreboard and switches the button to "↺ Повтор", and clicking "↺ Повтор" restarts playback from `00:00`

#### Scenario: Space toggles play, pause, and replay without triggering during loading or open modals
- **WHEN** the user presses `Space` during loading, while paused, while playing, at full-time, or while an error or exit confirmation modal is open
- **THEN** `Space` starts, pauses, resumes, or restarts playback when ready and no modal is open, and performs no action while loading or while any modal is open

#### Scenario: Simulation error displays a styled error modal and retries via the Start button
- **WHEN** `runMatch` rejects with a structured `ApiError` or unexpected error, the user closes the styled error modal, and then clicks the Start button
- **THEN** the styled error modal displays a localized error message, closing it returns to the Match screen with the Start button enabled, and clicking the Start button invokes `runMatch` again and transitions back to the preparing state until the retry resolves

#### Scenario: Exit button always opens a styled confirmation modal and discards in-flight simulation on confirm
- **WHEN** the user clicks "Выход" in any state (loading, paused, playing, finished, or after an error) and either cancels or confirms in the styled confirmation modal
- **THEN** canceling closes the modal and stays on the Match screen without resetting state, while confirming stops playback, ignores any still-pending `runMatch` response that settles afterward, and returns to the Home screen
