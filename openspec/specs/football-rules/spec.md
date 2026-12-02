# Football Rules Specification

## Purpose

Defines the football domain layer (`ynwa-football`): regulation pitch dimensions and all 19 named zones, mandatory set-piece tactical keys and `on_ball` validation, `FootballWorldBuilder` assembly, match event detection (`Goal`, `Touchline`, `GoalLine`), and `FootballGameManager` stage transitions and set-piece orchestration.

Key domain concepts:
- **Set-Piece Keys**: 8 fixed string identifiers bridging `ynwa-core`'s sport-agnostic `GameStage::Setup(reason)` to concrete football restart formations (combining stoppage `reason`, restarting team `own`/`opp`, and flank `left`/`right`) to look up each player's `Setup` assignment from `tactical.toml`. Floating set pieces such as `"throw in"` have no tactical key: their positioning is delegated to player scripts via `team_has_set_piece` / `opponent_has_set_piece`.
- **`"on_ball"` marker**: special `tactical.toml` value used instead of a grid `Region` to designate the single taker of one of the four fixed `own` set pieces (`PlayerDef::set_piece_roles`), who runs to the ball's restart point while teammates run to their assigned `Region`s.

## Requirements

### Requirement: Regulation Football Pitch Dimensions and Aspect Ratio

`create_football_field()` SHALL construct a `68.0` m × `104.615_38` m pitch with a `26 × 40` tactical grid (`cell_size ≈ 2.615385` m), `GOAL_WIDTH = 7.32` m, `GOAL_DEPTH = 2.5` m, and `GOAL_KICK_OFFSET = 5.5` m. Custom pitch construction via `create_football_field_with_dimensions(width, length, cols, rows)` MUST return `Err` whenever `|(width / cols) - (length / rows)| > 0.01` m so tactical grid cells remain square.

#### Scenario: Rejecting non-square custom pitch grid dimensions
- **WHEN** `create_football_field_with_dimensions` is called with `(width / cols)` and `(length / rows)` differing by more than `0.01` m
- **THEN** it returns `Err` without panicking

### Requirement: Complete 19-Zone Football Pitch Geometry

Every football `Field` SHALL register exactly **19** zones (`3` neutral `None` zones + `8` per-team zones for `Some(Team::A)` and `Some(Team::B)` in Display Orientation), and every `ArcZone` MUST satisfy `start_angle < end_angle` in radians. `BallDef::initial_position` MUST equal the `center_spot` point `(W / 2, 0.0, L / 2)`.

#### Scenario: Neutral and rectangular team zones
- **WHEN** a football pitch of width `W` and length `L` builds its rectangular, circular, and point zones
- **THEN** neutral zones are `field` (`Rect [0..W, 0..L]`), `center_circle` (`Circle (W/2, L/2), r = 9.15`), and `center_spot` (`Point (W/2, 0, L/2)`)
- **AND** per-team zones (`Team::A` at `Z = 0`, `Team::B` mirrored at `Z = L`) are `half` (`[0..L/2]` / `[L/2..L]`), `goal_area` (centered width `18.32`, length `5.5`), `penalty_area` (centered width `47.076_92`, length `18.307_69`), `penalty_spot` (`Point (W/2, 0, 11.0)` / `(W/2, 0, L - 11.0)`), and `goal` (centered width `7.32`, `A: z in [-2.5, 0.0]`, `B: z in [L, L + 2.5]`)

#### Scenario: Penalty arc and corner arc radian spans
- **WHEN** a football pitch of width `W` and length `L` builds its `ArcZone`s
- **THEN** `penalty_arc` (`r = 9.15` at `penalty_spot`, `dz = 18.307_69 - 11.0`, `dx = sqrt(9.15^2 - dz^2)`) spans `[atan2(dz, dx), atan2(dz, -dx)]` for `A` and `[atan2(-dz, -dx), atan2(-dz, dx)]` for `B`
- **AND** `corner_arc_bottom` (`r = 1.0` at `x = 0`) spans `A: (0, 0) [0, pi/2]` and `B: (0, L) [-pi/2, 0]`, while `corner_arc_top` (`r = 1.0` at `x = W`) spans `A: (W, 0) [pi/2, pi]` and `B: (W, L) [pi, 3*pi/2]`

