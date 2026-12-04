# Design

## Context

`ScriptedDecisionMaker::zones_to_json_for_team` in `ynwa-core/src/systems/decision/scripted_decision_maker.rs` builds each player's `GAME_DATA.zones`. For `Team::B` viewers it 180°-reflects centers, rectangles, and points correctly, but the `Arc` branch maps angles with `180.0 - end_angle` / `180.0 - start_angle` — an X-only mirror instead of a 180° rotation. See proposal.md - Why for motivation.

A 180° rotation of a direction angle maps `a` to `a + 180°`. See proposal.md - What Changes and the delta specs for the required behavior.

## Goals / Non-Goals

**Goals:**
- Fix the `Team::B` arc-angle formula in the single `Arc` branch.
- Normalize `start_angle` into `[-180, 180)` while preserving the arc span and `start_angle < end_angle`.
- Add unit coverage for arc serialization for both teams (none exists today).

**Non-Goals:**
- No changes to `Team::A` serialization, the canonical `Field`, rendering, or non-arc zone types.
- No changes to `ynwa-decisions`, the Lua preambles, or `ynwa-script-tests`.
- No changes to the record/replay format (`GAME_DATA` is not recorded).

## Decisions

### Decision 1: Rotate, then normalize, in the `Arc` branch only
Replace `start_angle = 180.0 - end_angle`, `end_angle = 180.0 - start_angle` with a 180° rotation: compute `start' = start + 180.0` and `end' = end + 180.0`, then normalize `start'` into `[-180, 180)` by subtracting `360.0` while `start' >= 180.0`, and set `end' = start' + (end - start)` so the span is preserved exactly.

Rationale: preserves both the ordering invariant `start_angle < end_angle` and the span; the change stays local to one branch. Alternative considered: a shared `normalize_deg` helper — rejected (single call site, YAGNI). Alternative considered: normalizing both angles independently into `[-180, 180)` — rejected because it can break `start_angle < end_angle` when the span crosses the wrap.

### Decision 2: Tests live in the existing inline `mod tests`
Add the new tests to the existing inline `mod tests` of `scripted_decision_maker.rs`.

Rationale: `zones_to_json_for_team` is a private method and the file already hosts `ScriptedDecisionMaker` unit tests with direct access to it. A separate file under `ynwa-core/src/tests/` (as the proposal's Impact section originally said) would require widening visibility or testing indirectly. This keeps the change minimal. (The proposal's Impact wording is corrected accordingly.)

Alternative considered: extract the angle rotation into a standalone testable function — rejected, the logic is two lines tightly coupled to the branch.

### Decision 3: Build test arcs with `FieldBuilder`
Build test fields with `ynwa-core`'s `FieldBuilder` / `Zone` / `ZoneGeometry::Arc` (the same approach as `serde_tests.rs`) and assert the serialized JSON angles directly, rather than running a full Lua engine.

Rationale: deterministic, fast, and asserts the exact JSON contract without the Lua VM.

## Risks / Trade-offs

- [Floating-point drift in the span computation] → Mitigation: compute the span once as `end - start` and add it to the normalized start; tests derive arc angles with `atan2` (as in `serde_tests.rs`) and assert span preservation without extra tolerance beyond the serialized values.
- [Breaking the Lua contract for `Team::B` arc angles] → Mitigation: no current script or preamble reads arc angles (proposal.md - Impact); the fix intentionally replaces the buggy, unused values.

## Test strategy

- `Team::B` arc serialization applies the 180° rotation and normalization → traces to `coordinate-system` scenario "Arc angle reflection in Team B static data" and `scripting-and-protocols` scenario "Zone JSON representations in `GAME_DATA.zones`".
- `Team::A` arc serialization is unchanged (pass-through) → traces to the proposal's "Team A ... unchanged" scope and guards the non-`Team::B` branch.
- Arc direction opens toward the field center (`penalty_arc_b`, `corner_arc_bottom_a`) → traces to `coordinate-system` scenario "Team B arc angles open toward the field center".
- Normalization edge case: `start_deg + 180.0` crossing the `[-180, 180)` wrap and span preservation → traces to the `coordinate-system` requirement's `start_angle < end_angle` ordering invariant.
