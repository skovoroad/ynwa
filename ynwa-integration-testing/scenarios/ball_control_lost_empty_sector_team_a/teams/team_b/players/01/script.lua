function i_have_ball() return stop("team_b_i_have_ball") end

function ball_is_free() return stop("ball_is_free_team_b") end

function team_has_ball() return stop("team_b_team_has_ball") end

function opponent_has_ball() return stop("team_b_opponent_has_ball") end

team_has_set_piece = run_to_attack_position

opponent_has_set_piece = run_to_defence_position

i_have_set_piece = default_set_piece_kick
