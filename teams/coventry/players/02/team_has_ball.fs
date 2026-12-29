if is_among_closest_to_ball(count = 1) then
    decision: chase_ball
end if
if is_behind(pos = ball, of = my_position) then
    decision: run_to defence_position
end if
decision: run_to attack_position
