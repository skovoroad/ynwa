## MODIFIED Requirements

### Requirement: Async Team Load and Save Service

The application service layer SHALL provide asynchronous `get_team(team_id)`, `save_team(team_id, team)`, `save_team_skills(team_id, players)`, and `get_skill_budget_rules()` operations over service-owned team data (including immutable `skill_budget: Option<u32>`). `team_id` MUST be non-blank (`A-Za-z0-9 _-`). The service SHALL allow uncompilable FootballScript drafts and empty player names while enforcing roster integrity, step-10 skills (`10..=100`), `skill_budget` immutability, and team budget limits.

#### Scenario: Loading a full team by opaque identifier
- **WHEN** `get_team` is invoked with the opaque `team_id` of an existing valid filesystem team
- **THEN** it returns the team's `team_id`, `display_name`, `skill_budget`, `preamble`, and all 11 players ordered by tactical number `1..=11`, each carrying its static attributes, `play_positions`, `set_piece_positions`, and all 7 FootballScript handlers without exposing filesystem paths

#### Scenario: Saving an edited team including uncompilable FootballScript drafts
- **WHEN** `save_team` is invoked with an existing `team_id`, unchanged `skill_budget`, valid discrete player skills within `skill_budget`, and updated positions, preamble, player names (including empty names), or syntactically invalid FootballScript handlers
- **THEN** it persists the complete team to storage without running the FootballScript compiler, and a subsequent `get_team` returns the exact saved data

#### Scenario: Rejecting invalid request payloads with invalid-input errors and storage failures with storage errors
- **WHEN** `get_team`, `save_team`, or `save_team_skills` is invoked with an invalid `team_id` (including path-traversal values), wrong roster size, duplicate/out-of-range player numbers, static attribute outside `10..=100` or not divisible by `10`, total skill cost exceeding the team's `skill_budget`, or a `save_team` payload attempting to change `skill_budget`, OR `get_team` is invoked for a nonexistent or corrupted team on disk
- **THEN** invalid request payloads return `Err(ServiceError::InvalidInput(...))` and missing/corrupted storage entries return `Err(ServiceError::Storage(...))` with descriptive messages without panicking

#### Scenario: Fetching skill budget rules returns preset tiers and core cost table
- **WHEN** `get_skill_budget_rules` is invoked on `TeamService`
- **THEN** it returns the application-owned preset budgets (`[Some(300), Some(500), Some(750), Some(1000), None]`) and the 10-entry progressive skill cost table from `ynwa-core`

#### Scenario: Saving team skills persists only static attributes and enforces team budget
- **WHEN** `save_team_skills` is invoked with an existing `team_id` and 11 players' updated discrete static attributes whose total cost is within the persisted `skill_budget`
- **THEN** it persists only the players' static attributes to storage without modifying tactical positions, preamble, FootballScript handlers, or `skill_budget`, and a subsequent `get_team` returns the updated static attributes alongside the unchanged tactic and code

### Requirement: Team Editor Shell Layout, Splitters, and Collapsible Inspector

The Team Editor screen SHALL render in the green IDE theme with a top toolbar (team `display_name` and a "Скиллы" button on the left; "Проверить", "Сохранить", "Отменить" aligned to the center pane right edge, and "Назад" at the far right) and a three-column workspace shell (left 2D tactical pitch, center code editor, right skills inspector, pointer-draggable clamped splitters, and a heading-free right panel collapsing to a `«` rail while preserving action-to-Back distance).

#### Scenario: Top toolbar displays team name on the left and action controls with Back on the right
- **WHEN** the Team Editor screen is rendered for a selected team
- **THEN** the top toolbar displays the team's `display_name` and a "Скиллы" button (disabled while loading) on the left (with no color swatch, tactic/version selector, or match button) and places "Проверить", "Сохранить", "Отменить" aligned to the center pane right edge separated from "Назад" at the far right, and once loaded the left pane renders the 2D tactical pitch editor, the center pane renders the code editor, and the right pane renders the skills inspector

#### Scenario: Three-column shell supports pointer-draggable splitters with clamped bounds
- **WHEN** the user drags the left-center or center-right vertical splitter horizontally across the workspace, including past minimum and maximum width limits
- **THEN** the corresponding pane width updates smoothly during the drag and clamps strictly within its configured minimum and maximum bounds while the center pane retains usable width

