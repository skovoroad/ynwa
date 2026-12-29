## REMOVED Requirements

### Requirement: Team Editor Code Pane and Compiler Errors Panel
**Reason**: The "Преамбула" tab and team preamble editor are removed from the Team Editor center pane.
**Migration**: Replaced by `Team Editor Handler Code Pane and Compiler Errors Panel`.

### Requirement: Team FootballScript Compilation Check Service
**Reason**: `check_team` no longer accepts a team preamble or emits `preamble`-scoped diagnostics.
**Migration**: Replaced by `Team Handler Compilation Check Service`.

## ADDED Requirements

### Requirement: Team Editor Handler Code Pane and Compiler Errors Panel

The Team Editor center pane SHALL render a two-tab code editor ("Игра", "Стандарты") with the active player `#NN` pill on the right of the tab bar outside the tab buttons, omitting tab error badges, panel toggle, line counts, shortcut labels, help buttons, and handler resizers; multi-open play (4) and set-piece (3) accordions; and a collapsible "Ошибки компиляции" panel with a clamped splitter.

#### Scenario: Switching between Play and Set-Piece tabs displays the selected player's 7 handlers without prototype-only clutter
- **WHEN** the user views the center pane for a selected player, toggles handler accordion sections, switches between "Игра" and "Стандарты", and switches to another player on the pitch
- **THEN** the tab bar displays the two tabs ("Игра", "Стандарты") without tab-level error badges and renders the active player `#NN` pill on the right side of the tab bar outside the tab buttons; "Игра" displays the 4 play handlers (`i_have_ball`, `ball_is_free`, `team_has_ball`, `opponent_has_ball`) with all 4 play handlers open by default; "Стандарты" displays the 3 set-piece handlers (`i_have_set_piece`, `team_has_set_piece`, `opponent_has_set_piece`) with all 3 set-piece handlers open by default and no inline group divider; both handler tabs support first-line previews and multi-open toggling; switching players updates the `#NN` pill and displayed handler sources; and no preamble tab, panel-toggle button, line-count label, shortcut hint, help button, or per-handler height resizer is rendered

#### Scenario: Editing handler code updates the draft, activates Check, Save, and Revert, and clears any red error dot
- **WHEN** the user edits any of the selected player's 7 handlers in its code editor
- **THEN** the draft team updates immutably, handler first-line previews update immediately, "Сохранить" and "Отменить" become enabled, "Проверить" becomes active/bright, and any red error dot from a previous check is cleared

#### Scenario: Compiler errors auto-expand the errors panel, mark affected handlers and pitch markers, and display formatted text diagnostics
- **WHEN** `checkTeam` completes with zero errors or with handler errors and warnings
- **THEN** with zero errors the errors panel stays collapsed by default (showing a clean status message when opened manually, plus any warnings), while compiler errors auto-expand the errors panel, display plain-text diagnostics formatted with localized location prefixes from the active i18n dictionary (e.g., `Игрок #NN · <Обработчик> · стр. L`) plus the compiler message without click-to-jump behavior, and mark affected handlers with `!` badges and affected players on the pitch

#### Scenario: Errors panel toggles open/closed and resizes within clamped vertical bounds via its horizontal splitter
- **WHEN** the user clicks the "Ошибки компиляции" header to expand or collapse it, and drags its horizontal splitter vertically across minimum and maximum height limits while expanded
- **THEN** clicking the header toggles the errors panel open/closed, dragging the splitter while expanded resizes the errors panel height strictly within configured clamped bounds while keeping the code area usable, and dragging while collapsed is a no-op

#### Scenario: Saving and reverting code edits persist or restore handlers, with Revert re-running compilation check
- **WHEN** the user edits handler code and either clicks "Сохранить" or confirms "Отменить"
- **THEN** clicking "Сохранить" calls `saveTeam` with the updated handlers without invoking `checkTeam`, while confirming "Отменить" restores handlers to the last saved snapshot and re-runs `checkTeam`

### Requirement: Team Handler Compilation Check Service

The application service layer SHALL extend `SimulationService` with an asynchronous `check_team(request)` operation that validates the request roster upfront, compiles the supplied FootballScript player handlers using standard football analysis rules without reading or writing team storage, and returns structured source errors and warnings with `{ player, handler }` locations, 1-based line/column, and rendered diagnostic messages.

