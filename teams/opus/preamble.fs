# Opus FC — shared tactic blocks.
#
# Style: 4-2-2-2 / 4-4-2 hybrid with aggressive ball-oriented pressing,
# goal-side zonal marking, quick forward passing and direct drives at goal.
#
# Role blocks:
#   with_ball        — every outfield ball carrier (i_have_ball)
#   free_ball        — loose ball (ball_is_free)
#   support_back/mid/fwd — off-ball movement in possession (team_has_ball)
#   defend_back/mid/fwd  — pressing and shape without the ball (opponent_has_ball)
#   setpiece_team / setpiece_opp — dynamic throw-in setup
#   take_set_piece   — outfield set-piece taker (i_have_set_piece)

# ---------------------------------------------------------------------------
# Ball carrier
# ---------------------------------------------------------------------------
block with_ball
    # 1. Finish when in a prime shooting position.
    if my_position in region J33:Q40 then
        decision: shoot_to_goal because "central shot"
    end if
    if my_position in region H36:S40 then
        decision: shoot_to_goal because "close-range shot"
    end if

    # 2. Set up a free teammate in the prime shooting zone.
    for s in teammates[...]
    where s != teammate 1 and s in region J33:Q39 and is_free(player = s) and distance(from = my_position, to = s) < 28
    order by distance_to_opponent_goal asc
    do
        decision: pass_to s because "set up shooter"
    end for

    let pressure = count_opponents_around(pos = my_position, radius = 5)
    let ahead = position_ahead(pos = my_position, dist = 7)
    let blocked = count_opponents_around(pos = ahead, radius = 5) > 0

    # 3. Under pressure or blocked: release the ball quickly.
    if pressure > 0 or blocked then
        for p in teammates[...]
        where p != teammate 1 and is_free(player = p) and is_ahead(pos = p, of = my_position) and distance(from = my_position, to = p) > 6 and distance(from = my_position, to = p) < 30 and (distance(from = my_position, to = p) < 18 or count_opponents_around(pos = p, radius = 8) == 0)
        order by distance_to_opponent_goal asc
        do
            decision: pass_to p because "forward outlet"
        end for

        for q in teammates[...]
        where q != teammate 1 and is_free(player = q) and distance(from = my_position, to = q) > 5 and distance(from = my_position, to = q) < 22 and not (q in region A1:Z9) and is_ahead(pos = q, of = position_behind(pos = my_position, dist = 10))
        order by distance_to_opponent_goal asc
        do
            decision: pass_to q because "recycle possession"
        end for

        if my_position in region I30:R40 then
            decision: shoot_to_goal because "shot under pressure"
        end if

        if pressure > 0 and my_position in region A1:Z14 then
            if my_position in left_half then
                decision: kick_to region C26:J32 because "clearance left"
            end if
            decision: kick_to region Q26:X32 because "clearance right"
        end if
    end if

    # 4. Progressive pass when a teammate is clearly better placed.
    for r in teammates[...]
    where r != teammate 1 and is_free(player = r) and count_opponents_around(pos = r, radius = 7) == 0 and distance(from = my_position, to = r) < 30 and is_ahead(pos = r, of = position_ahead(pos = my_position, dist = 12))
    order by distance_to_opponent_goal asc
    do
        decision: pass_to r because "progressive pass"
    end for

    # 5. Dribble.
    if not blocked then
        if my_position in opponent_half then
            decision: run_to region M37:N37 because "drive at goal"
        end if
        decision: run_to position_ahead(pos = my_position, dist = 10) because "carry forward"
    end if

    let left_spot = position_left(pos = ahead, dist = 6)
    let right_spot = position_right(pos = ahead, dist = 6)
    let left_count = count_opponents_around(pos = left_spot, radius = 5)
    let right_count = count_opponents_around(pos = right_spot, radius = 5)
    if left_count < right_count then
        decision: run_to left_spot because "dribble left"
    else if right_count < left_count then
        decision: run_to right_spot because "dribble right"
    else if my_position in left_half then
        decision: run_to right_spot because "cut inside"
    end if
    decision: run_to left_spot because "cut inside"
end block

# ---------------------------------------------------------------------------
# Loose ball
# ---------------------------------------------------------------------------
block free_ball
    let my_dist = distance(from = my_position, to = ball_position)
    if is_among_closest_to_ball(count = 1) then
        decision: chase_ball because "win loose ball"
    end if
    if is_among_closest_to_ball(count = 2) and distance(from = teammate 1, to = ball_position) < my_dist then
        decision: chase_ball because "win loose ball (keeper near)"
    end if
    if is_among_closest_to_ball(count = 2) and my_dist < 12 and count_opponents_around(pos = ball_position, radius = 8) > 0 then
        decision: chase_ball because "contest loose ball"
    end if

    let target = basic_position
    if ball_position in region A1:H40 then
        set target = position_left(pos = target, dist = 6)
    else if ball_position in region S1:Z40 then
        set target = position_right(pos = target, dist = 6)
    end if
    decision: run_to target because "hold shape"
