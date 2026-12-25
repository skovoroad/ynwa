## MODIFIED Requirements

### Requirement: Match Playback Screen Layout and Responsive Pitch Geometry

The Match screen SHALL render four zones: a `46px` top toolbar (scoreboard and full-time badge on the left, "Выход" on the right, no camera toggle or editor button, and no goal badge), a left 2D tactical `<canvas>` filling 100% of middle height with zero outer margins (zones, `40×26` grid/labels, goal padding, red/blue kits, ignoring `ball.y_cm`, and rendering goal and full-time player reaction poses), an empty right panel collapsing to `0 px` before the pitch shrinks, and a bottom bar with one play button and a non-interactive progress bar.

#### Scenario: Top toolbar places scoreboard and full-time badge on the left and Exit on the right without camera or editor controls
- **WHEN** the Match playback screen is rendered
- **THEN** the top toolbar contains the scoreboard and full-time indicator slot in the left group and the "Выход" button in the right group, contains no camera view-mode toggle and no editor navigation button, and the right auxiliary panel is present and empty

#### Scenario: Pitch occupies full middle height while auxiliary right panel collapses to zero before pitch shrinks
- **WHEN** the viewport is wide (e.g., 16:9) and is then narrowed past the pitch's full-height width
- **THEN** in a wide viewport the pitch fills 100% of the middle zone height and the auxiliary panel occupies the remaining width; as the viewport narrows, the auxiliary panel shrinks down to `0 px` while the pitch stays at full height, and upon further narrowing the pitch shrinks proportionally to fit the viewport width without overflowing

#### Scenario: Pitch renders zones from MatchReplay header with 40x26 grid, coordinates, and fixed team kit colors
- **WHEN** a `MatchReplay` is loaded onto the Match playback screen
- **THEN** the 2D canvas maps canonical `Z` horizontally (Home defending left, Away defending right) and `X` vertically, draws pitch markings from `header.zones` alongside the `40×26` grid and `1..40`/`A..Z` labels, draws Home players in red kits and Away players in blue kits (with goalkeeper contrast colors), and draws the ball at the possessing player's feet (offset along the runner's facing direction) when `ball_owner` is present or at its own interpolated `(x_cm, z_cm)` coordinates when free (ignoring `ball.y_cm`)

#### Scenario: Canvas renders goal and full-time reaction poses for scoring, conceding, winning, losing, and drawn teams
- **WHEN** the 2D canvas renders an active `goal` or `fulltime` reaction scene
- **THEN** during a `goal` reaction, scoring-team players face the camera with arms raised (`celebrate`) and conceding-team players face the camera with lowered heads (`disappointed`); at `fulltime` on a draw, all players face the camera in a calm standing stance (`stand_front`); at `fulltime` with a winner, winning-team players face the camera with arms raised (`celebrate`) and losing-team players face the camera with lowered heads (`disappointed`); and the ball renders stationary without spin at its frozen frame position

### Requirement: Match Playback Lifecycle, Loading, Error Recovery, and Exit Confirmation

Entering the Match screen SHALL keep the play button disabled (`"Подготовка..."`) over an empty pitch while fetching `MatchReplay` in the background, start playing automatically once ready, advance playback at `2x` speed during `setup` stages and `1x` speed during `play` stages with linear interpolation, live `StatsSnapshot` score, brief on-pitch goal reaction pauses, full-time outcome reactions, and `Space` toggle, show a styled error modal with retry via Start on failure, and always show a styled exit confirmation modal that discards stale in-flight responses on confirm.

#### Scenario: Match starts paused during background loading and renders frame 0 once ready
- **WHEN** the user starts a match from `MatchSetupModal` while `runMatch` is pending, and `runMatch` subsequently resolves
- **THEN** the Match screen opens in the loading state with the play button disabled ("Подготовка...") and empty pitch rendered; once `MatchReplay` resolves, frame `0` is sampled, playback begins automatically without waiting for a manual click, and the play button enables with the pause label ("⏸ Пауза")

