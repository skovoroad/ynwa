# Spec Delta

## MODIFIED Requirements

### Requirement: Engine Config and `GAME_DATA` JSON Schema

Engine initialization SHALL pass `{"team_preambles": {"team_a", "team_b"}, "players": [{"script", "team", "static_data"}]}` where each player's `static_data` (exposed as `GAME_DATA`) contains `field: {width, length, columns, rows}`, `physics: {max_kick_speed, max_player_speed, avg_player_speed, ball_friction}` sourced from `ynwa-core` constants, and `zones` transformed into that player's team orientation (`Team::B` coordinates and arc angles flipped, while zone keys `<name>` / `<name>_a` / `<name>_b` keep their canonical names).

#### Scenario: Zone JSON representations in `GAME_DATA.zones`
- **WHEN** `Field` zones are serialized into `GAME_DATA.zones`
- **THEN** rectangles serialize as `{"type": "rectangle", "min_x", "max_x", "min_z", "max_z"}`, circles as `{"type": "circle", "center_x", "center_z", "radius"}`, arcs as `{"type": "arc", "center_x", "center_z", "radius", "start_angle", "end_angle"}` in **degrees** (`Team::B` rotates arc angles by 180°: `start_angle = start + 180.0`, `end_angle = end + 180.0`, normalized so `start_angle` falls in `[-180, 180)` and the span is preserved), and points as `{"type": "point", "x", "z", "tolerance": 0.5}`

#### Scenario: Physics constants in `GAME_DATA.physics`
- **WHEN** a player's `GAME_DATA` is initialized
- **THEN** `GAME_DATA.physics` contains `max_kick_speed`, `max_player_speed`, `avg_player_speed`, and `ball_friction` matching the engine's `kick_speed(100)`, `MAX_SPEED_METERS_PER_SECOND`, `AVG_SPEED_METERS_PER_SECOND`, and `BALL_FRICTION_DECELERATION` constants
