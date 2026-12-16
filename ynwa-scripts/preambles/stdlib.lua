-- Standard library: common utilities for all teams
-- Uses functions from core preamble
--
-- The whole file is wrapped in a `do ... end` block: the internal section holds `local`
-- helpers and constants, and the public API section defines the global functions team
-- preambles and player scripts may call. Locals do not leak into the concatenated chunk.

do
    -- =========================================================================
    -- Internal implementation (not part of the public API)
    -- =========================================================================

    local FREE_PLAYER_RADIUS = 5.0
    local DIRECTION_TOLERANCE = 0.5
    local EPSILON = 1e-6

    -- Lead-target heuristics derived from engine physics so tuning stays in sync.
    local AVG_PLAYER_SPEED = GAME_DATA.physics.avg_player_speed
    local PASS_SPEED = 17.0 -- m/s; reference kick speed the kicker controls
    local BALL_FRICTION = GAME_DATA.physics.ball_friction
    local MAX_LEAD_TIME = 1.5 -- seconds; caps linear extrapolation
    local PASS_FIELD_MARGIN = 1.0 -- meters; keeps pass targets inside the touchline/goal line

    -- Rough average ball speed over a pass distance, accounting for the friction the kicker
    -- cannot control. Constant-deceleration midpoint: `(v0 + v_end) / 2`.
    local function pass_estimate_speed(d)
        local end_speed = math.sqrt(math.max(PASS_SPEED * PASS_SPEED - 2 * BALL_FRICTION * d, 0.0))
        return (PASS_SPEED + end_speed) / 2.0
    end

    -- Parse column label (e.g. "A"→1, "Z"→26, "AA"→27) — case-insensitive.
    local function parse_col(s)
        local col = 0
        s = s:upper()
        for i = 1, #s do
            col = col * 26 + (string.byte(s, i) - string.byte('A') + 1)
        end
        return col
    end

    -- Parse grid notation (e.g. "M22") → col (number), row (number).
    local function parse_notation(n)
        local col_str, row_str = n:match("^([A-Za-z]+)(%d+)$")
        if not col_str then error("invalid region notation: " .. n) end
        return parse_col(col_str), tonumber(row_str)
    end

    -- Metric bounds {min_x, max_x, min_z, max_z} of a grid region object {from, to}.
    local function region_bounds(r)
        local cell_w = GAME_DATA.field.width / GAME_DATA.field.columns
        local cell_h = GAME_DATA.field.length / GAME_DATA.field.rows

        local from_col, from_row = parse_notation(r.from)
        local to_col,   to_row   = parse_notation(r.to)

        return {
            min_x = (from_col - 1) * cell_w,
            max_x = to_col * cell_w,
            min_z = (from_row - 1) * cell_h,
            max_z = to_row * cell_h,
        }
    end

    -- Action: run to a tactical position point {x, y, z}.
    local function run_to_tactical_position(pos, reason)
        return {action="run", target_type="point",
                target={x=pos.x, z=pos.z, y=0},
                reason=reason}
    end

    -- Join a team-supplied reason with the action's built-in reason.
    local function compose_reason(custom, builtin)
        if custom == nil or custom == "" then return builtin end
        return custom .. " | " .. builtin
    end

    -- Clamp a 2D point to the field, keeping `margin` meters from each boundary.
    local function clamp_to_field(pos, margin)
        local width = GAME_DATA.field.width
        local length = GAME_DATA.field.length
        return {
            x = math.max(margin, math.min(width - margin, pos.x)),
            z = math.max(margin, math.min(length - margin, pos.z)),
        }
    end

    -- Shift a 2D position in team orientation and clamp it to the field edges.
    local function offset_position(pos, dx, dz)
        local shifted = clamp_to_field({x = pos.x + dx, z = pos.z + dz}, 0.0)
        return {x = shifted.x, y = 0, z = shifted.z}
    end

    -- Kick decision aimed at an opaque position with a reference speed (m/s).
    local function kick_to_position(pos, speed, reason)
        local reason_text = reason or string.format("kick_to_position(%.1f,%.1f)", pos.x, pos.z)
        return {
            action = "kick",
            target = {x = pos.x, z = pos.z},
            speed = speed,
            reason = reason_text
        }
    end

    -- Returns the teammate object with the given number, or nil if not found.
    local function get_teammate_by_number(n)
        for _, tm in ipairs(get_teammates()) do
            if tm.number == n then return tm end
        end
        return nil
    end

    -- Returns the opponent object with the given number, or nil if not found.
    local function get_opponent_by_number(n)
        for _, opp in ipairs(get_opponents()) do
            if opp.number == n then return opp end
        end
        return nil
    end

    -- Resolves a `player` value to that player's position in team orientation. Unknown squad
    -- numbers are rejected here, so constructors stay pure and cheap.
    local function player_position(player)
        if player.side == "teammate" then
            local tm = get_teammate_by_number(player.number)
            if tm == nil then error("unknown teammate number: " .. tostring(player.number)) end
            return tm.position
        elseif player.side == "opponent" then
            local opp = get_opponent_by_number(player.number)
            if opp == nil then error("unknown opponent number: " .. tostring(player.number)) end
            return opp.position
        end
        error("invalid player side: " .. tostring(player.side))
    end

    -- Resolves a query argument that is either a `player` or an opaque `position`.
    local function to_position(value)
        if value.side ~= nil then return player_position(value) end
        return value
    end

    -- Metric center of a goal zone {min_x, max_x, min_z, max_z}.
    local function goal_center(goal)
        return {x = (goal.min_x + goal.max_x) / 2, z = (goal.min_z + goal.max_z) / 2}
    end

    -- Squad number of the current player.
    local function my_squad_number()
        local my_idx = my_index()
        for _, tm in ipairs(get_teammates()) do
            if tm.index == my_idx then return tm.number end
        end
        error("current player not found among teammates")
    end

    -- Validates that a pass target is a teammate and returns its squad number.
    local function pass_target_number(player)
        if player.side ~= "teammate" then
            error("pass target must be a teammate, got side: " .. tostring(player.side))
        end
        return player.number
    end

    -- Returns the velocity {x, z} of the teammate with the given number.
    local function teammate_velocity(number)
        local tm = get_teammate_by_number(number)
        if tm == nil then error("unknown teammate number: " .. tostring(number)) end
        return tm.velocity
    end

    -- Returns the velocity {x, z} of the opponent with the given number.
    local function opponent_velocity(number)
        local opp = get_opponent_by_number(number)
        if opp == nil then error("unknown opponent number: " .. tostring(number)) end
        return opp.velocity
    end

    -- Kick decision leading teammate `number` by `vel` (m/s) during the estimated flight time.
    local function pass_to_with_velocity(number, vel, builtin_prefix, reason)
        local tm_pos = player_position(teammate(number))
        local d = distance(my_position(), tm_pos)
        local t_est = math.min(d / pass_estimate_speed(d), MAX_LEAD_TIME)
        local target = clamp_to_field({
            x = tm_pos.x + vel.x * t_est,
            z = tm_pos.z + vel.z * t_est,
        }, PASS_FIELD_MARGIN)
        return kick_to_position(target, PASS_SPEED, compose_reason(reason, builtin_prefix .. number))
    end

    -- Yields `players` ordered by `key_fn`, preserving input order on equal keys.
    local function make_order_by(players, key_fn, descending)
        local ordered = {}
        for i, player in ipairs(players) do
            ordered[i] = {player = player, key = key_fn(player), idx = i}
        end
        table.sort(ordered, function(a, b)
            if a.key ~= b.key then
                if descending then return a.key > b.key end
                return a.key < b.key
            end
            return a.idx < b.idx
        end)
        local i = 0
        return function()
            i = i + 1
            local entry = ordered[i]
            if entry == nil then return nil end
            return entry.player
        end
    end

    -- Distance ordering keys; goal distances use the goal center in team orientation.
    local function distance_to_me(player)
        return distance(my_position(), player)
    end

    local function distance_to_ball(player)
        return distance(ball_position(), player)
    end

    local function distance_to_opponent_goal(player)
        return distance(goal_center(get_opponent_goal()), player)
    end

    local function distance_to_own_goal(player)
        return distance(goal_center(get_own_goal()), player)
    end

    -- Returns true if I am the ball owner, false otherwise.
    local function am_i_ball_owner()
        local owner = ball_owner()
        if owner == nil then
            return false
        end
        return my_index() == owner
    end

    -- =========================================================================
    -- Public API
    -- =========================================================================

    -- -----------------------------------------------------------------------------
    -- Players
    -- -----------------------------------------------------------------------------

    -- Player value: the sibling player with the given squad number.
    function teammate(number)
        return {side = "teammate", number = number}
    end

    -- Player value: the opponent with the given squad number.
    function opponent(number)
        return {side = "opponent", number = number}
    end

    -- Player list of my teammates, excluding me. Given `numbers`, preserves that order.
    function teammates(numbers)
        local result = {}
        if numbers == nil then
            local my_idx = my_index()
            for _, tm in ipairs(get_teammates()) do
                if tm.index ~= my_idx then table.insert(result, teammate(tm.number)) end
            end
        else
            local mine = my_squad_number()
            for _, number in ipairs(numbers) do
                if number ~= mine then table.insert(result, teammate(number)) end
            end
        end
        return result
    end

    -- Player list of the opponents. Given `numbers`, preserves that order.
    function opponents(numbers)
        local result = {}
        if numbers == nil then
            for _, opp in ipairs(get_opponents()) do
                table.insert(result, opponent(opp.number))
            end
        else
            for _, number in ipairs(numbers) do
                table.insert(result, opponent(number))
            end
        end
        return result
    end

    -- -----------------------------------------------------------------------------
    -- Areas
    -- -----------------------------------------------------------------------------

    -- Grid region covering cells `from` through `to` (inclusive).
    function region(from, to)
        return {from = from, to = to}
    end

    -- Opponent penalty area in team orientation.
    function opponent_penalty_area()
        local zone = get_opponent_penalty_area()
        return {min_x = zone.min_x, max_x = zone.max_x, min_z = zone.min_z, max_z = zone.max_z}
    end

    -- Own penalty area in team orientation.
    function own_penalty_area()
        local zone = get_own_penalty_area()
        return {min_x = zone.min_x, max_x = zone.max_x, min_z = zone.min_z, max_z = zone.max_z}
    end

    -- Left half in team orientation (X = 0 is the left touchline).
    function left_half()
        return {min_x = 0.0, max_x = GAME_DATA.field.width / 2, min_z = 0.0, max_z = GAME_DATA.field.length}
    end

    -- Right half in team orientation.
    function right_half()
        return {min_x = GAME_DATA.field.width / 2, max_x = GAME_DATA.field.width, min_z = 0.0, max_z = GAME_DATA.field.length}
    end

    -- Own half in team orientation (Z = 0 is the own goal line).
    function own_half()
        return {min_x = 0.0, max_x = GAME_DATA.field.width, min_z = 0.0, max_z = GAME_DATA.field.length / 2}
    end

    -- Opponent half in team orientation (Z = length is the opponent goal line).
    function opponent_half()
        return {min_x = 0.0, max_x = GAME_DATA.field.width, min_z = GAME_DATA.field.length / 2, max_z = GAME_DATA.field.length}
    end

    -- -----------------------------------------------------------------------------
    -- Queries
    -- -----------------------------------------------------------------------------

    -- Calculate distance between two positions or players (2D, ignoring Y)
    function distance(a, b)
        local pos1 = to_position(a)
        local pos2 = to_position(b)
        local dx = pos1.x - pos2.x
        local dz = pos1.z - pos2.z
        return math.sqrt(dx * dx + dz * dz)
    end

    -- Number of teammates (including me) strictly closer than `radius` to `target`.
    function count_teammates_around(target, radius)
        local pos = to_position(target)
        local count = 0
        for _, tm in ipairs(get_teammates()) do
            if distance(tm.position, pos) < radius then
                count = count + 1
            end
        end
        return count
    end

    -- Number of opponents strictly closer than `radius` to `target`.
    function count_opponents_around(target, radius)
        local pos = to_position(target)
        local count = 0
        for _, opp in ipairs(get_opponents()) do
            if distance(opp.position, pos) < radius then
                count = count + 1
            end
        end
        return count
    end

    -- Position shifted `dist` meters toward the opponent goal line.
    function position_ahead(target, dist)
        return offset_position(to_position(target), 0.0, dist)
    end

    -- Position shifted `dist` meters toward the own goal line.
    function position_behind(target, dist)
        return offset_position(to_position(target), 0.0, -dist)
    end

    -- Position shifted `dist` meters toward the left touchline.
    function position_left(target, dist)
        return offset_position(to_position(target), -dist, 0.0)
    end

    -- Position shifted `dist` meters toward the right touchline.
    function position_right(target, dist)
        return offset_position(to_position(target), dist, 0.0)
    end

    -- -----------------------------------------------------------------------------
    -- Iterators
    -- -----------------------------------------------------------------------------

    -- Yields each `player` of the given `player_list` in order, one value per step.
    function each(players)
        local i = 0
        return function()
            i = i + 1
            return players[i]
        end
    end

    -- Yields the players ordered by ascending distance to me, preserving input order on ties.
    function order_by_distance_to_me_asc(players)
        return make_order_by(players, distance_to_me, false)
    end

    -- Yields the players ordered by descending distance to me, preserving input order on ties.
    function order_by_distance_to_me_desc(players)
        return make_order_by(players, distance_to_me, true)
    end

    -- Yields the players ordered by ascending distance to the ball.
    function order_by_distance_to_ball_asc(players)
        return make_order_by(players, distance_to_ball, false)
    end

    -- Yields the players ordered by descending distance to the ball.
    function order_by_distance_to_ball_desc(players)
        return make_order_by(players, distance_to_ball, true)
    end

    -- Yields the players ordered by ascending distance to the opponent goal center.
    function order_by_distance_to_opponent_goal_asc(players)
        return make_order_by(players, distance_to_opponent_goal, false)
    end

    -- Yields the players ordered by descending distance to the opponent goal center.
    function order_by_distance_to_opponent_goal_desc(players)
        return make_order_by(players, distance_to_opponent_goal, true)
    end

    -- Yields the players ordered by ascending distance to the own goal center.
    function order_by_distance_to_own_goal_asc(players)
        return make_order_by(players, distance_to_own_goal, false)
    end

    -- Yields the players ordered by descending distance to the own goal center.
    function order_by_distance_to_own_goal_desc(players)
        return make_order_by(players, distance_to_own_goal, true)
    end

    -- -----------------------------------------------------------------------------
    -- Predicates
    -- -----------------------------------------------------------------------------

    -- Returns true when `subject` (player or position) lies inside `area` (grid region or named
    -- zone). Interior max edges are exclusive so adjacent areas partition the pitch; the outer
    -- pitch boundary stays inclusive so touchline and goal-line positions belong to the area.
    function is_in_area(subject, area)
        local pos = to_position(subject)
        local bounds = area
        if area.from ~= nil then bounds = region_bounds(area) end

        local inside_x
        if bounds.max_x >= GAME_DATA.field.width then
            inside_x = pos.x >= bounds.min_x and pos.x <= bounds.max_x
        else
            inside_x = pos.x >= bounds.min_x and pos.x < bounds.max_x
        end

        local inside_z
        if bounds.max_z >= GAME_DATA.field.length then
            inside_z = pos.z >= bounds.min_z and pos.z <= bounds.max_z
        else
            inside_z = pos.z >= bounds.min_z and pos.z < bounds.max_z
        end

        return inside_x and inside_z
    end

    -- Returns true when the set piece being played is a corner kick.
    function is_corner()
        return stage_reason() == "corner"
    end

    -- Returns true when the set piece being played is a throw-in.
    function is_throw_in()
        return stage_reason() == "throw in"
    end

    -- Returns true when the set piece being played is a goal kick.
    function is_goal_kick()
        return stage_reason() == "goal kick"
    end

    -- Returns true when the set piece being played is a kick-off.
    function is_kick_off()
        return stage_reason() == "kick off"
    end

    -- Returns true when no opponent is strictly within FREE_PLAYER_RADIUS of a teammate, or no
    -- teammate (including me) is strictly within that radius of an opponent.
    function is_free(player)
        local pos = player_position(player)
        if player.side == "teammate" then
            return count_opponents_around(pos, FREE_PLAYER_RADIUS) == 0
        end
        return count_teammates_around(pos, FREE_PLAYER_RADIUS) == 0
    end

    -- "Ahead" means closer to the opponent goal line (larger Z).
    function is_ahead(player)
        return player_position(player).z > my_position().z + DIRECTION_TOLERANCE
    end

    function is_behind(player)
        return player_position(player).z < my_position().z - DIRECTION_TOLERANCE
    end

    -- "Left" means smaller X (X = 0 is the left wing).
    function is_left(player)
        return player_position(player).x < my_position().x - DIRECTION_TOLERANCE
    end

    function is_right(player)
        return player_position(player).x > my_position().x + DIRECTION_TOLERANCE
    end

    -- Returns true when fewer than `count` teammates are strictly closer to the ball than me.
    function is_among_closest_to_ball(count)
        local ball = ball_position()
        return count_teammates_around(ball, distance(my_position(), ball)) < count
    end

    -- Ball on the opponent-goal side of my Z line. No tolerance: level with the ball is
    -- neither ahead nor behind, so `if is_ball_behind() then ... else ...` has no gap.
    function is_ball_ahead()
        return ball_position().z > my_position().z
    end

    function is_ball_behind()
        return ball_position().z < my_position().z
    end

    -- -----------------------------------------------------------------------------
    -- Equality
    -- -----------------------------------------------------------------------------

    -- Floating-point equality within EPSILON.
    function eq_number(a, b)
        return math.abs(a - b) <= EPSILON
    end

    -- Position equality on X and Z within EPSILON, ignoring Y.
    function eq_position(a, b)
        return math.abs(a.x - b.x) <= EPSILON and math.abs(a.z - b.z) <= EPSILON
    end

    -- Player equality by side and squad number.
    function eq_player(a, b)
        return a.side == b.side and a.number == b.number
    end

    -- Player list equality: same length and equal elements in the same order.
    function eq_player_list(a, b)
        if #a ~= #b then return false end
        for i = 1, #a do
            if not eq_player(a[i], b[i]) then return false end
        end
        return true
    end

    -- Area equality: grid regions compare by from/to, named zones by metric bounds.
    -- A grid region and a named zone are never equal, even if their bounds coincide.
    function eq_area(a, b)
        if a.from ~= nil and b.from ~= nil then
            return a.from == b.from and a.to == b.to
        end
        if a.min_x ~= nil and b.min_x ~= nil then
            return eq_number(a.min_x, b.min_x)
                and eq_number(a.max_x, b.max_x)
                and eq_number(a.min_z, b.min_z)
                and eq_number(a.max_z, b.max_z)
        end
        return false
    end

    -- -----------------------------------------------------------------------------
    -- Primitive actions  (no tactical regions)
    -- -----------------------------------------------------------------------------

    function stop(reason)
        return {action = "stop", reason = reason}
    end

    function chase_ball(reason)
        local ball_pos = ball_position()
        local ball_vel = ball_velocity()
        local ball_speed = math.sqrt(ball_vel.x * ball_vel.x + ball_vel.z * ball_vel.z)

        local target = ball_pos
        if ball_speed > 0 then
            local t_est = math.min(distance(my_position(), ball_pos) / AVG_PLAYER_SPEED, MAX_LEAD_TIME)
            if ball_owner() == nil then
                -- Half the stopping time is the midpoint of the constant-deceleration path.
                local t_stop_half = 0.5 * ball_speed / BALL_FRICTION
                t_est = math.min(t_est, t_stop_half)
            end
            target = clamp_to_field({
                x = ball_pos.x + ball_vel.x * t_est,
                z = ball_pos.z + ball_vel.z * t_est,
            }, 0.0)
        end

        return {
            action = "run",
            target_type = "point",
            target = {x = target.x, z = target.z, y = 0},
            reason = compose_reason(reason, "chase_ball"),
        }
    end

    -- Returns a Run decision targeting a position clamped to the field, a grid region, or the
    -- metric center of a named zone.
    function run_to(target, reason)
        if target.from ~= nil then
            return {
                action = "run",
                target_type = "region",
                target = {from = target.from, to = target.to},
                reason = compose_reason(reason, "run_to_region:" .. target.from .. "-" .. target.to)
            }
        end

        local point
        local builtin
        if target.min_x ~= nil then
            point = {x = (target.min_x + target.max_x) / 2, z = (target.min_z + target.max_z) / 2}
            builtin = string.format("run_to_area(%.1f,%.1f)", point.x, point.z)
        else
            point = clamp_to_field(target, 0.0)
            builtin = string.format("run_to_position(%.1f,%.1f)", point.x, point.z)
        end

        return {
            action = "run",
            target_type = "point",
            target = {x = point.x, z = point.z, y = 0},
            reason = compose_reason(reason, builtin),
        }
    end

    -- Returns a Kick decision at the pass reference speed aimed at a position clamped to the
    -- field, the metric center of a grid region, or the metric center of a named zone.
    function kick_to(target, reason)
        if target.from ~= nil then
            local bounds = region_bounds(target)
            local center = {x = (bounds.min_x + bounds.max_x) / 2, z = (bounds.min_z + bounds.max_z) / 2}
            return kick_to_position(center, PASS_SPEED,
                compose_reason(reason, "kick_to_region:" .. target.from .. "-" .. target.to))
        end

        local point
        local builtin
        if target.min_x ~= nil then
            point = {x = (target.min_x + target.max_x) / 2, z = (target.min_z + target.max_z) / 2}
            builtin = string.format("kick_to_area(%.1f,%.1f)", point.x, point.z)
        else
            point = clamp_to_field(target, 0.0)
            builtin = string.format("kick_to_position(%.1f,%.1f)", point.x, point.z)
        end

        return kick_to_position(point, PASS_SPEED, compose_reason(reason, builtin))
    end

    -- Returns a Kick decision leading the teammate to where they will be when the ball arrives.
    function pass_to(player, reason)
        local number = pass_target_number(player)
        return pass_to_with_velocity(number, teammate_velocity(number), "pass_to_#", reason)
    end

    -- Returns a Kick decision leading the teammate one average player speed ahead of their position.
    function pass_ahead_to(player, reason)
        return pass_to_with_velocity(pass_target_number(player),
            {x = 0.0, z = AVG_PLAYER_SPEED}, "pass_ahead_to_#", reason)
    end

    -- Returns a Kick decision leading the teammate one average player speed behind their position.
    function pass_behind_to(player, reason)
        return pass_to_with_velocity(pass_target_number(player),
            {x = 0.0, z = -AVG_PLAYER_SPEED}, "pass_behind_to_#", reason)
    end

    -- Returns a Kick decision leading the teammate one average player speed to their left.
    function pass_left_to(player, reason)
        return pass_to_with_velocity(pass_target_number(player),
            {x = -AVG_PLAYER_SPEED, z = 0.0}, "pass_left_to_#", reason)
    end

    -- Returns a Kick decision leading the teammate one average player speed to their right.
    function pass_right_to(player, reason)
        return pass_to_with_velocity(pass_target_number(player),
            {x = AVG_PLAYER_SPEED, z = 0.0}, "pass_right_to_#", reason)
    end

    -- Returns a Kick decision aimed at the center of the opponent's goal.
    -- Works transparently for both teams: get_opponent_goal() handles coordinate perspective.
    function kick_to_opponent_goal(reason)
        local goal = get_opponent_goal()
        local target = {
            x = (goal.min_x + goal.max_x) / 2,
            z = (goal.min_z + goal.max_z) / 2,
        }
        local builtin = string.format("kick_to_goal(%.1f,%.1f)", target.x, target.z)
        return kick_to_position(target, GAME_DATA.physics.max_kick_speed, compose_reason(reason, builtin))
    end

    -- -----------------------------------------------------------------------------
    -- Tactical actions  (use my_tactical_positions() or tactical profile)
    -- -----------------------------------------------------------------------------

    -- Action: run to "start" tactical position
    function run_to_start_position(reason)
        local pos = my_tactical_positions()["start"]
        if pos == nil then return stop("no_start_position") end
        return run_to_tactical_position(pos, compose_reason(reason, "run_to_start_position"))
    end

    -- Action: run to "attack" tactical position
    function run_to_attack_position(reason)
        local pos = my_tactical_positions()["attack"]
        if pos == nil then return stop("no_attack_position") end
        return run_to_tactical_position(pos, compose_reason(reason, "run_to_attack_position"))
    end

    -- Action: run to "defence" tactical position
    function run_to_defence_position(reason)
        local pos = my_tactical_positions()["defence"]
        if pos == nil then return stop("no_defence_position") end
        return run_to_tactical_position(pos, compose_reason(reason, "run_to_defence_position"))
    end

    -- Action: stay on the goal line at defence Z, tracking ball X clamped to goal width.
    function default_goalkeeper_cover_position(reason)
        local defence = my_tactical_positions()["defence"]
        if defence == nil then return run_to_defence_position() end
        local goal = get_own_goal()
        local target_z = defence.z
        -- clamp ball X to goal post positions so keeper never steps outside
        local ball_x = ball_position().x
        local clamped_x = math.max(goal.min_x, math.min(goal.max_x, ball_x))
        return {
            action = "run",
            target_type = "point",
            target = {x = clamped_x, z = target_z, y = 0},
            reason = compose_reason(reason, "goalkeeper_cover")
        }
    end

    -- Temporary helper: pass to the nearest teammate at least 15 m away, otherwise shoot.
    function default_goalkeeper_with_ball(reason)
        local best = nil
        for player in order_by_distance_to_me_asc(teammates()) do
            if distance(my_position(), player) >= 15.0 then
                best = player
                break
            end
        end
        if best == nil then
            return kick_to_opponent_goal()
        end
        if is_kick_off() or is_goal_kick() then
            return pass_ahead_to(best, reason)
        end
        return pass_to(best, reason)
    end

    -- Restart default: pass to the nearest teammate (excluding me).
    function default_set_piece_kick(reason)
        local nearest = nil
        for player in order_by_distance_to_me_asc(teammates()) do
            nearest = player
            break
        end
        if nearest == nil then
            error("default_set_piece_kick: no teammates to pass to")
        end
        if is_kick_off() or is_goal_kick() then
            return pass_ahead_to(nearest, reason)
        end
        return pass_to(nearest, reason)
    end

    -- -----------------------------------------------------------------------------
    -- Decision dispatch
    -- -----------------------------------------------------------------------------

    -- Dispatcher for the current stage.
    -- Invokes the global handler for the classified state directly; there is no fallback chain.
    -- A missing handler is a script error; a handler returning nil means "no decision".
    function make_decision()
        local state
        if is_restart_stage() then
            state = "i_have_set_piece"
        elseif is_setup_stage() then
            if restart_team() == my_team_name() then
                state = "team_has_set_piece"
            else
                state = "opponent_has_set_piece"
            end
        elseif am_i_ball_owner() then
            state = "i_have_ball"
        elseif get_ball_owner_team() == "None" then
            state = "ball_is_free"
        elseif get_ball_owner_team() == my_team_name() then
            state = "team_has_ball"
        else
            state = "opponent_has_ball"
        end

        local handlers = {
            i_have_ball = i_have_ball,
            ball_is_free = ball_is_free,
            team_has_ball = team_has_ball,
            opponent_has_ball = opponent_has_ball,
            team_has_set_piece = team_has_set_piece,
            opponent_has_set_piece = opponent_has_set_piece,
            i_have_set_piece = i_have_set_piece,
        }
        local handler = handlers[state]
        if type(handler) ~= "function" then
            error("make_decision: missing handler '" .. state .. "'")
        end

        local decision = handler()
        if decision == nil then
            return stop("no decision")
        end
        return decision
    end
end
