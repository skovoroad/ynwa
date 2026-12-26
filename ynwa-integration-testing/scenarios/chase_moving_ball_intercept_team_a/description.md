# chase_moving_ball_intercept_team_a

## Purpose

Checks that `chase_ball()` steers the player to the lead point of a rolling free ball when the player's and the ball's paths are perpendicular, so a wrong lead direction or magnitude makes the player miss.

This complements `chase_moving_ball_team_a`, where the player and the ball move along the same line and the player arrives only after the ball has stopped.

## Initial state

- Stage: `Play`.
- The ball is free at `(34, 40)`, rolling towards the opponent goal with velocity `(0, 8)` and decelerating at the engine's ball friction.
- Player 1 of team A stands at `(20, 52)`, level with the ball's future stopping point, with `speed_rate = 70` and `reaction_rate = 10` (a 3.0 s decision interval).
- One team B player stands away from the play.

## Action

- Player 1 receives a single `chase_ball()` decision on the first tick and runs towards the two-step refined, forward-biased lead point of the constant-deceleration free-ball prediction. The ball's stopping time `ball_speed / BALL_FRICTION = 8 / 3.5 ≈ 2.29 s` caps the prediction at the stopping point `(34, 49.142857)`, 9.143 m ahead of the ball's initial position.

## Checks

- The recorded `Run` decision targets the lead point `(34, 49.142857)`.
- Player 1 and the ball meet and possession (`PossessionChange`) happens before the 2.6 s safety limit while the ball is still rolling, and the player runs perpendicular to the ball's path.
- The matching `_team_b` scenario mirrors the same play in team B's orientation.
