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

### Requirement: Async Team Load and Save Service

The application service layer SHALL provide asynchronous `get_team(team_id)`, `save_team(team_id, team)`, and `get_skill_budget_rules()` operations over service-owned team data (including immutable `skill_budget: Option<u32>`). `team_id` MUST be non-blank (`A-Za-z0-9 _-`). The service SHALL allow uncompilable FootballScript drafts and empty player names while enforcing roster integrity, step-10 skills (`10..=100`), `skill_budget` immutability, and team budget limits.

#### Scenario: Loading a full team by opaque identifier
- **WHEN** `get_team` is invoked with the opaque `team_id` of an existing valid filesystem team
- **THEN** it returns the team's `team_id`, `display_name`, `skill_budget`, `preamble`, and all 11 players ordered by tactical number `1..=11`, each carrying its static attributes, `play_positions`, `set_piece_positions`, and all 7 FootballScript handlers without exposing filesystem paths

#### Scenario: Saving an edited team including uncompilable FootballScript drafts
- **WHEN** `save_team` is invoked with an existing `team_id`, unchanged `skill_budget`, valid discrete player skills within `skill_budget`, and updated positions, preamble, player names (including empty names), or syntactically invalid FootballScript handlers
- **THEN** it persists the complete team to storage without running the FootballScript compiler, and a subsequent `get_team` returns the exact saved data

#### Scenario: Rejecting invalid request payloads with invalid-input errors and storage failures with storage errors
- **WHEN** `get_team` or `save_team` is invoked with an invalid `team_id` (including path-traversal values), wrong roster size, duplicate/out-of-range player numbers, static attribute outside `10..=100` or not divisible by `10`, total skill cost exceeding the team's `skill_budget`, or a `save_team` payload attempting to change `skill_budget`, OR `get_team` is invoked for a nonexistent or corrupted team on disk
- **THEN** invalid request payloads return `Err(ServiceError::InvalidInput(...))` and missing/corrupted storage entries return `Err(ServiceError::Storage(...))` with descriptive messages without panicking

#### Scenario: Fetching skill budget rules returns preset tiers and core cost table
- **WHEN** `get_skill_budget_rules` is invoked on `TeamService`
- **THEN** it returns the application-owned preset budgets (`[Some(300), Some(500), Some(750), Some(1000), None]`) and the 10-entry progressive skill cost table from `ynwa-core`

#### Scenario: Saving team skills persists only static attributes and enforces team budget
- **WHEN** `save_team` is invoked for an existing `team_id` with updated discrete static attributes within the persisted `skill_budget` and unchanged tactical positions, preamble, and FootballScript handlers (without a separate `save_team_skills` operation)
- **THEN** it persists the updated static attributes while preserving unchanged tactical positions, preamble, FootballScript handlers, and `skill_budget`, and a subsequent `get_team` returns the updated static attributes alongside the unchanged tactic and code

### Requirement: Teams Directory Resolution

The desktop shell SHALL resolve the filesystem teams directory from the `YNWA_TEAMS_DIR` environment variable when set and non-empty, falling back to the repository `teams` directory resolved via `CARGO_MANIFEST_DIR` (`../../teams`) otherwise.

#### Scenario: Resolving teams directory from environment or default
- **WHEN** the desktop shell resolves the teams directory with `YNWA_TEAMS_DIR` unset or empty
- **THEN** it selects `Path::new(env!("CARGO_MANIFEST_DIR")).join("../../teams")`; when `YNWA_TEAMS_DIR` is set to a non-empty path, it selects that path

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

The Team Editor screen SHALL render in the green IDE theme with a top toolbar (team `display_name` on the left; "Проверить", "Сохранить", "Отменить" aligned to the center pane right edge, and "Назад" at the far right) and a three-column workspace shell (left 2D tactical pitch, center code editor, right skills inspector, pointer-draggable clamped splitters, and a heading-free right panel collapsing to a `«` rail that displays a red indicator when team skills exceed budget).

