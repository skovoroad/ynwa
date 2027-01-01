# Core Simulation Specification

## Purpose

Defines `World` step execution across arbitrary system pipelines, `Game` initialization and partial state merging, temperature-controlled randomness (`RngManager`), and the 7-system **live match** pipeline (`SportGameManager -> PlayerReactionSystem -> BallPossessionSystem -> DecisionSystem -> ActionSystem -> PhysicsSystem -> MotionTelemetrySystem`).

Live-match step dataflow (`rules -> intent -> action -> physics`) and coordination flags (replay and test worlds register different system subsets on `World`; see `recording-and-replay`):
1. **Sport Game Manager**: evaluates match events first, switches `GameStage` (`Setup(reason)` / `Play`), and assigns non-scripted positioning decisions in `Setup` — ensuring events take effect before player decisions in the same tick without one-frame lag.
2. **`PlayerReactionSystem`**: transitions `decision` to `DecisionState::Requested` when a player's `reaction_rate` timer elapses in `Play`; no-op in `Setup`.
3. **`BallPossessionSystem`**: resolves `1.0` m ball contests before scripts run and transitions **only the new owner** to `DecisionState::Requested` upon possession change (other players keep their current `DecisionState` and react on their own `PlayerReactionSystem` timers).
4. **`DecisionSystem`**: checks 2D arrival for `Pending`/`Active` decisions (`< 0.5` m -> `DecisionState::Pending(Decision::Stop)`) every tick; invokes `DecisionMaker` for `Requested` players (never in `Setup`), flips `Team::B` output to Display Orientation, and transitions to `DecisionState::Pending`.
5. **`ActionSystem`**: consumes `DecisionState::Pending` once into straight-line velocity (`Stop`/`Run`) or a ball kick (`Kick`), transitioning to `DecisionState::Active`.
6. **`PhysicsSystem`**: integrates `position += velocity * dt` and free-ball friction last so all step mutations apply consistently. In `Setup`, reaching a target triggers `Decision::Stop` (step 4), which the Sport Game Manager observes on the next tick to mark `is_ready = true` until all players are ready to enter `Play`.
7. **`MotionTelemetrySystem`**: accumulates each player's 2D planar displacement into `PlayerTelemetry::play_distance` during `Play` after physics, without modifying team or player statistics.

Key domain concepts:
- **`temperature` (`RngConfig::temperature`, `0.0..=1.0`)**: continuous stochasticity scale controlling random spread across tackle contests and kicks — `0.0` disables all randomness for deterministic tests, `1.0` gives full variance, and live matches use `0.7`.
- **`possessed_by` vs `last_possessing_team` (`BallState`)**: `possessed_by` is the current physical ball carrier (cleared to `None` immediately when kicked), whereas `last_possessing_team` is refereeing attribution for boundary rules and journal/replay (cleared only on `Setup`). Scripts observe tactical control through `ball_control_team(game)` instead (see `Tactical Ball Control Team Computation`).

## Requirements

### Requirement: Game Initialization and Partial State Merging

`GameBuilder::new(config, rng)` (defaulting to `Setup("kick off")`) and `GameBuilder::with_stage(stage)` SHALL initialize `GameState` deterministically via `build()` at `elapsed_time = 0.0` and `step_count = 0`. Players start off-field at `(-5.0, 0.0, field_length / 2.0)` with `DecisionState::Idle` in `Setup(_)` or at `tactical_positions["basic"].center()` (where `PlayerDef::tactical_positions` is `HashMap<String, GridCell>`, panicking if `"basic"` is missing) with `DecisionState::Requested` in `Play`. `Game::apply_state_spec` MUST merge only `Some` fields from `PartialStateSpec` and reject out-of-bounds `player_index`.

#### Scenario: Immediate initial ball pickup readiness and selective spec override
- **WHEN** `Game` is initialized and an optional `PartialStateSpec` is applied
- **THEN** `BallState` starts at `config.ball.initial_position` with `possession_cooldown_until = 0.0` so the possession cooldown does not block pickup at `t >= 0.0`, players start in `DecisionState::Idle` in `Setup(_)` or at `tactical_positions["basic"].center()` with `DecisionState::Requested` in `Play`, and `apply_state_spec` overrides only present `stage`, `ball`, `players` positions, `setup`, and `score` fields while leaving omitted fields at stage defaults

