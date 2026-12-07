-- Bournemouth: shared helper functions for player reaction handlers

-- Returns true if this player is among the 3 closest teammates to the ball
function am_i_top3_closest_to_ball()
    local ball = ball_position()
    return count_teammates_around(ball, distance(my_position(), ball)) < 3
end

-- Action: chase ball if in top-3 closest, otherwise run to attack position
function press_or_attack()
    return am_i_top3_closest_to_ball() and chase_ball() or run_to_attack_position()
end

-- Action: chase ball if in top-3 closest, otherwise run to defence position
function press_or_defend()
    return am_i_top3_closest_to_ball() and chase_ball() or run_to_defence_position()
end

function nonforward_with_ball()
    -- Pass to the first forward ahead of me. Intentionally written as a loop to match the
    -- future DSL design: `for player in teammates 10, 11 [ if player ahead [ decision: pass to player ] ]`.
    for player in each({10, 11}) do
        if is_teammate_ahead(player) then
            return pass_to(player)
        end
    end

    -- I'm ahead: push into penalty area or shoot
    if is_in_opponent_penalty_area() then
        return kick_to_opponent_goal()
    end
    return run_to_opponent_penalty_area()
end

function forward_with_ball()
    -- Shoot in the opponent penalty area; otherwise carry the ball into it.
    if is_in_opponent_penalty_area() then
        return kick_to_opponent_goal()
    end
    return run_to_opponent_penalty_area()
end

-- Setup: the closest teammate takes the set piece; everyone else holds attacking shape.
function take_or_hold_attack()
    local ball = ball_position()
    if count_teammates_around(ball, distance(my_position(), ball)) == 0 then
        return run_to_position(ball, "take set piece")
    end
    return run_to_attack_position("set-piece shape")
end
