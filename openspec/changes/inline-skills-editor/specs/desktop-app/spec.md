## REMOVED Requirements

### Requirement: Team Skills Editor Modal
**Reason**: Standalone modal skill editing is replaced by inline skill editing directly in the Team Editor right inspector panel using the main tactical pitch as the player selector, removing the unused "По скиллу" view and the separate `saveTeamSkills` persistence path.
**Migration**: Edit player skills directly inside the collapsible `"Скиллы · #NN"` section of the Team Editor right inspector and persist them together with tactical positions and code via the main "Сохранить" button (`saveTeam`).

## MODIFIED Requirements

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

The Team Editor right pane SHALL render a single-section collapsible accordion ("Скиллы · `#NN`", open by default, with no AI section or modal edit button) containing a compact team skill budget bar and the selected player's 5 static attributes in canonical two-row layout (skill name and color-matched value above 10 interactive color-coded step cubes `10..100` displaying each step's cost) supporting soft-cap editing against rules fetched from `getSkillBudgetRules()`.

#### Scenario: Skills inspector displays the selected player's 5 static attributes with 10-tier color bars and edit button
- **WHEN** the Team Editor loads a team and displays the right inspector pane for the active player
- **THEN** the inspector renders one accordion section titled with the active player's zero-padded number (`#01`..`#11`), containing a compact team budget bar at the top (showing "Бюджет команды", `spent / limit`, progress bar, and remaining points for capped teams, or "Без ограничений" and `spent / 1705` for unlimited teams), all 5 static attributes (`speed_rate`, `reaction_rate`, `tackle_rate`, `shot_power`, `shot_accuracy`) in two-row layout (localized name and color-matched numeric value on row 1; 10 interactive color-coded cubes `10..100` filled up to the player's value with each step's cost `0`/`1`/`2`/`4`/`8` rendered inside every cube on row 2), and no edit button or AI assistant section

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
