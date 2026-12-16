# Team Tactics Authoring Guide

This folder contains everything needed to design and implement a complete football team tactic in YNWA without access to the rest of the repository:

- **[`team_tactics_authoring_guide.md`](./team_tactics_authoring_guide.md)** (this document) — assignment, workflow, game overview, team directory layout, validation rules, and template description.
- **[`footballscript_guide.md`](./footballscript_guide.md)** — complete FootballScript language guide (syntax, types, operators, control flow, reusable blocks, preamble vs handler rules, and pitfalls).
- **[`scripting_player.md`](./scripting_player.md)** — player configuration schemas (`static.toml`, `tactical.toml`), the 7 reaction handlers, and the complete standard library reference.
- **[`template/`](./template/)** — ready-to-copy baseline team directory.

---

## 1. Assignment

Your goal is to design and implement a complete team tactic based on the provided [`template/`](./template/) directory.

### Workflow

1. **Copy [`template/`](./template/) to a separate directory** (for example, `<my_team>/`). Do not edit [`template/`](./template/) in place.
2. **Design the team's tactical positions and FootballScript logic** inside your copied directory.
3. **Validate your files manually** against all rules in this guide, [`footballscript_guide.md`](./footballscript_guide.md), and [`scripting_player.md`](./scripting_player.md). You do not have access to a match simulator, compiler, replay logs, or other teams; your solution must be self-contained, syntactically valid, and logically complete based solely on this documentation.

### What You May Edit

- `meta.toml` — optionally set `display_name` to name your team.
- `players/<NN>/tactical.toml` — edit `[play_positions]` (`basic`, `attack`, `defence`) and `[set_piece_positions]` (all 8 keys, including moving `"on_ball"` markers as long as validation rules are satisfied).
- `preamble.fs` — define shared literal constants and reusable `block ... end block` routines referenced by player handlers.
- `players/02/<handler>.fs` through `players/11/<handler>.fs` — implement the 7 reaction handlers for each outfield player.

### What You Must Not Edit

- `players/<NN>/static.toml` — **do not modify** player attributes or ratings.
- **Goalkeeper behavior** — **do not modify** any `.fs` file in `players/01/`. Goalkeeper handlers are pre-configured using built-in actions (`default_goalkeeper_with_ball`, `default_goalkeeper_cover_position`) and a hardcoded `run_to region M1:N1` target.
- **Squad structure** — keep all 11 player directories (`01` through `11`) and their contiguous tactical `number` values (`1` through `11`) in `tactical.toml`.

---

## 2. Game Overview

YNWA is a programmable 11-vs-11 football simulator. Instead of controlling players manually during a match, you configure each team ahead of time with:

1. **Tactical positions** (`tactical.toml`) — where each player positions themselves in neutral play (`basic`), in attack, in defence, and on fixed set pieces.
2. **Decision scripts** (`preamble.fs` and `players/<NN>/<handler>.fs`) — stateless FootballScript handlers that evaluate the current field situation and choose each player's next action.

The objective is to outscore the opponent over the course of a match through coherent team shape, set-piece organization, and decision-making.

### Pitch and Tactical Grid

- Pitch dimensions: **68 m wide (`X`) × ~104.6 m long (`Z`)**.
- Tactical grid: **26 columns × 40 rows** of square cells (~2.62 m per cell):
  - **Columns (`X`)**: `A` (left touchline) through `Z` (right touchline); columns `M` and `N` straddle the center line along the pitch length.
  - **Rows (`Z`)**: `1` (own goal line) through `40` (opponent goal line); the halfway line lies between rows `20` and `21`.
- **Egocentric perspective**: every position in `tactical.toml` and every query/zone/action in FootballScript is expressed from your own team's perspective (own goal at row `1`, opponent goal at row `40`, left touchline at column `A`). The simulator automatically mirrors coordinates when your team plays from the opposite side, so the same tactic works identically as either side.

### Match Stages

