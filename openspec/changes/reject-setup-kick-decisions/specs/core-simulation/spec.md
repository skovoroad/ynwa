# Spec Delta

## MODIFIED Requirements

### Requirement: Decision System Arrival Check and Setup Guard

`DecisionSystem` SHALL dispatch on `PlayerState::decision`: `Pending`/`Active` `Run` within `< 0.5` m XZ transitions to `Pending(Stop)`; `Requested` invokes `DecisionMaker` in both `Play` and `Setup(_)`; `Idle` is a no-op. In `Setup(_)`, only `Decision::Run(_)` and `Decision::Stop` are allowed; any other variant MUST record `last_error` and transition to `DecisionState::Pending(Decision::Stop)`.

#### Scenario: Automatic stop upon crossing the 0.5 m horizontal arrival threshold
- **WHEN** a player in `DecisionState::Active(Decision::Run(_))` or `Pending(Decision::Run(_))` comes within `< 0.5` m of the resolved target point in the XZ plane
- **THEN** `DecisionSystem` transitions the player to `DecisionState::Pending(Decision::Stop)`, emits `JournalEvent::DecisionAssigned` with `reason = None`, and `ActionSystem` zeroes the player's velocity and transitions to `Active(Stop)` within the same step

#### Scenario: Scripted setup decision invocation when manager requests a decision
- **WHEN** the game is in `GameStage::Setup(_)` and a player is in `DecisionState::Requested`
- **THEN** `DecisionSystem` invokes `DecisionMaker`, flips `Team::B` output to Display Orientation, transitions the player to `DecisionState::Pending(display_decision)`, and emits `JournalEvent::DecisionAssigned`
- **AND** on subsequent `Setup` ticks while the player is in `Pending(_)` or `Active(_)`, `DecisionMaker` is not called again

#### Scenario: Non-positioning decision rejected during Setup with Stop fallback
- **WHEN** `DecisionMaker` returns a decision outside the `Setup` allowlist (`Decision::Run(_) | Decision::Stop`), such as `Decision::Kick`, during `GameStage::Setup(_)`
- **THEN** `DecisionSystem` records a descriptive `last_error`, transitions the player to `DecisionState::Pending(Decision::Stop)`, and emits `JournalEvent::DecisionAssigned { decision: Stop, reason: None }`
