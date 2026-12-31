## ADDED Requirements

### Requirement: Async Task Template Listing Service

The application service layer SHALL provide a dedicated asynchronous `TaskTemplateService` contract exposing `list_templates()` over service-owned `TaskTemplate` entries (`id`, `name`, `group: TaskGroup::Play | SetPiece`, `description`, `code`), backed by `TaskTemplateStorage` without exposing filesystem paths or `ynwa-tasks` types.

#### Scenario: Listing task templates via TaskTemplateService
- **WHEN** `list_templates` is invoked against a templates directory containing valid `*.toml` task templates
- **THEN** it returns a deterministic `id`-sorted list of service-owned `TaskTemplate` values preserving `id`, `name`, `group`, `description`, and `code`

#### Scenario: Handling missing or unreadable templates directory
- **WHEN** `list_templates` is invoked against a nonexistent, unreadable, or corrupted templates directory
- **THEN** it returns `Err(ServiceError::Storage(...))` with a descriptive message without panicking

### Requirement: Templates Directory Resolution

The desktop shell SHALL resolve the filesystem templates directory from the `YNWA_TEMPLATES_DIR` environment variable when set and non-empty, falling back to the repository `templates` directory resolved via `CARGO_MANIFEST_DIR` (`../../templates`) otherwise.

#### Scenario: Resolving templates directory from environment or default
- **WHEN** the desktop shell resolves the templates directory with `YNWA_TEMPLATES_DIR` unset or empty
- **THEN** it selects `Path::new(env!("CARGO_MANIFEST_DIR")).join("../../templates")`; when `YNWA_TEMPLATES_DIR` is set to a non-empty path, it selects that path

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

The Team Editor center pane SHALL render player-scoped play and set-piece task tabs («Задания игрока №N» and «Стандарты игрока №N»), a multi-open 7-situation accordion of task cards with inline parameter editing, and an "Изменить задание" modal providing a filterable Template Picker tab and a Direct Code tab with side FootballScript help and validation.

#### Scenario: Play and Set-Piece task tabs display player-scoped headers and 7 situation cards
- **WHEN** the user views the Team Editor center pane for a selected player, toggles situation accordions, switches between the play and set-piece tabs, and selects another player on the pitch
- **THEN** the tab bar displays «Задания игрока №N» and «Стандарты игрока №N» (updating `N` on player switch, with no `#NN` pill, no "Шаблоны" tab, and no global compiler errors panel); the play tab lists the 4 play situations (`i_have_ball`, `ball_is_free`, `team_has_ball`, `opponent_has_ball`) and the set-piece tab lists the 3 set-piece situations (`i_have_set_piece`, `team_has_set_piece`, `opponent_has_set_piece`); each card displays its task badge, template name (or missing-template fallback when `template_id` is absent) and description flow or read-only inline code block, plus an "Изменить задание" button

#### Scenario: Editing template parameter values inline updates read-only references and auto-saves on blur
- **WHEN** a player slot uses a template containing `{let param = default}` and a back-reference `{param}`, and the user edits the inline `<input>` value and blurs it
- **THEN** the `<input>` displays and edits only the value (never `let param =`), the `{param}` read-only back-reference immediately reflects the current value, typing does not fire debounced saves, and blurring the `<input>` (or exiting the editor while focused) persists the updated `params` via auto-save

#### Scenario: Template Picker modal filters templates by group, preserves current template visibility, and keeps params on re-select
- **WHEN** the user opens "Изменить задание" on a slot, switches the `Игра | Стандарт | Все` filter, inspects the collapsible description and read-only code previews, and confirms a template
- **THEN** the filter defaults to the current slot's group (`Игра` for play slots, `Стандарт` for set-piece slots); switching filters updates the list while always keeping the slot's currently assigned template visible regardless of filter; confirming a different template replaces the slot with `kind: "template"` and empty `params` (and triggers auto-save); confirming the already-assigned template preserves its existing `params`

