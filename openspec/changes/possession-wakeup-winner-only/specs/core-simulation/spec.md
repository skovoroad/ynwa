# Spec Delta

## REMOVED Requirements

### Requirement: Ball Possession Tackle Contest and Transition Side Effects
**Reason**: Global wake-up of all 22 players on possession change caused non-winners to evaluate scripts on stale `ball_state.velocity` before `ActionSystem` applied the new owner's decision and reset every player's `reaction_rate` timer.
**Migration**: Replaced by `Ball Possession Tackle Contest and Winner-Only Wake-Up`, which wakes only the winning player and leaves all other players to `PlayerReactionSystem`.

## ADDED Requirements

### Requirement: Ball Possession Tackle Contest and Winner-Only Wake-Up

A single candidate wins without RNG; multiple candidates are scored in ascending `player_index` order via `rng.randomize(tackle_rate as f32, 0.5)` and sorted descending (current owner wins ties; else lower index). Every contest or claim MUST set `possession_cooldown_until = timestamp + 1.0`. Ownership changes MUST update `possessed_by`, `ball_state.velocity`, and `last_possessing_team`, set only the winner to `DecisionState::Requested`, and emit `PossessionChange`.

#### Scenario: Deterministic tie-breaking and winner-only wake-up on possession change
- **WHEN** multiple candidates within `1.0` m contest a free ball after cooldown and tie on effective tackle score (such as equal `tackle_rate` at `temperature = 0.0`)
- **THEN** the candidate with the lowest `player_index` wins possession, `ball_state.velocity` is immediately set to that winner's velocity, `ball_state.possession_cooldown_until` becomes `timestamp + 1.0`, `last_possessing_team` becomes that winner's team, only the winner transitions to `DecisionState::Requested` (all other players keep their existing `DecisionState`, including already-`Requested` players), and `JournalEvent::PossessionChange` is recorded

#### Scenario: Owner defends possession against a weaker or equal challenger
- **WHEN** a ball owner (`tackle_rate = 70`) is challenged within `1.0` m by an opponent with lower or equal `tackle_rate` (`<= 70`) at `temperature = 0.0` (regardless of whether the owner is on Team A or Team B)
- **THEN** the owner wins the contest and retains possession, `ball_state.possession_cooldown_until` becomes `timestamp + 1.0`, player `DecisionState` values remain unchanged, and no `PossessionChange` event is recorded

#### Scenario: Stronger challenger steals possession from owner
- **WHEN** a ball owner (`tackle_rate = 60`) is challenged within `1.0` m by an opponent with strictly higher `tackle_rate` (`80`) at `temperature = 0.0` (or wins an RNG upset at `temperature > 0.0`)
- **THEN** the challenger wins possession, `possessed_by`, `ball_state.velocity`, and `last_possessing_team` update to the challenger, `ball_state.possession_cooldown_until` becomes `timestamp + 1.0`, only the challenger transitions to `DecisionState::Requested` (the former owner and all other players keep their existing `DecisionState`), and `JournalEvent::PossessionChange` is recorded

#### Scenario: Won tackle is not immediately reversed by the former owner
- **WHEN** a contest at `timestamp = t` changes ownership to a stronger challenger and the former owner remains within `1.0` m of the ball during the following second
- **THEN** `BallPossessionSystem` runs no further contest until `t + 1.0`, so `possessed_by` stays with the challenger and no `PossessionChange` is emitted before `t + 1.0`
