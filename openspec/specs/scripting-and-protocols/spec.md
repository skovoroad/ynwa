# Scripting and Protocols Specification

## Purpose

Defines the isolated sandboxed Lua decision engine (`ynwa-decisions`), `LuaExecutor` and error taxonomy, JSON wire contracts (`GAME_DATA`, `context`, and `LuaDecision`), the 4-layer Lua scripting architecture and authoring rules, `TeamRepository` (`ynwa-repository`), and the Lua script testing infrastructure (`ynwa-script-tests`).

User-authored Lua (`preamble.lua`, `script.lua`) is an intermediate representation for a future custom user-language transpiler; strict separation across engine preambles (`core.lua`, `stdlib.lua`) and team/player scripts preserves a clean compilation target even where the Lua VM does not enforce visibility boundaries. Authoritative function signatures and edge-case semantics for Layers 1–2 live inline in `ynwa-scripts/preambles/{core,stdlib}.lua`.

## Requirements

### Requirement: Per-Player Isolated Lua VM, Sandbox, and Timeout

`DecisionEngine` SHALL maintain one isolated `mlua::Lua` VM per player (`executors[player_index]`). Each VM MUST nil out unsafe host globals (`io`, `os`, `package`, `require`, `loadfile`, `dofile`, `load`, `debug`, `collectgarbage`, `_G`) while keeping pure standard libraries, and MUST enforce a `100` ms wall-clock timeout via an instruction hook every `10,000` VM instructions.

#### Scenario: Allowed standard libraries and infinite loop termination
- **WHEN** a player VM executes `make_decision()`
- **THEN** pure libraries (`math`, `string`, `table`, `ipairs`, `pairs`, `tonumber`, `tostring`, `type`, `select`, `unpack`, `error`, `assert`, `pcall`, `xpcall`, `next`) remain available, while `while true do end` aborts after `100` ms via the `10,000`-instruction hook (`DecisionEngineError::Timeout`) without affecting other player VMs

### Requirement: LuaExecutor Low-Level API and Error Taxonomy

`LuaExecutor` (`ynwa-decisions`) SHALL wrap a single sandboxed `mlua::Lua` VM exposing `new(preamble, timeout)`, `set_global`, and `execute` / `execute_with_args`, and `DecisionEngine` MUST map `ScriptError` variants into `DecisionEngineError` deterministically.

#### Scenario: `ScriptError` to `DecisionEngineError` mapping
- **WHEN** `LuaExecutor` or `DecisionEngine` reports a failure
- **THEN** `SyntaxError`, `FunctionNotFound`, `DeserializationError`, and `LuaDecision` schema failures map to `DecisionEngineError::ScriptError`; `RuntimeError`, `SerializationError`, and VM init failures map to `DecisionEngineError::RuntimeError`; `ScriptError::Timeout` maps to `DecisionEngineError::Timeout`; and invalid player indices or configs yield `InvalidPlayerIndex` or `InvalidConfig`

### Requirement: Lua VM Lifecycle and Stage Gating

At `DecisionEngine::new`, each VM SHALL bind `static_data` **once** to global `GAME_DATA` **before** executing `"{core_preamble}\n{stdlib_preamble}\n{team_preamble}"` **once**, so top-level preamble code can read `GAME_DATA` at load time. On each `DecisionEngine::make_decision(idx, context)` call, the VM MUST overwrite global `context`, re-execute `script.lua`, and invoke `make_decision()`. `ScriptedDecisionMaker` SHALL delegate in both `Play` and `Setup(_)`.

#### Scenario: Preamble persistence vs player script re-execution
- **WHEN** `DecisionEngine::make_decision` runs across consecutive ticks for the same player
- **THEN** tables/functions declared in `core.lua`, `stdlib.lua`, and team `preamble.lua` persist across ticks within that player's VM, while top-level statements in `script.lua` re-execute on every call before `make_decision()` runs

#### Scenario: `GAME_DATA` available at preamble load time
- **WHEN** `DecisionEngine::new` initializes a player VM whose `stdlib.lua` or `team_preamble` reads `GAME_DATA` at top level (outside any function)
- **THEN** `GAME_DATA` is already bound in the VM and preamble loading succeeds without `attempt to index a nil value (global 'GAME_DATA')`

