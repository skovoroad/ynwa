# Spec Delta

## MODIFIED Requirements

### Requirement: Replay Pipeline and Observable State Equivalence Contract

Replay world construction SHALL initialize `Game` from `record.header.config`, overlay `record.header.initial_state`, and run physics-only re-simulation driven by due journal entries (`entry.timestamp <= current_timestamp`, plus `Setup` ball pinning) without Lua, decision systems, sport manager, or RNG. A `GameState` field MAY be excluded from step-by-step replay equivalence only when no replay-world system reads it, and the equivalence assertion SHALL be one shared helper. Stepping `total_steps` times at `timestep` on the same platform MUST reproduce the observable `GameState` fields within `1e-4`.

#### Scenario: Observable state equivalence vs excluded internal coordination flags
- **WHEN** a match recorded on a platform with `timestep` is replayed step-by-step with `timestep` on the same platform
- **THEN** at every step, `elapsed_time`, `stage`, `restart_position`, `restart_team`, `team_stats`, `ball_state.{position, velocity, possessed_by, last_possessing_team}`, and `player_states[i].{position, velocity}` match the recorded run within `1e-4`, and `check_events` evaluated before each `Play` step matches `decode_football_events(&record.journal)`
- **AND** internal simulation and replay-coordination fields `ball_state.possession_cooldown_until` and `player_states[i].{decision, decision_reason, is_ready, last_error, last_decision_time}`, plus `step_count`, `referee_states`, and footer-only `player_stats`, are excluded from step-by-step replay equivalence guarantees

## ADDED Requirements

### Requirement: Replay World System Composition

The football replay world SHALL be composed of exactly `ReplaySetupBallPlacer`, `ReplayDriver`, and `PhysicsSystem`, in that execution order. The composition SHALL be pinned by an automated test; a deliberate change to the replay world's system set SHALL update that pinned test as part of the same change.

#### Scenario: Replay world composition is pinned
- **WHEN** the football replay world is constructed from a `Record`
- **THEN** its systems, in execution order, equal `ReplaySetupBallPlacer`, `ReplayDriver`, and `PhysicsSystem`, and the pinning test fails if a system is added, removed, or reordered without updating the pinned list
