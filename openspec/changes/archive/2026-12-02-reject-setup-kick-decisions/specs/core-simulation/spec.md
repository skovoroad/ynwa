# Spec Delta

## MODIFIED Requirements

### Requirement: Decision System Arrival Check and Setup Guard

`DecisionSystem` SHALL dispatch on `PlayerState::decision` on every step:
- `Pending(d)` or `Active(d)`: if `d` is `Run(target)` within XZ distance `< 0.5` m of its resolved target, assign `DecisionState::Pending(Decision::Stop)` (preserving `decision_reason`) and emit `DecisionAssigned { Stop, reason: None }`.
- `Requested`: invoke `decision_maker.make_decision(game, idx)` in both `Play` and `Setup(_)`. In `Setup(_)`, only `Decision::Run(_)` and `Decision::Stop` are allowed; any other variant MUST record `last_error`, clear `decision_reason` to `None`, transition to `DecisionState::Pending(Decision::Stop)`, update `last_decision_time`, and emit `JournalEvent::DecisionAssigned { decision: Stop, reason: None }`.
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
