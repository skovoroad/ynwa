# Lua Scripts: Player Reference

Development-stage documentation: a scripting reference for those configuring
players and teams.

IMPORTANT: user-authored Lua scripts are an intermediate state. In the future a dedicated user language will be developed and transpiled to Lua. Therefore, at the development stage many capabilities of user Lua scripts (for example, direct calls to core.lua functions) are not restricted: they will not be available to the user in the real user programming language. Nevertheless, the separation of abstraction levels must be observed.

## 1. Field, Coordinates, and Grid

Briefly:

- Right-handed coordinate system: **X** — field width, **Z** — field length; the own goal is always "behind"
  (smaller Z), the opponent's goal "ahead" (larger Z).
- The script always sees the field **from its own team's side**; positions in files are written from its own
  perspective, and for Team B the engine mirrors them automatically. Therefore the same code works
  for both teams.
- Grid: columns along X in Excel notation (`A`…`Z`, then `AA`), rows along Z, 1-based numbering.
  A cell is `"M22"`, a region is `"A1:B2"`.

## 2. Player Attributes and Positions

**Static attributes** (`static.toml`):

| Field | Range |
|---|---|
| `name` | string |
| `reaction_rate` | 10–100 |
| `speed_rate` | 10–100 |
| `tackle_rate` | 10–100 |
| `shot_power` | 10–100 |
| `shot_accuracy` | 10–100 |

**Tactical data** (`tactical.toml`):

| Field | Meaning |
|---|---|
| `number` | tactical number (1…N) |
| `[play_positions]` | `attack`, `defence` — regular positions (cell/region notation) |
| `[set_piece_positions]` | 8 fixed set-piece keys (see below) |

**Set-piece positions** — the 8 mandatory `[set_piece_positions]` keys:

```
"kick off own", "kick off opp",
"goal kick own", "goal kick opp",
"corner own left", "corner own right",
"corner opp left", "corner opp right"
```

A key's value is a cell/region notation or the `"on_ball"` marker (this player is the set-piece
taker; allowed only in the four fixed `own` keys and exactly once per key). The
`"kick off opp"` key is additionally registered as the `start` region.

Floating set pieces such as throw-ins are not configured here: during `Setup` the engine asks
each player's script, which dispatches to the `team_has_set_piece` / `opponent_has_set_piece`
handlers (see section 5).

## 3. Available Functions

Only the functions listed in this section are part of the user-facing API. Everything else in
`core.lua` and `stdlib.lua` is internal to the engine preambles and must not be called from
team preambles or player scripts.

Squad numbers identify players for now; a dedicated DSL "player" type will replace them later.

### 3.1 State Access ([`core.lua`](../../ynwa-scripts/preambles/core.lua))

| Function | Returns |
|---|---|
| `my_position()` | table `{x, y, z}` — my position |
| `ball_position()` | table `{x, y, z}` — ball position |
| `my_team_name()` | `"A"` or `"B"` |
| `get_ball_owner_team()` | `"A"`, `"B"`, or `"None"` |

`get_ball_owner_team()` reports **tactical** ball control, not the refereeing
`last_possessing_team`:

- while a player possesses the ball — that player's team;
- while a free ball is stopped or nearly stopped (planar speed below 1 m/s) — `"None"`;
- while a free ball rolls — the last possessing team only if at least one of its players is
  strictly ahead of the ball inside the forward sector: half-angle `max_kick_deviation(50)`
  (≈27.2°) around the ball's planar velocity and radius `v² / (2 · 3.5) + 5` m (the rolling
  stopping distance plus 5 m); otherwise `"None"`.

So a loose or underhit pass with nobody ahead in that sector dispatches `ball_is_free` for both
teams even though the ball's refereeing `last_possessing_team` is unchanged.

### 3.2 Queries ([`stdlib.lua`](../../ynwa-scripts/preambles/stdlib.lua))

