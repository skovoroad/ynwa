## MODIFIED Requirements

### Requirement: Team Editor Shell Layout, Splitters, and Collapsible Inspector

The Team Editor screen SHALL render in the green IDE theme with a top toolbar (team `display_name` on the left; "Проверить", "Сохранить", "Отменить" aligned to the center pane right edge, and "Назад" at the far right, preserving action-to-Back distance when collapsed) and a three-column workspace shell (left 2D tactical pitch pane, center code editor pane, right read-only skills inspector pane, pointer-draggable clamped splitters, and a heading-free right panel collapsing to a `«` rail).

#### Scenario: Top toolbar displays team name on the left and action controls with Back on the right
- **WHEN** the Team Editor screen is rendered for a selected team
- **THEN** the top toolbar displays the team's `display_name` on the left (with no color swatch, skills button, tactic/version selector, or match button) and places "Проверить", "Сохранить", "Отменить" aligned to the center pane right edge separated from "Назад" at the far right, and once loaded the left pane renders the 2D tactical pitch editor, the center pane renders the code editor, and the right pane renders the read-only skills inspector

#### Scenario: Three-column shell supports pointer-draggable splitters with clamped bounds
- **WHEN** the user drags the left-center or center-right vertical splitter horizontally across the workspace, including past minimum and maximum width limits
- **THEN** the corresponding pane width updates smoothly during the drag and clamps strictly within its configured minimum and maximum bounds while the center pane retains usable width

#### Scenario: Right inspector panel collapses to a vertical rail and re-expands to its previous width
- **WHEN** the user clicks the right panel collapse button (`»`) and then clicks the collapsed vertical rail (`«`)
- **THEN** collapsing hides the center-right splitter and expanded panel body, shows the collapsed `«` rail without any "Инспектор" heading or label, and keeps the action buttons at the same distance from "Назад", and re-expanding restores the right panel to its previous width and shows the center-right splitter again

## ADDED Requirements

### Requirement: Team Editor Read-Only Player Skills Inspector

The Team Editor right pane SHALL render a single-section collapsible accordion ("Скиллы · `#NN`", open by default, with no edit button and no AI section) displaying the selected player's 5 static attributes in canonical order with 10-tier color-coded level bars and matching numeric values, backed by reusable skill scale and palette primitives.

#### Scenario: Skills inspector displays the selected player's 5 static attributes with 10-tier color bars and no edit or AI controls
- **WHEN** the Team Editor loads a team and displays the right inspector pane for the active player
- **THEN** the inspector renders one accordion section titled with the active player's zero-padded number (`#01`..`#11`), showing all 5 static attributes (`speed_rate`, `reaction_rate`, `tackle_rate`, `shot_power`, `shot_accuracy`) with localized names, 10 color-coded level bars filled up to the player's value, and color-matched numeric values, with no edit button and no AI assistant section

#### Scenario: Switching active players on the pitch or via the set-piece taker slot updates the inspector header and skill values
- **WHEN** the user selects a different player on the tactical pitch or clicks the set-piece taker badge in the bottom bar
- **THEN** the skills inspector header updates to the newly selected player's `#NN` number and all 5 skill rows update immediately to that player's static attributes

#### Scenario: Inspector skills accordion section toggles open and closed independently of the right panel collapse rail
- **WHEN** the user clicks the skills accordion header to collapse and re-expand the section, and collapses/re-expands the right panel via `»` / `«`
- **THEN** clicking the accordion header hides and restores the 5 skill rows cleanly, and collapsing/re-expanding the right panel hides and restores the inspector pane without losing the selected player's skill display

