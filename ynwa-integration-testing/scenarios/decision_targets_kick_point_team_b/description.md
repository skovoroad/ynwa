# decision_targets_kick_point_team_b

## Purpose

Checks the `DecisionAssigned` record for a `Kick` decision with a `point` target produced by team B's script.

## Initial state

- Stage: `Play`.
- The deciding player is player 1 of team B; the ball is free and away from all players.

## Action

The player script always returns the same decision, so the assignment is evaluated on the first tick.

## Checks

- A `DecisionAssigned` is recorded for player 1 of team B.
- Its decision kind is `Kick` and its reason is `target:kick | kick_to_position(10.0,20.0)`.
- Its target is `point`; coordinate targets are asserted in display orientation (team B's local target converted to the field orientation).
- The run stops on time (about 2 s) so the recording can be replayed visually.
