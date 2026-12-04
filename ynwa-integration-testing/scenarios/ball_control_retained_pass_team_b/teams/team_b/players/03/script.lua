player_play = {
    i_have_ball       = function() return stop("observer_i_have_ball") end,
    ball_is_free      = function() return stop("observer_ball_is_free") end,
    team_has_ball     = function()
        if ball_owner() == nil then
            return stop("team_has_ball_in_flight")
        end
        return stop("team_has_ball_possessed")
    end,
    opponent_has_ball = function() return stop("observer_opponent_has_ball") end,
}
