function i_have_ball() return {action="run", target_type="region", target={from="A1", to="B2"}, reason="symmetry:region"} end

function ball_is_free() return {action="run", target_type="region", target={from="A1", to="B2"}, reason="symmetry:region"} end

function team_has_ball() return {action="run", target_type="region", target={from="A1", to="B2"}, reason="symmetry:region"} end

function opponent_has_ball() return {action="run", target_type="region", target={from="A1", to="B2"}, reason="symmetry:region"} end

team_has_set_piece = run_to_attack_position

opponent_has_set_piece = run_to_defence_position

i_have_set_piece = default_set_piece_kick
