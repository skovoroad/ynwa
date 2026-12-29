let forwards = teammates[9, 10]
for p in forwards
where
    is_free(player = p) and is_ahead(pos = p, of = my_position)
do
    decision: pass_to p
end for
let wingers = teammates[7, 11]
for p in wingers
where
    is_free(player = p) and is_ahead(pos = p, of = my_position)
do
    decision: pass_to p
end for
if my_position in opponent_penalty_area then
    decision: shoot_to_goal
end if
decision: run_to opponent_penalty_area because "experimental"
