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

    -- Action: run to center of a region object {min_x, max_x, min_z, max_z}.
    local function run_to_region_obj(r, reason)
        return {action="run", target_type="point",
                target={x=(r.min_x+r.max_x)/2, z=(r.min_z+r.max_z)/2, y=0},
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

    -- Kick decision leading teammate `number` by `vel` (m/s) during the estimated flight time.
    local function pass_to_with_velocity(number, vel, builtin_prefix, reason)
        local tm_pos = teammate_position(number)
        local d = distance(my_position(), tm_pos)
        local t_est = math.min(d / pass_estimate_speed(d), MAX_LEAD_TIME)
        local target = clamp_to_field({
            x = tm_pos.x + vel.x * t_est,
            z = tm_pos.z + vel.z * t_est,
        }, PASS_FIELD_MARGIN)
        return kick_to_position(target, PASS_SPEED, compose_reason(reason, builtin_prefix .. number))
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

    -- Calculate distance between two positions (2D, ignoring Y)
    function distance(pos1, pos2)
        local dx = pos1.x - pos2.x
        local dz = pos1.z - pos2.z
        return math.sqrt(dx * dx + dz * dz)
    end

    -- Squad numbers are a provisional player identifier pending the DSL "player" type.
    function teammate_position(number)
        local tm = get_teammate_by_number(number)
        if tm == nil then error("unknown teammate number: " .. tostring(number)) end
        return tm.position
    end

    function opponent_position(number)
        local opp = get_opponent_by_number(number)
        if opp == nil then error("unknown opponent number: " .. tostring(number)) end
        return opp.position
    end

    -- Squad numbers of my teammates, excluding me.
    function teammate_numbers()
        local my_idx = my_index()
        local numbers = {}
        for _, tm in ipairs(get_teammates()) do
            if tm.index ~= my_idx then table.insert(numbers, tm.number) end
        end
        return numbers
    end

    -- Squad numbers of the opponents.
    function opponent_numbers()
        local numbers = {}
        for _, opp in ipairs(get_opponents()) do
            table.insert(numbers, opp.number)
        end
        return numbers
    end

    -- Number of teammates (including me) strictly closer than `radius` to `pos`.
    function count_teammates_around(pos, radius)
        local count = 0
        for _, tm in ipairs(get_teammates()) do
            if distance(tm.position, pos) < radius then
                count = count + 1
            end
        end
        return count
    end

    -- Number of opponents strictly closer than `radius` to `pos`.
    function count_opponents_around(pos, radius)
        local count = 0
        for _, opp in ipairs(get_opponents()) do
            if distance(opp.position, pos) < radius then
                count = count + 1
            end
        end
        return count
    end

    -- Position shifted `dist` meters toward the opponent goal line.
    function position_ahead(pos, dist)
        return offset_position(pos, 0.0, dist)
    end

    -- Position shifted `dist` meters toward the own goal line.
    function position_behind(pos, dist)
        return offset_position(pos, 0.0, -dist)
    end

    -- Position shifted `dist` meters toward the left touchline.
    function position_left(pos, dist)
        return offset_position(pos, -dist, 0.0)
    end

    -- Position shifted `dist` meters toward the right touchline.
    function position_right(pos, dist)
        return offset_position(pos, dist, 0.0)
    end

    -- -----------------------------------------------------------------------------
    -- Iterators
    -- -----------------------------------------------------------------------------

    -- Yields each number of the given squad-number list in order, one value per step.
    function each(numbers)
        local i = 0
        return function()
            i = i + 1
            return numbers[i]
        end
    end

    -- Yields teammate numbers ordered by ascending distance to me, preserving list order on ties.
    function order_by_distance_asc(numbers)
        local my_pos = my_position()
        local ordered = {}
        for i, number in ipairs(numbers) do
            ordered[i] = {number = number, key = distance(my_pos, teammate_position(number)), idx = i}
        end
        table.sort(ordered, function(a, b)
            if a.key ~= b.key then return a.key < b.key end
            return a.idx < b.idx
        end)
        local i = 0
        return function()
            i = i + 1
            local entry = ordered[i]
            if entry == nil then return nil end
            return entry.number
        end
    end

    -- -----------------------------------------------------------------------------
    -- Predicates
    -- -----------------------------------------------------------------------------

    -- Returns true when `pos` lies inside `area` (grid region or named zone). Interior max
    -- edges are exclusive so adjacent areas partition the pitch; the outer pitch boundary
    -- stays inclusive so touchline and goal-line positions belong to the containing area.
    function is_in_area(pos, area)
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

    -- Returns true if no opponent is strictly within FREE_PLAYER_RADIUS of the teammate.
    function is_teammate_free(number)
        return count_opponents_around(teammate_position(number), FREE_PLAYER_RADIUS) == 0
    end

    -- Returns true if no teammate (including me) is strictly within FREE_PLAYER_RADIUS of the opponent.
    function is_opponent_free(number)
        return count_teammates_around(opponent_position(number), FREE_PLAYER_RADIUS) == 0
    end

    -- "Ahead" means closer to the opponent goal line (larger Z).
    function is_teammate_ahead(number)
        return teammate_position(number).z > my_position().z + DIRECTION_TOLERANCE
    end

    function is_teammate_behind(number)
        return teammate_position(number).z < my_position().z - DIRECTION_TOLERANCE
    end

    -- "Left" means smaller X (X = 0 is the left wing).
    function is_teammate_left(number)
        return teammate_position(number).x < my_position().x - DIRECTION_TOLERANCE
    end

    function is_teammate_right(number)
        return teammate_position(number).x > my_position().x + DIRECTION_TOLERANCE
    end

    function is_opponent_ahead(number)
        return opponent_position(number).z > my_position().z + DIRECTION_TOLERANCE
    end

    function is_opponent_behind(number)
        return opponent_position(number).z < my_position().z - DIRECTION_TOLERANCE
    end

    function is_opponent_left(number)
        return opponent_position(number).x < my_position().x - DIRECTION_TOLERANCE
    end

    function is_opponent_right(number)
        return opponent_position(number).x > my_position().x + DIRECTION_TOLERANCE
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
    function pass_to(number, reason)
        return pass_to_with_velocity(number, teammate_velocity(number), "pass_to_#", reason)
    end

    -- Returns a Kick decision leading the teammate one average player speed ahead of their position.
    function pass_ahead_to(number, reason)
        return pass_to_with_velocity(number, {x = 0.0, z = AVG_PLAYER_SPEED}, "pass_ahead_to_#", reason)
    end

    -- Returns a Kick decision leading the teammate one average player speed behind their position.
    function pass_behind_to(number, reason)
        return pass_to_with_velocity(number, {x = 0.0, z = -AVG_PLAYER_SPEED}, "pass_behind_to_#", reason)
    end

    -- Returns a Kick decision leading the teammate one average player speed to their left.
    function pass_left_to(number, reason)
        return pass_to_with_velocity(number, {x = -AVG_PLAYER_SPEED, z = 0.0}, "pass_left_to_#", reason)
    end

    -- Returns a Kick decision leading the teammate one average player speed to their right.
    function pass_right_to(number, reason)
        return pass_to_with_velocity(number, {x = AVG_PLAYER_SPEED, z = 0.0}, "pass_right_to_#", reason)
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
    -- Tactical actions  (use my_regions() or tactical profile)
    -- -----------------------------------------------------------------------------

    -- Action: run to center of "start" region
    function run_to_start_position(reason)
        local pos = my_regions()["start"]
        if pos == nil then return stop("no_start_position") end
        return run_to_region_obj(pos, compose_reason(reason, "run_to_start_position"))
    end

    -- Action: run to center of "attack" region
    function run_to_attack_position(reason)
        local pos = my_regions()["attack"]
        if pos == nil then return stop("no_attack_position") end
        return run_to_region_obj(pos, compose_reason(reason, "run_to_attack_position"))
    end

    -- Action: run to center of "defence" region
    function run_to_defence_position(reason)
        local pos = my_regions()["defence"]
        if pos == nil then return stop("no_defence_position") end
        return run_to_region_obj(pos, compose_reason(reason, "run_to_defence_position"))
    end

    -- Action: stay on the goal line at defence Z, tracking ball X clamped to goal width.
    function default_goalkeeper_cover_position(reason)
        local defence = my_regions()["defence"]
        if defence == nil then return run_to_defence_position() end
        local goal = get_own_goal()
        local target_z = (defence.min_z + defence.max_z) / 2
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
        local my_pos = my_position()
        local best_number, best_distance = nil, math.huge
        for _, tm in ipairs(get_teammates()) do
            local d = distance(my_pos, tm.position)
            if d >= 15.0 and d < best_distance then
                best_distance = d
                best_number = tm.number
            end
        end
        if best_number == nil then
            return kick_to_opponent_goal()
        end
        if is_kick_off() or is_goal_kick() then
            return pass_ahead_to(best_number, reason)
        end
        return pass_to(best_number, reason)
    end

    -- Restart default: pass to the nearest teammate (excluding me).
    function default_set_piece_kick(reason)
        local nearest_number = nil
        for number in order_by_distance_asc(teammate_numbers()) do
            nearest_number = number
            break
        end
        if nearest_number == nil then
            error("default_set_piece_kick: no teammates to pass to")
        end
        if is_kick_off() or is_goal_kick() then
            return pass_ahead_to(nearest_number, reason)
        end
        return pass_to(nearest_number, reason)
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
