-- Hold one decision cycle so the carrier's velocity is copied to the ball before chasing.
decision_count = (decision_count or 0) + 1

player_play = {
    i_have_ball       = function() return stop("secured") end,
    ball_is_free      = function() return stop("wait") end,
    team_has_ball     = function() return stop("wait") end,
    opponent_has_ball = function()
        if decision_count == 1 then
            return stop("wait")
        end
        return chase_ball()
    end,
}