### Requirement: Configurable World Step Execution and Live Simulation Ordering

`World::step(&mut self, timestep: f32)` SHALL compute `new_ts = elapsed_time + timestep`, call each registered `System::update(&mut game, new_ts)` in insertion order **before** advancing `game.step(timestep)` (`elapsed_time = new_ts` and `step_count += 1`). `World` MUST allow arbitrary system lists (replay, tests), while **live match** worlds MUST order: Sport Game Manager, `PlayerReactionSystem`, `BallPossessionSystem`, `DecisionSystem`, `ActionSystem`, `PhysicsSystem`, `MotionTelemetrySystem`.

#### Scenario: Pre-step elapsed_time visibility and pipeline composability
- **WHEN** `World::step(timestep)` runs at `elapsed_time = t_prev` and `step_count = n_prev` on either a 7-system live match world or a reduced replay/test world
- **THEN** every registered system receives `timestamp = t_prev + timestep` while observing `game.state.elapsed_time == t_prev` and `game.state.step_count == n_prev`, after which `elapsed_time` becomes `new_ts` and `step_count` becomes `n_prev + 1`, and in a live match world flags raised by earlier systems propagate through `DecisionSystem`, `ActionSystem`, `PhysicsSystem`, and `MotionTelemetrySystem` within the **same** step

### Requirement: Temperature-Controlled Randomness (`RngManager`)

`DefaultRngManager` (`RngConfig { temperature, seed }`) SHALL assert `0.0 <= temperature <= 1.0`. At `temperature == 0.0`, `next()` MUST return `0.5`, `randomize(base, _)` MUST return exact `base`, and `randomize_range(_)` MUST return `0.0`. At `temperature > 0.0`, `randomize(base, pct)` MUST scale `base` by a uniform offset within `±(temperature * pct)`, and `randomize_range(max)` MUST sample uniformly within `[-temperature * max, +temperature * max]`.

#### Scenario: Zero-temperature determinism
- **WHEN** `DefaultRngManager` is created with `temperature = 0.0`
- **THEN** tackle contest scores equal exact `tackle_rate` and kick speeds and directions experience zero random deviation

### Requirement: Player Reaction System Scheduling

`PlayerReactionSystem` SHALL update `PlayerState::decision` per player:
- In `GameStage::Setup(_)` and `GameStage::Restart(_)`: no-op — MUST leave `PlayerState::decision` unchanged so the Sport Game Manager explicitly controls who acts.
- In `GameStage::Play`: NEVER clear an already-`Requested` state; transition `decision` to `DecisionState::Requested` when `timestamp - last_decision_time >= interval` (`3.0` s at rate `<= 10` down to `0.5` s at rate `>= 100`).

#### Scenario: Linear reaction interval bounds and midpoint scheduling
- **WHEN** `PlayerReactionSystem` updates players in `GameStage::Play`
- **THEN** `reaction_rate = 100` transitions `decision` to `DecisionState::Requested` every `0.5` s, `reaction_rate = 10` every `3.0` s, midpoint `reaction_rate = 55` every `1.75` s (`timestamp - last_decision_time >= interval`), and an already-`Requested` state remains `Requested` even before `interval` elapses

#### Scenario: Setup stage leaves player decision state untouched
- **WHEN** `PlayerReactionSystem` runs during `GameStage::Setup(_)` on players in `Idle`, `Requested`, `Pending(_)`, or `Active(_)`
- **THEN** every player's `DecisionState` remains unchanged

#### Scenario: Reaction and possession systems are inactive during Restart
- **WHEN** the game is in `GameStage::Restart(_)` with `DecisionState::Requested` only on the taker and `possessed_by == Some(taker)`
- **THEN** `PlayerReactionSystem` does not modify `decision` for any player
- **AND** `BallPossessionSystem` returns immediately without running tackle contests or changing possession

### Requirement: Ball Possession Candidate Selection and Cooldown

