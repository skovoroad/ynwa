# Neon FC — Dynamic 4-2-3-1 / 4-2-4 Gegenpress & Clinical Attack Tactic
# Shared constants and reusable tactical blocks.

# --- Pitch Zone Constants ---
let prime_shot_zone   = region J35:Q40
let dead_center_box   = region L35:O40
let tap_in_zone       = region L36:O39
let box_center_zone   = region I34:R40
let edge_shot_zone    = region J31:Q35
let final_third       = region A28:Z40
let through_ball_zone = region C20:X34
let own_danger_zone   = region C1:X12
let own_box_front     = region G1:T10
let left_wing_channel = region A24:H39
let right_wing_channel = region S24:Z39
let goal_target       = region L38:O39
let cross_target_zone = region K36:P38
let left_clear_zone   = region D25:G29
let right_clear_zone  = region T25:W29
let left_back_post    = region I35:K38
let right_back_post   = region P35:R38

# ============================================================================
# ON-THE-BALL BUILDING BLOCKS (fall-through composition)
# ============================================================================

# Immediate clinical finishing inside prime central zones
block try_immediate_shot
    if my_position in prime_shot_zone then
        if my_position in dead_center_box or count_opponents_around(pos = my_position, radius = 4.5) > 0 then
            decision: shoot_to_goal because "clinical finish"
        end if
        for p in teammates[...]
        where p != teammate 1
          and p in tap_in_zone
          and is_free(player = p)
          and distance(from = my_position, to = p) >= 3
        order by distance_to_opponent_goal asc
        do
            decision: pass_to p because "square tap-in"
        end for
        decision: shoot_to_goal because "prime shot"
    end if

    if my_position in box_center_zone and count_opponents_around(pos = my_position, radius = 4.5) > 0 then
        decision: shoot_to_goal because "pressured box shot"
    end if
end block

# Killer passes: box cutbacks, through balls into space, and wing crosses
block try_killer_pass
    # 1. Free teammate inside the central penalty box
    for p in teammates[...]
    where p != teammate 1
      and p in box_center_zone
      and is_free(player = p)
      and distance(from = my_position, to = p) >= 4
      and distance(from = my_position, to = p) <= 28
    order by distance_to_opponent_goal asc
    do
        decision: pass_to p because "pass into box"
    end for

    # 2. Through ball into open space ahead of a running teammate
    for p in teammates[...]
    where p != teammate 1
      and p in through_ball_zone
      and is_ahead(pos = p, of = my_position)
      and is_free(player = p)
      and distance(from = my_position, to = p) >= 6
      and distance(from = my_position, to = p) <= 26
      and count_opponents_around(pos = position_ahead(pos = p, dist = 5), radius = 4.5) == 0
    order by distance_to_opponent_goal asc
    do
        decision: kick_to position_ahead(pos = p, dist = 5) because "through ball"
    end for

    # 3. Wing cross to a semi-open attacker in the box
    if my_position in left_wing_channel or my_position in right_wing_channel then
        for p in teammates[...]
        where p != teammate 1
          and p in box_center_zone
          and count_opponents_around(pos = p, radius = 3.5) == 0
          and distance(from = my_position, to = p) <= 30
        order by distance_to_opponent_goal asc
        do
            decision: pass_to p because "wing cross"
        end for
    end if
end block