#### Scenario: Top toolbar displays team name on the left and action controls with Back on the right
- **WHEN** the Team Editor screen is rendered for a selected team
- **THEN** the top toolbar displays only the team's `display_name` on the left (with no "Скиллы" button, color swatch, tactic/version selector, or match button) and places "Проверить", "Сохранить", "Отменить" aligned to the center pane right edge separated from "Назад" at the far right, and once loaded the left pane renders the 2D tactical pitch editor, the center pane renders the code editor, and the right pane renders the inline skills inspector

#### Scenario: Three-column shell supports pointer-draggable splitters with clamped bounds
- **WHEN** the user drags the left-center or center-right vertical splitter horizontally across the workspace, including past minimum and maximum width limits
- **THEN** the corresponding pane width updates smoothly during the drag and clamps strictly within its configured minimum and maximum bounds while the center pane retains usable width

#### Scenario: Right inspector panel collapses to a vertical rail and re-expands to its previous width
- **WHEN** the user clicks the right panel collapse button (`»`) and then clicks the collapsed vertical rail (`«`)
- **THEN** collapsing hides the center-right splitter and expanded panel body, shows the collapsed `«` rail without any "Инспектор" heading or label (displaying a red over-budget indicator on the rail whenever team skills exceed `skill_budget`), and keeps the action buttons at the same distance from "Назад", and re-expanding restores the right panel to its previous width and shows the center-right splitter again

### Requirement: Team Editor Player Skills Inspector

The Team Editor right pane SHALL render a collapsible accordion containing the `"Скиллы · #NN"` section (open by default, with no AI section or modal edit button) alongside the FootballScript help sections, displaying a compact team skill budget bar and the selected player's 5 static attributes in canonical two-row layout (name and color-matched value above 10 interactive step cubes `10..100` showing each step's cost) with soft-cap editing against `getSkillBudgetRules()`.

#### Scenario: Skills inspector displays the selected player's 5 static attributes with 10-tier color bars and edit button
- **WHEN** the Team Editor loads a team and displays the right inspector pane for the active player
- **THEN** the inspector renders the `"Скиллы · #NN"` accordion section (`#01`..`#11`, open by default) above the two collapsed FootballScript help sections, containing a compact team budget bar at the top (showing "Бюджет команды", `spent / limit`, progress bar, and remaining points for capped teams, or "Без ограничений" and `spent / 1705` for unlimited teams), all 5 static attributes (`speed_rate`, `reaction_rate`, `tackle_rate`, `shot_power`, `shot_accuracy`) in two-row layout (localized name and color-matched numeric value on row 1; 10 interactive color-coded cubes `10..100` filled up to the player's value with each step's cost `0`/`1`/`2`/`4`/`8` rendered inside every cube on row 2), and no edit button or AI assistant section

#### Scenario: Switching active players on the pitch or via the set-piece taker slot updates the inspector header and skill values
- **WHEN** the user selects a different player on the tactical pitch or clicks the set-piece taker badge in the bottom bar
- **THEN** the skills inspector header updates to the newly selected player's `#NN` number and all 5 skill rows update immediately to that player's static attributes while the team budget bar reflects the full roster total

#### Scenario: Inspector skills accordion section toggles open and closed independently of the right panel collapse rail
- **WHEN** the user clicks the skills accordion header to collapse and re-expand the section, and collapses/re-expands the right panel via `»` / `«`
- **THEN** clicking the accordion header hides and restores the team budget bar and 5 interactive skill rows cleanly, and collapsing/re-expanding the right panel hides and restores the inspector pane without losing the selected player's skill display or edited draft values

