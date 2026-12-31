# Delta for desktop-app

## ADDED Requirements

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

## MODIFIED Requirements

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
