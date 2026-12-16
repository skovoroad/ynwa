# Player & Standard Library Reference

Complete reference for configuring players (`static.toml`, `tactical.toml`), writing the 7 reaction handlers, and using the FootballScript standard library.

For FootballScript syntax, types, operators, and control flow, see **[`footballscript_guide.md`](./footballscript_guide.md)**. For team directory layout and authoring workflow, see **[`team_tactics_authoring_guide.md`](./team_tactics_authoring_guide.md)**.

---

## 1. Pitch, Coordinates, and Tactical Grid

- **Pitch dimensions**: **68 m wide (`X`) × ~104.6 m long (`Z`)**.
  - `X = 0` is the **left touchline**; `X = 68` is the **right touchline**.
  - `Z = 0` is your **own goal line**; `Z ≈ 104.6` is the **opponent's goal line**.
- **Egocentric team perspective**: every position in `tactical.toml` and every query, zone, and action in FootballScript is expressed from your own team's side. When your team plays from the opposite end, the engine mirrors coordinates automatically, so identical files work for both sides.
- **Tactical grid**: **26 columns × 40 rows** of square cells (~2.62 m per cell):
  - **Columns (`X`)**: `A` (left touchline) through `Z` (right touchline). Columns `M` and `N` straddle the pitch centerline.
  - **Rows (`Z`)**: `1` (own goal line) through `40` (opponent goal line). The halfway line lies between rows `20` and `21`.
  - **Key pitch zones on the grid**:
    - `own_penalty_area`: `E1:V7` (`~47.1 m` wide × `~18.3 m` deep).
    - `opponent_penalty_area`: `E34:V40`.
    - Goals: `7.32 m` wide, centered between columns `M` and `N` on rows `1` (own) and `40` (opponent).
  - **Notation**: a single cell is `"M22"`; an inclusive rectangular region is `"A1:B2"` (top-left `<=` bottom-right). Tactical positions in `tactical.toml` accept **single cells only** — multi-cell ranges (including `"A1:A1"`) are rejected at team load. FootballScript `region` literals still accept rectangular regions.
- **Area containment (`in`)**: uses half-open interior bounds (`min_x <= x < max_x` and `min_z <= z < max_z`) so adjacent cells and halves partition the pitch without overlap. Outer pitch boundaries (touchlines and goal lines) are inclusive.

---

## 2. Player Attributes and Positions

### Static Attributes (`players/<NN>/static.toml`)

Fixed ratings for each player (do not edit in the template):

| Field | Type / Range | Meaning |
|---|---|---|
| `name` | non-empty string | Player display name |
| `reaction_rate` | `10`–`100` | How frequently the player re-evaluates decisions |
| `speed_rate` | `10`–`100` | Running speed |
| `tackle_rate` | `10`–`100` | Ball-winning effectiveness |
| `shot_power` | `10`–`100` | Maximum kick speed |
| `shot_accuracy` | `10`–`100` | Kick angular precision |

### Tactical Positions (`players/<NN>/tactical.toml`)

| Field | Meaning |
|---|---|
| `number` | Tactical squad number (`1`–`11`, matching directory `01`–`11`) |
| `[play_positions]` | Mandatory `basic`, `attack`, and `defence` — regular play positions (single grid cells) |
| `[set_piece_positions]` | All 8 mandatory fixed set-piece keys, each a single grid cell or `"on_ball"` (see below) |

**The 8 mandatory `[set_piece_positions]` keys:**

```toml
"kick off own"    = "..."
"kick off opp"    = "..."
"goal kick own"   = "..."
"goal kick opp"   = "..."
"corner own left" = "..."
"corner own right"= "..."
"corner opp left" = "..."
"corner opp right"= "..."
```

- Each key's value is a valid **single** grid cell within `A1`–`Z40` (e.g. `"M22"`). Multi-cell ranges (`"A1:B2"`, `"M1:N1"`, `"A1:A1"`) are rejected; the 4 `own` keys may use the special `"on_ball"` marker instead.
- **`"on_ball"` rule**: allowed **only** in the 4 `own` keys (`"kick off own"`, `"goal kick own"`, `"corner own left"`, `"corner own right"`), and **exactly one** player on the team must be `"on_ball"` for each of those 4 keys. Never use `"on_ball"` in any `opp` key.
- **`basic` play position**: mandatory alongside `attack` and `defence`. It is the player's neutral open-play position and the spawn position when `Play` starts.
- **No implicit `"start"` alias**: `"kick off opp"` is stored only under its own key and is **not** registered as `"start"`.
- **Multi-cell run targets**: because tactical positions are single cells, send a player to the center of a multi-cell area with a grid region literal or named zone in the handler, e.g. `decision: run_to region M1:N1` or `decision: run_to opponent_penalty_area`.
- **Floating set pieces (throw-ins)**: not configured in `tactical.toml`. During `Setup`, the engine invokes `team_has_set_piece.fs` or `opponent_has_set_piece.fs` so players position themselves dynamically.

