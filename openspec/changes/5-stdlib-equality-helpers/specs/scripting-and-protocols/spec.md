## MODIFIED Requirements

### Requirement: Engine Preamble Layer Boundaries (Layers 1 and 2)

Engine-owned Lua preambles in `ynwa-scripts/preambles/` SHALL separate state access from tactical helpers: Layer 1 `core.lua` MUST contain only read-only wrappers over `context` and team-indexed `GAME_DATA.zones` (`_a`/`_b`) with zero game logic or decision construction; Layer 2 `stdlib.lua` MUST build utilities, predicates, decision constructors, and `make_decision()` over `core.lua` without reading `context` or raw `GAME_DATA.zones.*_a/b` directly (team-invariant `GAME_DATA.field` and `GAME_DATA.physics` are allowed). `stdlib.lua` MUST be wrapped in a single `do ... end` block whose top section holds internal `local` helpers and constants, separated by a dedicated comment from the public API section, so internal helpers are not visible to team preambles concatenated into the same Lua chunk.

#### Scenario: Layer 1 `core.lua` function catalog
- **WHEN** Layer 2–4 scripts query game state via `core.lua`
- **THEN** `core.lua` provides `ball_owner()`, `my_position()`, `my_velocity()`, `my_regions()`, `ball_position()`, `ball_velocity()`, `get_teammates()` (includes me), `get_opponents()`, `my_index()`, `my_team_name()`, `get_ball_owner_team()`, `is_setup_stage()`, `is_restart_stage()`, `restart_team()`, `stage_reason()`, `get_opponent_goal()`, `get_own_goal()`, `get_opponent_penalty_area()`, and `get_own_penalty_area()`
- **AND** only `my_position()`, `ball_position()`, `my_team_name()`, and `get_ball_owner_team()` belong to the user-facing API; the other Layer 1 functions are marked internal by comment

#### Scenario: Layer 2 `stdlib.lua` utilities, actions, and `make_decision()` dispatch
- **WHEN** Layer 3–4 scripts call `stdlib.lua` public functions
- **THEN** `stdlib.lua` provides:
  - domain constructors and zone getters: `teammate(number)`, `opponent(number)`, `teammates(numbers?)`, `opponents(numbers?)`, `region(from, to)`, `opponent_penalty_area()`, `own_penalty_area()`, `left_half()`, `right_half()`, `own_half()`, `opponent_half()`
  - queries (`player | position` where applicable): `distance(a, b)`, `count_teammates_around(target, radius)`, `count_opponents_around(target, radius)`, `position_ahead(target, distance)`, `position_behind(target, distance)`, `position_left(target, distance)`, `position_right(target, distance)`
  - predicates: `is_in_area(subject, area)`, `is_free(player)`, `is_ahead(player)`, `is_behind(player)`, `is_left(player)`, `is_right(player)`, `is_ball_ahead()`, `is_ball_behind()`, `is_among_closest_to_ball(count)`, `is_corner()`, `is_throw_in()`, `is_goal_kick()`, `is_kick_off()`
  - equality helpers: `eq_number(a, b)`, `eq_position(a, b)`, `eq_player(a, b)`, `eq_player_list(a, b)`, `eq_area(a, b)`
  - actions: `stop(reason?)`, `chase_ball(reason?)`, `run_to(target, reason?)`, `kick_to(target, reason?)`, `run_to_start_position(reason?)`, `run_to_attack_position(reason?)`, `run_to_defence_position(reason?)`, `pass_to(player, reason?)`, `pass_ahead_to(player, reason?)`, `pass_behind_to(player, reason?)`, `pass_left_to(player, reason?)`, `pass_right_to(player, reason?)`, `kick_to_opponent_goal(reason?)`, `default_set_piece_kick(reason?)`, `default_goalkeeper_cover_position(reason?)`, and `default_goalkeeper_with_ball(reason?)`
- **AND** internal `local` helpers evaluate to `nil` in the team preamble scope
- **AND** `make_decision()` dispatches directly to the 7 global handler functions

#### Scenario: Typed equality helpers (`eq_number`, `eq_position`, `eq_player`, `eq_player_list`, `eq_area`)
- **WHEN** a script calls `eq_number(a, b)`, `eq_position(a, b)`, `eq_player(a, b)`, `eq_player_list(a, b)`, or `eq_area(a, b)`
- **THEN** `eq_number` returns `true` iff `math.abs(a - b) <= EPSILON`; `eq_position` returns `true` iff both `x` and `z` differ by at most `EPSILON`; `eq_player` returns `true` iff `a.side == b.side and a.number == b.number`; `eq_player_list` returns `true` iff `#a == #b` and every index `i` satisfies `eq_player(a[i], b[i])`; and `eq_area` returns `true` iff both are grid regions with equal `from`/`to` or both are named zones whose `min_x`, `max_x`, `min_z`, `max_z` differ by at most `EPSILON`
- **AND** `eq_area` returns `false` when comparing a grid region against a named zone even if their metric bounds coincide

#### Scenario: Missing handler raises an error
- **WHEN** `make_decision()` dispatches any of the 7 states and the corresponding global handler function is not defined
- **THEN** `make_decision()` raises a descriptive Lua `error(...)` naming the missing handler

#### Scenario: Handler returning `nil` falls back to `stop("no decision")`
- **WHEN** `make_decision()` invokes the global handler function for the current state and the handler completes without returning a decision (`nil`)
- **THEN** `make_decision()` returns `stop("no decision")`

#### Scenario: `teammates` list excludes the current player
- **WHEN** a player with squad number `9` calls `teammates()` or `teammates({9, 10, 11})`
- **THEN** `teammates()` returns all teammates except `9` in ascending squad-number order and `teammates({9, 10, 11})` returns `{teammate(10), teammate(11)}`

#### Scenario: Overloaded `player | position` queries and `is_in_area`
- **WHEN** a script passes a `player` or a `position` to `distance`, `is_in_area`, `count_teammates_around`, `count_opponents_around`, or `position_{ahead,behind,left,right}`
- **THEN** `stdlib.lua` resolves any `player` argument to that player's current position in Team Orientation

#### Scenario: Unified free and directional predicates on `player`
- **WHEN** a script calls `is_free(player)` or `is_{ahead,behind,left,right}(player)` for `teammate(n)` or `opponent(n)`
- **THEN** `is_free` checks the 5 m opponent/teammate clearance and directional predicates compare against `my_position()` with 0.5 m tolerance

#### Scenario: Lead-targeted `pass_to` and directional passes with `player`
- **WHEN** a script calls `pass_to(teammate(n), reason?)` or `pass_{ahead,behind,left,right}_to(teammate(n), reason?)`
- **THEN** `stdlib.lua` returns a lead-targeted kick at `PASS_SPEED = 17.0` m/s, and raises a Lua `error(...)` for an opponent or unknown teammate number

#### Scenario: Unified `run_to` and `kick_to`
- **WHEN** a script calls `run_to(target, reason?)` or `kick_to(target, reason?)` with `position`, `region(from, to)`, or a named zone
- **THEN** `run_to` returns the corresponding Run decision and `kick_to` returns a Kick decision at `PASS_SPEED = 17.0` m/s

