player_play = {
    i_have_ball       = function() return stop("team_b_i_have_ball") end,
    ball_is_free      = function() return stop("ball_is_free_team_b") end,
    team_has_ball     = function() return stop("team_b_team_has_ball") end,
    opponent_has_ball = function() return stop("team_b_opponent_has_ball") end,
}
