# Proposal

## Why

When a player claims a free ball with no nearby opponent (`current_owner == None` and `candidates.len() == 1`), `BallPossessionSystem` and `Game::assign_possession` currently start `TACKLE_COOLDOWN` (`1.0` s). This grants the carrier a full second of tackle immunity (~6.8 m of running at average speed), allowing them to run straight through nearby defenders without triggering a tackle contest.

## What Changes

- Do not set `ball_state.possession_cooldown_until` on an uncontested free-ball pickup (`current_owner == None` and `candidates.len() == 1`).
- Keep `TACKLE_COOLDOWN` (`1.0` s) on every multi-candidate contest (`candidates.len() >= 2`): both tackles against a current owner (won or defended) and contested free-ball pickups (so the winner of a loose-ball duel is not immediately re-contested on the next tick).
- Remove cooldown mutation from `Game::assign_possession` so cooldown policy stays owned by `BallPossessionSystem` and `ActionSystem` rather than being coupled to every ownership assignment.

## Capabilities

### New Capabilities
<!-- None -->

### Modified Capabilities
- `core-simulation`: Modify `Ball Possession Tackle Contest and Winner-Only Wake-Up` so only multi-candidate contests (`candidates.len() >= 2`) advance `possession_cooldown_until` to `timestamp + 1.0`, while an uncontested free-ball claim leaves `possession_cooldown_until` unchanged.
  - Added scenario: `Uncontested free-ball pickup does not activate tackle cooldown` (acceptance test verifying that a single candidate claiming a free ball leaves `possession_cooldown_until` unchanged and can be tackled immediately when an opponent enters `<= 1.0` m).
  - Unchanged/confirmed scenarios: `Deterministic tie-breaking and winner-only wake-up on possession change` (multi-candidate free-ball contest still sets cooldown), `Owner defends possession against a weaker or equal challenger`, `Stronger challenger steals possession from owner`, `Won tackle is not immediately reversed by the former owner`.

## Impact

- `ynwa-core/src/game.rs`: `Game::assign_possession` updates `possessed_by`, `last_possessing_team`, and emits `PossessionChange` without modifying `possession_cooldown_until` (also removes the `TACKLE_COOLDOWN` import from `game.rs`).
- `ynwa-core/src/systems/ball_possession.rs`: `BallPossessionSystem::update` sets `possession_cooldown_until = timestamp + TACKLE_COOLDOWN` only when `candidates.len() >= 2`.
- `ynwa-core/src/tests/ball_possession_tests.rs`: Update existing uncontested-pickup cooldown assertions and add tests covering uncontested pickup followed by immediate tackle.

