# Design

## Context

`MatchScreen.svelte` renders 2D pixel-art players via `renderer2d.ts` and `sprites.ts`. Currently, `sprites.ts` only renders running sprites (`left`, `right`, `front`, `back` + `stride`), `MatchScreen` advances straight past goal `StatsSnapshot` events, and reaching `duration_ms` freezes the last running frame. Meanwhile, `ReplaySampler` (`ynwa-recording`) captures `StatsSnapshot` on the exact step `team_stats` changes, but only captures a `ReplayFrame` on the 20 Hz grid — so a goal scored between 20 Hz ticks has no frame at the goal's `timestamp_ms`, causing linear interpolation to place the ball midway between the goal net and the kickoff center spot.

## Goals / Non-Goals

**Goals:**
- Guarantee a `ReplayFrame` is captured on every `StatsSnapshot` change in `ReplaySampler` while staying 100% sport-agnostic.
- Provide a clean, extensible animation architecture (`reactions.ts` -> `renderer2d.ts` -> `sprites.ts`) so richer multi-frame choreography can be added later without changing `MatchScreen.svelte`.
- Briefly pause playback (~1.2 s) on each goal to animate scoring (`celebrate`) and conceding (`disappointed`) teams, then resume automatically.
- Show full-time outcomes on the canvas: calm front-facing stance (`stand_front`) on a draw, and a short (~1.0 s) win/loss animation (`celebrate` vs `collapse`) when there is a winner.

**Non-Goals:**
- Adding a new `Goal` event variant to `ynwa-replay-format` (kept sport-agnostic; a future match-event feed change can swap out `goalEvents()` cleanly).
- Adding a `ГОЛ!` badge or overlay in the toolbar (dedicated match-event indication is deferred to a separate change).
- Changing match auto-start, `2x` setup speed, or default duration (handled in the separate `match-playback-timing` change).

## Decisions

### 1. Sport-agnostic frame alignment on `StatsSnapshot` in `ReplaySampler`
In `ynwa-recording/src/replay_sampler.rs`:
- In `sample(&mut self, game: &Game)`: when `current_stats != self.last_team_stats`, emit `StatsSnapshot` and capture a `ReplayFrame` at `timestamp_ms` if `game.state().step_count != self.last_captured_step` (updating `self.last_captured_step`), without disturbing `self.next_sample_index` so the 20 Hz cadence stays drift-free.
- In `finish`: existing logic already guarantees a final frame when `step_count != last_captured_step`.
- **Rationale:** On the goal tick `T`, the ball is still inside the goal net (kickoff teleport happens on tick `T + 1`). Capturing the frame on tick `T` ensures `sampleReplayAt(replay, goal.timestamp_ms)` lands on an exact frame with the ball in the net rather than interpolating toward the center spot.

### 2. Extensible reaction layer (`ynwa-app/src/match/reactions.ts`)
Introduce a pure TypeScript module with zero Svelte/DOM dependencies:
- `GOAL_REACTION_DURATION_MS = 1200`, `FULLTIME_REACTION_DURATION_MS = 1000`.
- `export type PlayerPose = 'run' | 'stand_front' | 'celebrate' | 'disappointed' | 'collapse';`
- `export interface GoalMoment { timestamp_ms: number; scoringTeam: 0 | 1; }`
- `export type ReactionScene = { kind: 'goal'; scoringTeam: 0 | 1; elapsedMs: number; durationMs: number; } | { kind: 'fulltime'; winnerTeam: 0 | 1 | null; elapsedMs: number; durationMs: number; };`
- `export interface PlayerReaction { pose: PlayerPose; progress: number; }`
- `goalEvents(replay: MatchReplay): GoalMoment[]` — scans `StatsSnapshot` events (cached per `MatchReplay` via `WeakMap`) and emits a `GoalMoment` whenever `score[0]` or `score[1]` strictly increases over the previous snapshot. (Handles future `ReplayEvent` variants safely by filtering `event.kind === 'stats_snapshot'`.)
- `nextGoalBetween(replay, fromMs, toMs, lastTriggeredGoalMs): GoalMoment | null` — finds the earliest goal with `timestamp_ms > lastTriggeredGoalMs` and `fromMs < timestamp_ms <= toMs` (and `timestamp_ms < duration_ms`, so a goal on the exact final frame flows straight into `fulltime`).
- `resolvePlayerReaction(scene: ReactionScene | null, teamIndex: number): PlayerReaction | null`:
  - `null` -> `null` (normal running sprite).
  - `goal`: `teamIndex === scene.scoringTeam` -> `{ pose: 'celebrate', progress }`; otherwise -> `{ pose: 'disappointed', progress }`.
  - `fulltime`:
    - `scene.winnerTeam === null` -> `{ pose: 'stand_front', progress: 1 }`;
    - `teamIndex === scene.winnerTeam` -> `{ pose: 'celebrate', progress }`;
    - otherwise -> `{ pose: 'collapse', progress }`.

