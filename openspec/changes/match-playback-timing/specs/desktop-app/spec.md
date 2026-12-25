## MODIFIED Requirements

### Requirement: Local Batch Simulation Service

The application service layer SHALL define an async `SimulationService::run_match` accepting `{ team_a_id, team_b_id }` and returning `ynwa_replay_format::MatchReplay`. `LocalSimulationService` SHALL run compiled filesystem teams and Lua preambles on a blocking worker thread via `ReplaySampler` (`20 Hz`) using service-owned defaults (`240 s`, `1/60 s`, `temperature = 0.7`, random `seed`) overridable in service config for deterministic tests.

#### Scenario: Executing local batch simulation into MatchReplay
- **WHEN** `LocalSimulationService::run_match` is invoked with valid `team_a_id` and `team_b_id` (including identical team IDs for a mirror match)
- **THEN** it compiles both teams, advances the football simulation to the configured duration (defaulting to `240 s`) on a blocking thread, and returns a `MatchReplay` whose `header` carries field dimensions, `zones`, both team summaries, and all players, whose `frames` include frame `0` at `timestamp_ms = 0` and the final frame at `header.duration_ms`, and whose `events` include at least the initial `StatsSnapshot` and `StageChange` at `timestamp_ms = 0`

#### Scenario: Reporting team loading or compilation failures as structured errors
- **WHEN** `LocalSimulationService::run_match` is invoked with a nonexistent team ID, a team containing invalid FootballScript/TOML, or a missing preambles directory
- **THEN** it returns `Err(ServiceError::Simulation(...))` with a descriptive message without panicking

### Requirement: Match Playback Lifecycle, Loading, Error Recovery, and Exit Confirmation

Entering the Match screen SHALL keep the play button disabled (`"Подготовка..."`) over an empty pitch while fetching `MatchReplay` in the background, start playing automatically once ready, advance playback at `2x` speed during `setup` stages and `1x` speed during `play` stages with linear interpolation, live `StatsSnapshot` score, and `Space` toggle, show a styled error modal with retry via Start on failure, and always show a styled exit confirmation modal that discards stale in-flight responses on confirm.

#### Scenario: Match starts paused during background loading and renders frame 0 once ready
- **WHEN** the user starts a match from `MatchSetupModal` while `runMatch` is pending, and `runMatch` subsequently resolves
- **THEN** the Match screen opens in the loading state with the play button disabled ("Подготовка...") and empty pitch rendered; once `MatchReplay` resolves, frame `0` is sampled, playback begins automatically without waiting for a manual click, and the play button enables with the pause label ("⏸ Пауза")

#### Scenario: Playing at 1x speed updates clock, non-interactive progress bar, live score, and full-time replay state
- **WHEN** a loaded `MatchReplay` plays through `play` stages and a `StatsSnapshot` score change to `header.duration_ms`, and the user pauses, resumes, and clicks "↺ Повтор" at full-time
- **THEN** playback advances at `1x` speed during `play` stages, pausing switches the button to "▶ Продолжить" and freezes elapsed time, resuming returns to "⏸ Пауза", the progress bar reflects elapsed progress without responding to pointer scrubbing, the scoreboard updates to match the latest `StatsSnapshot` at or before the current playback time, reaching `duration_ms` reveals "МАТЧ ЗАВЕРШЁН" beside the scoreboard and switches the button to "↺ Повтор", and clicking "↺ Повтор" restarts playback from `00:00`

#### Scenario: Setup stages play at 2x speed and return to 1x on play
- **WHEN** playback advances through a `MatchReplay` containing `StageChange` transitions (`setup` -> `play` -> `setup`)
- **THEN** while the active stage at `playTimeMs` is `setup`, elapsed playback time advances at `2x` real-time delta (clamped cleanly across a `setup` -> `play` boundary so the remainder of a frame after the transition advances at `1x`), and while the active stage is `play` (or when no `StageChange` events are present), elapsed playback time advances at `1x` without adding extra speed badges to the toolbar

#### Scenario: Space toggles play, pause, and replay without triggering during loading or open modals
- **WHEN** the user presses `Space` during loading, while playing, while paused, at full-time, or while an error or exit confirmation modal is open
- **THEN** `Space` pauses, resumes, or restarts playback when ready and no modal is open, and performs no action while loading or while any modal is open

#### Scenario: Simulation error displays a styled error modal and retries via the Start button
- **WHEN** `runMatch` rejects with a structured `ApiError` or unexpected error, the user closes the styled error modal, and then clicks the Start button
- **THEN** the styled error modal displays a localized error message, closing it returns to the Match screen with the Start button enabled, and clicking the Start button invokes `runMatch` again, returning to the preparing state and auto-starting playback once the retry resolves

#### Scenario: Exit button always opens a styled confirmation modal and discards in-flight simulation on confirm
- **WHEN** the user clicks "Выход" in any state (loading, paused, playing, finished, or after an error) and either cancels or confirms in the styled confirmation modal
- **THEN** canceling closes the modal and stays on the Match screen without resetting state, while confirming stops playback, ignores any still-pending `runMatch` response that settles afterward, and returns to the Home screen
