# Spec Delta

## MODIFIED Requirements

### Requirement: Player Reaction System Scheduling

`PlayerReactionSystem` SHALL update `PlayerState::needs_decision` per player:
- In `GameStage::Setup(_)`: set `needs_decision = current_decision.is_none()`.
- In `GameStage::Restart(_)`: leave `needs_decision` unchanged so only the taker selected by the Sport Game Manager acts.
- In `GameStage::Play`: NEVER clear an already-`true` `needs_decision`; set `needs_decision = true` when `timestamp - last_decision_time >= interval` (`3.0` s at rate `<= 10` down to `0.5` s at rate `>= 100`).

#### Scenario: Linear reaction interval bounds and midpoint scheduling
- **WHEN** `PlayerReactionSystem` updates players in `GameStage::Play`
- **THEN** `reaction_rate = 100` schedules decisions every `0.5` s, `reaction_rate = 10` every `3.0` s, midpoint `reaction_rate = 55` every `1.75` s (`timestamp - last_decision_time >= interval`), and any `needs_decision == true` raised earlier (e.g., on a possession change) remains `true` even before `interval` elapses

#### Scenario: Reaction and possession systems are inactive during Restart
- **WHEN** the game is in `GameStage::Restart(_)` with `needs_decision == true` only on the taker and `possessed_by == Some(taker)`
- **THEN** `PlayerReactionSystem` does not modify `needs_decision` for any player
- **AND** `BallPossessionSystem` returns immediately without running tackle contests or changing possession

### Requirement: Ball Possession Candidate Selection and Cooldown

`BallPossessionSystem` SHALL return immediately in `Setup(_)`, in `Restart(_)`, or while `timestamp - last_possession_change_time < 0.2` s (`POSSESSION_COOLDOWN`). Otherwise, it SHALL collect candidates within 3D distance `<= 1.0` m (`POSSESSION_RADIUS`) of the ball: if `possessed_by == Some(owner)`, ONLY opponents (`team != owner_team`) are eligible; if `possessed_by == None`, all players within `1.0` m are eligible. Empty candidate lists MUST leave possession unchanged.

#### Scenario: Teammates never steal from current ball owner
- **WHEN** a player possesses the ball while teammates are within the `1.0` m radius and all opponents are beyond `1.0` m
- **THEN** no candidates are eligible, `ball_state.possessed_by` stays unchanged, and neither the `0.2` s cooldown nor `PossessionChange` is triggered

### Requirement: Decision System Arrival Check and Setup Guard

On every step, `DecisionSystem` SHALL check whether `Run(target)` is within `< 0.5` m XZ of its target and immediately assign `Decision::Stop`. In `Play`, `Setup(_)`, and `Restart(_)`, `DecisionSystem` SHALL invoke `DecisionMaker` for players with `needs_decision == true`. In `Restart(_)`, if `DecisionMaker` returns a non-`Kick` decision or an error, `DecisionSystem` MUST record `last_error` and assign a fallback `Decision::Kick` aimed at the nearest teammate so the restart completes.

#### Scenario: Automatic stop upon crossing the 0.5 m horizontal arrival threshold
- **WHEN** a player executing `Decision::Run` comes within `< 0.5` m of the resolved target point in the XZ plane
- **THEN** `DecisionSystem` assigns `Decision::Stop` (`decision_processed = false`), emits `JournalEvent::DecisionAssigned` with `reason = None`, and `ActionSystem` zeroes the player's velocity within the same step

#### Scenario: Restart stage executes only taker decision and falls back to nearest-teammate pass on non-Kick or error
- **WHEN** `DecisionSystem` runs during `GameStage::Restart(_)` with `needs_decision == true` only on the taker
- **THEN** `DecisionMaker` is called only for the taker; if it returns `Decision::Kick`, that kick is assigned
- **AND** if it returns `Decision::Run`, `Decision::Stop`, or `Err`, `DecisionSystem` records `last_error` and assigns a fallback `Decision::Kick` toward the nearest teammate (excluding the taker) at pass reference speed (`17.0` m/s), clearing `needs_decision`

