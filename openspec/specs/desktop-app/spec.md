# desktop-app Specification

## Purpose

Defines the layered desktop application (`ynwa-app` and `ynwa-app-service`), covering async team, task-template, and simulation service contracts, Tauri IPC / frontend API boundaries, directory configuration, the Home screen and setup/guide modals, the task-based Team Editor (tactical pitch, player tasks, template library/editor, and hard-cap skills inspector), and the Match playback screen.

## Requirements

### Requirement: Async Team Service with Opaque Identifiers

The application service layer SHALL provide an asynchronous team listing contract that returns each team with an opaque identifier (`team_id`) and a separate display name (`display_name`), backed by filesystem storage in Stage 1 without exposing filesystem paths or requiring unique display names.

#### Scenario: Listing teams with opaque identifiers
- **WHEN** `list_teams` is invoked against a teams directory containing valid team directories (with or without `meta.toml`)
- **THEN** it returns a deterministic sorted list of team summaries where each entry carries an opaque `team_id` and its resolved `display_name`

#### Scenario: Handling missing or unreadable teams directory
- **WHEN** `list_teams` is invoked against a nonexistent or unreadable teams directory
- **THEN** it returns a structured error message without panicking

### Requirement: Async Task Template Service

The application service layer SHALL provide an asynchronous `TaskTemplateService` contract (`list_templates`, `check_template`, `save_template`) over service-owned types (`TaskTemplate`, `TaskGroup`, `CodeDiagnostic`), backed by `TaskTemplateStorage` and `ynwa-tasks::validate_template` without exposing filesystem paths or `ynwa-tasks` types. `save_template` SHALL trim `name` and `description`, enforce non-blank case-insensitively unique `name`, existing `id` on update, UUID v4 on create, and error-free compilation.

#### Scenario: Listing task templates and handling storage errors
- **WHEN** `list_templates` is invoked against a valid templates directory versus a nonexistent, unreadable, or corrupted directory
- **THEN** a valid directory returns a deterministic `id`-sorted list of service-owned `TaskTemplate` entries (`id`, `name`, `group`, `description`, `code`), while storage failures return `Err(ServiceError::Storage(...))` without panicking

#### Scenario: Checking template description and code returns compensated errors and warnings
- **WHEN** `check_template` is invoked with `{ description, code }` containing valid FootballScript (including empty `code` or non-blocking warnings), an error in `code`, or an invalid `{let ...}` default in `description`
- **THEN** valid templates return `Ok(CheckTemplateResult)` with empty `errors` and any compensated `warnings`, errors in `code` report 1-based `line` relative to `code`, and `{let ...}` prefix diagnostics report `line = 0` and `col = 0`

#### Scenario: Creating and updating valid templates
- **WHEN** `save_template` is invoked with `id: None` (create) or `id: Some(existing_id)` (update, allowing `group` change and same-template name) and valid FootballScript (even with compiler warnings)
- **THEN** `name` and `description` are trimmed, create generates a lowercase UUID v4 `id` (creating a missing templates directory if needed) while update preserves `existing_id`, the template is persisted via `TaskTemplateStorage`, and the persisted `TaskTemplate` is returned

#### Scenario: Rejecting invalid, duplicate-name, uncompilable, or nonexistent-id template saves
- **WHEN** `save_template` is invoked with a blank `name`, a `name` matching another template case-insensitively after trimming, an invalid or nonexistent `id` on update, or uncompilable `{ description, code }`
- **THEN** the service returns `Err(ServiceError::InvalidInput(...))` without modifying any file on disk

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

### Requirement: AppPaths Directory Resolution

The desktop shell SHALL resolve local `teams_dir` and `templates_dir` from `YNWA_TEAMS_DIR` and `YNWA_TEMPLATES_DIR` when set and non-empty, falling back to `Path::new(env!("CARGO_MANIFEST_DIR")).join("../../teams")` and `../../templates` respectively.

#### Scenario: Resolving teams and templates directories from environment or defaults
- **WHEN** the desktop shell resolves `teams_dir` and `templates_dir` with `YNWA_TEAMS_DIR` / `YNWA_TEMPLATES_DIR` unset or empty versus set to non-empty paths
- **THEN** unset/empty variables resolve to `CARGO_MANIFEST_DIR` joined with `../../teams` and `../../templates`, while non-empty variables override the corresponding directory path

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

The Team Editor screen SHALL render in the green IDE theme with a minimal top toolbar (team `display_name` on the left and Back button on the right) and a three-column workspace shell: left 2D tactical pitch, center tasks/templates editor, right collapsible skills inspector, and pointer-draggable clamped splitters.

