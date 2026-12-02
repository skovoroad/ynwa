-- Pre-configured goalkeeper behavior. Do not modify.
goalkeeper_play = {
    i_have_set_piece   = default_goalkeeper_with_ball,
    i_have_ball       = default_goalkeeper_with_ball,
    ball_is_free      = default_goalkeeper_cover_position,
    team_has_ball     = run_to_defence_position,
    opponent_has_ball = default_goalkeeper_cover_position,
    team_has_set_piece = run_to_defence_position,
    opponent_has_set_piece = default_goalkeeper_cover_position,
}

local function not_implemented()
    return stop("not implemented")
end

-- Setup: the closest teammate takes the set piece; everyone else holds attacking shape.
local function take_or_hold_attack()
    local ball = ball_position()
    if count_teammates_around(ball, distance(my_position(), ball)) == 0 then
        return run_to_position(ball, "take set piece")
    end
    return run_to_attack_position("set-piece shape")
end

-- Team-level default behavior for all possession and setup states.
-- Replace these placeholders with your handlers (and optionally override per player in players/<NN>/script.lua).
team_play = {
    i_have_set_piece   = default_set_piece_kick,
    i_have_ball       = not_implemented,
    ball_is_free      = not_implemented,
    team_has_ball     = not_implemented,
    opponent_has_ball = not_implemented,
    team_has_set_piece = take_or_hold_attack,
    opponent_has_set_piece = run_to_defence_position,
}