### Requirement: Engine Config and `GAME_DATA` JSON Schema

Engine initialization SHALL pass `{"team_preambles": {"team_a", "team_b"}, "players": [{"script", "team", "static_data"}]}` where each player's `static_data` (exposed as `GAME_DATA`) contains `field: {width, length, columns, rows}`, `physics: {max_kick_speed, max_player_speed, avg_player_speed, ball_friction}` sourced from `ynwa-core` constants, and `zones` transformed into that player's team orientation (`Team::B` coordinates and arc angles flipped, while zone keys `<name>` / `<name>_a` / `<name>_b` keep their canonical names).

#### Scenario: Zone JSON representations in `GAME_DATA.zones`
- **WHEN** `Field` zones are serialized into `GAME_DATA.zones`
- **THEN** rectangles serialize as `{"type": "rectangle", "min_x", "max_x", "min_z", "max_z"}`, circles as `{"type": "circle", "center_x", "center_z", "radius"}`, arcs as `{"type": "arc", "center_x", "center_z", "radius", "start_angle", "end_angle"}` in **degrees** (`Team::B` rotates arc angles by 180°: `start_angle = start + 180.0`, `end_angle = end + 180.0`, normalized so `start_angle` falls in `[-180, 180)` and the span is preserved), and points as `{"type": "point", "x", "z", "tolerance": 0.5}`

#### Scenario: Physics constants in `GAME_DATA.physics`
- **WHEN** a player's `GAME_DATA` is initialized
- **THEN** `GAME_DATA.physics` contains `max_kick_speed`, `max_player_speed`, `avg_player_speed`, and `ball_friction` matching the engine's `kick_speed(100)`, `MAX_SPEED_METERS_PER_SECOND`, `AVG_SPEED_METERS_PER_SECOND`, and `BALL_FRICTION_DECELERATION` constants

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

### Requirement: `LuaDecision` Return Schema and Validation

Lua `make_decision()` SHALL return a table deserializable into `LuaDecision` (`action` in `"stop" | "run" | "kick"`) with optional top-level string `reason`, then parsed into domain `Decision` (still in team orientation). A `"kick"` decision MUST carry a finite positive `speed` (m/s). Invalid actions, missing targets, a missing/invalid kick `speed`, unknown `target_type` (including `"ball"`), non-finite coordinates, or malformed grid notations MUST return an error.

#### Scenario: Valid Lua decision variants
- **WHEN** `make_decision()` returns a decision table
- **THEN** `{action="stop", reason?}` -> `Decision::Stop`; `{action="run", target_type="point", target={x, z, y?=0}, reason?}` -> `Run(Point)`; `{action="run", target_type="cell", target="M10", reason?}` -> `Run(GridCell)`; `{action="run", target_type="region", target={from="A1", to="C3"}, reason?}` -> `Run(Region)`; and `{action="kick", target={x, z, y?=0}, speed=<m/s>, reason?}` -> `Decision::Kick { target, speed }`

#### Scenario: Missing or invalid kick `speed` rejected
- **WHEN** `make_decision()` returns `{action="kick", target={x, z}}` without `speed`, or with a non-finite or non-positive `speed`
- **THEN** decision parsing returns an error

#### Scenario: Removed `"ball"` target_type rejected
- **WHEN** `make_decision()` returns `{action="run", target_type="ball"}`
- **THEN** decision parsing returns an error indicating an unknown `target_type`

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

### Requirement: Reference kick speed selection in `stdlib.lua`

`stdlib.lua` SHALL select the reference kick speed for its public kick actions by intent: `pass_to`, `pass_ahead_to`, `pass_behind_to`, `pass_left_to`, `pass_right_to`, and `kick_to` SHALL strike with a constant `PASS_SPEED = 17.0` m/s, and `kick_to_opponent_goal` SHALL strike with `GAME_DATA.physics.max_kick_speed` (the engine's maximum shot speed, which the core resolves to the player's `shot_power` maximum). The actual speed is computed in the core (see `core-simulation`).

