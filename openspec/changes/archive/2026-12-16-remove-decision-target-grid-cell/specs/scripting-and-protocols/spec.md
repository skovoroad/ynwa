## MODIFIED Requirements

### Requirement: `LuaDecision` Return Schema and Validation

Lua `make_decision()` SHALL return a table deserializable into `LuaDecision` (`action` in `"stop" | "run" | "kick"`) with optional top-level string `reason`, then parsed into domain `Decision` (still in team orientation). A `"kick"` decision MUST carry a finite positive `speed` (m/s). Invalid actions, missing targets, invalid `speed`, unknown `target_type` (including `"ball"` and `"cell"`), non-finite coordinates, or malformed grid notations MUST return an error.

#### Scenario: Valid Lua decision variants
- **WHEN** `make_decision()` returns a decision table
- **THEN** `{action="stop", reason?}` -> `Decision::Stop`; `{action="run", target_type="point", target={x, z, y?=0}, reason?}` -> `Run(Point)`; `{action="run", target_type="region", target={from="A1", to="C3"}, reason?}` -> `Run(Region)`; and `{action="kick", target={x, z, y?=0}, speed=<m/s>, reason?}` -> `Decision::Kick { target, speed }`

#### Scenario: Missing or invalid kick `speed` rejected
- **WHEN** `make_decision()` returns `{action="kick", target={x, z}}` without `speed`, or with a non-finite or non-positive `speed`
- **THEN** decision parsing returns an error

#### Scenario: Removed `"ball"` target_type rejected
- **WHEN** `make_decision()` returns `{action="run", target_type="ball"}` or `{action="run", target_type="cell", target="A1"}`
- **THEN** decision parsing returns an error indicating an unknown `target_type`

