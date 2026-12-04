# ball_control_retained_pass_team_b

## Purpose

Mirror of `ball_control_retained_pass_team_a`: checks that a team B pass keeps
`context.ball.owner_team = "B"` while the ball rolls toward a teammate inside the forward control
sector in team B's mirrored orientation.

## Initial state

- Stage: `Play`.
- Player 1 of team B owns the ball at `(34, 52.61538)` (`(34, 52)` in team B's orientation).
- Player 2 of team B stands `25 m` ahead at `(34, 27.61538)` (`(34, 77)` in team B's orientation),
  inside the forward sector of the pass.
- Player 3 of team B stands off the ball at `(44, 42.61538)` (`(24, 62)` in team B's orientation)
  with a fast reaction rate so it re-decides while the ball is still rolling.
- One team A player stands far from the play.

## Action

- Player 1 kicks toward player 2 on the first tick.
- Player 3 first sees a possessed ball and reports `team_has_ball_possessed`; after its
  `0.5 s` reaction interval it wakes while the ball is free and reports `team_has_ball_in_flight`.
- Player 2 receives the pass once the ball reaches it.

## Checks

- Player 1 records a `KickOutcome`.
- Player 3 records a `decision_assigned` with reason `team_has_ball_in_flight`.
- Player 2 receives the ball (`PossessionChange`) with `last_possessing_team = "B"`.
- Running the matching `_team_a` and `_team_b` scenarios demonstrates that tactical ball control
  is orientation-independent.
