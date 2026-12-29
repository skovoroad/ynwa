let target_region = region E8:V20
if ball_position in target_region then
    decision: chase_ball because "6/8 logic"
end if
let d = distance(from = my_position, to = ball_position)
if d < 15 then
    decision: chase_ball
end if
decision: run_to defence_position
