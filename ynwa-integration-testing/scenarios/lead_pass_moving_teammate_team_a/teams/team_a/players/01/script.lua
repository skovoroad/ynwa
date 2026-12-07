-- Hold the ball for the first decision so the receiver is already moving when the pass is taken.
decision_count = (decision_count or 0) + 1

function i_have_ball()
        if decision_count == 1 then
            return stop("hold")
        end
        return pass_to(teammate(2))
    end

function ball_is_free() return stop("wait") end

function team_has_ball() return stop("wait") end

function opponent_has_ball() return stop("wait") end

team_has_set_piece = run_to_attack_position

opponent_has_set_piece = run_to_defence_position

i_have_set_piece = default_set_piece_kick
