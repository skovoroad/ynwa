function i_have_ball() return stop("observer_i_have_ball") end

function ball_is_free() return stop("observer_ball_is_free") end

function team_has_ball()
        if ball_owner() == nil then
            return stop("team_has_ball_in_flight")
        end
        return stop("team_has_ball_possessed")
    end

function opponent_has_ball() return stop("observer_opponent_has_ball") end

team_has_set_piece = run_to_attack_position

opponent_has_set_piece = run_to_defence_position

i_have_set_piece = default_set_piece_kick