# Escape pressing pressure cleanly; never lose possession in own danger zone
block try_escape_pressure
    if count_opponents_around(pos = my_position, radius = 5.5) > 0 then
        # Forward free pass first
        for p in teammates[...]
        where p != teammate 1
          and is_ahead(pos = p, of = my_position)
          and is_free(player = p)
          and distance(from = my_position, to = p) >= 5
          and distance(from = my_position, to = p) <= 28
        order by distance_to_opponent_goal asc
        do
            decision: pass_to p because "press escape forward"
        end for

        # Any free outfield teammate
        for p in teammates[...]
        where p != teammate 1
          and is_free(player = p)
          and distance(from = my_position, to = p) >= 5
          and distance(from = my_position, to = p) <= 26
        order by distance_to_opponent_goal asc
        do
            decision: pass_to p because "press escape safe"
        end for

        # Semi-open forward outlet
        for p in teammates[...]
        where p != teammate 1
          and is_ahead(pos = p, of = my_position)
          and count_opponents_around(pos = p, radius = 3.5) == 0
          and distance(from = my_position, to = p) >= 5
          and distance(from = my_position, to = p) <= 24
        order by distance_to_opponent_goal asc
        do
            decision: pass_to p because "quick outlet"
        end for

        # Emergency clearance if trapped near own goal
        if my_position in own_danger_zone then
            let clear_check_l = position_ahead(pos = position_left(pos = my_position, dist = 10), dist = 15)
            let clear_check_r = position_ahead(pos = position_right(pos = my_position, dist = 10), dist = 15)
            if count_opponents_around(pos = clear_check_l, radius = 10) <= count_opponents_around(pos = clear_check_r, radius = 10) then
                decision: kick_to left_clear_zone because "clear left"
            else
                decision: kick_to right_clear_zone because "clear right"
            end if
        end if
    end if
end block

# Progressive forward passing when unpressured
block try_progressive_pass
    # Prefer very open teammates ahead
    for p in teammates[...]
    where p != teammate 1
      and is_ahead(pos = p, of = my_position)
      and count_opponents_around(pos = p, radius = 6.5) == 0
      and distance(from = my_position, to = p) >= 6
      and distance(from = my_position, to = p) <= 28
    order by distance_to_opponent_goal asc
    do
        decision: pass_to p because "progressive pass"
    end for

    # Standard free teammate ahead
    for p in teammates[...]
    where p != teammate 1
      and is_ahead(pos = p, of = my_position)
      and is_free(player = p)
      and distance(from = my_position, to = p) >= 6
      and distance(from = my_position, to = p) <= 26
    order by distance_to_opponent_goal asc
    do
        decision: pass_to p because "forward pass"
    end for
end block

# Evasive dribbling toward goal (always terminates with a decision)
block smart_dribble_forward
    let ahead = position_ahead(pos = my_position, dist = 6)
    let diag_left = position_ahead(pos = position_left(pos = my_position, dist = 5), dist = 5)
    let diag_right = position_ahead(pos = position_right(pos = my_position, dist = 5), dist = 5)

    if my_position in final_third and count_opponents_around(pos = ahead, radius = 4) == 0 then
        decision: run_to goal_target because "drive at goal"
    end if

    if count_opponents_around(pos = ahead, radius = 4.5) == 0 then
        if my_position in opponent_half then
            decision: run_to goal_target because "carry toward goal"
        else
            decision: run_to ahead because "carry forward"
        end if
    end if

    let left_opp = count_opponents_around(pos = diag_left, radius = 4.5)
    let right_opp = count_opponents_around(pos = diag_right, radius = 4.5)

    if left_opp < right_opp then
        decision: run_to diag_left because "evade left"
    else if right_opp < left_opp then
        decision: run_to diag_right because "evade right"
    else if my_position in left_half then
        decision: run_to diag_right because "cut inside right"
    else
        decision: run_to diag_left because "cut inside left"
    end if
end block

# ============================================================================
# ROLE HANDLERS: I HAVE BALL
# ============================================================================

block defender_with_ball
    use try_immediate_shot
    use try_killer_pass
    use try_escape_pressure
    use try_progressive_pass

    if my_position in own_danger_zone then
        for p in teammates[...]
        where p != teammate 1
          and is_free(player = p)
          and distance(from = my_position, to = p) >= 5
          and distance(from = my_position, to = p) <= 26
        order by distance_to_opponent_goal asc
        do
            decision: pass_to p because "safe build-up"
        end for

        let clear_l = position_ahead(pos = position_left(pos = my_position, dist = 10), dist = 15)
        let clear_r = position_ahead(pos = position_right(pos = my_position, dist = 10), dist = 15)
        if count_opponents_around(pos = clear_l, radius = 10) <= count_opponents_around(pos = clear_r, radius = 10) then
            decision: kick_to left_clear_zone because "clear upfield left"
        else
            decision: kick_to right_clear_zone because "clear upfield right"
        end if
    end if

    use smart_dribble_forward