#### Scenario: Right inspector panel collapses to a vertical rail and re-expands to its previous width
- **WHEN** the user clicks the right panel collapse button (`»`) and then clicks the collapsed vertical rail (`«`)
- **THEN** collapsing hides the center-right splitter and expanded panel body, shows the collapsed `«` rail without any "Инспектор" heading or label, and keeps the action buttons at the same distance from "Назад", and re-expanding restores the right panel to its previous width and shows the center-right splitter again

### Requirement: IPC Team Editor Commands and Frontend API

The Tauri shell SHALL expose async `get_team`, `save_team`, `save_team_skills`, `get_skill_budget_rules`, and `check_team` IPC commands backed by `AppState.team_service` and `AppState.simulation_service` with serialized DTOs and `ApiErrorDto` error mapping (including `INVALID_INPUT`), consumed by the frontend exclusively through `getTeam`/`saveTeam`/`saveTeamSkills`/`getSkillBudgetRules` in `src/api/teams.ts` and `checkTeam` in `src/api/simulation.ts`.

#### Scenario: Loading and saving a team through `get_team` and `save_team` IPC commands
- **WHEN** `get_team` or `save_team` is invoked against `AppState`
- **THEN** it delegates to `TeamService::get_team` or `TeamService::save_team` and returns serialized team DTO (including `skill_budget`) / unit success, or maps `ServiceError` to `ApiErrorDto` (`INVALID_INPUT`, `STORAGE_ERROR`, `SIMULATION_ERROR`, or `NOT_IMPLEMENTED`)

#### Scenario: Fetching skill budget rules and saving team skills through IPC commands
- **WHEN** `get_skill_budget_rules` or `save_team_skills` is invoked against `AppState`
- **THEN** it delegates to `TeamService::get_skill_budget_rules` or `TeamService::save_team_skills` and returns serialized `SkillBudgetRulesDto` / unit success, or maps `ServiceError` to `ApiErrorDto` (`INVALID_INPUT`, `STORAGE_ERROR`, `SIMULATION_ERROR`, or `NOT_IMPLEMENTED`)

#### Scenario: Checking a team through the `check_team` IPC command
- **WHEN** `check_team` is invoked against `AppState` with preamble and player handler sources
- **THEN** it delegates to `SimulationService::check_team` and returns serialized `CheckTeamResultDto` (`errors` and `warnings` with source location `preamble`/`handler`, severity, line, col, and message), or maps `ServiceError` to `ApiErrorDto` (`INVALID_INPUT`, `SIMULATION_ERROR`, `STORAGE_ERROR`, or `NOT_IMPLEMENTED`)

#### Scenario: Consuming team editor contracts exclusively through `src/api/`
- **WHEN** frontend code calls `getTeam(teamId)`, `saveTeam(teamId, team)`, `saveTeamSkills(teamId, players)`, `getSkillBudgetRules()`, or `checkTeam(source)` in `src/api/teams.ts` and `src/api/simulation.ts`
- **THEN** each helper invokes the corresponding Tauri command with the expected payload shape and returns typed `Promise` DTOs matching the Rust serialization contract

## ADDED Requirements

### Requirement: Team Editor Player Skills Inspector

The Team Editor right pane SHALL render a single-section collapsible accordion ("Скиллы · `#NN`", open by default, with no AI section) displaying the selected player's 5 static attributes in canonical order with 10-tier color-coded level bars, matching numeric values, and an edit button directly beneath the skill bars inside the same accordion section to open the Team Skills Editor modal.

#### Scenario: Skills inspector displays the selected player's 5 static attributes with 10-tier color bars and edit button
- **WHEN** the Team Editor loads a team and displays the right inspector pane for the active player
- **THEN** the inspector renders one accordion section titled with the active player's zero-padded number (`#01`..`#11`), showing all 5 static attributes (`speed_rate`, `reaction_rate`, `tackle_rate`, `shot_power`, `shot_accuracy`) with localized names, 10 color-coded level bars filled up to the player's value, color-matched numeric values, an edit button directly below the bars inside the accordion body, and no AI assistant section

#### Scenario: Switching active players on the pitch or via the set-piece taker slot updates the inspector header and skill values
- **WHEN** the user selects a different player on the tactical pitch or clicks the set-piece taker badge in the bottom bar
- **THEN** the skills inspector header updates to the newly selected player's `#NN` number and all 5 skill rows update immediately to that player's static attributes

