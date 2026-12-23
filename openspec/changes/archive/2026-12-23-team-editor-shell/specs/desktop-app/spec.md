## REMOVED Requirements

### Requirement: Edit Team Selection Modal
**Reason**: Superseded by `Edit Team Selection and Launch`, where confirming a selected team navigates to the Team Editor screen instead of performing a shell-stage no-op.
**Migration**: `HomeScreen` wires `TeamSelectModal`'s `onselect` callback so confirming selection closes the modal and transitions `App.svelte` to the Team Editor screen for the selected `TeamSummary`.

## ADDED Requirements

### Requirement: Edit Team Selection and Launch

The Home screen SHALL open an Edit Team Selection modal when the user clicks "Мои команды", loading teams on every open and displaying a single-team selector in the green IDE color theme, aligned with the Match Team Selection modal.

#### Scenario: Loading and displaying selectable teams in the IDE-themed single-team modal
- **WHEN** the user opens the Edit Team Selection modal and the backend returns one or more teams
- **THEN** the modal renders in the green IDE theme with no title header bar, a top-right `✕` close button positioned clear of a single unlabeled selector column with a search input whose panel shares the modal background, and footer buttons using the same sans-serif typography as the Match Team Selection modal ("Выбрать" on the left as a bright IDE green primary button matching the width and prominence of "Начать матч" and bold, "Отмена" on the right in normal weight); it fetches teams on open (disabling "Выбрать" and suppressing the empty-state message without an animated spinner while loading), displays each team's `display_name` only (no color swatches, tactic counts, or compilation-validity badges), auto-selects the first team (or retains a previously selected team if still present), and enables "Выбрать"

#### Scenario: Searching, selecting, and resetting search on reopen
- **WHEN** the user filters teams via the search input, selects a team manually, filters out the currently selected team or produces zero matches, or closes and reopens the modal
- **THEN** filtering updates the visible list by `display_name`; when the currently selected team is excluded by the filter, selection switches to the first visible matching team (or clears and disables "Выбрать" when no teams match and "Команды не найдены" is shown); reopening the modal resets the search input to empty and refetches teams

#### Scenario: Handling empty team list and backend loading errors
- **WHEN** the backend returns an empty team list or rejects with a structured `ApiErrorDto` (known code or unknown fallback)
- **THEN** the modal displays the empty state ("Нет доступных команд") or a localized error message respectively and keeps "Выбрать" disabled

#### Scenario: Confirming selection navigates to the Team Editor screen and closing works via all exit controls
- **WHEN** the Edit Team Selection modal is open with a selected team and the user confirms via "Выбрать", double-clicking a team row, or pressing `Enter` in the search input, or closes via "Отмена", `✕`, `Escape`, or backdrop click
- **THEN** confirming closes the modal and navigates to the Team Editor screen for the selected team summary, while "Отмена", `✕`, `Escape`, and backdrop click close the modal and return focus to the "Мои команды" button on the Home screen

### Requirement: Team Editor Shell Layout, Splitters, and Collapsible Inspector

The Team Editor screen SHALL render in the green IDE theme with a top toolbar (team `display_name` on the left; "Проверить", "Сохранить", "Отменить", and "Назад" on the right, without skills, tactic/version, or match controls) and a three-column workspace shell (empty left, center, and right pane containers separated by pointer-draggable vertical splitters with clamped widths, where the right panel has no heading and collapses to a vertical `«` rail and re-expands to its previous width). The "Проверить", "Сохранить", and "Отменить" group SHALL align its right edge to the center pane right edge while the right panel is expanded and preserve its distance from "Назад" while the right panel is collapsed.

#### Scenario: Top toolbar displays team name on the left and action controls with Back on the right
- **WHEN** the Team Editor screen is rendered for a selected team
- **THEN** the top toolbar displays the team's `display_name` on the left (with no color swatch, skills button, tactic/version selector, or match button) and places "Проверить", "Сохранить", "Отменить" aligned to the center pane right edge separated from "Назад" at the far right, and the three workspace panes are present as empty structural containers

#### Scenario: Three-column shell supports pointer-draggable splitters with clamped bounds
- **WHEN** the user drags the left-center or center-right vertical splitter horizontally across the workspace, including past minimum and maximum width limits
- **THEN** the corresponding pane width updates smoothly during the drag and clamps strictly within its configured minimum and maximum bounds while the center pane retains usable width

#### Scenario: Right inspector panel collapses to a vertical rail and re-expands to its previous width
- **WHEN** the user clicks the right panel collapse button (`»`) and then clicks the collapsed vertical rail (`«`)
- **THEN** collapsing hides the center-right splitter and expanded panel body, shows the collapsed `«` rail without any "Инспектор" heading or label, and keeps the action buttons at the same distance from "Назад", and re-expanding restores the right panel to its previous width and shows the center-right splitter again

### Requirement: Team Editor Lifecycle, Button-Indicators, and Confirmation Modals

Entering the Team Editor screen SHALL load the team via `getTeam`, run an initial `checkTeam`, and drive independent "Проверить", "Сохранить", and "Отменить" button-indicators alongside styled IDE error and confirmation modals, discarding any stale in-flight responses if the user exits.

#### Scenario: Entering the editor loads the team and runs an initial compilation check
- **WHEN** the user opens the Team Editor screen while `getTeam` is pending, and `getTeam` then resolves followed by `checkTeam`
- **THEN** while loading the toolbar displays the team's `display_name` with "Проверить", "Сохранить", and "Отменить" disabled; once loaded and checked with zero errors, "Сохранить" and "Отменить" remain disabled and "Проверить" is muted with no error dot; if `checkTeam` returns compiler errors, "Проверить" is muted with a bright red error dot

#### Scenario: Button-indicators reflect clean check, compiler errors with a bright red dot, code edits, position edits, save, and revert
- **WHEN** the editor session transitions through position edits, code edits, manual "Проверить", manual "Сохранить", and confirmed or canceled "Отменить"
- **THEN** position edits enable "Сохранить" and "Отменить" without changing "Проверить"; code edits enable "Сохранить" and "Отменить", brighten "Проверить", and clear any red error dot; "Проверить" checks the in-memory draft without saving; "Сохранить" saves the draft without running `checkTeam` and disables "Сохранить" and "Отменить"; and "Отменить" opens a confirmation modal whose confirmation restores the last saved snapshot (re-running `checkTeam` if code differed) while cancel keeps the draft

#### Scenario: Load, check, and save failures display localized IDE error modals with appropriate recovery
- **WHEN** `getTeam`, `checkTeam`, or `saveTeam` rejects with a structured `ApiError` (including `INVALID_INPUT`, `STORAGE_ERROR`, `SIMULATION_ERROR`, `NOT_IMPLEMENTED`) or unexpected error
- **THEN** the editor displays a styled IDE error modal with a localized message: closing a `getTeam` failure modal returns to the Home screen, closing a `checkTeam` failure modal stays in the editor with "Проверить" active for retry, and closing a `saveTeam` failure modal stays in the editor with the unsaved draft preserved

#### Scenario: Back exits immediately when clean, prompts when dirty, and discards stale in-flight responses
- **WHEN** the user clicks "Назад" while clean (including while loading) or while dirty, and cancels or confirms any exit confirmation modal
- **THEN** clicking "Назад" while clean immediately returns to the Home screen and ignores any still-pending `getTeam` or `checkTeam` responses that settle afterward, while clicking "Назад" while dirty opens a styled confirmation modal where cancel stays in the editor and confirm exits to the Home screen without saving
