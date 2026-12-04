player_play = {
    i_have_ball       = function() return stop("team_a_i_have_ball") end,
    ball_is_free      = function() return stop("ball_is_free_team_a") end,
    team_has_ball     = function() return stop("team_a_team_has_ball") end,
    opponent_has_ball = function() return stop("team_a_opponent_has_ball") end,
}