`BallPossessionSystem` SHALL return immediately in `Setup(_)`, in `Restart(_)`, or while `timestamp < ball_state.possession_cooldown_until`. Otherwise, it SHALL collect players within 3D distance `<= 1.0` m (`POSSESSION_RADIUS`): for a free ball, all nearby players are candidates; for a possessed ball (`Some(owner)`), nearby opponents (`team != owner_team`) are collected and, if non-empty, `owner` is included alongside them (teammates stay excluded). Empty lists MUST leave state unchanged.

#### Scenario: Teammates never steal from current ball owner
- **WHEN** a player possesses the ball while teammates are within the `1.0` m radius and all opponents are beyond `1.0` m
- **THEN** no opponents are eligible, `ball_state.possessed_by` stays unchanged, and none of `possession_cooldown_until`, `PossessionContest`, or `PossessionChange` is triggered

#### Scenario: Failed tackle activates cooldown without possession transition
- **WHEN** an opponent enters `<= 1.0` m of a possessed ball at `timestamp >= ball_state.possession_cooldown_until` and loses the `tackle_rate` contest to the current owner
- **THEN** `ball_state.possessed_by` remains unchanged, `ball_state.possession_cooldown_until` is set to `timestamp + 1.0` (`TACKLE_COOLDOWN`), player `DecisionState` values are unchanged, `JournalEvent::PossessionContest` is emitted with `previous_owner = Some(owner)` and `winner = owner`, and no `PossessionChange` event is emitted

#### Scenario: Weaker challenger cannot steal through repeated contests
- **WHEN** a ball owner (`tackle_rate = 100`) is challenged within `1.0` m by an opponent (`tackle_rate = 10`) at `temperature = 0.0`, and the opponent remains within the `1.0` m radius across several seconds
- **THEN** each contest re-gates the cooldown to `timestamp + 1.0` and emits `JournalEvent::PossessionContest` with `winner = owner` while the owner retains, so `ball_state.possessed_by` stays with the owner and no `PossessionChange` to the challenger is emitted

### Requirement: Ball Possession Tackle Contest and Winner-Only Wake-Up

A single candidate wins without RNG; multiple candidates are scored in ascending `player_index` order via `rng.randomize(tackle_rate as f32, 0.5)` (current owner wins ties; else lower index). Multi-candidate contests (`candidates.len() >= 2`) MUST emit `JournalEvent::PossessionContest` (before any `PossessionChange`); uncontested claims MUST NOT. Multi-candidate contests MUST set `possession_cooldown_until = timestamp + 1.0`; uncontested free-ball claims MUST leave it unchanged. Ownership changes MUST update `possessed_by`, `ball_state.velocity`, `last_possessing_team`, wake only the winner, and emit `PossessionChange`.

#### Scenario: Uncontested free-ball pickup does not emit PossessionContest
- **WHEN** a single player within `1.0` m claims a free ball with no other candidates in radius
- **THEN** `JournalEvent::PossessionChange` is recorded and no `JournalEvent::PossessionContest` is emitted

#### Scenario: Uncontested free-ball pickup does not activate tackle cooldown
- **WHEN** a single player is within `1.0` m of a free ball at `timestamp >= ball_state.possession_cooldown_until` with no other players within `1.0` m
- **THEN** that player wins possession (`possessed_by`, `ball_state.velocity`, `last_possessing_team`, winner `DecisionState::Requested`, and `PossessionChange` update as usual)
- **AND** `ball_state.possession_cooldown_until` is not advanced, so an opponent entering `<= 1.0` m on any subsequent tick can immediately contest possession

#### Scenario: Deterministic tie-breaking and winner-only wake-up on possession change
- **WHEN** multiple candidates within `1.0` m contest a free ball after cooldown and tie on effective tackle score (such as equal `tackle_rate` at `temperature = 0.0`)
- **THEN** the candidate with the lowest `player_index` wins possession, `ball_state.velocity` is immediately set to that winner's velocity, `ball_state.possession_cooldown_until` becomes `timestamp + 1.0`, `last_possessing_team` becomes that winner's team, only the winner transitions to `DecisionState::Requested` (all other players keep their existing `DecisionState`, including already-`Requested` players), and `JournalEvent::PossessionContest` (`previous_owner = None`) is recorded immediately before `JournalEvent::PossessionChange`

