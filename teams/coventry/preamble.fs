# common begavior
block press_ball_or_defend
    let d = distance(from = my_position, to = ball_position)
    if d < 15 then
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

block defencer_while_team_has_ball
    if is_among_closest_to_ball(count = 1) then
        decision: chase_ball
    end if
    if is_behind(pos = ball, of = my_position) then
        decision: run_to defence_position
    end if
    decision: run_to attack_position
end block

block midfielder_while_opponent_has_ball
    let target_region = region E8:V20
    if ball_position in target_region then
        decision: chase_ball because "6/8 logic"
    end if
    use press_ball_or_defend
end block

block pass_to_free_or_nearest_attackers
    let targets = teammates[9, 10, 7, 11]
    for p in targets
    where
        is_free(player = p)
    do
        decision: pass_to p
    end for
    for p in targets
    order by distance_to_me asc
    do
        decision: pass_to p
    end for
end block

block center_back_with_ball
    let targets = teammates[6, 8, 7, 11]
    for p in targets
    order by distance_to_me asc
    where
        is_free(player = p) and is_ahead(pos = p, of = my_position)
    do
        decision: pass_to p
    end for
    decision: run_to attack_position
end block

block pass_to_first_free_forward_ahead
    let targets = teammates[9, 10]
    for p in targets
    where
        is_free(player = p) and is_ahead(pos = p, of = my_position)
    do
        decision: pass_to p
    end for
end block

block pass_to_first_free_midfielder_ahead
    let targets = teammates[7, 11]
    for p in targets
    where
        is_free(player = p) and is_ahead(pos = p, of = my_position)
    do
        decision: pass_to p
    end for
end block

block wide_midfielder_with_ball
    use pass_to_first_free_forward_ahead
    if my_position in opponent_penalty_area then
        decision: shoot_to_goal
    end if
    decision: run_to opponent_penalty_area
end block

block central_midfielder_with_ball
    use pass_to_first_free_forward_ahead
    use pass_to_first_free_midfielder_ahead
    if my_position in opponent_penalty_area then
        decision: shoot_to_goal
    end if
    decision: run_to opponent_penalty_area because "experimental"
end block

block forward_with_ball
    if my_position in opponent_penalty_area then
        decision: shoot_to_goal
    end if
    decision: run_to opponent_penalty_area
end block
