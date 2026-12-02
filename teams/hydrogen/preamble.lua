-- Pre-configured goalkeeper behavior. Do not modify.
goalkeeper_play = {
    i_have_set_piece   = default_goalkeeper_with_ball,
    i_have_ball       = default_goalkeeper_with_ball,
    ball_is_free      = default_goalkeeper_cover_position,
    team_has_ball     = run_to_defence_position,
    opponent_has_ball = default_goalkeeper_cover_position,
    team_has_set_piece = run_to_defence_position,
    opponent_has_set_piece = default_goalkeeper_cover_position,
}

-- Count how many outfield teammates are strictly closer to target_pos than I am.
local function count_closer_outfield_teammates(target_pos)
    local my_dist = distance(my_position(), target_pos)
    local closer = 0
    for t in each(teammate_numbers()) do
        if t ~= 1 then
            if distance(teammate_position(t), target_pos) < my_dist then
                closer = closer + 1
            end
        end
    end
    return closer
end

-- Find the highest-priority teammate ahead of me who is free and within passing range.
local function find_forward_pass(min_dist, max_dist, require_free)
    local me = my_position()
    for t in each({10, 11, 6, 9, 7, 8, 2, 5, 3, 4}) do
        local t_pos = teammate_position(t)
        local d = distance(me, t_pos)
        if d >= min_dist and d <= max_dist and is_teammate_ahead(t) then
            if require_free then
                if is_teammate_free(t) then
                    return t
                end
            else
                if count_opponents_around(t_pos, 3.0) == 0 then
                    return t
                end
            end
        end
    end
    return nil
end

-- Find a safe outfield teammate (any direction) when under pressure.
local function find_safe_pass(min_dist, max_dist)
    local me = my_position()
    for t in each({7, 8, 6, 9, 10, 11, 2, 5, 3, 4}) do
        local t_pos = teammate_position(t)
        local d = distance(me, t_pos)
        if d >= min_dist and d <= max_dist then
            if is_teammate_free(t) or count_opponents_around(t_pos, 3.5) == 0 then
                return t
            end
        end
    end
    return nil
end

-- Shared shooting and cutback logic near the opponent goal.
local function try_finish_or_cutback()
    local me = my_position()
    if is_in_opponent_penalty_area() then
        return kick_to_opponent_goal("shoot in penalty area")
    end
    if is_in_region("H31", "S40") and count_opponents_around(me, 3.0) == 0 then
        return kick_to_opponent_goal("shoot from edge of box")
    end
    if is_in_region("A34", "Z40") then
        for t in each({10, 11, 7, 8, 6, 9}) do
            local t_pos = teammate_position(t)
            local d = distance(me, t_pos)
            if d >= 5.0 and d <= 32.0 and is_teammate_free(t) then
                return pass_to(t, "cutback cross into box")
            end
        end
        return kick_to_opponent_goal("angled shot or cross")
    end
    return nil
end

local function forward_with_ball()
    local finish = try_finish_or_cutback()
    if finish ~= nil then
        return finish
    end

    local me = my_position()
    local under_pressure = count_opponents_around(me, 5.0) > 0

    local fwd_target = find_forward_pass(7.0, 36.0, true)
    if fwd_target ~= nil then
        return pass_to(fwd_target, "forward pass to open attacker")
    end

    if under_pressure then
        local safe_target = find_safe_pass(6.0, 30.0)
        if safe_target ~= nil then
            return pass_to(safe_target, "layoff under pressure")
        end
        if is_in_region("H26", "S40") then
            return kick_to_opponent_goal("shot under pressure")
        end
    end

    return run_to_opponent_penalty_area("dribble toward goal")
end

local function midfielder_with_ball()
    local finish = try_finish_or_cutback()
    if finish ~= nil then
        return finish
    end

    local me = my_position()
    local under_pressure = count_opponents_around(me, 5.5) > 0

    local fwd_target = find_forward_pass(7.0, 38.0, true)
    if fwd_target ~= nil then
        return pass_to(fwd_target, "progressive pass forward")
    end

    if under_pressure then
        local safe_target = find_safe_pass(6.0, 32.0)
        if safe_target ~= nil then
            return pass_to(safe_target, "recycle possession")
        end
        if is_in_region("A1", "Z14") then
            return kick_to_opponent_goal("clear under pressure")
        end
    end

    if is_in_region("A1", "Z20") then
        return run_to_attack_position("carry into midfield")
    end
    return run_to_opponent_penalty_area("drive toward box")
