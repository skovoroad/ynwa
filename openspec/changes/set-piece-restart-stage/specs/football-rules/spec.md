# Spec Delta

## MODIFIED Requirements

### Requirement: FootballWorldBuilder vs `create_football_world` Error Policy

`FootballWorldBuilder::new(repo, preambles_path)` SHALL load `team_a_id` then `team_b_id` (defaulting to `"team_a"` and `"team_b"`), store team IDs and `display_name`s in `GameConfig`, flip `Team::B` regions, load `core.lua` and `stdlib.lua`, default to `PLAYER_RNG_TEMPERATURE = 0.7`, `Setup("kick off")` with `restart_team = Some(Team::A)`, and wire the 6-system live pipeline. `build()` MUST return `Err` on `ScriptedDecisionMaker` failure unless `.with_placeholder_fallback()` is enabled.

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

On every `Setup(reason)` tick, `FootballGameManager` SHALL pin the ball to `restart_position.unwrap_or(ball.initial_position)`, assign `Run` targets for fixed set pieces (or enforce floating set-piece rules), and mark `Stop` players `is_ready = true`. Once all players are ready with a taker on the ball, it SHALL grant possession to the taker, set `needs_decision = true` only on the taker, and enter `Restart(reason)`. In `Restart(_)`, once `possessed_by` becomes `None`, it SHALL wake all players and enter `Play`.

#### Scenario: Perspective-aware set-piece key resolution and Play transition
- **WHEN** `FootballGameManager` assigns `Setup(reason)` targets on pitch `(W, L)`
- **THEN** key resolution computes `ownership = "own"` iff `restart_team == Some(player_team)` else `"opp"` and `side = "left"` iff `(A: x < W/2, B: x >= W/2)` else `"right"`, forming `"{reason} {ownership}"` or `"corner {ownership} {side}"`
- **AND** valid targets assign `current_decision` (`decision_processed = false`) and emit `DecisionAssigned { reason: None }`, and once every player reaches `Stop` (`is_ready == true`) with a taker on the ball, `FootballGameManager` transitions to `GameStage::Restart(reason)`

#### Scenario: Setup transitions through Restart stage before Play
- **WHEN** all players are `is_ready == true` in `Setup(reason)` with `restart_team = Some(team)` and a player of `team` is within `1.0` m of the ball
- **THEN** `FootballGameManager` sets `ball_state.possessed_by = Some(taker)`, `ball_state.last_possessing_team = Some(team)`, sets `needs_decision = true` ONLY on `taker` (`false` on all other players), and emits `StageChange { stage: Restart(reason) }`
- **AND** on the tick after `ActionSystem` executes the taker's `Kick` (`ball_state.possessed_by == None`), `FootballGameManager` sets `needs_decision = true` on all players and emits `StageChange { stage: Play }`

#### Scenario: Unknown setup reason or missing tactical region error handling
- **WHEN** `Setup(reason)` key resolution fails for an unknown `reason` or a non-taker lacks a region for the resolved key
- **THEN** `player_states[i].last_error` is populated, `current_decision` remains `None` so the player stays stationary, and `is_ready` remains `false`

