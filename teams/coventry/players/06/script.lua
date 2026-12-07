function team_has_ball()
    if is_ball_behind() then
        return run_to_defence_position()
    end
    return run_to_attack_position()
end

i_have_ball = central_midfielder_with_ball
ball_is_free = press_ball_or_defend
opponent_has_ball = midfielder_while_opponent_has_ball
team_has_set_piece = take_or_hold_attack
opponent_has_set_piece = run_to_defence_position
i_have_set_piece = default_set_piece_kick
