## MODIFIED Requirements

### Requirement: Team Editor Shell Layout, Splitters, and Collapsible Inspector

The Team Editor screen SHALL render in the green IDE theme with a top toolbar (team `display_name` on the left; "Проверить", "Сохранить", "Отменить" aligned to the center pane right edge, and "Назад" at the far right, preserving action-to-Back distance when collapsed) and a three-column workspace shell (left 2D tactical pitch pane, center code editor pane, empty right pane, pointer-draggable clamped splitters, and a heading-free right panel collapsing to a `«` rail).

#### Scenario: Top toolbar displays team name on the left and action controls with Back on the right
- **WHEN** the Team Editor screen is rendered for a selected team
- **THEN** the top toolbar displays the team's `display_name` on the left (with no color swatch, skills button, tactic/version selector, or match button) and places "Проверить", "Сохранить", "Отменить" aligned to the center pane right edge separated from "Назад" at the far right, the left pane renders the 2D tactical pitch editor and the center pane renders the code editor once loaded, and the right workspace pane remains an empty structural container

#### Scenario: Three-column shell supports pointer-draggable splitters with clamped bounds
- **WHEN** the user drags the left-center or center-right vertical splitter horizontally across the workspace, including past minimum and maximum width limits
- **THEN** the corresponding pane width updates smoothly during the drag and clamps strictly within its configured minimum and maximum bounds while the center pane retains usable width

#### Scenario: Right inspector panel collapses to a vertical rail and re-expands to its previous width
- **WHEN** the user clicks the right panel collapse button (`»`) and then clicks the collapsed vertical rail (`«`)
- **THEN** collapsing hides the center-right splitter and expanded panel body, shows the collapsed `«` rail without any "Инспектор" heading or label, and keeps the action buttons at the same distance from "Назад", and re-expanding restores the right panel to its previous width and shows the center-right splitter again

## ADDED Requirements

### Requirement: Team Editor Code Pane and Compiler Errors Panel

The Team Editor center pane SHALL render a two-tab code editor ("Обработчики" with active player pill `#NN` and "Преамбула", omitting panel toggle, line counts, shortcut labels, and help buttons), a multi-open 7-handler accordion grouped into play and set-piece handlers, a preamble textarea, and a bottom collapsible "Ошибки компиляции" panel with a clamped horizontal splitter displaying plain-text diagnostics.

#### Scenario: Switching between Handlers and Preamble tabs displays the selected player's 7 handlers and the team preamble without prototype-only clutter
- **WHEN** the user views the center pane for a selected player, toggles handler accordion sections, switches to another player on the pitch, and switches between "Обработчики" and "Преамбула"
- **THEN** "Обработчики" shows the selected player's `#NN` pill and 7 handlers grouped into play (4) and "Стандарты" (3) with `i_have_ball` open by default, first-line previews, and multi-open toggling; switching players updates the `#NN` pill and displayed handler sources; "Преамбула" displays the team preamble textarea; and no panel-toggle button, line-count label, shortcut hint, help button, or per-handler height resizer is rendered

#### Scenario: Editing handler or preamble code updates the draft, activates Check, Save, and Revert, and clears any red error dot
- **WHEN** the user edits any of the selected player's 7 handlers or the team preamble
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