end block

block midfielder_with_ball
    use try_immediate_shot
    use try_killer_pass
    use try_escape_pressure

    if my_position in opponent_penalty_area or my_position in edge_shot_zone then
        decision: shoot_to_goal because "midfielder strike"
    end if

    if my_position in opponent_half and count_opponents_around(pos = position_ahead(pos = my_position, dist = 7), radius = 5) == 0 then
        use smart_dribble_forward
    end if

    use try_progressive_pass
    use smart_dribble_forward
end block

block forward_with_ball
    use try_immediate_shot
    use try_killer_pass

    if my_position in opponent_penalty_area then
        decision: shoot_to_goal because "striker finish"
    end if

    if my_position in edge_shot_zone and count_opponents_around(pos = my_position, radius = 5) > 0 then
        decision: shoot_to_goal because "edge of box strike"
    end if

    use try_escape_pressure

    if my_position in edge_shot_zone then
        decision: shoot_to_goal because "open edge shot"
    end if

    if count_opponents_around(pos = position_ahead(pos = my_position, dist = 6), radius = 4.5) == 0 then
        use smart_dribble_forward
    end if

    use try_progressive_pass
    use smart_dribble_forward
end block

# ============================================================================
# ROLE HANDLERS: TEAM HAS BALL (off-the-ball movement)
# ============================================================================

# Immediately sprint to collect a rolling pass in flight
block try_receive_rolling_pass
    if is_among_closest_to_ball(count = 1)
       and distance(from = my_position, to = ball_position) >= 2.5
       and count_teammates_around(pos = ball_position, radius = 2.5) == 0 then
        decision: chase_ball because "collect rolling pass"
    end if
end block

block center_back_attack
    use try_receive_rolling_pass

    if ball_position in opponent_half then
        decision: run_to attack_position because "push high line"
    else
        decision: run_to basic_position because "build-up anchor"
    end if
end block

block left_back_attack
    use try_receive_rolling_pass

    if ball_position in opponent_half then
        if ball_position in left_half then
            decision: run_to attack_position because "overlap left"
        else
            decision: run_to position_right(pos = basic_position, dist = 6) because "tuck in rest defence"
        end if
    else
        decision: run_to basic_position because "left build-up outlet"
    end if
end block

block right_back_attack
    use try_receive_rolling_pass

    if ball_position in opponent_half then
        if ball_position in right_half then
            decision: run_to attack_position because "overlap right"
        else
            decision: run_to position_left(pos = basic_position, dist = 6) because "tuck in rest defence"
        end if
    else
        decision: run_to basic_position because "right build-up outlet"
    end if
end block

block midfielder_attack
    use try_receive_rolling_pass

    if ball_position in final_third then
        decision: run_to attack_position because "edge of box support"
    end if

    if ball_position in opponent_half then
        if count_opponents_around(pos = attack_position, radius = 4.5) > 0 then
            let alt_left = position_left(pos = attack_position, dist = 5)
            let alt_right = position_right(pos = attack_position, dist = 5)
            if count_opponents_around(pos = alt_left, radius = 4.5) <= count_opponents_around(pos = alt_right, radius = 4.5) then
                decision: run_to alt_left because "find pocket left"
            else
                decision: run_to alt_right because "find pocket right"
            end if
        end if
        decision: run_to attack_position because "midfield support"
    end if

    if count_opponents_around(pos = basic_position, radius = 4.5) > 0 then
        decision: run_to position_ahead(pos = basic_position, dist = 5) because "show for build-up"
    end if
    decision: run_to basic_position because "midfield outlet"
end block

