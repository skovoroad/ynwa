# Design

## Context

See `proposal.md` for motivation. In the live-match pipeline (`FootballGameManager -> PlayerReactionSystem -> BallPossessionSystem -> DecisionSystem -> ActionSystem -> PhysicsSystem`), `BallPossessionSystem::update` currently runs:

```rust
game.state.ball_state.velocity = game.state.player_states[winner].velocity;
for player_state in &mut game.state.player_states {
    player_state.decision = DecisionState::Requested;
}
game.assign_possession(winner, timestamp);
```

Because `DecisionSystem` runs immediately after `BallPossessionSystem` and before `ActionSystem`, every non-winner evaluates its script on `winner`'s pre-decision velocity (often `(0, 0)` when intercepting a loose ball after `Decision::Stop`), and has its `last_decision_time` reset by `DecisionSystem` — overriding `PlayerReactionSystem` scheduling.

## Goals / Non-Goals

**Goals:**
- Wake only `winner` on ownership change so the new ball carrier immediately decides what to do with the ball (`Run` / `Kick`).
- Let all other players react on their normal `PlayerReactionSystem` schedules, by which point `ActionSystem` and `PhysicsSystem` have applied the new owner's velocity or kick to `ball_state.velocity`.
- Preserve clean system boundaries with zero cross-tick state.

**Non-Goals:**
- Changing `PlayerReactionSystem` interval scaling (`0.5` s to `3.0` s).
- Adding a 1-tick deferred global wake-up or two-phase `DecisionSystem` execution.
- Changing `FootballGameManager::enter_play` (entering `Play` from `Setup`/`Restart` still wakes all players).

## Decisions

### 1. Winner-only wake-up vs. `T + 1` deferred global wake-up
- **Decision:** Replace the loop over `game.state.player_states` in `BallPossessionSystem` with `game.state.player_states[winner].decision = DecisionState::Requested;`.
- **Rationale:**
  - Eliminates stale `ball_state.velocity` reads for non-winners on both dribbling (`Run`) and first-touch passes (`Kick`).
  - Makes `reaction_rate` genuinely meaningful during turnovers instead of resetting all 22 timers simultaneously.
  - Introduces zero cross-tick state (no `pending_wakeup` field to synchronize with snapshots/replays) and keeps all 6 systems strictly decoupled.
- **Alternatives considered:**
  - `T + 1` deferred wake-up of remaining 21 players — rejected because it still neutralizes `reaction_rate` differences on turnovers and requires cross-tick state.
  - Two-phase `DecisionSystem` within tick `T` — rejected because it leaks `ActionSystem` kinematics and RNG (`Kick`) into `DecisionSystem`.

### 2. Preserve existing `DecisionState` of non-winners (including `Requested`)
- **Decision:** Do not overwrite non-winners' `DecisionState` at all.
- **Rationale:** If `PlayerReactionSystem` already marked a non-winner `Requested` on the same tick (or they are `Active(Run(_))` / `Idle`), `BallPossessionSystem` leaves that state intact.

## Risks / Trade-offs

- [Non-winners continue their previous decision for up to their `reaction_interval` (`0.5`–`3.0` s) after a turnover, including the former owner and goalkeeper] → Accepted by design: this makes `reaction_rate` impactful; if the resulting team inertia feels too slow in matches, `PlayerReactionSystem::reaction_interval` can be tuned separately.
- [Rare same-tick coincidence where a non-winner's `PlayerReactionSystem` timer expires on the exact tick of a possession change] → Accepted; affects at most an occasional single player rather than all 21.

## Test strategy

All unit tests live in `ynwa-core/src/tests/ball_possession_tests.rs`, with workspace regression checks across `ynwa-core`, `ynwa-football`, and `ynwa-integration-testing`:

1. **Free-ball pickup wakes only winner (`test_possession_change_triggers_decision` / updated assertion):**
   - Multiple players (candidates near ball + distant player) start in non-`Requested` states (`Idle` / `Active`).
   - After `BallPossessionSystem::update`, assert `player_states[winner].decision == DecisionState::Requested`, while losing candidate and distant player retain their prior `DecisionState`.
   - Traces to: `Ball Possession Tackle Contest and Winner-Only Wake-Up` (`Deterministic tie-breaking and winner-only wake-up on possession change`).

2. **Tackle steal wakes only challenger, not former owner (`test_tackle_contest_transfer_triggers_decisions` / updated assertion):**
   - Owner (`player 0`) and stronger challenger (`player 1`) start in `Idle` (plus an optional third bystander in `Active`).
   - After steal, assert `player_states[1].decision == DecisionState::Requested`, while former owner (`player 0`) and bystanders keep their prior `DecisionState`.
   - Traces to: `Ball Possession Tackle Contest and Winner-Only Wake-Up` (`Stronger challenger steals possession from owner`).

3. **Existing `Requested` state on non-winner is preserved:**
   - A non-winner already in `DecisionState::Requested` (e.g. from `PlayerReactionSystem`) remains `Requested` after another player wins possession.
   - Traces to: `Ball Possession Tackle Contest and Winner-Only Wake-Up` ("leaving all other players' `DecisionState` unchanged").

4. **Tie-breaking and failed-tackle tests (`ball_possession_tests.rs`):**
   - Verify tie-breaking tests assert `Requested` only on the lowest-index winner and unchanged state on losing tied candidates; verify failed tackle leaves all `DecisionState` unchanged.
   - Traces to: `Ball Possession Tackle Contest and Winner-Only Wake-Up` (`Deterministic tie-breaking and winner-only wake-up on possession change`, `Owner defends possession against a weaker or equal challenger`).
