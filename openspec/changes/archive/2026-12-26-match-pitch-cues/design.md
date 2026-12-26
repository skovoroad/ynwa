# Design

## Context

During match playback in `ynwa-app`, users can see player/ball movement, score updates, and goal/full-time reactions, but cannot tell where a player intended to run/pass/shoot or when a ball-possession contest happened and who won or lost. A single cue layer proved too noisy: frequent `Run` decisions overlap with rarer ball actions and repeated identical targets keep arrows alive.

Two architectural constraints shape this design:
1. `ynwa-replay-format` (`MatchReplay`) must stay strictly sport-agnostic and presentation/kinematics-oriented—no AI `Decision` enums, script `reason` strings, or football-specific concepts (`Pass`, `Shoot`).
2. `ynwa-app-service` will eventually fetch `MatchReplay` (or chunks) over HTTP from a remote simulation server and perform zero local simulation. All projection from engine journal events must therefore happen on the simulator side (`ynwa-recording::ReplaySampler`), keeping `MatchReplay` compact and wire-ready.

## Goals / Non-Goals

**Goals:**
- Represent run/pass/shot intent and ball-possession contests in `ynwa-replay-format` using two minimal, sport-agnostic `ReplayEvent` variants: `TargetCue` (`Move | Launch`) and `PossessionContest` (`winner`).
- Project `JournalEvent::DecisionAssigned` and `JournalEvent::PossessionContest` inside `ynwa-recording::ReplaySampler` (excluding `Setup` stage and `Decision::Stop`), resolving `DecisionTarget::Region` and `Decision::Shoot` to Display-Orientation `(x_cm, z_cm)` so the frontend needs zero grid or rule math.
- Render all cue layers behind a single default-off toggle in the bottom `match-controls` bar:
  - **Run**: a quick-fading trail of team-colored dots in front of each player whose length is proportional to on-screen target distance (`D * 0.25`, bounded to `6..96 px`) and whose count follows bounded spacing (`~6.5 px`, `2..12` dots), with no separate target dot.
  - **Ball**: team-colored `Launch` arrows and a single contest ring around the winner in the winning team's kit color (no loser rings).
- Give per-player cues the player's team kit color so opposing teams' cues are distinguishable.
- Make run cues readable yet quiet: coalesce repeated `Move` cues with near-identical targets, keep the trail short and anchored at the player, and fade the dots from halfway through their `400 ms` lifetime.
- Keep zero impact on the `replay.bench.ts` benchmark when toggles are off.

**Non-Goals:**
- Text bubbles, `reason` strings, or match logs on the pitch.
- Dribbling animation for the ball owner.
- Cues during `Setup` stage.
- A third toggle for contest rings (rings belong to the ball layer).
- Changing `ynwa-core`, `ynwa-football`, or Tauri IPC command signatures.

## Decisions

### 1. Sport-agnostic `ReplayEvent` additions (`ynwa-replay-format`)

Add `TargetCueKind` (`Move`, `Launch`) and `ReplayEvent::TargetCue { timestamp_ms, player_index, cue_kind, target_x_cm, target_z_cm }` and `ReplayEvent::PossessionContest { timestamp_ms, winner }` using `#[serde(tag = "kind", rename_all = "snake_case")]`. The field is named `cue_kind` to avoid collision with the `kind` discriminator. No origin coordinates are stored; the frontend resolves origins from `MatchReplay.frames`.

### 2. Journal projection in `ynwa-recording::ReplaySampler` and `LocalSimulationService`

- `ReplaySampler::record_journal_entries(&mut self, game: &Game, entries: &[JournalEntry])` projects entries:
  - ignore `DecisionAssigned` when `game.state().stage` is `GameStage::Setup(_)`;
  - `Decision::Stop` -> skip;
  - `Decision::Run(target)` -> resolved point or `Region` center -> `TargetCue` with `TargetCueKind::Move`;
  - `Decision::Kick { target, .. }` -> `TargetCue` with `TargetCueKind::Launch`;
  - `Decision::Shoot` -> center of opponent `"goal"` rectangle zone (skip if absent or non-rectangle) -> `TargetCue` with `TargetCueKind::Launch`;
  - `JournalEvent::PossessionContest` -> `winner` only (contest losers are not part of the replay payload).
- `LocalSimulationService` attaches `ReplayJournalRecorder::sink()`, samples the game, then drains collected entries into `ReplaySampler`. The recorder filters out non-cue journal events at push time and reuses a drain buffer, avoiding per-step allocations; a stage transition event at timestamp `t` precedes cues from that step.

### 3. Pure TypeScript cue indexing (`ynwa-app/src/match/cues.ts`)

