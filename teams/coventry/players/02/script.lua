function i_have_ball()
    if is_in_area(my_position(), region("C30", "G40")) then
        return pass_to_free_or_nearest({9, 10, 7, 11})
    end
    return run_to(region("C30", "G40"), "fullback 2 logic")
end

ball_is_free = press_ball_or_defend
team_has_ball = defender_while_team_has_ball
opponent_has_ball = press_ball_or_defend
team_has_set_piece = take_or_hold_attack
opponent_has_set_piece = run_to_defence_position
i_have_set_piece = default_set_piece_kick
