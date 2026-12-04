# Design

## Context

See `proposal.md` for motivation. Currently, `possession_cooldown_until = timestamp + TACKLE_COOLDOWN` is set in two places: unconditionally in `BallPossessionSystem::update` (`ynwa-core/src/systems/ball_possession.rs`) and again inside `Game::assign_possession` (`ynwa-core/src/game.rs`). As a result, even an uncontested free-ball pickup (`candidates.len() == 1`) grants `1.0` s of tackle immunity, and `game.rs` carries a cross-module dependency on `ball_possession::TACKLE_COOLDOWN`.

## Goals / Non-Goals

**Goals:**
- Limit `TACKLE_COOLDOWN` activation to actual multi-candidate contests (`candidates.len() >= 2`).
- Keep `Game::assign_possession` focused strictly on possession state and `PossessionChange` journaling.
- Preserve existing behavior for contested free-ball pickups, defended tackles, won tackles, kicks (`KICK_COOLDOWN`), and restarts.

**Non-Goals:**
- Changing `TACKLE_COOLDOWN` duration (`1.0` s) or `KICK_COOLDOWN` duration (`0.2` s).
- Adding a per-pair cooldown or logging contest events (handled in a separate change).

## Decisions

### Decision 1: Gate `TACKLE_COOLDOWN` on `candidates.len() >= 2`
In `BallPossessionSystem::update`:
- When `current_owner` is `Some(_)`, `find_nearby_players` only returns non-empty when at least one opponent is within `POSSESSION_RADIUS`, and then inserts `owner`, so `candidates.len() >= 2` always holds for tackles.
- When `current_owner` is `None`, `candidates.len() == 1` is an uncontested pickup and `candidates.len() >= 2` is a contested loose-ball duel.
- Setting `possession_cooldown_until = timestamp + TACKLE_COOLDOWN` iff `candidates.len() >= 2` handles both cases cleanly with a single condition.

**Alternative considered:** Checking `current_owner.is_some()` only (no cooldown on any free-ball pickup). Rejected because a contested loose-ball duel (`candidates.len() >= 2`) leaves the loser inside `1.0` m on the very next tick, causing immediate re-rolls and ball ping-pong.

### Decision 2: Remove cooldown mutation from `Game::assign_possession`
`Game::assign_possession` is called from only two sites:
1. `BallPossessionSystem::update` (which already owns `TACKLE_COOLDOWN`).
2. `ynwa-football/src/game_manager.rs` when transitioning into `GameStage::Restart(_)` (where `BallPossessionSystem` is inactive until `ActionSystem` executes the kick and sets `KICK_COOLDOWN`).

Removing `self.state.ball_state.possession_cooldown_until = timestamp + TACKLE_COOLDOWN` from `Game::assign_possession` eliminates the redundant assignment and removes the `pub(crate) const TACKLE_COOLDOWN` leak into `game.rs`.

## Risks / Trade-offs

- **Tight-marking pickup**: An opponent standing at `1.05` m during a free-ball pickup can contest on the very next tick once they enter `1.0` m. → Acceptable and physically desirable (pressing on reception); `DecisionSystem` and `ActionSystem` still run in the same step after `BallPossessionSystem`, so a receiver scripted to one-touch pass still kicks before the next tick.
- **Existing unit tests**: Tests in `ynwa-core/src/tests/ball_possession_tests.rs` that assert `possession_cooldown_until == timestamp + 1.0` after a single-player free-ball pickup will need to be updated to match the new spec.

## Test strategy

All tests live in `ynwa-core/src/tests/ball_possession_tests.rs` and trace to `Ball Possession Tackle Contest and Winner-Only Wake-Up`:

- **Uncontested free-ball pickup leaves cooldown unchanged** (traces to *Uncontested free-ball pickup does not activate tackle cooldown*): single player within `1.0` m of free ball at `t = 1.0` with `possession_cooldown_until = 0.0` claims possession, and `possession_cooldown_until` remains `0.0`.
- **Immediate tackle after uncontested pickup** (traces to *Uncontested free-ball pickup does not activate tackle cooldown*): player A claims free ball uncontested at `t = 1.0`; stronger opponent B enters `<= 1.0` m at `t = 1.1` (`< t + 1.0`); contest runs immediately, B wins possession, and `possession_cooldown_until` advances to `2.1`.
- **Contested free-ball pickup still activates cooldown** (traces to *Deterministic tie-breaking and winner-only wake-up on possession change*): two players within `1.0` m of free ball at `t = 1.0` contest it; winner claims possession and `possession_cooldown_until == 2.0`.
- **Defended and won tackles still activate cooldown** (traces to *Owner defends possession...*, *Stronger challenger steals...*, *Won tackle is not immediately reversed...*): existing tests remain green without weakening.
- **Uncontested pickup during prior expired cooldown** (boundary): `possession_cooldown_until = 0.5`, single player claims free ball at `t = 1.0` -> `possession_cooldown_until` stays `0.5` (unchanged, not reset to `0.0` and not advanced to `2.0`).

