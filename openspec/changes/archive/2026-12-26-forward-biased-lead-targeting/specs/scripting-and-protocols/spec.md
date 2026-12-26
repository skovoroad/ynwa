## MODIFIED Requirements

### Requirement: Engine Preamble Layer Boundaries (Layers 1 and 2)

Engine-owned Lua preambles in `ynwa-scripts/preambles/` SHALL separate state access (`core.lua`: read-only wrappers over `context` and team-indexed `GAME_DATA.zones`) from tactical helpers (`stdlib.lua`: utilities, predicates, actions, and `make_decision()` over `core.lua` without reading `context` or raw `GAME_DATA.zones.*_a/b`). `stdlib.lua` MUST be wrapped in a single `do ... end` block isolating internal `local` helpers from the public API section.

#### Scenario: Layer 1 `core.lua` function catalog
- **WHEN** Layer 2–4 scripts query game state via `core.lua`
- **THEN** `core.lua` provides `ball_owner()`, `my_position()`, `my_velocity()`, `my_tactical_positions()`, `ball_position()`, `ball_velocity()`, `get_teammates()` (includes me), `get_opponents()`, `my_index()`, `my_team_name()`, `get_ball_owner_team()`, `is_setup_stage()`, `is_restart_stage()`, `restart_team()`, `stage_reason()`, `get_opponent_goal()` (`goal_b` for `"A"`, `goal_a` for `"B"`), `get_own_goal()` (`goal_a` for `"A"`, `goal_b` for `"B"`), `get_opponent_penalty_area()` (`penalty_area_b` for `"A"`, `penalty_area_a` for `"B"`), and `get_own_penalty_area()` (`penalty_area_a` for `"A"`, `penalty_area_b` for `"B"`)
- **AND** only `my_position()`, `ball_position()`, `my_team_name()`, and `get_ball_owner_team()` belong to the user-facing API; the other Layer 1 functions are marked internal by comment

#### Scenario: Layer 2 `stdlib.lua` utilities, actions, and `make_decision()` dispatch
- **WHEN** Layer 3–4 scripts call `stdlib.lua` public functions
- **THEN** `stdlib.lua` provides:
  - domain constructors, tactical position getters, and zone getters: `teammate(number)`, `opponent(number)`, `teammates(numbers?)`, `opponents(numbers?)`, `region(from, to)`, `basic_position()`, `attack_position()`, `defence_position()`, `opponent_penalty_area()`, `own_penalty_area()`, `left_half()`, `right_half()`, `own_half()`, `opponent_half()`
  - queries (`player | position` where applicable): `distance(a, b)` (2D XZ, ignoring `y`), `count_teammates_around(target, radius)`, `count_opponents_around(target, radius)`, `position_ahead(target, distance)`, `position_behind(target, distance)`, `position_left(target, distance)`, `position_right(target, distance)`
  - predicates: `is_in_area(subject, area)`, `is_free(player)`, `is_ahead(pos, of)`, `is_behind(pos, of)`, `is_left(pos, of)`, `is_right(pos, of)`, `is_among_closest_to_ball(count)`, `is_corner()`, `is_throw_in()`, `is_goal_kick()`, `is_kick_off()`
  - equality helpers: `eq_number(a, b)`, `eq_position(a, b)`, `eq_player(a, b)`, `eq_player_list(a, b)`, `eq_area(a, b)`
  - actions: `stop(reason?)`, `chase_ball(reason?)`, `run_to(target, reason?)`, `kick_to(target, reason?)`, `pass_to(player, reason?)`, `shoot_to_goal(reason?)`, `default_set_piece_kick(reason?)` (passes to the nearest teammate excluding me via an internal forward-lead helper when `is_kick_off() or is_goal_kick()`, and via `pass_to(nearest, reason)` otherwise), `default_goalkeeper_cover_position(reason?)` (runs to `z` of `"defence"` from `my_tactical_positions()` and `x = clamp(ball.x, own_goal.min_x, own_goal.max_x)`, or falls back to `stop("no_defence_position")` if `"defence"` is absent), and `default_goalkeeper_with_ball(reason?)` (passes to the nearest teammate at least 15 m away via the internal forward-lead helper when `is_kick_off() or is_goal_kick()`, via `pass_to(teammate(best_number), reason)` otherwise, or `shoot_to_goal(reason)` if none)
- **AND** retired actions `run_to_start_position`, `run_to_attack_position`, `run_to_defence_position`, `kick_to_opponent_goal`, `pass_ahead_to`, `pass_behind_to`, `pass_left_to`, and `pass_right_to` as well as retired predicates `is_ball_ahead` and `is_ball_behind` do not exist in the public scope and evaluate to `nil`
- **AND** in `Play`, `make_decision()` classifies state in priority order `"i_have_ball"` -> `"ball_is_free"` -> `"team_has_ball"` -> `"opponent_has_ball"`, and invokes the corresponding global handler function directly

