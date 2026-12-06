# match-statistics Specification

## Purpose
Counts and computes per-team football match statistics — possession, shots, passes, pass accuracy, tackles, and dribbles — from the event journal, and persists them into the recording footer for batch analysis.

## Requirements

### Requirement: Ball Control Interval Journaling

During `Play` and `Restart`, `FootballGameManager` SHALL record `JournalEvent::External` events of kind `"ball_control_event"` carrying `BallControlAchieved { team }` whenever `ball_control_team(game)` becomes `Some(team)` and `BallControlLost { team }` whenever it stops being `Some(team)`, so every tick with tactical control is attributed to a team and control intervals are delimited by explicit begin and end events at the football level.

#### Scenario: Loose or underhit kick records a control loss
- **WHEN** a player kicks the ball with no teammate ahead in the forward control sector, so `ball_control_team(game)` drops to `None`
- **THEN** the journal records `BallControlLost { team }` where `team` is the kicking player's team

#### Scenario: Physical pickup records control achieved
- **WHEN** a free ball is physically picked up by a player of team A, so `ball_control_team(game)` becomes `Some(A)`
- **THEN** the journal records `BallControlAchieved { A }`

#### Scenario: Controlled pass does not record a control loss
- **WHEN** a player kicks the ball to a teammate ahead in the forward control sector, so `ball_control_team(game)` remains `Some(team)`
- **THEN** no `BallControlLost` event is recorded for that kick

#### Scenario: Controlled-pass reception does not record a new achievement
- **WHEN** a controlled pass by team A is physically received by a teammate of team A while `ball_control_team(game)` is already `Some(A)`
- **THEN** no `BallControlAchieved` event is recorded, because the control interval is uninterrupted

#### Scenario: Tackle records a loss and an achievement
- **WHEN** a possession contest changes physical possession directly from team A to team B
- **THEN** the journal records `BallControlLost { A }` followed by `BallControlAchieved { B }`

#### Scenario: Tactical control revival records an achievement
- **WHEN** a free moving ball whose control is `None` has a teammate of `last_possessing_team` move into the forward sector without touching it, so `ball_control_team(game)` returns `Some(team)` again
- **THEN** the journal records `BallControlAchieved { team }`, because tactical control does not require a physical touch

#### Scenario: Restart possession opens a control interval
- **WHEN** the match hands the ball to a restart taker and transitions from `Setup` into `Restart`
- **THEN** the journal records `BallControlAchieved { team }` for the taker's team at the first `Restart` tick, and a later `BallControlLost { team }` closes the interval once a kick leaves the ball uncontrolled

#### Scenario: Stoppage closes an open control interval
- **WHEN** the ball goes out of bounds while `ball_control_team(game)` is still `Some(team)` and the match transitions into `Setup`
- **THEN** the journal records `BallControlLost { team }` so the open control interval is closed

### Requirement: Match Statistics Derivation

`ynwa-football` SHALL provide a pure, deterministic `compute_match_stats` that derives, for each team, possession time in seconds, shots, passes, accurate passes, tackles, successful tackles, dribbles, and successful dribbles from an ordered journal up to a caller-supplied `now` timestamp, ignoring journal entries recorded after `now`.

#### Scenario: Possession time sums control intervals
- **WHEN** the journal records `BallControlAchieved { A }` at `t1`, `BallControlLost { A }` at `t2`, `BallControlAchieved { B }` at `t3`, and `now = t4`
- **THEN** team A possession time is `t2 - t1` and team B possession time is `t4 - t3`

#### Scenario: Free-ball time is excluded
- **WHEN** the ball is free between `t2` and `t3` and `now = t4`
- **THEN** neither team's possession time includes the `t2..t3` interval

#### Scenario: Duplicate control events are idempotent
- **WHEN** the journal records `BallControlAchieved { A }` at `t1`, `BallControlLost { A }` at `t2`, and a second `BallControlLost { A }` at `t3` with no intervening achievement
- **THEN** team A possession time is `t2 - t1` and the second loss adds neither possession nor free-ball time

#### Scenario: Shots count kick_to_goal decisions
- **WHEN** a `DecisionAssigned` carries `decision = Kick` and a `reason` beginning with `"kick_to_goal"` for a player of team A
- **THEN** team A's shot count increments by one, regardless of whether the shot is saved, blocked, or misses

#### Scenario: Passes count pass_to decisions
- **WHEN** a `DecisionAssigned` carries `decision = Kick` and a `reason` beginning with `"pass_to_"` for a player of team A
- **THEN** team A's pass count increments by one

#### Scenario: Accurate pass is received by the same team
- **WHEN** a pass by team A is followed by the next `PossessionChange` whose `possessed_by_team` is team A
- **THEN** team A's accurate-pass count increments by one and its pass count increments by one

#### Scenario: Intercepted or out-of-bounds pass is inaccurate
- **WHEN** a pass by team A is followed by the next `PossessionChange` to team B, or by a `StageChange` into `Setup` before any possession change
- **THEN** team A's pass count increments but its accurate-pass count does not

#### Scenario: Tackles count contests against a ball owner
- **WHEN** a `PossessionContest` has `previous_owner = Some(owner)` of team A
- **THEN** team B's tackle count increments by one

#### Scenario: Successful tackles require winning the ball
- **WHEN** a `PossessionContest` with `previous_owner = Some(owner)` of team A has `winner` in team B
- **THEN** team B's tackle count and successful-tackle count both increment by one
- **AND** when `winner == previous_owner`, only team B's tackle count increments

#### Scenario: Dribble attempts count contests against a ball owner
- **WHEN** a `PossessionContest` has `previous_owner = Some(owner)` of team A
- **THEN** team A's dribble count increments by one

#### Scenario: Successful dribbles require retaining the ball
- **WHEN** a `PossessionContest` with `previous_owner = Some(owner)` of team A has `winner` equal to `owner`
- **THEN** team A's dribble count and successful-dribble count both increment by one
- **AND** when `winner` is an opponent of team A, only team A's dribble count increments

#### Scenario: Contested loose balls are neither tackles nor dribbles
- **WHEN** a `PossessionContest` has `previous_owner = None`
- **THEN** neither team's tackle or dribble counts change

### Requirement: Match Statistics Footer Persistence

The computed match statistics SHALL be materialized into `GameState.team_stats` before journal finalization, so `RecordFooter` carries them alongside `score` for batch analysis.

#### Scenario: Footer carries final match statistics
- **WHEN** a recorded match is finalized after `compute_match_stats` has written `possession_time`, `shots`, `passes`, `accurate_passes`, `tackles`, `successful_tackles`, `dribbles`, and `successful_dribbles` into `team_stats`
- **THEN** the trailing `footer` line's `team_stats` contains those keys for both teams with their final values
