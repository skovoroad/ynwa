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

### Requirement: Async Task Template Listing Service

The application service layer SHALL provide a dedicated asynchronous `TaskTemplateService` contract exposing `list_templates()` over service-owned `TaskTemplate` entries (`id`, `name`, `group: TaskGroup::Play | SetPiece`, `description`, `code`), backed by `TaskTemplateStorage` without exposing filesystem paths or `ynwa-tasks` types.

#### Scenario: Listing task templates via TaskTemplateService
- **WHEN** `list_templates` is invoked against a templates directory containing valid `*.toml` task templates
- **THEN** it returns a deterministic `id`-sorted list of service-owned `TaskTemplate` values preserving `id`, `name`, `group`, `description`, and `code`

#### Scenario: Handling missing or unreadable templates directory
- **WHEN** `list_templates` is invoked against a nonexistent, unreadable, or corrupted templates directory
- **THEN** it returns `Err(ServiceError::Storage(...))` with a descriptive message without panicking

### Requirement: Async Task Template Check and Save Service

`TaskTemplateService` SHALL provide async `check_template(request)` and `save_template(request)` operations over service-owned types. `check_template` SHALL compile `{ description, code }` via `ynwa-tasks::validate_template` and return compensated `CodeDiagnostic` errors and warnings. `save_template` SHALL trim `name` and `description`, enforce non-blank case-insensitively unique `name`, existing `id` on update, UUID v4 on create, and error-free compilation, persisting via `TaskTemplateStorage`.

#### Scenario: Checking template description and code returns compensated errors and warnings
- **WHEN** `check_template` is invoked with `{ description, code }` containing valid FootballScript (including empty `code` or code producing non-blocking warnings), a syntax/semantic error inside `code`, or an invalid `{let ...}` default inside `description`
- **THEN** valid templates return `Ok(CheckTemplateResult)` with empty `errors` and any compensated `warnings`, errors inside `code` report 1-based `line` relative to `code`, and diagnostics inside the `{let ...}` description prefix report `line = 0` and `col = 0`

#### Scenario: Creating a new template generates a UUID, trims fields, and persists valid code
- **WHEN** `save_template` is invoked with `id: None`, surrounding whitespace in `name` and `description`, a `group`, and valid FootballScript (including code that emits compiler warnings)
- **THEN** the service trims `name` and `description`, generates a lowercase UUID v4 `id`, writes `<id>.toml` via `TaskTemplateStorage` (creating a missing templates directory if needed), returns the persisted `TaskTemplate` with the generated `id`, and a subsequent `list_templates` includes it

#### Scenario: Updating an existing template preserves its id and allows changing group
- **WHEN** `save_template` is invoked with `id: Some(existing_id)` and updated `name` (either unchanged case-insensitively or a new unique name), changed `group` (`Play` <-> `SetPiece`), updated `description`, and valid `code`
- **THEN** the service overwrites `<existing_id>.toml` with trimmed `name` and `description`, preserves `existing_id`, and returns the updated `TaskTemplate`

#### Scenario: Rejecting invalid, blank, duplicate-name, uncompilable, or nonexistent-id template saves
- **WHEN** `save_template` is invoked with a blank/whitespace `name`, a `name` matching another template case-insensitively after trimming, an invalid or nonexistent `id` on update (`Some(id)`), or uncompilable `{ description, code }`
- **THEN** the service returns `Err(ServiceError::InvalidInput(...))` without writing or modifying any template file on disk

### Requirement: Async Team Load and Save Service

The application service layer SHALL provide asynchronous `get_team(team_id)`, `save_team(team_id, team)`, and `get_skill_budget_rules()` operations over service-owned team data (with immutable `skill_budget: Option<u32>` and per-player 7-slot `tasks: PlayerTasks`), allowing uncompilable inline code or invalid parameter drafts while enforcing roster integrity, step-10 skills (`10..=100`), `skill_budget` immutability, and team budget limits on both load and save.

