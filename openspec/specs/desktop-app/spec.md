# desktop-app Specification

## Purpose

Defines the layered desktop application shell for YNWA, covering the async team and simulation service contracts, teams directory configuration, the initial Home screen, and the How-to-Play guide modal.

## Requirements

### Requirement: Async Team Service with Opaque Identifiers

The application service layer SHALL provide an asynchronous team listing contract that returns each team with an opaque identifier (`team_id`) and a separate display name (`display_name`), backed by filesystem storage in Stage 1 without exposing filesystem paths or requiring unique display names.

#### Scenario: Listing teams with opaque identifiers
- **WHEN** `list_teams` is invoked against a teams directory containing valid team directories (with or without `meta.toml`)
- **THEN** it returns a deterministic sorted list of team summaries where each entry carries an opaque `team_id` and its resolved `display_name`

#### Scenario: Handling missing or unreadable teams directory
- **WHEN** `list_teams` is invoked against a nonexistent or unreadable teams directory
- **THEN** it returns a structured error message without panicking

### Requirement: Async Batch Simulation Service Contract

The application service layer SHALL define an asynchronous batch simulation contract (`batch -> replay`) accepting team identifiers and match parameters and returning a match replay payload, so future local and remote implementations share the same boundary without coupling the client shell to engine internals.

#### Scenario: Simulation service contract exists without execution in shell stage
- **WHEN** the desktop application shell initializes its service state in Stage 1 item 1
- **THEN** the `SimulationService` trait and batch request/response types are compiled and wired into application state, while match execution is deferred to the match playback stage

### Requirement: Teams Directory Resolution

The desktop shell SHALL resolve the filesystem teams directory from the `YNWA_TEAMS_DIR` environment variable when set and non-empty, falling back to `./teams` otherwise.

#### Scenario: Resolving teams directory from environment or default
- **WHEN** the desktop shell resolves the teams directory with `YNWA_TEAMS_DIR` unset or empty
- **THEN** it selects `./teams`; when `YNWA_TEAMS_DIR` is set to a non-empty path, it selects that path

### Requirement: Home Screen Layout

The desktop frontend SHALL render the Home screen matching the visual design of `context/prototypes/index.html` (`Football::Code` header, pixel-art tactical pitch illustration, "Мои команды", "Матч", and "Как играть" buttons), without a team count badge and without prototype-only debug controls.

#### Scenario: Home screen displays prototype layout
- **WHEN** the desktop application opens the Home screen
- **THEN** the screen displays the `Football::Code` title, the pixel-art pitch illustration, and the three menu buttons ("Мои команды", "Матч", "Как играть")

#### Scenario: Opening match team selection from Home screen
- **WHEN** the user clicks "Матч" on the Home screen
- **THEN** the Match Team Selection modal opens and loads the available teams

#### Scenario: Primary navigation buttons perform no action in shell stage
- **WHEN** the user clicks "Мои команды" on the Home screen before the team editor stage
- **THEN** no navigation, modal, or side effect occurs

### Requirement: How-to-Play Guide Modal

The Home screen SHALL open a 4-slide "Как играть" guide modal when the user clicks "Как играть", supporting slide navigation (previous/next buttons, indicator dots, `ArrowLeft`/`ArrowRight`) with boundary clamping and closing via close button, confirm button, `Escape`, or backdrop click.

#### Scenario: Opening and navigating the How-to-Play guide modal
- **WHEN** the user clicks "Как играть", navigates forward and backward across the 4 slides via buttons, indicator dots, or `ArrowLeft`/`ArrowRight` keys, and reopens the modal after closing it
- **THEN** the modal opens on slide 1 (`1 / 4`) with "Previous" disabled, updates the active slide and counter (`1 / 4` through `4 / 4`) with "Next" disabled on slide 4, and resets to slide 1 on subsequent opens

#### Scenario: Closing the How-to-Play guide modal
- **WHEN** the "Как играть" modal is open and the user clicks the close button, clicks the confirm button, clicks the modal backdrop, or presses `Escape`
- **THEN** the modal closes and returns focus to the Home screen

### Requirement: IPC Team Listing Command

The Tauri shell SHALL expose an async `list_teams` IPC command backed by `AppState.team_service` that returns serialized `TeamSummaryDto` entries (`team_id`, `display_name`) or a structured `ApiErrorDto`, consumed by the frontend through `listTeams()` in `src/api/teams.ts`.

#### Scenario: Listing teams through the `list_teams` IPC command
- **WHEN** `list_teams` is invoked against `AppState`
- **THEN** it delegates to `TeamService::list_teams` and returns serialized `Vec<TeamSummaryDto>` on success or `ApiErrorDto` on storage failure

### Requirement: Match Team Selection Modal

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

#### Scenario: Starting match is a no-op and closing the modal works via all exit controls
- **WHEN** the Match Team Selection modal is open and the user clicks "Начать матч", or closes via "Отмена", `✕`, `Escape`, or backdrop click
- **THEN** clicking "Начать матч" performs no navigation or side effect in Stage 1 item 2, while "Отмена", `✕`, `Escape`, and backdrop click close the modal and return focus to the Home screen
