let shooting_zone = region I27:R40
if my_position in shooting_zone then
    decision: shoot_to_goal
end if
decision: run_to shooting_zone
