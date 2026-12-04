player_play = {
    i_have_ball       = function() return stop("received") end,
    ball_is_free      = function() return stop("wait") end,
    team_has_ball     = function() return stop("hold") end,
    opponent_has_ball = function() return stop("hold") end,
}
