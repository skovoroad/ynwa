# Spec Delta

## MODIFIED Requirements

### Requirement: Game Initialization and Partial State Merging

`Game::new` (defaulting to `Setup("kick off")`) and `Game::with_stage` SHALL initialize `GameState` deterministically at `elapsed_time = 0.0` and `step_count = 0`. Players start off-field at `(-5.0, 0.0, field_length / 2.0)` with `DecisionState::Idle` in `Setup(_)` or at `regions["start"].center()` (panicking if `"start"` is missing) with `DecisionState::Requested` in `Play`. `Game::apply_state_spec` MUST merge only `Some` fields from `PartialStateSpec` and reject out-of-bounds `player_index`.

#### Scenario: Immediate initial ball pickup readiness and selective spec override
- **WHEN** `Game` is initialized and an optional `PartialStateSpec` is applied
- **THEN** `BallState` starts at `config.ball.initial_position` with `last_possession_change_time = -1.0` so the possession cooldown does not block pickup at `t >= 0.0`, players start in `DecisionState::Idle` in `Setup(_)` or `DecisionState::Requested` in `Play`, and `apply_state_spec` overrides only present `stage`, `ball`, `players` positions, `setup`, and `score` fields while leaving omitted fields at stage defaults

### Requirement: Player Reaction System Scheduling

`PlayerReactionSystem` SHALL update `PlayerState::decision` per player:
- In `GameStage::Setup(_)`: no-op — MUST leave `PlayerState::decision` unchanged (the Sport Game Manager owns `Setup` transitions).
- In `GameStage::Play`: NEVER clear an already-`Requested` state; transition `decision` to `DecisionState::Requested` when `timestamp - last_decision_time >= interval`, linearly interpolated by clamped `reaction_rate` (`10..=100`) from `3.0` s (`<= 10`) down to `0.5` s (`>= 100`).

#### Scenario: Linear reaction interval bounds and midpoint scheduling
- **WHEN** `PlayerReactionSystem` updates players in `GameStage::Play`
- **THEN** `reaction_rate = 100` transitions `decision` to `DecisionState::Requested` every `0.5` s, `reaction_rate = 10` every `3.0` s, midpoint `reaction_rate = 55` every `1.75` s (`timestamp - last_decision_time >= interval`), and an already-`Requested` state remains `Requested` even before `interval` elapses

#### Scenario: Setup stage leaves player decision state untouched
- **WHEN** `PlayerReactionSystem` runs during `GameStage::Setup(_)` on players in `Idle`, `Requested`, `Pending(_)`, or `Active(_)`
- **THEN** every player's `DecisionState` remains unchanged

### Requirement: Ball Possession Tackle Contest and Transition Side Effects

In `BallPossessionSystem`, a single candidate wins without RNG; multiple candidates are scored in ascending `player_index` order via `rng.randomize(tackle_rate as f32, 0.5)` (`±50%` at `temperature = 1.0`) and sorted descending (lower index wins ties). On possession change, it MUST update `possessed_by`, set `last_possession_change_time` and `last_possessing_team`, transition **all** players to `DecisionState::Requested`, and emit `PossessionChange`.

#### Scenario: Deterministic tie-breaking and global wake-up on possession change
- **WHEN** multiple candidates within `1.0` m contest a ball after cooldown and tie on effective tackle score (such as equal `tackle_rate` at `temperature = 0.0`)
- **THEN** the candidate with the lowest `player_index` wins possession, `last_possessing_team` becomes that winner's team, all players transition to `DecisionState::Requested`, and `JournalEvent::PossessionChange` is recorded

### Requirement: Decision System Arrival Check and Setup Guard

`DecisionSystem` SHALL dispatch on `PlayerState::decision` on every step:
- `Pending(d)` or `Active(d)`: if `d` is `Run(target)` within XZ distance `< 0.5` m of its resolved target, assign `DecisionState::Pending(Decision::Stop)` (preserving `decision_reason`) and emit `DecisionAssigned { Stop, reason: None }`.
- `Requested`: invoke `decision_maker.make_decision(game, idx)` (subject to stage rules).
- `Idle`: no-op.

