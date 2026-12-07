function i_have_ball() return {action="run", target_type="cell", target="A1", reason="symmetry:cell"} end

function ball_is_free() return {action="run", target_type="cell", target="A1", reason="symmetry:cell"} end

function team_has_ball() return {action="run", target_type="cell", target="A1", reason="symmetry:cell"} end

function opponent_has_ball() return {action="run", target_type="cell", target="A1", reason="symmetry:cell"} end

team_has_set_piece = run_to_attack_position

opponent_has_set_piece = run_to_defence_position

i_have_set_piece = default_set_piece_kick
