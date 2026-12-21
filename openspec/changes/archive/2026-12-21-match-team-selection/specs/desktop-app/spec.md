# Spec Delta

## MODIFIED Requirements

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

## ADDED Requirements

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
