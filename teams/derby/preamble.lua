-- Derby: shared helper functions for player reaction handlers

-- Action: chase ball if in top-3 closest, otherwise run to attack position
function press_or_attack()
    return is_among_closest_to_ball(3) and chase_ball() or run_to_attack_position()
end

-- Action: chase ball if in top-3 closest, otherwise run to defence position
function press_or_defend()
    return is_among_closest_to_ball(3) and chase_ball() or run_to_defence_position()
end

-- Shooting zone: slightly deeper than penalty_area_b, slightly narrower.
-- I=col9, R=col18 (penalty spans cols 2-25); row 27 is ~3 rows deeper than penalty start (row 34 in 26×40).
local SHOOTING_ZONE_FROM = "I32"
local SHOOTING_ZONE_TO   = "R40"

function defender_with_ball()
    for player in order_by_distance_to_me_asc(teammates({6, 7, 8})) do
        if is_ahead(player) then
            return pass_to(player)
        end
    end
    for player in order_by_distance_to_me_asc(teammates({6, 7, 8})) do
        return pass_to(player)
    end
end

function midfielder_with_ball()
    for player in order_by_distance_to_me_asc(teammates({9, 10, 11})) do
        if is_ahead(player) then
            return pass_to(player)
        end
    end
    for player in order_by_distance_to_me_asc(teammates({9, 10, 11})) do
        return pass_to(player)
    end
end

function midfielder_without_ball()
    if distance(my_position(), ball_position()) < 10 then
         return chase_ball("midfielder_without_ball")
    else
         return run_to_defence_position("midfielder_without_ball")
    end
end

function forward_with_ball()
    if is_in_area(my_position(), region(SHOOTING_ZONE_FROM, SHOOTING_ZONE_TO)) then
        return kick_to_opponent_goal()
    end

    if count_opponents_around(my_position(), 5) > 0 then
        -- Pass to the first free teammate among the forwards except me.
        -- Intentionally written as a loop to match the future DSL design:
        -- `for player in teammates 9, 10, 11 [ if player is not me and player free [ decision: pass to player ] ]`.
        for player in each(teammates({9, 10, 11})) do
            if is_free(player) then
                return pass_to(player, "pass to " .. player.number)
            end
        end
    end

    return run_to(region(SHOOTING_ZONE_FROM, SHOOTING_ZONE_TO))
end

-- Setup: the closest teammate takes the set piece; everyone else holds attacking shape.
function take_or_hold_attack()
    local ball = ball_position()
    if is_among_closest_to_ball(1) then
        return run_to(ball, "take set piece")
    end
    return run_to_attack_position("set-piece shape")
end
