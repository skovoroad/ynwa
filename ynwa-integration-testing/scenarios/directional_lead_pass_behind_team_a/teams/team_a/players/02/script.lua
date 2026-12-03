player_play = {
    i_have_ball       = function() return stop("hold") end,
    ball_is_free      = function() return stop("hold") end,
    team_has_ball     = function() return run_to_position(position_behind(my_position(), 50)) end,
    opponent_has_ball = function() return stop("hold") end,
}