#### Scenario: Checking a valid team returns no errors and preserves compiler warnings
- **WHEN** `check_team` is invoked with a valid 11-player FootballScript team (including a handler containing an unused local variable or self-in-teammates-list warning)
- **THEN** it returns `Ok(CheckTeamResult)` with an empty `errors` list and any emitted compiler warnings carrying `severity: Warning`, location `CheckDiagnosticLocation { player, handler }`, 1-based `line`/`col`, and rendered `message`

#### Scenario: Checking a team with handler errors returns structured diagnostics with locations
- **WHEN** `check_team` is invoked with a FootballScript syntax or semantic error in one or more player handlers
- **THEN** it returns `Ok(CheckTeamResult)` whose `errors` contain structured source diagnostics with `severity: Error`, exact location `CheckDiagnosticLocation { player, handler }`, 1-based `line`/`col`, and rendered `message`

#### Scenario: Rejecting malformed check requests with invalid-input errors
- **WHEN** `check_team` is invoked with a malformed request (such as wrong player count, missing player number, duplicate player number, or out-of-range player number — even if a handler also contains syntax errors)
- **THEN** it rejects the request upfront with `Err(ServiceError::InvalidInput(...))` rather than returning a compilation result

## MODIFIED Requirements

### Requirement: Async Team Load and Save Service

The application service layer SHALL provide asynchronous `get_team(team_id)`, `save_team(team_id, team)`, and `get_skill_budget_rules()` operations over service-owned team data (including immutable `skill_budget: Option<u32>`, without a team preamble). `team_id` MUST be non-blank (`A-Za-z0-9 _-`). The service SHALL allow uncompilable FootballScript drafts and empty player names while enforcing roster integrity, step-10 skills (`10..=100`), `skill_budget` immutability, and team budget limits.

#### Scenario: Loading a full team by opaque identifier
- **WHEN** `get_team` is invoked with the opaque `team_id` of an existing valid filesystem team
- **THEN** it returns the team's `team_id`, `display_name`, `skill_budget`, and all 11 players ordered by tactical number `1..=11`, each carrying its static attributes, `play_positions`, `set_piece_positions`, and all 7 FootballScript handlers without exposing filesystem paths

#### Scenario: Saving an edited team including uncompilable FootballScript drafts
- **WHEN** `save_team` is invoked with an existing `team_id`, unchanged `skill_budget`, valid discrete player skills within `skill_budget`, and updated positions, player names (including empty names), or syntactically invalid FootballScript handlers
- **THEN** it persists the complete team to storage without running the FootballScript compiler, and a subsequent `get_team` returns the exact saved data

#### Scenario: Rejecting invalid request payloads with invalid-input errors and storage failures with storage errors
- **WHEN** `get_team` or `save_team` is invoked with an invalid `team_id` (including path-traversal values), wrong roster size, duplicate/out-of-range player numbers, static attribute outside `10..=100` or not divisible by `10`, total skill cost exceeding the team's `skill_budget`, or a `save_team` payload attempting to change `skill_budget`, OR `get_team` is invoked for a nonexistent or corrupted team on disk
- **THEN** invalid request payloads return `Err(ServiceError::InvalidInput(...))` and missing/corrupted storage entries return `Err(ServiceError::Storage(...))` with descriptive messages without panicking

#### Scenario: Fetching skill budget rules returns preset tiers and core cost table
- **WHEN** `get_skill_budget_rules` is invoked on `TeamService`
- **THEN** it returns the application-owned preset budgets (`[Some(300), Some(500), Some(750), Some(1000), None]`) and the 10-entry progressive skill cost table from `ynwa-core`

#### Scenario: Saving team skills persists only static attributes and enforces team budget
- **WHEN** `save_team` is invoked for an existing `team_id` with updated discrete static attributes within the persisted `skill_budget` and unchanged tactical positions and FootballScript handlers (without a separate `save_team_skills` operation)
- **THEN** it persists the updated static attributes while preserving unchanged tactical positions, FootballScript handlers, and `skill_budget`, and a subsequent `get_team` returns the updated static attributes alongside the unchanged tactic and code

### Requirement: Team Editor Inspector FootballScript Help

