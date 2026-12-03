# Spec Delta

## MODIFIED Requirements

### Requirement: Game Initialization and Partial State Merging

`GameBuilder::new(config, rng)` (defaulting to `Setup("kick off")`) and `GameBuilder::with_stage(stage)` SHALL initialize `GameState` deterministically via `build()` at `elapsed_time = 0.0` and `step_count = 0`. Players start off-field at `(-5.0, 0.0, field_length / 2.0)` with `DecisionState::Idle` in `Setup(_)` or at `regions["start"].center()` (panicking if `"start"` is missing) with `DecisionState::Requested` in `Play`. `Game::apply_state_spec` MUST merge only `Some` fields from `PartialStateSpec` and reject out-of-bounds `player_index`.

#### Scenario: Immediate initial ball pickup readiness and selective spec override
- **WHEN** `Game` is initialized and an optional `PartialStateSpec` is applied
- **THEN** `BallState` starts at `config.ball.initial_position` with `possession_cooldown_until = 0.0` so the possession cooldown does not block pickup at `t >= 0.0`, players start in `DecisionState::Idle` in `Setup(_)` or `DecisionState::Requested` in `Play`, and `apply_state_spec` overrides only present `stage`, `ball`, `players` positions, `setup`, and `score` fields while leaving omitted fields at stage defaults

### Requirement: Ball Possession Candidate Selection and Cooldown

`BallPossessionSystem` SHALL return immediately in `Setup(_)`, in `Restart(_)`, or while `timestamp < ball_state.possession_cooldown_until`. Otherwise, it SHALL collect players within 3D distance `<= 1.0` m (`POSSESSION_RADIUS`): for a free ball, all nearby players are candidates; for a possessed ball (`Some(owner)`), nearby opponents (`team != owner_team`) are collected and, if non-empty, `owner` is included alongside them (teammates stay excluded). Empty lists MUST leave state unchanged.

#### Scenario: Teammates never steal from current ball owner
- **WHEN** a player possesses the ball while teammates are within the `1.0` m radius and all opponents are beyond `1.0` m
- **THEN** no opponents are eligible, `ball_state.possessed_by` stays unchanged, and neither `possession_cooldown_until` nor `PossessionChange` is triggered

#### Scenario: Failed tackle activates cooldown without possession transition
- **WHEN** an opponent enters `<= 1.0` m of a possessed ball at `timestamp >= ball_state.possession_cooldown_until` and loses the `tackle_rate` contest to the current owner
- **THEN** `ball_state.possessed_by` remains unchanged, `ball_state.possession_cooldown_until` is set to `timestamp + 1.0` (`TACKLE_COOLDOWN`), player `DecisionState` values are unchanged, and no `PossessionChange` event is emitted

#### Scenario: Weaker challenger cannot steal through repeated contests
- **WHEN** a ball owner (`tackle_rate = 100`) is challenged within `1.0` m by an opponent (`tackle_rate = 10`) at `temperature = 0.0`, and the opponent remains within the `1.0` m radius across several seconds
- **THEN** each contest re-gates the cooldown to `timestamp + 1.0` while the owner retains, so `ball_state.possessed_by` stays with the owner and no `PossessionChange` to the challenger is emitted

### Requirement: Ball Possession Tackle Contest and Transition Side Effects

A single candidate wins without RNG; multiple candidates are scored in ascending `player_index` order via `rng.randomize(tackle_rate as f32, 0.5)` and sorted descending (current owner wins ties; else lower index). Every contest or claim MUST set `possession_cooldown_until = timestamp + 1.0` (`TACKLE_COOLDOWN`); ownership changes MUST also update `possessed_by`, `ball_state.velocity`, `last_possessing_team`, set all players to `DecisionState::Requested`, and emit `PossessionChange`.

#### Scenario: Deterministic tie-breaking and global wake-up on possession change
- **WHEN** multiple candidates within `1.0` m contest a free ball after cooldown and tie on effective tackle score (such as equal `tackle_rate` at `temperature = 0.0`)
- **THEN** the candidate with the lowest `player_index` wins possession, `ball_state.velocity` is immediately set to that winner's velocity, `ball_state.possession_cooldown_until` becomes `timestamp + 1.0`, `last_possessing_team` becomes that winner's team, all players transition to `DecisionState::Requested`, and `JournalEvent::PossessionChange` is recorded

#### Scenario: Owner defends possession against a weaker or equal challenger
- **WHEN** a ball owner (`tackle_rate = 70`) is challenged within `1.0` m by an opponent with lower or equal `tackle_rate` (`<= 70`) at `temperature = 0.0` (regardless of whether the owner is on Team A or Team B)
- **THEN** the owner wins the contest and retains possession, `ball_state.possession_cooldown_until` becomes `timestamp + 1.0`, player `DecisionState` values remain unchanged, and no `PossessionChange` event is recorded

#### Scenario: Stronger challenger steals possession from owner
- **WHEN** a ball owner (`tackle_rate = 60`) is challenged within `1.0` m by an opponent with strictly higher `tackle_rate` (`80`) at `temperature = 0.0` (or wins an RNG upset at `temperature > 0.0`)
- **THEN** the challenger wins possession, `possessed_by`, `ball_state.velocity`, and `last_possessing_team` update to the challenger, `ball_state.possession_cooldown_until` becomes `timestamp + 1.0`, all players transition to `DecisionState::Requested`, and `JournalEvent::PossessionChange` is recorded

#### Scenario: Won tackle is not immediately reversed by the former owner
- **WHEN** a contest at `timestamp = t` changes ownership to a stronger challenger and the former owner remains within `1.0` m of the ball during the following second
- **THEN** `BallPossessionSystem` runs no further contest until `t + 1.0`, so `possessed_by` stays with the challenger and no `PossessionChange` is emitted before `t + 1.0`

### Requirement: Action System Kick Mechanics

`Decision::Kick { target, speed }` MUST be a no-op unless `possessed_by == Some(player_index)` and MUST NOT alter `player_state.velocity`. When possessed, `ActionSystem` SHALL cap `speed` to `kick_speed(shot_power)`, apply downward-only `kick_speed_spread(shot_accuracy)` and XZ angular deviation (`±45°`..`±5°`), set planar `ball_state.velocity`, clear `possessed_by = None`, set `possession_cooldown_until = timestamp + 0.2` (`KICK_COOLDOWN`), and emit `KickOutcome`.

#### Scenario: Planar XZ kick launch, degenerate-target fallback, and pickup cooldown
- **WHEN** the ball owner executes `Decision::Kick { target, speed }`
- **THEN** `ball_state.velocity` lies strictly in the ground plane (`vy = 0.0`, falling back to `+X` direction if horizontal distance to `target` is `< 0.001` m; aerial kicks are unimplemented), its magnitude equals `min(speed, kick_speed(shot_power))` reduced by the downward-only `kick_speed_spread(shot_accuracy)`, `possessed_by` becomes `None`, `last_possessing_team` is retained, and `ball_state.possession_cooldown_until` is set to `timestamp + 0.2` (`KICK_COOLDOWN`) so the kicker cannot immediately reclaim the ball while short passes remain receivable

#### Scenario: Accuracy-scaled kick speed spread never exceeds the cap
- **WHEN** a player with `shot_accuracy = 100` and a player with `shot_accuracy = 10` each kick the ball at `temperature = 1.0`
- **THEN** the `shot_accuracy = 100` player's ball speed stays within `[95%, 100%]` of the capped reference speed, and the `shot_accuracy = 10` player's ball speed stays within `[75%, 100%]` of the capped reference speed, never exceeding it
