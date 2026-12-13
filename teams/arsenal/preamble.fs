let press_count = 3
let midfielders = teammates[6, 7, 8]
let forwards = teammates[9, 10, 11]
let shooting_zone = region I27:R40
block press_or_attack
    if is_among_closest_to_ball(count = press_count) then
        decision: chase_ball
    end if
    decision: run_to_attack_position
end block
block press_or_defend
    if is_among_closest_to_ball(count = press_count) then
        decision: chase_ball
    end if
    decision: run_to_defence_position
end block
block take_or_hold_attack
    if is_among_closest_to_ball(count = 1) then
        decision: run_to ball_position because "take set piece"
    end if
    decision: run_to_attack_position because "set-piece shape"
end block
block defender_with_ball
    for p in midfielders
    order by distance_to_me asc
    do
        decision: pass_to p
    end for
end block
block midfielder_with_ball
    for p in forwards
    order by distance_to_me asc
    do
        decision: pass_to p
    end for
end block
block forward_with_ball
    if my_position in shooting_zone then
        decision: kick_to_opponent_goal
    end if
    decision: run_to shooting_zone
end block
