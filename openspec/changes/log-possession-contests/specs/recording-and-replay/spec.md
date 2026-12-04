# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: Complete 8-Variant JournalEvent Wire Contract`
- TO: `### Requirement: Complete 9-Variant JournalEvent Wire Contract`

## MODIFIED Requirements

### Requirement: Complete 9-Variant JournalEvent Wire Contract

`JournalEvent` SHALL record decisions (Display Orientation), stochastic outcomes, possession contests, stage/restart changes, stat deltas, and opaque `External` sport markers across 9 variants: `DecisionAssigned`, `PossessionChange`, `PossessionContest`, `KickOutcome`, `StageChange`, `RestartSet`, `DecisionsReset`, `StatUpdate`, and `External`. Physics-only replay MUST ignore `PossessionContest` without altering kinematics or possession state.

#### Scenario: Separating player kick intent from post-RNG ball trajectory and opaque sport events
- **WHEN** a player kicks the ball or a sport-specific event occurs during a recorded run
- **THEN** `DecisionAssigned` records the player's Display-Orientation `Kick` decision and `reason` (for UI/telemetry) while `KickOutcome` separately records the post-RNG `ball_velocity` so replay reproduces exact ball flight without RNG, and `External` stores sport events for UI/test decoding without affecting replay kinematics

#### Scenario: Possession contest event is serialized and ignored by physics-only replay
- **WHEN** a `JournalEvent::PossessionContest` entry is written via `JsonRecordWriter`, read back via `JsonRecordReader`, and replayed
- **THEN** the entry round-trips identically with `previous_owner`, `candidates`, and `winner`
- **AND** replay does not modify `ball_state` or `player_states` in response to `PossessionContest` (ownership transitions remain driven exclusively by `PossessionChange`)

### Requirement: Player-referencing journal events are self-identifying

Every `JournalEvent` variant that references a player SHALL record that player's `team` and tactical `number` alongside the canonical `player_index`. `player_index` SHALL remain the key replay uses to target `player_states`, and the added fields SHALL NOT participate in replay equivalence guarantees.

#### Scenario: A decision names its player without the config
- **WHEN** a `DecisionAssigned` event is recorded for global player index `i`
- **THEN** the serialized event contains `player_index = i` together with `team` and `number` equal to `config.players[i].team` and `config.players[i].number`

#### Scenario: Possession change names the new possessor or the free ball
- **WHEN** a `PossessionChange` event is recorded
- **THEN** when `possessed_by` is `Some(i)` the event also carries the `team` and `number` of player `i`; when `possessed_by` is `None` the added `team` and `number` fields are `None`

#### Scenario: Kick outcome names the kicker
- **WHEN** a `KickOutcome` event is recorded for global player index `i`
- **THEN** the serialized event contains `player_index = i` together with `team` and `number` equal to `config.players[i].team` and `config.players[i].number`

#### Scenario: Possession contest names its participants, previous owner, and winner
- **WHEN** a `PossessionContest` event is recorded
- **THEN** `winner` and every entry in `candidates` (ordered by ascending `player_index`) carry `{ player_index, team, number }` matching `config.players[i]`
- **AND** `previous_owner` is `Some({ player_index, team, number })` for a tackle against a current owner or `None` for a contested free-ball duel
