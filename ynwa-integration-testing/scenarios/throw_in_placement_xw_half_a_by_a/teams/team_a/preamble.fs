block take_or_hold_attack
    let ball = ball_position
    if count_teammates_around(pos = ball, radius = distance(from = my_position, to = ball)) == 0 then
        decision: run_to ball
    end if
    decision: run_to attack_position
end block
