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
