# Tasks

## 1. Contest Feedback Selection

- [x] 1.1 Add `ynwa-player/src/contest_feedback.rs` declaring `FEEDBACK_WINDOW`, `ContestPing { player_index, age }`, and `contest_pings(entries: &[JournalEntry], elapsed: f32) -> Vec<ContestPing>` as a `todo!()` stub, declare the module in `main.rs`, and verify `cargo build -p ynwa-player` succeeds while `cargo test -p ynwa-player contest_pings` fails on the stub.
- [x] 1.2 Add `ynwa-player/src/contest_feedback_tests.rs` (wired with `#[cfg(test)] #[path = ...]`) with parameterized cases for the three contest outcomes (tackle, kept, free-ball) asserting that exactly the winner index is returned, and verify those cases fail.
- [x] 1.3 Implement the backward journal window scan in `contest_pings` and verify the selection tests from 1.2 pass.
- [x] 1.4 Add boundary and noise tests to `contest_feedback_tests.rs`: `age = 0` included, `age` just below `FEEDBACK_WINDOW` included, `age >= FEEDBACK_WINDOW` excluded, entry with `timestamp > elapsed` excluded, and `PossessionChange` / `KickOutcome` / `DecisionAssigned` / `External` entries inside the window yield no pings; verify all pass.

## 2. Ring Geometry

- [x] 2.1 Add failing parameterized tests for `ping_radius(age)` and `ping_alpha(age)`: `0 s -> 6.0 px / 1.0`, `0.25 s -> 11.0 px / 0.5`, `0.5 s -> 16.0 px / 0.0`, plus monotonicity over the window, and verify they fail against stubs.
- [x] 2.2 Implement both functions as linear interpolation over `FEEDBACK_WINDOW` and verify the tests from 2.1 pass.

## 3. Rendering Integration

- [x] 3.1 Thread `&[ContestPing]` from `main.rs::render_scene` into `render_field` and `draw_players` (pings computed per frame from the rendered journal slice plus `world.game().state().elapsed_time`), and verify `cargo test -p ynwa-player` still passes with rendering behavior unchanged.
- [x] 3.2 Split `draw_players` into a ping pass (pale-gray `draw_circle_lines`, `2.0` thickness, radius and alpha from 2.2, skipping `player_index` values absent from `player_states`) followed by the existing sprite pass, and verify the ring appears under the number and the carried ball by replaying a recorded match with `./tools/replay.sh <recording.jsonl>`.
- [x] 3.3 Verify mode consistency by replaying one recording, pausing on a contest, and stepping backward and forward over it: the ring is identical for the same `elapsed_time`, doubled playback speed does not change its position or appearance, and the ring is gone beyond `0.5 s` of match time.

## 4. Integration Checks

- [x] 4.1 Run `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo fmt --all -- --check`; verify all three pass with no warnings.

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
- Verify the archived result.