#### Scenario: Owner defends possession against a weaker or equal challenger
- **WHEN** a ball owner (`tackle_rate = 70`) is challenged within `1.0` m by an opponent with lower or equal `tackle_rate` (`<= 70`) at `temperature = 0.0` (regardless of whether the owner is on Team A or Team B)
- **THEN** the owner wins the contest and retains possession, `ball_state.possession_cooldown_until` becomes `timestamp + 1.0`, player `DecisionState` values remain unchanged, `JournalEvent::PossessionContest` (`previous_owner = Some(owner)`, `winner = owner`) is recorded, and no `PossessionChange` event is recorded

#### Scenario: Stronger challenger steals possession from owner
- **WHEN** a ball owner (`tackle_rate = 60`) is challenged within `1.0` m by an opponent with strictly higher `tackle_rate` (`80`) at `temperature = 0.0` (or wins an RNG upset at `temperature > 0.0`)
- **THEN** the challenger wins possession, `possessed_by`, `ball_state.velocity`, and `last_possessing_team` update to the challenger, `ball_state.possession_cooldown_until` becomes `timestamp + 1.0`, only the challenger transitions to `DecisionState::Requested` (the former owner and all other players keep their existing `DecisionState`), and `JournalEvent::PossessionContest` (`previous_owner = Some(owner)`, `winner = challenger`) is recorded immediately before `JournalEvent::PossessionChange`

#### Scenario: Won tackle is not immediately reversed by the former owner
- **WHEN** a contest at `timestamp = t` changes ownership to a stronger challenger and the former owner remains within `1.0` m of the ball during the following second
- **THEN** `BallPossessionSystem` runs no further contest until `t + 1.0`, so `possessed_by` stays with the challenger and no `PossessionChange` is emitted before `t + 1.0`

### Requirement: Decision System Arrival Check and Setup Guard

`DecisionSystem` SHALL dispatch on `PlayerState::decision` on every step:
- `Pending(d)` or `Active(d)`: if `d` is `Run(target)` within XZ distance `< 0.5` m of its resolved target, assign `DecisionState::Pending(Decision::Stop)` (preserving `decision_reason`) and emit `DecisionAssigned { Stop, reason: None }`.
- `Requested`: invoke `DecisionMaker` in `Play`, `Setup(_)`, and `Restart(_)`. In `Setup(_)`, only `Decision::Run(_)` and `Decision::Stop` are allowed; any other variant MUST record `last_error`, clear `decision_reason` to `None`, transition to `DecisionState::Pending(Decision::Stop)`, update `last_decision_time`, and emit `JournalEvent::DecisionAssigned { decision: Stop, reason: None }`. In `Restart(_)`, if `DecisionMaker` returns a decision other than `Decision::Kick` or `Decision::Shoot`, or an error, `DecisionSystem` MUST record `last_error` and transition to `DecisionState::Pending(Decision::Kick)` aimed at the nearest teammate.
- `Idle`: no-op.

#### Scenario: Automatic stop upon crossing the 0.5 m horizontal arrival threshold
- **WHEN** a player in `DecisionState::Active(Decision::Run(_))` or `Pending(Decision::Run(_))` comes within `< 0.5` m of the resolved target point in the XZ plane
- **THEN** `DecisionSystem` transitions the player to `DecisionState::Pending(Decision::Stop)`, preserves `decision_reason`, emits `JournalEvent::DecisionAssigned` with `reason = None`, and `ActionSystem` zeroes the player's velocity and transitions to `Active(Stop)` within the same step

#### Scenario: Exhaustive DecisionState transitions in DecisionSystem
- **WHEN** `DecisionSystem` runs on players in `Idle`, `Requested`, `Pending(_)`, and `Active(_)`
- **THEN** `Idle` leaves state unchanged without calling `DecisionMaker`; `Requested` invokes `DecisionMaker` and transitions to `Pending(display_decision)` on `Ok` or `Idle` (or `Pending(error_decision)`) on `Err`; and non-arrived `Pending`/`Active` decisions remain unchanged without calling `DecisionMaker`

