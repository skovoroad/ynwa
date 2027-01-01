# Spec Delta

## MODIFIED Requirements

### Requirement: Configurable World Step Execution and Live Simulation Ordering

`World::step(&mut self, timestep: f32)` SHALL compute `new_ts = elapsed_time + timestep`, call each registered `System::update(&mut game, new_ts)` in insertion order **before** advancing `game.step(timestep)` (`elapsed_time = new_ts` and `step_count += 1`). `World` MUST allow arbitrary system lists (replay, tests), while **live match** worlds MUST order: Sport Game Manager, `PlayerReactionSystem`, `BallPossessionSystem`, `DecisionSystem`, `ActionSystem`, `PhysicsSystem`, `MotionTelemetrySystem`.

#### Scenario: Pre-step elapsed_time visibility and pipeline composability
- **WHEN** `World::step(timestep)` runs at `elapsed_time = t_prev` and `step_count = n_prev` on either a 7-system live match world or a reduced replay/test world
- **THEN** every registered system receives `timestamp = t_prev + timestep` while observing `game.state.elapsed_time == t_prev` and `game.state.step_count == n_prev`, after which `elapsed_time` becomes `new_ts` and `step_count` becomes `n_prev + 1`, and in a live match world flags raised by earlier systems propagate through `DecisionSystem`, `ActionSystem`, `PhysicsSystem`, and `MotionTelemetrySystem` within the **same** step

## ADDED Requirements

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