#### Scenario: Soft-cap skill editing updates team budget, blocks Save with red styling on overflow, and shows overflow indicator on collapsed rail
- **WHEN** the user clicks skill cubes in the right inspector for a capped team to exceed `skill_budget` and then lowers skills back within `skill_budget`
- **THEN** temporary overflow is permitted in `draftTeam`, the budget bar enters the over-budget state showing the exact overflow amount, the main toolbar "Сохранить" button becomes disabled with red error styling and a tooltip describing the overflow while "Отменить" remains enabled, collapsing the right panel displays a red over-budget indicator on the `«` rail, and reducing skills back within `skill_budget` restores normal budget styling, clears the rail indicator, and re-enables "Сохранить"

#### Scenario: Unlimited team displays no-limit budget bar without blocking Save
- **WHEN** the user edits skills in the right inspector for a team whose `skill_budget` is `null`
- **THEN** the budget bar displays the localized "Без ограничений" label alongside `spent / 1705` and a progress bar scaled against the theoretical maximum (`1705`), never enters an over-budget state, and keeps "Сохранить" enabled for any valid skill combination

### Requirement: Team Editor Inspector FootballScript Help

The Team Editor right inspector accordion SHALL render two collapsible FootballScript help sections below `"Скиллы · #NN"` in exact order — `"Справка::Библиотека"` (standard library reference) and `"Справка::FootballScript"` (language quick guide) — both collapsed by default with independent multi-open toggling, displaying full localized structured reference content formatted for narrow columns with selectable text and horizontally scrollable code blocks, and no search or copy buttons.

#### Scenario: Right inspector displays Library and FootballScript help sections collapsed by default below Skills
- **WHEN** the Team Editor loads a team and renders the right inspector pane
- **THEN** the right inspector accordion renders three sections in order: `"Скиллы · #NN"` (expanded), `"Справка::Библиотека"` (collapsed), and `"Справка::FootballScript"` (collapsed), with no help button in the top toolbar and no search inputs or per-snippet copy buttons

#### Scenario: Expanding help sections renders full localized reference content with selectable text and multi-open toggling
- **WHEN** the user expands `"Справка::Библиотека"` and `"Справка::FootballScript"` and toggles `"Скиллы · #NN"` independently
- **THEN** multiple sections can remain open simultaneously inside the scrollable inspector accordion; `"Справка::Библиотека"` renders all localized standard library groups (globals, built-in functions, `decision:` actions, and `order by` keys) in compact narrow-column entries; `"Справка::FootballScript"` renders all localized language guide sections (comments & literals, variables, operators, functions & globals, `if`/`for`, `decision:`, and `block`/`use`) with code examples; and the help body allows text selection for copying to the clipboard

#### Scenario: Collapsing and re-expanding the right inspector rail preserves help section open state
- **WHEN** the user expands one or both help sections, collapses the right inspector panel via `»`, and re-expands it via `«`
- **THEN** collapsing hides the help sections along with the inspector body, and re-expanding restores the previously expanded help sections in their open state

### Requirement: Team Editor Code Pane and Compiler Errors Panel

The Team Editor center pane SHALL render a three-tab code editor ("Игра", "Стандарты", "Преамбула") with the active player `#NN` pill on the right of the tab bar outside the tab buttons (visible on "Игра" and "Стандарты", hidden on "Преамбула"), omitting tab error badges, panel toggle, line counts, shortcut labels, help buttons, and handler resizers; multi-open play (4) and set-piece (3) accordions; a preamble code editor; and a collapsible "Ошибки компиляции" panel with a clamped splitter.