#### Scenario: Loading a full team by opaque identifier
- **WHEN** `get_team` is invoked with the opaque `team_id` of an existing valid filesystem team (whose skills are step-10 and within `skill_budget`)
- **THEN** it returns the team's `team_id`, `display_name`, `skill_budget`, and all 11 players ordered by tactical number `1..=11`, each carrying its static attributes, `play_positions`, `set_piece_positions`, and all 7 `tasks` (`Templated` or `InlineCode`) without exposing filesystem paths

#### Scenario: Saving an edited team including uncompilable FootballScript drafts
- **WHEN** `save_team` is invoked with an existing `team_id`, unchanged `skill_budget`, valid discrete player skills within `skill_budget`, and updated positions, player names (including empty names), templated tasks (including invalid parameter override strings), or uncompilable inline code tasks
- **THEN** it persists the complete team to storage without running the FootballScript compiler, and a subsequent `get_team` returns the exact saved data

#### Scenario: Rejecting invalid request payloads with invalid-input errors and storage failures with storage errors
- **WHEN** `get_team` or `save_team` is invoked with an invalid `team_id` (including path-traversal values), wrong roster size, duplicate/out-of-range player numbers, static attribute outside `10..=100` or not divisible by `10`, total skill cost exceeding the team's `skill_budget`, or a `save_team` payload attempting to change `skill_budget`, OR `get_team` is invoked for a nonexistent, corrupted, non-step-10, or over-budget team on disk
- **THEN** invalid request payloads return `Err(ServiceError::InvalidInput(...))` and missing, corrupted, non-step-10, or over-budget storage entries on `get_team` return `Err(ServiceError::Storage(...))` with descriptive messages without panicking

#### Scenario: Fetching skill budget rules returns preset tiers and core cost table
- **WHEN** `get_skill_budget_rules` is invoked on `TeamService`
- **THEN** it returns the application-owned preset budgets (`[Some(300), Some(500), Some(750), Some(1000), None]`) and the 10-entry progressive skill cost table from `ynwa-core`

#### Scenario: Saving team skills persists only static attributes and enforces team budget
- **WHEN** `save_team` is invoked for an existing `team_id` with updated discrete static attributes within the persisted `skill_budget` and unchanged tactical positions and player tasks (without a separate `save_team_skills` operation)
- **THEN** it persists the updated static attributes while preserving unchanged tactical positions, tasks, and `skill_budget`, and a subsequent `get_team` returns the updated static attributes alongside the unchanged tactic and tasks

### Requirement: Teams Directory Resolution

The desktop shell SHALL resolve the filesystem teams directory from the `YNWA_TEAMS_DIR` environment variable when set and non-empty, falling back to the repository `teams` directory resolved via `CARGO_MANIFEST_DIR` (`../../teams`) otherwise.

#### Scenario: Resolving teams directory from environment or default
- **WHEN** the desktop shell resolves the teams directory with `YNWA_TEAMS_DIR` unset or empty
- **THEN** it selects `Path::new(env!("CARGO_MANIFEST_DIR")).join("../../teams")`; when `YNWA_TEAMS_DIR` is set to a non-empty path, it selects that path

### Requirement: Templates Directory Resolution

The desktop shell SHALL resolve the filesystem templates directory from the `YNWA_TEMPLATES_DIR` environment variable when set and non-empty, falling back to the repository `templates` directory resolved via `CARGO_MANIFEST_DIR` (`../../templates`) otherwise.

#### Scenario: Resolving templates directory from environment or default
- **WHEN** the desktop shell resolves the templates directory with `YNWA_TEMPLATES_DIR` unset or empty
- **THEN** it selects `Path::new(env!("CARGO_MANIFEST_DIR")).join("../../templates")`; when `YNWA_TEMPLATES_DIR` is set to a non-empty path, it selects that path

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

The Team Editor screen SHALL render in the green IDE theme with a top toolbar (team `display_name` on the left and "Назад" on the far right, with no "Проверить", "Сохранить", or "Отменить" buttons) and a three-column workspace shell (left 2D tactical pitch, center tasks editor, right skills inspector, pointer-draggable clamped splitters, and a heading-free right panel collapsing to a `«` rail without any over-budget indicator).

