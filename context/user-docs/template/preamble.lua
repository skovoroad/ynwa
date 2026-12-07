-- Shared helper functions for player reaction handlers.
-- Replace the placeholder helpers with your team's tactic logic.

-- Placeholder: return a "not implemented" stop decision until a real handler is written.
function not_implemented()
    return stop("not implemented")
end

-- Setup: the closest teammate takes the set piece; everyone else holds attacking shape.
function take_or_hold_attack()
    local ball = ball_position()
    if count_teammates_around(ball, distance(my_position(), ball)) == 0 then
        return run_to_position(ball, "take set piece")
    end
    return run_to_attack_position("set-piece shape")
end
