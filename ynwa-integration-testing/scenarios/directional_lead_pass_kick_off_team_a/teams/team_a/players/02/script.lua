player_play = {
    i_have_ball       = function() return stop("hold") end,
    ball_is_free      = function() return run_to_attack_position() end,
    team_has_ball     = function() return run_to_attack_position() end,
    opponent_has_ball = function() return stop("hold") end,
}
