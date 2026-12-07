# Team Tactics Authoring Guide

This folder contains everything needed to design and implement a complete football team tactic:

- **[`README.md`](./README.md)** (this document) — task specification, game overview, authoring best practices, filesystem layout, and template description.
- **[`scripting_player.md`](./scripting_player.md)** — complete scripting reference (grid notation, `static.toml` and `tactical.toml` schemas, public Lua API, and the 7 reaction handlers).
- **[`template/`](./template/)** — ready-to-copy baseline team directory.

---

## 1. Assignment

Your goal is to design and implement a complete team tactic based on the provided [`template/`](./template/) directory.

### Workflow

1. **Copy [`template/`](./template/) to a separate directory** (for example, `<my_team>/`). Do not edit [`template/`](./template/) in place.
2. **Design the team's tactical positions and player scripts** inside your copied directory.
3. **Validate your files manually** against all rules in this guide and in [`scripting_player.md`](./scripting_player.md). You do not have access to a match simulator, replay logs, or other teams; your solution must be self-contained, syntactically valid, and logically complete based solely on this documentation.

### What You May Edit

- `meta.toml` — optionally set `display_name` to name your team.
- `players/<NN>/tactical.toml` — edit `[play_positions]` (`attack`, `defence`) and `[set_piece_positions]` (all 8 keys, including moving `"on_ball"` markers as long as validation rules are satisfied).
- `preamble.lua` — define shared helper functions referenced by the player handlers (no `team_play` or role tables).
- `players/02/script.lua` through `players/11/script.lua` — define all 7 reaction handlers for each outfield player.

### What You Must Not Edit

- `players/<NN>/static.toml` — **do not modify** player attributes or ratings.
- **Goalkeeper behavior** — **do not modify** `players/01/script.lua`. Goalkeeper actions are pre-configured using the standard library (`default_goalkeeper_with_ball`, `default_goalkeeper_cover_position`, `run_to_defence_position`).
- **Squad structure** — keep all 11 player directories (`01` through `11`) and their contiguous tactical `number` values (`1` through `11`) in `tactical.toml`.

---

## 2. Game Overview

YNWA is a programmable 11-vs-11 football simulator. Instead of controlling players manually during a match, you configure each team ahead of time with:

1. **Tactical positions** (`tactical.toml`) — where each player positions themselves in attack, in defence, and on every set piece.
2. **Decision scripts** (`preamble.lua` and `players/<NN>/script.lua`) — stateless Lua handlers that evaluate the current field situation and choose each player's next action.

The objective is to outscore the opponent over the course of a match through coherent team shape, set-piece organization, and decision-making.

### Pitch and Tactical Grid

- Pitch dimensions: **68 m wide (`X`) × ~104.6 m long (`Z`)**.
- Tactical grid: **26 columns × 40 rows** of square cells (~2.62 m per cell):
  - **Columns (`X`)**: `A` (left touchline) through `Z` (right touchline); columns `M` and `N` straddle the center line along the pitch length.
  - **Rows (`Z`)**: `1` (own goal line) through `40` (opponent goal line); the halfway line lies between rows `20` and `21`.
- **Egocentric perspective**: every position in `tactical.toml` and every query/action in Lua is expressed from your own team's perspective (own goal at row `1`, opponent goal at row `40`, left touchline at column `A`). The simulator automatically mirrors coordinates when your team plays from the opposite side, so the same tactic works identically as either side.

### Match Stages

