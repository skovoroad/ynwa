block press_or_attack
    if is_among_closest_to_ball(count = 3) then
        decision: chase_ball
    end if
    decision: run_to attack_position
end block

block press_or_defend
    if is_among_closest_to_ball(count = 3) then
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

block nonforward_with_ball
    let forwards = teammates[10, 11]
    for p in forwards
    where
        is_ahead(pos = p, of = my_position)
    do
        decision: pass_to p
    end for
    if my_position in opponent_penalty_area then
        decision: shoot_to_goal
    end if
    decision: run_to opponent_penalty_area
end block

block forward_with_ball
    if my_position in opponent_penalty_area then
        decision: shoot_to_goal
    end if
    decision: run_to opponent_penalty_area
end block
