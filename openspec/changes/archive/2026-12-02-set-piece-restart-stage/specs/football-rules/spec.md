# Spec Delta

## MODIFIED Requirements

### Requirement: FootballWorldBuilder vs `create_football_world` Error Policy

`FootballWorldBuilder::new(repo, preambles_path)` SHALL load `team_a_id` then `team_b_id` (defaulting to `"team_a"` and `"team_b"`), store team IDs and `display_name`s in `GameConfig`, flip `Team::B` regions, load `core.lua` and `stdlib.lua`, default to `PLAYER_RNG_TEMPERATURE = 0.7` (unseeded) and `Setup("kick off")` with `restart_team = Some(Team::A)`, and wire the 6-system live pipeline. `build()` MUST return `Err` on `ScriptedDecisionMaker` failure unless `.with_placeholder_fallback()` is enabled.

#### Scenario: Strict builder failure vs playable fallback
- **WHEN** `team_a/preamble.lua` contains a Lua syntax error
- **THEN** `FootballWorldBuilder::new(repo, preambles).build()` returns `Err`, whereas `FootballWorldBuilder::new(repo, preambles).with_placeholder_fallback().build()` logs a warning to `stderr` and returns `Ok(World)` with `PlaceholderDecisionMaker` (while missing TOML files or invalid set-piece keys still return `Err` in both)

#### Scenario: Custom team identifiers and display name loading
- **WHEN** `FootballWorldBuilder::new(repo, preambles).with_teams("pressing", "counter").build()` is called
- **THEN** `repo.load_team("pressing")` is loaded as `Team::A` and `repo.load_team("counter")` as `Team::B`, `GameConfig` stores both their IDs (`"pressing"`, `"counter"`) and their loaded `display_name` values, and validation errors reference the configured team identifiers

#### Scenario: Initial kick-off assigns restart_team to Team A
- **WHEN** `FootballWorldBuilder::new(repo, preambles).build()` builds a default match starting in `Setup("kick off")`
- **THEN** `game.state.restart_team` is `Some(Team::A)` so `Team::A` resolves `"kick off own"` (including its `"on_ball"` taker) and `Team::B` resolves `"kick off opp"`

### Requirement: FootballGameManager Setup Orchestration and Readiness Transition

On every `Setup(reason)` tick, `FootballGameManager` SHALL pin the ball to `restart_position.unwrap_or(ball.initial_position)` (`velocity = 0`, free ownership, `last_possessing_team = None`). Fixed set pieces (`"kick off"`, `"goal kick"`, `"corner"`) assign `Run` from `tactical.toml`/`"on_ball"`. Floating set pieces (`"throw in"`) leave initial decisions to `DecisionSystem` and run an extra taker pass if all players are ready with no attacker within `1.0` m. Whenever `restart_team` is set, `FootballGameManager` SHALL enforce defending clearance `R_min` (`2.0` m for `"throw in"`, `9.15` m otherwise) by pushing violators to `R_min + 0.5` m so they settle at least `R_min` away. When all players are ready (`is_ready == true`) with a taker of `restart_team` within `1.0` m of the ball, `FootballGameManager` SHALL grant that taker possession (`possessed_by = Some(taker)`, `last_possessing_team = Some(team)`), set `DecisionState::Requested` only on the taker, and enter `Restart(reason)`; once `possessed_by` becomes `None`, it SHALL set all players `Requested` and enter `Play`.

#### Scenario: Perspective-aware set-piece key resolution and Play transition
- **WHEN** `FootballGameManager` assigns `Setup(reason)` targets for fixed set pieces (`"kick off"`, `"goal kick"`, or `"corner"`) on pitch `(W, L)`
- **THEN** key resolution computes `ownership = "own"` iff `restart_team == Some(player_team)` else `"opp"` and `side = "left"` iff `(A: x < W/2, B: x >= W/2)` else `"right"`, forming `"{reason} {ownership}"` or `"corner {ownership} {side}"`
- **AND** valid targets transition `Idle -> DecisionState::Pending(decision)` and emit `DecisionAssigned { reason: None }`, and once every player reaches `Stop` (`is_ready == true`) with a taker on the ball, `FootballGameManager` transitions to `GameStage::Restart(reason)`

