## MODIFIED Requirements

### Requirement: Engine Preamble Layer Boundaries (Layers 1 and 2)

Engine-owned Lua preambles in `ynwa-scripts/preambles/` SHALL separate state access from tactical helpers: Layer 1 `core.lua` MUST contain only read-only wrappers over `context` and team-indexed `GAME_DATA.zones` (`_a`/`_b`) with zero game logic or decision construction; Layer 2 `stdlib.lua` MUST build utilities, predicates, decision constructors, and `make_decision()` over `core.lua` without reading `context` or raw `GAME_DATA.zones.*_a/b` directly (team-invariant `GAME_DATA.field` and `GAME_DATA.physics` are allowed). `stdlib.lua` MUST be wrapped in a single `do ... end` block whose top section holds internal `local` helpers and constants, separated by a dedicated comment from the public API section, so internal helpers are not visible to team preambles concatenated into the same Lua chunk.

#### Scenario: Layer 1 `core.lua` function catalog
- **WHEN** Layer 2–4 scripts query game state via `core.lua`
- **THEN** `core.lua` provides `ball_owner()`, `my_position()`, `my_velocity()`, `my_regions()`, `ball_position()`, `ball_velocity()`, `get_teammates()` (includes me), `get_opponents()`, `my_index()`, `my_team_name()`, `get_ball_owner_team()`, `is_setup_stage()`, `is_restart_stage()`, `restart_team()`, `stage_reason()`, `get_opponent_goal()` (`goal_b` for `"A"`, `goal_a` for `"B"`), `get_own_goal()` (`goal_a` for `"A"`, `goal_b` for `"B"`), and `get_opponent_penalty_area()` (`penalty_area_b` for `"A"`, `penalty_area_a` for `"B"`)
- **AND** only `my_position()`, `ball_position()`, `my_team_name()`, and `get_ball_owner_team()` belong to the user-facing API; the other Layer 1 functions (including `my_velocity()`, `ball_velocity()`, `is_setup_stage()`, `is_restart_stage()`, `restart_team()`, and `stage_reason()`) are marked internal by comment

#### Scenario: Layer 2 `stdlib.lua` utilities, actions, and `make_decision()` dispatch
- **WHEN** Layer 3–4 scripts call `stdlib.lua` public functions
- **THEN** `stdlib.lua` provides:
  - queries: `distance(p1, p2)` (2D XZ, ignoring `y`), `teammate_position(number)`, `opponent_position(number)`, `teammate_numbers()` (squad numbers of all teammates excluding me), `opponent_numbers()` (squad numbers of all opponents), `count_teammates_around(pos, radius)`, `count_opponents_around(pos, radius)`, `position_ahead(pos, distance)`, `position_behind(pos, distance)`, `position_left(pos, distance)`, `position_right(pos, distance)`
  - predicates: `is_in_region(from, to)`, `ball_is_in_region(from, to)`, `is_in_opponent_penalty_area()`, `is_corner()`, `is_throw_in()`, `is_goal_kick()`, `is_kick_off()`, `is_in_left_half(pos)`, `is_in_right_half(pos)`, `is_teammate_free(number)`, `is_opponent_free(number)`, `is_teammate_ahead(number)`, `is_teammate_behind(number)`, `is_teammate_left(number)`, `is_teammate_right(number)`, `is_opponent_ahead(number)`, `is_opponent_behind(number)`, `is_opponent_left(number)`, `is_opponent_right(number)`, `is_ball_ahead()`, `is_ball_behind()`, `is_among_closest_to_ball(count)`
  - actions: `stop(reason?)`, `chase_ball(reason?)`, `run_to_position(pos, reason?)`, `run_to_region(from, to, reason?)`, `run_to_start_position(reason?)`, `run_to_attack_position(reason?)`, `run_to_defence_position(reason?)`, `run_to_opponent_penalty_area(reason?)`, `kick_to_region(from, to, reason?)`, `pass_to(number, reason?)`, `pass_ahead_to(number, reason?)`, `pass_behind_to(number, reason?)`, `pass_left_to(number, reason?)`, `pass_right_to(number, reason?)`, `kick_to_opponent_goal(reason?)`, `default_set_piece_kick(reason?)`, `default_goalkeeper_cover_position(reason?)`, and `default_goalkeeper_with_ball(reason?)`
- **AND** `parse_col`, `parse_notation`, `is_in_region_obj`, `run_to_region_obj`, `kick_to_position`, `get_teammate_by_number`, `am_i_ball_owner`, `clamp_to_field`, `teammate_velocity`, and `opponent_velocity` are internal `local` helpers that evaluate to `nil` in the team preamble scope
- **AND** `ball_owner_number`, `pass_to_teammate`, `pass_to_players_by_numbers`, and `kick_to_cell` do not exist
- **AND** in `Play`, `make_decision()` classifies state in priority order `"i_have_ball"` -> `"ball_is_free"` -> `"team_has_ball"` -> `"opponent_has_ball"`, and invokes the corresponding global handler function directly

