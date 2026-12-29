if distance(from = my_position, to = ball_position) < 10 then
    decision: chase_ball because "midfielder_without_ball"
else
    decision: run_to defence_position because "midfielder_without_ball"
end if
