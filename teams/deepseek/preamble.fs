# DeepSeek FC shared tactics.
# Read-only literal constants and reusable blocks for all outfield players.

let press_distance = 14
let shooting_zone = region H29:Y40
let midfield_shooting_zone = region I31:Y40
let all_outfield = teammates[2, 3, 4, 5, 6, 7, 8, 9, 10, 11]
let midfielders = teammates[6, 7, 8, 9]
let forwards = teammates[10, 11]
let wide_players = teammates[2, 5, 6, 9]

# --- Passing and shooting helpers (fall through when no option is found) ---

block try_shoot
    if my_position in opponent_penalty_area then
        decision: shoot_to_goal because "inside the box"
    end if
    if my_position in shooting_zone then
        decision: shoot_to_goal because "shooting range"
    end if
end block

block try_shoot_mid
    if my_position in opponent_penalty_area then
        decision: shoot_to_goal because "midfielder inside the box"
    end if
    if my_position in midfield_shooting_zone then
        decision: shoot_to_goal because "midfield shot"
    end if
end block

block try_forward_pass
    for p in forwards
    where is_free(player = p) and is_ahead(pos = p, of = my_position)
    order by distance_to_opponent_goal asc
    do
        decision: pass_to p because "release forward"
    end for
    for p in midfielders
    where is_free(player = p) and is_ahead(pos = p, of = my_position)
    order by distance_to_opponent_goal asc
    do
        decision: pass_to p because "advance to midfielder"
    end for
end block

block try_safe_pass
    for p in all_outfield
    where is_free(player = p)
    order by distance_to_me asc
    do
        decision: pass_to p because "safe pass to open teammate"
    end for
end block

block try_switch
    for p in wide_players
    where is_free(player = p)
    order by distance_to_me desc
    do
        if distance(from = my_position, to = p) > 20 then
            decision: pass_to p because "switch play"
        end if
    end for
end block

block dribble_forward
    let target = position_ahead(pos = my_position, dist = 12)
    if count_opponents_around(pos = target, radius = 4) == 0 then
        decision: kick_to target because "dribble into space"
    end if
end block

# --- Ball-carrier behavior by role ---

block forward_with_ball
    use try_shoot
    use try_forward_pass
    use dribble_forward
    use try_safe_pass
    decision: shoot_to_goal because "forward goes for goal"
end block

block midfielder_with_ball
    use try_shoot_mid
    use try_forward_pass
    use dribble_forward
    use try_safe_pass
    decision: kick_to position_ahead(pos = my_position, dist = 20) because "midfield clear"
end block

block defender_with_ball
    use try_forward_pass
    use try_switch
    if count_opponents_around(pos = my_position, radius = 3) > 0 then
        use try_safe_pass
    end if
    use dribble_forward
    use try_safe_pass
    decision: kick_to position_ahead(pos = my_position, dist = 30) because "defensive clearance"
end block

# --- Open-play reactions ---

block ball_free
    if is_among_closest_to_ball(count = 1) then
        decision: chase_ball because "closest to loose ball"
    end if
    if distance(from = my_position, to = ball_position) < 8 then
        decision: chase_ball because "loose ball nearby"
    end if
    decision: run_to basic_position because "hold shape"
end block

block support_attack_forward
    decision: run_to attack_position because "get into scoring position"
end block

block support_attack_midfielder
    decision: run_to attack_position because "support the attack"
end block

block support_attack_defender
    if ball_position in opponent_half then
        decision: run_to attack_position because "push up with the attack"
    end if
    decision: run_to basic_position because "hold defensive base"
end block

block press_or_defend
    if is_among_closest_to_ball(count = 3) then
        if distance(from = my_position, to = ball_position) < press_distance then
            decision: chase_ball because "press ball carrier"
        end if
    end if
    decision: run_to defence_position because "defensive shape"
end block

# --- Set pieces ---

block team_throw_in
    if is_among_closest_to_ball(count = 1) then
        decision: run_to ball_position because "take throw-in"
    end if
    if ball_position in own_half then
        decision: run_to basic_position because "safe throw-in shape"
    end if
    decision: run_to attack_position because "attacking throw-in shape"
end block

block opponent_throw_in
    if ball_position in own_half then
        decision: run_to defence_position because "defend throw-in"
    end if
    decision: run_to basic_position because "hold shape"
end block

block take_set_piece
    if is_kick_off then
        decision: default_set_piece_kick because "kick off"
    end if
    if is_corner then
        use take_corner
    end if
    if is_throw_in then
        use take_throw_in
    end if
    decision: default_set_piece_kick because "release set piece"
end block

block take_corner
    for p in teammates[3, 4, 7, 8, 10, 11, 5, 2]
    where is_free(player = p) and p in opponent_penalty_area
    order by distance_to_opponent_goal asc
    do
        decision: pass_to p because "corner to box"
    end for
    decision: kick_to opponent_penalty_area because "corner into danger zone"
end block

block take_throw_in
    for p in forwards
    where is_free(player = p) and is_ahead(pos = p, of = my_position)
    order by distance_to_me asc
    do
        decision: pass_to p because "throw-in to forward"
    end for
    for p in midfielders
    where is_free(player = p) and is_ahead(pos = p, of = my_position)
    order by distance_to_me asc
    do
        decision: pass_to p because "throw-in to midfielder"
    end for
    decision: kick_to position_ahead(pos = ball_position, dist = 20) because "throw-in down the line"
end block