#### Scenario: Typed equality helpers (`eq_number`, `eq_position`, `eq_player`, `eq_player_list`, `eq_area`)
- **WHEN** a script calls `eq_number(a, b)`, `eq_position(a, b)`, `eq_player(a, b)`, `eq_player_list(a, b)`, or `eq_area(a, b)`
- **THEN** `eq_number` returns `true` iff `math.abs(a - b) <= EPSILON`; `eq_position` returns `true` iff both `x` and `z` differ by at most `EPSILON` (ignoring `y`); `eq_player` returns `true` iff `a.side == b.side and a.number == b.number`; `eq_player_list` returns `true` iff `#a == #b` and every index `i` satisfies `eq_player(a[i], b[i])`; and `eq_area` returns `true` iff both are grid regions with equal `from`/`to` or both are named zones whose `min_x`, `max_x`, `min_z`, `max_z` differ by at most `EPSILON`
- **AND** `eq_area` returns `false` when comparing a grid region against a named zone (in either argument order) even if their metric bounds coincide

#### Scenario: Missing handler raises an error
- **WHEN** `make_decision()` dispatches any of the 7 states and the corresponding global handler function is not defined
- **THEN** `make_decision()` raises a descriptive Lua `error(...)` naming the missing handler

#### Scenario: Handler returning `nil` falls back to `stop("no decision")`
- **WHEN** `make_decision()` invokes the global handler function for the current state and the handler completes without returning a decision (`nil`)
- **THEN** `make_decision()` returns `stop("no decision")`

#### Scenario: `teammates` list excludes the current player
- **WHEN** a player with squad number `9` calls `teammates()`, `teammates({9, 10, 11})`, `opponents()`, or `opponents({2, 1})`
- **THEN** `teammates()` returns all teammates except `9` in `get_teammates()` order as `player` values, `teammates({9, 10, 11})` returns `{teammate(10), teammate(11)}` preserving input order while excluding `9`, `opponents()` returns all opponents in `get_opponents()` order, and `opponents({2, 1})` returns `{opponent(2), opponent(1)}` preserving input order

#### Scenario: Overloaded `player | position` queries and `is_in_area`
- **WHEN** a script passes a `player` (`teammate(n)` or `opponent(n)`) or a `position` to `distance`, `is_in_area`, `count_teammates_around`, `count_opponents_around`, `position_{ahead,behind,left,right}`, or `is_{ahead,behind,left,right}`
- **THEN** `stdlib.lua` resolves any `player` argument to that player's current position in Team Orientation and computes the exact same result as passing that position directly

#### Scenario: Area membership via `is_in_area`
- **WHEN** a script calls `is_in_area(subject, area)` where `subject` is `player | position` and `area` is either `region(from, to)` or any of the 6 named zone getters
- **THEN** it returns `true` exactly when `subject`'s position lies inside the area's metric bounds in Team Orientation using half-open interior bounds with inclusive outer pitch boundaries

#### Scenario: Half-pitch side predicates in team orientation
- **WHEN** a script evaluates `is_in_area(pos, left_half())` or `is_in_area(pos, right_half())`
- **THEN** `left_half()` covers `0 <= pos.x < field.width / 2` and `right_half()` covers `field.width / 2 <= pos.x <= field.width`

#### Scenario: Corner side via ball position is symmetric for both teams
- **WHEN** a corner is being played and the script evaluates `is_corner()` together with `is_in_area(ball_position(), left_half())` or `is_in_area(ball_position(), right_half())`
- **THEN** a `Team::A` taker sees the `x = 0` corner as left and the `x = field.width` corner as right, while a `Team::B` taker sees the opposite

#### Scenario: Team B symmetry for named zones and `is_in_area`
- **WHEN** a `Team::A` player and a `Team::B` player evaluate `is_in_area(ball_position(), left_half())`, `right_half()`, `own_half()`, `opponent_half()`, `own_penalty_area()`, or `opponent_penalty_area()`
- **THEN** `Team::A` and `Team::B` observe exact 180-degree opposite sides and halves in Display Orientation

#### Scenario: Run to an opaque position with field clamping and reason composition
- **WHEN** a script calls `run_to(pos, reason?)` with a `position`
- **THEN** `stdlib.lua` clamps `pos` to `[0, field.width] x [0, field.length]` (margin `0.0`) and returns `{action = "run", target_type = "point", target = {x = clamped.x, z = clamped.z, y = 0}, reason = compose_reason(reason, string.format("run_to_position(%.1f,%.1f)", clamped.x, clamped.z))}`

