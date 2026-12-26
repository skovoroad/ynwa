# chase_ball_carrier_team_a

## Purpose

Checks that `chase_ball()` leads a moving ball carrier instead of running to the carrier's snapshot position. A defending player must intercept a carrier whose path is perpendicular to the defender's approach.

## Initial state

- Stage: `Play`.
- Player 1 of team B carries the ball at `(34, 70)` and runs along Z towards `(34, 9.61538)` at `speed_rate = 50` (6.79 m/s), so the ball moves with a non-zero velocity once physics has run.
- Player 1 of team A stands at `(23.815, 56.42)`, 10.185 m to the left of the carrier, with `speed_rate = 50` and `reaction_rate = 100` (a 0.5 s decision interval).
- No other players are on the field.

## Action

- Player 1 holds on its first decision, which lets the carrier's velocity reach `ball_state.velocity`.
- On its second decision it calls `chase_ball()`: with the possessed ball moving, the two-step refined, forward-biased lead (constant-velocity possessed-ball prediction, `CHASE_LEAD_BIAS = 1.2`, `MAX_CHASE_LEAD_TIME = 2.5 s`) yields `(34, 53.376453)`, 3.04 m further along the carrier's path than the player's initial position.
- The player runs diagonally to the lead point and intercepts the carrier around `t = 2.06 s`, about 1.54 s after the chase decision.

## Checks

- The recorded `Run` decision targets the friction-free possessed-ball lead point `(34, 53.376453)` (the free-ball stopping-time cap is not applied because the ball is possessed).
- Player 1 intercepts the carrier (`PossessionChange` to team A #1) while the carrier is still moving, before the 3.0 s safety limit.
- The matching `_team_b` scenario mirrors the same play in team B's orientation.
