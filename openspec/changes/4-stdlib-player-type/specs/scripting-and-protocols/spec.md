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
  - actions: `stop(reason?)`, `chase_ball(reason?)`, `run_to(target, reason?)`, `kick_to(target, reason?)`, `run_to_start_position(reason?)`, `run_to_attack_position(reason?)`, `run_to_defence_position(reason?)`, `pass_to(player, reason?)`, `pass_ahead_to(player, reason?)`, `pass_behind_to(player, reason?)`, `pass_left_to(player, reason?)`, `pass_right_to(player, reason?)`, `kick_to_opponent_goal(reason?)`, `default_set_piece_kick(reason?)`, `default_goalkeeper_cover_position(reason?)`, and `default_goalkeeper_with_ball(reason?)`
- **AND** `parse_col`, `parse_notation`, `is_in_region_obj`, `run_to_region_obj`, `kick_to_position`, `get_teammate_by_number`, `get_opponent_by_number`, `player_position`, `to_position`, `am_i_ball_owner`, `clamp_to_field`, `teammate_velocity`, and `opponent_velocity` are internal `local` helpers that evaluate to `nil` in the team preamble scope
- **AND** `teammate_position`, `opponent_position`, `teammate_numbers`, `opponent_numbers`, `is_teammate_free`, `is_opponent_free`, `is_teammate_ahead`, `is_teammate_behind`, `is_teammate_left`, `is_teammate_right`, `is_opponent_ahead`, `is_opponent_behind`, `is_opponent_left`, `is_opponent_right`, `order_by_distance_asc`, `ball_owner_number`, `is_in_region`, `ball_is_in_region`, `is_in_opponent_penalty_area`, `is_in_left_half`, `is_in_right_half`, `run_to_position`, `run_to_region`, `run_to_opponent_penalty_area`, and `kick_to_region` do not exist
- **AND** `make_decision()` dispatches directly to the 7 global handler functions

#### Scenario: Missing handler raises an error
- **WHEN** `make_decision()` dispatches any of the 7 states and the corresponding global handler function is not defined
- **THEN** `make_decision()` raises a descriptive Lua `error(...)` naming the missing handler

#### Scenario: Handler returning `nil` falls back to `stop("no decision")`
- **WHEN** `make_decision()` invokes the global handler function for the current state and the handler completes without returning a decision (`nil`)
- **THEN** `make_decision()` returns `stop("no decision")`

#### Scenario: `teammates` list excludes the current player
- **WHEN** a player with squad number `9` calls `teammates()` or `teammates({9, 10, 11})`
- **THEN** `teammates()` returns all teammates except `9` in ascending squad-number order as `player` values (`{side = "teammate", number = n}`), and `teammates({9, 10, 11})` returns `{teammate(10), teammate(11)}` (automatically excluding `9`)

#### Scenario: Overloaded `player | position` queries and `is_in_area`
- **WHEN** a script passes a `player` (`teammate(n)` or `opponent(n)`) or a `position` to `distance`, `is_in_area`, `count_teammates_around`, `count_opponents_around`, or `position_{ahead,behind,left,right}`
- **THEN** `stdlib.lua` resolves any `player` argument to that player's current position in Team Orientation and computes the exact same result as passing that position directly

#### Scenario: Unified free and directional predicates on `player`
- **WHEN** a script calls `is_free(player)` or `is_{ahead,behind,left,right}(player)` for `teammate(n)` or `opponent(n)`
- **THEN** `is_free(teammate(n))` returns `true` iff no opponent is strictly within 5 m of that teammate; `is_free(opponent(n))` returns `true` iff no teammate (including me) is strictly within 5 m of that opponent
- **AND** `is_ahead`/`is_behind`/`is_left`/`is_right` compare the player's position against `my_position()` in Team Orientation with 0.5 m tolerance

#### Scenario: Lead-targeted `pass_to` and directional passes with `player`
- **WHEN** a script calls `pass_to(teammate(n), reason?)` or `pass_{ahead,behind,left,right}_to(teammate(n), reason?)`
- **THEN** `stdlib.lua` computes the velocity-lead or directional-lead target, clamps with `PASS_FIELD_MARGIN`, and returns a kick at `PASS_SPEED = 17.0` m/s with reason `compose_reason(reason, "pass[_<dir>]_to_#" .. n)`
- **AND** when `player` is an opponent or an unknown teammate number, `stdlib.lua` raises a descriptive Lua `error(...)`

#### Scenario: Unknown player number error handling
- **WHEN** a script passes `teammate(n)` or `opponent(n)` with a non-existent squad number `n` to any query, predicate, or pass action
- **THEN** `stdlib.lua` raises a descriptive Lua `error(...)`

#### Scenario: Area membership via `is_in_area`
- **WHEN** a script calls `is_in_area(subject, area)` where `subject` is `player | position` and `area` is `region(from, to)` or any of the 6 named zone getters
- **THEN** it returns `true` iff `subject`'s position lies inside the area's metric bounds in Team Orientation