#### Scenario: Switching between Handlers and Preamble tabs displays the selected player's 7 handlers and the team preamble without prototype-only clutter
- **WHEN** the user views the center pane for a selected player, toggles handler accordion sections, switches between "Игра", "Стандарты", and "Преамбула", and switches to another player on the pitch
- **THEN** the tab bar displays the three tabs ("Игра", "Стандарты", "Преамбула") without tab-level error badges and renders the active player `#NN` pill on the right side of the tab bar outside the tab buttons (visible on "Игра" and "Стандарты", hidden on "Преамбула"); "Игра" displays the 4 play handlers (`i_have_ball`, `ball_is_free`, `team_has_ball`, `opponent_has_ball`) with all 4 play handlers open by default; "Стандарты" displays the 3 set-piece handlers (`i_have_set_piece`, `team_has_set_piece`, `opponent_has_set_piece`) with all 3 set-piece handlers open by default and no inline group divider; both handler tabs support first-line previews and multi-open toggling; switching players updates the `#NN` pill and displayed handler sources; "Преамбула" displays the team preamble code editor; and no panel-toggle button, line-count label, shortcut hint, help button, or per-handler height resizer is rendered

#### Scenario: Editing handler or preamble code updates the draft, activates Check, Save, and Revert, and clears any red error dot
- **WHEN** the user edits any of the selected player's 7 handlers or the team preamble in its code editor
- **THEN** the draft team updates immutably, handler first-line previews update immediately, "Сохранить" and "Отменить" become enabled, "Проверить" becomes active/bright, and any red error dot from a previous check is cleared

#### Scenario: Compiler errors auto-expand the errors panel, mark affected handlers and pitch markers, and display formatted text diagnostics
- **WHEN** `checkTeam` completes with zero errors or with preamble/handler errors and warnings
- **THEN** with zero errors the errors panel stays collapsed by default (showing a clean status message when opened manually, plus any warnings), while compiler errors auto-expand the errors panel, display plain-text diagnostics formatted with localized location prefixes from the active i18n dictionary (e.g., `Преамбула · стр. L` or `Игрок #NN · <Обработчик> · стр. L`) plus the compiler message without click-to-jump behavior, and mark affected handlers with `!` badges and affected players on the pitch

#### Scenario: Errors panel toggles open/closed and resizes within clamped vertical bounds via its horizontal splitter
- **WHEN** the user clicks the "Ошибки компиляции" header to expand or collapse it, and drags its horizontal splitter vertically across minimum and maximum height limits while expanded
- **THEN** clicking the header toggles the errors panel open/closed, dragging the splitter while expanded resizes the errors panel height strictly within configured clamped bounds while keeping the code area usable, and dragging while collapsed is a no-op

#### Scenario: Saving and reverting code edits persist or restore handlers and preamble, with Revert re-running compilation check
- **WHEN** the user edits handler or preamble code and either clicks "Сохранить" or confirms "Отменить"
- **THEN** clicking "Сохранить" calls `saveTeam` with the updated handlers and preamble without invoking `checkTeam`, while confirming "Отменить" restores both handlers and preamble to the last saved snapshot and re-runs `checkTeam`

### Requirement: Team Editor FootballScript Syntax Highlighting and CodeMirror Integration

Every FootballScript handler and preamble input in the Team Editor SHALL be powered by CodeMirror 6 with syntax highlighting driven by an autonomous static catalog inside `ynwa-app/`, a calm four-color green IDE palette, line numbers, standard bracket matching, subtle active-line highlighting, and 4-space `Tab` indentation, without auto-closing brackets, inline lint diagnostics, or autocomplete.

#### Scenario: FootballScript syntax highlighting classifies language tokens into four semantic colors
- **WHEN** a handler or preamble code editor contains FootballScript keywords, actions, stdlib functions, `order by` keys, stdlib globals, string literals, numeric and boolean literals, `#` line comments, and grid cell/range tokens (`A1..Z40`)
- **THEN** the editor applies a calm four-color green IDE palette with one color for keywords, one shared color for standard-library symbols (actions, functions, order-by keys, globals), one shared color for literals (strings, numbers, booleans, grid cells), and one muted color for comments, while identifiers, operators, punctuation, and brackets keep the default text color, without misclassifying identifiers that merely start with a keyword prefix or text inside strings and comments

