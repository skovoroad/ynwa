# match-statistics Specification

## Purpose
Counts and computes per-team and per-player football match statistics — play time, possession, stoppages, shots, passes, tackles, dribbles, recoveries, turnovers, saves, goals, assists, and derived percentages — from the event journal, and persists them with player telemetry distance into the recording footer for batch analysis.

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

`ynwa-football` SHALL provide a pure, deterministic `compute_match_stats` deriving per-team absolute statistics (`possession_time`, `play_time`, `shots`, `passes`, `accurate_passes`, `tackles`, `successful_tackles`, `dribbles`, `successful_dribbles`, `corners`, `throw_ins`, `goal_kicks`, `recoveries`, `turnovers`, `saves`) and derived per-match percentages (`possession_pct`, `play_time_pct`, `pass_accuracy_pct`, `tackle_success_pct`, `dribble_success_pct`, `shot_conversion_pct`) up to `now`.

#### Scenario: Possession time sums control intervals
- **WHEN** the journal records `BallControlAchieved { A }` at `t1`, `BallControlLost { A }` at `t2`, `BallControlAchieved { B }` at `t3`, and `now = t4`
- **THEN** team A possession time is `t2 - t1` and team B possession time is `t4 - t3`

#### Scenario: Free-ball time is excluded
- **WHEN** the ball is free between `t2` and `t3` and `now = t4`
- **THEN** neither team's possession time includes the `t2..t3` interval

#### Scenario: Duplicate control events are idempotent
- **WHEN** the journal records `BallControlAchieved { A }` at `t1`, `BallControlLost { A }` at `t2`, and a second `BallControlLost { A }` at `t3` with no intervening achievement
- **THEN** team A possession time is `t2 - t1` and the second loss adds neither possession nor free-ball time

#### Scenario: Play time sums Play stage intervals and excludes Setup and Restart
- **WHEN** the journal transitions to `Play` at `t1`, to `Setup("throw in")` at `t2`, to `Restart("throw in")` at `t3`, to `Play` at `t4`, and `now = t5`
- **THEN** `play_time` equals `(t2 - t1) + (t5 - t4)` for both teams and excludes `Setup` and `Restart` intervals

#### Scenario: Set-piece stoppage counts attribute corners, throw-ins, and goal kicks to restarting team
- **WHEN** the journal records `RestartSet { restart_team: Some(team), .. }` paired with `StageChange { stage: Setup(reason) }` where `reason` is `"corner"`, `"throw in"`, or `"goal kick"`
- **THEN** the restarting team's `corners`, `throw_ins`, or `goal_kicks` counter increments by one respectively, while `"kick off"` does not increment any of those three counters

#### Scenario: Shots count shoot decisions
- **WHEN** a `DecisionAssigned` carries `decision = Shoot` for a player of team A
- **THEN** team A's shot count increments by one, regardless of the attached reason and whether the shot is saved, blocked, or misses

#### Scenario: Passes count pass_to decisions
- **WHEN** a `DecisionAssigned` carries `decision = Kick` and a `reason` starting with `"pass_to_"` or containing `" | pass_to_"` for a player of team A
- **THEN** team A's pass count increments by one

#### Scenario: Accurate pass is received by the same team
- **WHEN** a pass by player `P` of team A is followed by the next `PossessionChange` whose `possessed_by_team` is team A and `possessed_by` is a teammate different from `P`
- **THEN** team A's accurate-pass count increments by one and its pass count increments by one
- **AND** if `P` regains the ball themselves before another player touches it, `accurate_passes` does not increment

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

#### Scenario: Team recoveries and turnovers count loose-ball pickups, interceptions, and possession losses
- **WHEN** a player of team B gains possession during `Play` via `PossessionChange` from a loose ball (including winning a `PossessionContest` with `previous_owner = None`) or an opponent pass without winning a `PossessionContest` against an owner
- **THEN** team B's `recoveries` increments by one (not duplicating `successful_tackles`, teammate pass receptions, or `Setup -> Restart` taker handoffs)
- **AND** whenever team A loses possession to team B (via a lost dribble contest, an intercepted pass, or kicking the ball out of bounds resulting in an opponent restart — excluding stoppages where team A retains the restart), team A's `turnovers` increments by one

#### Scenario: Goalkeeper saves count goalkeeper pickups following opponent shots
- **WHEN** a player of team A executes a `Shoot` decision followed by a `PossessionChange` giving possession to team B's goalkeeper (`number == 1`) before any intervening stoppage or non-goalkeeper possession
- **THEN** team B's `saves` increments by one

#### Scenario: Per-match percentage metrics use approved formulas and yield zero on zero denominator
- **WHEN** team A has `possession_time = 60.0` vs team B `40.0`, `play_time = 120.0` out of `now = 180.0`, `passes = 10`, `accurate_passes = 7`, `shots = 4`, `goals = 1`, `tackles = 0`, `dribbles = 0`
- **THEN** team A reports `possession_pct = 60.0` (`100 * team_possession / total_possession`), `play_time_pct = 66.666...` (`100 * play_time / now`), `pass_accuracy_pct = 70.0` (`100 * accurate_passes / passes`), `shot_conversion_pct = 25.0` (`100 * goals / shots`), `tackle_success_pct = 0.0`, and `dribble_success_pct = 0.0`

