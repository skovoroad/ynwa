# chase_ball_carrier_team_b

## Purpose

Mirror of `chase_ball_carrier_team_a`: checks that `chase_ball()` leads a moving ball carrier in team B's mirrored orientation, so a defending player intercepts a carrier whose path is perpendicular to the defender's approach.

## Initial state

- Stage: `Play`.
- Player 1 of team A carries the ball at `(34, 34.61538)` (`(34, 70)` in team B's orientation) and runs along Z towards `(34, 95)` at `speed_rate = 50` (6.79 m/s), so the ball moves with a non-zero velocity once physics has run.
- Player 1 of team B stands at `(44.185, 48.19538)` (`(23.815, 56.42)` in team B's orientation), `v * MAX_LEAD_TIME` ahead of the carrier's current position, with `speed_rate = 50` and `reaction_rate = 100` (a 0.5 s decision interval).
- No other players are on the field.

## Action

- Player 1 holds on its first decision, which lets the carrier's velocity reach `ball_state.velocity`.
- On its second decision it calls `chase_ball()`: with the possessed ball now moving, `t_est = MAX_LEAD_TIME = 1.5 s` and the lead point is `(34, 48.19516)` in display coordinates, directly to the player's right in team orientation.
- The player runs straight along X for 10.185 m at 6.79 m/s, arriving at the lead point at `t = 1.5 s`, exactly when the carrier crosses it.

## Checks

- The recorded `Run` decision targets the friction-free lead point `(34, 48.19516)` (the free-ball stopping-time cap is not applied because the ball is possessed).
- Player 1 intercepts the carrier (`PossessionChange` to team B #1) while the carrier is still moving, before the 3.0 s safety limit.
- Running the matching `_team_a` and `_team_b` scenarios demonstrates that leading a moving carrier is orientation-independent.
