# Design

## Context

See `proposal.md`. This change follows `3-stdlib-area-type` and introduces `player` and `player_list` values into `stdlib.lua`, completing the domain-type migration of the stdlib API.

## Goals / Non-Goals

**Goals:**
- Represent `player` as `{side = "teammate" | "opponent", number = n}` and `player_list` as a plain Lua array of `player`.
- Exclude the current player automatically from `teammates()` and `teammates(numbers)`.
- Overload `distance`, `is_in_area`, `count_teammates_around`, `count_opponents_around`, and `position_{ahead,behind,left,right}` for `player | position`.
- Collapse side-split predicates into `is_free(player)` and `is_{ahead,behind,left,right}(player)`.
- Update `pass*_to` to take `player`, update `each`, and provide all 8 `order_by_<key>_<dir>` iterators.
- Migrate all 4 teams (`arsenal`, `bournemouth`, `coventry`, `derby`), `ynwa-script-tests`, and `ynwa-integration-testing/scenarios/**`.

**Non-Goals:**
- Graceful `stop(...)` fallback for invalid pass targets (deferred to `6-stdlib-inconsistent-decisions`).
- Equality helpers `eq_*` (handled in `5-stdlib-equality-helpers`).

## Decisions

### 1. Internal `player_position` and `to_position`
```lua
local function player_position(p)
    if p.side == "teammate" then
        local tm = get_teammate_by_number(p.number)
        if tm == nil then error("unknown teammate number: " .. tostring(p.number)) end
        return tm.position
    elseif p.side == "opponent" then
        local opp = get_opponent_by_number(p.number)
        if opp == nil then error("unknown opponent number: " .. tostring(p.number)) end
        return opp.position
    end
    error("invalid player side: " .. tostring(p.side))
end

local function to_position(v)
    if v.side ~= nil then return player_position(v) end
    return v
end
```
Every overloaded function calls `to_position(...)` once per argument. Because `position` (`{x, y, z}`) never has `.side`, dispatch is exact and zero-overhead. `teammate(n)` and `opponent(n)` are pure constructors returning `{side = "teammate" | "opponent", number = n}` without eager lookup; unknown squad numbers are validated lazily when dereferenced by `player_position(p)` (in queries, predicates, and `pass*_to`).

### 2. Automatic self-exclusion and ordering in `teammates(numbers?)` / `opponents(numbers?)`
To obtain the current player's squad number without reading `context` directly, an internal helper finds the entry in `get_teammates()` whose `tm.index == my_index()`.
- When `numbers` is omitted (`nil`), `teammates()` and `opponents()` iterate `get_teammates()` / `get_opponents()` in engine order (ascending player index/number), skipping the current player in `teammates()`.
- When an explicit `numbers` array is passed, `teammates(numbers)` and `opponents(numbers)` preserve the input array order, skipping the current player's squad number in `teammates(numbers)`.
This directly enables `derby`'s shared `forward_with_ball()` without any `my_number` argument.

### 3. Shared factory for the 8 `order_by_<key>_<dir>` iterators
A single internal `local function make_order_by(key_fn, descending)` builds stable sorting iterators (comparing `a.key < b.key` / `a.key > b.key` with tie-break `a.idx < b.idx`) and is used to define all 8 public functions:
- `order_by_distance_to_me_{asc,desc}` -> `distance(my_position(), p)`
- `order_by_distance_to_ball_{asc,desc}` -> `distance(ball_position(), p)`
- `order_by_distance_to_opponent_goal_{asc,desc}` -> `distance(goal_center(get_opponent_goal()), p)`
- `order_by_distance_to_own_goal_{asc,desc}` -> `distance(goal_center(get_own_goal()), p)`

`goal_center(g)` computes `{x = (g.min_x + g.max_x) / 2, z = (g.min_z + g.max_z) / 2}` in Team Orientation, so Team B symmetry holds automatically.

### 4. `pass*_to(player, reason?)`
Checks `player.side == "teammate"` (raising a descriptive Lua `error(...)` otherwise) and forwards `player.number` to `pass_to_with_velocity`. `default_goalkeeper_with_ball` and `default_set_piece_kick` are updated internally to pass `teammate(number)` and iterate `order_by_distance_to_me_asc(teammates())`.

## Risks / Trade-offs

- Largest stdlib touchpoint because all 4 teams use `is_teammate_*`, `pass_to`, and `order_by_distance_asc`; keeping `area` in change 3 and `eq_*` in change 5 bounds the diff to player-only concerns.

## Test strategy

- **Constructors & self-exclusion** (`ynwa-script-tests`):
  - `teammates()` excludes me and follows `get_teammates()` order; `teammates({11, 9, 10})` called by player `9` preserves input order and yields `{teammate(11), teammate(10)}`; `teammates({9})` and `teammates({})` yield `{}`; `opponents()` follows `get_opponents()` order; `opponents({2, 1})` preserves input order `{opponent(2), opponent(1)}`; `opponents({})` yields `{}`; `teammate(99)` / `opponent(99)` construct cleanly without eager error (traces to *`teammates` list excludes the current player*).
- **Overloaded `player | position`** (`ynwa-script-tests`):
  - Parameterized tests for `distance` across all 4 argument combinations `(pos, pos)`, `(player, pos)`, `(pos, player)`, `(player, player)` (including `(teammate, opponent)`), plus `is_in_area`, `count_teammates_around`, `count_opponents_around`, and `position_{ahead,behind,left,right}` with `teammate(n)`, `opponent(n)`, and `position`; invalid `side` / unknown number raises a descriptive error on dereference (traces to *Overloaded `player | position` queries and `is_in_area`*, *Unknown player number error handling*).
- **Unified predicates** (`ynwa-script-tests`):
  - `is_free` and `is_{ahead,behind,left,right}` for both `teammate(n)` and `opponent(n)` (including `is_free(opponent(n)) == false` when only `me` is within 5 m, boundary distance `5.0` m, and `0.5` m directional tolerance), plus unknown number error (traces to *Free player predicates*, *Directional predicates in team orientation*, *Unknown player number error handling*).
- **Pass actions with `player`** (`ynwa-script-tests`):
  - `pass_to` and `pass_{ahead,behind,left,right}_to` with `teammate(n)` (including Team B symmetry) and error on `opponent(n)` / unknown number across all 5 pass functions (traces to *Lead-targeted `pass_to`*, *Directional lead-targeted pass actions*, *Team B symmetry for directional lead passes*).
- **Iterators** (`ynwa-script-tests`):
  - Parameterized tests across all 8 `order_by_<key>_<dir>` iterators for teammates and opponents, tie-break stability, empty list, `each`, and `Team::A`/`Team::B` symmetry for `order_by_distance_to_opponent_goal_{asc,desc}` and `order_by_distance_to_own_goal_{asc,desc}` (traces to *Bounded Loop Iterators in `stdlib.lua`*).
- **Removed legacy functions & internal helpers** (`ynwa-script-tests`):
  - Assert all 15 removed player/iterator functions and the 4 new internal `local` helpers (`player_position`, `to_position`, `make_order_by`, `goal_center`) evaluate to `nil` in team preamble scope.
- **Built-in defaults & team migration** (`ynwa-script-tests` & workspace tests):
  - Existing tests for `default_goalkeeper_with_ball`, `default_set_piece_kick`, and all 4 migrated teams (`arsenal`, `bournemouth`, `coventry`, `derby` including `forward_with_ball()` without `my_number`) pass without regression.

