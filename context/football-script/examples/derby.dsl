#######################################################
# preamble

# требует доработки stdlib: функция is_among_closest_to_ball(count = N)
block press_or_attack
    if is_among_closest_to_ball(count = 3) then
        decision: chase_ball
    end if
    decision: run_to_attack_position
end block

# требует доработки stdlib: функция is_among_closest_to_ball(count = N)
block press_or_defend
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

block defender_with_ball
    let targets = teammates[6, 7, 8]
    for p in targets
    order by distance_to_me asc
    where
        is_ahead(player = p)
    do
        decision: pass_to p
    end for

    for p in targets
    order by distance_to_me asc
    do
        decision: pass_to p
    end for
end block

block midfielder_with_ball
    let targets = teammates[9, 10, 11]
    for p in targets
    order by distance_to_me asc
    where
        is_ahead(player = p)
    do
        decision: pass_to p
    end for

    for p in targets
    order by distance_to_me asc
    do
        decision: pass_to p
    end for
end block

block midfielder_without_ball
    if distance(from = my_position, to = ball_position) < 10 then
        decision: chase_ball because "midfielder_without_ball"
    else
        decision: run_to_defence_position because "midfielder_without_ball"
    end if
end block

# требует доработки stdlib: глобальная переменная my_number и функция number_of(player = p)
# требует доработки stdlib: преобразование числа/игрока в строку (to_string) для причины
# требует доработки stdlib: единое действие run_to для позиции и area
block forward_with_ball
    let shooting_zone = region I32:R40
    if my_position in shooting_zone then
        decision: kick_to_opponent_goal
    end if

    if count_opponents_around(pos = my_position, radius = 5) > 0 then
        let forwards = teammates[9, 10, 11]
        for p in forwards
        where
            number_of(player = p) != my_number and is_free(player = p)
        do
            decision: pass_to p because "pass to " + to_string(value = number_of(player = p))
        end for
    end if

    decision: run_to shooting_zone
end block

#######################################################
# player 1 handler i_have_ball
# требует доработки stdlib: действие-заглушка default_goalkeeper_with_ball
decision: default_goalkeeper_with_ball

#######################################################
# player 1 handler ball_is_free
use press_or_defend

#######################################################
# player 1 handler team_has_ball
decision: run_to_defence_position

#######################################################
# player 1 handler opponent_has_ball
# требует доработки stdlib: действие-заглушка default_goalkeeper_cover_position
decision: default_goalkeeper_cover_position

#######################################################
# player 1 handler team_has_set_piece
decision: run_to_defence_position

#######################################################
# player 1 handler opponent_has_set_piece
decision: default_goalkeeper_cover_position

#######################################################
# player 1 handler i_have_set_piece
decision: default_goalkeeper_with_ball

#######################################################
# player 2 handler i_have_ball
use defender_with_ball

#######################################################
# player 2 handler ball_is_free
use press_or_defend

#######################################################
# player 2 handler team_has_ball
use press_or_attack

#######################################################
# player 2 handler opponent_has_ball
use press_or_defend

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
use defender_with_ball

#######################################################
# player 3 handler ball_is_free
use press_or_defend

#######################################################
# player 3 handler team_has_ball
use press_or_attack

#######################################################
# player 3 handler opponent_has_ball
use press_or_defend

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
use defender_with_ball

#######################################################
# player 4 handler ball_is_free
use press_or_defend

#######################################################
# player 4 handler team_has_ball
use press_or_attack

#######################################################
# player 4 handler opponent_has_ball
use press_or_defend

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
use defender_with_ball

#######################################################
# player 5 handler ball_is_free
use press_or_defend

#######################################################
# player 5 handler team_has_ball
use press_or_attack

#######################################################
# player 5 handler opponent_has_ball
use press_or_defend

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
use midfielder_with_ball

#######################################################
# player 6 handler ball_is_free
use press_or_defend

#######################################################
# player 6 handler team_has_ball
use press_or_attack

#######################################################
# player 6 handler opponent_has_ball
use midfielder_without_ball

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
use midfielder_with_ball

#######################################################
# player 7 handler ball_is_free
use press_or_defend

#######################################################
# player 7 handler team_has_ball
use press_or_attack

#######################################################
# player 7 handler opponent_has_ball
use midfielder_without_ball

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
use midfielder_with_ball

#######################################################
# player 8 handler ball_is_free
use press_or_defend

#######################################################
# player 8 handler team_has_ball
use press_or_attack

#######################################################
# player 8 handler opponent_has_ball
use midfielder_without_ball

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
use press_or_defend

#######################################################
# player 9 handler team_has_ball
use press_or_attack

#######################################################
# player 9 handler opponent_has_ball
use press_or_defend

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
use press_or_defend

#######################################################
# player 10 handler team_has_ball
use press_or_attack

#######################################################
# player 10 handler opponent_has_ball
use press_or_defend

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
use forward_with_ball

#######################################################
# player 11 handler ball_is_free
use press_or_defend

#######################################################
# player 11 handler team_has_ball
use press_or_attack

#######################################################
# player 11 handler opponent_has_ball
use press_or_defend

#######################################################
# player 11 handler team_has_set_piece
use take_or_hold_attack

#######################################################
# player 11 handler opponent_has_set_piece
decision: run_to_defence_position

#######################################################
# player 11 handler i_have_set_piece
decision: default_set_piece_kick

