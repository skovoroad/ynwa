# chase_ball_carrier_team_b

## Purpose

Mirror of `chase_ball_carrier_team_a`: checks that `chase_ball()` leads a moving ball carrier in team B's mirrored orientation, so a defending player intercepts a carrier whose path is perpendicular to the defender's approach.

## Initial state

- Stage: `Play`.
- Player 1 of team A carries the ball at `(34, 34.61538)` (`(34, 70)` in team B's orientation) and runs along Z towards `(34, 95)` at `speed_rate = 50` (6.79 m/s), so the ball moves with a non-zero velocity once physics has run.
- Player 1 of team B stands at `(44.185, 48.19538)` (`(23.815, 56.42)` in team B's orientation), with `speed_rate = 50` and `reaction_rate = 100` (a 0.5 s decision interval).
- No other players are on the field.

## Action

- Player 1 holds on its first decision, which lets the carrier's velocity reach `ball_state.velocity`.
- On its second decision it calls `chase_ball()`: with the possessed ball moving, the two-step refined, forward-biased lead (constant-velocity possessed-ball prediction, `CHASE_LEAD_BIAS = 1.2`, `MAX_CHASE_LEAD_TIME = 2.5 s`) yields `(34, 51.23904)` in display coordinates, 3.04 m further along the carrier's path than the player's initial position.
- The player runs diagonally to the lead point and intercepts the carrier around `t = 2.06 s`, about 1.54 s after the chase decision.

## Checks

- The recorded `Run` decision targets the friction-free possessed-ball lead point `(34, 51.23904)` in display coordinates (the free-ball stopping-time cap is not applied because the ball is possessed).
- Player 1 intercepts the carrier (`PossessionChange` to team B #1) while the carrier is still moving, before the 3.0 s safety limit.
- Running the matching `_team_a` and `_team_b` scenarios demonstrates that leading a moving carrier is orientation-independent.
