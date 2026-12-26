# chase_moving_ball_team_a

## Purpose

Checks that `chase_ball()` intercepts a rolling free ball by running to its lead point instead of its snapshot position.

## Initial state

- Stage: `Play`.
- The ball is free at `(34, 40)`, rolling obliquely with velocity `(2.4, 3.2)` and decelerating at the engine's ball friction.
- Player 1 of team A stands at `(34, 25)` with `speed_rate = 70` and `reaction_rate = 10` (a 3.0 s decision interval).
- One team B player stands away from the play.

## Action

- Player 1 receives a single `chase_ball()` decision on the first tick and runs to the two-step refined, forward-biased lead point of the constant-deceleration free-ball prediction (`CHASE_LEAD_BIAS = 1.2`, `MAX_CHASE_LEAD_TIME = 2.5 s`). Each prediction step caps the horizon at the ball's stopping time `ball_speed / BALL_FRICTION`, so the target never overshoots the stopping point. The oblique velocity exercises both lead components.

## Checks

- The recorded `Run` decision targets the lead point `(35.37143, 41.82857)`, the ball's stopping point.
- Player 1 reaches the lead point and gains possession (`PossessionChange`) before his next decision tick.
- The matching `_team_b` scenario mirrors the same play in team B's orientation.