1. **Setup (Set Pieces)**: occurs at kick-offs, goal kicks, corner kicks, and throw-ins.
   - For fixed set pieces (kick-offs, goal kicks, corners), players move to their `[set_piece_positions]` from `tactical.toml` (the single player marked `"on_ball"` moves to the ball).
   - For floating set pieces (throw-ins), the engine invokes `team_has_set_piece.fs` or `opponent_has_set_piece.fs` so your team positions itself dynamically and sends one player to the ball.
2. **Restart (Taking the Set Piece)**: once all players are positioned, the set-piece taker executes `i_have_set_piece.fs` to put the ball into play.
3. **Play (Open Play)**: each player periodically re-evaluates their reaction handler (at a cadence influenced by `reaction_rate`) based on tactical ball control:
   - `i_have_ball.fs` — this player possesses the ball.
   - `ball_is_free.fs` — neither team has tactical control of the ball.
   - `team_has_ball.fs` — a teammate possesses the ball (or a teammate is ahead of a rolling pass in the forward control sector).
   - `opponent_has_ball.fs` — the opposing team has tactical control of the ball.

### Player Attributes

Each player has fixed ratings in `static.toml` (`reaction_rate`, `speed_rate`, `tackle_rate`, `shot_power`, `shot_accuracy`, range `10`–`100`). These attributes influence how quickly players react, run, tackle, and strike the ball. In the template, all players share balanced baseline ratings with slightly varied outfield reaction rates and high goalkeeper reaction rate.

---

## 3. Team Directory Structure & Validation Rules

A team tactic is stored as a directory with the following layout:

```text
<team_name>/
├── meta.toml
├── preamble.fs
└── players/
    ├── 01/
    │   ├── static.toml
    │   ├── tactical.toml
    │   ├── i_have_ball.fs
    │   ├── ball_is_free.fs
    │   ├── team_has_ball.fs
    │   ├── opponent_has_ball.fs
    │   ├── team_has_set_piece.fs
    │   ├── opponent_has_set_piece.fs
    │   └── i_have_set_piece.fs
    ├── 02/
    │   └── ... (same 9 files)
    ...
    └── 11/
        └── ... (same 9 files)
```

### File Roles and Validation Rules

- **`meta.toml`** (optional):
  - Contains `display_name = "<Team Name>"` (required if the file is present). If the file is omitted, the directory name is used.
- **`preamble.fs`** (required):
  - Shared across all 11 players.
  - May contain **only** `block <name> ... end block` declarations and top-level read-only literal `let` constants (no top-level `set`, `if`, `for`, `use`, or `decision:`).
- **`players/<NN>/`** (11 subdirectories `01`–`11`):
  - **`static.toml`** (required, **do not edit**): player `name` and fixed skill ratings (`10`–`100`).
  - **`tactical.toml`** (required):
    - `number`: contiguous squad number `1`–`11` matching the player directory.
    - `[play_positions]`: mandatory `basic`, `attack`, and `defence` positions, each a **single grid cell** (e.g. `"G15"`). Multi-cell ranges such as `"F14:H16"` or `"G15:G15"` are rejected.
    - `[set_piece_positions]`: must declare **all 8 mandatory fixed keys** listed in Section 2 of [`scripting_player.md`](./scripting_player.md), each a single grid cell (or `"on_ball"` on the 4 `own` keys).
    - **Grid bounds**: every cell must stay within `A1`–`Z40` (e.g., `"A1"` is valid; `"AA1"`, `"A41"`, `"A0"`, `"1A"` are invalid).
    - **No `"start"` alias**: `"kick off opp"` is a defensive set-piece position only and is not mirrored to `"start"`. Use `basic` as the neutral open-play position and initial `Play` spawn point.
    - **Multi-cell run targets**: because tactical positions are single cells, send a player to the center of a multi-cell area with a grid region literal in the handler, e.g. `decision: run_to region M1:N1` (or a named zone such as `decision: run_to opponent_penalty_area`).
    - **`"on_ball"` constraint**: each of the **4 `own` fixed set-piece keys** must be set to `"on_ball"` for **exactly one** player on the team. None of the **4 `opp` set-piece keys** may use `"on_ball"`.
  - **7 reaction handler `.fs` files** (all 7 required per player):
    - `i_have_ball.fs`, `ball_is_free.fs`, `team_has_ball.fs`, `opponent_has_ball.fs`, `team_has_set_piece.fs`, `opponent_has_set_piece.fs`, `i_have_set_piece.fs`.
    - Each file contains bare FootballScript statements (no `block` declarations).