#### Scenario: Top toolbar displays team name on the left and action controls with Back on the right
- **WHEN** the Team Editor screen is rendered for a selected team
- **THEN** the top toolbar displays only the team's `display_name` on the left and "Назад" on the far right (with no "Проверить", "Сохранить", "Отменить", "Скиллы", color swatch, tactic/version selector, or match button), and once loaded the left pane renders the 2D tactical pitch editor, the center pane renders the tasks editor, and the right pane renders the inline skills inspector

#### Scenario: Three-column shell supports pointer-draggable splitters with clamped bounds
- **WHEN** the user drags the left-center or center-right vertical splitter horizontally across the workspace, including past minimum and maximum width limits
- **THEN** the corresponding pane width updates smoothly during the drag and clamps strictly within its configured minimum and maximum bounds while the center pane retains usable width

#### Scenario: Right inspector panel collapses to a vertical rail and re-expands to its previous width
- **WHEN** the user clicks the right panel collapse button (`»`) and then clicks the collapsed vertical rail (`«`)
- **THEN** collapsing hides the center-right splitter and expanded panel body and shows the collapsed `«` rail without any "Инспектор" heading or over-budget indicator, and re-expanding restores the right panel to its previous width and shows the center-right splitter again

### Requirement: Team Editor Hard-Cap Skills Inspector

The Team Editor right pane SHALL render only the collapsible `"Скиллы · #NN"` section (open by default, with no FootballScript help sections, edit button, or AI section), displaying a compact team budget bar and the selected player's 5 static attributes with hard-cap budget enforcement against `getSkillBudgetRules()`.

#### Scenario: Skills inspector displays the selected player's 5 static attributes with 10-tier color bars
- **WHEN** the Team Editor loads a team and displays the right inspector pane for the active player
- **THEN** the right inspector renders only the `"Скиллы · #NN"` accordion section (`#01`..`#11`, open by default, with no help sections, edit button, or AI section), containing a compact team budget bar (showing "Бюджет команды", `spent / limit`, progress bar, and remaining points for capped teams, or "Без ограничений" and `spent / 1705` for unlimited teams) and all 5 static attributes (`speed_rate`, `reaction_rate`, `tackle_rate`, `shot_power`, `shot_accuracy`) in two-row layout with 10 color-coded step cubes `10..100` displaying each step's cost

#### Scenario: Switching active players updates the inspector header and skill values
- **WHEN** the user selects a different player on the tactical pitch or clicks the set-piece taker badge in the bottom bar
- **THEN** the skills inspector header updates to the newly selected player's `#NN` number and all 5 skill rows update immediately while the team budget bar reflects the full roster total

#### Scenario: Inspector skills accordion toggles independently of the right panel collapse rail
- **WHEN** the user clicks the skills accordion header to collapse and re-expand the section, and collapses/re-expands the right panel via `»` / `«`
- **THEN** clicking the accordion header hides and restores the budget bar and 5 skill rows cleanly, and collapsing/re-expanding the right panel preserves the selected player's skill display

#### Scenario: Hard-cap skill editing disables cubes exceeding skill budget and auto-saves valid clicks
- **WHEN** a capped team is open in the skills inspector and selecting a higher tier cube for a skill would raise total team skill cost above `skill_budget`
- **THEN** every cube whose resulting total cost exceeds `skill_budget` is rendered disabled and ignores clicks, while every affordable cube remains enabled and immediately updates the player's skill and triggers auto-save on click

#### Scenario: Unlimited team displays no-limit budget bar with all cubes enabled
- **WHEN** the user edits skills in the right inspector for a team whose `skill_budget` is `null`
- **THEN** the budget bar displays "Без ограничений" alongside `spent / 1705` and a progress bar scaled against `1705`, keeps all 10 cubes enabled for every skill, and triggers auto-save on click

### Requirement: Team Editor Tasks Pane and Task Selection Modal