#### Scenario: Missing handler raises an error
- **WHEN** `make_decision()` dispatches any of the 7 states and the corresponding global handler function is not defined (not a function)
- **THEN** `make_decision()` raises a descriptive Lua `error(...)` naming the missing handler

#### Scenario: Handler returning `nil` falls back to `stop("no decision")`
- **WHEN** `make_decision()` invokes the global handler function for the current state and the handler completes without returning a decision (`nil`)
- **THEN** `make_decision()` returns `stop("no decision")`

#### Scenario: Lead-targeted `chase_ball`
- **WHEN** a script calls `chase_ball(reason?)` while the ball is moving (`ball_speed > 0`)
- **THEN** `stdlib.lua` computes a linear lead point `ball_pos + ball_vel * t_est` using `t_est = min(distance(my_pos, ball_pos) / AVG_PLAYER_SPEED, 0.5 * ball_speed / BALL_FRICTION, MAX_LEAD_TIME)` when the ball is free (`ball_owner() == nil`), or `t_est = min(distance(my_pos, ball_pos) / AVG_PLAYER_SPEED, MAX_LEAD_TIME)` when the ball is possessed (`ball_owner() ~= nil`), clamps the target point inside `[0, field.width] x [0, field.length]`, and returns `{action = "run", target_type = "point", target = {x, z, y = 0}, reason = compose_reason(reason, "chase_ball")}`
- **AND** when the ball is stationary (`ball_speed == 0`), the target point equals `ball_position()`

#### Scenario: Lead-targeted `pass_to`
- **WHEN** a script calls `pass_to(number, reason?)`
- **THEN** `stdlib.lua` computes a linear lead point `teammate_pos + teammate_vel * t_est` using `t_est = min(distance(my_pos, teammate_pos) / PASS_ESTIMATE_SPEED(distance), MAX_LEAD_TIME)`, clamps the target point inside `[0, field.width] x [0, field.length]` (with field margin), and returns a kick decision aimed at that target with `speed = PASS_SPEED` and `reason = compose_reason(reason, "pass_to_#" .. number)`
- **AND** when `number` does not exist on the caller's team, `pass_to` raises a descriptive Lua `error(...)`

#### Scenario: Directional lead-targeted pass actions
- **WHEN** a script calls `pass_ahead_to(number, reason?)`, `pass_behind_to(number, reason?)`, `pass_left_to(number, reason?)`, or `pass_right_to(number, reason?)`
- **THEN** `stdlib.lua` computes an explicit directional lead point `teammate_pos + dir * AVG_PLAYER_SPEED * t_est` in Team Orientation — ignoring `teammate_vel` — clamps inside `[PASS_FIELD_MARGIN, field.width - PASS_FIELD_MARGIN] x [PASS_FIELD_MARGIN, field.length - PASS_FIELD_MARGIN]`, and returns a kick decision with `speed = PASS_SPEED` and `reason = compose_reason(reason, "pass_<dir>_to_#" .. number)`
- **AND** when `number` does not exist on the caller's team, the function raises a descriptive Lua `error(...)`

#### Scenario: Team B symmetry for directional lead passes
- **WHEN** an identical script calls `pass_ahead_to(2)` (or `behind` / `left` / `right`) for a `Team::A` player and a `Team::B` player with symmetric positions
- **THEN** in Display Orientation `Team::A`'s target is offset by `(+Z, -Z, -X, +X)` respectively from teammate `2`, while `Team::B`'s target is offset by the exact 180-degree opposite `(-Z, +Z, +X, -X)` respectively

#### Scenario: Counting players around a position
- **WHEN** a script calls `count_teammates_around(pos, radius)` or `count_opponents_around(pos, radius)`
- **THEN** the result is the number of players of that team (for teammates, including me) whose `distance` to `pos` is strictly less than `radius`

#### Scenario: Pressing among the closest teammates via `is_among_closest_to_ball`
- **WHEN** a script calls `is_among_closest_to_ball(count)`
- **THEN** it returns `true` exactly when fewer than `count` teammates are strictly closer to `ball_position()` than `my_position()` (i.e. `count_teammates_around(ball_position(), distance(my_position(), ball_position())) < count`)

#### Scenario: Free player predicates
- **WHEN** a script calls `is_teammate_free(number)` or `is_opponent_free(number)`
- **THEN** the result is `true` exactly when no player of the other team is strictly within 5 m of that player

#### Scenario: Directional predicates in team orientation
- **WHEN** a script calls `is_teammate_ahead/behind/left/right(number)` or `is_opponent_ahead/behind/left/right(number)`
- **THEN** with tolerance 0.5 m, "ahead" is `target.z > my.z + 0.5`, "behind" is `target.z < my.z - 0.5`, "left" is `target.x < my.x - 0.5`, and "right" is `target.x > my.x + 0.5`

#### Scenario: Ball directional predicates without tolerance
- **WHEN** a script calls `is_ball_ahead()` or `is_ball_behind()`
- **THEN** with no tolerance, `is_ball_ahead()` is `true` exactly when `ball_position().z > my_position().z`, and `is_ball_behind()` is `true` exactly when `ball_position().z < my_position().z`
- **AND** at exact equality both return `false`, and there are no `is_ball_left`/`is_ball_right` predicates