Create `ynwa-app/src/match/cues.ts` with its own `WeakMap<MatchReplay, CueEventIndex>` so `sampleReplayAt`/`advancePlayTime` stay untouched:
- Constants:
  - `MOVE_CUE_DURATION_MS = 400`
  - `LAUNCH_CUE_DURATION_MS = 650`
  - `CONTEST_RING_DURATION_MS = 500`
  - `MOVE_CUE_ALPHA = 0.55`
  - `LAUNCH_CUE_ALPHA = 0.78`
  - Move cues fade over the second half of their window (`progress > 0.5`); Launch cues fade over the final 25% (`progress > 0.75`)
  - `MOVE_TARGET_CHANGE_THRESHOLD_CM = 200`
  - `MOVE_CUE_REPEAT_GAP_MS = 1500`
- **Move coalescing during index build:** iterate sorted `target_cue` events; for `Move`, remember the last raw `(target, timestamp)` per `player_index`. Emit the cue only when the player has no previous `Move`, the new target is at least `200 cm` away (`Math.hypot(dx, dz) >= 200`), or more than `1500 ms` has passed since the previous raw `Move` cue for that player. Update the remembered raw target/timestamp on every raw `Move`, including suppressed ones. This keeps repeated decisions toward the same running target from restarting the arrow while still showing real target changes.
- `activeTargetCues(replay, frame, playTimeMs)`:
  - binary search coalesced `targetCues` over `[playTimeMs - 650, playTimeMs]`;
  - keep the latest active `Move` cue per `player_index` (replacement when a meaningful target change occurred within the previous cue's lifetime);
  - origin for `Move` is `frame.players[player_index]`; origin for `Launch` is precomputed once during index construction from `replay` at `cue.timestamp_ms` (no per-frame `sampleReplayAt` calls);
  - `progress = clamp(age / duration, 0, 1)`; `alpha = baseAlpha * fadeFactor`, with `Move` fading over the second half of the window and `Launch` over the final 25%; expose `kind`, `player_index`, `origin`, `target`, `progress`, `alpha`.
- `activeContestRings(replay, playTimeMs)`:
  - binary search `contestEvents` over `[playTimeMs - 500, playTimeMs]`;
  - emit one `'winner'` ring and one `'loser'` ring per loser with `progress = age / 500` and `alpha = 1 - progress`.

### 4. Canvas rendering (`renderer2d.ts`) and UI toggles (`MatchScreen.svelte`)

- `RenderSceneOptions` gets `showCues?: boolean` (default `false`).
- **Team colors:** resolve per-player cue color from `replay.header.players[player_index]` via `playerKitColor(team_index, number)`, so home and away cues (including goalkeepers) match their shirt colors.
- **Cue computation:** when `showCues` is true, call `activeTargetCues(replay, frame, playTimeMs)` once per frame and reuse the result for run and launch drawing.
- **Run layer** (when `showCues`):
  - For on-screen target distance `D`, compute proportional full trail length `fullTrailLength = clamp(D * RUN_TRAIL_DISTANCE_FRACTION, MIN_CUE_ARROW_LENGTH_PX, RUN_TRAIL_MAX_LENGTH_PX)` with `RUN_TRAIL_DISTANCE_FRACTION = 0.25` and `RUN_TRAIL_MAX_LENGTH_PX = 96`; skip the cue when `D < 6 px` or `cue.alpha <= 0`.
  - Current trail length shrinks with progress but keeps a visible floor: `trailLength = max(MIN_CUE_ARROW_LENGTH_PX, fullTrailLength * (1 - progress))`.
  - Compute dot count from the current trail length with bounded spacing: `dotCount = clamp(round(trailLength / RUN_TRAIL_SPACING_PX), RUN_TRAIL_MIN_DOTS, RUN_TRAIL_MAX_DOTS)` with `RUN_TRAIL_SPACING_PX = 6.5`, `RUN_TRAIL_MIN_DOTS = 2`, `RUN_TRAIL_MAX_DOTS = 12`. Farther targets show longer trails with more dots while spacing stays readable, and the count drops as the trail shrinks.
  - Place dots at fractions `(index + 1) / dotCount` of `trailLength` from the current player position toward the target; radius is `clamp((trailLength / dotCount) * 0.28, 0.8, 2.2)` with a slight taper along the trail (`baseRadius * (1 - 0.3 * index / (dotCount - 1))`).
  - Draw all trail dots in the player's team kit color in one path with one `fill` at `globalAlpha = cue.alpha`, then reset `globalAlpha = 1`. Draw no separate target dot; no dashed lines or `setLineDash`.
- **Ball layer** (when `showCues`):
  - Draw `Launch` arrows under players in the player's team kit color (`strokeStyle` = kit hex color, `globalAlpha = cue.alpha`, `lineWidth = 2`) with tip at target and `tail = lerp(origin, target, progress)`; draw a chevron head when screen length is at least `6 px`, then reset `globalAlpha = 1`.
  - Draw one contest ring after players around the winner (`lineWidth = 2`) in the winner's team kit color via `cueKitColor(replay, winner)` with `globalAlpha = ring.alpha`; no other contest participants receive rings. Ring radius expands from `CONTEST_RING_MIN_RADIUS_PX = 9` to `CONTEST_RING_MAX_RADIUS_PX = 24` CSS pixels linearly with `ring.progress`—1.5x the terminal player's `6..16 px` contest ping ring (`ynwa-player::contest_feedback`) so it stays clearly visible around the player sprite.
- **UI** in `MatchScreen.svelte`:
  - `let showCues = $state(false);`, passed into `renderMatch` and tracked by the draw `$effect` so toggling redraws immediately even while paused.
  - Render one compact styled checkbox in the bottom `match-controls` footer: `match-cues-toggle` (label `messages.match.cuesToggle` = `Решения`), localized in `src/i18n/ru.ts`.

### 5. Abstraction boundary verification

- `ynwa-replay-format` has zero engine dependencies and contains only sport-agnostic presentation primitives.
- `ynwa-recording` owns engine-to-presentation projection.
- `ynwa-recording` owns `ReplayJournalRecorder` (filtering + buffer reuse); `ynwa-app-service` only wires it into `LocalSimulationService`.
- `ynwa-app/src/match/cues.ts` is pure TypeScript with zero DOM/Canvas dependencies; run-cue coalescing stays there so future remote replay servers need no changes.

## Risks / Trade-offs

- **Coalescing threshold:** `200 cm` may suppress small chase-target adjustments; the target dot still shows only meaningful changes. `1500 ms` gap re-enables cues after a stop/restart even toward the same spot.
- **Short run arrows lose exact distance:** the target dot preserves exact target location while the capped arrow keeps direction readable without crossing the pitch.
- **`replay.ts` event filtering:** `replayEventIndex` must match `event.kind === 'stage_change'` explicitly and ignore `target_cue`/`possession_contest`; covered by a regression test.
- **Test doubles:** mock canvas contexts in frontend tests must expose `setLineDash` and `globalAlpha` for dashed run arrows and fading rings.

## Test strategy

1. **`ynwa-replay-format` unit tests (`lib_tests.rs`):** JSON round-trip/wire tags for `TargetCue` (Move/Launch, negative cm), `PossessionContest` (winner only).
2. **`ynwa-recording` / `ynwa-app-service` tests:** parameterized `ReplaySampler` projection tests (`Run` Point/Region, `Kick`, `Shoot` for both teams, `Stop`/`Setup` ignored, `PossessionContest` winner) and a `LocalSimulationService` integration test asserting non-Setup `TargetCue`s and zero Setup `TargetCue`s.
3. **Frontend pure-TS tests (`cues.test.ts`, `replay.test.ts`):**
   - `Move` cue origin/target/progress/alpha across `0, 0.5, 0.9, 1` with fading from halfway through the `400 ms` window;
   - coalescing of repeated `Move` targets below `200 cm` and within `1500 ms`, re-emission after a meaningful target change or long gap, latest per-player replacement;
   - `Launch` event-time origin and `650 ms` window; `PossessionContest` winner/loser rings over `500 ms`;
   - `replay.test.ts` regression that `stageAt`/`scoreAt`/`advancePlayTime` ignore new event variants.
4. **Renderer tests (`renderer2d.test.ts`):**
   - no cues with both flags off/default;
   - `showCues` on: team-colored trail dots with proportional length `clamp(D * 0.25, 6, 96) px`, count `2..12` derived from bounded `6.5 px` spacing, shrinking/fading with progress, no target dot; sub-threshold skipped; team-colored `Launch` arrow toward target and a single winner-colored contest ring expanding from `9 px` to `24 px` (no loser rings).
   - parameterized on-screen target distances verify proportional trail length growth, a `96 px` saturation ceiling, monotonic dot count growth (more dots for farther targets), and bounded spacing/radius.
   - `showCues` off/default: no cue arcs or strokes drawn.
5. **Component tests (`MatchScreen.test.ts`):** single unchecked toggle `match-cues-toggle` with localized label in `match-controls`; toggling while playing or paused redraws immediately with updated `showCues` without re-calling `runMatch` or changing `playTimeMs`.
6. **Playwright E2E (`e2e/match-playback.spec.ts`) and benchmark:** single toggle present unchecked, toggles cleanly while playing/paused without extra `run_match` calls; playback benchmark before/after shows no degradation.