**Extensibility:** Future animations only add new poses or sub-phase choreography inside `sprites.ts` (driven by `progress: 0..1`) or new `ReactionScene` variants in `reactions.ts`, without changing `MatchScreen.svelte` or `renderer2d.ts` wiring.

### 3. Pose rendering in `sprites.ts` and `renderer2d.ts`
- Extend `drawRunnerSprite` (or add `drawPlayerPose` called by `renderer2d.ts`) to dispatch on `PlayerPose`:
  - `'run'`: existing `drawSideRunner` / `drawVerticalRunner`.
  - `'stand_front'`: front-facing calm standing stance (feet even, arms down at sides, facing camera).
  - `'celebrate'`: `progress < 0.25` turns to front stance; `progress >= 0.25` raises both arms overhead (with a brief subtle hop around `0.35..0.65`, then holding arms raised).
  - `'disappointed'`: `progress < 0.25` turns to front stance; `progress >= 0.25` lowers head/shoulders with arms hanging down.
  - `'collapse'`: `progress < 0.35` crouching/kneeling intermediate frame; `progress >= 0.35` lying exhausted on the pitch (horizontal pixel-art body + ground shadow).
- Pass optional `reaction: ReactionScene | null` in `RenderSceneOptions` (`renderer2d.ts`):
  - When `reaction !== null`, pass `resolvePlayerReaction(reaction, player.team_index)` to the sprite renderer and render the ball stationary (`spinPhase` frozen, or `timeSeconds = 0` / frozen at event timestamp) at its frozen position (next to owner if `ball_owner !== null`, else at `frame.ball`).

### 4. Reaction lifecycle in `MatchScreen.svelte`
Add state:
- `reaction = $state<ReactionScene | null>(null)`
- `lastTriggeredGoalMs = -1` (reset to `-1` on `loadSimulation` and replay restart).

In `stepPlayback(now)`:
- **Active `goal` reaction:** if `reaction?.kind === 'goal'`:
  - Advance `reaction = { ...reaction, elapsedMs: Math.min(reaction.durationMs, reaction.elapsedMs + delta) }`.
  - Keep `playTimeMs` frozen.
  - If `reaction.elapsedMs >= reaction.durationMs`, clear `reaction = null` and continue normal playback on the next RAF tick.
- **Active `fulltime` reaction:** if `playbackState === 'finished'` and `reaction?.kind === 'fulltime'` and `reaction.winnerTeam !== null`:
  - Advance `reaction.elapsedMs` up to `reaction.durationMs`; stop RAF once `reaction.elapsedMs >= reaction.durationMs` (keeping `reaction` set at `elapsedMs = durationMs` so the final pose remains rendered).
- **Normal `playing` step:**
  - Compute `candidateTime = Math.min(duration, playTimeMs + delta)` (compatible with whatever step helper is in place).
  - Check `const goal = nextGoalBetween(replay, playTimeMs, candidateTime, lastTriggeredGoalMs)`.
  - If `goal`: set `playTimeMs = goal.timestamp_ms`, `frame = sampleReplayAt(replay, goal.timestamp_ms)`, `lastTriggeredGoalMs = goal.timestamp_ms`, `reaction = { kind: 'goal', scoringTeam: goal.scoringTeam, elapsedMs: 0, durationMs: GOAL_REACTION_DURATION_MS }`, and schedule next RAF.
  - Else advance `playTimeMs = candidateTime`, `frame = sampleReplayAt(replay, candidateTime)`.
  - If `candidateTime >= duration`: set `playbackState = 'finished'`, compute final `winnerTeam` from `scoreAt(replay, duration)`:
    - Draw (`winnerTeam === null`): set `reaction = { kind: 'fulltime', winnerTeam: null, elapsedMs: 0, durationMs: 0 }` and stop RAF (single redraw in `stand_front`).
    - Winner (`winnerTeam !== null`): set `reaction = { kind: 'fulltime', winnerTeam, elapsedMs: 0, durationMs: FULLTIME_REACTION_DURATION_MS }` and continue RAF until `elapsedMs >= durationMs`.
