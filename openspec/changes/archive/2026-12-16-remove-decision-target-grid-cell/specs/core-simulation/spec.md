## MODIFIED Requirements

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