#### Scenario: Top toolbar and three-column workspace shell render for a loaded team
- **WHEN** the Team Editor screen loads a selected team
- **THEN** the top toolbar renders only the team `display_name` on the left and the Back button on the right, and the three columns render the 2D tactical pitch (left), tasks editor (center), and skills inspector (right)

#### Scenario: Three-column shell supports pointer-draggable splitters with clamped bounds
- **WHEN** the user drags the left-center or center-right vertical splitter horizontally across the workspace, including past minimum and maximum width limits
- **THEN** the corresponding pane width updates smoothly during the drag and clamps strictly within its configured minimum and maximum bounds while the center pane retains usable width

#### Scenario: Right inspector panel collapses to a vertical rail and re-expands to its previous width
- **WHEN** the user clicks the right panel collapse button (`»`) and then clicks the collapsed vertical rail (`«`)
- **THEN** collapsing hides the center-right splitter and expanded panel body and shows a compact collapsed `«` rail, and re-expanding restores the right panel to its previous width and shows the center-right splitter again

### Requirement: Team Editor Hard-Cap Skills Inspector

The Team Editor right pane SHALL render a single collapsible skills section for the active player (open by default), displaying a team budget summary bar and the player's 5 static attributes (`speed_rate`, `reaction_rate`, `tackle_rate`, `shot_power`, `shot_accuracy`) as 10 discrete step cubes (`10..100`) with hard-cap enforcement against `getSkillBudgetRules()`.

#### Scenario: Skills inspector displays active player skills, updates on player switch, and toggles independently
- **WHEN** the Team Editor displays the right inspector, the user switches the active player (via pitch or set-piece taker badge), and toggles the skills accordion or collapses/re-expands the right rail
- **THEN** the section header reflects the active player's squad number (`#01`..`#11`), the budget bar reflects the full roster cost against `skill_budget` (or max team cost `1705` for unlimited teams), all 5 skills display their 10 step cubes with per-step cost, and the accordion toggles independently of the right rail

#### Scenario: Hard-cap skill editing disables unaffordable cubes and auto-saves valid clicks
- **WHEN** a capped or unlimited team is edited in the skills inspector
- **THEN** for capped teams every cube whose selection would exceed `skill_budget` is disabled and ignores clicks while affordable cubes remain enabled; for unlimited teams (`skill_budget: null`) all 10 cubes remain enabled; and clicking any enabled cube immediately updates the skill and triggers auto-save

### Requirement: Team Editor Tasks Pane and Task Selection Modal

The Team Editor center pane SHALL render player-scoped play and set-piece task tabs alongside the library-wide Templates tab, a multi-open 7-situation accordion of task cards with inline parameter editing, and a Task Selection modal offering a filterable Template Picker tab (sorted alphabetically by `name`) and a Direct Code tab with side FootballScript help and validation.

#### Scenario: Play and Set-Piece task tabs display player-scoped headers and 7 situation cards
- **WHEN** the user views the center pane for a selected player, toggles situation accordions, switches between play and set-piece tabs, and selects another player on the pitch
- **THEN** the play tab lists the 4 play situations (`i_have_ball`, `ball_is_free`, `team_has_ball`, `opponent_has_ball`) and the set-piece tab lists the 3 set-piece situations (`i_have_set_piece`, `team_has_set_piece`, `opponent_has_set_piece`) with active player number in the tab headers; each card shows its task kind, template name (or missing-template fallback) and description flow or read-only inline code block, plus a button to open the Task Selection modal

#### Scenario: Editing template parameter values inline updates read-only references and auto-saves on blur
- **WHEN** a player slot uses a template containing `{let param = default}` and a back-reference `{param}`, and the user edits the inline `<input>` value and blurs it
- **THEN** the `<input>` displays and edits only the parameter value (without `let param =`), any `{param}` reference updates live as read-only text, typing does not trigger debounced saves, and blurring the `<input>` (or exiting the editor while focused) persists updated `params` via auto-save

#### Scenario: Template Picker modal filters by group, keeps current template visible, and preserves params on re-select
- **WHEN** the user opens Task Selection on a slot, switches the `play | setpiece | all` filter, expands description/code previews, and confirms a template
- **THEN** the filter defaults to the slot's group; visible templates are sorted alphabetically by `name` (with `id` tie-break) while always keeping the slot's currently assigned template visible regardless of filter; confirming a different template sets `kind: "template"` with empty `params` and triggers auto-save; confirming the already-assigned template preserves its existing `params`

