## MODIFIED Requirements

### Requirement: Engine Preamble Layer Boundaries (Layers 1 and 2)

Engine-owned Lua preambles in `ynwa-scripts/preambles/` SHALL separate state access from tactical helpers: Layer 1 `core.lua` MUST contain only read-only wrappers over `context` and team-indexed `GAME_DATA.zones` (`_a`/`_b`) with zero game logic or decision construction; Layer 2 `stdlib.lua` MUST build utilities, predicates, decision constructors, and `make_decision()` over `core.lua` without reading `context` or raw `GAME_DATA.zones.*_a/b` directly (team-invariant `GAME_DATA.field` and `GAME_DATA.physics` are allowed). `stdlib.lua` MUST be wrapped in a single `do ... end` block whose top section holds internal `local` helpers and constants, separated by a dedicated comment from the public API section, so internal helpers are not visible to team preambles concatenated into the same Lua chunk.

#### Scenario: Layer 1 `core.lua` function catalog
- **WHEN** Layer 2–4 scripts query game state via `core.lua`
- **THEN** `core.lua` provides `ball_owner()`, `my_position()`, `my_velocity()`, `my_regions()`, `ball_position()`, `ball_velocity()`, `get_teammates()` (includes me), `get_opponents()`, `my_index()`, `my_team_name()`, `get_ball_owner_team()`, `is_setup_stage()`, `is_restart_stage()`, `restart_team()`, `stage_reason()`, `get_opponent_goal()` (`goal_b` for `"A"`, `goal_a` for `"B"`), `get_own_goal()` (`goal_a` for `"A"`, `goal_b` for `"B"`), `get_opponent_penalty_area()` (`penalty_area_b` for `"A"`, `penalty_area_a` for `"B"`), and `get_own_penalty_area()` (`penalty_area_a` for `"A"`, `penalty_area_b` for `"B"`)
- **AND** only `my_position()`, `ball_position()`, `my_team_name()`, and `get_ball_owner_team()` belong to the user-facing API; the other Layer 1 functions (including `get_own_penalty_area()`) are marked internal by comment

#### Scenario: Layer 2 `stdlib.lua` utilities, actions, and `make_decision()` dispatch
- **WHEN** Layer 3–4 scripts call `stdlib.lua` public functions
- **THEN** `stdlib.lua` provides:
  - area constructors and zone getters: `region(from, to)`, `opponent_penalty_area()`, `own_penalty_area()`, `left_half()`, `right_half()`, `own_half()`, `opponent_half()`
  - queries: `distance(p1, p2)` (2D XZ, ignoring `y`), `teammate_position(number)`, `opponent_position(number)`, `teammate_numbers()`, `opponent_numbers()`, `count_teammates_around(pos, radius)`, `count_opponents_around(pos, radius)`, `position_ahead(pos, distance)`, `position_behind(pos, distance)`, `position_left(pos, distance)`, `position_right(pos, distance)`
  - predicates: `is_in_area(pos, area)`, `is_corner()`, `is_throw_in()`, `is_goal_kick()`, `is_kick_off()`, `is_teammate_free(number)`, `is_opponent_free(number)`, `is_teammate_ahead(number)`, `is_teammate_behind(number)`, `is_teammate_left(number)`, `is_teammate_right(number)`, `is_opponent_ahead(number)`, `is_opponent_behind(number)`, `is_opponent_left(number)`, `is_opponent_right(number)`, `is_ball_ahead()`, `is_ball_behind()`, `is_among_closest_to_ball(count)`
  - actions: `stop(reason?)`, `chase_ball(reason?)`, `run_to(target, reason?)`, `kick_to(target, reason?)`, `run_to_start_position(reason?)`, `run_to_attack_position(reason?)`, `run_to_defence_position(reason?)`, `pass_to(number, reason?)`, `pass_ahead_to(number, reason?)`, `pass_behind_to(number, reason?)`, `pass_left_to(number, reason?)`, `pass_right_to(number, reason?)`, `kick_to_opponent_goal(reason?)`, `default_set_piece_kick(reason?)`, `default_goalkeeper_cover_position(reason?)`, and `default_goalkeeper_with_ball(reason?)`
- **AND** `parse_col`, `parse_notation`, `is_in_region_obj`, `run_to_region_obj`, `kick_to_position`, `get_teammate_by_number`, `am_i_ball_owner`, `clamp_to_field`, `teammate_velocity`, and `opponent_velocity` are internal `local` helpers that evaluate to `nil` in the team preamble scope
- **AND** `ball_owner_number`, `is_in_region`, `ball_is_in_region`, `is_in_opponent_penalty_area`, `is_in_left_half`, `is_in_right_half`, `run_to_position`, `run_to_region`, `run_to_opponent_penalty_area`, `kick_to_region`, `pass_to_teammate`, `pass_to_players_by_numbers`, and `kick_to_cell` do not exist
- **AND** `make_decision()` dispatches directly to the 7 global handler functions

