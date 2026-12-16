## MODIFIED Requirements

### Requirement: Per-Decision `context` JSON Schema and Semantics

Per-tick `context` SHALL be constructed in the caller's team orientation with `me`, `teammates` (ascending `index`, including `me`), `opponents`, `ball` (`owner_index = possessed_by`, `owner_team = ball_control_team(game)` as `"A" | "B" | "None"`), and `game` (`elapsed_time`, `stage` in `"play" | "setup" | "restart"`, `stage_reason`, `restart_team`). Positions, `me.tactical_positions`, and `velocity: {x, z}` vectors MUST be transformed into the caller's team orientation.

#### Scenario: Exact `context` fields, `display_notation`, and kick ownership retention
- **WHEN** a player kicks the ball toward a teammate inside the forward control sector so physical `possessed_by` becomes `None` while `ball_control_team(game)` remains with that player's team
- **THEN** `context` provides `me: {team, number, index, position: {x, y, z}, velocity: {x, z}, tactical_positions: {<key>: {x, y, z}}}` (each tactical position being the cell center transformed into the caller's team orientation, with no `me.regions` or `display_notation`), `teammates: [{index, number, position, velocity}, ...]` (including `me.index`), `opponents: [{index, number, position, velocity}, ...]`, `ball: {position: {x, y, z}, velocity: {x, z}, owner_index: null, owner_team: "<me.team>"}`, and `game: {elapsed_time, stage: "play", stage_reason: null, restart_team}`

#### Scenario: Loose free ball with no teammate in sector reports `owner_team = "None"`
- **WHEN** `ball_state.possessed_by` is `None` and `ball_control_team(game)` returns `None` (stopped ball or no `last_possessing_team` player inside the forward sector), even while `ball_state.last_possessing_team` remains `Some(team)` for out-of-bounds refereeing
- **THEN** `context.ball.owner_team` is `"None"` for players of both teams, causing `stdlib.lua`'s `make_decision()` to dispatch `"ball_is_free"`

#### Scenario: Team B velocity orientation flip
- **WHEN** `context` is constructed for a `Team::B` player while a player or the ball has display-orientation velocity `(vx, vz)`
- **THEN** the serialized `velocity` in `context` is `{x: -vx, z: -vz}` so positive `z` always points toward the opponent goal and positive `x` toward the right wing

### Requirement: Engine Preamble Layer Boundaries (Layers 1 and 2)

Engine-owned Lua preambles in `ynwa-scripts/preambles/` SHALL separate state access from tactical helpers: Layer 1 `core.lua` MUST contain only read-only wrappers over `context` and team-indexed `GAME_DATA.zones` (`_a`/`_b`) with zero game logic or decision construction; Layer 2 `stdlib.lua` MUST build utilities, predicates, decision constructors, and `make_decision()` over `core.lua` without reading `context` or raw `GAME_DATA.zones.*_a/b` directly (team-invariant `GAME_DATA.field` and `GAME_DATA.physics` are allowed). `stdlib.lua` MUST be wrapped in a single `do ... end` block whose top section holds internal `local` helpers and constants, separated by a dedicated comment from the public API section, so internal helpers are not visible to team preambles concatenated into the same Lua chunk.

#### Scenario: Layer 1 `core.lua` function catalog
- **WHEN** Layer 2–4 scripts query game state via `core.lua`
- **THEN** `core.lua` provides `ball_owner()`, `my_position()`, `my_velocity()`, `my_tactical_positions()`, `ball_position()`, `ball_velocity()`, `get_teammates()` (includes me), `get_opponents()`, `my_index()`, `my_team_name()`, `get_ball_owner_team()`, `is_setup_stage()`, `is_restart_stage()`, `restart_team()`, `stage_reason()`, `get_opponent_goal()` (`goal_b` for `"A"`, `goal_a` for `"B"`), `get_own_goal()` (`goal_a` for `"A"`, `goal_b` for `"B"`), `get_opponent_penalty_area()` (`penalty_area_b` for `"A"`, `penalty_area_a` for `"B"`), and `get_own_penalty_area()` (`penalty_area_a` for `"A"`, `penalty_area_b` for `"B"`)
- **AND** only `my_position()`, `ball_position()`, `my_team_name()`, and `get_ball_owner_team()` belong to the user-facing API; the other Layer 1 functions (including `my_tactical_positions()`, `my_velocity()`, `ball_velocity()`, `is_setup_stage()`, `is_restart_stage()`, `restart_team()`, `stage_reason()`, and `get_own_penalty_area()`) are marked internal by comment

#### Scenario: Layer 2 `stdlib.lua` utilities, actions, and `make_decision()` dispatch
- **WHEN** Layer 3–4 scripts call `stdlib.lua` public functions
- **THEN** `stdlib.lua` provides:
  - domain constructors and zone getters: `teammate(number)`, `opponent(number)`, `teammates(numbers?)`, `opponents(numbers?)`, `region(from, to)`, `opponent_penalty_area()`, `own_penalty_area()`, `left_half()`, `right_half()`, `own_half()`, `opponent_half()`
  - queries (`player | position` where applicable): `distance(a, b)` (2D XZ, ignoring `y`), `count_teammates_around(target, radius)`, `count_opponents_around(target, radius)`, `position_ahead(target, distance)`, `position_behind(target, distance)`, `position_left(target, distance)`, `position_right(target, distance)`
  - predicates: `is_in_area(subject, area)`, `is_free(player)`, `is_ahead(player)`, `is_behind(player)`, `is_left(player)`, `is_right(player)`, `is_ball_ahead()`, `is_ball_behind()`, `is_among_closest_to_ball(count)`, `is_corner()`, `is_throw_in()`, `is_goal_kick()`, `is_kick_off()`
  - equality helpers: `eq_number(a, b)`, `eq_position(a, b)`, `eq_player(a, b)`, `eq_player_list(a, b)`, `eq_area(a, b)`
  - actions: `stop(reason?)`, `chase_ball(reason?)`, `run_to(target, reason?)`, `kick_to(target, reason?)`, `run_to_start_position(reason?)`, `run_to_attack_position(reason?)`, `run_to_defence_position(reason?)`, `pass_to(player, reason?)`, `pass_ahead_to(player, reason?)`, `pass_behind_to(player, reason?)`, `pass_left_to(player, reason?)`, `pass_right_to(player, reason?)`, `kick_to_opponent_goal(reason?)`, `default_set_piece_kick(reason?)` (passes to the nearest teammate excluding me via `pass_ahead_to(nearest, reason)` when `is_kick_off() or is_goal_kick()`, and via `pass_to(nearest, reason)` otherwise), `default_goalkeeper_cover_position(reason?)` (runs to `defence.z` from `my_tactical_positions()["defence"]` and `x = clamp(ball.x, own_goal.min_x, own_goal.max_x)`, or falls back to `run_to_defence_position()` if `"defence"` is absent), and `default_goalkeeper_with_ball(reason?)` (passes to the nearest teammate at least 15 m away via `pass_ahead_to(teammate(best_number), reason)` when `is_kick_off() or is_goal_kick()`, via `pass_to(teammate(best_number), reason)` otherwise, or `kick_to_opponent_goal(reason)` if none)
- **AND** `EPSILON`, `parse_col`, `parse_notation`, `region_bounds`, `run_to_tactical_position`, `kick_to_position`, `get_teammate_by_number`, `get_opponent_by_number`, `player_position`, `to_position`, `make_order_by`, `goal_center`, `am_i_ball_owner`, `clamp_to_field`, `teammate_velocity`, and `opponent_velocity` are internal `local` constants/helpers that evaluate to `nil` in the team preamble scope
- **AND** `teammate_position`, `opponent_position`, `teammate_numbers`, `opponent_numbers`, `is_teammate_free`, `is_opponent_free`, `is_teammate_ahead`, `is_teammate_behind`, `is_teammate_left`, `is_teammate_right`, `is_opponent_ahead`, `is_opponent_behind`, `is_opponent_left`, `is_opponent_right`, `order_by_distance_asc`, `ball_owner_number`, `is_in_region`, `ball_is_in_region`, `is_in_opponent_penalty_area`, `is_in_left_half`, `is_in_right_half`, `run_to_position`, `run_to_region`, `run_to_opponent_penalty_area`, `kick_to_region`, `pass_to_teammate`, `pass_to_players_by_numbers`, and `kick_to_cell` do not exist
- **AND** in `Play`, `make_decision()` classifies state in priority order `"i_have_ball"` (the current player is the ball owner) -> `"ball_is_free"` (`get_ball_owner_team() == "None"`) -> `"team_has_ball"` (`get_ball_owner_team() == my_team_name()`) -> `"opponent_has_ball"`, and invokes the corresponding global handler function directly without `player_play` or `team_play` lookup

#### Scenario: Typed equality helpers (`eq_number`, `eq_position`, `eq_player`, `eq_player_list`, `eq_area`)
- **WHEN** a script calls `eq_number(a, b)`, `eq_position(a, b)`, `eq_player(a, b)`, `eq_player_list(a, b)`, or `eq_area(a, b)`
- **THEN** `eq_number` returns `true` iff `math.abs(a - b) <= EPSILON`; `eq_position` returns `true` iff both `x` and `z` differ by at most `EPSILON` (ignoring `y`); `eq_player` returns `true` iff `a.side == b.side and a.number == b.number`; `eq_player_list` returns `true` iff `#a == #b` and every index `i` satisfies `eq_player(a[i], b[i])`; and `eq_area` returns `true` iff both are grid regions with equal `from`/`to` or both are named zones whose `min_x`, `max_x`, `min_z`, `max_z` differ by at most `EPSILON`
- **AND** `eq_area` returns `false` when comparing a grid region against a named zone (in either argument order) even if their metric bounds coincide

#### Scenario: Missing handler raises an error
- **WHEN** `make_decision()` dispatches any of the 7 states (`"i_have_ball"`, `"ball_is_free"`, `"team_has_ball"`, `"opponent_has_ball"`, `"team_has_set_piece"`, `"opponent_has_set_piece"`, `"i_have_set_piece"`) and the corresponding global handler function is not defined (not a function)
- **THEN** `make_decision()` raises a descriptive Lua `error(...)` naming the missing handler instead of falling back to `team_play` or built-in defaults

#### Scenario: Handler returning `nil` falls back to `stop("no decision")`
- **WHEN** `make_decision()` invokes the global handler function for the current state and the handler completes without returning a decision (`nil`)
- **THEN** `make_decision()` returns `stop("no decision")`

#### Scenario: `teammates` list excludes the current player
- **WHEN** a player with squad number `9` calls `teammates()`, `teammates({9, 10, 11})`, `opponents()`, or `opponents({2, 1})`
- **THEN** `teammates()` returns all teammates except `9` in `get_teammates()` order (ascending index/number) as `player` values (`{side = "teammate", number = n}`), `teammates({9, 10, 11})` returns `{teammate(10), teammate(11)}` preserving input order while excluding `9`, `opponents()` returns all opponents in `get_opponents()` order, and `opponents({2, 1})` returns `{opponent(2), opponent(1)}` preserving input order

#### Scenario: Overloaded `player | position` queries and `is_in_area`
- **WHEN** a script passes a `player` (`teammate(n)` or `opponent(n)`) or a `position` to `distance`, `is_in_area`, `count_teammates_around`, `count_opponents_around`, or `position_{ahead,behind,left,right}`
- **THEN** `stdlib.lua` resolves any `player` argument to that player's current position in Team Orientation and computes the exact same result as passing that position directly

#### Scenario: Area membership via `is_in_area`
- **WHEN** a script calls `is_in_area(subject, area)` where `subject` is `player | position` and `area` is either `region(from, to)` or any of the 6 named zone getters (`opponent_penalty_area()`, `own_penalty_area()`, `left_half()`, `right_half()`, `own_half()`, `opponent_half()`)
- **THEN** it returns `true` exactly when `subject`'s position lies inside the area's metric bounds in Team Orientation using half-open interior bounds (`min_x <= pos.x < max_x` and `min_z <= pos.z < max_z`), with inclusive upper edge at the outer pitch boundary (`pos.x <= max_x` when `max_x >= field.width`, and `pos.z <= max_z` when `max_z >= field.length`)

#### Scenario: Half-pitch side predicates in team orientation
- **WHEN** a script evaluates `is_in_area(pos, left_half())` or `is_in_area(pos, right_half())`
- **THEN** `left_half()` covers `0 <= pos.x < field.width / 2` and `right_half()` covers `field.width / 2 <= pos.x <= field.width` (within `[0, field.length]` in `z`), while legacy `is_in_left_half` and `is_in_right_half` do not exist and evaluate to `nil`

#### Scenario: Corner side via ball position is symmetric for both teams
- **WHEN** a corner is being played and the script evaluates `is_corner()` together with `is_in_area(ball_position(), left_half())` or `is_in_area(ball_position(), right_half())`
- **THEN** a `Team::A` taker sees the `x = 0` corner as left and the `x = field.width` corner as right, while a `Team::B` taker sees the opposite (because `ball_position()` is in team orientation and outer pitch boundaries are inclusive)

#### Scenario: Team B symmetry for named zones and `is_in_area`
- **WHEN** a `Team::A` player and a `Team::B` player evaluate `is_in_area(ball_position(), left_half())`, `right_half()`, `own_half()`, `opponent_half()`, `own_penalty_area()`, or `opponent_penalty_area()`
- **THEN** `Team::A` and `Team::B` observe exact 180-degree opposite sides and halves in Display Orientation because all positions and zones are in Team Orientation

#### Scenario: Run to an opaque position with field clamping and reason composition
- **WHEN** a script calls `run_to(pos, reason?)` with a `position`
- **THEN** `stdlib.lua` clamps `pos` to `[0, field.width] x [0, field.length]` (margin `0.0`) and returns `{action = "run", target_type = "point", target = {x = clamped.x, z = clamped.z, y = 0}, reason = compose_reason(reason, string.format("run_to_position(%.1f,%.1f)", clamped.x, clamped.z))}`

#### Scenario: Unified `run_to` for `position`, grid `region`, and named zone
- **WHEN** a script calls `run_to(target, reason?)`
- **THEN** for a `position`, `stdlib.lua` clamps it to `[0, field.width] x [0, field.length]` (margin `0.0`) and returns `{action = "run", target_type = "point", target = {x = clamped.x, z = clamped.z, y = 0}, reason = compose_reason(reason, string.format("run_to_position(%.1f,%.1f)", clamped.x, clamped.z))}`
- **AND** for `region(from, to)`, it returns `{action = "run", target_type = "region", target = {from = from, to = to}, reason = compose_reason(reason, "run_to_region:" .. from .. "-" .. to)}`
- **AND** for a named zone (`{min_x, max_x, min_z, max_z}`), it returns `{action = "run", target_type = "point", target = {x = center_x, z = center_z, y = 0}, reason = compose_reason(reason, string.format("run_to_area(%.1f,%.1f)", center_x, center_z))}` targeting the zone's metric center

#### Scenario: Team B symmetry for directional position offsets and `run_to_position`
- **WHEN** an identical script runs `run_to(position_ahead(ball_position(), 5))` (or `behind` / `left` / `right`) for a `Team::A` player and a `Team::B` player
- **THEN** in Display Orientation `Team::A`'s target is offset by `(+Z, -Z, -X, +X)` respectively from the ball, while `Team::B`'s target is offset by the exact 180-degree opposite `(-Z, +Z, +X, -X)` respectively
- **AND** legacy `run_to_position` does not exist and evaluates to `nil`

#### Scenario: Kick to a tactical grid region at pass reference speed
- **WHEN** a script calls `kick_to(region(from, to), reason?)`
- **THEN** `stdlib.lua` computes the metric center of grid region `from:to` in Team Orientation using `GAME_DATA.field` square-cell geometry and returns a kick targeting that center at `PASS_SPEED = 17.0` m/s with reason `compose_reason(reason, "kick_to_region:" .. from .. "-" .. to)`

#### Scenario: Unified `kick_to` for `position`, grid `region`, and named zone
- **WHEN** a script calls `kick_to(target, reason?)`
- **THEN** for a `position`, `stdlib.lua` clamps it to `[0, field.width] x [0, field.length]` (margin `0.0`) and returns a kick aimed at that point at `PASS_SPEED = 17.0` m/s with reason `compose_reason(reason, string.format("kick_to_position(%.1f,%.1f)", clamped.x, clamped.z))`
- **AND** for `region(from, to)`, it computes the metric center of `from:to` in Team Orientation using `GAME_DATA.field` square-cell geometry and returns a kick aimed at that center at `PASS_SPEED = 17.0` m/s with reason `compose_reason(reason, "kick_to_region:" .. from .. "-" .. to)`
- **AND** for a named zone (`{min_x, max_x, min_z, max_z}`), it returns a kick aimed at the zone's metric center at `PASS_SPEED = 17.0` m/s with reason `compose_reason(reason, string.format("kick_to_area(%.1f,%.1f)", center_x, center_z))`

#### Scenario: Team B symmetry for `kick_to_region`
- **WHEN** an identical script calls `kick_to(region("L36", "O39"))` or `kick_to(opponent_penalty_area())` for a `Team::A` player and a `Team::B` player
- **THEN** in Display Orientation `Team::B`'s kick target is the exact 180-degree point reflection of `Team::A`'s kick target around `(W/2, L/2)`
- **AND** legacy `kick_to_region` does not exist and evaluates to `nil`

#### Scenario: Lead-targeted `chase_ball`
- **WHEN** a script calls `chase_ball(reason?)` while the ball is moving (`ball_speed > 0`)
- **THEN** `stdlib.lua` computes a linear lead point `ball_pos + ball_vel * t_est` using `t_est = min(distance(my_pos, ball_pos) / AVG_PLAYER_SPEED, 0.5 * ball_speed / BALL_FRICTION, MAX_LEAD_TIME)` when the ball is free (`ball_owner() == nil`), or `t_est = min(distance(my_pos, ball_pos) / AVG_PLAYER_SPEED, MAX_LEAD_TIME)` when the ball is possessed (`ball_owner() ~= nil`, omitting the friction stopping-time cap because a ball carrier runs at constant speed), clamps the target point inside `[0, field.width] x [0, field.length]`, and returns `{action = "run", target_type = "point", target = {x, z, y = 0}, reason = compose_reason(reason, "chase_ball")}` where `AVG_PLAYER_SPEED = GAME_DATA.physics.avg_player_speed`
- **AND** when the ball is stationary (`ball_speed == 0`, whether free or possessed by a stationary player), the target point equals `ball_position()`

#### Scenario: Lead-targeted `pass_to`
- **WHEN** a script calls `pass_to(teammate(n), reason?)`
- **THEN** `stdlib.lua` computes a linear lead point `teammate_pos + teammate_vel * t_est` using `t_est = min(distance(my_pos, teammate_pos) / PASS_ESTIMATE_SPEED(distance), MAX_LEAD_TIME)`, where `PASS_ESTIMATE_SPEED(d) = (PASS_SPEED + sqrt(max(PASS_SPEED² − 2·BALL_FRICTION·d, 0))) / 2` is a rough friction-aware average ball speed over `d` meters, clamps the target point inside `[0, field.width] x [0, field.length]` (with field margin), and returns a kick decision aimed at that target with `speed = PASS_SPEED` and `reason = compose_reason(reason, "pass_to_#" .. n)`
- **AND** when `player` is an opponent or `n` does not exist on the caller's team, `pass_to` raises a descriptive Lua `error(...)`

#### Scenario: Directional lead-targeted pass actions
- **WHEN** a script calls `pass_ahead_to(teammate(n), reason?)`, `pass_behind_to(teammate(n), reason?)`, `pass_left_to(teammate(n), reason?)`, or `pass_right_to(teammate(n), reason?)`
- **THEN** `stdlib.lua` computes an explicit directional lead point `teammate_pos + dir * AVG_PLAYER_SPEED * t_est` in Team Orientation — ignoring the teammate's current velocity `teammate_vel` — where `dir` is `(0, +1)` for `ahead`, `(0, -1)` for `behind`, `(-1, 0)` for `left`, and `(+1, 0)` for `right`, and `t_est = min(distance(my_pos, teammate_pos) / PASS_ESTIMATE_SPEED(distance), MAX_LEAD_TIME)`
- **AND** it clamps the target point inside `[PASS_FIELD_MARGIN, field.width - PASS_FIELD_MARGIN] x [PASS_FIELD_MARGIN, field.length - PASS_FIELD_MARGIN]` and returns a kick decision aimed at that target with `speed = PASS_SPEED` and `reason = compose_reason(reason, "pass_<dir>_to_#" .. n)`
- **AND** when `player` is an opponent or `n` does not exist on the caller's team, the function raises a descriptive Lua `error(...)`

#### Scenario: Team B symmetry for directional lead passes
- **WHEN** an identical script calls `pass_ahead_to(teammate(2))` (or `behind` / `left` / `right`) for a `Team::A` player and a `Team::B` player with symmetric positions
- **THEN** in Display Orientation `Team::A`'s target is offset by `(+Z, -Z, -X, +X)` respectively from teammate `2`, while `Team::B`'s target is offset by the exact 180-degree opposite `(-Z, +Z, +X, -X)` respectively

#### Scenario: Counting players around a position
- **WHEN** a script calls `count_teammates_around(target, radius)` or `count_opponents_around(target, radius)` where `target` is `player | position`
- **THEN** the result is the number of players of that team (for teammates, including me) whose `distance` to `target`'s position is strictly less than `radius`

#### Scenario: Loop-free pressing among the three closest teammates
- **WHEN** a script calls `is_among_closest_to_ball(count)` (e.g. `is_among_closest_to_ball(3)` or `is_among_closest_to_ball(1)`)
- **THEN** it returns `true` exactly when fewer than `count` teammates are strictly closer to `ball_position()` than `my_position()` (i.e. `count_teammates_around(ball_position(), distance(my_position(), ball_position())) < count`)

#### Scenario: Free player predicates
- **WHEN** a script calls `is_free(teammate(n))` or `is_free(opponent(n))`
- **THEN** `is_free(teammate(n))` returns `true` exactly when no opponent is strictly within 5 m of that teammate, and `is_free(opponent(n))` returns `true` exactly when no teammate (including me) is strictly within 5 m of that opponent
- **AND** legacy `is_teammate_free` and `is_opponent_free` do not exist and evaluate to `nil`

#### Scenario: Directional predicates in team orientation
- **WHEN** a script calls `is_ahead(player)`, `is_behind(player)`, `is_left(player)`, or `is_right(player)` for `teammate(n)` or `opponent(n)`
- **THEN** with tolerance 0.5 m, "ahead" is `target.z > my.z + 0.5` (closer to the opponent goal line), "behind" is `target.z < my.z - 0.5`, "left" is `target.x < my.x - 0.5`, and "right" is `target.x > my.x + 0.5`
- **AND** legacy `is_teammate_{ahead,behind,left,right}` and `is_opponent_{ahead,behind,left,right}` do not exist and evaluate to `nil`

#### Scenario: Ball directional predicates without tolerance
- **WHEN** a script calls `is_ball_ahead()` or `is_ball_behind()`
- **THEN** with no tolerance, `is_ball_ahead()` is `true` exactly when `ball_position().z > my_position().z` (the ball is strictly closer to the opponent goal line than me), and `is_ball_behind()` is `true` exactly when `ball_position().z < my_position().z` (the ball is strictly closer to the own goal line than me)
- **AND** at exact equality (`ball_position().z == my_position().z`) both return `false`, and there are no `is_ball_left`/`is_ball_right` predicates

#### Scenario: Ball owner number
- **WHEN** a team preamble or player script references `ball_owner_number`
- **THEN** `ball_owner_number` does not exist and evaluates to `nil`

#### Scenario: Kick to an opaque position
- **WHEN** a team preamble or player script references `kick_to_position`
- **THEN** `kick_to_position` is an internal `local` helper inside `stdlib.lua` and evaluates to `nil` in the team preamble scope

#### Scenario: Unknown player number error handling
- **WHEN** a script passes `teammate(n)` or `opponent(n)` with a squad number `n` that does not exist on that team to any query, predicate, or pass action
- **THEN** `stdlib.lua` raises a descriptive Lua `error(...)` when dereferencing the player instead of returning `nil` or falling back to a default kick

#### Scenario: Directional position offsets in team orientation with field clamping
- **WHEN** a script calls `position_ahead(target, dist)`, `position_behind(target, dist)`, `position_left(target, dist)`, or `position_right(target, dist)` where `target` is `player | position`
- **THEN** `stdlib.lua` computes the shifted position in Team Orientation (`ahead`: `z + dist`, `behind`: `z - dist`, `left`: `x - dist`, `right`: `x + dist`), clamps it to `[0, field.width] x [0, field.length]` (margin `0.0`), and returns an opaque position `{x, y = 0, z}` composable with `run_to`, `kick_to`, and `distance`

#### Scenario: Setup stage dispatch and built-in set-piece defaults
- **WHEN** `make_decision()` runs while `is_setup_stage()` is `true`
- **THEN** it classifies state as `"team_has_set_piece"` when `restart_team() == my_team_name()` and `"opponent_has_set_piece"` otherwise
- **AND** it invokes the corresponding global handler function (`team_has_set_piece` or `opponent_has_set_piece`) directly with no built-in set-piece fallback, raising a Lua `error(...)` if the handler is not defined

#### Scenario: Restart stage dispatches `i_have_set_piece` with nearest-teammate pass default
- **WHEN** `make_decision()` runs while `is_restart_stage()` is `true`
- **THEN** it invokes the global `i_have_set_piece()` handler directly with no implicit fallback, raising a Lua `error(...)` if `i_have_set_piece` is not defined
- **AND** `default_set_piece_kick(reason?)` remains available for explicit assignment and passes to the nearest teammate (excluding me) via `pass_ahead_to(nearest, reason)` when `is_kick_off() or is_goal_kick()` is `true`, and via `pass_to(nearest, reason)` otherwise (including `corner`, `throw in`, and `Play`)

#### Scenario: Goalkeeper set-piece goal kick leads forward
- **WHEN** a script calls `default_goalkeeper_with_ball(reason?)` and an eligible teammate at least 15 m away exists
- **THEN** it passes via `pass_ahead_to(teammate(best_number), reason)` when `is_kick_off() or is_goal_kick()` is `true`, and via `pass_to(teammate(best_number), reason)` otherwise (including `Play`, `corner`, and `throw in`)

#### Scenario: Set-piece predicates reflect `stage_reason`
- **WHEN** a script calls `is_corner()`, `is_throw_in()`, `is_goal_kick()`, or `is_kick_off()`
- **THEN** each returns `true` exactly when `stage_reason()` equals its reason (`"corner"`, `"throw in"`, `"goal kick"`, `"kick off"`) in `Setup(...)` or `Restart(...)`, and `false` for every other reason or for `Play` where `stage_reason()` is `nil`

### Requirement: TeamRepository Contract and Filesystem Team Layout

`ynwa-repository` SHALL provide `FsTeamStorage::new(base)` (strict 11×7 production mode) and `FsTeamStorage::new_partial(base)` (explicit partial-fixture mode for tests allowing `1..=11` players and defaulting omitted `<HandlerKind>.fs` files to `decision: stop`), plus `FsCompiledTeamRepository` compiling FootballScript teams via `ynwa-fs-compiler` into `TeamRecord`. `LuaFixtureTeamRepository` SHALL NOT exist; every repository path compiles FootballScript. Every `tactical.toml` MUST declare single-cell (`GridCell`) positions for mandatory `[play_positions]` (`basic`, `attack`, `defence`) and `[set_piece_positions]` (or `"on_ball"` on `own` keys), and `"kick off opp"` MUST NOT be aliased as `"start"`.

#### Scenario: Player TOML schemas, tactical squad numbers, and custom play regions
- **WHEN** `FsCompiledTeamRepository` loads a FootballScript team directory (in strict or partial-fixture mode)
- **THEN** `meta.toml` (when present) provides `display_name: String` (or `TeamRecord::display_name` defaults to `team_id`), `static.toml` provides non-empty `name: String` and `u32` rates (`reaction_rate`, `speed_rate`, `tackle_rate`, `shot_power`, `shot_accuracy` in `10..=100`), `tactical.toml` provides `number: u32`, `[play_positions]` with mandatory single-cell keys `basic`, `attack`, and `defence`, and `[set_piece_positions]` with single-cell keys (or `"on_ball"` on the 4 `own` keys), and `<HandlerKind>.fs` files compile into the player's Lua script
- **AND** `"kick off opp"` is stored only under `"kick off opp"` and is not registered under `"start"`

#### Scenario: Multi-cell range or missing `basic` play position in `tactical.toml` fails loading
- **WHEN** a team directory contains a `tactical.toml` with a multi-cell range (such as `"M1:N1"` or `"A1:B2"`) in `[play_positions]` or `[set_piece_positions]`, or omits `basic`, `attack`, or `defence` in `[play_positions]`
- **THEN** team loading / validation returns a descriptive `Err(...)` naming the player and invalid or missing key

#### Scenario: Missing player `script.lua` fails team loading
- **WHEN** strict `FsTeamStorage::new(base)` loads a player directory that omits any of the 7 required `<HandlerKind>.fs` files
- **THEN** `load_team` returns `Err(...)` naming the missing `.fs` file
- **AND** in explicit partial-fixture mode (`FsTeamStorage::new_partial(base)`), omitted `<HandlerKind>.fs` files default to `decision: stop` while `1..=11` players are permitted

#### Scenario: FsTeamStorage lists, loads, and saves FootballScript team directories
- **WHEN** a caller saves a 11×7 `FsTeamData` (including uncompilable FootballScript draft text) via `FsTeamStorage::save_team`, lists available teams via `list_teams`, and loads it back via `load_team`
- **THEN** `list_teams` returns every team's `id` and `display_name` sorted by `id`, `load_team` round-trips all attributes, single-cell positions (`basic`, `attack`, `defence`, and set-piece keys), `preamble.fs`, and 77 handler `.fs` files without running the compiler, and invalid static attributes (`name` empty or rate outside `10..=100`), invalid `team_id`, or missing required files return descriptive `Err(...)`

#### Scenario: FsCompiledTeamRepository loads and compiles a FootballScript team directory
- **WHEN** `FsCompiledTeamRepository::load_team(team_id)` loads a FootballScript team directory via `FsTeamStorage` containing `preamble.fs` and 11 players (`1..=11`, or `1..=11` in explicit partial-fixture mode) each with `static.toml`, `tactical.toml`, and `<HandlerKind>.fs` files
- **THEN** it compiles the team via `ynwa-fs-compiler` (`assemble_team` in strict mode, `assemble_partial_team` in partial-fixture mode) and returns `Ok(TeamRecord)` with ready-to-run Lua preamble and compiled player scripts; missing files, invalid player counts/numbers, or FootballScript compilation errors return `Err(...)` with descriptive diagnostics