end

local function defender_with_ball()
    local finish = try_finish_or_cutback()
    if finish ~= nil then
        return finish
    end

    local me = my_position()
    local under_pressure = count_opponents_around(me, 6.0) > 0

    local fwd_target = find_forward_pass(8.0, 38.0, true)
    if fwd_target ~= nil then
        return pass_to(fwd_target, "pass out from back")
    end

    if under_pressure then
        local safe_target = find_safe_pass(6.0, 32.0)
        if safe_target ~= nil then
            return pass_to(safe_target, "safe defensive pass")
        end
        if is_in_region("A1", "Z15") then
            return kick_to_opponent_goal("clear danger")
        end
    end

    if is_in_region("A1", "Z18") then
        local outlet = find_forward_pass(8.0, 40.0, false)
        if outlet ~= nil then
            return pass_to(outlet, "direct ball to attacker")
        end
    end

    return run_to_attack_position("carry ball forward")
end

local function handle_ball_is_free()
    local ball = ball_position()
    local closer = count_closer_outfield_teammates(ball)
    if closer == 0 then
        return chase_ball("closest to loose ball")
    end
    if closer == 1 and distance(my_position(), ball) < 10.0 and count_opponents_around(ball, 5.0) > 0 then
        return chase_ball("contest loose ball")
    end
    if is_in_region("A21", "Z40") and is_ball_ahead() then
        return run_to_attack_position("hold attacking shape")
    end
    return run_to_defence_position("hold defensive shape")
end

local function team_has_ball_support()
    local ball = ball_position()
    if ball_owner_number() == nil then
        if count_closer_outfield_teammates(ball) == 0 then
            return chase_ball("receive pass")
        end
    end
    return run_to_attack_position("support possession")
end

local function forward_team_has_ball()
    local ball = ball_position()
    if ball_owner_number() == nil then
        if count_closer_outfield_teammates(ball) == 0 then
            return chase_ball("receive through ball")
        end
    end
    local me = my_position()
    if is_in_opponent_penalty_area() then
        return run_to_attack_position("find space in box")
    end
    if is_in_region("A22", "Z40") and distance(me, ball) < 28.0 and count_opponents_around(me, 4.0) > 0 then
        return run_to_opponent_penalty_area("make run into box")
    end
    return run_to_attack_position("attacking position")
end

local function handle_opponent_has_ball()
    local me = my_position()
    local ball = ball_position()
    local closer = count_closer_outfield_teammates(ball)
    if closer == 0 then
        return chase_ball("press ball carrier")
    end
    if closer == 1 and distance(me, ball) < 13.0 and (is_ball_behind() or is_in_region("A1", "Z16")) then
        return chase_ball("double press in danger zone")
    end
    return run_to_defence_position("hold defensive block")
end

-- Role tables for outfield players.
defender_play = {
    i_have_ball       = defender_with_ball,
    ball_is_free      = handle_ball_is_free,
    team_has_ball     = team_has_ball_support,
    opponent_has_ball = handle_opponent_has_ball,
}

midfielder_play = {
    i_have_ball       = midfielder_with_ball,
    ball_is_free      = handle_ball_is_free,
    team_has_ball     = team_has_ball_support,
    opponent_has_ball = handle_opponent_has_ball,
}

winger_play = {
    i_have_ball       = forward_with_ball,
    ball_is_free      = handle_ball_is_free,
    team_has_ball     = team_has_ball_support,
    opponent_has_ball = handle_opponent_has_ball,
}

forward_play = {
    i_have_ball       = forward_with_ball,
    ball_is_free      = handle_ball_is_free,
    team_has_ball     = forward_team_has_ball,
    opponent_has_ball = handle_opponent_has_ball,
}

-- Setup: the closest teammate takes the set piece; everyone else holds attacking shape.
local function take_or_hold_attack()
    local ball = ball_position()
    if count_teammates_around(ball, distance(my_position(), ball)) == 0 then
        return run_to_position(ball, "take set piece")
    end
    return run_to_attack_position("set-piece shape")
end

-- Team-level default behavior for all four possession states.
team_play = {
    i_have_set_piece   = default_set_piece_kick,
    i_have_ball       = midfielder_with_ball,
    ball_is_free      = handle_ball_is_free,
    team_has_ball     = team_has_ball_support,
    opponent_has_ball = handle_opponent_has_ball,
    team_has_set_piece = take_or_hold_attack,
    opponent_has_set_piece = run_to_defence_position,
}
