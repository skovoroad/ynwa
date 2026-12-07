-- Hold one decision cycle so the carrier's velocity is copied to the ball before chasing.
decision_count = (decision_count or 0) + 1

function i_have_ball() return stop("secured") end

function ball_is_free() return stop("wait") end

function team_has_ball() return stop("wait") end

function opponent_has_ball()
        if decision_count == 1 then
            return stop("wait")
        end
        return chase_ball()
    end

team_has_set_piece = run_to_attack_position

opponent_has_set_piece = run_to_defence_position

i_have_set_piece = default_set_piece_kick
