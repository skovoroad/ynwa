#######################################################
# preamble

# требует доработки stdlib: функция is_among_closest_to_ball(count = N)
block press_ball_or_defend
    if is_among_closest_to_ball(count = 3) then
        decision: chase_ball
    end if
    decision: run_to_defence_position
end block

# требует доработки stdlib: функция is_among_closest_to_ball(count = N)
# требует доработки stdlib: единое действие run_to для позиции и area
block take_or_hold_attack
    if is_among_closest_to_ball(count = 1) then
        decision: run_to ball_position because "take set piece"
    end if
    decision: run_to_attack_position because "set-piece shape"
end block

# требует доработки stdlib: функция is_among_closest_to_ball(count = N)
block defencer_while_team_has_ball
    if is_among_closest_to_ball(count = 1) then
        decision: chase_ball
    end if
    if is_ball_behind then
        decision: run_to_defence_position
    end if
    decision: run_to_attack_position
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
        is_free(player = p) and is_ahead(player = p)
    do
        decision: pass_to p
    end for
    decision: run_to_attack_position
end block

block pass_to_first_free_forward_ahead
    let targets = teammates[9, 10]
    for p in targets
    where
        is_free(player = p) and is_ahead(player = p)
    do
        decision: pass_to p
    end for
end block

block pass_to_first_free_midfielder_ahead
    let targets = teammates[7, 11]
    for p in targets
    where
        is_free(player = p) and is_ahead(player = p)
    do
        decision: pass_to p
    end for
end block

# требует доработки stdlib: глобальная переменная opponent_penalty_area типа area
# требует доработки stdlib: единое действие run_to для позиции и area
block wide_midfielder_with_ball
    use pass_to_first_free_forward_ahead
    if my_position in opponent_penalty_area then
        decision: kick_to_opponent_goal
    end if
    decision: run_to opponent_penalty_area
end block

# требует доработки stdlib: глобальная переменная opponent_penalty_area типа area
block central_midfielder_with_ball
    use pass_to_first_free_forward_ahead
    use pass_to_first_free_midfielder_ahead
    if my_position in opponent_penalty_area then
        decision: kick_to_opponent_goal
    end if
    decision: run_to_attack_position because "experimental"
end block

# требует доработки stdlib: глобальная переменная opponent_penalty_area типа area
# требует доработки stdlib: единое действие run_to для позиции и area
block forward_with_ball
    if my_position in opponent_penalty_area then
        decision: kick_to_opponent_goal
    end if
    decision: run_to opponent_penalty_area
end block

#######################################################
# player 1 handler i_have_ball
# требует доработки stdlib: действие-заглушка default_goalkeeper_with_ball
decision: default_goalkeeper_with_ball

#######################################################
# player 1 handler ball_is_free
# требует доработки stdlib: глобальные зоны left_half и right_half типа area для оператора in
# требует доработки stdlib: единое действие run_to для позиции и area
# требует доработки stdlib: действие-заглушка default_goalkeeper_cover_position
if distance(from = my_position, to = ball_position) < 10 then
    decision: chase_ball because "goolkeeper's jump"
end if
if ball_position in left_half then
    decision: run_to region M1:M2 because "left side"
end if
if ball_position in right_half then
    decision: run_to region N1:N2 because "right side"
end if
decision: default_goalkeeper_cover_position

#######################################################
# player 1 handler team_has_ball
if distance(from = my_position, to = ball_position) < 10 then
    decision: chase_ball because "goolkeeper's jump"
end if
if ball_position in left_half then
    decision: run_to region M1:M2 because "left side"
end if
if ball_position in right_half then
    decision: run_to region N1:N2 because "right side"
end if
decision: default_goalkeeper_cover_position

#######################################################
# player 1 handler opponent_has_ball
if distance(from = my_position, to = ball_position) < 10 then
    decision: chase_ball because "goolkeeper's jump"
end if
if ball_position in left_half then
    decision: run_to region M1:M2 because "left side"
end if
if ball_position in right_half then
    decision: run_to region N1:N2 because "right side"
end if
decision: default_goalkeeper_cover_position

#######################################################
# player 1 handler team_has_set_piece
decision: run_to_defence_position

#######################################################
# player 1 handler opponent_has_set_piece
if distance(from = my_position, to = ball_position) < 10 then
    decision: chase_ball because "goolkeeper's jump"
end if
if ball_position in left_half then
    decision: run_to region M1:M2 because "left side"
end if
if ball_position in right_half then
    decision: run_to region N1:N2 because "right side"
end if
decision: default_goalkeeper_cover_position

#######################################################
# player 1 handler i_have_set_piece
decision: default_goalkeeper_with_ball

#######################################################
# player 2 handler i_have_ball
# требует доработки stdlib: единое действие run_to для позиции и area
let target_zone = region C30:G40
if my_position in target_zone then
    use pass_to_free_or_nearest_attackers
end if
decision: run_to target_zone because "fullback 2 logic"

#######################################################
# player 2 handler ball_is_free
use press_ball_or_defend

#######################################################
# player 2 handler team_has_ball
use defencer_while_team_has_ball

#######################################################
# player 2 handler opponent_has_ball
use press_ball_or_defend

#######################################################
# player 2 handler team_has_set_piece
use take_or_hold_attack

#######################################################
# player 2 handler opponent_has_set_piece
decision: run_to_defence_position

#######################################################
# player 2 handler i_have_set_piece
# требует доработки stdlib: действие-заглушка default_set_piece_kick
decision: default_set_piece_kick