The Team Editor right inspector accordion SHALL render two collapsible FootballScript help sections below `"Скиллы · #NN"` in exact order — `"Справка::Библиотека"` (standard library reference) and `"Справка::FootballScript"` (language quick guide) — both collapsed by default with independent multi-open toggling, displaying full localized structured reference content formatted for narrow columns with selectable text and horizontally scrollable code blocks, and no search or copy buttons.

#### Scenario: Right inspector displays Library and FootballScript help sections collapsed by default below Skills
- **WHEN** the Team Editor loads a team and renders the right inspector pane
- **THEN** the right inspector accordion renders three sections in order: `"Скиллы · #NN"` (expanded), `"Справка::Библиотека"` (collapsed), and `"Справка::FootballScript"` (collapsed), with no help button in the top toolbar and no search inputs or per-snippet copy buttons

#### Scenario: Expanding help sections renders full localized reference content with selectable text and multi-open toggling
- **WHEN** the user expands `"Справка::Библиотека"` and `"Справка::FootballScript"` and toggles `"Скиллы · #NN"` independently
- **THEN** multiple sections can remain open simultaneously inside the scrollable inspector accordion; `"Справка::Библиотека"` renders all localized standard library groups (globals, built-in functions, `decision:` actions, and `order by` keys) in compact narrow-column entries; `"Справка::FootballScript"` renders all localized language guide sections (comments & literals, variables, operators, functions & globals, `if`/`for`, and `decision:` without `block`/`use`) with code examples; and the help body allows text selection for copying to the clipboard

#### Scenario: Collapsing and re-expanding the right inspector rail preserves help section open state
- **WHEN** the user expands one or both help sections, collapses the right inspector panel via `»`, and re-expands it via `«`
- **THEN** collapsing hides the help sections along with the inspector body, and re-expanding restores the previously expanded help sections in their open state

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

### Requirement: IPC Team Editor Commands and Frontend API

The Tauri shell SHALL expose async `get_team`, `save_team`, `get_skill_budget_rules`, and `check_team` IPC commands backed by `AppState.team_service` and `AppState.simulation_service` with serialized DTOs and `ApiErrorDto` error mapping (including `INVALID_INPUT`), consumed by the frontend exclusively through `getTeam`/`saveTeam`/`getSkillBudgetRules` in `src/api/teams.ts` and `checkTeam` in `src/api/simulation.ts`.

#### Scenario: Loading and saving a team through `get_team` and `save_team` IPC commands
- **WHEN** `get_team` or `save_team` is invoked against `AppState`
- **THEN** it delegates to `TeamService::get_team` or `TeamService::save_team` and returns serialized team DTO (including `skill_budget`, without `preamble`) / unit success, or maps `ServiceError` to `ApiErrorDto` (`INVALID_INPUT`, `STORAGE_ERROR`, `SIMULATION_ERROR`, or `NOT_IMPLEMENTED`)

#### Scenario: Fetching skill budget rules and saving team skills through IPC commands
- **WHEN** `get_skill_budget_rules` is invoked against `AppState`
- **THEN** it delegates to `TeamService::get_skill_budget_rules` and returns serialized `SkillBudgetRulesDto`, or maps `ServiceError` to `ApiErrorDto` (`INVALID_INPUT`, `STORAGE_ERROR`, `SIMULATION_ERROR`, or `NOT_IMPLEMENTED`)

#### Scenario: Checking a team through the `check_team` IPC command
- **WHEN** `check_team` is invoked against `AppState` with player handler sources
- **THEN** it delegates to `SimulationService::check_team` and returns serialized `CheckTeamResultDto` (`errors` and `warnings` with handler location `{ player, handler }`, severity, line, col, and message), or maps `ServiceError` to `ApiErrorDto` (`INVALID_INPUT`, `SIMULATION_ERROR`, `STORAGE_ERROR`, or `NOT_IMPLEMENTED`)

#### Scenario: Consuming team editor contracts exclusively through `src/api/`
- **WHEN** frontend code calls `getTeam(teamId)`, `saveTeam(teamId, team)`, `getSkillBudgetRules()`, or `checkTeam(source)` in `src/api/teams.ts` and `src/api/simulation.ts`
- **THEN** each helper invokes the corresponding Tauri command with the expected payload shape and returns typed `Promise` DTOs matching the Rust serialization contract
