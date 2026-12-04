# Tasks

## 1. Goal feedback selection and timing

- [x] 1.1 Add `ynwa-player/src/goal_feedback.rs` with `todo!()` stubs for `goal_team`, `flash_active`, `celebration_active`, and `crossed_goal`, plus `goal_feedback_tests.rs` covering the `Goal Feedback Selection` scenarios (`Goal(Team::A)` -> `A`, `Goal(Team::B)` -> `B`, non-goal/empty -> `None`, `2.5 s` window boundary); verify the new tests are red (stubs panic), then implement `goal_team` and verify `cargo test -p ynwa-player goal_feedback` is green.

- [x] 1.2 Extend `goal_feedback_tests.rs` with the `Goal Feedback Appearance` and `Goal Celebration Pause` scenarios (pale-red on `[0.0, 0.25)`, `[0.5, 0.75)`, `[1.0, 1.25)`, `[1.5, 1.75)`, `[2.0, 2.25)`; normal on `[0.25, 0.5)`, `[0.75, 1.0)`, `[1.25, 1.5)`, `[1.75, 2.0)`, `[2.25, 2.5)`; expiry at `>= 2.5`; celebration active boundary at `2.5`); verify red, then implement `flash_active` and `celebration_active` and verify `cargo test -p ynwa-player goal_feedback` is green.

- [x] 1.3 Extend `goal_feedback_tests.rs` with the replay crossing scenarios (forward `(from, to]` crossing a goal returns it, `from == to` and backward return `None`, multiple goals return the earliest); verify red, then implement `crossed_goal` and verify `cargo test -p ynwa-player goal_feedback` is green.

## 2. Goal net tint rendering

- [x] 2.1 Add a pure `goal_net_color(selected, goal_team, flash_on) -> Color` helper with failing tests in `renderer_tests.rs` (pale-red only when the drawn goal matches the selection and the blink is on; normal otherwise); verify red, then thread the selected net through `render_field` into `draw_goal_nets` and verify `cargo test -p ynwa-player` is green.

## 3. Live loop celebration (Play and Record)

- [x] 3.1 Make `advance` stop stepping immediately when a newly journaled `Goal` entry appears during the step loop (return the scored-into team), and add the `GoalCelebration` state to `run_play` that suspends stepping for `2.5 s` wall-clock and renders the flash; verify `cargo build -p ynwa-player` succeeds and a manual play run shows a `2.5 s` freeze with five pale-red blinks on the scored-into net.

- [x] 3.2 Add the same `GoalCelebration` state to `run_record`, keeping the `elapsed_time >= duration` -> `finish_journal` finalization working after the celebration; verify `cargo build -p ynwa-player` succeeds and a manual record run shows the freeze and still writes a valid recording.

## 4. Replay loop celebration

- [x] 4.1 Add the `GoalCelebration` state to `run_replay`, triggering on `crossed_goal` when normal forward playback crosses a goal timestamp (freeze `2.5 s`, flash, resume); verify `cargo build -p ynwa-player` succeeds and a manual replay shows the freeze and flash at each forward-crossed goal.

- [x] 4.2 Make a forward seek halt at a crossed goal (trigger the celebration and drop the remaining seek distance) and make a backward seek skip the celebration entirely; verify `cargo build -p ynwa-player` succeeds and a manual replay confirms forward seek freezes at the goal while backward seek does not flash.

## 5. Integration checks

- [x] 5.1 Run `cargo fmt`, `cargo clippy --workspace` (no warnings), and `cargo test --workspace`; verify formatting, linting, and the full test suite pass.
