## MODIFIED Requirements

### Requirement: Team Editor Shell Layout, Splitters, and Collapsible Inspector

The Team Editor screen SHALL render in the green IDE theme with a top toolbar (team `display_name` on the left; "Проверить", "Сохранить", "Отменить" aligned to the center pane right edge, and "Назад" at the far right, preserving action-to-Back distance when collapsed) and a three-column workspace shell (left 2D tactical pitch pane, empty center and right panes, pointer-draggable clamped splitters, and a heading-free right panel collapsing to a `«` rail).

#### Scenario: Top toolbar displays team name on the left and action controls with Back on the right
- **WHEN** the Team Editor screen is rendered for a selected team
- **THEN** the top toolbar displays the team's `display_name` on the left (with no color swatch, skills button, tactic/version selector, or match button) and places "Проверить", "Сохранить", "Отменить" aligned to the center pane right edge separated from "Назад" at the far right, the left pane renders the 2D tactical pitch editor once loaded, and the center and right workspace panes remain empty structural containers

#### Scenario: Three-column shell supports pointer-draggable splitters with clamped bounds
- **WHEN** the user drags the left-center or center-right vertical splitter horizontally across the workspace, including past minimum and maximum width limits
- **THEN** the corresponding pane width updates smoothly during the drag and clamps strictly within its configured minimum and maximum bounds while the center pane retains usable width

#### Scenario: Right inspector panel collapses to a vertical rail and re-expands to its previous width
- **WHEN** the user clicks the right panel collapse button (`»`) and then clicks the collapsed vertical rail (`«`)
- **THEN** collapsing hides the center-right splitter and expanded panel body, shows the collapsed `«` rail without any "Инспектор" heading or label, and keeps the action buttons at the same distance from "Назад", and re-expanding restores the right panel to its previous width and shows the center-right splitter again

## ADDED Requirements

### Requirement: Team Editor Tactical Pitch and Set-Piece Taker Slot

The Team Editor left pane SHALL render an interactive 2D tactical pitch (`26×40` grid `A1..Z40`, own goal at bottom row `1`, opponent goal at top row `40`) with all 10 real engine modes, player selection (default `#1`), cell-snapped drag-and-drop, compiler-error badges, and a fixed-height bottom bar showing the play legend, a dedicated `"on_ball"` taker slot for own set pieces, or an opponent set-piece caption.

#### Scenario: Switching across all 10 real engine modes renders the corresponding formation and static set-piece ball landmark
- **WHEN** the user switches between the 2 paired play modes (`basic`+`attack`, `basic`+`defence`) and the 8 set-piece modes (`kick off own/opp`, `goal kick own/opp`, `corner own/opp left/right`)
- **THEN** the active mode button updates, play modes draw base markers, shifted ghost markers, displacement arrows, and the play legend, and set-piece modes draw positional markers alongside a static ball landmark at the corresponding restart point while keeping the canvas area height stable

#### Scenario: Clicking and dragging markers selects players and updates grid coordinates while marking the editor dirty without invalidating code check
- **WHEN** the user clicks a player marker on the pitch and drags either a base, shifted, or set-piece marker to a new grid cell
- **THEN** clicking selects that player, dragging snaps the edited position key to the target `A1..Z40` cell in real time, and changing a position enables "Сохранить" and "Отменить" without altering the "Проверить" button state

#### Scenario: Own set-piece modes display 10 positional markers on the pitch and a dedicated taker slot below that supports selection and role swap
- **WHEN** the user views any of the 4 own set-piece modes (`kick off own`, `goal kick own`, `corner own left`, `corner own right`), clicks the taker badge in the bottom bar, selects another positional player, and clicks the assign-taker button
- **THEN** only the 10 positional players are drawn on the pitch canvas while the `"on_ball"` player is shown in the bottom taker slot; clicking the taker badge selects the taker (disabling the assign button); selecting another player enables the assign button; and clicking assign moves the selected player into `"on_ball"` while moving the former taker onto the newly assigned player's freed grid cell and marking the editor dirty

#### Scenario: Saving and reverting persist or restore tactical positions and set-piece taker assignments
- **WHEN** the user drags a player marker or reassigns a set-piece taker and then either confirms "Отменить" or clicks "Сохранить"
- **THEN** confirming "Отменить" restores all tactical positions and `"on_ball"` assignments to the last saved snapshot without re-running `checkTeam`, while clicking "Сохранить" calls `saveTeam` with the updated `TeamDetails` (persisting the new cells and `"on_ball"` role) and disables "Сохранить" and "Отменить"

#### Scenario: Players with compiler errors display error badges on pitch markers and in the taker slot
- **WHEN** `checkTeam` reports handler errors for one or more players
- **THEN** players with handler errors show a red error badge on their pitch marker and on the taker badge in the bottom bar when that player is `"on_ball"`