#### Scenario: Code editor provides line numbers, bracket matching, subtle active-line highlight, 4-space Tab indentation, and no auto-closing brackets
- **WHEN** the user interacts with a handler or preamble code editor
- **THEN** the editor renders a line-number gutter, highlights matching `()` and `[]` brackets around the cursor, applies a subtle highlight to the active line, inserts 4 spaces on `Tab`, and does NOT auto-insert closing characters when typing `(`, `[`, or `"`

#### Scenario: Switching players resets editor undo history without leaking edits across players
- **WHEN** the user edits a handler for player `#1`, switches to player `#9`, and triggers Undo (`Ctrl+Z` / `Cmd+Z`)
- **THEN** player `#9`'s handler retains its own source and does not revert to player `#1`'s code

#### Scenario: Autonomous frontend language catalog loads statically without backend or cross-repo coupling
- **WHEN** `ynwa-app/` builds and mounts the Team Editor
- **THEN** syntax highlighting reads exclusively from the generated static catalog `src/editor/footballScriptCatalog.json` bundled inside `ynwa-app/`, with zero runtime IPC calls and zero parent-directory imports

### Requirement: Team Editor Tactical Pitch and Set-Piece Taker Slot

The Team Editor left pane SHALL render an interactive 2D tactical pitch (`26×40` grid `A1..Z40`, own goal at bottom row `1`, opponent goal at top row `40`) with all 10 real engine modes, player selection (default `#1`), cell-snapped drag-and-drop, compiler-error badges, and a fixed-height bottom bar showing the play legend, a dedicated `"on_ball"` taker slot for own set pieces, or an opponent set-piece caption.

#### Scenario: Switching across all 10 real engine modes renders the corresponding formation and static set-piece ball landmark
- **WHEN** the user switches between the 2 paired play modes (`basic`+`attack`, `basic`+`defence`) and the 8 set-piece modes (`kick off own/opp`, `goal kick own/opp`, `corner own/opp left/right`)
- **THEN** the active mode button updates, play modes draw base markers, shifted ghost markers, displacement arrows, and the play legend, and set-piece modes draw positional markers alongside a static ball landmark at the corresponding restart point while keeping the canvas area height stable

#### Scenario: Clicking and dragging markers selects players and updates grid coordinates while marking the editor dirty without invalidating code check
- **WHEN** the user clicks a player marker on the pitch and drags either a base, shifted, or set-piece marker to a new grid cell
- **THEN** clicking selects that player, dragging snaps the edited position key to the target `A1..Z40` cell in real time, and changing a position enables "Сохранить" and "Отменить" without altering the "Проверить" button state

#### Scenario: Own set-piece modes display 10 positional markers on the pitch and a dedicated taker slot below that supports selection and role swap
- **WHEN** the user views any of the 4 own set-piece modes (`kick off own`, `goal kick own`, `corner own left`, `corner own right`), clicks the taker badge in the bottom bar, selects another positional player, and clicks the assign-taker button
- **THEN** only the 10 positional players are drawn on the pitch canvas while the `"on_ball"` player is shown in the bottom taker slot; clicking the taker badge selects the taker (disabling the assign button); selecting another player enables the assign button; and clicking assign moves the selected player into `"on_ball"` while moving the former taker onto the newly assigned player's freed grid cell and marking the editor dirty

#### Scenario: Saving and reverting persist or restore tactical positions and set-piece taker assignments
- **WHEN** the user drags a player marker or reassigns a set-piece taker and then either confirms "Отменить" or clicks "Сохранить"
- **THEN** confirming "Отменить" restores all tactical positions and `"on_ball"` assignments to the last saved snapshot without re-running `checkTeam`, while clicking "Сохранить" calls `saveTeam` with the updated `TeamDetails` (persisting the new cells and `"on_ball"` role) and disables "Сохранить" and "Отменить"