#### Scenario: Unified `run_to` for `position`, grid `region`, and named zone
- **WHEN** a script calls `run_to(target, reason?)`
- **THEN** for a `position`, it clamps to `[0, field.width] x [0, field.length]` and returns a point run; for `region(from, to)`, it returns a region run; and for a named zone, it returns a point run targeting the zone's metric center

#### Scenario: Team B symmetry for directional position offsets and `run_to_position`
- **WHEN** an identical script runs `run_to(position_ahead(ball_position(), 5))` (or `behind` / `left` / `right`) for a `Team::A` player and a `Team::B` player
- **THEN** in Display Orientation `Team::A`'s target is offset by `(+Z, -Z, -X, +X)` respectively from the ball, while `Team::B`'s target is offset by `(-Z, +Z, +X, -X)` respectively

#### Scenario: Kick to a tactical grid region at pass reference speed
- **WHEN** a script calls `kick_to(region(from, to), reason?)`
- **THEN** `stdlib.lua` computes the metric center of grid region `from:to` in Team Orientation and returns a kick targeting that center at `PASS_SPEED = 17.0` m/s with reason `compose_reason(reason, "kick_to_region:" .. from .. "-" .. to)`

#### Scenario: Unified `kick_to` for `position`, grid `region`, and named zone
- **WHEN** a script calls `kick_to(target, reason?)`
- **THEN** for a `position`, `stdlib.lua` clamps it to `[PASS_FIELD_MARGIN, field.width - PASS_FIELD_MARGIN] x [PASS_FIELD_MARGIN, field.length - PASS_FIELD_MARGIN]` (`PASS_FIELD_MARGIN = 1.0` m) and returns a kick aimed at that point at `PASS_SPEED = 17.0` m/s with reason `compose_reason(reason, string.format("kick_to_position(%.1f,%.1f)", clamped.x, clamped.z))`
- **AND** for `region(from, to)`, it returns a kick aimed at the grid region's metric center at `PASS_SPEED = 17.0` m/s
- **AND** for a named zone (`{min_x, max_x, min_z, max_z}`), it returns a kick aimed at the zone's metric center at `PASS_SPEED = 17.0` m/s

#### Scenario: Team B symmetry for `kick_to_region`
- **WHEN** an identical script calls `kick_to(region("L36", "O39"))` or `kick_to(opponent_penalty_area())` for a `Team::A` player and a `Team::B` player
- **THEN** in Display Orientation `Team::B`'s kick target is the exact 180-degree point reflection of `Team::A`'s kick target around `(W/2, L/2)`

#### Scenario: Lead-targeted `chase_ball`
- **WHEN** a script calls `chase_ball(reason?)` while the ball is moving (`ball_speed > 0`)
- **THEN** `stdlib.lua` computes a two-step refined, forward-biased lead point (capped by `MAX_CHASE_LEAD_TIME`), predicting a free ball with constant-deceleration kinematics (`v * t - 0.5 * BALL_FRICTION * t^2`, capped at the full stopping time `ball_speed / BALL_FRICTION` so the target never overshoots the stopping point) and a possessed ball with constant velocity (`ball_pos + ball_vel * t`), clamped inside `[0, field.width] x [0, field.length]`
- **AND** when the ball is stationary, the target point equals `ball_position()`

#### Scenario: Lead-targeted `pass_to`
- **WHEN** a script calls `pass_to(teammate(n), reason?)`
- **THEN** `stdlib.lua` computes a two-step refined, forward-biased velocity-led target using a friction-aware effective speed estimate below `PASS_SPEED` (accounting for downward kick-speed spread) capped by `MAX_PASS_LEAD_TIME`, clamps it with `PASS_FIELD_MARGIN = 1.0` m, and returns a kick at `PASS_SPEED = 17.0` m/s
- **AND** when the teammate is stationary, the target point equals the teammate's clamped position
- **AND** when `player` is an opponent or `n` does not exist on the caller's team, `pass_to` raises a descriptive Lua `error(...)`

#### Scenario: Directional lead-targeted pass actions
- **WHEN** a team preamble or player script references `pass_ahead_to`, `pass_behind_to`, `pass_left_to`, or `pass_right_to`
- **THEN** all four retired directional pass actions do not exist in the public scope and evaluate to `nil`

