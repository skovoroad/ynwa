function central_midfielder_6_team_with_ball()
    if is_ball_behind() then
        return run_to_defence_position()
    end
    return run_to_attack_position()
end

player_play = {
    i_have_ball = central_midfielder_with_ball,
    opponent_has_ball = midfielder_while_opponent_has_ball,
    team_has_ball = central_midfielder_6_team_with_ball
}
