# Design

## Context

See `proposal.md` for motivation. Relevant current state:

- `ynwa-player` steps the world in `main.rs::advance`, which runs `while simulation.should_step() { world.step(...) }` and may perform several steps per frame at high speed or after frame drops.
- On a goal, `ynwa-football`'s `FootballGameManager` records `JournalEvent::External { kind: "football_event", data: Goal(team) }` during the goal's step, then sets `GameStage::Setup("kick off")`. The ball is not yet moved to the center within that same step; the center placement happens at the start of the **next** step's `Setup` handling.
- `ynwa-player` already decodes that exact event for the events panel (`ui.rs::event_text` uses `serde_json::from_value::<FootballEvent>`), so goal information is already available to the client via the journal.
- Replay differs structurally: the replay world re-simulates physics only, events come from the pre-known `record.journal`, and `ynwa-football::decode_football_events` already extracts `(timestamp, FootballEvent)` pairs. A goal is not "recorded" during replay, it is crossed by the advancing replay position.
- Existing timed visuals (`contest_pings`) are driven by `elapsed_time`. That approach cannot be reused here: the celebration freezes the match clock, so a flash keyed on `elapsed_time` would freeze too.

## Goals / Non-Goals

**Goals:**

- Freeze the match for a fixed wall-clock interval after a goal in all three modes, showing the ball in the net.
- Flash the scored-into net pale-red five times during that interval.
- In `Replay`, trigger the celebration only when moving forward across a goal; a backward seek triggers nothing.
- Keep every change inside `ynwa-player`; leave `ynwa-core`, `ynwa-football`, the journal format, and replay determinism untouched.

**Non-Goals:**

- No simulation-level pause stage and no journal change: the celebration is not stored as steps.
- No new `GameStage`, no recording-format change.

## Decisions

### 1. Wall-clock celebration pause, not a simulation stage

The freeze is implemented by simply not calling `world.step()` for `2.5 s` of wall-clock time in the `Play`, `Record`, and `Replay` loops. A new `GameStage` (or a pause field in `GameState`) was rejected because it would change the deterministic simulation contract, the journal, and replay equivalence for a purely visual effect.

### 2. Blink phase is wall-clock driven

The flash age is `macroquad::get_time() - celebration_start`, never `elapsed_time`. This is required because the match clock (and the replay position) is frozen during the pause. The pure blink/selection logic takes the age as an explicit parameter so it stays testable without macroquad.

### 3. Live-mode goal detection stops the step loop at the goal step

In `Play` and `Record`, `advance` checks for a newly journaled goal after each individual `world.step` and stops stepping as soon as one appears. This freezes the frame that still shows the ball in the net, before the following `Setup` step moves it to the center. Checking once after the whole `while` loop was rejected because a multi-step frame would already have run the center-placement step.

### 4. Replay goal detection is position crossing, not journal arrival

In `Replay`, the celebration is triggered by the replay position crossing a goal timestamp in the forward direction. `decode_football_events(record.journal)` yields the goal timestamps; a pure helper decides whether a forward traversal `(from, to]` crossed one. This covers both normal playback and forward seek, and a backward traversal never crosses in the forward direction, so it never triggers.

### 5. Forward seek halts at the crossed goal

A forward seek that traverses a goal halts the seek at that goal (the remaining seek distance is dropped), freezes for `2.5 s`, flashes, then resumes normal playback. This keeps "freeze at the goal" true for every forward entry into a goal, not just for step-by-step playback. A backward seek skips celebration entirely.

### 6. New pure `goal_feedback` module

A new module mirrors `contest_feedback.rs` and exposes pure functions over journal entries, goal timestamps, and the wall-clock age:

- `goal_team(entries, age) -> Option<Team>`: finds the most recent `External { kind: "football_event" }` entry that decodes to `FootballEvent::Goal(team)` and is within the `2.5 s` celebration window, returning `team` (the conceding team = net owner).
- `flash_active(age) -> bool`: returns whether the net is in the pale-red phase for the given age (on `[0.0, 0.25)`, `[0.5, 0.75)`, `[1.0, 1.25)`, `[1.5, 1.75)`, `[2.0, 2.25)`).
- `celebration_active(age) -> bool`: `age < 2.5`.
- `crossed_goal(goal_timestamps: &[f32], from: f32, to: f32) -> Option<f32>`: returns the earliest goal timestamp in `(from, to]`, used by replay forward traversal.

The loop glue stays thin: each mode keeps a `GoalCelebration { team, wall_start }` value, skips stepping while `celebration_active(get_time() - wall_start)`, and clears it afterwards.

### 7. Renderer tints only the selected net

`render_field` / `draw_goal_nets` gain the selected net (or a computed net color) as a parameter. The scored-into net's lines are tinted pale-red during the "on" blink phase and drawn with the normal color otherwise; the opposing net is always normal. The tint is applied to the net lines, keeping the ball (drawn later) and the net grid visible. Exact pale-red RGB is a cosmetic detail chosen at implementation (`(1.0, ~0.55, ~0.55)`).

### 8. Celebration state is independent of the user pause

The celebration is a separate state in each mode's loop, not `SimulationControl.paused`. `Space` keeps toggling `paused` as before; while the celebration is active the loop skips stepping regardless, and after it ends the normal `paused`/speed rules apply. In `Record`, the existing finalization check (`elapsed_time >= duration` -> `finish_journal`) runs after the celebration and is otherwise unchanged.

## Test strategy

Tests live in `ynwa-player/src/goal_feedback_tests.rs` next to the new module, following the `contest_feedback_tests.rs` pattern (pure logic, no macroquad). Each test traces to a delta scenario:

- `goal_team` selection — traces to `Goal Feedback Selection`:
  - `Goal(Team::A)` returns `A`, `Goal(Team::B)` returns `B`.
  - non-goal entries and empty journal return `None`.
  - a goal older than `2.5 s` returns `None` (window boundary).
- blink phase — traces to `Goal Feedback Appearance`:
  - on-phase at ages `0.0`, `0.5`, `1.0`, `1.5`, `2.0`; off-phase at `0.25`, `0.75`, `1.25`, `1.75`, `2.25`.
  - age `>= 2.5` yields no flash.
- `celebration_active` — traces to `Goal Celebration Pause`:
  - `age < 2.5` suspends stepping, `age >= 2.5` resumes; boundary value asserted.
- `crossed_goal` — traces to the replay forward/backward seek scenarios:
  - forward traversal `(from, to]` crossing a goal returns it; `from == to` and backward (`to < from`) return `None`; multiple goals return the earliest crossed.

The step-loop glue (live early break, replay seek halt, render tint) is thin and is exercised by existing manual run paths; its behavior is defined by the scenarios in `player-client` and by the pure helpers above.

## Risks / Trade-offs

- [The frozen frame may miss the ball-in-net at very high speed] → Mitigated by checking for the goal after each `world.step` and breaking immediately, so the loop never runs the following center-placement step.
- [Blink keyed on `elapsed_time` would freeze during the pause] → Mitigated by design decision 2; the pure helpers take the wall-clock age explicitly and tests cover the on/off boundaries.
- [The ball has no net collision and keeps its velocity for one extra step] → Cosmetic only; the flash and the frozen frame still communicate the goal clearly. No mitigation required.
- [A forward seek drops its remaining distance when it hits a goal] → Accepted trade-off to keep "freeze at the goal" true; the user continues seeking normally after the celebration.
- [The `Record` file does not store the celebration] → Not a defect: the celebration is wall-clock and step-free, and `Replay` re-synthesizes it from the goal entries in the journal, so recordings still show the flash when played back.
