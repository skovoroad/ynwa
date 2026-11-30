# Spec Delta

## MODIFIED Requirements

### Requirement: Ball Possession Candidate Selection and Cooldown

`BallPossessionSystem` SHALL return immediately in `Setup(_)` or while `timestamp - last_possession_change_time < 0.2` s (`POSSESSION_COOLDOWN`). Otherwise, it SHALL collect players within `<= 1.0` m (`POSSESSION_RADIUS`): for a free ball, all nearby players are candidates; for a possessed ball (`Some(owner)`), nearby opponents (`team != owner_team`) are collected and, if non-empty, `owner` is included alongside them (teammates stay excluded). Empty lists MUST leave state unchanged.

#### Scenario: Teammates never steal from current ball owner
- **WHEN** a player possesses the ball while teammates are within the `1.0` m radius and all opponents are beyond `1.0` m
- **THEN** no opponents are eligible, `ball_state.possessed_by` stays unchanged, and neither the `0.2` s cooldown nor `PossessionChange` is triggered

#### Scenario: Failed tackle activates cooldown without possession transition
- **WHEN** an opponent enters `<= 1.0` m of a possessed ball after cooldown and loses the `tackle_rate` contest to the current owner
- **THEN** `ball_state.possessed_by` remains unchanged, `last_possession_change_time` is updated to `timestamp` (activating the `0.2` s cooldown against immediate per-tick re-rolls), `needs_decision` is not triggered, and no `PossessionChange` event is emitted

### Requirement: Ball Possession Tackle Contest and Transition Side Effects

In `BallPossessionSystem`, a single candidate wins without RNG; multiple candidates are scored in ascending `player_index` order via `rng.randomize(tackle_rate as f32, 0.5)` (`±50%` at `temperature = 1.0`) and sorted descending (current owner wins ties; else lower index). Every contest MUST set `last_possession_change_time = timestamp`; only an ownership change MUST update `possessed_by` and `last_possessing_team`, wake **all** players (`needs_decision = true`), and emit `PossessionChange`.

#### Scenario: Deterministic tie-breaking and global wake-up on possession change
- **WHEN** multiple candidates within `1.0` m contest a free ball after cooldown and tie on effective tackle score (such as equal `tackle_rate` at `temperature = 0.0`)
- **THEN** the candidate with the lowest `player_index` wins possession, `last_possessing_team` becomes that winner's team, all players get `needs_decision = true`, and `JournalEvent::PossessionChange` is recorded

#### Scenario: Owner defends possession against a weaker or equal challenger
- **WHEN** a ball owner (`tackle_rate = 70`) is challenged within `1.0` m by an opponent with lower or equal `tackle_rate` (`<= 70`) at `temperature = 0.0` (regardless of whether the owner is on Team A or Team B)
- **THEN** the owner wins the contest and retains possession, `last_possession_change_time` advances to `timestamp`, and no `PossessionChange` event is recorded

#### Scenario: Stronger challenger steals possession from owner
- **WHEN** a ball owner (`tackle_rate = 60`) is challenged within `1.0` m by an opponent with strictly higher `tackle_rate` (`80`) at `temperature = 0.0` (or wins an RNG upset at `temperature > 0.0`)
- **THEN** the challenger wins possession, `possessed_by` and `last_possessing_team` update to the challenger, `last_possession_change_time` advances to `timestamp`, all players get `needs_decision = true`, and `JournalEvent::PossessionChange` is recorded