#### Scenario: Inspector skills accordion section toggles open and closed independently of the right panel collapse rail
- **WHEN** the user clicks the skills accordion header to collapse and re-expand the section, and collapses/re-expands the right panel via `»` / `«`
- **THEN** clicking the accordion header hides and restores the 5 skill rows and edit button cleanly, and collapsing/re-expanding the right panel hides and restores the inspector pane without losing the selected player's skill display

### Requirement: Team Skills Editor Modal

The Team Editor SHALL open a streamlined full-window Team Skills Editor modal from either the top toolbar "Скиллы" button or the right inspector edit button, allowing soft-cap editing of all 11 players' 5 discrete skills (`10..100` step `10`) against the team's progressive budget using rules fetched from `getSkillBudgetRules()`, with immediate repository persistence via `saveTeamSkills()` on save.

#### Scenario: Opening the skills modal from toolbar or inspector displays compact layout with step costs inside cubes
- **WHEN** the user clicks either the top toolbar "Скиллы" button or the inspector edit button while a player is selected
- **THEN** the modal opens in "По игроку" mode pre-selected on the active player, displaying a compact header (team `display_name`, mode switch `По игроку` | `По скиллу`, `✕` close button, with no scope badge, team swatch, or `?` help button), a single team budget bar (no per-player budget), a left column without header clutter, roles, or mini progress bars, a right column without tier legend, instructional hints, or skill descriptions, 10 color-coded cubes per row with each step's cost (`0`/`1`/`2`/`4`/`8`) rendered inside every cube (filled and unfilled) and the numeric skill value on the right, and a footer with "Сохранить" on the left and "Отмена" on the right

#### Scenario: Switching between By Player and By Skill views updates master list totals and editor rows
- **WHEN** the user toggles between "По игроку" and "По скиллу" in the modal and clicks skill cubes in either view
- **THEN** "По игроку" lists all 11 players (`#NN` and name, no role) with each player's total spent points on the left and the selected player's 5 skills on the right; "По скиллу" lists the 5 skills with each skill's team-wide spent points on the left and all 11 players' cubes for the active skill on the right; and clicking any cube updates the draft value, row/list point totals, and team budget bar immediately

#### Scenario: Soft-cap editing allows temporary overflow and blocks saving until within team budget
- **WHEN** the user raises skills in a capped team past its `skill_budget` and then reduces skills back within `skill_budget`
- **THEN** temporary overflow is permitted in the modal draft, the budget bar switches to the over-budget state showing the exact overflow amount, a validation message appears, and "Сохранить" is disabled until the total spent points are less than or equal to `skill_budget`, at which point "Сохранить" re-enables

#### Scenario: Unlimited league displays no-limit label with progress bar against theoretical maximum
- **WHEN** the user opens the skills modal for a team whose `skill_budget` is `null`
- **THEN** the budget banner displays the localized "Без ограничений" label alongside total spent points and a progress bar scaled against the theoretical maximum (`1705`), never enters an over-budget state, and keeps "Сохранить" enabled for any valid skill combination

#### Scenario: Saving skills persists immediately without affecting unsaved tactic or code edits
- **WHEN** the user has unsaved tactical position or FootballScript edits in the Team Editor, opens the skills modal, modifies skills within budget, and clicks "Сохранить"
- **THEN** the modal invokes `saveTeamSkills` immediately, updates `static_attributes` in both the editor's saved snapshot and active draft (refreshing the right inspector immediately), closes the modal, and preserves the unsaved position/code draft and `isDirty` state so a subsequent main-toolbar "Отменить" reverts only positions/code while keeping the saved skills

#### Scenario: Canceling or closing the modal discards skill draft and save errors keep modal open
- **WHEN** the user edits skills in the modal and cancels via "Отмена", `✕`, `Escape`, or backdrop click, OR when `saveTeamSkills` rejects with an error
- **THEN** canceling closes the modal without calling `saveTeamSkills` and leaves the editor's team skills unchanged, while a `saveTeamSkills` failure keeps the modal open with the edited skill draft intact and displays a localized error message

## REMOVED Requirements

### Requirement: Team Editor Read-Only Player Skills Inspector
**Reason**: Replaced by `Team Editor Player Skills Inspector`, which adds an edit button below the skill bars to open the Team Skills Editor modal.
**Migration**: Update inspector tests and references from the read-only requirement to `Team Editor Player Skills Inspector`.
