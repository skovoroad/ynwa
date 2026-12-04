# Spec Delta

## MODIFIED Requirements

### Requirement: Ball Possession Tackle Contest and Winner-Only Wake-Up

A single candidate wins without RNG; multiple candidates are scored in ascending `player_index` order via `rng.randomize(tackle_rate as f32, 0.5)` (current owner wins ties; else lower index). Multi-candidate contests (`candidates.len() >= 2`) MUST emit `JournalEvent::PossessionContest` (before any `PossessionChange`); uncontested claims MUST NOT. Multi-candidate contests MUST set `possession_cooldown_until = timestamp + 1.0`; uncontested free-ball claims MUST leave it unchanged. Ownership changes MUST update `possessed_by`, `ball_state.velocity`, `last_possessing_team`, wake only the winner, and emit `PossessionChange`.

#### Scenario: Uncontested free-ball pickup does not emit PossessionContest
- **WHEN** a single player within `1.0` m claims a free ball with no other candidates in radius
- **THEN** `JournalEvent::PossessionChange` is recorded and no `JournalEvent::PossessionContest` is emitted

#### Scenario: Uncontested free-ball pickup does not activate tackle cooldown
- **WHEN** a single player is within `1.0` m of a free ball at `timestamp >= ball_state.possession_cooldown_until` with no other players within `1.0` m
- **THEN** that player wins possession (`possessed_by`, `ball_state.velocity`, `last_possessing_team`, winner `DecisionState::Requested`, and `PossessionChange` update as usual)
- **AND** `ball_state.possession_cooldown_until` is not advanced, so an opponent entering `<= 1.0` m on any subsequent tick can immediately contest possession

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