#### Scenario: Direct Code modal copies current template source, displays side FootballScript help, checks code with player context, and blocks Apply on errors while allowing warnings
- **WHEN** the user switches to the «Прямой код» tab of "Изменить задание", optionally clicks "Взять код текущего шаблона", interacts with the side FootballScript help sections (`"Справка::Библиотека"`, `"Справка::FootballScript"`), edits code, clicks "Проверить", and clicks "Применить"
- **THEN** "Взять код текущего шаблона" is shown only when the slot currently references a resolvable template and fills the editor with the expanded `let`-prefix + template `code`; the side help sections toggle independently with selectable text; "Проверить" calls `checkTaskCode({ code, player_number })` and opens the diagnostics drawer displaying errors and warnings; "Применить" runs `checkTaskCode` and blocks saving when errors exist (opening the drawer), while saving `kind: "code"` and closing the modal (triggering auto-save) when zero errors occur even if warnings are present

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
- **WHEN** `getTeam`, `getSkillBudgetRules`, `listTemplates`, `checkTaskCode`, or `saveTeam` rejects with a structured `ApiError` or unexpected error
- **THEN** the editor displays a styled IDE error modal with a localized message: closing an initial load failure modal (`getTeam` / `getSkillBudgetRules` / `listTemplates`) returns to the Home screen, while closing a `checkTaskCode` or `saveTeam` failure modal keeps the user in the editor with the current draft intact

### Requirement: IPC Task-Based Team Editor Commands and Frontend API

The Tauri shell SHALL expose async `get_team`, `save_team`, `get_skill_budget_rules`, `list_templates`, and `check_task_code` IPC commands backed by `AppState.team_service`, `AppState.template_service`, and `AppState.simulation_service`, consumed by the frontend exclusively through `src/api/teams.ts`, `src/api/templates.ts`, and `src/api/simulation.ts`. The superseded `check_team` command SHALL NOT exist.

#### Scenario: Loading and saving a team through `get_team` and `save_team` IPC commands
- **WHEN** `get_team` or `save_team` is invoked against `AppState`
- **THEN** it delegates to `TeamService::get_team` or `TeamService::save_team` and returns serialized `TeamDetailsDto` (including `skill_budget` and per-player 7-slot `tasks`, without `handlers`) / unit success, or maps `ServiceError` to `ApiErrorDto` (`INVALID_INPUT`, `STORAGE_ERROR`, `SIMULATION_ERROR`, or `NOT_IMPLEMENTED`)

#### Scenario: Fetching skill budget rules through `get_skill_budget_rules` IPC command
- **WHEN** `get_skill_budget_rules` is invoked against `AppState`
- **THEN** it delegates to `TeamService::get_skill_budget_rules` and returns serialized `SkillBudgetRulesDto`, or maps `ServiceError` to `ApiErrorDto`

#### Scenario: Listing task templates through the `list_templates` IPC command
- **WHEN** `list_templates` is invoked against `AppState`
- **THEN** it delegates to `TaskTemplateService::list_templates` and returns serialized `Vec<TaskTemplateDto>` (`id`, `name`, `group`, `description`, `code`), or maps `ServiceError` to `ApiErrorDto`

#### Scenario: Checking inline task code through the `check_task_code` IPC command
- **WHEN** `check_task_code` is invoked against `AppState` with `{ code, player_number }`
- **THEN** it delegates to `SimulationService::check_task_code` and returns serialized `CheckTaskCodeResultDto` (`errors` and `warnings` with `severity`, `line`, `col`, and `message`, without `location`), or maps `ServiceError` to `ApiErrorDto`

#### Scenario: Consuming team editor contracts exclusively through `src/api/`
- **WHEN** frontend code calls `getTeam(teamId)`, `saveTeam(teamId, team)`, `getSkillBudgetRules()`, `listTemplates()`, or `checkTaskCode(request)` in `src/api/teams.ts`, `src/api/templates.ts`, and `src/api/simulation.ts`
- **THEN** each helper invokes the corresponding Tauri command with the expected payload shape and returns typed `Promise` DTOs matching the Rust serialization contract

### Requirement: Task Inline Code Check Service

The application service layer SHALL extend `SimulationService` with an asynchronous `check_task_code(request)` operation accepting `{ code: String, player_number: Option<u32> }` that validates standalone FootballScript code via `ynwa-tasks` against standard football analysis rules without reading or writing team storage, returning `{ errors, warnings }` of service-owned `CodeDiagnostic { severity, line, col, message }` without location metadata.

#### Scenario: Checking valid inline task code returns warnings with player context
- **WHEN** `check_task_code` is invoked with valid FootballScript (including empty code or code referencing `player_number` inside `teammates[...]`)
- **THEN** it returns `Ok(CheckTaskCodeResult)` with an empty `errors` list and any emitted compiler warnings (including the self-in-teammates warning when `player_number` matches) carrying `severity: Warning`, 1-based `line`/`col`, and rendered `message`

