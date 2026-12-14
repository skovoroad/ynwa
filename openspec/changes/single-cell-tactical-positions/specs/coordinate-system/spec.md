## MODIFIED Requirements

### Requirement: Spreadsheet Grid Notation and Region Validation

`GridCell` (single grid square) and `Region` (rectangular range `top_left..=bottom_right`) SHALL address `GridDimensions { columns, rows }` using 1-based base-26 column labels along `X` (`A=1..Z=26, AA=27..`, case-insensitive input, uppercase output) and 1-based row digits along `Z` (`"M22"`). `tactical.toml` position parsing MUST accept only single `GridCell` values within `1..=(columns, rows)` (plus `"on_ball"` on `own` keys) and reject ranges. FootballScript `region` literals validate `1 <= top_left <= bottom_right <= (columns, rows)`; Lua `Decision` parsing validates `>= 1` syntax.

#### Scenario: Rejecting malformed, inverted, or out-of-bounds TOML grid notation
- **WHEN** `tactical.toml` position parsing receives empty/malformed labels (`""`, `"0"`, `"A0"`, `"1A"`), a multi-cell range (`"A1:B2"`, `"M1:N1"`, `"A1:A1"`), or coordinates exceeding `GridDimensions`
- **THEN** `tactical.toml` position parsing returns a descriptive error
- **AND** `Region` parsing for FootballScript `region` literals still accepts valid rectangular ranges (`"A1:B2"`) while rejecting inverted (`"C3:A1"`) or out-of-bounds ranges, and Lua `run` region decision parsing rejects malformed or zero-indexed cell strings while deferring range/bound checks until metric resolution