#### Scenario: Unified `run_to` and `kick_to`
- **WHEN** a script calls `run_to(target, reason?)` or `kick_to(target, reason?)` with `position`, `region(from, to)`, or a named zone
- **THEN** `run_to` returns the corresponding Run decision and `kick_to` returns a Kick decision at `PASS_SPEED = 17.0` m/s

#### Scenario: Lead-targeted `chase_ball`
- **WHEN** a script calls `chase_ball(reason?)` while the ball is moving (`ball_speed > 0`)
- **THEN** `stdlib.lua` computes the linear lead point, clamps it to the field, and returns a Run decision with reason `compose_reason(reason, "chase_ball")`

#### Scenario: Pressing among the closest teammates via `is_among_closest_to_ball`
- **WHEN** a script calls `is_among_closest_to_ball(count)`
- **THEN** it returns `true` iff fewer than `count` teammates are strictly closer to `ball_position()` than `my_position()`

#### Scenario: Ball directional predicates without tolerance
- **WHEN** a script calls `is_ball_ahead()` or `is_ball_behind()`
- **THEN** `is_ball_ahead()` is `true` iff `ball_position().z > my_position().z` and `is_ball_behind()` is `true` iff `ball_position().z < my_position().z`

#### Scenario: Set-piece predicates reflect `stage_reason`
- **WHEN** a script calls `is_corner()`, `is_throw_in()`, `is_goal_kick()`, or `is_kick_off()`
- **THEN** each returns `true` iff `stage_reason()` matches its set-piece reason

#### Scenario: Goalkeeper set-piece goal kick leads forward
- **WHEN** a script calls `default_goalkeeper_with_ball(reason?)` and an eligible teammate at least 15 m away exists
- **THEN** it passes via `pass_ahead_to(teammate(best_number), reason)` when `is_kick_off() or is_goal_kick()` is `true`, and via `pass_to(teammate(best_number), reason)` otherwise

#### Scenario: Setup and Restart stage direct dispatch
- **WHEN** `make_decision()` runs in `Setup` or `Restart`
- **THEN** it invokes `team_has_set_piece`, `opponent_has_set_piece`, or `i_have_set_piece` directly

### Requirement: Bounded Loop Iterators in `stdlib.lua`

`stdlib.lua` SHALL expose `each(player_list)` and 8 stable sorting iterators `order_by_<key>_<dir>(player_list)` for keys `distance_to_me`, `distance_to_ball`, `distance_to_opponent_goal`, and `distance_to_own_goal` in both `asc` and `desc` directions so scripts express bounded loops over any `player_list` (teammates or opponents) without Lua iteration or sorting mechanics. All iterators yield one `player` value per step, preserve input order on equal keys, and terminate immediately when the list is empty.

#### Scenario: `each` yields `player` values in list order
- **WHEN** a script iterates `for p in each(teammates({10, 11}))`
- **THEN** the loop body runs twice, first with `teammate(10)` then with `teammate(11)`, and no numeric key is exposed

#### Scenario: `order_by_<key>_<dir>` sorts teammates and opponents stably
- **WHEN** a script iterates `for p in order_by_distance_to_me_asc(players)` (or `desc`, or `distance_to_ball`, `distance_to_opponent_goal`, `distance_to_own_goal`) over a `player_list` of teammates or opponents
- **THEN** the `player` values are yielded ordered by the requested distance metric (using goal center for goal distances) in the requested direction, and equal-distance entries preserve their input list order

#### Scenario: Empty `player_list` yields no iterations
- **WHEN** a script iterates over an empty list (`each({})` or `order_by_distance_to_me_asc({})`)
- **THEN** the loop body never executes

### Requirement: Team and Player Script Authoring Rules (Layers 3 and 4)

Team-owned scripts — Layer 3 `teams/<id>/preamble.lua` (shared reusable functions only, with no `team_play` or role dispatch tables) and Layer 4 `teams/<id>/players/<NN>/script.lua` (explicit definitions of all 7 standardized reaction handlers, with no `player_play` table and no player-level preamble code) — SHALL obey 6 rules: (1) call only functions of the user-facing API (the user-facing Layer 1 functions and the public `stdlib.lua` API) and never access `context` or `GAME_DATA` directly, (2) never override `make_decision()`, (3) never hand-craft `{action=...}` tables, (4) never call `get_teammates()` / `get_opponents()` or write nested loops, while non-nested loops over `teammates(...)` / `opponents(...)` using `each` or `order_by_<key>_<dir>` iterators are permitted, (5) never read raw coordinate fields (`.x`, `.y`, `.z`) of positions, and (6) prefer point-free handler assignment (`ball_is_free = chase_ball`).

#### Scenario: Explicit 7-handler player script referencing team preamble helpers
- **WHEN** `preamble.lua` defines shared helper functions without `team_play` and a player's `script.lua` explicitly assigns all 7 handlers
- **THEN** `make_decision()` invokes each assigned handler directly for its matching state

#### Scenario: DSL-aligned loop via `player_list` iterator helpers
- **WHEN** a team preamble iterates (without nesting) with `each(...)` or `order_by_<key>_<dir>(...)` over `teammates(...)` or `opponents(...)` and does not call `get_teammates()` or `get_opponents()`
- **THEN** the script complies with Rule (4) and remains compatible with FootballScript transpilation

