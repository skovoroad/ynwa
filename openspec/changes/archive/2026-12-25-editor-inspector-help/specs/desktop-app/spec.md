## ADDED Requirements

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

## MODIFIED Requirements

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

