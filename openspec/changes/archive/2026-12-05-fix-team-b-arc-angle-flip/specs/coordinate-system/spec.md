# Spec Delta

## MODIFIED Requirements

### Requirement: Involutory 180-Degree Reflection Formulas for Team B

Flipping between Display Orientation and `Team::B` Orientation SHALL apply a 180-degree point reflection around `(field_width / 2, field_length / 2)` preserving `Y` and ordering invariants (`min <= max`, `top_left <= bottom_right`, `start_angle < end_angle`). Applying any flip operation twice MUST return the original value, with arc angles equal to the original modulo 360°.

#### Scenario: Point, circle, point-zone, and rectangle reflection
- **WHEN** spatial primitives are flipped on a pitch of width `W` and length `L`
- **THEN** `Point3D(x, y, z)` maps to `(W - x, y, L - z)`, `Circle` and `PointZone` centers `(cx, cz)` map to `(W - cx, L - cz)`, and `Rectangle { min_x, max_x, min_z, max_z }` maps to `{ min_x: W - max_x, max_x: W - min_x, min_z: L - max_z, max_z: L - min_z }`

#### Scenario: GridCell and Region reflection with corner swap
- **WHEN** `GridCell(col, row)` or `Region { top_left, bottom_right }` is flipped on a `(Cols, Rows)` grid
- **THEN** each cell maps to `(Cols - col + 1, Rows - row + 1)` and `Region` swaps flipped corners `(flip(bottom_right), flip(top_left))` so `top_left <= bottom_right` holds (e.g., `"A1:B2"` on `26x40` maps to `"Y39:Z40"`)

#### Scenario: Arc angle reflection in Team B static data
- **WHEN** an `ArcZone` with Display Orientation degree span `[start_deg, end_deg]` is serialized into `GAME_DATA.zones` for `Team::B`
- **THEN** `center` maps to `(W - cx, L - cz)` and degree angles map to a 180° rotation `start_angle = start_deg + 180.0`, `end_angle = end_deg + 180.0`, normalized so `start_angle` falls in `[-180, 180)` and the span `end_angle - start_angle` equals `end_deg - start_deg`

#### Scenario: Team B arc angles open toward the field center
- **WHEN** the penalty arc and corner arcs are serialized into `GAME_DATA.zones` for a `Team::B` player
- **THEN** each arc's angular span opens into the pitch: `penalty_arc_b` faces the field center and `corner_arc_bottom_a` faces into the field rather than out of it
