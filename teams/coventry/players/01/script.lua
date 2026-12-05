function goalkeeper_cover_position()
    if distance(my_position(), ball_position()) < 10 then
        return chase_ball("goolkeeper's jump")
    end
    -- if is_in_region("L1", "O40") then
    --     return default_goalkeeper_cover_position()
    -- end
    if is_in_left_half(ball_position()) then
        return run_to_region("M1", "M2", "left side")
    end
    if is_in_right_half(ball_position()) then
        return run_to_region("N1", "N2", "right side")
    end
    return default_goalkeeper_cover_position()
end

goalkeeper_play = {
    i_have_set_piece   = default_goalkeeper_with_ball,
    i_have_ball       = default_goalkeeper_with_ball,
    team_has_ball     = goalkeeper_cover_position,
    opponent_has_ball = goalkeeper_cover_position,
    ball_is_free      = goalkeeper_cover_position,
    team_has_set_piece = run_to_defence_position,
    opponent_has_set_piece = goalkeeper_cover_position,
}

player_play = goalkeeper_play