#### Scenario: Missing handler raises an error
- **WHEN** `make_decision()` dispatches any of the 7 states and the corresponding global handler function is not defined
- **THEN** `make_decision()` raises a descriptive Lua `error(...)` naming the missing handler

#### Scenario: Handler returning `nil` falls back to `stop("no decision")`
- **WHEN** `make_decision()` invokes the global handler function for the current state and the handler completes without returning a decision (`nil`)
- **THEN** `make_decision()` returns `stop("no decision")`

#### Scenario: Area membership via `is_in_area`
- **WHEN** a script calls `is_in_area(pos, area)` where `area` is either `region(from, to)` or any of the 6 named zone getters (`opponent_penalty_area()`, `own_penalty_area()`, `left_half()`, `right_half()`, `own_half()`, `opponent_half()`)
- **THEN** it returns `true` exactly when `pos` lies inside the area's metric bounds in Team Orientation (`min_x <= pos.x < max_x` and `min_z <= pos.z < max_z`, or inclusive upper edge at pitch boundary where applicable)

#### Scenario: Team B symmetry for named zones and `is_in_area`
- **WHEN** a `Team::A` player and a `Team::B` player evaluate `is_in_area(ball_position(), left_half())`, `right_half()`, `own_half()`, `opponent_half()`, `own_penalty_area()`, or `opponent_penalty_area()`
- **THEN** `Team::A` and `Team::B` observe exact 180-degree opposite sides and halves in Display Orientation because all positions and zones are in Team Orientation

#### Scenario: Unified `run_to` for `position`, grid `region`, and named zone
- **WHEN** a script calls `run_to(target, reason?)`
- **THEN** for a `position`, `stdlib.lua` clamps it to `[0, field.width] x [0, field.length]` and returns `{action = "run", target_type = "point", target = {x, z, y = 0}, reason = compose_reason(reason, string.format("run_to_position(%.1f,%.1f)", clamped.x, clamped.z))}`
- **AND** for `region(from, to)`, it returns `{action = "run", target_type = "region", target = {from = from, to = to}, reason = compose_reason(reason, "run_to_region:" .. from .. "-" .. to)}`
- **AND** for a named zone (`{min_x, max_x, min_z, max_z}`), it returns `{action = "run", target_type = "point", target = {x = center_x, z = center_z, y = 0}, reason = compose_reason(reason, ...)}` targeting the zone's metric center

#### Scenario: Unified `kick_to` for `position`, grid `region`, and named zone
- **WHEN** a script calls `kick_to(target, reason?)`
- **THEN** for a `position`, `stdlib.lua` clamps it to `[0, field.width] x [0, field.length]` and returns a kick aimed at that point at `PASS_SPEED = 17.0` m/s
- **AND** for `region(from, to)`, it computes the metric center of `from:to` in Team Orientation and returns a kick aimed at that center at `PASS_SPEED = 17.0` m/s with reason `compose_reason(reason, "kick_to_region:" .. from .. "-" .. to)`
- **AND** for a named zone (`{min_x, max_x, min_z, max_z}`), it returns a kick aimed at the zone's metric center at `PASS_SPEED = 17.0` m/s

#### Scenario: Team B symmetry for `kick_to` and `run_to`
- **WHEN** an identical script calls `kick_to(region("L36", "O39"))`, `kick_to(opponent_penalty_area())`, or `run_to(position_ahead(ball_position(), 5))` for a `Team::A` player and a `Team::B` player
- **THEN** in Display Orientation `Team::B`'s target is the exact 180-degree point reflection of `Team::A`'s target around `(W/2, L/2)`

#### Scenario: Lead-targeted `chase_ball`
- **WHEN** a script calls `chase_ball(reason?)` while the ball is moving (`ball_speed > 0`)
- **THEN** `stdlib.lua` computes the linear lead point, clamps it to `[0, field.width] x [0, field.length]`, and returns `{action = "run", target_type = "point", target = {x, z, y = 0}, reason = compose_reason(reason, "chase_ball")}`

#### Scenario: Lead-targeted `pass_to`
- **WHEN** a script calls `pass_to(number, reason?)`
- **THEN** `stdlib.lua` computes the velocity-lead target, clamps with `PASS_FIELD_MARGIN`, and returns a kick at `PASS_SPEED` with reason `compose_reason(reason, "pass_to_#" .. number)`