block left_winger_attack
    use try_receive_rolling_pass

    if ball_position in final_third then
        if ball_position in right_half then
            decision: run_to left_back_post because "attack back post"
        else
            decision: run_to attack_position because "stretch left wing"
        end if
    else if ball_position in opponent_half then
        decision: run_to attack_position because "push left channel"
    else
        decision: run_to basic_position because "left counter outlet"
    end if
end block

block right_winger_attack
    use try_receive_rolling_pass

    if ball_position in final_third then
        if ball_position in left_half then
            decision: run_to right_back_post because "attack back post"
        else
            decision: run_to attack_position because "stretch right wing"
        end if
    else if ball_position in opponent_half then
        decision: run_to attack_position because "push right channel"
    else
        decision: run_to basic_position because "right counter outlet"
    end if
end block

block forward_attack
    use try_receive_rolling_pass

    if ball_position in opponent_half then
        if count_opponents_around(pos = attack_position, radius = 4.5) > 0 then
            let pocket_l = position_left(pos = attack_position, dist = 5)
            let pocket_r = position_right(pos = attack_position, dist = 5)
            if count_opponents_around(pos = pocket_l, radius = 4.5) <= count_opponents_around(pos = pocket_r, radius = 4.5) then
                decision: run_to pocket_l because "peel off marker left"
            else
                decision: run_to pocket_r because "peel off marker right"
            end if
        end if
        decision: run_to attack_position because "attack box"
    else
        decision: run_to basic_position because "counter-attack spearhead"
    end if
end block

# ============================================================================
# ROLE HANDLERS: OPPONENT HAS BALL (pressing & compact block)
# ============================================================================

block try_press_ball
    if is_among_closest_to_ball(count = 1) then
        decision: chase_ball because "primary press"
    end if

    if is_among_closest_to_ball(count = 2) then
        if ball_position in own_penalty_area or ball_position in own_box_front then
            decision: chase_ball because "urgent box double-team"
        end if
        if ball_position in own_half and distance(from = my_position, to = ball_position) < 14 then
            decision: chase_ball because "double press own half"
        end if
        if distance(from = my_position, to = ball_position) < 9 then
            decision: chase_ball because "tight press trap"
        end if
    end if
end block

block try_mark_box_threat
    for opp in opponents[...]
    where opp in own_box_front
      and is_free(player = opp)
      and distance(from = my_position, to = opp) < 15
    order by distance_to_own_goal asc
    do
        decision: run_to position_behind(pos = opp, dist = 2.5) because "mark box threat"
    end for
end block

block defender_defend
    use try_press_ball

    if ball_position in own_half then
        use try_mark_box_threat
        if ball_position in left_half and my_position in right_half then
            decision: run_to position_left(pos = defence_position, dist = 5) because "compact shift left"
        else if ball_position in right_half and my_position in left_half then
            decision: run_to position_right(pos = defence_position, dist = 5) because "compact shift right"
        else
            decision: run_to defence_position because "hold defensive line"
        end if
    else
        decision: run_to position_behind(pos = basic_position, dist = 3) because "hold high block"
    end if
end block

block midfielder_defend
    use try_press_ball

    if ball_position in own_half then
        use try_mark_box_threat
        if ball_position in left_half and my_position in right_half then
            decision: run_to position_left(pos = defence_position, dist = 6) because "midfield shift left"
        else if ball_position in right_half and my_position in left_half then
            decision: run_to position_right(pos = defence_position, dist = 6) because "midfield shift right"
        else
            decision: run_to defence_position because "protect midfield"
        end if
    end if

    if is_among_closest_to_ball(count = 3) and distance(from = my_position, to = ball_position) < 16 then
        decision: run_to position_behind(pos = ball_position, dist = 6) because "screen ball carrier"
    else
        decision: run_to position_ahead(pos = defence_position, dist = 4) because "compact mid-press"
    end if
end block

block forward_defend
    use try_press_ball

    if ball_position in opponent_half then
        if is_among_closest_to_ball(count = 2) and distance(from = my_position, to = ball_position) < 18 then
            decision: chase_ball because "high press"
        else
            decision: run_to position_ahead(pos = defence_position, dist = 5) because "cut central lane"
        end if
    else
        decision: run_to defence_position because "poised for counter"
    end if