#### Scenario: Scripted setup decision invocation when manager requests a decision
- **WHEN** the game is in `GameStage::Setup(_)` and a player is in `DecisionState::Requested`
- **THEN** `DecisionSystem` invokes `DecisionMaker`, flips `Team::B` output to Display Orientation, transitions the player to `DecisionState::Pending(display_decision)`, and emits `JournalEvent::DecisionAssigned`
- **AND** on subsequent `Setup` ticks while the player is in `Pending(_)` or `Active(_)`, `DecisionMaker` is not called again

#### Scenario: Non-positioning decision rejected during Setup with Stop fallback
- **WHEN** `DecisionMaker` returns a decision outside the `Setup` allowlist (`Decision::Run(_) | Decision::Stop`), such as `Decision::Kick`, during `GameStage::Setup(_)`
- **THEN** `DecisionSystem` records a descriptive `last_error`, clears `decision_reason` to `None`, updates `last_decision_time`, transitions the player to `DecisionState::Pending(Decision::Stop)`, and emits `JournalEvent::DecisionAssigned { decision: Stop, reason: None }`

#### Scenario: Restart stage executes only taker decision and falls back to nearest-teammate pass on non-Kick or error
- **WHEN** `DecisionSystem` runs during `GameStage::Restart(_)` with `DecisionState::Requested` only on the taker
- **THEN** `DecisionMaker` is called only for the taker; if it returns `Decision::Kick`, the taker transitions to `DecisionState::Pending(Kick)`; if it returns `Decision::Shoot`, the taker transitions to `DecisionState::Pending(Shoot)`
- **AND** if it returns `Decision::Run`, `Decision::Stop`, or `Err`, `DecisionSystem` records `last_error` and transitions the taker to `DecisionState::Pending(Kick)` aimed toward the nearest teammate (excluding the taker) at pass reference speed (`17.0` m/s)

### Requirement: Decision Maker Invocation, Orientation Flip, and Error Isolation

When `player_state.decision` is `DecisionState::Requested`, `DecisionSystem` SHALL call `decision_maker.make_decision(game, idx)`, flip `Team::B` decisions to Display Orientation, transition to `DecisionState::Pending(display_decision)` with `decision_reason`, set `last_decision_time = timestamp`, clear `last_error`, and emit `DecisionAssigned`. On `Err`, it MUST transition to `Idle` (or `Pending(error_decision)` from `on_error`), update `last_decision_time`, and store `last_error`.

#### Scenario: Rate-limited script error isolation and default stub
- **WHEN** `DecisionMaker::make_decision` returns an error (syntax, runtime error, or timeout) with the default error handler (or when default `PlaceholderDecisionMaker` runs to a random single-cell `Region`)
- **THEN** on error `player_state.decision` becomes `DecisionState::Idle`, `last_error` records the failure, and `last_decision_time = timestamp` throttles retries until the next reaction interval or possession change

### Requirement: Action System Stop and Run Velocity Computation

`ActionSystem` SHALL process only players in `DecisionState::Pending(decision)` and transition them to `DecisionState::Active(decision)` (sharing identical kinematics with replay). `Decision::Stop` sets `velocity = 0`. `Decision::Run(target)` resolves `target` (`Point` or `Region`) to a `Point3D`; if 3D distance `< 0.5` m, `velocity = 0`, otherwise speed is linear in clamped `speed_rate` (`10..=100`) from `3.333` to `11.111` m/s along the normalized direction.

#### Scenario: Delayed-pursuit ball chasing vs live arrival check
- **WHEN** `ActionSystem` processes `DecisionState::Pending(Decision::Run(DecisionTarget::Point))` for a moving target
- **THEN** the player transitions to `DecisionState::Active(Run(Point))`, their velocity aims straight at that fixed point until a new decision is requested, and `DecisionSystem` checks `< 0.5` m XZ arrival against that fixed point

#### Scenario: Run velocity resolution for static targets
- **WHEN** `ActionSystem` processes `DecisionState::Pending(Decision::Run)` with `Point` or `Region`
- **THEN** it resolves the target `Point3D` once, sets `velocity = 0` if 3D distance `< 0.5` m or sets constant `speed_rate`-calibrated velocity toward that point, transitions to `DecisionState::Active(Run)` so subsequent ticks do not re-process it, while `DecisionSystem` checks `< 0.5` m XZ arrival on every tick