#### Scenario: Direct Code tab copies template source, shows side help, validates with player context, and blocks Apply on errors
- **WHEN** the user switches to the Direct Code tab, optionally copies the current template source, uses the collapsible side FootballScript help sections, checks code, and applies it
- **THEN** the copy-current-template action is available only when the slot references a resolvable template and fills the editor with the expanded `let`-prefix + `code`; Check invokes `checkTaskCode({ code, player_number })` and opens the diagnostics drawer showing errors and warnings; Apply runs `checkTaskCode`, blocks saving on errors (keeping the modal open with the drawer visible), and saves `kind: "code"` via auto-save when zero errors occur even if warnings exist

### Requirement: Team Editor Templates Library Tab and Template Editor Modal

The Team Editor center pane SHALL provide a Templates tab listing all templates sorted alphabetically by `name` with total count, create action, category badges, current-team slot usage counts, expandable formatted descriptions, and edit actions (without deletion). It SHALL open a Create/Edit Template modal with inline `name` validation, `play | setpiece` toggle, description input, FootballScript code editor with side help, diagnostics drawer, Check, and Save.

#### Scenario: Templates tab lists templates sorted by name with badges, usage counts, and expandable descriptions
- **WHEN** the user opens the Templates tab and toggles a template row
- **THEN** the tab shows total template count, a Create button, and every template sorted alphabetically by `name` (`id` tie-break) with its category badge, an edit action, and a usage counter shown only when used in one or more slots across the open team's 11 players; expanding a row reveals its formatted description with parameter markers

