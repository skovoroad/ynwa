let press_count = 3
let midfielders = teammates[6, 7, 8]
let forwards = teammates[9, 10, 11]
let shooting_zone = region I32:R40

block press_or_attack
    if is_among_closest_to_ball(count = press_count) then
        decision: chase_ball
    end if
    decision: run_to attack_position
end block

block press_or_defend
    if is_among_closest_to_ball(count = press_count) then
        decision: chase_ball
    end if
    decision: run_to defence_position
end block

block take_or_hold_basic
    if is_among_closest_to_ball(count = 1) then
        decision: run_to ball_position because "take set piece"
    end if
    decision: run_to basic_position because "set-piece shape"
end block

block defender_with_ball
    for p in midfielders
    order by distance_to_me asc
    where
        is_ahead(pos = p, of = my_position)
    do
        decision: pass_to p
    end for
    for p in midfielders
    order by distance_to_me asc
    do
        decision: pass_to p
    end for
end block

block midfielder_with_ball
    for p in forwards
    order by distance_to_me asc
    where
        is_ahead(pos = p, of = my_position)
    do
        decision: pass_to p
    end for
    for p in forwards
    order by distance_to_me asc
    do
        decision: pass_to p
    end for
end block

block midfielder_without_ball
    if distance(from = my_position, to = ball_position) < 10 then
        decision: chase_ball because "midfielder_without_ball"
    else
        decision: run_to defence_position because "midfielder_without_ball"
    end if
end block

block forward_with_ball
    if my_position in shooting_zone then
        decision: shoot_to_goal
    end if
    if count_opponents_around(pos = my_position, radius = 5) > 0 then
        for p in forwards
        where
            is_free(player = p)
        do
            decision: pass_to p
        end for
    end if
    decision: run_to shooting_zone
end block
