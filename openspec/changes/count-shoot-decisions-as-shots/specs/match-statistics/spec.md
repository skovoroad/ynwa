# Spec Delta

## MODIFIED Requirements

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

#### Scenario: Shots count shoot decisions
- **WHEN** a `DecisionAssigned` carries `decision = Shoot` for a player of team A
- **THEN** team A's shot count increments by one, regardless of the attached reason and whether the shot is saved, blocked, or misses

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
