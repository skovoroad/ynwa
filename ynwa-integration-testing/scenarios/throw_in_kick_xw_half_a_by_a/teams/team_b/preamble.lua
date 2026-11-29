team_play = {
    i_have_ball       = function() return kick_to_position({x = 34, z = 70}, 12.0) end,
    ball_is_free      = function() return stop("hold") end,
    team_has_ball     = function() return stop("hold") end,
    opponent_has_ball = function() return stop("hold") end,
}
