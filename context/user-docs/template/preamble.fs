# Shared reusable blocks and constants for player reaction handlers.
# Replace the placeholder block with your team's tactic logic.

# Placeholder: stop in place until a real handler is written.
block not_implemented
    decision: stop because "not implemented"
end block

# Setup: the closest teammate takes the set piece; everyone else holds attacking shape.
block take_or_hold_attack
    if is_among_closest_to_ball(count = 1) then
        decision: run_to ball_position because "take set piece"
    end if
    decision: run_to_attack_position because "set-piece shape"
end block