#### Scenario: Creating and editing templates validates name and code, allows warnings, and refreshes the editor library
- **WHEN** the user creates a new template or edits an existing one, tests blank or duplicate names (case-insensitively after trimming, excluding the edited template's own `id`), checks code, fixes errors while optionally leaving warnings, and saves
- **THEN** blank or duplicate names show an inline error and block Save without calling `saveTemplate`; Check calls `checkTemplate` regardless of name validity and displays prefix (`line = 0`) and code (`line > 0`) diagnostics in the drawer; Save calls `checkTemplate`, blocks persistence on compiler errors, persists via `saveTemplate` with trimmed `name` and `description` when zero errors occur (even with warnings), closes the modal, and immediately refreshes the open editor's template list, task cards, and Task Selection modal without invoking `saveTeam`

#### Scenario: Template check and save transport errors preserve the modal draft
- **WHEN** `checkTemplate` or `saveTemplate` rejects with an error while the Create/Edit Template modal is open
- **THEN** a localized editor error modal is displayed above the template modal, and dismissing it keeps the template modal open with all unsaved draft fields intact

### Requirement: Team Editor FootballScript Syntax Highlighting and CodeMirror Integration

Every FootballScript code editor and read-only code preview in the Team Editor SHALL be powered by CodeMirror 6 with syntax highlighting from an autonomous static catalog inside `ynwa-app/`, a four-color green IDE palette, line numbers, bracket matching, subtle active-line highlighting, and 4-space `Tab` indentation, without auto-closing brackets, inline lint diagnostics, or autocomplete.

#### Scenario: FootballScript syntax highlighting classifies language tokens into four semantic colors
- **WHEN** a FootballScript editor renders keywords, actions, stdlib functions, `order by` keys, stdlib globals, string/numeric/boolean literals, `#` line comments, and grid cell/range tokens (`A1..Z40`)
- **THEN** it applies the four-color green IDE palette (1 color for the 26 keywords, 1 shared color for stdlib symbols, 1 shared color for literals and grid cells, 1 muted color for comments; identifiers, operators, punctuation, and brackets keep default text color) without misclassifying keyword-prefixed identifiers or text inside strings and comments

#### Scenario: Code editor provides line numbers, bracket matching, active-line highlight, 4-space Tab, and no auto-closing brackets
- **WHEN** the user interacts with an editable FootballScript editor
- **THEN** it renders line numbers, highlights matching `()` and `[]` brackets and the active line, inserts 4 spaces on `Tab`, and does NOT auto-insert closing characters for `(`, `[`, or `"`

#### Scenario: Switching editor target context resets undo history without leaking edits
- **WHEN** `FootballScriptEditor` mounts or switches its `resetKey` (such as opening Direct Code for a different `(playerNumber, handlerId)` slot or opening Template Editor for a different template) and the user triggers Undo (`Ctrl+Z` / `Cmd+Z`)
- **THEN** the editor resets its CodeMirror `EditorState` and undo history so edits from a previous slot or template never leak into the new target

#### Scenario: Autonomous frontend language catalog loads statically without backend or cross-repo coupling
- **WHEN** `ynwa-app/` builds and mounts the Team Editor
- **THEN** syntax highlighting reads exclusively from `src/editor/footballScriptCatalog.json` bundled inside `ynwa-app/`, with zero runtime IPC calls and zero parent-directory imports

### Requirement: Team Editor Tactical Pitch and Auto-Saving Set-Piece Taker Slot

The Team Editor left pane SHALL render an interactive 2D tactical pitch (`26×40` grid `A1..Z40`, own goal at row `1`, opponent goal at row `40`) with all 10 real engine modes, player selection (default `#1`), cell-snapped drag-and-drop committing auto-save on drag end, and a fixed-height bottom bar for play legend, own set-piece `"on_ball"` taker swap, or opponent caption.

#### Scenario: Switching across all 10 real engine modes renders the corresponding formation and static set-piece ball landmark
- **WHEN** the user switches between the 2 paired play modes (`basic`+`attack`, `basic`+`defence`) and the 8 set-piece modes (`kick off own/opp`, `goal kick own/opp`, `corner own/opp left/right`)
- **THEN** the active mode button updates, play modes draw base markers, shifted ghost markers, displacement arrows, and the play legend, and set-piece modes draw positional markers alongside a static ball landmark at the corresponding restart point while keeping the canvas area height stable

#### Scenario: Clicking and dragging markers selects players, previews grid coordinates live, and commits on drag end
- **WHEN** the user clicks a player marker on the pitch and drags either a base, shifted, or set-piece marker across grid cells and releases the pointer
- **THEN** clicking selects that player, dragging snaps and renders the edited position key to the target `A1..Z40` cell in real time without firing intermediate saves, and releasing the pointer after a position change triggers auto-save once

#### Scenario: Own set-piece modes display 10 positional markers on the pitch and a dedicated taker slot below that supports selection and role swap
- **WHEN** the user views any of the 4 own set-piece modes (`kick off own`, `goal kick own`, `corner own left`, `corner own right`), clicks the taker badge in the bottom bar, selects another positional player, and clicks the assign-taker button
- **THEN** only the 10 positional players are drawn on the pitch canvas while the `"on_ball"` player is shown in the bottom taker slot; clicking the taker badge selects the taker (disabling the assign button); selecting another player enables the assign button; and clicking assign moves the selected player into `"on_ball"` while moving the former taker onto the newly assigned player's freed grid cell and immediately triggering auto-save

### Requirement: Team Editor Auto-Save Lifecycle and Modals

Entering the Team Editor screen SHALL load team, skill budget rules, and templates in parallel, serialize and coalesce auto-save calls on every committed edit without debounce, await active saves on exit, show styled IDE error modals on failures, and prompt exit confirmation on Back only when the last auto-save failed.

#### Scenario: Entering the editor loads team, budget rules, and templates in parallel
- **WHEN** the user opens the Team Editor screen
- **THEN** the editor fetches `getTeam`, `getSkillBudgetRules`, and `listTemplates` in parallel and renders all three panes once loaded

#### Scenario: Auto-save serializes and coalesces edits across positions, skills, and tasks without debounce
- **WHEN** the user commits edits (ending a pitch marker drag, reassigning a set-piece taker, clicking a skill cube, confirming a template or inline code in the modal, or blurring an edited parameter input), including issuing a new edit while a previous `saveTeam` request is still in flight
- **THEN** the first edit immediately invokes `saveTeam` without debounce; any edits occurring while a save is in flight are coalesced into a single follow-up `saveTeam` call carrying the latest team state once the active call settles, preventing out-of-order overwrites

#### Scenario: Back awaits active auto-save, exits immediately when clean, and prompts on failed save
- **WHEN** the user clicks Back while clean, while an auto-save is in flight, or after the last auto-save failed
- **THEN** clicking Back while clean (after flushing any focused edited parameter input) exits immediately and discards stale in-flight load responses; clicking Back while a save is in flight waits for it to settle and exits on success (or shows the save error modal on failure without exiting); clicking Back after a failed auto-save opens a confirmation modal where cancel stays in the editor and confirm exits to Home without saving

#### Scenario: Load, check, and save failures display localized IDE error modals
- **WHEN** `getTeam`, `getSkillBudgetRules`, `listTemplates`, `checkTaskCode`, `saveTeam`, `checkTemplate`, or `saveTemplate` rejects with a structured `ApiError` or unexpected error
- **THEN** the editor displays a styled IDE error modal with a localized message: dismissing an initial load failure returns to Home, while dismissing a check or save failure keeps the user in the editor (preserving any open modal draft)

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

The Tauri shell SHALL expose async `get_team`, `save_team`, `get_skill_budget_rules`, `list_templates`, `check_template`, `save_template`, and `check_task_code` IPC commands backed by `AppState.team_service`, `AppState.template_service`, and `AppState.simulation_service`, translating DTOs and `ServiceError -> ApiErrorDto` per the architecture IPC boundary and consumed exclusively through `src/api/teams.ts`, `src/api/templates.ts`, and `src/api/simulation.ts`.

#### Scenario: Team editor IPC commands delegate to application services with DTO and error translation
- **WHEN** `get_team`, `save_team`, `get_skill_budget_rules`, `list_templates`, `check_template`, `save_template`, or `check_task_code` is invoked against `AppState`
- **THEN** each command delegates to its corresponding `TeamService`, `TaskTemplateService`, or `SimulationService` method and returns its serialized `*Dto` payload (`TeamDetailsDto`, unit, `SkillBudgetRulesDto`, `Vec<TaskTemplateDto>`, `CheckTemplateResultDto`, `TaskTemplateDto`, `CheckTaskCodeResultDto`) or an exhaustively mapped `ApiErrorDto`

#### Scenario: Consuming team editor contracts exclusively through `src/api/`
- **WHEN** frontend code calls `getTeam`, `saveTeam`, `getSkillBudgetRules`, `listTemplates`, `checkTemplate`, `saveTemplate`, or `checkTaskCode` in `src/api/teams.ts`, `src/api/templates.ts`, and `src/api/simulation.ts`
- **THEN** each helper invokes the matching Tauri command with the expected payload shape and returns typed `Promise` DTOs matching the Rust serialization contract

### Requirement: Local Batch Simulation Service

The application service layer SHALL define an async `SimulationService::run_match` accepting `{ team_a_id, team_b_id }` and returning `ynwa_replay_format::MatchReplay`. `LocalSimulationService` SHALL run compiled filesystem task-based teams (resolving templates from `templates_dir`) and Lua preambles on a blocking worker thread via `ReplaySampler` (`20 Hz`) using service-owned defaults (`240 s`, `1/60 s`, `temperature = 0.7`, random `seed`) overridable in service config for deterministic tests.

#### Scenario: Executing local batch simulation into MatchReplay
- **WHEN** `LocalSimulationService::run_match` is invoked with valid `team_a_id` and `team_b_id` (including identical team IDs for a mirror match)
- **THEN** it compiles both task-based teams against `templates_dir`, advances the football simulation to the configured duration (defaulting to `240 s`) on a blocking thread, and returns a `MatchReplay` whose `header` carries field dimensions, `zones`, both team summaries, and all players, whose `frames` include frame `0` at `timestamp_ms = 0` and the final frame at `header.duration_ms`, and whose `events` include at least the initial `StatsSnapshot` and `StageChange` at `timestamp_ms = 0`

#### Scenario: Reporting team loading or compilation failures as structured errors
- **WHEN** `LocalSimulationService::run_match` is invoked with a nonexistent team ID, a team referencing a missing template or containing invalid FootballScript/TOML, or a missing preambles directory
- **THEN** it returns `Err(ServiceError::Simulation(...))` with a descriptive message without panicking

### Requirement: Task Inline Code Check Service

The application service layer SHALL extend `SimulationService` with an asynchronous `check_task_code(request)` operation accepting `{ code: String, player_number: Option<u32> }` that validates standalone FootballScript code via `ynwa-tasks` against standard football analysis rules without reading or writing team storage, returning `{ errors, warnings }` of service-owned `CodeDiagnostic { severity, line, col, message }`.

#### Scenario: Checking valid inline task code returns warnings with player context
- **WHEN** `check_task_code` is invoked with valid FootballScript (including empty code or code referencing `player_number` inside `teammates[...]`)
- **THEN** it returns `Ok(CheckTaskCodeResult)` with an empty `errors` list and any emitted compiler warnings (including the self-in-teammates warning when `player_number` matches) carrying `severity: Warning`, 1-based `line`/`col`, and rendered `message`

#### Scenario: Checking invalid inline task code returns errors and rejects out-of-range player numbers
- **WHEN** `check_task_code` is invoked with a FootballScript syntax or semantic error, or with a `player_number` outside `1..=11`
- **THEN** compiler errors return `Ok(CheckTaskCodeResult)` with `severity: Error`, 1-based `line`/`col`, and rendered `message`, while an out-of-range `player_number` returns `Err(ServiceError::InvalidInput(...))`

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