#### Scenario: Setup transitions through Restart stage before Play
- **WHEN** all players are `is_ready == true` in `Setup(reason)` with `restart_team = Some(team)` and the taker (the player of `team` assigned to run to the restart point — the `on_ball` player for fixed set pieces, or the extra-pass-selected player for `"throw in"`) is within `1.0` m of the ball
- **THEN** `FootballGameManager` sets `ball_state.possessed_by = Some(taker)`, `ball_state.last_possessing_team = Some(team)`, sets `DecisionState::Requested` ONLY on `taker` (leaving all other players non-`Requested`), and emits `StageChange { stage: Restart(reason) }`
- **AND** on the tick after `ActionSystem` executes the taker's `Kick` (`ball_state.possessed_by == None`), `FootballGameManager` transitions all players to `DecisionState::Requested` and emits `StageChange { stage: Play }`

#### Scenario: Floating set piece delegates initial positioning to DecisionSystem
- **WHEN** `FootballGameManager` runs `Setup("throw in")` on players in `DecisionState::Idle`
- **THEN** it pins the ball to `restart_position` and transitions `Idle -> DecisionState::Requested` so `DecisionSystem` invokes each player's Lua set-piece handler once
- **AND** once every player reaches `Stop` (`is_ready == true`) and a player of `restart_team` is within `1.0` m of `restart_position`, `FootballGameManager` grants that taker possession, sets `DecisionState::Requested` only on the taker, and emits `StageChange { stage: Restart(reason) }`; otherwise the extra pass scenario below applies

#### Scenario: Floating set-piece extra pass assigns closest attacking player when none is on the ball
- **WHEN** all players reach `is_ready == true` during `Setup("throw in")` with `restart_team = Some(team)` and every player of `team` is strictly farther than `1.0` m from `restart_position`
- **THEN** `FootballGameManager` stays in `Setup("throw in")`, selects the player of `team` with the smallest 2D distance to `restart_position` (lowest `player_index` on ties, no goalkeeper exclusion), sets `is_ready = false` and `decision = DecisionState::Pending(Run(Point(restart_position)))`, and emits `DecisionAssigned { reason: None }`
- **AND** once that player arrives (`< 0.5` m -> `Pending(Stop)` -> `is_ready = true`), the next tick grants that taker possession, sets `DecisionState::Requested` only on the taker, and enters `GameStage::Restart(reason)`

#### Scenario: Defensive clearance push-out during set pieces
- **WHEN** a defending player (`player_team != restart_team`) during `Setup(reason)` with `restart_team = Some(team)` has a `Run` target or `Stop` position strictly closer than `R_min` (`2.0` m for `"throw in"`, `9.15` m for `"corner"`, `"kick off"`, and `"goal kick"`) to `restart_position.unwrap_or(ball.initial_position)`
- **THEN** `FootballGameManager` replaces their decision with `DecisionState::Pending(Run(Point(pushed_point)))` at distance `R_min + 0.5` m from the restart spot along the ray from the restart spot through that point (falling back toward own goal center if coincident, or toward pitch center if boundary clamping would leave distance `< R_min + 0.5`), clamped to `[0, W] x [0, L]`, resets `is_ready = false`, and emits `DecisionAssigned { reason: None }`
- **AND** the `0.5` m margin matches the `DecisionSystem` arrival threshold so a pushed player moves and settles at least `R_min` from the restart spot instead of being stopped inside it and re-pushed every tick

#### Scenario: Unknown setup reason or missing tactical region error handling
- **WHEN** `Setup(reason)` key resolution fails for an unknown `reason` or a non-taker lacks a region for the resolved key
- **THEN** `player_states[i].last_error` is populated, `player_states[i].decision` remains `DecisionState::Idle` so the player stays stationary, and `is_ready` remains `false`