#### Scenario: Team B symmetry for directional lead passes
- **WHEN** an identical script calls `kick_to(position_ahead(teammate(2), 5))` (or `behind` / `left` / `right`) for a `Team::A` player and a `Team::B` player with symmetric positions
- **THEN** in Display Orientation `Team::A`'s target is offset by `(+Z, -Z, -X, +X)` respectively from teammate `2`, while `Team::B`'s target is offset by the exact 180-degree opposite `(-Z, +Z, +X, -X)` respectively

#### Scenario: Counting players around a position
- **WHEN** a script calls `count_teammates_around(target, radius)` or `count_opponents_around(target, radius)` where `target` is `player | position`
- **THEN** the result is the number of players of that team (for teammates, including me) whose `distance` to `target`'s position is strictly less than `radius`

#### Scenario: Loop-free pressing among the three closest teammates
- **WHEN** a script calls `is_among_closest_to_ball(count)`
- **THEN** it returns `true` exactly when fewer than `count` teammates are strictly closer to `ball_position()` than `my_position()`

#### Scenario: Free player predicates
- **WHEN** a script calls `is_free(teammate(n))` or `is_free(opponent(n))`
- **THEN** `is_free(teammate(n))` returns `true` iff no opponent is strictly within 5 m, and `is_free(opponent(n))` returns `true` iff no teammate (including me) is strictly within 5 m

#### Scenario: Directional predicates in team orientation
- **WHEN** a script calls `is_ahead(pos, of)`, `is_behind(pos, of)`, `is_left(pos, of)`, or `is_right(pos, of)` where both `pos` and `of` are `player | position`
- **THEN** with zero tolerance (`0.0` m) in Team Orientation, `is_ahead(pos, of)` returns `true` iff `to_position(pos).z > to_position(of).z`, `is_behind(pos, of)` iff `to_position(pos).z < to_position(of).z`, `is_left(pos, of)` iff `to_position(pos).x < to_position(of).x`, and `is_right(pos, of)` iff `to_position(pos).x > to_position(of).x`
- **AND** when `pos` and `of` have equal `z` (for `ahead`/`behind`) or equal `x` (for `left`/`right`), including self-comparison (`pos == of`), the predicate returns `false`

#### Scenario: Ball directional predicates without tolerance
- **WHEN** a team preamble or player script references `is_ball_ahead` or `is_ball_behind`
- **THEN** both retired predicates do not exist in the public scope and evaluate to `nil`

#### Scenario: Ball owner number
- **WHEN** a team preamble or player script references `ball_owner_number`
- **THEN** `ball_owner_number` does not exist and evaluates to `nil`

#### Scenario: Kick to an opaque position
- **WHEN** a team preamble or player script references `kick_to_position`
- **THEN** `kick_to_position` is an internal `local` helper inside `stdlib.lua` and evaluates to `nil` in the team preamble scope

#### Scenario: Unknown player number error handling
- **WHEN** a script passes `teammate(n)` or `opponent(n)` with an unknown squad number `n` to any query, predicate, or pass action
- **THEN** `stdlib.lua` raises a descriptive Lua `error(...)`

#### Scenario: Directional position offsets in team orientation with field clamping
- **WHEN** a script calls `position_ahead(target, dist)`, `position_behind(target, dist)`, `position_left(target, dist)`, or `position_right(target, dist)`
- **THEN** `stdlib.lua` shifts the position in Team Orientation, clamps it to `[0, field.width] x [0, field.length]`, and returns an opaque position `{x, y = 0, z}`

#### Scenario: Setup stage dispatch and built-in set-piece defaults
- **WHEN** `make_decision()` runs while `is_setup_stage()` is `true`
- **THEN** it classifies state as `"team_has_set_piece"` or `"opponent_has_set_piece"` and invokes the corresponding global handler directly

#### Scenario: Restart stage dispatches `i_have_set_piece` with nearest-teammate pass default
- **WHEN** `make_decision()` runs while `is_restart_stage()` is `true`
- **THEN** it invokes `i_have_set_piece()` directly, and `default_set_piece_kick(reason?)` passes to the nearest teammate (excluding me) using the internal forward-lead helper on `kick off` and `goal kick` and `pass_to` otherwise

#### Scenario: Goalkeeper set-piece goal kick leads forward
- **WHEN** a script calls `default_goalkeeper_with_ball(reason?)` and an eligible teammate at least 15 m away exists
- **THEN** it passes via the internal forward-lead helper on `kick off` and `goal kick`, via `pass_to` otherwise, or falls back to `shoot_to_goal(reason)` when none exists

#### Scenario: Set-piece predicates reflect `stage_reason`
- **WHEN** a script calls `is_corner()`, `is_throw_in()`, `is_goal_kick()`, or `is_kick_off()`
- **THEN** each returns `true` iff `stage_reason()` equals its matching reason in `Setup(...)` or `Restart(...)`