#### Scenario: Players with compiler errors display error badges on pitch markers and in the taker slot
- **WHEN** `checkTeam` reports handler errors for one or more players
- **THEN** players with handler errors show a red error badge on their pitch marker and on the taker badge in the bottom bar when that player is `"on_ball"`

### Requirement: Team Editor Lifecycle, Button-Indicators, and Confirmation Modals

Entering the Team Editor screen SHALL load the team via `getTeam` and budget rules via `getSkillBudgetRules`, run an initial `checkTeam`, and drive independent "Проверить", "Сохранить", and "Отменить" button-indicators (with red disabled "Сохранить" when skills exceed `skill_budget`) alongside styled IDE error and confirmation modals, discarding any stale in-flight responses if the user exits.

#### Scenario: Entering the editor loads the team and runs an initial compilation check
- **WHEN** the user opens the Team Editor screen while `getTeam` is pending, and `getTeam` then resolves followed by `checkTeam`
- **THEN** while loading the toolbar displays the team's `display_name` with "Проверить", "Сохранить", and "Отменить" disabled; once loaded and checked with zero errors, "Сохранить" and "Отменить" remain disabled and "Проверить" is muted with no error dot; if `checkTeam` returns compiler errors, "Проверить" is muted with a bright red error dot

#### Scenario: Button-indicators reflect clean check, compiler errors with a bright red dot, code edits, position edits, save, and revert
- **WHEN** the editor session transitions through position edits, skill edits, code edits, manual "Проверить", manual "Сохранить", and confirmed or canceled "Отменить"
- **THEN** position and skill edits enable "Сохранить" (unless team skills exceed `skill_budget`, in which case "Сохранить" is disabled with red error styling) and "Отменить" without changing "Проверить"; code edits enable "Сохранить" (when within budget) and "Отменить", brighten "Проверить", and clear any red error dot; "Проверить" checks the in-memory draft without saving; "Сохранить" persists positions, skills, and code via `saveTeam` without running `checkTeam` and disables "Сохранить" and "Отменить"; and "Отменить" opens a confirmation modal whose confirmation restores positions, skills, and code to the last saved snapshot (re-running `checkTeam` only if code differed) while cancel keeps the draft

#### Scenario: Load, check, and save failures display localized IDE error modals with appropriate recovery
- **WHEN** `getTeam`, `checkTeam`, or `saveTeam` rejects with a structured `ApiError` (including `INVALID_INPUT`, `STORAGE_ERROR`, `SIMULATION_ERROR`, `NOT_IMPLEMENTED`) or unexpected error
- **THEN** the editor displays a styled IDE error modal with a localized message: closing a `getTeam` failure modal returns to the Home screen, closing a `checkTeam` failure modal stays in the editor with "Проверить" active for retry, and closing a `saveTeam` failure modal stays in the editor with the unsaved draft preserved

#### Scenario: Back exits immediately when clean, prompts when dirty, and discards stale in-flight responses
- **WHEN** the user clicks "Назад" while clean (including while loading) or while dirty (from position, skill, or code edits), and cancels or confirms any exit confirmation modal
- **THEN** clicking "Назад" while clean immediately returns to the Home screen and ignores any still-pending `getTeam` or `checkTeam` responses that settle afterward, while clicking "Назад" while dirty opens a styled confirmation modal where cancel stays in the editor and confirm exits to the Home screen without saving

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

### Requirement: IPC Team Editor Commands and Frontend API

The Tauri shell SHALL expose async `get_team`, `save_team`, `get_skill_budget_rules`, and `check_team` IPC commands backed by `AppState.team_service` and `AppState.simulation_service` with serialized DTOs and `ApiErrorDto` error mapping (including `INVALID_INPUT`), consumed by the frontend exclusively through `getTeam`/`saveTeam`/`getSkillBudgetRules` in `src/api/teams.ts` and `checkTeam` in `src/api/simulation.ts`.