#### Scenario: Unknown player number error handling
- **WHEN** a script calls `teammate_position(number)`, `opponent_position(number)`, or any `is_teammate_*` / `is_opponent_*` predicate with a squad number that does not exist on that team
- **THEN** `stdlib.lua` raises a descriptive Lua `error(...)` instead of returning `nil` or falling back to a default kick

#### Scenario: Run to an opaque position with field clamping and reason composition
- **WHEN** a script calls `run_to_position(pos, reason?)`
- **THEN** `stdlib.lua` clamps `pos` to `[0, field.width] x [0, field.length]` (margin `0.0`) and returns `{action = "run", target_type = "point", target = {x = clamped.x, z = clamped.z, y = 0}, reason = compose_reason(reason, string.format("run_to_position(%.1f,%.1f)", clamped.x, clamped.z))}`

#### Scenario: Directional position offsets in team orientation with field clamping
- **WHEN** a script calls `position_ahead(pos, dist)`, `position_behind(pos, dist)`, `position_left(pos, dist)`, or `position_right(pos, dist)`
- **THEN** `stdlib.lua` computes the shifted position in Team Orientation, clamps it to `[0, field.width] x [0, field.length]` (margin `0.0`), and returns an opaque position `{x, y = 0, z}`

#### Scenario: Team B symmetry for directional position offsets and `run_to_position`
- **WHEN** an identical script runs `run_to_position(position_ahead(ball_position(), 5))` (or `behind` / `left` / `right`) for a `Team::A` player and a `Team::B` player
- **THEN** in Display Orientation `Team::A`'s target is offset by `(+Z, -Z, -X, +X)` respectively from the ball, while `Team::B`'s target is offset by the exact 180-degree opposite `(-Z, +Z, +X, -X)` respectively

#### Scenario: Setup stage direct dispatch
- **WHEN** `make_decision()` runs while `is_setup_stage()` is `true`
- **THEN** it classifies state as `"team_has_set_piece"` when `restart_team() == my_team_name()` and `"opponent_has_set_piece"` otherwise
- **AND** it invokes the corresponding global handler function directly, raising a Lua `error(...)` if the handler is not defined

#### Scenario: Restart stage direct dispatch to `i_have_set_piece`
- **WHEN** `make_decision()` runs while `is_restart_stage()` is `true`
- **THEN** it invokes the global `i_have_set_piece()` handler directly, raising a Lua `error(...)` if `i_have_set_piece` is not defined
- **AND** `default_set_piece_kick(reason?)` passes to the nearest teammate (excluding me) via `pass_ahead_to(nearest_number, reason)` when `is_kick_off() or is_goal_kick()` is `true`, and via `pass_to(nearest_number, reason)` otherwise

#### Scenario: Goalkeeper set-piece goal kick leads forward
- **WHEN** a script calls `default_goalkeeper_with_ball(reason?)` and an eligible teammate at least 15 m away exists
- **THEN** it passes via `pass_ahead_to(best_number, reason)` when `is_kick_off() or is_goal_kick()` is `true`, and via `pass_to(best_number, reason)` otherwise

#### Scenario: Set-piece predicates reflect `stage_reason`
- **WHEN** a script calls `is_corner()`, `is_throw_in()`, `is_goal_kick()`, or `is_kick_off()`
- **THEN** each returns `true` exactly when `stage_reason()` equals its reason (`"corner"`, `"throw in"`, `"goal kick"`, `"kick off"`) in `Setup(...)` or `Restart(...)`, and `false` otherwise

#### Scenario: Half-pitch side predicates in team orientation
- **WHEN** a script calls `is_in_left_half(pos)` or `is_in_right_half(pos)`
- **THEN** `is_in_left_half(pos)` returns `true` exactly when `pos.x < field.width / 2` and `is_in_right_half(pos)` returns `true` exactly when `pos.x > field.width / 2`

#### Scenario: Corner side via ball position is symmetric for both teams
- **WHEN** a corner is being played and the script evaluates `is_corner()` together with `is_in_left_half(ball_position())` or `is_in_right_half(ball_position())`
- **THEN** a `Team::A` taker sees the `x = 0` corner as left and the `x = field.width` corner as right, while a `Team::B` taker sees the opposite

#### Scenario: Kick to a tactical grid region at pass reference speed
- **WHEN** a script calls `kick_to_region(from, to, reason?)`
- **THEN** `stdlib.lua` computes the metric center of grid region `from:to` in Team Orientation using `GAME_DATA.field` square-cell geometry and returns a kick targeting that center at `PASS_SPEED = 17.0` m/s with reason `compose_reason(reason, "kick_to_region:" .. from .. "-" .. to)`

#### Scenario: Team B symmetry for `kick_to_region`
- **WHEN** an identical script calls `kick_to_region("L36", "O39")` for a `Team::A` player and a `Team::B` player
- **THEN** in Display Orientation `Team::B`'s kick target is the exact 180-degree point reflection of `Team::A`'s kick target around `(W/2, L/2)`

