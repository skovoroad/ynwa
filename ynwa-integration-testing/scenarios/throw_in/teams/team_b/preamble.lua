-- Players hold position; out-of-play scenarios drive the ball with an initial velocity.
function take_or_hold_attack()
    local ball = ball_position()
    if count_teammates_around(ball, distance(my_position(), ball)) == 0 then
        return run_to_position(ball)
    end
    return run_to_attack_position()
end
