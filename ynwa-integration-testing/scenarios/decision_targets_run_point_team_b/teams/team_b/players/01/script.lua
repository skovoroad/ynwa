function i_have_ball() return {action="run", target_type="point", target={x=10.0, z=20.0}, reason="target:point"} end

function ball_is_free() return {action="run", target_type="point", target={x=10.0, z=20.0}, reason="target:point"} end

function team_has_ball() return {action="run", target_type="point", target={x=10.0, z=20.0}, reason="target:point"} end

function opponent_has_ball() return {action="run", target_type="point", target={x=10.0, z=20.0}, reason="target:point"} end

team_has_set_piece = run_to_attack_position

opponent_has_set_piece = run_to_defence_position

i_have_set_piece = default_set_piece_kick