1. **Setup (Set Pieces)**: occurs at kickoff, goal kicks, corner kicks, and throw-ins. Players automatically move to their configured `[set_piece_positions]` (and the single player marked `"on_ball"` moves to the ball). Once all players are in position, open play begins.
2. **Play (Open Play)**: each player periodically re-evaluates their decision script (at a cadence influenced by their `reaction_rate`) based on the current ball-possession state:
   - `"i_have_ball"` — this player possesses the ball.
   - `"ball_is_free"` — neither team possesses the ball.
   - `"team_has_ball"` — a teammate possesses the ball (or the ball is in flight from a teammate's kick/pass).
   - `"opponent_has_ball"` — the opposing team possesses the ball (or last kicked it).

### Player Attributes

Each player has fixed ratings in `static.toml` (`reaction_rate`, `speed_rate`, `tackle_rate`, `shot_power`, `shot_accuracy`, range `10`–`100`). These attributes influence how quickly players react, run, tackle, and strike the ball. In the template, all players share balanced baseline ratings with slightly varied outfield reaction rates and high goalkeeper reaction rate.

For the full scripting API, coordinate/grid notation, and `tactical.toml` key list, see **[`scripting_player.md`](./scripting_player.md)**.

---

## 3. Best Practices and Future DSL Compliance

User-authored Lua scripts are an intermediate representation: in the future, a dedicated domain-specific language (DSL) will transpile to Lua. Even though Lua does not strictly enforce all boundaries at runtime, your scripts **must** follow these rules:

1. **Use only the documented public API.** Call only the functions listed in Section 3 of [`scripting_player.md`](./scripting_player.md). Never access undocumented globals, internal tables, or engine-internal functions.
2. **Treat positions as opaque values.** Never read or perform arithmetic on raw `.x`, `.y`, or `.z` fields of position tables returned by `my_position()`, `ball_position()`, `teammate_position(n)`, or `opponent_position(n)`. Compare positions exclusively via `distance(p1, p2)` and the documented predicates (`is_in_region`, `ball_is_in_region`, `is_in_opponent_penalty_area`, `is_teammate_ahead/behind/left/right`, `is_opponent_*`, `is_ball_ahead/behind`, `count_*_around`, `is_*_free`).
3. **Never construct raw decision tables.** Do not return hand-crafted tables such as `{ action = ... }`. Always return the value produced by a documented decision-making function (`stop`, `chase_ball`, `run_to_*`, `pass_to`, `kick_to_*`, `default_goalkeeper_*`).
4. **Never override `make_decision()`.** The dispatcher is provided by the platform and calls the global handler for the current state directly. Configure behavior solely through the 7 handler functions in `players/<NN>/script.lua` and the shared helpers in `preamble.lua`.
5. **Handle all seven states cleanly.** Every player must define all 7 handlers (`i_have_ball`, `ball_is_free`, `team_has_ball`, `opponent_has_ball`, `team_has_set_piece`, `opponent_has_set_piece`, `i_have_set_piece`), and every code path in a handler must return a decision. A handler returning `nil` falls back to `stop("no decision")`; a missing handler raises a runtime error.
6. **Stick to DSL-compatible control flow:**
   - Use simple `if / elseif / else` branching, local variables, boolean/arithmetic expressions, and reusable named functions (modeling DSL named blocks).
   - Avoid custom data structures, closures, metatables, or general-purpose table manipulation.
   - When iterating over players, use **only** non-nested `for player in each(...)` or `for player in order_by_distance_asc(...)` over an explicit squad-number list (e.g. `{9, 10}`) or `teammate_numbers()` / `opponent_numbers()`. Do not write nested loops or iterate with `pairs` / `ipairs`.
   - Keep handlers **stateless**: decisions should depend only on the current call's API queries, not mutable variables persisted across ticks.
   - Prefer **point-free handler assignment** when a function takes no extra arguments (for example, `ball_is_free = chase_ball` rather than wrapping it in an anonymous function).
   - You may pass an optional short string `reason` argument to decision functions to label why a branch was chosen.

---

## 4. Team Directory Structure

A team tactic is stored as a directory with the following layout:

```text
<team_name>/
├── meta.toml
├── preamble.lua
└── players/
    ├── 01/
    │   ├── static.toml
    │   ├── tactical.toml
    │   └── script.lua
    ├── 02/
    │   ├── static.toml
    │   ├── tactical.toml
    │   └── script.lua
    ...
    └── 11/
        ├── static.toml
        ├── tactical.toml
        └── script.lua
```

### File Roles and Validation Rules

- **`meta.toml`** (optional):
  - Contains `display_name = "<Team Name>"`. If omitted, the directory name is used.
- **`preamble.lua`** (required):
  - Loaded once per player at match start.
  - Defines shared helper functions referenced by the 7 reaction handlers in each player's `script.lua`. It must not define `team_play` or role tables.
- **`players/<NN>/`** (11 subdirectories `01`–`11`, loaded in lexicographical order):
  - **`static.toml`** (required, **do not edit**): player `name` and fixed skill ratings (`10`–`100`).
  - **`tactical.toml`** (required):
    - `number`: contiguous squad number `1`–`11` matching the player directory.
    - `[play_positions]`: `attack` and `defence` positions in grid notation (single cell like `"G15"` or inclusive rectangular region like `"F14:H16"`).
    - `[set_piece_positions]`: must declare **all 8 mandatory fixed keys** listed in Section 2 of [`scripting_player.md`](./scripting_player.md).
    - **Grid bounds**: every cell/region must stay within `A1`–`Z40` with top-left `<=` bottom-right (e.g., `"A1:C3"` is valid; `"C3:A1"` or `"AA1"` is invalid).
    - **`"on_ball"` constraint**: each of the **4 `own` fixed set-piece keys** must be set to `"on_ball"` for **exactly one** player on the team. None of the **4 `opp` set-piece keys** may use `"on_ball"`.
  - **`script.lua`** (required):
    - Defines all 7 reaction handlers as global functions or point-free assignments to shared helpers (no `player_play` table).

---

## 5. Template Overview

The [`template/`](./template/) directory provides a valid starting point:

- **Formation**: standard 4-4-2 baseline (`01` GK; `02`–`05` defenders; `06`–`09` midfielders; `10`–`11` forwards).
- **Set pieces**: all 8 mandatory fixed keys are present for every player using their base 4-4-2 position with no special set-piece shifts, and exactly one `"on_ball"` marker is assigned per `own` set-piece key. Floating set pieces (throw-ins) are handled by the `team_has_set_piece` / `opponent_has_set_piece` handlers in each player's `script.lua`, which reference the shared `take_or_hold_attack` helper from `preamble.lua`.
- **Attributes**: all player ratings in `static.toml` are `50`, except `reaction_rate` which is `90` for the goalkeeper (`01`) and assigned values in `50`–`60` for outfield players (`02`–`11`).
- **Scripts**:
  - `preamble.lua` defines shared placeholder helpers (`not_implemented`, `take_or_hold_attack`).
  - `players/01/script.lua` assigns the pre-configured goalkeeper handlers (do not modify).
  - `players/02/script.lua` through `players/11/script.lua` define all 7 handlers with placeholder `not_implemented` handlers for live play, ready to be replaced.