- **Pause/Resume during goal reaction:** `handlePrimary()` stops/restarts RAF without clearing `reaction`, so pausing mid-celebration freezes the exact frame and resuming finishes the remaining `durationMs - elapsedMs`.
- **Replay (`↺ Повтор` / `Space` at `finished`):** resets `reaction = null`, `lastTriggeredGoalMs = -1`, `playTimeMs = 0`, and starts playback cleanly.

## Risks / Trade-offs

- **Extra frames on `StatsSnapshot`:** Adding one frame per stats change adds at most a handful of frames per match (~1–10 frames out of thousands), negligible size impact, while eliminating mid-field ball interpolation on goals.
- **Multiple goals in one huge delta (e.g., backgrounded tab):** `nextGoalBetween` picks the earliest untriggered goal and clamps `playTimeMs` to it, so even after a tab-switch jump, each goal triggers in order rather than being skipped.

## Test strategy

Every new module, branch, and edge case is covered by tests tracing to spec requirements:

1. **`ynwa-recording/src/replay_sampler_tests.rs`** (traces to `Single-Pass Streaming MatchReplay Projection` / `Full team_stats snapshots are emitted at start and on every change`):
   - When `team_stats` changes on a non-20 Hz step (e.g. step 1 or 2), `frames` contains a frame at that exact `timestamp_ms` with the exact ball/player state on that step, and subsequent 20 Hz frames continue on schedule without drift.
   - When `team_stats` changes on a regular 20 Hz sample step (e.g. step 3), only one frame is recorded for that step (no duplicate frame at the same `timestamp_ms`).
2. **`ynwa-app/src/match/reactions.test.ts`** (traces to `Canvas renders goal and full-time reaction poses...` and `Goal pauses playback briefly...`):
   - Parameterized `goalEvents` tests: 0 goals, home goal, away goal, multiple alternating goals, non-score stat updates ignored, non-`stats_snapshot` events ignored safely.
   - Parameterized `nextGoalBetween` tests: before goal, crossing goal, exact boundary `toMs === goal.timestamp_ms`, already-triggered goal skipped (`lastTriggeredGoalMs`), multiple goals in one delta returns earliest, goal at `duration_ms` ignored in favor of `fulltime`.
   - Parameterized `resolvePlayerReaction` tests: `null` scene, `goal` (scoring vs conceding team), `fulltime` (draw -> `stand_front` for both teams, home win -> `celebrate`/`collapse`, away win -> `collapse`/`celebrate`), progress clamping `[0, 1]`.
3. **`ynwa-app/src/match/renderer2d.test.ts` (and/or `sprites.test.ts`)** (traces to `Canvas renders goal and full-time reaction poses...`):
   - Rendering with `reaction = null` preserves running sprite behavior.
   - Rendering with `goal` (`progress = 0` and `progress = 1`), `fulltime` draw (`stand_front`), and `fulltime` win/loss (`progress = 0.2` intermediate and `progress = 1` final `celebrate` / `collapse`) draws distinct geometry without throwing and keeps the ball stationary.
4. **`ynwa-app/src/components/MatchScreen.test.ts`** (traces to `Goal pauses playback briefly...` and `Full-time renders draw stance or short win-loss reaction...`):
   - Crossing a goal clamps `playTimeMs` to `goal.timestamp_ms`, updates the scoreboard, adds no extra goal badge in the toolbar, holds `playTimeMs` fixed across RAF ticks during `GOAL_REACTION_DURATION_MS`, and resumes advancing `playTimeMs` automatically afterward without re-triggering the same goal.
   - Pausing and resuming via button / `Space` mid-goal-reaction freezes `reaction.elapsedMs` and completes the remaining reaction upon resume.
   - Full-time draw transitions to `finished`, triggers one draw in `stand_front`, and does not schedule further RAF frames.
   - Full-time win/loss transitions to `finished`, runs RAF for `FULLTIME_REACTION_DURATION_MS`, stops RAF once complete, and allows immediate restart via "↺ Повтор" or `Space` both during and after the animation (resetting `reaction` and `lastTriggeredGoalMs` so goals trigger again on replay).
5. **Frontend E2E tests (`ynwa-app/tests/e2e/`)**:
   - Verify full-time completion and replay restart flow remain responsive and deterministic under the new reaction lifecycle using `data-testid` selectors and i18n dictionary references.

