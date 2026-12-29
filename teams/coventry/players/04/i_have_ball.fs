let targets = teammates[6, 8, 7, 11]
for p in targets
order by distance_to_me asc
where
    is_free(player = p) and is_ahead(pos = p, of = my_position)
do
    decision: pass_to p
end for
decision: run_to attack_position
