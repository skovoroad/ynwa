let target_zone = region U30:X40

if my_position in target_zone then
    let targets = teammates[9, 10, 7, 11]
    for p in targets
    where
        is_free(player = p)
    do
        decision: pass_to p
    end for
    for p in targets
    order by distance_to_me asc
    do
        decision: pass_to p
    end for
end if

decision: run_to target_zone because "fullback 3 logic"