end block

# ---------------------------------------------------------------------------
# Off-ball movement in possession
# ---------------------------------------------------------------------------
block support_back
    if is_among_closest_to_ball(count = 1) and distance(from = my_position, to = ball_position) > 2.5 then
        decision: chase_ball because "receive pass"
    end if

    let target = attack_position
    if ball_position in own_half then
        set target = basic_position
    end if
    if ball_position in region A1:H40 then
        set target = position_left(pos = target, dist = 5)
    else if ball_position in region S1:Z40 then
        set target = position_right(pos = target, dist = 5)
    end if

    for o in opponents[...]
    where distance(from = o, to = target) < 4
    order by distance_to_me asc
    do
        if is_left(pos = o, of = target) then
            decision: run_to position_right(pos = target, dist = 5) because "find space"
        end if
        decision: run_to position_left(pos = target, dist = 5) because "find space"
    end for

    decision: run_to target because "support build-up"
end block

block support_mid
    if is_among_closest_to_ball(count = 1) and distance(from = my_position, to = ball_position) > 2.5 then
        decision: chase_ball because "receive pass"
    end if

    let target = attack_position
    if ball_position in region A1:Z14 then
        set target = basic_position
    end if
    if ball_position in region A1:H40 then
        set target = position_left(pos = target, dist = 6)
    else if ball_position in region S1:Z40 then
        set target = position_right(pos = target, dist = 6)
    end if

    for o in opponents[...]
    where distance(from = o, to = target) < 4
    order by distance_to_me asc
    do
        if is_left(pos = o, of = target) then
            decision: run_to position_right(pos = target, dist = 5) because "find space"
        end if
        decision: run_to position_left(pos = target, dist = 5) because "find space"
    end for

    decision: run_to target because "offer passing lane"
end block

block support_fwd
    if is_among_closest_to_ball(count = 1) and distance(from = my_position, to = ball_position) > 2.5 then
        decision: chase_ball because "receive pass"
    end if

    let target = attack_position
    if ball_position in region A1:H40 then
        set target = position_left(pos = target, dist = 4)
    else if ball_position in region S1:Z40 then
        set target = position_right(pos = target, dist = 4)
    end if

    for o in opponents[...]
    where distance(from = o, to = target) < 4
    order by distance_to_me asc
    do
        if is_left(pos = o, of = target) then
            decision: run_to position_right(pos = target, dist = 5) because "lose marker"
        end if
        decision: run_to position_left(pos = target, dist = 5) because "lose marker"
    end for

    decision: run_to target because "attacking run"
end block

# ---------------------------------------------------------------------------
# Defending
# ---------------------------------------------------------------------------
block defend_back
    let my_dist = distance(from = my_position, to = ball_position)
    if is_among_closest_to_ball(count = 1) then
        decision: chase_ball because "press carrier"
    end if
    if is_among_closest_to_ball(count = 2) and distance(from = teammate 1, to = ball_position) < my_dist then
        decision: chase_ball because "press carrier (keeper near)"
    end if
    if is_among_closest_to_ball(count = 2) and my_dist < 12 and ball_position in region A1:Z16 then
        decision: chase_ball because "double team in our third"
    end if

    let target = defence_position
    if ball_position in opponent_half then
        set target = basic_position
    end if
    if ball_position in region A1:H40 then
        set target = position_left(pos = target, dist = 5)
    else if ball_position in region S1:Z40 then
        set target = position_right(pos = target, dist = 5)
    end if

    for o in opponents[...]
    where o in own_half and distance(from = o, to = target) < 10 and distance(from = o, to = ball_position) > 3 and count_teammates_around(pos = o, radius = distance(from = o, to = my_position) - 0.5) == 0
    order by distance_to_own_goal asc
    do
        decision: run_to position_behind(pos = o, dist = 2) because "goal-side mark"
    end for

    decision: run_to target because "hold defensive line"
end block

