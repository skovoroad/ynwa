# ball_control_lost_empty_sector_team_b

## Purpose

Mirror of `ball_control_lost_empty_sector_team_a`: checks that a team B kick into empty space (no
team B player ahead in the forward control sector) makes `context.ball.owner_team = "None"` while
the ball rolls in team B's mirrored orientation.

## Initial state

- Stage: `Play`.
- Player 1 of team B owns the ball at `(34, 52.61538)` (`(34, 52)` in team B's orientation).
- Player 2 of team B stands behind the ball at `(34, 64.61538)` (`(34, 40)` in team B's
  orientation), outside the forward sector.
- One team A player stands away from the play.

## Action

- Player 1 kicks the ball straight ahead into empty space on the first tick.
- After their `0.5 s` reaction intervals, team B player 2 and team A player 1 wake while the ball
  is still rolling and both report `ball_is_free` because no team B player lies in the sector.

## Checks

- Player 1 records a `KickOutcome`.
- Team B player 2 records a `decision_assigned` with reason `ball_is_free_team_b`.
- Team A player 1 records a `decision_assigned` with reason `ball_is_free_team_a`.
- Running the matching `_team_a` and `_team_b` scenarios demonstrates that tactical ball control
  is orientation-independent.