#### Scenario: Automatic stop upon crossing the 0.5 m horizontal arrival threshold
- **WHEN** a player in `DecisionState::Active(Decision::Run(_))` or `Pending(Decision::Run(_))` comes within `< 0.5` m of the resolved target point in the XZ plane
- **THEN** `DecisionSystem` transitions the player to `DecisionState::Pending(Decision::Stop)`, preserves `decision_reason`, emits `JournalEvent::DecisionAssigned` with `reason = None`, and `ActionSystem` zeroes the player's velocity and transitions to `Active(Stop)` within the same step

#### Scenario: Exhaustive DecisionState transitions in DecisionSystem
- **WHEN** `DecisionSystem` runs on players in `Idle`, `Requested`, `Pending(_)`, and `Active(_)`
- **THEN** `Idle` leaves state unchanged without calling `DecisionMaker`; `Requested` invokes `DecisionMaker` and transitions to `Pending(display_decision)` on `Ok` or `Idle` (or `Pending(error_decision)`) on `Err`; and non-arrived `Pending`/`Active` decisions remain unchanged without calling `DecisionMaker`

### Requirement: Decision Maker Invocation, Orientation Flip, and Error Isolation

When `player_state.decision` is `DecisionState::Requested`, `DecisionSystem` SHALL call `decision_maker.make_decision(game, idx)`, flip `Team::B` decisions to Display Orientation, transition to `DecisionState::Pending(display_decision)` with `decision_reason`, set `last_decision_time = timestamp`, clear `last_error`, and emit `DecisionAssigned`. On `Err`, it MUST transition to `Idle` (or `Pending(error_decision)` from `on_error`), update `last_decision_time`, and store `last_error`.

#### Scenario: Rate-limited script error isolation and default stub
- **WHEN** `DecisionMaker::make_decision` returns an error (syntax, runtime error, or timeout) with the default error handler (or when default `PlaceholderDecisionMaker` runs to a random `GridCell`)
- **THEN** on error `player_state.decision` becomes `DecisionState::Idle`, `last_error` records the failure, and `last_decision_time = timestamp` throttles retries until the next reaction interval or possession change

### Requirement: Action System Stop and Run Velocity Computation

`ActionSystem` SHALL process only players in `DecisionState::Pending(decision)` and transition them to `DecisionState::Active(decision)` (sharing identical kinematics with replay). `Decision::Stop` sets `velocity = 0`. `Decision::Run(target)` resolves `target` (`Point`, `GridCell`, or `Region`) to a `Point3D`; if 3D distance `< 0.5` m, `velocity = 0`, otherwise speed is linear in clamped `speed_rate` (`10..=100`) from `3.333` to `11.111` m/s along the normalized direction.

#### Scenario: Delayed-pursuit ball chasing vs live arrival check
- **WHEN** `ActionSystem` processes `DecisionState::Pending(Decision::Run(DecisionTarget::Point))` for a moving target
- **THEN** the player transitions to `DecisionState::Active(Run(Point))`, their velocity aims straight at that fixed point until a new decision is requested, and `DecisionSystem` checks `< 0.5` m XZ arrival against that fixed point

#### Scenario: Run velocity resolution for static targets
- **WHEN** `ActionSystem` processes `DecisionState::Pending(Decision::Run)` with `Point`, `GridCell`, or `Region`
- **THEN** it resolves the target `Point3D` once, sets `velocity = 0` if 3D distance `< 0.5` m or sets constant `speed_rate`-calibrated velocity toward that point, transitions to `DecisionState::Active(Run)` so subsequent ticks do not re-process it, while `DecisionSystem` checks `< 0.5` m XZ arrival on every tick
