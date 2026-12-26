# chase_moving_ball_intercept_team_b

## Purpose

Mirror of `chase_moving_ball_intercept_team_a`: checks that `chase_ball()` steers the player to the perpendicular lead point of a rolling free ball in team B's mirrored orientation.

This complements `chase_moving_ball_team_b`, where the player and the ball move along the same line and the player arrives only after the ball has stopped.

## Initial state

- Stage: `Play`.
- The ball is free at `(34, 64.61538)` (`(34, 40)` in team B's orientation), rolling with display velocity `(0, -8)` (`(0, 8)` in team B's orientation) and decelerating at the engine's ball friction.
- Player 1 of team B stands at `(48, 52.61538)` (`(20, 52)` in team B's orientation), level with the ball's future stopping point, with `speed_rate = 70` and `reaction_rate = 10` (a 3.0 s decision interval).
- One team A player stands away from the play.

## Action

- Player 1 receives a single `chase_ball()` decision on the first tick and runs towards the two-step refined, forward-biased lead point of the constant-deceleration free-ball prediction. The ball's stopping time `ball_speed / BALL_FRICTION = 8 / 3.5 ≈ 2.29 s` caps the prediction at the stopping point `(34, 55.472523)` in display coordinates, 9.143 m ahead of the ball's initial position.

## Checks

- The recorded `Run` decision targets the lead point `(34, 55.472523)` in display coordinates.
- Player 1 and the ball meet and possession (`PossessionChange`) happens before the 2.6 s safety limit while the ball is still rolling, and the player runs perpendicular to the ball's path.
- Running the matching `_team_a` and `_team_b` scenarios demonstrates that lead targeting is orientation-independent.
