# ball_control_retained_pass_team_a

## Purpose

Checks that a team A pass keeps `context.ball.owner_team = "A"` while the ball rolls toward a
teammate inside the forward control sector, so an off-ball teammate wakes up in flight and
dispatches `team_has_ball`.

## Initial state

- Stage: `Play`.
- Player 1 of team A owns the ball at `(34, 52)`.
- Player 2 of team A stands `25 m` ahead at `(34, 77)`, inside the forward sector of the pass.
- Player 3 of team A stands off the ball at `(24, 62)` with a fast reaction rate so it re-decides
  while the ball is still rolling.
- One team B player stands far from the play.

## Action

- Player 1 kicks toward player 2 on the first tick.
- Player 3 first sees a possessed ball and reports `team_has_ball_possessed`; after its
  `0.5 s` reaction interval it wakes while the ball is free and reports `team_has_ball_in_flight`,
  proving `owner_team` stayed `"A"` without possession.
- Player 2 receives the pass once the ball reaches it.

## Checks

- Player 1 records a `KickOutcome`.
- Player 3 records a `decision_assigned` with reason `team_has_ball_in_flight`.
- Player 2 receives the ball (`PossessionChange`) with `last_possessing_team = "A"`.
- The matching `_team_b` scenario mirrors the same play in team B's orientation.