### Requirement: Match Statistics Footer Persistence

The computed team and player match statistics (both absolute counters and per-match percentages) SHALL be materialized into `GameState.team_stats` and `GameState.player_stats` before journal finalization, translating each player's `PlayerState::telemetry.play_distance` (in meters) into `player_stats[i]["distance_covered"]` while preserving `score` in `team_stats`.

#### Scenario: Footer carries final match statistics
- **WHEN** a recorded match is finalized after `compute_match_stats` and `apply_match_stats_to_state` have run
- **THEN** the trailing `footer` line's `team_stats` contains `score`, all absolute team counters (`possession_time`, `play_time`, `shots`, `passes`, `accurate_passes`, `tackles`, `successful_tackles`, `dribbles`, `successful_dribbles`, `corners`, `throw_ins`, `goal_kicks`, `recoveries`, `turnovers`, `saves`), and all team percentage keys (`possession_pct`, `play_time_pct`, `pass_accuracy_pct`, `tackle_success_pct`, `dribble_success_pct`, `shot_conversion_pct`) for both teams
- **AND** `footer.player_stats` contains, for every player index `0..players.len()`, `distance_covered` (translated from `PlayerState::telemetry.play_distance` in meters), all absolute player counters (`touches`, `possession_time`, `goals`, `assists`, `shots`, `passes`, `accurate_passes`, `passes_received`, `tackles`, `successful_tackles`, `dribbles`, `successful_dribbles`, `recoveries`, `turnovers`, `saves`), and player percentage keys (`pass_accuracy_pct`, `tackle_success_pct`, `dribble_success_pct`, `shot_conversion_pct`)

#### Scenario: Replay matches live distance_covered from initial state and mid-match snapshots
- **WHEN** a recorded football match is replayed from the initial state or resumed from a mid-match `GameState` snapshot via `create_football_replay_world_from_state` and finalized with `apply_match_stats_to_state`
- **THEN** every player's `distance_covered` matches the live simulation's `distance_covered` within floating-point tolerance

### Requirement: Player Match Statistics Derivation

`compute_match_stats` SHALL derive per-player statistics parallel to `GameConfig::players` (`touches`, `possession_time`, `goals`, `assists`, `shots`, `passes`, `accurate_passes`, `passes_received`, `tackles`, `successful_tackles`, `dribbles`, `successful_dribbles`, `recoveries`, `turnovers`, `saves`) plus per-player percentages (`pass_accuracy_pct`, `tackle_success_pct`, `dribble_success_pct`, `shot_conversion_pct`, yielding `0.0` on zero denominator).

#### Scenario: Player touches and physical possession time track individual ball involvement
- **WHEN** `PossessionChange` assigns physical possession to player `i` at `t1` and ends player `i`'s possession at `t2` (via another `PossessionChange`, `KickOutcome`, or `StageChange(Setup)`)
- **THEN** player `i`'s `touches` increments by one and player `i`'s `possession_time` increases by `t2 - t1`

#### Scenario: Player goals and assists attribute scoring and the preceding accurate pass
- **WHEN** player `A` completes an accurate pass to teammate `B`, who then shoots and triggers a `Goal` event for their team without an intervening opponent possession
- **THEN** player `B`'s `goals` increments by one and player `A`'s `assists` increments by one
- **AND** if a `Goal` occurs after the last touch came from a defending player (own goal), no defending player is credited with `goals` and no `assists` is credited unless a teammate of the scoring team provided the preceding pass

#### Scenario: Player passes, accurate passes, and passes received track individual passing network
- **WHEN** player `A` executes a `pass_to_` decision and teammate `B` (`B != A`) receives the next `PossessionChange`
- **THEN** player `A`'s `passes` and `accurate_passes` each increment by one and player `B`'s `passes_received` increments by one
- **AND** when an opponent intercepts the pass or the ball goes out of play, only player `A`'s `passes` (and `turnovers`) increment

#### Scenario: Player tackles, dribbles, recoveries, turnovers, and saves track individual actions
- **WHEN** a `PossessionContest` has `previous_owner = Some(carrier)` and defending `candidates` with `winner`
- **THEN** every defending candidate's `tackles` increments by one, only `winner`'s `successful_tackles` increments if `winner.team != carrier.team`, `carrier`'s `dribbles` increments by one, and `carrier`'s `successful_dribbles` increments if `winner == carrier` (otherwise `carrier`'s `turnovers` increments)
- **AND** a `Play` pickup of a loose ball (including winning a `PossessionContest` with `previous_owner = None`) or opponent pass — excluding teammate pass receptions and `Setup -> Restart` handoffs — increments the picking player's `recoveries`, and a goalkeeper (`number == 1`) pickup after an opponent `Shoot` increments that goalkeeper's `saves`
