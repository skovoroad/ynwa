# Tasks

## 1. Failing arc-serialization tests

- [x] 1.1 Add a test `test_zones_to_json_arc_team_b_rotates_and_normalizes` to the existing `mod tests` in `ynwa-core/src/systems/decision/scripted_decision_maker.rs` that builds a `Field` containing a penalty arc (`FieldBuilder` + `ZoneGeometry::Arc`), calls `ScriptedDecisionMaker::zones_to_json_for_team` for `Team::A` and `Team::B`, and asserts `Team::B` `start_angle`/`end_angle` are the 180°-rotated, normalized values with the span preserved. Verify `cargo test -p ynwa-core zones_to_json` fails on the `Team::B` assertions.
- [x] 1.2 Add a test `test_zones_to_json_arc_wrap_and_team_a_passthrough` asserting (a) `Team::A` angles are passed through unchanged and (b) a `Team::B` arc whose `start_deg + 180.0` crosses the `[-180, 180)` wrap (e.g. `start_deg = 90.0`, `end_deg = 180.0`) normalizes `start_angle` into `[-180, 180)` and preserves the span. Verify `cargo test -p ynwa-core zones_to_json` fails against the current formula.

## 2. Fix the arc-angle rotation

- [x] 2.1 In `ynwa-core/src/systems/decision/scripted_decision_maker.rs`, replace the `Arc` branch's `180.0 - end_angle` / `180.0 - start_angle` with a 180° rotation normalized so `start_angle` falls in `[-180, 180)` and the span is preserved. Verify `cargo test -p ynwa-core zones_to_json` passes.
- [x] 2.2 Run `cargo clippy --all-targets` and `cargo fmt --check` from the workspace root and verify no warnings and no formatting diffs.
