let target_zone = region C30:G40

if my_position in target_zone then
    use pass_to_free_or_nearest_attackers
end if

decision: run_to target_zone because "fullback 2 logic"
