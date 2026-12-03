# Proposal

## Why

On a possession change, `BallPossessionSystem` currently transitions all 22 players to `DecisionState::Requested` in the same tick before `ActionSystem` applies the new owner's decision. Every other player therefore observes stale (often zero) `ball_state.velocity` — causing `chase_ball` to aim at an empty spot without lead — and gets their `reaction_rate` timer reset, erasing the advantage of high `reaction_rate` players during turnovers.

## What Changes

- Update `BallPossessionSystem` (`ynwa-core/src/systems/ball_possession.rs`) so that on ownership change it sets `DecisionState::Requested` **only** for the new ball owner (`winner`), leaving all other players' `DecisionState` untouched so they react according to their own `PlayerReactionSystem` timers (`reaction_rate`).
- Update `ynwa-core/src/tests/ball_possession_tests.rs` (and any affected integration tests) to assert winner-only wake-up on free-ball pickup and tackle steals, while preserving other players' existing `DecisionState` (including already-`Requested` players).

## Capabilities

### New Capabilities
<!-- None -->

### Modified Capabilities
- `core-simulation`:
  - Replaces `Ball Possession Tackle Contest and Transition Side Effects` with `Ball Possession Tackle Contest and Winner-Only Wake-Up` (sets `DecisionState::Requested` only on the winner, leaving all other players to `PlayerReactionSystem`; updates scenarios `Deterministic tie-breaking and winner-only wake-up on possession change` and `Stronger challenger steals possession from owner`, preserving `Owner defends possession against a weaker or equal challenger` and `Won tackle is not immediately reversed by the former owner`).

## Impact

- `ynwa-core/src/systems/ball_possession.rs`
- `ynwa-core/src/tests/ball_possession_tests.rs`
- Potentially `ynwa-core/src/systems/integration_tests.rs` or `ynwa-integration-testing` if any test relies on immediate non-winner wake-up upon possession change.
- No changes to `ActionSystem`, `PhysicsSystem`, `PlayerReactionSystem`, `ReplayDriver`, Lua scripts, or wire contracts.