---

## 4. Authoring Best Practices

1. **Factor shared logic into `preamble.fs`.** Keep individual `<handler>.fs` files short — often a single `use <block_name>` or a single `decision: <action>` — and put reusable tactical patterns (`press_or_defend`, `defender_with_ball`, `take_or_hold_attack`, etc.) in `preamble.fs`.
2. **Compose behaviors with fall-through `use` blocks.** A block does not have to end in a `decision:`. For example, a `try_through_ball` block can scan forwards and execute `decision: kick_to position_ahead(pos = p, dist = 5)` if a good option exists, or fall through to the caller's fallback (such as dribbling or shooting) if none is found.
3. **Guarantee a `decision:` on every handler path.** If a handler ends without executing a `decision:`, the player stops in place (`"no decision"`). End every top-level handler (or its final `use` block) with a clear fallback decision.
4. **Use `because "..."` tags.** Short descriptive reasons (e.g., `decision: pass_to p because "switch flank"`) make tactical intent obvious and help when reading match logs.
5. **Respect set-piece roles.**
   - In `team_has_set_piece.fs`, ensure at least one player runs to `ball_position` (for example via `is_among_closest_to_ball(count = 1)`) so throw-ins are taken promptly.
   - In `i_have_set_piece.fs`, you can distinguish set-piece types with `is_corner`, `is_throw_in`, `is_goal_kick`, and `is_kick_off` (and corner side with `ball_position in left_half` / `right_half`). Ensure every path ends with a kick/pass/shoot action (`pass_to`, `kick_to`, `shoot_to_goal`, `default_set_piece_kick`, or `default_goalkeeper_with_ball`) so the ball is released and play resumes.
6. **Double-check FootballScript syntax rules** before finishing — especially named arguments (`distance(from = ..., to = ...)`), no `()` on globals (`my_position`, `ball_position`, `is_corner`), no `/` division operator, and no chained comparisons (`a < b < c`). See the checklist in Section 10 of [`footballscript_guide.md`](./footballscript_guide.md).

---

## 5. Template Overview

The [`template/`](./template/) directory provides a valid, compilable starting point:

- **Formation**: standard 4-4-2 baseline (`01` GK; `02`–`05` defenders; `06`–`09` midfielders; `10`–`11` forwards).
- **Set pieces**: all 8 mandatory fixed keys are present for every player using their `defence` 4-4-2 position, with exactly one `"on_ball"` marker per `own` set-piece key. Throw-ins are handled via `team_has_set_piece.fs` (`use take_or_hold_attack`) and `opponent_has_set_piece.fs` (`decision: run_to defence_position`). The goalkeeper's pre-configured `team_has_ball.fs` and `team_has_set_piece.fs` use `decision: run_to region M1:N1` to keep the former multi-cell defensive target.
- **Attributes**: all player ratings in `static.toml` are `50`, except `reaction_rate`, which is `90` for the goalkeeper (`01`) and `51`–`60` for outfield players (`02`–`11`).
- **FootballScript files**:
  - `preamble.fs` defines two shared blocks: `not_implemented` (placeholder) and `take_or_hold_attack` (throw-in setup).
  - `players/01/*.fs` contains the pre-configured goalkeeper handlers (**do not modify**).
  - `players/02/*.fs` through `players/11/*.fs` contain all 7 handler files, using `use not_implemented` for the 4 open-play handlers and working defaults for the 3 set-piece handlers, ready to be replaced with your team's tactic.
