function fullback_3_with_ball()
    if is_in_region("U30", "X40") then
        return pass_to_free_or_nearest({9, 10, 7, 11})
    end
    return run_to_region("U30", "X40", "fullback 3 logic")
end

player_play = {
    i_have_ball = fullback_3_with_ball,
    team_has_ball = defencer_while_team_has_ball
}