#### Scenario: Directional lead-targeted pass actions
- **WHEN** a script calls `pass_ahead_to(number, reason?)`, `pass_behind_to(number, reason?)`, `pass_left_to(number, reason?)`, or `pass_right_to(number, reason?)`
- **THEN** `stdlib.lua` computes the directional lead target in Team Orientation, clamps with `PASS_FIELD_MARGIN`, and returns a kick at `PASS_SPEED`

#### Scenario: Counting players around a position
- **WHEN** a script calls `count_teammates_around(pos, radius)` or `count_opponents_around(pos, radius)`
- **THEN** the result is the number of players of that team (for teammates, including me) whose `distance` to `pos` is strictly less than `radius`

#### Scenario: Pressing among the closest teammates via `is_among_closest_to_ball`
- **WHEN** a script calls `is_among_closest_to_ball(count)`
- **THEN** it returns `true` exactly when fewer than `count` teammates are strictly closer to `ball_position()` than `my_position()`

#### Scenario: Free player predicates
- **WHEN** a script calls `is_teammate_free(number)` or `is_opponent_free(number)`
- **THEN** the result is `true` exactly when no player of the other team is strictly within 5 m of that player

#### Scenario: Directional predicates in team orientation
- **WHEN** a script calls `is_teammate_ahead/behind/left/right(number)` or `is_opponent_ahead/behind/left/right(number)`
- **THEN** with tolerance 0.5 m, "ahead" is `target.z > my.z + 0.5`, "behind" is `target.z < my.z - 0.5`, "left" is `target.x < my.x - 0.5`, and "right" is `target.x > my.x + 0.5`

#### Scenario: Ball directional predicates without tolerance
- **WHEN** a script calls `is_ball_ahead()` or `is_ball_behind()`
- **THEN** with no tolerance, `is_ball_ahead()` is `true` iff `ball_position().z > my_position().z` and `is_ball_behind()` is `true` iff `ball_position().z < my_position().z`

#### Scenario: Unknown player number error handling
- **WHEN** a script calls `teammate_position(number)`, `opponent_position(number)`, or any `is_teammate_*` / `is_opponent_*` predicate with a squad number that does not exist on that team
- **THEN** `stdlib.lua` raises a descriptive Lua `error(...)`

#### Scenario: Directional position offsets in team orientation with field clamping
- **WHEN** a script calls `position_ahead(pos, dist)`, `position_behind(pos, dist)`, `position_left(pos, dist)`, or `position_right(pos, dist)`
- **THEN** `stdlib.lua` computes the shifted position in Team Orientation, clamps it to `[0, field.width] x [0, field.length]`, and returns `{x, y = 0, z}`

#### Scenario: Setup stage direct dispatch
- **WHEN** `make_decision()` runs while `is_setup_stage()` is `true`
- **THEN** it invokes `team_has_set_piece` or `opponent_has_set_piece` directly

#### Scenario: Restart stage direct dispatch to `i_have_set_piece`
- **WHEN** `make_decision()` runs while `is_restart_stage()` is `true`
- **THEN** it invokes `i_have_set_piece` directly

#### Scenario: Goalkeeper set-piece goal kick leads forward
- **WHEN** a script calls `default_goalkeeper_with_ball(reason?)` and an eligible teammate at least 15 m away exists
- **THEN** it passes via `pass_ahead_to(best_number, reason)` when `is_kick_off() or is_goal_kick()` is `true`, and via `pass_to(best_number, reason)` otherwise

#### Scenario: Set-piece predicates reflect `stage_reason`
- **WHEN** a script calls `is_corner()`, `is_throw_in()`, `is_goal_kick()`, or `is_kick_off()`
- **THEN** each returns `true` iff `stage_reason()` matches its set-piece reason

### Requirement: Reference kick speed selection in `stdlib.lua`

`stdlib.lua` SHALL select the reference kick speed for its public kick actions by intent: `pass_to`, `pass_ahead_to`, `pass_behind_to`, `pass_left_to`, `pass_right_to`, and `kick_to` SHALL strike with a constant `PASS_SPEED = 17.0` m/s, and `kick_to_opponent_goal` SHALL strike with `GAME_DATA.physics.max_kick_speed` (the engine's maximum shot speed, which the core resolves to the player's `shot_power` maximum). The actual speed is computed in the core (see `core-simulation`).

#### Scenario: Pass and `kick_to` strike at a constant reference speed
- **WHEN** a script calls `pass_to(number)`, any `pass_{ahead,behind,left,right}_to(number)`, or `kick_to(target)` regardless of the caller's `shot_power`
- **THEN** the returned kick decision carries `speed = 17.0` m/s

#### Scenario: Shot strikes at the engine maximum reference
- **WHEN** a script calls `kick_to_opponent_goal()` for any player
- **THEN** the returned kick decision targets the opponent goal center and carries `speed = GAME_DATA.physics.max_kick_speed`