### Requirement: Mandatory 8 Fixed Set-Piece Keys and `on_ball` Role Validation

`FootballWorldBuilder` SHALL require every player on both teams to declare all **8** fixed `SET_PIECE_KEYS` in `tactical.set_piece_positions`. Each of the **4** `own` keys MUST have `count("on_ball") == 1` per team; all other keys (including all **4** `opp` keys) MUST have `count("on_ball") == 0`. `"on_ball"` populates `PlayerDef::set_piece_roles` (not `regions`), and `"kick off opp"` aliases `REGION_START_POSITION` (`"start"`).

#### Scenario: Exact catalog of 8 mandatory fixed set-piece keys
- **WHEN** team tactical configurations are validated at startup
- **THEN** the 4 `own` keys (`count("on_ball") == 1`) are `"kick off own"`, `"goal kick own"`, `"corner own left"`, and `"corner own right"`
- **AND** the 4 `opp` keys (`count("on_ball") == 0`) are `"kick off opp"`, `"goal kick opp"`, `"corner opp left"`, and `"corner opp right"`
- **AND** `"throw in ..."` keys are no longer required or used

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

### Requirement: Football Event Detection Priority and Boundary Conditions

During `GameStage::Play` ONLY, `check_events(game)` SHALL return at most **one** `FootballEvent` per step in priority order: (1) `Goal(conceding_team)` (scorer is `conceding_team.opposite()`), (2) `Touchline(ball_pos, last_team)`, (3) `GoalLine(ball_pos, last_team)`. Boundary checks MUST account for `BALL_RADIUS = 0.11` m, and `last_team` uses `last_possessing_team` (defaulting to `Team::A` when `None`).

#### Scenario: Exact geometric predicates for Goal, Touchline, and GoalLine
- **WHEN** `check_events` evaluates ball center `(bx, by, bz)` with `r = 0.11` m and goal X-span `[gx_min, gx_max]`
- **THEN** `Goal(team)` triggers iff `bz - r >= gz_min && bz + r <= gz_max && gx_min <= bx && bx <= gx_max`; `Touchline` triggers iff `bx + r < 0.0 || bx - r > W`; and `GoalLine` triggers iff `(bz + r < 0.0 || bz - r > L)` AND `!(gx_min <= bx && bx <= gx_max)`

### Requirement: FootballGameManager Event Transitions and Restart Assignment

When `check_events` yields an event in `Play`, `FootballGameManager` SHALL first emit `JournalEvent::External { kind: "football_event", data }` (`{"event": "goal"|"touchline"|"goal_line", "team": "A"|"B"}`) and then apply stage/restart transitions: `Goal`, `Touchline`, and `GoalLine` reset all players (`is_ready = false`, `decision = DecisionState::Idle`, emitting `DecisionsReset`), emit `RestartSet` and `StageChange`, and enter `Setup(reason)`.

#### Scenario: Restart parameters for Goal, Touchline, Goal Kick, and Corner
- **WHEN** `FootballGameManager` handles a boundary or scoring event on pitch `(W, L)`
- **THEN** `Goal(conceding)` increments `team_stats[conceding.opposite()]["score"]` by `1.0` (`StatUpdate`) and sets `Setup("kick off")` with `restart_position = None`, `restart_team = Some(conceding)`
- **AND** `Touchline(pos, last)` clamps `restart_position` to `(clamp(pos.x, 0.0, W), 0.0, clamp(pos.z, 0.0, L))` and sets `Setup("throw in")` with `restart_team = Some(last.opposite())`
- **AND** `GoalLine(pos, last)` (with `attacking = B` if `pos.z < L/2` else `A`) sets `Setup("goal kick")` at `(W/2, 0, 5.5)` or `(W/2, 0, L - 5.5)` with `restart_team = Some(last.opposite())` when `last == attacking`, or `Setup("corner")` at nearest corner `{(0,0,0), (W,0,0), (0,0,L), (W,0,L)}` with `restart_team = Some(attacking)` when `last != attacking`
- **AND** all players are reset to `DecisionState::Idle` (not `Requested`) so `DecisionSystem` does not preempt `assign_setup_decisions` on the transition tick, and `restart_position` and `restart_team` are latched before `Setup` ticks clear `ball_state.last_possessing_team = None`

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
