function i_have_ball() return {action="kick", target={x=10.0, z=20.0}, speed = 17.0, reason="symmetry:kick"} end

function ball_is_free() return {action="kick", target={x=10.0, z=20.0}, speed = 17.0, reason="symmetry:kick"} end

function team_has_ball() return {action="kick", target={x=10.0, z=20.0}, speed = 17.0, reason="symmetry:kick"} end

function opponent_has_ball() return {action="kick", target={x=10.0, z=20.0}, speed = 17.0, reason="symmetry:kick"} end

team_has_set_piece = run_to_attack_position

opponent_has_set_piece = run_to_defence_position

i_have_set_piece = default_set_piece_kick