#### Scenario: Playing at 1x speed updates clock, non-interactive progress bar, live score, and full-time replay state
- **WHEN** a loaded `MatchReplay` plays through `play` stages and a `StatsSnapshot` score change to `header.duration_ms`, and the user pauses, resumes, and clicks "↺ Повтор" at full-time
- **THEN** playback advances at `1x` speed during `play` stages, pausing switches the button to "▶ Продолжить" and freezes elapsed time, resuming returns to "⏸ Пауза", the progress bar reflects elapsed progress without responding to pointer scrubbing, the scoreboard updates to match the latest `StatsSnapshot` at or before the current playback time, reaching `duration_ms` reveals "МАТЧ ЗАВЕРШЁН" beside the scoreboard and switches the button to "↺ Повтор", and clicking "↺ Повтор" restarts playback from `00:00`

#### Scenario: Setup stages play at 2x speed and return to 1x on play
- **WHEN** playback advances through a `MatchReplay` containing `StageChange` transitions (`setup` -> `play` -> `setup`)
- **THEN** while the active stage at `playTimeMs` is `setup`, elapsed playback time advances at `2x` real-time delta (clamped cleanly across a `setup` -> `play` boundary so the remainder of a frame after the transition advances at `1x`), and while the active stage is `play` (or when no `StageChange` events are present), elapsed playback time advances at `1x` without adding extra speed badges to the toolbar

#### Scenario: Goal pauses playback briefly for team reactions and resumes automatically
- **WHEN** active playback crosses a `StatsSnapshot` timestamp where a team's `"score"` increments (before `duration_ms`)
- **THEN** `playTimeMs` clamps to the goal timestamp and pauses for the goal reaction duration (~1.2 s) while the updated score is shown on the scoreboard and no extra goal badge is added to the toolbar, the canvas renders the scoring team celebrating and conceding team disappointed across the reaction progress, pausing/resuming via the button or `Space` freezes and resumes the reaction cleanly, and once the reaction completes playback resumes automatically from the goal timestamp without re-triggering the same goal

#### Scenario: Full-time renders draw stance or short win-loss reaction without blocking replay
- **WHEN** playback reaches `header.duration_ms` with a tied score or with a winning and losing team, and the user clicks "↺ Повтор" or presses `Space`
- **THEN** `playbackState` immediately becomes `finished` with "МАТЧ ЗАВЕРШЁН" visible and "↺ Повтор" enabled; on a draw, the canvas immediately renders all players in `stand_front` without running an extra animation loop; when a team won, the canvas runs a short (~1.0 s) post-match reaction advancing winning players to `celebrate` and losing players to `disappointed` before stopping RAF in the final pose; and clicking "↺ Повтор" or pressing `Space` at any point (during or after the reaction) cancels the reaction and restarts playback from `00:00`

#### Scenario: Space toggles play, pause, and replay without triggering during loading or open modals
- **WHEN** the user presses `Space` during loading, while playing, while paused, at full-time, or while an error or exit confirmation modal is open
- **THEN** `Space` pauses, resumes, or restarts playback when ready and no modal is open, and performs no action while loading or while any modal is open

#### Scenario: Simulation error displays a styled error modal and retries via the Start button
- **WHEN** `runMatch` rejects with a structured `ApiError` or unexpected error, the user closes the styled error modal, and then clicks the Start button
- **THEN** the styled error modal displays a localized error message, closing it returns to the Match screen with the Start button enabled, and clicking the Start button invokes `runMatch` again, returning to the preparing state and auto-starting playback once the retry resolves

#### Scenario: Exit button always opens a styled confirmation modal and discards in-flight simulation on confirm
- **WHEN** the user clicks "Выход" in any state (loading, paused, playing, finished, or after an error) and either cancels or confirms in the styled confirmation modal
- **THEN** canceling closes the modal and stays on the Match screen without resetting state, while confirming stops playback, ignores any still-pending `runMatch` response that settles afterward, and returns to the Home screen
