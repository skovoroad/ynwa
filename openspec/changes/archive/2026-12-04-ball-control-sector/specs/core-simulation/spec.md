# Spec Delta

## ADDED Requirements

### Requirement: Tactical Ball Control Team Computation

`ynwa-core` SHALL provide a pure `ball_control_team(game: &Game) -> Option<Team>` separate from refereeing `BallState::last_possessing_team`. A possessed ball MUST return its owner's team. A free ball MUST return `None` when `last_possessing_team` is `None` or planar speed `< 1.0` m/s; otherwise it MUST return `last_possessing_team` iff at least one player of that team lies ahead (`proj > 0`) in the forward sector of half-angle `max_kick_deviation(50)` and radius `v² / (2 · BALL_FRICTION_DECELERATION) + 5.0` m.

#### Scenario: Possessed ball gives control to owner's team
- **WHEN** `ball_state.possessed_by` is `Some(owner_index)`
- **THEN** `ball_control_team(game)` returns `Some(config.players[owner_index].team)` regardless of ball velocity or other players' positions

#### Scenario: Stopped or neutral free ball has no controlling team
- **WHEN** `ball_state.possessed_by` is `None` and either `ball_state.last_possessing_team` is `None` or planar ball speed is `< 1.0` m/s
- **THEN** `ball_control_team(game)` returns `None` even if a player of `last_possessing_team` stands near the ball

#### Scenario: Moving free ball retains control when at least one passing-team player is in forward sector
- **WHEN** `ball_state.possessed_by` is `None`, `last_possessing_team` is `Some(team)`, planar ball speed is `>= 1.0` m/s, and at least one player of `team` lies strictly ahead (`proj > 0`) inside the forward sector of half-angle `max_kick_deviation(50)` and radius `v² / (2 · BALL_FRICTION_DECELERATION) + 5.0` m (even if an opponent also stands inside the sector closer to the ball)
- **THEN** `ball_control_team(game)` returns `Some(team)`

#### Scenario: Moving free ball becomes free when no passing-team player lies in forward sector
- **WHEN** `ball_state.possessed_by` is `None`, `last_possessing_team` is `Some(team)`, planar ball speed is `>= 1.0` m/s, and no player of `team` lies strictly ahead (`proj > 0`) inside the forward sector (including when only opponents lie in the sector, or `team` players stand behind the ball or outside the angular/distance bounds)
- **THEN** `ball_control_team(game)` returns `None`

#### Scenario: Extra reach beyond stopping point preserves control on slightly underhit passes
- **WHEN** a free ball rolls toward a `last_possessing_team` receiver who stands strictly ahead inside half-angle `max_kick_deviation(50)` at a distance between `v² / (2 · BALL_FRICTION_DECELERATION)` and `v² / (2 · BALL_FRICTION_DECELERATION) + 5.0` m
- **THEN** `ball_control_team(game)` returns `Some(team)`, while a receiver beyond `v² / (2 · BALL_FRICTION_DECELERATION) + 5.0` m falls outside the sector and yields `None`