### Requirement: Action System Kick Mechanics

`Decision::Kick { target, speed }` and `Decision::Shoot` MUST be a no-op unless `possessed_by == Some(player_index)` and MUST NOT alter `player_state.velocity`. When possessed, `ActionSystem` SHALL launch a planar kick (capping `Kick` speed to `kick_speed(shot_power)` or sampling a goal-mouth aim point at `kick_speed(shot_power)` for `Shoot`), apply `kick_speed_spread(shot_accuracy)` and `max_kick_deviation(shot_accuracy)`, clear `possessed_by`, set `KICK_COOLDOWN`, and emit `KickOutcome`.

#### Scenario: Planar XZ kick launch, degenerate-target fallback, and pickup cooldown
- **WHEN** the ball owner executes `Decision::Kick { target, speed }`
- **THEN** `ball_state.velocity` lies strictly in the ground plane (`vy = 0.0`, falling back to `+X` direction if horizontal distance to `target` is `< 0.001` m; aerial kicks are unimplemented), its magnitude equals `min(speed, kick_speed(shot_power))` reduced by the downward-only `kick_speed_spread(shot_accuracy)`, `possessed_by` becomes `None`, `last_possessing_team` is retained, and `ball_state.possession_cooldown_until` is set to `timestamp + 0.2` (`KICK_COOLDOWN`) so the kicker cannot immediately reclaim the ball while short passes remain receivable

#### Scenario: Accuracy-scaled kick speed spread never exceeds the cap
- **WHEN** a player with `shot_accuracy = 100` and a player with `shot_accuracy = 10` each kick the ball at `temperature = 1.0`
- **THEN** the `shot_accuracy = 100` player's ball speed stays within `[95%, 100%]` of the capped reference speed, and the `shot_accuracy = 10` player's ball speed stays within `[75%, 100%]` of the capped reference speed, never exceeding it

#### Scenario: Goal shot selects an aim point inside the goal mouth before applying `shot_accuracy` deviation
- **WHEN** the ball owner executes `Decision::Shoot` (for either `Team::A` attacking `goal_b` or `Team::B` attacking `goal_a`)
- **THEN** at `temperature = 0.0`, the shot aims deterministically at the exact center of the opponent's goal at `kick_speed(shot_power)` with zero angular or speed spread
- **AND** at `temperature > 0.0`, `ActionSystem` first samples an aim point along the opponent goal width within `[goal.min_x + GOAL_POST_MARGIN, goal.max_x - GOAL_POST_MARGIN]` via `RngManager::randomize_range` and then applies `kick_speed_spread(shot_accuracy)` and `max_kick_deviation(shot_accuracy)` around that aim point, releases possession, sets `KICK_COOLDOWN`, and emits `KickOutcome`

### Requirement: Physics System Kinematics and Ball Friction

`PhysicsSystem` SHALL compute `dt = timestamp - self.last_update` (init `0.0`), update `last_update = timestamp`, and return if `dt <= 0.0`. Players integrate `position += velocity * dt` without inertia, collisions, or boundary clamping. A possessed ball copies its owner's position and velocity; a moving free ball decelerates by `3.5` m/s² (clamped at `0.0` speed) **before** integrating `ball.position += ball.velocity * dt` (no gravity or bounce).

#### Scenario: Possessed ball inherits owner position and velocity
- **WHEN** `PhysicsSystem` advances a tick (`dt > 0.0`) while `ball.possessed_by == Some(owner)`
- **THEN** `ball.position` equals `player_states[owner].position` and `ball.velocity` equals `player_states[owner].velocity` (without applying free-ball friction)

#### Scenario: Semi-implicit free-ball friction integration without direction reversal
- **WHEN** `PhysicsSystem` advances a moving free ball over `dt > 0.0`
- **THEN** ball speed is first reduced by `3.5 * dt` m/s (clamped to `>= 0.0` so friction never reverses velocity) and the updated velocity is then multiplied by `dt` to advance `ball.position`

### Requirement: Tactical Ball Control Team Computation