The Team Editor center pane SHALL render player-scoped play and set-piece task tabs («Задания игрока №N» and «Стандарты игрока №N») alongside the library-wide «Шаблоны» tab, a multi-open 7-situation accordion of task cards with inline parameter editing, and an "Изменить задание" modal providing a filterable Template Picker tab (sorted alphabetically by `name`) and a Direct Code tab with side FootballScript help and validation.

#### Scenario: Play and Set-Piece task tabs display player-scoped headers and 7 situation cards
- **WHEN** the user views the Team Editor center pane for a selected player, toggles situation accordions, switches between the play and set-piece tabs, and selects another player on the pitch
- **THEN** the tab bar displays «Задания игрока №N», «Стандарты игрока №N», and «Шаблоны» (updating `N` on player switch, with no `#NN` pill and no global compiler errors panel); the play tab lists the 4 play situations (`i_have_ball`, `ball_is_free`, `team_has_ball`, `opponent_has_ball`) and the set-piece tab lists the 3 set-piece situations (`i_have_set_piece`, `team_has_set_piece`, `opponent_has_set_piece`); each card displays its task badge, template name (or missing-template fallback when `template_id` is absent) and description flow or read-only inline code block, plus an "Изменить задание" button

#### Scenario: Editing template parameter values inline updates read-only references and auto-saves on blur
- **WHEN** a player slot uses a template containing `{let param = default}` and a back-reference `{param}`, and the user edits the inline `<input>` value and blurs it
- **THEN** the `<input>` displays and edits only the value (never `let param =`), the `{param}` read-only back-reference immediately reflects the current value, typing does not fire debounced saves, and blurring the `<input>` (or exiting the editor while focused) persists the updated `params` via auto-save

#### Scenario: Template Picker modal filters templates by group, preserves current template visibility, and keeps params on re-select
- **WHEN** the user opens "Изменить задание" on a slot, switches the `Игра | Стандарт | Все` filter, inspects the collapsible description and read-only code previews, and confirms a template
- **THEN** the filter defaults to the current slot's group (`Игра` for play slots, `Стандарт` for set-piece slots); visible templates are ordered alphabetically by `name` (`localeCompare('ru')`, `id` tie-break); switching filters updates the list while always keeping the slot's currently assigned template visible regardless of filter; confirming a different template replaces the slot with `kind: "template"` and empty `params` (and triggers auto-save); confirming the already-assigned template preserves its existing `params`

#### Scenario: Direct Code modal copies current template source, displays side FootballScript help, checks code with player context, and blocks Apply on errors while allowing warnings
- **WHEN** the user switches to the «Прямой код» tab of "Изменить задание", optionally clicks "Взять код текущего шаблона", interacts with the side FootballScript help sections (`"Справка::Библиотека"`, `"Справка::FootballScript"`), edits code, clicks "Проверить", and clicks "Применить"
- **THEN** "Взять код текущего шаблона" is shown only when the slot currently references a resolvable template and fills the editor with the expanded `let`-prefix + template `code`; the side help sections toggle independently with selectable text; "Проверить" calls `checkTaskCode({ code, player_number })` and opens the diagnostics drawer displaying errors and warnings; "Применить" runs `checkTaskCode` and blocks saving when errors exist (opening the drawer), while saving `kind: "code"` and closing the modal (triggering auto-save) when zero errors occur even if warnings are present

### Requirement: Team Editor Templates Library Tab and Template Editor Modal

The Team Editor center pane SHALL provide a third "Шаблоны" tab listing all templates sorted alphabetically by `name` with total count, `+ Создать`, category badges, current-team slot usage counts, expandable descriptions, and `✎` edit actions (no delete button). It SHALL open a Create/Edit Template modal with inline `name` validation, editable `Игра | Стандарт` toggle, description textarea, FootballScript code editor with side help, diagnostics drawer, "Проверить", and "Сохранить".

