# lead_pass_moving_teammate_team_a

## Purpose

Checks that a pass by team A leads a moving teammate instead of targeting their snapshot position.

## Initial state

- Stage: `Play`.
- Player 1 of team A owns the ball at `(27, 40)`.
- Player 2 of team A stands at `(34, 40)` and runs straight towards `(34, 95)` under `team_has_ball`.
- One team B player stands away from the play.

## Action

- Player 2 starts running on the first tick.
- Player 1 holds the ball for its first decision and then calls `pass_to(teammate(2))`, so player 2 already has a non-zero velocity when the kick is taken.
- `pass_to` computes a two-step refined, forward-biased velocity-led target using the effective pass speed `PASS_ESTIMATE_V0 = 0.9 * PASS_SPEED`, `PASS_LEAD_BIAS = 1.15`, and `MAX_PASS_LEAD_TIME = 2.2 s`, and aims the kick at that point.

## Checks

- Player 1 records a `KickOutcome`.
- Player 2 receives the ball (`PossessionChange`) after the 1.0 s `POSSESSION_COOLDOWN`, because the leading pass intersects his running path within `POSSESSION_RADIUS`.
- The matching `_team_b` scenario mirrors the same play in team B's orientation.