end block

# ============================================================================
# LOOSE BALL HANDLER
# ============================================================================

block react_free_ball
    if is_among_closest_to_ball(count = 1) then
        decision: chase_ball because "win free ball"
    end if

    if is_among_closest_to_ball(count = 2) and distance(from = my_position, to = ball_position) < 18 then
        decision: chase_ball because "support free ball"
    end if

    if ball_position in own_half then
        decision: run_to defence_position because "cover transition"
    else
        decision: run_to basic_position because "attack transition"
    end if
end block

# ============================================================================
# SET PIECE HANDLERS
# ============================================================================

block take_or_support_set_piece
    if is_among_closest_to_ball(count = 1) then
        decision: run_to ball_position because "take set piece"
    end if

    if is_throw_in and is_among_closest_to_ball(count = 2) then
        if ball_position in left_half then
            decision: run_to position_ahead(pos = position_right(pos = ball_position, dist = 8), dist = 6) because "throw-in short option"
        else
            decision: run_to position_ahead(pos = position_left(pos = ball_position, dist = 8), dist = 6) because "throw-in short option"
        end if
    end if

    if is_throw_in and is_among_closest_to_ball(count = 3) then
        if ball_position in left_half then
            decision: run_to position_right(pos = ball_position, dist = 12) because "throw-in pivot option"
        else
            decision: run_to position_left(pos = ball_position, dist = 12) because "throw-in pivot option"
        end if
    end if

    decision: run_to attack_position because "set-piece attacking shape"
end block

block defend_set_piece
    if is_throw_in and is_among_closest_to_ball(count = 1) then
        decision: run_to position_behind(pos = ball_position, dist = 4) because "press throw-in"
    end if

    if is_throw_in and is_among_closest_to_ball(count = 2) then
        if ball_position in left_half then
            decision: run_to position_behind(pos = position_right(pos = ball_position, dist = 7), dist = 3) because "cut throw-in lane"
        else
            decision: run_to position_behind(pos = position_left(pos = ball_position, dist = 7), dist = 3) because "cut throw-in lane"
        end if
    end if

    decision: run_to defence_position because "defend set piece"
end block

block execute_set_piece
    if is_kick_off then
        for p in teammates[...]
        where p != teammate 1
          and is_free(player = p)
          and distance(from = my_position, to = p) >= 4
          and distance(from = my_position, to = p) <= 20
        order by distance_to_me asc
        do
            decision: pass_to p because "kick-off pass"
        end for
        decision: default_set_piece_kick because "kick-off default"
    else if is_corner then
        for p in teammates[...]
        where p != teammate 1
          and p in box_center_zone
          and is_free(player = p)
        order by distance_to_opponent_goal asc
        do
            decision: pass_to p because "corner to free attacker"
        end for

        for p in teammates[...]
        where p != teammate 1
          and p in prime_shot_zone
        order by distance_to_opponent_goal asc
        do
            decision: pass_to p because "corner to prime target"
        end for

        decision: kick_to cross_target_zone because "whip corner into box"
    else if is_throw_in then
        for p in teammates[...]
        where p != teammate 1
          and is_ahead(pos = p, of = my_position)
          and is_free(player = p)
          and distance(from = my_position, to = p) >= 4
          and distance(from = my_position, to = p) <= 22
        order by distance_to_opponent_goal asc
        do
            decision: pass_to p because "throw-in forward"
        end for

        for p in teammates[...]
        where p != teammate 1
          and is_free(player = p)
          and distance(from = my_position, to = p) >= 4
          and distance(from = my_position, to = p) <= 22
        order by distance_to_me asc
        do
            decision: pass_to p because "throw-in safe"
        end for

        decision: default_set_piece_kick because "throw-in default"
    else
        decision: default_set_piece_kick because "set-piece restart"
    end if
end block