#### Scenario: Pass strikes at a constant reference speed
- **WHEN** a script calls `pass_to(teammate(n))`, any `pass_{ahead,behind,left,right}_to(teammate(n))`, or `kick_to(target)` regardless of the caller's `shot_power`
- **THEN** the returned kick decision carries `speed = 17.0` m/s

#### Scenario: Shot strikes at the engine maximum reference
- **WHEN** a script calls `kick_to_opponent_goal()` for any player
- **THEN** the returned kick decision targets the opponent goal center and carries `speed = GAME_DATA.physics.max_kick_speed`

### Requirement: Bounded Loop Iterators in `stdlib.lua`

`stdlib.lua` SHALL expose `each(player_list)` and 8 stable sorting iterators `order_by_<key>_<dir>(player_list)` for `distance_to_me`, `distance_to_ball`, `distance_to_opponent_goal`, and `distance_to_own_goal` in `asc` and `desc` order. Each yields one `player` per step, preserves input order on equal keys, and terminates when the list is empty.

#### Scenario: `each` yields the list in order
- **WHEN** a team preamble iterates `for player in each(teammates({10, 11}))`
- **THEN** the loop body runs twice, first with `teammate(10)` then with `teammate(11)`, and no numeric key is exposed to the loop body

#### Scenario: `order_by_distance_asc` sorts by ascending distance with stable tie-break
- **WHEN** a team preamble references legacy `order_by_distance_asc` or iterates `for player in order_by_distance_to_me_asc(teammates({6, 8, 7, 11}))`
- **THEN** legacy `order_by_distance_asc` does not exist and evaluates to `nil`, while `order_by_distance_to_me_asc` yields `player` values ordered by ascending `distance(my_position(), player)` preserving input order on equal distances

#### Scenario: `order_by_<key>_<dir>` sorts teammates and opponents stably
- **WHEN** a script iterates `for p in order_by_distance_to_me_asc(players)` (or `desc`, or `distance_to_ball`, `distance_to_opponent_goal`, `distance_to_own_goal`) over a `player_list` of teammates or opponents
- **THEN** the `player` values are yielded ordered by the requested distance metric (using goal center for goal distances) in the requested direction, and equal-distance entries preserve their input list order

#### Scenario: Empty source yields no iterations
- **WHEN** a team preamble iterates over an empty `player_list` (`each({})` or `order_by_distance_to_me_asc({})`)
- **THEN** the loop body never executes

#### Scenario: Iterators compose with full-team number lists
- **WHEN** a team preamble iterates `for player in order_by_distance_to_me_asc(teammates())` or `for player in each(opponents())`
- **THEN** the loop yields the `player` values returned by `teammates()` (excluding me) or `opponents()` in the iterator's order, without calling `get_teammates()` / `get_opponents()`

### Requirement: Stdlib actions accept a custom reason

Decision-producing `stdlib.lua` actions that currently hard-code a `reason` SHALL accept an optional trailing `reason` argument. When omitted, the decision SHALL carry the existing built-in reason. When provided, the returned `reason` SHALL join the custom reason and the built-in reason with `" | "` so each remains independently greppable. `stop` SHALL keep its existing verbatim `reason` behavior.

#### Scenario: Built-in reason is preserved when no argument is given
- **WHEN** a script calls an action without a `reason` (e.g. `chase_ball()`)
- **THEN** the decision's `reason` is the action's existing built-in string (e.g. `"chase_ball"`)

#### Scenario: Custom reason is recorded and remains greppable
- **WHEN** a script calls an action with a custom `reason` (e.g. `chase_ball("recover")`)
- **THEN** the decision's `reason` is the custom string joined to the built-in string by `" | "` (e.g. `"recover | chase_ball"`)

#### Scenario: Composed sub-reason is preserved alongside the custom tag
- **WHEN** a script calls `default_goalkeeper_with_ball("build_up")` and the keeper passes to teammate `7`
- **THEN** the decision's `reason` is `"build_up | pass_to_#7"`, preserving both the team's tag and the built-in pass target

### Requirement: Team and Player Script Authoring Rules (Layers 3 and 4)

