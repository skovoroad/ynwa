# Spec Delta

## MODIFIED Requirements

### Requirement: Decision System Arrival Check and Setup Guard

On every step, `DecisionSystem` SHALL check whether `Run(target)` is within `< 0.5` m XZ of its resolved target and immediately assign `Decision::Stop` (`decision_processed = false`, clearing `needs_decision` in `Setup`). When `needs_decision == true`, `DecisionSystem` SHALL invoke `decision_maker.make_decision(game, idx)` in both `Play` and `Setup(_)`. In `Setup(_)`, returning `Decision::Kick` MUST record `last_error` and assign `Decision::Stop` (`decision_processed = false`, `needs_decision = false`).

#### Scenario: Automatic stop upon crossing the 0.5 m horizontal arrival threshold
- **WHEN** a player executing `Decision::Run` comes within `< 0.5` m of the resolved target point in the XZ plane
- **THEN** `DecisionSystem` assigns `Decision::Stop` (`decision_processed = false`), emits `JournalEvent::DecisionAssigned` with `reason = None`, and `ActionSystem` zeroes the player's velocity within the same step

#### Scenario: Scripted setup decision invocation when manager leaves decision unset
- **WHEN** the game is in `GameStage::Setup(_)` and a player has `current_decision == None` and `needs_decision == true`
- **THEN** `DecisionSystem` invokes `DecisionMaker`, flips `Team::B` output to Display Orientation, stores `current_decision` (`decision_processed = false`), clears `needs_decision`, and emits `JournalEvent::DecisionAssigned`
- **AND** on subsequent `Setup` ticks while `current_decision` is `Some(...)`, `PlayerReactionSystem` keeps `needs_decision == false` so `DecisionMaker` is not called again

#### Scenario: Kick decision rejected during Setup with Stop fallback
- **WHEN** `DecisionMaker` returns `Decision::Kick` for a player during `GameStage::Setup(_)`
- **THEN** `DecisionSystem` records a descriptive `last_error`, assigns `Decision::Stop` (`decision_processed = false`, `needs_decision = false`), and emits `JournalEvent::DecisionAssigned { decision: Stop, reason: None }`
