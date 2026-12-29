let forwards = teammates[9, 10, 11]
let shooting_zone = region I32:R40
if my_position in shooting_zone then
    decision: shoot_to_goal
end if
if count_opponents_around(pos = my_position, radius = 5) > 0 then
    for p in forwards
    where
        is_free(player = p)
    do
        decision: pass_to p
    end for
end if
decision: run_to shooting_zone
