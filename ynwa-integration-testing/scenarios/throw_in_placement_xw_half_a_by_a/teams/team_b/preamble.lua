local function take_or_hold_attack()
    local ball = ball_position()
    if count_teammates_around(ball, distance(my_position(), ball)) == 0 then
        return run_to_position(ball)
    end
    return run_to_attack_position()
end

team_play = {
    i_have_ball       = function() return stop("script_invoked") end,
    ball_is_free      = function() return stop("script_invoked") end,
    team_has_ball     = function() return stop("script_invoked") end,
    opponent_has_ball = function() return stop("script_invoked") end,
    team_has_set_piece = take_or_hold_attack,
    opponent_has_set_piece = run_to_defence_position,
}
