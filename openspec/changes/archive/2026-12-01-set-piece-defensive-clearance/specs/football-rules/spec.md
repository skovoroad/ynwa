# Spec Delta

## MODIFIED Requirements

### Requirement: FootballGameManager Setup Orchestration and Readiness Transition

On every `Setup(reason)` tick, `FootballGameManager` SHALL pin the ball to `restart_position.unwrap_or(ball.initial_position)` (`velocity = 0`, free ownership, `last_possessing_team = None`). Fixed set pieces (`"kick off"`, `"goal kick"`, `"corner"`) assign `Run` from `tactical.toml`/`"on_ball"`. Floating set pieces (`"throw in"`) leave initial decisions to `DecisionSystem` and run an extra taker pass if all players are ready with no attacker within `1.0` m. Whenever `restart_team` is set, `FootballGameManager` SHALL enforce defending clearance `R_min` (`2.0` m for `"throw in"`, `9.15` m otherwise) by pushing violators to `R_min + 0.5` m so they settle at least `R_min` away.

#### Scenario: Perspective-aware set-piece key resolution and Play transition
- **WHEN** `FootballGameManager` assigns `Setup(reason)` targets for fixed set pieces (`"kick off"`, `"goal kick"`, or `"corner"`) on pitch `(W, L)`
- **THEN** key resolution computes `ownership = "own"` iff `restart_team == Some(player_team)` else `"opp"` (at initial kickoff `restart_team == None`, so both teams resolve `"kick off opp"`) and `side = "left"` iff `(A: x < W/2, B: x >= W/2)` else `"right"`, forming `"{reason} {ownership}"` or `"corner {ownership} {side}"`
- **AND** valid targets transition `Idle -> DecisionState::Pending(decision)` and emit `DecisionAssigned { reason: None }`, and once every player reaches `Stop` (`is_ready == true`), all players transition to `DecisionState::Requested` and `StageChange { stage: Play }` is emitted

#### Scenario: Floating set piece delegates initial positioning to DecisionSystem
- **WHEN** `FootballGameManager` runs `Setup("throw in")` on players in `DecisionState::Idle`
- **THEN** it pins the ball to `restart_position` and transitions `Idle -> DecisionState::Requested` so `DecisionSystem` invokes each player's Lua set-piece handler once
- **AND** once every player reaches `Stop` (`is_ready == true`) and a player of `restart_team` is within `1.0` m of `restart_position`, all players transition to `DecisionState::Requested` and `FootballGameManager` emits `StageChange { stage: Play }`; otherwise the extra pass scenario below applies

#### Scenario: Floating set-piece extra pass assigns closest attacking player when none is on the ball
- **WHEN** all players reach `is_ready == true` during `Setup("throw in")` with `restart_team = Some(team)` and every player of `team` is strictly farther than `1.0` m from `restart_position`
- **THEN** `FootballGameManager` stays in `Setup("throw in")`, selects the player of `team` with the smallest 2D distance to `restart_position` (lowest `player_index` on ties, no goalkeeper exclusion), sets `is_ready = false` and `decision = DecisionState::Pending(Run(Point(restart_position)))`, and emits `DecisionAssigned { reason: None }`
- **AND** once that player arrives (`< 0.5` m -> `Pending(Stop)` -> `is_ready = true`), the next tick transitions all players to `DecisionState::Requested` and enters `GameStage::Play`

#### Scenario: Defensive clearance push-out during set pieces
- **WHEN** a defending player (`player_team != restart_team`) during `Setup(reason)` with `restart_team = Some(team)` has a `Run` target or `Stop` position strictly closer than `R_min` (`2.0` m for `"throw in"`, `9.15` m for `"corner"`, `"kick off"`, and `"goal kick"`) to `restart_position.unwrap_or(ball.initial_position)`
- **THEN** `FootballGameManager` replaces their decision with `DecisionState::Pending(Run(Point(pushed_point)))` at distance `R_min + 0.5` m from the restart spot along the ray from the restart spot through that point (falling back toward own goal center if coincident, or toward pitch center if boundary clamping would leave distance `< R_min + 0.5`), clamped to `[0, W] x [0, L]`, resets `is_ready = false`, and emits `DecisionAssigned { reason: None }`
- **AND** the `0.5` m margin matches the `DecisionSystem` arrival threshold so a pushed player moves and settles at least `R_min` from the restart spot instead of being stopped inside it and re-pushed every tick

#### Scenario: Unknown setup reason or missing tactical region error handling
- **WHEN** `Setup(reason)` key resolution fails for an unknown `reason` or a non-taker lacks a region for a resolved fixed set-piece key
- **THEN** `player_states[i].last_error` is populated, `player_states[i].decision` remains `DecisionState::Idle` so the player stays stationary, and `is_ready` remains `false`
