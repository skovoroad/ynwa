let forwards = teammates[9, 10, 11]
for p in forwards
order by distance_to_me asc
where
    is_ahead(pos = p, of = my_position)
do
    decision: pass_to p
end for
for p in forwards
order by distance_to_me asc
do
    decision: pass_to p
end for
