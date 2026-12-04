# ball_control_lost_empty_sector_team_a

## Purpose

Checks that a team A kick into empty space (no team A player ahead in the forward control sector)
makes `context.ball.owner_team = "None"` while the ball rolls, so waking players of both teams
dispatch `ball_is_free`.

## Initial state

- Stage: `Play`.
- Player 1 of team A owns the ball at `(34, 52)`.
- Player 2 of team A stands behind the ball at `(34, 40)`, outside the forward sector.
- One team B player stands away from the play.

## Action

- Player 1 kicks the ball straight ahead into empty space on the first tick.
- After their `0.5 s` reaction intervals, team A player 2 and team B player 1 wake while the ball
  is still rolling and both report `ball_is_free` because no team A player lies in the sector.

## Checks

- Player 1 records a `KickOutcome`.
- Team A player 2 records a `decision_assigned` with reason `ball_is_free_team_a`.
- Team B player 1 records a `decision_assigned` with reason `ball_is_free_team_b`.
- The matching `_team_b` scenario mirrors the same play in team B's orientation.
