## MODIFIED Requirements

### Requirement: Team Editor Code Pane and Compiler Errors Panel

The Team Editor center pane SHALL render a three-tab code editor ("Игра", "Стандарты", "Преамбула") with the active player `#NN` pill on the right of the tab bar outside the tab buttons (visible on "Игра" and "Стандарты", hidden on "Преамбула"), omitting tab error badges, panel toggle, line counts, shortcut labels, help buttons, and handler resizers; multi-open play (4) and set-piece (3) accordions; a preamble code editor; and a collapsible "Ошибки компиляции" panel with a clamped splitter.

#### Scenario: Switching between Handlers and Preamble tabs displays the selected player's 7 handlers and the team preamble without prototype-only clutter
- **WHEN** the user views the center pane for a selected player, toggles handler accordion sections, switches between "Игра", "Стандарты", and "Преамбула", and switches to another player on the pitch
- **THEN** the tab bar displays the three tabs ("Игра", "Стандарты", "Преамбула") without tab-level error badges and renders the active player `#NN` pill on the right side of the tab bar outside the tab buttons (visible on "Игра" and "Стандарты", hidden on "Преамбула"); "Игра" displays the 4 play handlers (`i_have_ball`, `ball_is_free`, `team_has_ball`, `opponent_has_ball`) with all 4 play handlers open by default; "Стандарты" displays the 3 set-piece handlers (`i_have_set_piece`, `team_has_set_piece`, `opponent_has_set_piece`) with all 3 set-piece handlers open by default and no inline group divider; both handler tabs support first-line previews and multi-open toggling; switching players updates the `#NN` pill and displayed handler sources; "Преамбула" displays the team preamble code editor; and no panel-toggle button, line-count label, shortcut hint, help button, or per-handler height resizer is rendered

#### Scenario: Editing handler or preamble code updates the draft, activates Check, Save, and Revert, and clears any red error dot
- **WHEN** the user edits any of the selected player's 7 handlers or the team preamble in its code editor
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

## ADDED Requirements

### Requirement: Team Editor FootballScript Syntax Highlighting and CodeMirror Integration

Every FootballScript handler and preamble input in the Team Editor SHALL be powered by CodeMirror 6 with syntax highlighting driven by an autonomous static catalog inside `ynwa-app/`, a calm four-color green IDE palette, line numbers, standard bracket matching, subtle active-line highlighting, and 4-space `Tab` indentation, without auto-closing brackets, inline lint diagnostics, or autocomplete.

#### Scenario: FootballScript syntax highlighting classifies language tokens into four semantic colors
- **WHEN** a handler or preamble code editor contains FootballScript keywords, actions, stdlib functions, `order by` keys, stdlib globals, string literals, numeric and boolean literals, `#` line comments, and grid cell/range tokens (`A1..Z40`)
- **THEN** the editor applies a calm four-color green IDE palette with one color for keywords, one shared color for standard-library symbols (actions, functions, order-by keys, globals), one shared color for literals (strings, numbers, booleans, grid cells), and one muted color for comments, while identifiers, operators, punctuation, and brackets keep the default text color, without misclassifying identifiers that merely start with a keyword prefix or text inside strings and comments

#### Scenario: Code editor provides line numbers, bracket matching, subtle active-line highlight, 4-space Tab indentation, and no auto-closing brackets
- **WHEN** the user interacts with a handler or preamble code editor
- **THEN** the editor renders a line-number gutter, highlights matching `()` and `[]` brackets around the cursor, applies a subtle highlight to the active line, inserts 4 spaces on `Tab`, and does NOT auto-insert closing characters when typing `(`, `[`, or `"`

#### Scenario: Switching players resets editor undo history without leaking edits across players
- **WHEN** the user edits a handler for player `#1`, switches to player `#9`, and triggers Undo (`Ctrl+Z` / `Cmd+Z`)
- **THEN** player `#9`'s handler retains its own source and does not revert to player `#1`'s code

#### Scenario: Autonomous frontend language catalog loads statically without backend or cross-repo coupling
- **WHEN** `ynwa-app/` builds and mounts the Team Editor
- **THEN** syntax highlighting reads exclusively from the generated static catalog `src/editor/footballScriptCatalog.json` bundled inside `ynwa-app/`, with zero runtime IPC calls and zero parent-directory imports
