-- Pre-configured goalkeeper behavior. Do not modify.
goalkeeper_play = {
    i_have_ball       = default_goalkeeper_with_ball,
    ball_is_free      = default_goalkeeper_cover_position,
    team_has_ball     = run_to_defence_position,
    opponent_has_ball = default_goalkeeper_cover_position,
}

local function not_implemented()
    return stop("not implemented")
end

-- Team-level default behavior for all four possession states.
-- Replace these placeholders with your handlers (and optionally override per player in players/<NN>/script.lua).
team_play = {
    i_have_ball       = not_implemented,
    ball_is_free      = not_implemented,
    team_has_ball     = not_implemented,
    opponent_has_ball = not_implemented,
}

