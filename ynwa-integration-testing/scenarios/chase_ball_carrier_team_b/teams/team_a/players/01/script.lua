local RUN_TARGET = {x = 34, z = 95}

player_play = {
    i_have_ball       = function() return run_to_position(RUN_TARGET) end,
    ball_is_free      = function() return stop("wait") end,
    team_has_ball     = function() return stop("wait") end,
    opponent_has_ball = function() return stop("wait") end,
}
