# Spec Delta

## MODIFIED Requirements

### Requirement: Ball Possession Tackle Contest and Transition Side Effects

In `BallPossessionSystem`, a single candidate wins without RNG; multiple candidates are scored in ascending `player_index` order via `rng.randomize(tackle_rate as f32, 0.5)` (`±50%` at `temperature = 1.0`) and sorted descending (lower index wins ties). On possession change, it MUST update `possessed_by`, sync `ball_state.velocity` to the winner's velocity, set `last_possession_change_time` and `last_possessing_team`, wake **all** players (`needs_decision = true`), and emit `PossessionChange`.

#### Scenario: Deterministic tie-breaking and global wake-up on possession change
- **WHEN** multiple candidates within `1.0` m contest a ball after cooldown and tie on effective tackle score (such as equal `tackle_rate` at `temperature = 0.0`)
- **THEN** the candidate with the lowest `player_index` wins possession, `ball_state.velocity` is immediately set to that winner's velocity, `last_possessing_team` becomes that winner's team, all players get `needs_decision = true`, and `JournalEvent::PossessionChange` is recorded

### Requirement: Physics System Kinematics and Ball Friction

`PhysicsSystem` SHALL compute `dt = timestamp - self.last_update` (init `0.0`), update `last_update = timestamp`, and return if `dt <= 0.0`. Players integrate `position += velocity * dt` without inertia, collisions, or boundary clamping. A possessed ball copies its owner's position and velocity; a moving free ball decelerates by `3.5` m/s² (clamped at `0.0` speed) **before** integrating `ball.position += ball.velocity * dt` (no gravity or bounce).

#### Scenario: Possessed ball inherits owner position and velocity
- **WHEN** `PhysicsSystem` advances a tick (`dt > 0.0`) while `ball.possessed_by == Some(owner)`
- **THEN** `ball.position` equals `player_states[owner].position` and `ball.velocity` equals `player_states[owner].velocity` (without applying free-ball friction)

#### Scenario: Semi-implicit free-ball friction integration without direction reversal
- **WHEN** `PhysicsSystem` advances a moving free ball over `dt > 0.0`
- **THEN** ball speed is first reduced by `3.5 * dt` m/s (clamped to `>= 0.0` so friction never reverses velocity) and the updated velocity is then multiplied by `dt` to advance `ball.position`