block defend_mid
    let my_dist = distance(from = my_position, to = ball_position)
    if is_among_closest_to_ball(count = 1) then
        decision: chase_ball because "press carrier"
    end if
    if is_among_closest_to_ball(count = 2) and distance(from = teammate 1, to = ball_position) < my_dist then
        decision: chase_ball because "press carrier (keeper near)"
    end if
    if is_among_closest_to_ball(count = 2) and my_dist < 12 then
        decision: chase_ball because "double team"
    end if

    let target = defence_position
    if ball_position in opponent_half then
        set target = basic_position
    end if
    if ball_position in region A1:H40 then
        set target = position_left(pos = target, dist = 6)
    else if ball_position in region S1:Z40 then
        set target = position_right(pos = target, dist = 6)
    end if

    for o in opponents[...]
    where distance(from = o, to = target) < 8 and distance(from = o, to = ball_position) > 3 and count_teammates_around(pos = o, radius = distance(from = o, to = my_position) - 0.5) == 0
    order by distance_to_own_goal asc
    do
        decision: run_to position_behind(pos = o, dist = 2) because "track runner"
    end for

    decision: run_to target because "midfield screen"
end block

block defend_fwd
    let my_dist = distance(from = my_position, to = ball_position)
    if is_among_closest_to_ball(count = 1) then
        decision: chase_ball because "press carrier"
    end if
    if is_among_closest_to_ball(count = 2) and my_dist < 10 then
        decision: chase_ball because "double team"
    end if

    let target = defence_position
    if ball_position in opponent_half then
        set target = basic_position
    end if
    if ball_position in region A1:H40 then
        set target = position_left(pos = target, dist = 4)
    else if ball_position in region S1:Z40 then
        set target = position_right(pos = target, dist = 4)
    end if
    decision: run_to target because "counter outlet"
end block

# ---------------------------------------------------------------------------
# Throw-in setup
# ---------------------------------------------------------------------------
block setpiece_team
    if is_among_closest_to_ball(count = 1) then
        decision: run_to ball_position because "take throw-in"
    end if

    if is_among_closest_to_ball(count = 2) then
        let short_ahead = position_ahead(pos = ball_position, dist = 7)
        if ball_position in left_half then
            decision: run_to position_right(pos = short_ahead, dist = 8) because "throw-in option ahead"
        end if
        decision: run_to position_left(pos = short_ahead, dist = 8) because "throw-in option ahead"
    end if

    if is_among_closest_to_ball(count = 3) then
        let short_back = position_behind(pos = ball_position, dist = 6)
        if ball_position in left_half then
            decision: run_to position_right(pos = short_back, dist = 12) because "throw-in option back"
        end if
        decision: run_to position_left(pos = short_back, dist = 12) because "throw-in option back"
    end if

    let target = attack_position
    if ball_position in own_half then
        set target = basic_position
    end if
    if ball_position in region A1:H40 then
        set target = position_left(pos = target, dist = 5)
    else if ball_position in region S1:Z40 then
        set target = position_right(pos = target, dist = 5)
    end if
    decision: run_to target because "throw-in shape"
end block

block setpiece_opp
    let target = defence_position
    if ball_position in opponent_half then
        set target = basic_position
    end if
    if ball_position in region A1:H40 then
        set target = position_left(pos = target, dist = 5)
    else if ball_position in region S1:Z40 then
        set target = position_right(pos = target, dist = 5)
    end if

    for o in opponents[...]
    where distance(from = o, to = target) < 9 and distance(from = o, to = ball_position) > 4 and count_teammates_around(pos = o, radius = distance(from = o, to = my_position) - 0.5) == 0
    order by distance_to_own_goal asc
    do
        decision: run_to position_behind(pos = o, dist = 2) because "mark at throw-in"
    end for

    decision: run_to target because "throw-in defence"
end block

# ---------------------------------------------------------------------------
# Outfield set-piece taker
# ---------------------------------------------------------------------------
block take_set_piece
    if is_corner then
        for s in teammates[...]
        where s != teammate 1 and s in region J34:Q39 and is_free(player = s)
        order by distance_to_opponent_goal asc
        do
            decision: pass_to s because "corner to free attacker"
        end for
        decision: kick_to region L35:O37 because "corner into the box"
    end if

    if is_kick_off or is_goal_kick then
        decision: default_set_piece_kick because "restart"
    end if

    # Throw-in.
    for p in teammates[...]
    where p != teammate 1 and is_free(player = p) and is_ahead(pos = p, of = my_position) and distance(from = my_position, to = p) < 25
    order by distance_to_opponent_goal asc
    do
        decision: pass_to p because "throw-in forward"
    end for

    for q in teammates[...]
    where q != teammate 1 and is_free(player = q) and distance(from = my_position, to = q) < 20
    order by distance_to_me asc
    do
        decision: pass_to q because "throw-in short"
    end for

    decision: default_set_piece_kick because "throw-in default"
end block
