-- Arsenal: shared helper functions for player reaction handlers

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
local SHOOTING_ZONE_FROM = "I27"
local SHOOTING_ZONE_TO   = "R40"

function defender_with_ball()
    for player in order_by_distance_to_me_asc(teammates({6, 7, 8})) do
        return pass_to(player)
    end
end

function midfielder_with_ball()
    for player in order_by_distance_to_me_asc(teammates({9, 10, 11})) do
        return pass_to(player)
    end
end

function forward_with_ball()
    if is_in_area(my_position(), region(SHOOTING_ZONE_FROM, SHOOTING_ZONE_TO)) then
        return kick_to_opponent_goal()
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
