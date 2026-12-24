if distance(from = my_position, to = ball_position) < 10 then
    decision: chase_ball because "goolkeeper's jump"
end if

if ball_position in left_half then
    decision: run_to region M1:M2 because "left side"
end if

if ball_position in right_half then
    decision: run_to region N1:N2 because "right side"
end if

decision: default_goalkeeper_cover_position
