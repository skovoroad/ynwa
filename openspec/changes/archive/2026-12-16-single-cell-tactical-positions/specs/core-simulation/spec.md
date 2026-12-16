## MODIFIED Requirements

### Requirement: Game Initialization and Partial State Merging

`GameBuilder::new(config, rng)` (defaulting to `Setup("kick off")`) and `GameBuilder::with_stage(stage)` SHALL initialize `GameState` deterministically via `build()` at `elapsed_time = 0.0` and `step_count = 0`. Players start off-field at `(-5.0, 0.0, field_length / 2.0)` with `DecisionState::Idle` in `Setup(_)` or at `tactical_positions["basic"].center()` (where `PlayerDef::tactical_positions` is `HashMap<String, GridCell>`, panicking if `"basic"` is missing) with `DecisionState::Requested` in `Play`. `Game::apply_state_spec` MUST merge only `Some` fields from `PartialStateSpec` and reject out-of-bounds `player_index`.

#### Scenario: Immediate initial ball pickup readiness and selective spec override
- **WHEN** `Game` is initialized and an optional `PartialStateSpec` is applied
- **THEN** `BallState` starts at `config.ball.initial_position` with `possession_cooldown_until = 0.0` so the possession cooldown does not block pickup at `t >= 0.0`, players start in `DecisionState::Idle` in `Setup(_)` or at `tactical_positions["basic"].center()` with `DecisionState::Requested` in `Play`, and `apply_state_spec` overrides only present `stage`, `ball`, `players` positions, `setup`, and `score` fields while leaving omitted fields at stage defaults

