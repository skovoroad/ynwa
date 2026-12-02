# Spec Delta

## MODIFIED Requirements

### Requirement: Player Reaction System Scheduling

`PlayerReactionSystem` SHALL update `PlayerState::decision` per player:
- In `GameStage::Setup(_)` and `GameStage::Restart(_)`: no-op — MUST leave `PlayerState::decision` unchanged so the Sport Game Manager explicitly controls who acts.
- In `GameStage::Play`: NEVER clear an already-`Requested` state; transition `decision` to `DecisionState::Requested` when `timestamp - last_decision_time >= interval` (`3.0` s at rate `<= 10` down to `0.5` s at rate `>= 100`).

#### Scenario: Linear reaction interval bounds and midpoint scheduling
- **WHEN** `PlayerReactionSystem` updates players in `GameStage::Play`
- **THEN** `reaction_rate = 100` transitions `decision` to `DecisionState::Requested` every `0.5` s, `reaction_rate = 10` every `3.0` s, midpoint `reaction_rate = 55` every `1.75` s (`timestamp - last_decision_time >= interval`), and an already-`Requested` state remains `Requested` even before `interval` elapses

#### Scenario: Setup stage leaves player decision state untouched
- **WHEN** `PlayerReactionSystem` runs during `GameStage::Setup(_)` on players in `Idle`, `Requested`, `Pending(_)`, or `Active(_)`
- **THEN** every player's `DecisionState` remains unchanged

#### Scenario: Reaction and possession systems are inactive during Restart
- **WHEN** the game is in `GameStage::Restart(_)` with `DecisionState::Requested` only on the taker and `possessed_by == Some(taker)`
- **THEN** `PlayerReactionSystem` does not modify `decision` for any player
- **AND** `BallPossessionSystem` returns immediately without running tackle contests or changing possession

### Requirement: Ball Possession Candidate Selection and Cooldown

`BallPossessionSystem` SHALL return immediately in `Setup(_)`, in `Restart(_)`, or while `timestamp - last_possession_change_time < 0.2` s (`POSSESSION_COOLDOWN`). Otherwise, it SHALL collect candidates within 3D distance `<= 1.0` m (`POSSESSION_RADIUS`) of the ball: if `possessed_by == Some(owner)`, ONLY opponents (`team != owner_team`) are eligible; if `possessed_by == None`, all players within `1.0` m are eligible. Empty candidate lists MUST leave possession unchanged.

#### Scenario: Teammates never steal from current ball owner
- **WHEN** a player possesses the ball while teammates are within the `1.0` m radius and all opponents are beyond `1.0` m
- **THEN** no candidates are eligible, `ball_state.possessed_by` stays unchanged, and neither the `0.2` s cooldown nor `PossessionChange` is triggered

### Requirement: Decision System Arrival Check and Setup Guard

`DecisionSystem` SHALL dispatch on `PlayerState::decision` on every step:
- `Pending(d)` or `Active(d)`: if `d` is `Run(target)` within XZ distance `< 0.5` m of its resolved target, assign `DecisionState::Pending(Decision::Stop)` (preserving `decision_reason`) and emit `DecisionAssigned { Stop, reason: None }`.
- `Requested`: invoke `DecisionMaker` in `Play`, `Setup(_)`, and `Restart(_)`. In `Setup(_)`, only `Decision::Run(_)` and `Decision::Stop` are allowed; any other variant MUST record `last_error`, clear `decision_reason` to `None`, transition to `DecisionState::Pending(Decision::Stop)`, update `last_decision_time`, and emit `JournalEvent::DecisionAssigned { decision: Stop, reason: None }`. In `Restart(_)`, if `DecisionMaker` returns a non-`Kick` decision or an error, `DecisionSystem` MUST record `last_error` and transition to `DecisionState::Pending(Decision::Kick)` aimed at the nearest teammate.
- `Idle`: no-op.

#### Scenario: Automatic stop upon crossing the 0.5 m horizontal arrival threshold
- **WHEN** a player in `DecisionState::Active(Decision::Run(_))` or `Pending(Decision::Run(_))` comes within `< 0.5` m of the resolved target point in the XZ plane
- **THEN** `DecisionSystem` transitions the player to `DecisionState::Pending(Decision::Stop)`, emits `JournalEvent::DecisionAssigned` with `reason = None`, and `ActionSystem` zeroes the player's velocity and transitions to `Active(Stop)` within the same step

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

#### Scenario: Restart stage executes only taker decision and falls back to nearest-teammate pass on non-Kick or error
- **WHEN** `DecisionSystem` runs during `GameStage::Restart(_)` with `DecisionState::Requested` only on the taker
- **THEN** `DecisionMaker` is called only for the taker; if it returns `Decision::Kick`, the taker transitions to `DecisionState::Pending(Kick)`
- **AND** if it returns `Decision::Run`, `Decision::Stop`, or `Err`, `DecisionSystem` records `last_error` and transitions the taker to `DecisionState::Pending(Kick)` aimed toward the nearest teammate (excluding the taker) at pass reference speed (`17.0` m/s)