#### Scenario: Templates tab lists all templates sorted by name with category badges, usage counts, and expandable descriptions
- **WHEN** the user switches to the "Шаблоны" tab in the Team Editor center pane and clicks a template row to expand and collapse it
- **THEN** the tab shows the total template count (`Всего шаблонов: N`), the `+ Создать` button, and every template ordered alphabetically by `name` (`localeCompare('ru')`, `id` tie-break) with its category badge (`Игра` / `Стандарт`), an `✎` edit button (and no delete button), and a usage counter (`· N сл.`) shown only for templates used in one or more slots across the open team's 11 players; expanding a row reveals its formatted description with parameter pills

#### Scenario: Creating a template validates name inline, checks code with description-prefix diagnostics, blocks save on errors, allows warnings, and refreshes the editor library
- **WHEN** the user clicks `+ Создать`, tests blank or duplicate names (case-insensitively after trimming), enters invalid `{let ...}` defaults or invalid `code`, clicks "Проверить" and "Сохранить", fixes errors while optionally leaving compiler warnings, and clicks "Сохранить"
- **THEN** blank or duplicate names display a localized inline error below the name input and block saving without invoking `saveTemplate`; "Проверить" calls `checkTemplate` regardless of name validity and displays errors/warnings in the drawer (`описание:` for `line = 0`, `стр. N:` for `line > 0`); "Сохранить" calls `checkTemplate` and blocks persistence when compiler errors exist, persists via `saveTemplate({ id: null, ... })` with trimmed `name` and `description` when zero errors occur (even with warnings), closes the modal, updates the open editor's template list without invoking `saveTeam`, and makes the new template immediately visible in the "Шаблоны" tab and in "Изменить задание"

