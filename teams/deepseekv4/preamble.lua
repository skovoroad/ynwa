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

-- True when I am (one of) the teammate(s) closest to the ball.
function am_closest_to_ball()
    local b = ball_position()
    local dme = distance(b, my_position())
    for t in each(teammate_numbers()) do
        if distance(b, teammate_position(t)) < dme then
            return false
        end
    end
    return true
end

-- Default outfield handler when carrying the ball: shoot in the box,
-- otherwise pass progressively or keep possession.
function outfield_with_ball()
    if is_in_opponent_penalty_area() then
        return kick_to_opponent_goal("shoot in box")
    end
    for t in order_by_distance_asc(teammate_numbers()) do
        if is_teammate_free(t) and is_teammate_ahead(t) then
            return pass_to(t, "progressive pass")
        end
    end
    for t in order_by_distance_asc(teammate_numbers()) do
        if is_teammate_free(t) then
            return pass_to(t, "keep possession")
        end
    end
    return kick_to_opponent_goal("clear forward")
end

-- More direct handling for the two forwards.
function forward_with_ball()
    if is_in_opponent_penalty_area() then
        return kick_to_opponent_goal("shoot in box")
    end
    for t in order_by_distance_asc(teammate_numbers()) do
        if is_teammate_free(t) and is_teammate_ahead(t) then
            return pass_to(t, "release")
        end
    end
    if count_opponents_around(my_position(), 6) > 0 then
        for t in order_by_distance_asc(teammate_numbers()) do
            if is_teammate_free(t) then
                return pass_to(t, "lay off")
            end
        end
    end
    return kick_to_opponent_goal("shoot")
end

-- Without the ball: press if nearest to it, otherwise recover shape.
function press_or_cover()
    if am_closest_to_ball() then
        return chase_ball("press")
    end
    return run_to_defence_position("recover shape")
end

-- Loose ball: nearest teammate chases, others support or drop back.
function win_or_support()
    if am_closest_to_ball() then
        return chase_ball("win loose ball")
    end
    if is_ball_behind() then
        return run_to_defence_position("drop back")
    end
    return run_to_attack_position("support attack")
end

-- Setup: the closest teammate takes the set piece; everyone else holds attacking shape.
function take_or_hold_attack()
    local ball = ball_position()
    if count_teammates_around(ball, distance(my_position(), ball)) == 0 then
        return run_to_position(ball, "take set piece")
    end
    return run_to_attack_position("set-piece shape")
end

-- Default handlers shared by every outfield player.
team_play = {
    i_have_set_piece   = default_set_piece_kick,
    i_have_ball       = outfield_with_ball,
    ball_is_free      = win_or_support,
    team_has_ball     = run_to_attack_position,
    opponent_has_ball = press_or_cover,
    team_has_set_piece = take_or_hold_attack,
    opponent_has_set_piece = run_to_defence_position,
}
