# Spec Delta

## MODIFIED Requirements

### Requirement: Replay Pipeline and Observable State Equivalence Contract

Replay world construction SHALL initialize `Game` from `record.header.config`, overlay `record.header.initial_state`, and run physics-only re-simulation driven by due journal entries (`entry.timestamp <= current_timestamp`, plus `Setup` ball pinning) without Lua, decision systems, sport manager, or RNG. Stepping `total_steps` times at `timestep` on the same platform MUST reproduce all observable `GameState` fields within `1e-4`.

#### Scenario: Observable state equivalence vs excluded internal coordination flags
- **WHEN** a match recorded on a platform with `timestep` is replayed step-by-step with `timestep` on the same platform
- **THEN** at every step, `elapsed_time`, `stage`, `restart_position`, `restart_team`, `team_stats`, `player_stats`, `ball_state.{position, velocity, possessed_by, last_possessing_team}`, and `player_states[i].{position, velocity, decision, decision_reason}` match the recorded run within `1e-4`, and `check_events` evaluated before each `Play` step matches `decode_football_events(&record.journal)`
- **AND** internal simulation and replay-coordination fields `ball_state.possession_cooldown_until` and `player_states[i].{is_ready, last_error, last_decision_time}` are excluded from replay equivalence guarantees