---

## 3. The 7 Reaction Handlers

Each player directory (`players/01/` through `players/11/`) must contain all **7** FootballScript handler files. On every decision tick, the engine classifies the current situation and invokes the matching handler:

| File | Stage | When Invoked |
|---|---|---|
| `i_have_set_piece.fs` | `Restart` | I am the set-piece taker and must put the ball into play |
| `team_has_set_piece.fs` | `Setup` | My team is setting up a restart (e.g., throw-in positioning) |
| `opponent_has_set_piece.fs` | `Setup` | The opponent is setting up a restart |
| `i_have_ball.fs` | `Play` | I currently possess the ball |
| `ball_is_free.fs` | `Play` | Neither team has tactical ball control |
| `team_has_ball.fs` | `Play` | My team has tactical ball control (and I am not the ball owner) |
| `opponent_has_ball.fs` | `Play` | The opposing team has tactical ball control |

### Tactical Ball Control (Open Play)

In `Play`, `ball_is_free` vs `team_has_ball` vs `opponent_has_ball` is determined by **tactical ball control**, not simply who touched the ball last:

- While a player physically possesses the ball — that player's team has control (`i_have_ball` for the carrier, `team_has_ball` for teammates, `opponent_has_ball` for opponents).
- While a free ball is stopped or nearly stopped (horizontal speed `< 1` m/s) — neither team has control (`ball_is_free` for everyone).
- While a free ball is rolling — the last possessing team keeps tactical control **only if** at least one of its players is ahead of the ball inside the forward sector (half-angle ~27.2° around the ball's planar velocity, radius `v² / (2 · 3.5) + 5` m, i.e., stopping distance plus 5 m); otherwise neither team has control (`ball_is_free` for both teams).

### Set-Piece Taker Requirement (`i_have_set_piece.fs`)

During `Restart`, the match transitions back to `Play` only when the taker releases the ball. Every path in `i_have_set_piece.fs` **must** end with a kick, pass, or shoot action (`pass_to`, `kick_to`, `shoot_to_goal`, `default_set_piece_kick`, or `default_goalkeeper_with_ball`); returning `stop`, `run_to`, or `chase_ball` will leave the restart unfinished.

### No-Decision Fallback

If a handler finishes without executing any `decision:` statement, the player falls back to `stop` with reason `"no decision"`.

---

## 4. Standard Library Reference

Every built-in symbol available in FootballScript is listed below.

### 4.1 Built-in Globals

Read directly by name — **do not** add `()`.

| Global | Type | Meaning |
|---|---|---|
| `my_position` | `position` | Current player's position |
| `ball_position` | `position` | Current ball position |
| `ball` | `position` | Alias for `ball_position` (current ball position) |
| `basic_position` | `position` | My `basic` play position from `tactical.toml` |
| `attack_position` | `position` | My `attack` play position from `tactical.toml` |
| `defence_position` | `position` | My `defence` play position from `tactical.toml` |
| `opponent_penalty_area` | `area` | Opponent's penalty area |
| `own_penalty_area` | `area` | Own penalty area |
| `left_half` | `area` | Left half of the pitch (`0 <= X < width / 2`) |
| `right_half` | `area` | Right half of the pitch (`width / 2 <= X <= width`) |
| `own_half` | `area` | Defensive half of the pitch (`0 <= Z < length / 2`) |
| `opponent_half` | `area` | Attacking half of the pitch (`length / 2 <= Z <= length`) |
| `is_corner` | `boolean` | `true` during a corner kick (`Setup` or `Restart`) |
| `is_throw_in` | `boolean` | `true` during a throw-in (`Setup` or `Restart`) |
| `is_goal_kick` | `boolean` | `true` during a goal kick (`Setup` or `Restart`) |
| `is_kick_off` | `boolean` | `true` during a kick-off (`Setup` or `Restart`) |

### 4.2 Built-in Functions

All arguments **must** be passed by name (`param = expr`).

| Function | Parameters | Returns | Semantics |
|---|---|---|---|
| `distance` | `from: player \| position`, `to: player \| position` | `number` | Horizontal (2D XZ) distance in meters |
| `is_free` | `player: player` | `boolean` | For a teammate: `true` if no opponent is strictly within `5` m. For an opponent: `true` if no teammate (including me) is strictly within `5` m |
| `is_ahead` | `pos: player \| position`, `of: player \| position` | `boolean` | `true` if `pos` is strictly closer to the opponent goal line than `of` (`pos.Z > of.Z`; zero tolerance, `false` when equal) |
| `is_behind` | `pos: player \| position`, `of: player \| position` | `boolean` | `true` if `pos` is strictly closer to the own goal line than `of` (`pos.Z < of.Z`; zero tolerance, `false` when equal) |
| `is_left` | `pos: player \| position`, `of: player \| position` | `boolean` | `true` if `pos` is strictly to the left of `of` (`pos.X < of.X`; zero tolerance, `false` when equal) |
| `is_right` | `pos: player \| position`, `of: player \| position` | `boolean` | `true` if `pos` is strictly to the right of `of` (`pos.X > of.X`; zero tolerance, `false` when equal) |
| `count_teammates_around` | `pos: player \| position`, `radius: number` | `number` | Number of teammates (**including me**) strictly closer than `radius` meters to `pos` |
| `count_opponents_around` | `pos: player \| position`, `radius: number` | `number` | Number of opponents strictly closer than `radius` meters to `pos` |
| `position_ahead` | `pos: player \| position`, `dist: number` | `position` | Position shifted `dist` meters toward the opponent goal line, clamped to the pitch |
| `position_behind` | `pos: player \| position`, `dist: number` | `position` | Position shifted `dist` meters toward the own goal line, clamped to the pitch |
| `position_left` | `pos: player \| position`, `dist: number` | `position` | Position shifted `dist` meters toward the left touchline, clamped to the pitch |
| `position_right` | `pos: player \| position`, `dist: number` | `position` | Position shifted `dist` meters toward the right touchline, clamped to the pitch |
| `is_among_closest_to_ball` | `count: number` | `boolean` | `true` if fewer than `count` teammates are strictly closer to the ball than me (e.g., `count = 1` means I am the closest; `count = 3` means top 3 closest) |

### 4.3 `decision:` Actions

Invoked as `decision: <action> [arg] [because <string_expr>]`.

#### Zero-Argument Actions

| Action | Behavior |
|---|---|
| `stop` | Stop in place |
| `chase_ball` | Run to intercept the ball, leading a moving ball based on its velocity (and friction when free) clamped inside the pitch |
| `shoot_to_goal` | Shoot at the opponent's goal at the player's maximum kick speed; the engine samples an aim point inside the goal mouth before applying `shot_accuracy` spread |
| `default_set_piece_kick` | Pass to the nearest teammate (excluding me); leads one average player speed forward on `kick off` and `goal kick`, otherwise uses `pass_to` |
| `default_goalkeeper_cover_position` | Stay on the goal line at the `defence` position's Z, tracking the ball's X clamped to the goal posts (falls back to `stop("no_defence_position")` if `defence` is missing) |
| `default_goalkeeper_with_ball` | Pass to the nearest teammate at least `15` m away (leads forward on `kick off` and `goal kick`, otherwise uses `pass_to`); if none, `shoot_to_goal` |

#### One-Argument Actions

| Action | Argument Type | Behavior |
|---|---|---|
| `run_to` | `position \| area` | Run to a `position` (clamped to the pitch), a grid `region`, or the center of a named zone (`area`) |
| `kick_to` | `position \| area` | Kick at pass reference speed (`17` m/s) toward a `position` (clamped `1` m inside the pitch), or the center of a grid `region` / named zone (`area`) |
| `pass_to` | `player` (teammate) | Pass at `17` m/s leading the teammate by their current velocity (friction-aware flight time, capped at `1.5` s, clamped `1` m inside the pitch) |

**Notes on passing and kicking:**
- `pass_to` requires a **teammate**; passing an `opponent` raises a runtime error. Targeting the current player's own squad number is not blocked at compile time and kicks the ball to their own position.
- `kick_to`, `pass_to`, and `shoot_to_goal` require ball possession; executing them when the player does not own the ball is not a compile error, but the engine ignores the action.
- Directional passes are composed from `kick_to` and a directional position offset, e.g. `decision: kick_to position_ahead(pos = teammate 2, dist = 5)`. `position_*` clamps to the pitch and `kick_to` clamps the final target `1` m inside the touchlines and goal lines.

### 4.4 `order by` Sort Keys

Used in `for p in <player_list> order by <key> [asc | desc] do ... end for`:

| Sort Key | Metric |
|---|---|
| `distance_to_me` | Distance from `my_position` to `p` |
| `distance_to_ball` | Distance from `ball_position` to `p` |
| `distance_to_opponent_goal` | Distance from opponent goal center to `p` |
| `distance_to_own_goal` | Distance from own goal center to `p` |

- Default direction is `asc` (smallest distance first); specify `desc` for largest distance first.
- Sorting is **stable**: players with equal distance preserve their previous order.
