# directional_lead_pass_right_team_b

## Purpose

Checks that `kick_to position_right(pos = teammate 2, dist = 5.34310184)` leads a stationary team B receiver one
`AVG_PLAYER_SPEED * t_est` in the `right` direction even though the receiver has no
velocity at the moment the pass is decided. The pass is struck diagonally from the side of the
receiver's running line, so a pass without the lead would miss the receiver by about 5.3 m.

## Initial state

- Stage: `Play`.
- Player 1 of team B carries the ball at `{ x = 31.32844908, y = 0, z = 40.61538 }`: 12 m to the side of player 2's
  running line and 2.67 m ahead along it.
- Player 2 of team B stands still at `{ x = 34, y = 0, z = 52.61538 }`.
- Player 1 of team A stands far away and holds.

## Action

- On the first tick player 1 calls `kick_to position_right(pos = teammate 2, dist = 5.34310184)` while player 2 starts sprinting
  `right` at 6.79 m/s (`speed_rate = 50`, matching `AVG_PLAYER_SPEED`).
- The kick targets `{ x = 28.65689816, y = 0, z = 52.61538 }`, 5.34 m ahead of player 2's current position. The lead makes
  the ball travel exactly the passer-to-receiver distance, so it reaches the target at the same
  moment the receiver does.

## Checks

- The passer gets a `Kick` decision whose reason is `kick_to_position(39.3,52.0)` and whose target is
  the explicit directional lead point, 5.34 m ahead of the receiver rather than at their feet.
- A `KickOutcome` is recorded for the passer.
- Player 2 captures the pass on the run: a `PossessionChange` gives the ball to team B #2
  with `last_possessing_team = "B"` before the 4 s safety limit. Aiming at the receiver's
  current position would leave the ball ~5.3 m behind the runner, outside the 1 m possession
  radius, so the capture only happens because of the lead.
- The matching `_team_a` scenario mirrors the same play in the
  other team's orientation.
