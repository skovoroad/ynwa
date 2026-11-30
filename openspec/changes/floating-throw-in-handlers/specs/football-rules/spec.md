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

When `check_events` yields an event in `Play`, `FootballGameManager` SHALL first emit `JournalEvent::External { kind: "football_event", data }` (`{"event": "goal"|"touchline"|"goal_line", "team": "A"|"B"}`) and then apply stage/restart transitions: `Goal`, `Touchline`, and `GoalLine` reset all players (`is_ready = false`, `decision = DecisionState::Idle`, emitting `DecisionsReset`), emit `RestartSet` and `StageChange`, and enter `Setup(reason)`.

#### Scenario: Restart parameters for Goal, Touchline, Goal Kick, and Corner
- **WHEN** `FootballGameManager` handles a boundary or scoring event on pitch `(W, L)`
- **THEN** `Goal(conceding)` increments `team_stats[conceding.opposite()]["score"]` by `1.0` (`StatUpdate`) and sets `Setup("kick off")` with `restart_position = None`, `restart_team = Some(conceding)`
- **AND** `Touchline(pos, last)` clamps `restart_position` to `(clamp(pos.x, 0.0, W), 0.0, clamp(pos.z, 0.0, L))` and sets `Setup("throw in")` with `restart_team = Some(last.opposite())`
- **AND** `GoalLine(pos, last)` (with `attacking = B` if `pos.z < L/2` else `A`) sets `Setup("goal kick")` at `(W/2, 0, 5.5)` or `(W/2, 0, L - 5.5)` with `restart_team = Some(last.opposite())` when `last == attacking`, or `Setup("corner")` at nearest corner `{(0,0,0), (W,0,0), (0,0,L), (W,0,L)}` with `restart_team = Some(attacking)` when `last != attacking`
- **AND** `restart_position` and `restart_team` are latched before `Setup` ticks clear `ball_state.last_possessing_team = None`

### Requirement: FootballGameManager Setup Orchestration and Readiness Transition

On every `Setup(reason)` tick, `FootballGameManager` SHALL pin the ball to `restart_position.unwrap_or(ball.initial_position)` (`velocity = 0`, free ownership, `last_possessing_team = None`). Fixed set pieces (`"kick off"`, `"goal kick"`, `"corner"`) transition `Idle -> Pending(Run)` from `tactical.toml`/`"on_ball"`. Floating set pieces (`"throw in"`) transition `Idle -> DecisionState::Requested` so `DecisionSystem` invokes scripts, then enter `Play` once all players are `is_ready`.

#### Scenario: Perspective-aware set-piece key resolution and Play transition
- **WHEN** `FootballGameManager` assigns `Setup(reason)` targets for fixed set pieces (`"kick off"`, `"goal kick"`, or `"corner"`) on pitch `(W, L)`
- **THEN** key resolution computes `ownership = "own"` iff `restart_team == Some(player_team)` else `"opp"` (at initial kickoff `restart_team == None`, so both teams resolve `"kick off opp"`) and `side = "left"` iff `(A: x < W/2, B: x >= W/2)` else `"right"`, forming `"{reason} {ownership}"` or `"corner {ownership} {side}"`
- **AND** valid targets transition `Idle -> DecisionState::Pending(decision)` and emit `DecisionAssigned { reason: None }`, and once every player reaches `Stop` (`is_ready == true`), all players transition to `DecisionState::Requested` and `StageChange { stage: Play }` is emitted

#### Scenario: Floating set piece delegates initial positioning to DecisionSystem
- **WHEN** `FootballGameManager` runs `Setup("throw in")` on players in `DecisionState::Idle`
- **THEN** it pins the ball to `restart_position` and transitions `Idle -> DecisionState::Requested` so `DecisionSystem` invokes each player's Lua set-piece handler once
- **AND** once every player reaches `Stop` (`is_ready == true`), all players transition to `DecisionState::Requested` and `FootballGameManager` emits `StageChange { stage: Play }`

#### Scenario: Unknown setup reason or missing tactical region error handling
- **WHEN** `Setup(reason)` key resolution fails for an unknown `reason` or a non-taker lacks a region for a resolved fixed set-piece key
- **THEN** `player_states[i].last_error` is populated, `player_states[i].decision` remains `DecisionState::Idle` so the player stays stationary without invoking scripts, and `is_ready` remains `false`

