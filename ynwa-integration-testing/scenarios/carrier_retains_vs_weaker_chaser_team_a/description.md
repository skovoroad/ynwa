# carrier_retains_vs_weaker_chaser_team_a

## Purpose

Checks that a weaker challenger cannot steal the ball through repeated contests. Before owner
participation in the tackle contest, any single opponent inside the possession radius stole the
ball automatically; now `tackle_rate` decides and ties go to the current owner.

## Initial state

- Stage: `Play`.
- Player 1 of team A carries the ball (`tackle_rate = 100`).
- Player 1 of team B is already 0.8 m from the ball and keeps chasing it
  (`tackle_rate = 10`, `speed_rate = 50`, `reaction_rate = 100`), so it stays inside the 1.0 m
  contest radius.
- No other players are on the field.

## Action

- Every second the contest re-runs with the carrier defending against the weaker chaser, and the
  carrier wins each time while the cooldown keeps re-gating to `timestamp + 1.0` s.
- The run continues to the 10.0 s time stop (ten contests).

## Checks

- A possession change to the chaser would stop the run by the steal journal criterion, so
  `[expect.stop] when = "time"` fails whenever the chaser wins the ball.
- The final state still has team A #1 in possession.
- The matching `carrier_retains_vs_weaker_chaser_team_b` scenario mirrors the same play in team B orientation.
