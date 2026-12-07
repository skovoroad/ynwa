function i_have_ball() return stop("script_invoked") end

function ball_is_free() return stop("script_invoked") end

function team_has_ball() return stop("script_invoked") end

function opponent_has_ball() return stop("script_invoked") end

team_has_set_piece = run_to_attack_position

opponent_has_set_piece = run_to_defence_position

i_have_set_piece = default_set_piece_kick