#### Scenario: Editing an existing template updates its name, group, description, and code across the open team editor
- **WHEN** the user clicks `✎` on an existing template row, modifies its `name`, switches its `group` (`Игра` <-> `Стандарт`), edits its `description` and `code`, and saves
- **THEN** the modal pre-fills all fields from the selected template (excluding the template's own `id` from duplicate-name checks), persists via `saveTemplate({ id: template.id, ... })`, closes on success, and immediately reflects the updated name, category badge, and description in the "Шаблоны" tab, the player task cards referencing that template, and "Изменить задание"

#### Scenario: Handling template check and save transport errors without discarding the modal draft
- **WHEN** `checkTemplate` or `saveTemplate` rejects with a structured `ApiError` or unexpected error while the Create/Edit Template modal is open
- **THEN** the editor displays `EditorErrorModal` with a localized error message above the template modal, and closing `EditorErrorModal` (via button or `Escape`) keeps the Create/Edit Template modal open with all unsaved draft fields intact

### Requirement: Team Editor FootballScript Syntax Highlighting and CodeMirror Integration

Every FootballScript handler input in the Team Editor SHALL be powered by CodeMirror 6 with syntax highlighting driven by an autonomous static catalog inside `ynwa-app/`, a calm four-color green IDE palette, line numbers, standard bracket matching, subtle active-line highlighting, and 4-space `Tab` indentation, without auto-closing brackets, inline lint diagnostics, or autocomplete.

#### Scenario: FootballScript syntax highlighting classifies language tokens into four semantic colors
- **WHEN** a handler code editor contains FootballScript keywords, actions, stdlib functions, `order by` keys, stdlib globals, string literals, numeric and boolean literals, `#` line comments, and grid cell/range tokens (`A1..Z40`)
- **THEN** the editor applies a calm four-color green IDE palette with one color for keywords (the 26 reserved keywords without `block` and `use`), one shared color for standard-library symbols (actions, functions, order-by keys, globals), one shared color for literals (strings, numbers, booleans, grid cells), and one muted color for comments, while identifiers (including `block` and `use`), operators, punctuation, and brackets keep the default text color, without misclassifying identifiers that merely start with a keyword prefix or text inside strings and comments

#### Scenario: Code editor provides line numbers, bracket matching, subtle active-line highlight, 4-space Tab indentation, and no auto-closing brackets
- **WHEN** the user interacts with a handler code editor
- **THEN** the editor renders a line-number gutter, highlights matching `()` and `[]` brackets around the cursor, applies a subtle highlight to the active line, inserts 4 spaces on `Tab`, and does NOT auto-insert closing characters when typing `(`, `[`, or `"`

#### Scenario: Switching players resets editor undo history without leaking edits across players
- **WHEN** the user edits a handler for player `#1`, switches to player `#9`, and triggers Undo (`Ctrl+Z` / `Cmd+Z`)
- **THEN** player `#9`'s handler retains its own source and does not revert to player `#1`'s code

#### Scenario: Autonomous frontend language catalog loads statically without backend or cross-repo coupling
- **WHEN** `ynwa-app/` builds and mounts the Team Editor
- **THEN** syntax highlighting reads exclusively from the generated static catalog `src/editor/footballScriptCatalog.json` bundled inside `ynwa-app/`, with zero runtime IPC calls and zero parent-directory imports

### Requirement: Team Editor Tactical Pitch and Auto-Saving Set-Piece Taker Slot

The Team Editor left pane SHALL render an interactive 2D tactical pitch (`26×40` grid `A1..Z40`, own goal at row `1`, opponent goal at row `40`) with all 10 real engine modes, player selection (default `#1`), cell-snapped drag-and-drop committing auto-save on drag end, no compiler-error badges, and a fixed-height bottom bar for play legend, own set-piece `"on_ball"` taker swap, or opponent caption.

#### Scenario: Switching across all 10 real engine modes renders the corresponding formation and static set-piece ball landmark
- **WHEN** the user switches between the 2 paired play modes (`basic`+`attack`, `basic`+`defence`) and the 8 set-piece modes (`kick off own/opp`, `goal kick own/opp`, `corner own/opp left/right`)
- **THEN** the active mode button updates, play modes draw base markers, shifted ghost markers, displacement arrows, and the play legend, and set-piece modes draw positional markers alongside a static ball landmark at the corresponding restart point while keeping the canvas area height stable

#### Scenario: Clicking and dragging markers selects players, previews grid coordinates live, and commits on drag end
- **WHEN** the user clicks a player marker on the pitch and drags either a base, shifted, or set-piece marker across grid cells and releases the pointer
- **THEN** clicking selects that player, dragging snaps and renders the edited position key to the target `A1..Z40` cell in real time without firing intermediate saves, and releasing the pointer after a position change triggers auto-save once

#### Scenario: Own set-piece modes display 10 positional markers on the pitch and a dedicated taker slot below that supports selection and role swap
- **WHEN** the user views any of the 4 own set-piece modes (`kick off own`, `goal kick own`, `corner own left`, `corner own right`), clicks the taker badge in the bottom bar, selects another positional player, and clicks the assign-taker button
- **THEN** only the 10 positional players are drawn on the pitch canvas (with no compiler-error badges on markers or on the taker badge) while the `"on_ball"` player is shown in the bottom taker slot; clicking the taker badge selects the taker (disabling the assign button); selecting another player enables the assign button; and clicking assign moves the selected player into `"on_ball"` while moving the former taker onto the newly assigned player's freed grid cell and immediately triggering auto-save

### Requirement: Team Editor Auto-Save Lifecycle and Modals

Entering the Team Editor screen SHALL load the team, skill budget rules, and templates without running any global compilation check, serialize and coalesce auto-save calls on every committed edit without debounce, await active saves on exit, show styled IDE error modals on failures, and prompt exit confirmation on "Назад" only when the last auto-save failed.

#### Scenario: Entering the editor loads team, budget rules, and templates without running global check
- **WHEN** the user opens the Team Editor screen
- **THEN** the editor fetches `getTeam`, `getSkillBudgetRules`, and `listTemplates` in parallel without calling any global team check command, renders the team's `display_name` and "Назад" in the toolbar, and renders all three panes once loaded

#### Scenario: Auto-save serializes and coalesces edits across positions, skills, and tasks without debounce
- **WHEN** the user commits edits (ending a pitch marker drag, reassigning a set-piece taker, clicking a skill cube, confirming a template or inline code in the modal, or blurring an edited parameter input), including issuing a new edit while a previous `saveTeam` request is still in flight
- **THEN** the first edit immediately invokes `saveTeam` without debounce; any edits occurring while a save is in flight are coalesced into a single follow-up `saveTeam` call carrying the latest team state once the active call settles, preventing out-of-order overwrites

#### Scenario: Back awaits active auto-save, exits immediately when clean, and prompts on failed save
- **WHEN** the user clicks "Назад" while clean, while an auto-save is currently in flight, or after the last auto-save failed
- **THEN** clicking "Назад" while clean (after flushing any focused edited parameter input) exits immediately and discards any stale in-flight load responses; clicking "Назад" while an auto-save is in flight waits for that save to settle and exits on success (or opens the save error modal on failure without exiting); clicking "Назад" when the last auto-save failed opens a styled confirmation modal where cancel stays in the editor and confirm exits to the Home screen without saving

#### Scenario: Load, template-list, check, and save failures display localized IDE error modals
- **WHEN** `getTeam`, `getSkillBudgetRules`, `listTemplates`, `checkTaskCode`, `saveTeam`, `checkTemplate`, or `saveTemplate` rejects with a structured `ApiError` or unexpected error
- **THEN** the editor displays a styled IDE error modal with a localized message: closing an initial load failure modal (`getTeam` / `getSkillBudgetRules` / `listTemplates`) returns to the Home screen, while closing a `checkTaskCode`, `saveTeam`, `checkTemplate`, or `saveTemplate` failure modal keeps the user in the editor (and keeps any open picker or template modal draft intact)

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

### Requirement: IPC Task-Based Team Editor Commands and Frontend API

The Tauri shell SHALL expose async `get_team`, `save_team`, `get_skill_budget_rules`, `list_templates`, `check_template`, `save_template`, and `check_task_code` IPC commands backed by `AppState.team_service`, `AppState.template_service`, and `AppState.simulation_service`, consumed by the frontend exclusively through `src/api/teams.ts`, `src/api/templates.ts`, and `src/api/simulation.ts`. The superseded `check_team` command SHALL NOT exist.

#### Scenario: Loading and saving a team through `get_team` and `save_team` IPC commands
- **WHEN** `get_team` or `save_team` is invoked against `AppState`
- **THEN** it delegates to `TeamService::get_team` or `TeamService::save_team` and returns serialized `TeamDetailsDto` (including `skill_budget` and per-player 7-slot `tasks`, without `handlers`) / unit success, or maps `ServiceError` to `ApiErrorDto` (`INVALID_INPUT`, `STORAGE_ERROR`, `SIMULATION_ERROR`, or `NOT_IMPLEMENTED`)

#### Scenario: Fetching skill budget rules through `get_skill_budget_rules` IPC command
- **WHEN** `get_skill_budget_rules` is invoked against `AppState`
- **THEN** it delegates to `TeamService::get_skill_budget_rules` and returns serialized `SkillBudgetRulesDto`, or maps `ServiceError` to `ApiErrorDto`

#### Scenario: Listing task templates through the `list_templates` IPC command
- **WHEN** `list_templates` is invoked against `AppState`
- **THEN** it delegates to `TaskTemplateService::list_templates` and returns serialized `Vec<TaskTemplateDto>` (`id`, `name`, `group`, `description`, `code`), or maps `ServiceError` to `ApiErrorDto`

#### Scenario: Checking a task template through the `check_template` IPC command
- **WHEN** `check_template` is invoked against `AppState` with `{ description, code }`
- **THEN** it delegates to `TaskTemplateService::check_template` and returns serialized `CheckTemplateResultDto` (`errors` and `warnings` of `CodeDiagnosticDto`), or maps `ServiceError` to `ApiErrorDto`

#### Scenario: Saving a task template through the `save_template` IPC command
- **WHEN** `save_template` is invoked against `AppState` with `{ id, name, group, description, code }`
- **THEN** it delegates to `TaskTemplateService::save_template` and returns serialized `TaskTemplateDto` on success, or maps `ServiceError` to `ApiErrorDto` (`INVALID_INPUT`, `STORAGE_ERROR`, `SIMULATION_ERROR`, or `NOT_IMPLEMENTED`)

#### Scenario: Checking inline task code through the `check_task_code` IPC command
- **WHEN** `check_task_code` is invoked against `AppState` with `{ code, player_number }`
- **THEN** it delegates to `SimulationService::check_task_code` and returns serialized `CheckTaskCodeResultDto` (`errors` and `warnings` with `severity`, `line`, `col`, and `message`, without `location`), or maps `ServiceError` to `ApiErrorDto`

#### Scenario: Consuming team editor contracts exclusively through `src/api/`
- **WHEN** frontend code calls `getTeam(teamId)`, `saveTeam(teamId, team)`, `getSkillBudgetRules()`, `listTemplates()`, `checkTemplate(request)`, `saveTemplate(request)`, or `checkTaskCode(request)` in `src/api/teams.ts`, `src/api/templates.ts`, and `src/api/simulation.ts`
- **THEN** each helper invokes the corresponding Tauri command with the expected payload shape and returns typed `Promise` DTOs matching the Rust serialization contract

### Requirement: Local Batch Simulation Service

The application service layer SHALL define an async `SimulationService::run_match` accepting `{ team_a_id, team_b_id }` and returning `ynwa_replay_format::MatchReplay`. `LocalSimulationService` SHALL run compiled filesystem task-based teams (resolving templates from `templates_dir`) and Lua preambles on a blocking worker thread via `ReplaySampler` (`20 Hz`) using service-owned defaults (`240 s`, `1/60 s`, `temperature = 0.7`, random `seed`) overridable in service config for deterministic tests.

#### Scenario: Executing local batch simulation into MatchReplay
- **WHEN** `LocalSimulationService::run_match` is invoked with valid `team_a_id` and `team_b_id` (including identical team IDs for a mirror match)
- **THEN** it compiles both task-based teams against `templates_dir`, advances the football simulation to the configured duration (defaulting to `240 s`) on a blocking thread, and returns a `MatchReplay` whose `header` carries field dimensions, `zones`, both team summaries, and all players, whose `frames` include frame `0` at `timestamp_ms = 0` and the final frame at `header.duration_ms`, and whose `events` include at least the initial `StatsSnapshot` and `StageChange` at `timestamp_ms = 0`

#### Scenario: Reporting team loading or compilation failures as structured errors
- **WHEN** `LocalSimulationService::run_match` is invoked with a nonexistent team ID, a team referencing a missing template or containing invalid FootballScript/TOML, or a missing preambles directory
- **THEN** it returns `Err(ServiceError::Simulation(...))` with a descriptive message without panicking

### Requirement: Task Inline Code Check Service

The application service layer SHALL extend `SimulationService` with an asynchronous `check_task_code(request)` operation accepting `{ code: String, player_number: Option<u32> }` that validates standalone FootballScript code via `ynwa-tasks` against standard football analysis rules without reading or writing team storage, returning `{ errors, warnings }` of service-owned `CodeDiagnostic { severity, line, col, message }` without location metadata.

#### Scenario: Checking valid inline task code returns warnings with player context
- **WHEN** `check_task_code` is invoked with valid FootballScript (including empty code or code referencing `player_number` inside `teammates[...]`)
- **THEN** it returns `Ok(CheckTaskCodeResult)` with an empty `errors` list and any emitted compiler warnings (including the self-in-teammates warning when `player_number` matches) carrying `severity: Warning`, 1-based `line`/`col`, and rendered `message`

#### Scenario: Checking invalid inline task code returns errors without location metadata
- **WHEN** `check_task_code` is invoked with a FootballScript syntax or semantic error (or an out-of-range `player_number` outside `1..=11`)
- **THEN** compiler errors return `Ok(CheckTaskCodeResult)` whose `errors` carry `severity: Error`, 1-based `line`/`col`, and rendered `message` without a `location` field, and an invalid `player_number` outside `1..=11` returns `Err(ServiceError::InvalidInput(...))`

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