#######################################################
# player 3 handler i_have_ball
# требует доработки stdlib: единое действие run_to для позиции и area
let target_zone = region U30:X40
if my_position in target_zone then
    use pass_to_free_or_nearest_attackers
end if
decision: run_to target_zone because "fullback 3 logic"

#######################################################
# player 3 handler ball_is_free
use press_ball_or_defend

#######################################################
# player 3 handler team_has_ball
use defencer_while_team_has_ball

#######################################################
# player 3 handler opponent_has_ball
use press_ball_or_defend

#######################################################
# player 3 handler team_has_set_piece
use take_or_hold_attack

#######################################################
# player 3 handler opponent_has_set_piece
decision: run_to_defence_position

#######################################################
# player 3 handler i_have_set_piece
decision: default_set_piece_kick

#######################################################
# player 4 handler i_have_ball
use center_back_with_ball

#######################################################
# player 4 handler ball_is_free
use press_ball_or_defend

#######################################################
# player 4 handler team_has_ball
use defencer_while_team_has_ball

#######################################################
# player 4 handler opponent_has_ball
use press_ball_or_defend

#######################################################
# player 4 handler team_has_set_piece
use take_or_hold_attack

#######################################################
# player 4 handler opponent_has_set_piece
decision: run_to_defence_position

#######################################################
# player 4 handler i_have_set_piece
decision: default_set_piece_kick

#######################################################
# player 5 handler i_have_ball
use center_back_with_ball

#######################################################
# player 5 handler ball_is_free
use press_ball_or_defend

#######################################################
# player 5 handler team_has_ball
use defencer_while_team_has_ball

#######################################################
# player 5 handler opponent_has_ball
use press_ball_or_defend

#######################################################
# player 5 handler team_has_set_piece
use take_or_hold_attack

#######################################################
# player 5 handler opponent_has_set_piece
decision: run_to_defence_position

#######################################################
# player 5 handler i_have_set_piece
decision: default_set_piece_kick

#######################################################
# player 6 handler i_have_ball
use central_midfielder_with_ball

#######################################################
# player 6 handler ball_is_free
use press_ball_or_defend

#######################################################
# player 6 handler team_has_ball
if is_ball_behind then
    decision: run_to_defence_position
end if
decision: run_to_attack_position

#######################################################
# player 6 handler opponent_has_ball
use midfielder_while_opponent_has_ball

#######################################################
# player 6 handler team_has_set_piece
use take_or_hold_attack

#######################################################
# player 6 handler opponent_has_set_piece
decision: run_to_defence_position

#######################################################
# player 6 handler i_have_set_piece
decision: default_set_piece_kick

#######################################################
# player 7 handler i_have_ball
use wide_midfielder_with_ball

#######################################################
# player 7 handler ball_is_free
use press_ball_or_defend

#######################################################
# player 7 handler team_has_ball
decision: run_to_attack_position

#######################################################
# player 7 handler opponent_has_ball
use press_ball_or_defend

#######################################################
# player 7 handler team_has_set_piece
use take_or_hold_attack

#######################################################
# player 7 handler opponent_has_set_piece
decision: run_to_defence_position

#######################################################
# player 7 handler i_have_set_piece
decision: default_set_piece_kick

#######################################################
# player 8 handler i_have_ball
use central_midfielder_with_ball

#######################################################
# player 8 handler ball_is_free
use press_ball_or_defend

#######################################################
# player 8 handler team_has_ball
decision: run_to_attack_position

#######################################################
# player 8 handler opponent_has_ball
use midfielder_while_opponent_has_ball

#######################################################
# player 8 handler team_has_set_piece
use take_or_hold_attack

#######################################################
# player 8 handler opponent_has_set_piece
decision: run_to_defence_position

#######################################################
# player 8 handler i_have_set_piece
decision: default_set_piece_kick

#######################################################
# player 9 handler i_have_ball
use forward_with_ball

#######################################################
# player 9 handler ball_is_free
use press_ball_or_defend

#######################################################
# player 9 handler team_has_ball
decision: run_to_attack_position

#######################################################
# player 9 handler opponent_has_ball
use press_ball_or_defend

#######################################################
# player 9 handler team_has_set_piece
use take_or_hold_attack

#######################################################
# player 9 handler opponent_has_set_piece
decision: run_to_defence_position

#######################################################
# player 9 handler i_have_set_piece
decision: default_set_piece_kick

#######################################################
# player 10 handler i_have_ball
use forward_with_ball

#######################################################
# player 10 handler ball_is_free
use press_ball_or_defend

#######################################################
# player 10 handler team_has_ball
decision: run_to_attack_position

#######################################################
# player 10 handler opponent_has_ball
use press_ball_or_defend

#######################################################
# player 10 handler team_has_set_piece
use take_or_hold_attack

#######################################################
# player 10 handler opponent_has_set_piece
decision: run_to_defence_position

#######################################################
# player 10 handler i_have_set_piece
decision: default_set_piece_kick

#######################################################
# player 11 handler i_have_ball
use wide_midfielder_with_ball

#######################################################
# player 11 handler ball_is_free
use press_ball_or_defend

#######################################################
# player 11 handler team_has_ball
decision: run_to_attack_position

#######################################################
# player 11 handler opponent_has_ball
use press_ball_or_defend

#######################################################
# player 11 handler team_has_set_piece
use take_or_hold_attack

#######################################################
# player 11 handler opponent_has_set_piece
decision: run_to_defence_position

#######################################################
# player 11 handler i_have_set_piece
decision: default_set_piece_kick

