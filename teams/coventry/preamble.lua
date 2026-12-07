-- Coventry: shared helper functions for player reaction handlers

-- Goalkeeper cover movement, shared by the goalkeeper's reaction handlers.
function goalkeeper_cover_position()
    if distance(my_position(), ball_position()) < 10 then
        return chase_ball("goalkeeper's jump")
    end
    if is_in_left_half(ball_position()) then
        return run_to_region("M1", "M2", "left side")
    end
    if is_in_right_half(ball_position()) then
        return run_to_region("N1", "N2", "right side")
    end
    return default_goalkeeper_cover_position()
end

function am_i_top3_closest_to_ball()
    local ball = ball_position()
    return count_teammates_around(ball, distance(my_position(), ball)) < 3
end

function am_i_nearest_to_ball()
    local ball = ball_position()
    return count_teammates_around(ball, distance(my_position(), ball)) < 1
end

function press_ball_or_defend()
    if am_i_top3_closest_to_ball() then
        return chase_ball()
    end
    return run_to_defence_position()
end

-- Setup: the closest teammate takes the set piece; everyone else holds attacking shape.
function take_or_hold_attack()
    local ball = ball_position()
    if count_teammates_around(ball, distance(my_position(), ball)) == 0 then
        return run_to_position(ball, "take set piece")
    end
    return run_to_attack_position("set-piece shape")
end

function defender_while_team_has_ball()
    if am_i_nearest_to_ball() then
        return chase_ball()
    end
    if is_ball_behind() then
        return run_to_defence_position()
    end
    return run_to_attack_position()
end

function midfielder_while_opponent_has_ball()
    if ball_is_in_region("E8", "V20") then
        return chase_ball("6/8 logic")
    end
    return press_ball_or_defend()
end

function pass_to_free_or_nearest(numbers)
    -- Intentionally written as loops to match the future DSL design: the priority-ordered
    -- `for player in teammates <numbers> [ if player free [ decision: pass to player ] ]`,
    -- then the same loop ordered by distance to me ascending.
    for player in each(numbers) do
        if is_teammate_free(player) then
            return pass_to(player)
        end
    end

    for player in order_by_distance_asc(numbers) do
        return pass_to(player)
    end
end

function center_back_with_ball()
    -- Intentionally written as a loop to match the future DSL design:
    -- `for player in teammates 6, 8, 7, 11 order by distance to me ascending
    --  [ if player free and player ahead [ decision: pass to player ] ]`.
    for player in order_by_distance_asc({6, 8, 7, 11}) do
        if is_teammate_free(player) and is_teammate_ahead(player) then
            return pass_to(player)
        end
    end
    return run_to_attack_position()
end

function pass_to_first_free_ahead(numbers)
    -- Intentionally written as a loop to match the future DSL design:
    -- `for player in teammates <numbers> [ if player free and player ahead [ decision: pass to player ] ]`.
    for player in each(numbers) do
        if is_teammate_free(player) and is_teammate_ahead(player) then
            return pass_to(player)
        end
    end
    return nil
end

function wide_midfielder_with_ball()
    local pass = pass_to_first_free_ahead({9, 10})
    if pass ~= nil then
        return pass
    end
    if is_in_opponent_penalty_area() then
        return kick_to_opponent_goal()
    end
    return run_to_opponent_penalty_area()
end

function central_midfielder_with_ball()
    local pass = pass_to_first_free_ahead({9, 10})
    if pass == nil then
        pass = pass_to_first_free_ahead({7, 11})
    end
    if pass ~= nil then
        return pass
    end
    if is_in_opponent_penalty_area() then
        return kick_to_opponent_goal()
    end
    return run_to_attack_position("experimental")
end

function forward_with_ball()
    if is_in_opponent_penalty_area() then
        return kick_to_opponent_goal()
    end
    return run_to_opponent_penalty_area()
end