#### Scenario: Checking invalid inline task code returns errors without location metadata
- **WHEN** `check_task_code` is invoked with a FootballScript syntax or semantic error (or an out-of-range `player_number` outside `1..=11`)
- **THEN** compiler errors return `Ok(CheckTaskCodeResult)` whose `errors` carry `severity: Error`, 1-based `line`/`col`, and rendered `message` without a `location` field, and an invalid `player_number` outside `1..=11` returns `Err(ServiceError::InvalidInput(...))`

## MODIFIED Requirements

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

### Requirement: Local Batch Simulation Service

The application service layer SHALL define an async `SimulationService::run_match` accepting `{ team_a_id, team_b_id }` and returning `ynwa_replay_format::MatchReplay`. `LocalSimulationService` SHALL run compiled filesystem task-based teams (resolving templates from `templates_dir`) and Lua preambles on a blocking worker thread via `ReplaySampler` (`20 Hz`) using service-owned defaults (`240 s`, `1/60 s`, `temperature = 0.7`, random `seed`) overridable in service config for deterministic tests.

#### Scenario: Executing local batch simulation into MatchReplay
- **WHEN** `LocalSimulationService::run_match` is invoked with valid `team_a_id` and `team_b_id` (including identical team IDs for a mirror match)
- **THEN** it compiles both task-based teams against `templates_dir`, advances the football simulation to the configured duration (defaulting to `240 s`) on a blocking thread, and returns a `MatchReplay` whose `header` carries field dimensions, `zones`, both team summaries, and all players, whose `frames` include frame `0` at `timestamp_ms = 0` and the final frame at `header.duration_ms`, and whose `events` include at least the initial `StatsSnapshot` and `StageChange` at `timestamp_ms = 0`

#### Scenario: Reporting team loading or compilation failures as structured errors
- **WHEN** `LocalSimulationService::run_match` is invoked with a nonexistent team ID, a team referencing a missing template or containing invalid FootballScript/TOML, or a missing preambles directory
- **THEN** it returns `Err(ServiceError::Simulation(...))` with a descriptive message without panicking

## REMOVED Requirements

### Requirement: Team Editor Player Skills Inspector
**Reason**: Soft-cap over-budget editing and right-pane help sections are replaced by strict hard-cap skill editing with disabled over-budget cubes and no over-budget UI state.
**Migration**: Covered by `Team Editor Hard-Cap Skills Inspector`.

### Requirement: Team Editor Inspector FootballScript Help
**Reason**: FootballScript reference sections are removed from the right skills inspector pane and placed inside the «Прямой код» tab of the "Изменить задание" modal.
**Migration**: Covered by `Team Editor Tasks Pane and Task Selection Modal`.

### Requirement: Team Editor Handler Code Pane and Compiler Errors Panel
**Reason**: Replaced by the task-based center pane (`TasksEditorPane`) and per-slot "Изменить задание" modal (`TaskPickerModal`), eliminating raw 7-handler code panes and global team compilation error drawers.
**Migration**: Covered by `Team Editor Tasks Pane and Task Selection Modal`.

### Requirement: Team Editor Tactical Pitch and Set-Piece Taker Slot
**Reason**: Replaced by auto-save-on-drag-end tactical pitch behavior with compiler-error markers (`errorPlayerNumbers`) and manual Save/Revert semantics removed.
**Migration**: Covered by `Team Editor Tactical Pitch and Auto-Saving Set-Piece Taker Slot`.

### Requirement: Team Editor Lifecycle, Button-Indicators, and Confirmation Modals
**Reason**: Manual Check/Save/Revert toolbar buttons and dirty-exit confirmation are replaced by immediate serialized/coalesced auto-save with hard-cap skill enforcement and failed-save exit confirmation.
**Migration**: Covered by `Team Editor Auto-Save Lifecycle and Modals`.

### Requirement: IPC Team Editor Commands and Frontend API
**Reason**: Replaced by task-based IPC commands adding `list_templates`, replacing `check_team` with `check_task_code`, and switching team player DTOs from `handlers` to `tasks`.
**Migration**: Covered by `IPC Task-Based Team Editor Commands and Frontend API`.

### Requirement: Team Handler Compilation Check Service
**Reason**: Global 11x7 raw-handler team compilation checking (`check_team`) is superseded by per-slot inline task code validation (`check_task_code`).
**Migration**: Use `SimulationService::check_task_code` as specified in `Task Inline Code Check Service`.
