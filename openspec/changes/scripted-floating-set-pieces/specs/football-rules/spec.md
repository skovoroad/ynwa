# Spec Delta

## REMOVED Requirements

### Requirement: Mandatory 16 Set-Piece Keys and `on_ball` Role Validation
**Reason**: Floating set pieces (`"throw in"`) moved to scripted `Setup` handlers, so the 8 `"throw in ..."` keys are no longer required or used.
**Migration**: Replaced by `Mandatory 8 Fixed Set-Piece Keys and \`on_ball\` Role Validation`.

## ADDED Requirements

### Requirement: Mandatory 8 Fixed Set-Piece Keys and `on_ball` Role Validation

`FootballWorldBuilder` SHALL require every player on both teams to declare all **8** fixed `SET_PIECE_KEYS` in `tactical.set_piece_positions`. Each of the **4** `own` keys MUST have `count("on_ball") == 1` per team; all other keys (including all **4** `opp` keys) MUST have `count("on_ball") == 0`. `"on_ball"` populates `PlayerDef::set_piece_roles` (not `regions`), and `"kick off opp"` aliases `REGION_START_POSITION` (`"start"`).

#### Scenario: Exact catalog of 8 mandatory fixed set-piece keys
- **WHEN** team tactical configurations are validated at startup
- **THEN** the 4 `own` keys (`count("on_ball") == 1`) are `"kick off own"`, `"goal kick own"`, `"corner own left"`, and `"corner own right"`
- **AND** the 4 `opp` keys (`count("on_ball") == 0`) are `"kick off opp"`, `"goal kick opp"`, `"corner opp left"`, and `"corner opp right"`
- **AND** `"throw in ..."` keys are no longer required or used

## MODIFIED Requirements

### Requirement: FootballGameManager Event Transitions and Restart Assignment

When `check_events` yields an event in `Play`, `FootballGameManager` SHALL first emit `JournalEvent::External { kind: "football_event", data }` (`{"event": "goal"|"touchline"|"goal_line", "team": "A"|"B"}`) and then apply stage/restart transitions: `Goal`, `Touchline`, and `GoalLine` reset all players (`is_ready=false, current_decision=None, needs_decision=true`, emitting `DecisionsReset`), emit `RestartSet` and `StageChange`, and enter `Setup(reason)`.

#### Scenario: Restart parameters for Goal, Touchline, Goal Kick, and Corner
- **WHEN** `FootballGameManager` handles a boundary or scoring event on pitch `(W, L)`
- **THEN** `Goal(conceding)` increments `team_stats[conceding.opposite()]["score"]` by `1.0` (`StatUpdate`) and sets `Setup("kick off")` with `restart_position = None`, `restart_team = Some(conceding)`
- **AND** `Touchline(pos, last)` clamps `restart_position` to `(clamp(pos.x, 0.0, W), 0.0, clamp(pos.z, 0.0, L))` and sets `Setup("throw in")` with `restart_team = Some(last.opposite())`
- **AND** `GoalLine(pos, last)` (with `attacking = B` if `pos.z < L/2` else `A`) sets `Setup("goal kick")` at `(W/2, 0, 5.5)` or `(W/2, 0, L - 5.5)` with `restart_team = Some(last.opposite())` when `last == attacking`, or `Setup("corner")` at nearest corner `{(0,0,0), (W,0,0), (0,0,L), (W,0,L)}` with `restart_team = Some(attacking)` when `last != attacking`
- **AND** `restart_position` and `restart_team` are latched before `Setup` ticks clear `ball_state.last_possessing_team = None`

### Requirement: FootballGameManager Setup Orchestration and Readiness Transition

On every `Setup(reason)` tick, `FootballGameManager` SHALL pin the ball to `restart_position.unwrap_or(ball.initial_position)` (`velocity = 0`, free ownership, `last_possessing_team = None`). Fixed set pieces (`"kick off"`, `"goal kick"`, `"corner"`) assign `Run` from `tactical.toml`/`"on_ball"`. Floating set pieces (`"throw in"`) leave initial decisions to `DecisionSystem`, enforce defending clearance `R_min = 2.0` m, and run an extra taker pass if all players are ready with no attacker within `1.0` m.

#### Scenario: Perspective-aware set-piece key resolution and Play transition
- **WHEN** `FootballGameManager` assigns `Setup(reason)` targets for fixed set pieces (`"kick off"`, `"goal kick"`, or `"corner"`) on pitch `(W, L)`
- **THEN** key resolution computes `ownership = "own"` iff `restart_team == Some(player_team)` else `"opp"` (at initial kickoff `restart_team == None`, so both teams resolve `"kick off opp"`) and `side = "left"` iff `(A: x < W/2, B: x >= W/2)` else `"right"`, forming `"{reason} {ownership}"` or `"corner {ownership} {side}"`
- **AND** valid targets assign `current_decision` (`decision_processed = false`) and emit `DecisionAssigned { reason: None }`, and once every player reaches `Stop` (`is_ready == true`), `StageChange { stage: Play }` is emitted

#### Scenario: Floating set-piece extra pass assigns closest attacking player when none is on the ball
- **WHEN** all players reach `is_ready == true` during `Setup("throw in")` with `restart_team = Some(team)` and every player of `team` is strictly farther than `1.0` m from `restart_position`
- **THEN** `FootballGameManager` stays in `Setup("throw in")`, selects the player of `team` with the smallest 2D distance to `restart_position` (lowest `player_index` on ties, no goalkeeper exclusion), sets `is_ready = false`, `current_decision = Some(Run(Point(restart_position)))`, `decision_processed = false`, `needs_decision = false`, and emits `DecisionAssigned { reason: None }`
- **AND** once that player arrives (`< 0.5` m -> `Stop` -> `is_ready = true`), the next tick transitions to `GameStage::Play`

#### Scenario: Defensive clearance push-out during floating set pieces
- **WHEN** a defending player (`player_team != restart_team`) during `Setup("throw in")` has a `Run` target or `Stop` position strictly closer than `2.0` m to `restart_position`
- **THEN** `FootballGameManager` replaces their decision with `Run(Point(pushed_point))` at distance `2.0` m from `restart_position` along the ray from `restart_position` through that point (falling back toward own goal center if coincident, or toward pitch center if boundary clamping would leave distance `< 2.0` m), clamped to `[0, W] x [0, L]`, resets `is_ready = false`, `decision_processed = false`, `needs_decision = false`, and emits `DecisionAssigned { reason: None }`

#### Scenario: Unknown setup reason or missing tactical region error handling
- **WHEN** `Setup(reason)` key resolution fails for an unknown `reason` or a non-taker lacks a region for a resolved fixed set-piece key
- **THEN** `player_states[i].last_error` is populated, `current_decision` remains `None` so the player stays stationary, and `is_ready` remains `false`