| Function | Parameters | Returns |
|---|---|---|
| `distance(p1, p2)` | two positions | horizontal distance (without Y) |
| `teammate_position(n)` | squad number | teammate position (opaque `{x, y, z}`) |
| `opponent_position(n)` | squad number | opponent position (opaque `{x, y, z}`) |
| `teammate_numbers()` | — | squad numbers of teammates, excluding me |
| `opponent_numbers()` | — | squad numbers of opponents |
| `ball_owner_number()` | — | squad number of the ball owner, or `nil` when nobody possesses it (including during an in-flight pass; `get_ball_owner_team()` then reports the passing team only while a teammate is ahead in the forward sector) |
| `count_teammates_around(pos, r)` | position, radius | number of teammates (including me) strictly closer than `r` |
| `count_opponents_around(pos, r)` | position, radius | number of opponents strictly closer than `r` |
| `position_ahead(pos, d)` | position, distance (m) | position shifted `d` meters toward the opponent goal line |
| `position_behind(pos, d)` | position, distance (m) | position shifted `d` meters toward the own goal line |
| `position_left(pos, d)` | position, distance (m) | position shifted `d` meters toward the left touchline |
| `position_right(pos, d)` | position, distance (m) | position shifted `d` meters toward the right touchline |

### 3.3 Condition Checks ([`stdlib.lua`](../../ynwa-scripts/preambles/stdlib.lua))

| Function | Parameters | Returns |
|---|---|---|
| `is_in_region(from, to)` | corner notations | `true` if I am inside the region `from:to` |
| `ball_is_in_region(from, to)` | corner notations | `true` if the ball is inside the region `from:to` |
| `is_in_opponent_penalty_area()` | — | `true` if I am in the opponent's penalty area |
| `is_corner()` | — | `true` if the set piece being played is a corner kick |
| `is_throw_in()` | — | `true` if the set piece being played is a throw-in |
| `is_goal_kick()` | — | `true` if the set piece being played is a goal kick |
| `is_kick_off()` | — | `true` if the set piece being played is a kick-off |
| `is_in_left_half(pos)` | position | `true` if `pos.x < field_width / 2` |
| `is_in_right_half(pos)` | position | `true` if `pos.x > field_width / 2` |
| `is_teammate_free(n)` / `is_opponent_free(n)` | squad number | `true` if no opponent / teammate is strictly within 5 m |
| `is_teammate_ahead(n)` / `is_teammate_behind(n)` | squad number | teammate is more than 0.5 m closer to the opponent goal / own goal along Z |
| `is_teammate_left(n)` / `is_teammate_right(n)` | squad number | teammate is more than 0.5 m to the left / right along X |
| `is_opponent_ahead/behind/left/right(n)` | squad number | the same checks for an opponent |
| `is_ball_ahead()` / `is_ball_behind()` | — | ball is strictly closer to the opponent goal / own goal along Z than me (no tolerance; false for both when level) |

### 3.4 Decision-Making Functions ([`stdlib.lua`](../../ynwa-scripts/preambles/stdlib.lua))

| Function | Parameters | Action |
|---|---|---|
| `stop(reason?)` | reason | stop in place |
| `chase_ball(reason?)` | reason | run after the ball, leading a moving ball |
| `run_to_position(pos, reason?)` | opaque position, reason | run to that position, clamped to the field |
| `run_to_region(from, to, reason?)` | corner notations, reason | run to the center of the region |
| `run_to_start_position(reason?)` | reason | run to the center of the `start` region |
| `run_to_attack_position(reason?)` | reason | run to the center of the `attack` region |
| `run_to_defence_position(reason?)` | reason | run to the center of the `defence` region |
| `run_to_opponent_penalty_area(reason?)` | reason | run to the center of the opponent's penalty area |
| `kick_to_position(pos, speed, reason?)` | opaque position, speed (m/s), reason | kick to that position |
| `kick_to_region(from, to, reason?)` | corner notations, reason | kick to the center of the region at the pass reference speed (17 m/s) |
| `pass_to(number, reason?)` | squad number, reason | lead a teammate by their current velocity and pass to them |
| `pass_ahead_to(number, reason?)` | squad number, reason | pass one average player speed ahead of the teammate's position |
| `pass_behind_to(number, reason?)` | squad number, reason | pass one average player speed behind the teammate's position |
| `pass_left_to(number, reason?)` | squad number, reason | pass one average player speed to the teammate's left |
| `pass_right_to(number, reason?)` | squad number, reason | pass one average player speed to the teammate's right |
| `kick_to_opponent_goal(reason?)` | reason | kick at the opponent's goal |
| `default_set_piece_kick(reason?)` | reason | pass to the nearest teammate excluding me; leads forward on `kick off` and `goal kick`, otherwise leads by velocity |
| `default_goalkeeper_cover_position(reason?)` | reason | take a position on the goal line: Z from the `defence` region, X follows the ball clamped by the goal width |
| `default_goalkeeper_with_ball(reason?)` | reason | pass to the nearest teammate at least 15 m away (leading forward on `kick off` and `goal kick`), otherwise kick at the opponent's goal |