Layer 3 `teams/<id>/preamble.lua` (shared helpers only, no `team_play`) and Layer 4 `teams/<id>/players/<NN>/script.lua` (all 7 reaction handlers explicitly defined, no `player_play`) SHALL: (1) use only the user-facing API without `context`/`GAME_DATA`, (2) never override `make_decision()`, (3) never hand-craft `{action=...}`, (4) avoid `get_teammates()`/`get_opponents()` and nested loops, (5) never read raw `.x`/`.y`/`.z`, and (6) prefer point-free handler assignment.

#### Scenario: Partial `player_play` override falling back to `team_play`
- **WHEN** a team script defines legacy `team_play` or `player_play` tables instead of the 7 global handler functions
- **THEN** `make_decision()` ignores `player_play` and `team_play` and raises a missing-handler error rather than falling back to `team_play`

#### Scenario: Explicit 7-handler player script referencing team preamble helpers
- **WHEN** `preamble.lua` defines shared helper functions (e.g. `press_or_defend`, `defender_with_ball`) without `team_play`, and a player's `script.lua` explicitly assigns all 7 handlers (`i_have_ball = defender_with_ball`, `ball_is_free = press_or_defend`, ..., `i_have_set_piece = default_set_piece_kick`)
- **THEN** `make_decision()` invokes each assigned handler directly for its matching state without any fallback chain

#### Scenario: DSL-aligned loop via iterator helpers
- **WHEN** a team preamble iterates (without nesting) with `each(...)` or `order_by_<key>_<dir>(...)` over `teammates(...)` or `opponents(...)`, and does not call `get_teammates()` or `get_opponents()`
- **THEN** the script complies with Rule (4) and remains compatible with FootballScript transpilation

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

### Requirement: Script Testing Infrastructure (`ynwa-script-tests`)

`ynwa-script-tests` SHALL provide deterministic mini-game harnesses (forcing immediate decisions without waiting for `PlayerReactionSystem` timers) that execute the real `core.lua` and `stdlib.lua` against the Lua engine and assert the exact `Decision` and `reason` they produce, including `make_decision()` dispatch routing, the per-function standard-library coverage required of `stdlib.lua`, and the `Team::A`/`Team::B` symmetry of stdlib actions and helpers. It MUST NOT re-test decision JSON parsing or Rust-side team coordinate orientation (covered by `ynwa-core` unit tests and `ynwa-integration-testing` scenarios), and MUST NOT contain a `scenarios/` directory of team sets.

#### Scenario: Timer-bypassed decision assertions
- **WHEN** `ynwa-script-tests` integration tests run
- **THEN** they evaluate the real `core.lua` and `stdlib.lua` deterministically in a single `DecisionSystem` step without reaction-timer delays, and assert exact `Decision`/`reason` outputs, per-function standard-library coverage, and `Team::A`/`Team::B` symmetry of stdlib actions and helpers

### Requirement: Standard Library Test Coverage

Every public `stdlib.lua` function SHALL have a co-located test in `ynwa-script-tests` that asserts the exact `Decision` and `reason` it produces (or, for pure queries and predicates, its exact return value). Adding or changing a public `stdlib.lua` function MUST add or update its test in the same change. In addition, `ynwa-script-tests` SHALL verify that every Lua function and iterator referenced by `ynwa-scripts/stdlib.toml` is defined as a callable function when `core.lua` and `stdlib.lua` are loaded into a Lua VM.

#### Scenario: A new standard-library function is introduced
- **WHEN** a public function is added to `stdlib.lua`
- **THEN** a test in `ynwa-script-tests` exercising it is added in the same change, and `cargo test -p ynwa-script-tests` covers it

#### Scenario: A standard-library function's behavior changes
- **WHEN** the semantics of an existing public `stdlib.lua` function are modified
- **THEN** its test in `ynwa-script-tests` is updated in the same change to assert the new behavior

#### Scenario: Declarative stdlib registry stays in sync with Lua preambles
- **WHEN** `ynwa-script-tests` loads `core.lua` and `stdlib.lua` into a player Lua VM and checks every `lua_fn`, `lua_iterator_asc`, and `lua_iterator_desc` from `StdlibRegistry::builtin()`
- **THEN** every declared Lua target evaluates to `type(fn) == "function"` in the VM, failing the test if a registry entry references a missing or renamed Lua function
