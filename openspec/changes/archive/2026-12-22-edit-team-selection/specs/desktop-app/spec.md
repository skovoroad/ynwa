## REMOVED Requirements

### Requirement: Home Screen Layout
**Reason**: Superseded by `Home Screen Layout and Navigation`, because all three primary Home screen buttons ("Мои команды", "Матч", "Как играть") are now wired to their respective modals and the shell-stage no-op scenario for "Мои команды" no longer applies.
**Migration**: Clicking "Мои команды" opens the Edit Team Selection modal and loads available teams.

## ADDED Requirements

### Requirement: Home Screen Layout and Navigation

The desktop frontend SHALL render the Home screen matching the visual design of `context/prototypes/index.html` (`Football::Code` header, pixel-art tactical pitch illustration, "Мои команды", "Матч", and "Как играть" buttons), without a team count badge and without prototype-only debug controls, wiring "Мои команды" to the Edit Team Selection modal, "Матч" to the Match Team Selection modal, and "Как играть" to the How-to-Play guide modal.

#### Scenario: Home screen displays prototype layout
- **WHEN** the desktop application opens the Home screen
- **THEN** the screen displays the `Football::Code` title, the pixel-art pitch illustration, and the three menu buttons ("Мои команды", "Матч", "Как играть")

#### Scenario: Opening match team selection from Home screen
- **WHEN** the user clicks "Матч" on the Home screen
- **THEN** the Match Team Selection modal opens and loads the available teams

#### Scenario: Opening edit team selection from Home screen
- **WHEN** the user clicks "Мои команды" on the Home screen
- **THEN** the Edit Team Selection modal opens and loads the available teams

### Requirement: Edit Team Selection Modal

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

#### Scenario: Confirming selection is a no-op and closing works via all exit controls
- **WHEN** the Edit Team Selection modal is open with a selected team and the user confirms via "Выбрать", double-clicking a team row, or pressing `Enter` in the search input, or closes via "Отмена", `✕`, `Escape`, or backdrop click
- **THEN** confirming performs no navigation or side effect (keeping the modal open in Stage 1 item 5), while "Отмена", `✕`, `Escape`, and backdrop click close the modal and return focus to the "Мои команды" button on the Home screen
