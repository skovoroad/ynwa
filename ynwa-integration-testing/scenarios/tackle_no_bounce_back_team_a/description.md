# tackle_no_bounce_back_team_a

## Purpose

Checks that a won tackle is not reversed by the former owner. The stronger chaser
(`tackle_rate = 100`) wins the ball from a weaker carrier (`tackle_rate = 10`), and the ball must
change hands exactly once: the `TACKLE_COOLDOWN = 1.0` s cooldown keeps the former owner from
stealing it back.

## Initial state

- Stage: `Play`.
- Player 1 of team B carries the ball and holds it (`tackle_rate = 10`).
- Player 1 of team A stands 6.0 m away and chases the ball (`tackle_rate = 100`,
  `speed_rate = 50`, `reaction_rate = 100`).
- No other players are on the field.

## Action

- The chaser closes the distance and enters the 1.0 m possession radius, so the `tackle_rate`
  contest runs with the carrier defending.
- The chaser wins and the ball changes hands once (`PossessionChange` to team A #1).
- Both players stay in contact, so the contest re-runs after every cooldown; the stronger owner
  retains each time and no further `PossessionChange` is recorded.
- The run continues to the 10.0 s time stop (ten cooldown cycles).

## Checks

- A `PossessionChange` to team A #1 is recorded.
- A possession change back to the original carrier would stop the run by the bounce-back journal
  criterion, so `[expect.stop] when = "time"` fails whenever the tackle gets reversed.
- The final state still has team A #1 in possession.
- The matching `tackle_no_bounce_back_team_b` scenario mirrors the same play in team B orientation.