All directional lead passes use the same friction-aware flight-time estimate and 17 m/s reference
speed as `pass_to`: the lead distance is `avg_player_speed * t_est`, capped at 1.5 s and clamped
inside the field. `pass_to` follows the teammate's observed velocity, while
the `pass_{ahead,behind,left,right}_to` variants always lead in their cardinal direction
(team orientation) and ignore the teammate's velocity, which is useful when a teammate is still
stationary — for example on a restart — but about to sprint. The default set-piece handlers use
`pass_ahead_to` for `kick off` and `goal kick` because teammates start deep and run forward when
`Play` begins; `corner`, `throw in`, and regular `Play` keep the velocity-based `pass_to`.

### 3.5 Iterators ([`stdlib.lua`](../../ynwa-scripts/preambles/stdlib.lua))

`for ... in` helpers over squad-number lists:

| Function | Parameters | Yields |
|---|---|---|
| `each(numbers)` | squad-number list | each number in list order |
| `order_by_distance_asc(numbers)` | teammate-number list | teammate numbers by ascending distance to me, stable on ties |

## 4. Team Preamble: Shared Helpers

[`preamble.lua`](../../teams/arsenal/preamble.lua) — team tactics. Defines shared helper
functions that the 7 player reaction handlers can reference. It must not define a `team_play`
table or role tables such as `goalkeeper_play`; those are replaced by the per-player handlers.

Helpers are ordinary global functions:

```lua
function press_or_defend()
    return am_i_top3_closest_to_ball() and chase_ball() or run_to_defence_position()
end
```

## 5. Player Script: The 7 Reaction Handlers

[`script.lua`](../../teams/arsenal/players/10/script.lua) — the required player script. It
defines all 7 reaction handlers as global functions (or point-free assignments to helpers).
There is no `player_play` table and no player-level preamble code: anything outside a handler
body must be a shared helper in `preamble.lua`.

| Handler | Meaning |
|---|---|
| `i_have_ball` | I have the ball |
| `ball_is_free` | the ball is neutral (`get_ball_owner_team() == "None"`) |
| `team_has_ball` | my team has the ball (not me) |
| `opponent_has_ball` | the opponent has the ball |
| `team_has_set_piece` | the game is in `Setup` and my team restarts play |
| `opponent_has_set_piece` | the game is in `Setup` and the opponent restarts play |
| `i_have_set_piece` | the game is in `Restart` and I take the set piece |

Brief example:

```lua
-- point-free assignment to preamble helpers
i_have_ball        = forward_with_ball
ball_is_free       = press_or_defend
team_has_ball      = press_or_attack
opponent_has_ball  = press_or_defend
team_has_set_piece = take_or_hold_attack
opponent_has_set_piece = run_to_defence_position
i_have_set_piece   = default_set_piece_kick
```

A handler may also be defined inline:

```lua
function i_have_ball()
    if is_in_opponent_penalty_area() then
        return kick_to_opponent_goal()
    end
    return run_to_opponent_penalty_area()
end
```

The `make_decision()` dispatcher is defined in stdlib and calls the global handler for the
current state directly. If a handler is missing, it raises a runtime error naming the missing
handler; if a handler returns `nil`, the player falls back to `stop("no decision")`.

## 6. Regions and Field Zones

Region and zone objects are internal to the engine preambles: team preambles and player
scripts never receive or inspect them directly. Use the public functions instead:

- tactical regions: `run_to_start_position()`, `run_to_attack_position()`,
  `run_to_defence_position()`, `run_to_region(from, to)`;
- the opponent penalty area: `is_in_opponent_penalty_area()`,
  `run_to_opponent_penalty_area()`;
- positions: `my_position()`, `ball_position()`, `teammate_position(n)`,
  `opponent_position(n)`. Their `{x, y, z}` tables are opaque; compare them only through
  the public predicates and `distance()`.

Region names such as `start`, `attack`, `defence`, and the set-piece keys come from
`tactical.toml` (see section 2) and back the tactical actions above.
