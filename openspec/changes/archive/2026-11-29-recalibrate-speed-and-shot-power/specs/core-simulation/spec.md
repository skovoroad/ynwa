# Spec Delta

## MODIFIED Requirements

### Requirement: Ball Possession Candidate Selection and Cooldown

`BallPossessionSystem` SHALL return immediately in `Setup(_)` or while `timestamp - last_possession_change_time < 0.2` s (`POSSESSION_COOLDOWN`). Otherwise, it SHALL collect candidates within 3D distance `<= 1.0` m (`POSSESSION_RADIUS`) of the ball: if `possessed_by == Some(owner)`, ONLY opponents (`team != owner_team`) are eligible; if `possessed_by == None`, all players within `1.0` m are eligible. Empty candidate lists MUST leave possession unchanged.

#### Scenario: Teammates never steal from current ball owner
- **WHEN** a player possesses the ball while teammates are within the `1.0` m radius and all opponents are beyond `1.0` m
- **THEN** no candidates are eligible, `ball_state.possessed_by` stays unchanged, and neither the `0.2` s cooldown nor `PossessionChange` is triggered

### Requirement: Action System Stop and Run Velocity Computation

`ActionSystem` SHALL process every player with `current_decision.is_some() && !decision_processed` and set `decision_processed = true` (sharing identical target/velocity kinematics with replay). `Decision::Stop` sets `velocity = 0`. `Decision::Run(target)` resolves `target` (`Point`, `GridCell`, or `Region`) to a `Point3D`; if 3D distance `< 0.5` m, `velocity = 0`, otherwise player speed is a linear function of `speed_rate` (clamped to `10..=100`) from `3.333` m/s at `10` to `11.111` m/s at `100`, applied along the normalized direction vector.

#### Scenario: Delayed-pursuit ball chasing vs live arrival check
- **WHEN** `ActionSystem` processes `Decision::Run(DecisionTarget::Point)` for a moving target (such as a ball-chasing script decision)
- **THEN** the player's velocity aims straight at that fixed point until a new decision is made, and `DecisionSystem` checks `< 0.5` m XZ arrival against that fixed point (`DecisionTarget::Ball` no longer exists)

#### Scenario: Run velocity resolution for static targets
- **WHEN** `ActionSystem` processes `Decision::Run` with `Point`, `GridCell`, or `Region`
- **THEN** it resolves the target `Point3D` once, sets `velocity = 0` if 3D distance `< 0.5` m, or sets constant velocity at the `speed_rate`-calibrated m/s toward that point (linear from `3.333` m/s at rate `10` to `11.111` m/s at rate `100`), while `DecisionSystem` checks `< 0.5` m XZ arrival on every tick

### Requirement: Action System Kick Mechanics

`Decision::Kick { target, speed }` in `ActionSystem` MUST be a no-op unless `possessed_by == Some(player_index)` and MUST NOT alter `player_state.velocity`. When possessed, `ActionSystem` SHALL cap the decision's `speed` to `kick_speed(shot_power)` m/s (so the kick never exceeds the player's `shot_power`), reduce it by a downward-only, accuracy-scaled spread from `kick_speed_spread(shot_accuracy)` (up to `5%` at `shot_accuracy = 100` and up to `25%` at `shot_accuracy = 10`), apply XZ angular deviation linearly interpolated by `shot_accuracy` (`10..=100`) from `±45°` down to `±5°`, set `ball_state.velocity = (vx, 0.0, vz)`, clear `possessed_by = None`, set `last_possession_change_time = timestamp`, and emit `KickOutcome`.

#### Scenario: Planar XZ kick launch, degenerate-target fallback, and pickup cooldown
- **WHEN** the ball owner executes `Decision::Kick { target, speed }`
- **THEN** `ball_state.velocity` lies strictly in the ground plane (`vy = 0.0`, falling back to `+X` direction if horizontal distance to `target` is `< 0.001` m; aerial kicks are unimplemented), its magnitude equals `min(speed, kick_speed(shot_power))` reduced by the downward-only `kick_speed_spread(shot_accuracy)`, `possessed_by` becomes `None`, `last_possessing_team` is retained, and advancing `last_possession_change_time` activates the `0.2` s cooldown so the kicker cannot immediately reclaim the ball

#### Scenario: Accuracy-scaled kick speed spread never exceeds the cap
- **WHEN** a player with `shot_accuracy = 100` and a player with `shot_accuracy = 10` each kick the ball at `temperature = 1.0`
- **THEN** the `shot_accuracy = 100` player's ball speed stays within `[95%, 100%]` of the capped reference speed, and the `shot_accuracy = 10` player's ball speed stays within `[75%, 100%]` of the capped reference speed, never exceeding it

### Requirement: Physics System Kinematics and Ball Friction

`PhysicsSystem` SHALL compute `dt = timestamp - self.last_update` (init `0.0`), update `last_update = timestamp`, and return if `dt <= 0.0`. Players integrate `position += velocity * dt` without inertia, collisions, or boundary clamping. A possessed ball snaps to its owner's position with `velocity = 0`; a moving free ball decelerates by `3.5` m/s² (clamped at `0.0` speed) **before** integrating `ball.position += ball.velocity * dt` (no gravity or bounce).

#### Scenario: Semi-implicit free-ball friction integration without direction reversal
- **WHEN** `PhysicsSystem` advances a moving free ball over `dt > 0.0`
- **THEN** ball speed is first reduced by `3.5 * dt` m/s (clamped to `>= 0.0` so friction never reverses velocity) and the updated velocity is then multiplied by `dt` to advance `ball.position`