`ynwa-core` SHALL provide a pure `ball_control_team(game: &Game) -> Option<Team>` separate from refereeing `BallState::last_possessing_team`. A possessed ball MUST return its owner's team. A free ball MUST return `None` when `last_possessing_team` is `None` or planar speed `< 1.0` m/s; otherwise it MUST return `last_possessing_team` iff at least one player of that team lies ahead (`proj > 0`) in the forward sector of half-angle `max_kick_deviation(50)` and radius `v² / (2 · BALL_FRICTION_DECELERATION) + 5.0` m.

#### Scenario: Possessed ball gives control to owner's team
- **WHEN** `ball_state.possessed_by` is `Some(owner_index)`
- **THEN** `ball_control_team(game)` returns `Some(config.players[owner_index].team)` regardless of ball velocity or other players' positions

#### Scenario: Stopped or neutral free ball has no controlling team
- **WHEN** `ball_state.possessed_by` is `None` and either `ball_state.last_possessing_team` is `None` or planar ball speed is `< 1.0` m/s
- **THEN** `ball_control_team(game)` returns `None` even if a player of `last_possessing_team` stands near the ball

#### Scenario: Moving free ball retains control when at least one passing-team player is in forward sector
- **WHEN** `ball_state.possessed_by` is `None`, `last_possessing_team` is `Some(team)`, planar ball speed is `>= 1.0` m/s, and at least one player of `team` lies strictly ahead (`proj > 0`) inside the forward sector of half-angle `max_kick_deviation(50)` and radius `v² / (2 · BALL_FRICTION_DECELERATION) + 5.0` m (even if an opponent also stands inside the sector closer to the ball)
- **THEN** `ball_control_team(game)` returns `Some(team)`

#### Scenario: Moving free ball becomes free when no passing-team player lies in forward sector
- **WHEN** `ball_state.possessed_by` is `None`, `last_possessing_team` is `Some(team)`, planar ball speed is `>= 1.0` m/s, and no player of `team` lies strictly ahead (`proj > 0`) inside the forward sector (including when only opponents lie in the sector, or `team` players stand behind the ball or outside the angular/distance bounds)
- **THEN** `ball_control_team(game)` returns `None`

#### Scenario: Extra reach beyond stopping point preserves control on slightly underhit passes
- **WHEN** a free ball rolls toward a `last_possessing_team` receiver who stands strictly ahead inside half-angle `max_kick_deviation(50)` at a distance between `v² / (2 · BALL_FRICTION_DECELERATION)` and `v² / (2 · BALL_FRICTION_DECELERATION) + 5.0` m
- **THEN** `ball_control_team(game)` returns `Some(team)`, while a receiver beyond `v² / (2 · BALL_FRICTION_DECELERATION) + 5.0` m falls outside the sector and yields `None`

### Requirement: Player Motion Telemetry System

`ynwa-core` SHALL store sport-agnostic motion telemetry in `PlayerState::telemetry` (`PlayerTelemetry { play_distance: Length }` initialized to `0.0` m and serialized in SI meters as part of `GameState`) and provide `MotionTelemetrySystem` (`new()` and `from_timestamp(last_update)`) that accumulates each player's 2D planar displacement (`hypot(vx * dt, vz * dt)`) into `play_distance` strictly during `GameStage::Play` without modifying `player_stats` or `team_stats`.

#### Scenario: MotionTelemetrySystem accumulates planar play_distance during Play only
- **WHEN** `MotionTelemetrySystem` runs after `PhysicsSystem` while a player moves `5.0` m in `Setup("kick off")`, `12.0` m in `Play`, and `3.0` m in `Restart("throw in")`
- **THEN** `player_state.telemetry.play_distance` equals `12.0` m (within floating-point tolerance)

#### Scenario: MotionTelemetrySystem never writes to player_stats
- **WHEN** `MotionTelemetrySystem` steps during `Play`
- **THEN** `game.state.player_stats` and `game.state.team_stats` remain completely untouched by `MotionTelemetrySystem`

#### Scenario: Resumed MotionTelemetrySystem matches continuous telemetry accumulation
- **WHEN** a mid-match `GameState` snapshot at `t_mid` is restored via `Game::apply_state` and stepped with `MotionTelemetrySystem::from_timestamp(t_mid)`
- **THEN** `player_state.telemetry.play_distance` continues accumulating from the restored value and matches a continuous run within floating-point tolerance
