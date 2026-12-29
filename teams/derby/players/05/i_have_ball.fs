let midfielders = teammates[6, 7, 8]
for p in midfielders
order by distance_to_me asc
where
    is_ahead(pos = p, of = my_position)
do
    decision: pass_to p
end for
for p in midfielders
order by distance_to_me asc
do
    decision: pass_to p
end for
