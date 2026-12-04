# Spec Delta

## MODIFIED Requirements

### Requirement: Ball Possession Candidate Selection and Cooldown

`BallPossessionSystem` SHALL return immediately in `Setup(_)`, in `Restart(_)`, or while `timestamp < ball_state.possession_cooldown_until`. Otherwise, it SHALL collect players within 3D distance `<= 1.0` m (`POSSESSION_RADIUS`): for a free ball, all nearby players are candidates; for a possessed ball (`Some(owner)`), nearby opponents (`team != owner_team`) are collected and, if non-empty, `owner` is included alongside them (teammates stay excluded). Empty lists MUST leave state unchanged.

#### Scenario: Teammates never steal from current ball owner
- **WHEN** a player possesses the ball while teammates are within the `1.0` m radius and all opponents are beyond `1.0` m
- **THEN** no opponents are eligible, `ball_state.possessed_by` stays unchanged, and none of `possession_cooldown_until`, `PossessionContest`, or `PossessionChange` is triggered

#### Scenario: Failed tackle activates cooldown without possession transition
- **WHEN** an opponent enters `<= 1.0` m of a possessed ball at `timestamp >= ball_state.possession_cooldown_until` and loses the `tackle_rate` contest to the current owner
- **THEN** `ball_state.possessed_by` remains unchanged, `ball_state.possession_cooldown_until` is set to `timestamp + 1.0` (`TACKLE_COOLDOWN`), player `DecisionState` values are unchanged, `JournalEvent::PossessionContest` is emitted with `previous_owner = Some(owner)` and `winner = owner`, and no `PossessionChange` event is emitted

#### Scenario: Weaker challenger cannot steal through repeated contests
- **WHEN** a ball owner (`tackle_rate = 100`) is challenged within `1.0` m by an opponent (`tackle_rate = 10`) at `temperature = 0.0`, and the opponent remains within the `1.0` m radius across several seconds
- **THEN** each contest re-gates the cooldown to `timestamp + 1.0` and emits `JournalEvent::PossessionContest` with `winner = owner` while the owner retains, so `ball_state.possessed_by` stays with the owner and no `PossessionChange` to the challenger is emitted

### Requirement: Ball Possession Tackle Contest and Winner-Only Wake-Up

A single candidate wins without RNG; multiple candidates are scored in ascending `player_index` order via `rng.randomize(tackle_rate as f32, 0.5)` (current owner wins ties; else lower index). Multi-candidate contests (`candidates.len() >= 2`) MUST emit `JournalEvent::PossessionContest` (before any `PossessionChange`); uncontested claims MUST NOT. Ownership changes MUST update `possessed_by`, `ball_state.velocity`, `last_possessing_team`, wake only the winner, and emit `PossessionChange`.

#### Scenario: Uncontested free-ball pickup does not emit PossessionContest
- **WHEN** a single player within `1.0` m claims a free ball with no other candidates in radius
- **THEN** `JournalEvent::PossessionChange` is recorded and no `JournalEvent::PossessionContest` is emitted

#### Scenario: Deterministic tie-breaking and winner-only wake-up on possession change
- **WHEN** multiple candidates within `1.0` m contest a free ball after cooldown and tie on effective tackle score (such as equal `tackle_rate` at `temperature = 0.0`)
- **THEN** the candidate with the lowest `player_index` wins possession, `ball_state.velocity` is immediately set to that winner's velocity, `ball_state.possession_cooldown_until` becomes `timestamp + 1.0`, `last_possessing_team` becomes that winner's team, only the winner transitions to `DecisionState::Requested` (all other players keep their existing `DecisionState`, including already-`Requested` players), and `JournalEvent::PossessionContest` (`previous_owner = None`) is recorded immediately before `JournalEvent::PossessionChange`

#### Scenario: Owner defends possession against a weaker or equal challenger
- **WHEN** a ball owner (`tackle_rate = 70`) is challenged within `1.0` m by an opponent with lower or equal `tackle_rate` (`<= 70`) at `temperature = 0.0` (regardless of whether the owner is on Team A or Team B)
- **THEN** the owner wins the contest and retains possession, `ball_state.possession_cooldown_until` becomes `timestamp + 1.0`, player `DecisionState` values remain unchanged, `JournalEvent::PossessionContest` (`previous_owner = Some(owner)`, `winner = owner`) is recorded, and no `PossessionChange` event is recorded

#### Scenario: Stronger challenger steals possession from owner
- **WHEN** a ball owner (`tackle_rate = 60`) is challenged within `1.0` m by an opponent with strictly higher `tackle_rate` (`80`) at `temperature = 0.0` (or wins an RNG upset at `temperature > 0.0`)
- **THEN** the challenger wins possession, `possessed_by`, `ball_state.velocity`, and `last_possessing_team` update to the challenger, `ball_state.possession_cooldown_until` becomes `timestamp + 1.0`, only the challenger transitions to `DecisionState::Requested` (the former owner and all other players keep their existing `DecisionState`), and `JournalEvent::PossessionContest` (`previous_owner = Some(owner)`, `winner = challenger`) is recorded immediately before `JournalEvent::PossessionChange`

#### Scenario: Won tackle is not immediately reversed by the former owner
- **WHEN** a contest at `timestamp = t` changes ownership to a stronger challenger and the former owner remains within `1.0` m of the ball during the following second
- **THEN** `BallPossessionSystem` runs no further contest until `t + 1.0`, so `possessed_by` stays with the challenger and no `PossessionChange` is emitted before `t + 1.0`