#### Scenario: Loading and saving a team through `get_team` and `save_team` IPC commands
- **WHEN** `get_team` or `save_team` is invoked against `AppState`
- **THEN** it delegates to `TeamService::get_team` or `TeamService::save_team` and returns serialized team DTO (including `skill_budget`) / unit success, or maps `ServiceError` to `ApiErrorDto` (`INVALID_INPUT`, `STORAGE_ERROR`, `SIMULATION_ERROR`, or `NOT_IMPLEMENTED`)

#### Scenario: Fetching skill budget rules and saving team skills through IPC commands
- **WHEN** `get_skill_budget_rules` is invoked against `AppState`
- **THEN** it delegates to `TeamService::get_skill_budget_rules` and returns serialized `SkillBudgetRulesDto`, or maps `ServiceError` to `ApiErrorDto` (`INVALID_INPUT`, `STORAGE_ERROR`, `SIMULATION_ERROR`, or `NOT_IMPLEMENTED`)

#### Scenario: Checking a team through the `check_team` IPC command
- **WHEN** `check_team` is invoked against `AppState` with preamble and player handler sources
- **THEN** it delegates to `SimulationService::check_team` and returns serialized `CheckTeamResultDto` (`errors` and `warnings` with source location `preamble`/`handler`, severity, line, col, and message), or maps `ServiceError` to `ApiErrorDto` (`INVALID_INPUT`, `SIMULATION_ERROR`, `STORAGE_ERROR`, or `NOT_IMPLEMENTED`)

#### Scenario: Consuming team editor contracts exclusively through `src/api/`
- **WHEN** frontend code calls `getTeam(teamId)`, `saveTeam(teamId, team)`, `getSkillBudgetRules()`, or `checkTeam(source)` in `src/api/teams.ts` and `src/api/simulation.ts`
- **THEN** each helper invokes the corresponding Tauri command with the expected payload shape and returns typed `Promise` DTOs matching the Rust serialization contract

### Requirement: Local Batch Simulation Service

The application service layer SHALL define an async `SimulationService::run_match` accepting `{ team_a_id, team_b_id }` and returning `ynwa_replay_format::MatchReplay`. `LocalSimulationService` SHALL run compiled filesystem teams and Lua preambles on a blocking worker thread via `ReplaySampler` (`20 Hz`) using service-owned defaults (`240 s`, `1/60 s`, `temperature = 0.7`, random `seed`) overridable in service config for deterministic tests.

#### Scenario: Executing local batch simulation into MatchReplay
- **WHEN** `LocalSimulationService::run_match` is invoked with valid `team_a_id` and `team_b_id` (including identical team IDs for a mirror match)
- **THEN** it compiles both teams, advances the football simulation to the configured duration (defaulting to `240 s`) on a blocking thread, and returns a `MatchReplay` whose `header` carries field dimensions, `zones`, both team summaries, and all players, whose `frames` include frame `0` at `timestamp_ms = 0` and the final frame at `header.duration_ms`, and whose `events` include at least the initial `StatsSnapshot` and `StageChange` at `timestamp_ms = 0`

#### Scenario: Reporting team loading or compilation failures as structured errors
- **WHEN** `LocalSimulationService::run_match` is invoked with a nonexistent team ID, a team containing invalid FootballScript/TOML, or a missing preambles directory
- **THEN** it returns `Err(ServiceError::Simulation(...))` with a descriptive message without panicking

### Requirement: Team FootballScript Compilation Check Service

The application service layer SHALL extend `SimulationService` with an asynchronous `check_team(request)` operation that validates the request roster upfront, compiles the supplied FootballScript preamble and player handlers using standard football analysis rules without reading or writing team storage, and returns structured source errors and warnings with typed locations, 1-based line/column, and rendered diagnostic messages.

