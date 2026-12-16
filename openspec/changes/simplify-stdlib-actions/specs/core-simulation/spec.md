## MODIFIED Requirements

### Requirement: Action System Kick Mechanics

`Decision::Kick { target, speed }` and `Decision::Shoot` MUST be a no-op unless `possessed_by == Some(player_index)` and MUST NOT alter `player_state.velocity`. When possessed, `ActionSystem` SHALL launch a planar kick (capping `Kick` speed to `kick_speed(shot_power)` or sampling a goal-mouth aim point at `kick_speed(shot_power)` for `Shoot`), apply `kick_speed_spread(shot_accuracy)` and `max_kick_deviation(shot_accuracy)`, clear `possessed_by`, set `KICK_COOLDOWN`, and emit `KickOutcome`.

#### Scenario: Planar XZ kick launch, degenerate-target fallback, and pickup cooldown
- **WHEN** the ball owner executes `Decision::Kick { target, speed }`
- **THEN** `ball_state.velocity` lies strictly in the ground plane (`vy = 0.0`, falling back to `+X` direction if horizontal distance to `target` is `< 0.001` m; aerial kicks are unimplemented), its magnitude equals `min(speed, kick_speed(shot_power))` reduced by the downward-only `kick_speed_spread(shot_accuracy)`, `possessed_by` becomes `None`, `last_possessing_team` is retained, and `ball_state.possession_cooldown_until` is set to `timestamp + 0.2` (`KICK_COOLDOWN`) so the kicker cannot immediately reclaim the ball while short passes remain receivable

#### Scenario: Accuracy-scaled kick speed spread never exceeds the cap
- **WHEN** a player with `shot_accuracy = 100` and a player with `shot_accuracy = 10` each kick the ball at `temperature = 1.0`
- **THEN** the `shot_accuracy = 100` player's ball speed stays within `[95%, 100%]` of the capped reference speed, and the `shot_accuracy = 10` player's ball speed stays within `[75%, 100%]` of the capped reference speed, never exceeding it

#### Scenario: Goal shot selects an aim point inside the goal mouth before applying `shot_accuracy` deviation
- **WHEN** the ball owner executes `Decision::Shoot` (for either `Team::A` attacking `goal_b` or `Team::B` attacking `goal_a`)
- **THEN** at `temperature = 0.0`, the shot aims deterministically at the exact center of the opponent's goal at `kick_speed(shot_power)` with zero angular or speed spread
- **AND** at `temperature > 0.0`, `ActionSystem` first samples an aim point along the opponent goal width within `[goal.min_x + GOAL_POST_MARGIN, goal.max_x - GOAL_POST_MARGIN]` via `RngManager::randomize_range` and then applies `kick_speed_spread(shot_accuracy)` and `max_kick_deviation(shot_accuracy)` around that aim point, releases possession, sets `KICK_COOLDOWN`, and emits `KickOutcome`

### Requirement: Decision System Arrival Check and Setup Guard

`DecisionSystem` SHALL dispatch on `PlayerState::decision` on every step:
- `Pending(d)` or `Active(d)`: if `d` is `Run(target)` within XZ distance `< 0.5` m of its resolved target, assign `DecisionState::Pending(Decision::Stop)` (preserving `decision_reason`) and emit `DecisionAssigned { Stop, reason: None }`.
- `Requested`: invoke `DecisionMaker` in `Play`, `Setup(_)`, and `Restart(_)`. In `Setup(_)`, only `Decision::Run(_)` and `Decision::Stop` are allowed; any other variant MUST record `last_error`, clear `decision_reason` to `None`, transition to `DecisionState::Pending(Decision::Stop)`, update `last_decision_time`, and emit `JournalEvent::DecisionAssigned { decision: Stop, reason: None }`. In `Restart(_)`, if `DecisionMaker` returns a decision other than `Decision::Kick` or `Decision::Shoot`, or an error, `DecisionSystem` MUST record `last_error` and transition to `DecisionState::Pending(Decision::Kick)` aimed at the nearest teammate.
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

#### Scenario: Restart stage executes only taker decision and falls back to nearest-teammate pass on non-Kick or error
- **WHEN** `DecisionSystem` runs during `GameStage::Restart(_)` with `DecisionState::Requested` only on the taker
- **THEN** `DecisionMaker` is called only for the taker; if it returns `Decision::Kick`, the taker transitions to `DecisionState::Pending(Kick)`; if it returns `Decision::Shoot`, the taker transitions to `DecisionState::Pending(Shoot)`
- **AND** if it returns `Decision::Run`, `Decision::Stop`, or `Err`, `DecisionSystem` records `last_error` and transitions the taker to `DecisionState::Pending(Kick)` aimed toward the nearest teammate (excluding the taker) at pass reference speed (`17.0` m/s)
