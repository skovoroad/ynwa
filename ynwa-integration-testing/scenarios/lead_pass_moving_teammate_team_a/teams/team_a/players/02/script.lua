local RUN_TARGET = {x = 34, z = 95}

function i_have_ball() return stop("secured") end

function ball_is_free() return {action = "run", target_type = "point", target = RUN_TARGET} end

function team_has_ball() return {action = "run", target_type = "point", target = RUN_TARGET} end

function opponent_has_ball() return {action = "run", target_type = "point", target = RUN_TARGET} end

team_has_set_piece = run_to_attack_position

opponent_has_set_piece = run_to_defence_position

i_have_set_piece = default_set_piece_kick