#### Scenario: Checking a valid team returns no errors and preserves compiler warnings
- **WHEN** `check_team` is invoked with a valid 11-player FootballScript team (including a team containing an unused preamble block)
- **THEN** it returns `Ok(CheckTeamResult)` with an empty `errors` list and any emitted compiler warnings (e.g., unused preamble block) carrying `severity: Warning`, typed location (`preamble` or `handler(player, handler_id)`), 1-based `line`/`col`, and rendered `message`

#### Scenario: Checking a team with preamble or handler errors returns structured diagnostics with locations
- **WHEN** `check_team` is invoked with a FootballScript syntax or semantic error in the preamble or in one or more player handlers
- **THEN** it returns `Ok(CheckTeamResult)` whose `errors` contain structured source diagnostics with `severity: Error`, exact location (`preamble` or `handler(player, handler_id)`), 1-based `line`/`col`, and rendered `message`

#### Scenario: Rejecting malformed check requests with invalid-input errors
- **WHEN** `check_team` is invoked with a malformed request (such as wrong player count, missing player number, duplicate player number, or out-of-range player number — even if the preamble also contains syntax errors)
- **THEN** it rejects the request upfront with `Err(ServiceError::InvalidInput(...))` rather than returning a compilation result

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

### Requirement: Match Playback Pitch Cues (Dot Trails, Launch Arrows, Contest Rings)

The Match screen SHALL provide a single toggle checkbox in the bottom `match-controls` bar (disabled by default) that enables all geometric pitch cues rendered on the 2D canvas without text overlays: run dot trails (`Move`), `Launch` arrows, and `PossessionContest` winner rings. Per-player cue geometry SHALL use the cue player's team kit color so cues of opposite teams are distinguishable.

#### Scenario: Bottom match controls include a single pitch-cues toggle disabled by default
- **WHEN** the Match playback screen opens for a match
- **THEN** the bottom `match-controls` bar renders one localized checkbox toggle (`data-testid="match-cues-toggle"`) in the unchecked state by default, and no run trails, launch arrows, or contest rings are drawn while it is unchecked

#### Scenario: Run cues render a fading team-colored dot trail and coalesce repeated targets
- **WHEN** pitch cues are enabled and `playTimeMs` falls within the `400 ms` active window of a `Move` `TargetCue`
- **THEN** the canvas draws a trail of dots in the cue player's team kit color in front of the player along the direction to the target, where the full trail length is `clamp(D * 0.25, 6 px, 96 px)` for on-screen target distance `D` and shrinks by `(1 - progress)` but not below `6 px`; the dot count is `clamp(round(currentTrailLength / 6.5 px), 2, 12)` so farther targets show longer trails with more dots while spacing stays bounded, dot radii scale with spacing within `0.8..2.2 px` with a slight taper, the trail fades fast over the second half of the window, and no separate target dot is drawn; repeated `Move` cues for the same player whose target changes by less than `200 cm` within `1500 ms` are coalesced into one cue, a meaningful target change replaces the player's active `Move` cue, and cues shorter than the minimum visible threshold are skipped

#### Scenario: Ball cues render team-colored Launch arrows and a winner-colored contest ring
- **WHEN** pitch cues are enabled and `playTimeMs` falls within the active window of a `Launch` `TargetCue` (`650 ms`) or `PossessionContest` (`500 ms`)
- **THEN** the canvas draws a shrinking `Launch` arrow in the cue player's team kit color whose tip stays at `(target_x_cm, target_z_cm)` while its tail contracts toward the target, and draws one expanding, fading ring in the winning player's team kit color around the contest `winner` player with ring radius expanding from `9 px` to `24 px` over the `500 ms` window; no other contest participants receive rings

#### Scenario: Toggling pitch cues updates rendering immediately including while paused without re-running simulation
- **WHEN** the user toggles the pitch-cues checkbox during active playback or while paused
- **THEN** the canvas immediately redraws with all cue layers shown or hidden at the current `playTimeMs` without invoking `runMatch` again and without resetting playback time or state
