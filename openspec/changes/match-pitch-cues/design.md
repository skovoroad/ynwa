# Design

## Context

During match playback in `ynwa-app`, users can see player/ball movement, score updates, and goal/full-time reactions, but cannot tell where a player intended to run/pass/shoot or when a ball-possession contest happened and who won or lost.

Two architectural constraints shape this design:
1. `ynwa-replay-format` (`MatchReplay`) must stay strictly sport-agnostic and presentation/kinematics-oriented—no AI `Decision` enums, script `reason` strings, or football-specific concepts (`Pass`, `Shoot`).
2. `ynwa-app-service` will eventually fetch `MatchReplay` (or chunks) over HTTP from a remote simulation server and perform zero local simulation. All projection from engine journal events must therefore happen on the simulator side (`ynwa-recording::ReplaySampler`), keeping `MatchReplay` compact and wire-ready.

## Goals / Non-Goals

**Goals:**
- Represent run/pass/shot intent and ball-possession contests in `ynwa-replay-format` using two minimal, sport-agnostic `ReplayEvent` variants: `TargetCue` (`Move | Launch`) and `PossessionContest` (`winner`, `losers`).
- Project `JournalEvent::DecisionAssigned` and `JournalEvent::PossessionContest` inside `ynwa-recording::ReplaySampler` (excluding `Setup` stage and `Decision::Stop`), resolving `DecisionTarget::Region` and `Decision::Shoot` to Display-Orientation `(x_cm, z_cm)` so the frontend needs zero grid or rule math.
- Render geometric-only pitch cues on the 2D canvas:
  - Shrinking target arrows whose tail contracts toward the target point (`tail = lerp(origin, target, progress)`) over `500 ms` (`Move`) / `650 ms` (`Launch`), fading alpha cleanly near the end.
  - Expanding rings (`500 ms`) in bright green (`#4ade80`) around the contest winner and bright red (`#f87171`) around each loser.
- Expose a single toggle checkbox in the bottom `match-controls` bar, unchecked by default, toggling rendering immediately (including while paused) with zero overhead when disabled and zero degradation to `replay.bench.ts`.

**Non-Goals:**
- Text bubbles, `reason` strings, or match logs on the pitch (deferred to a separate match-log feature).
- Dribbling animation for the ball owner.
- Cues during `Setup` stage.
- Separate toggles for arrows vs rings (single toggle only).
- Changing `ynwa-core`, `ynwa-football`, or Tauri IPC command signatures.

## Decisions

### 1. Sport-agnostic `ReplayEvent` additions (`ynwa-replay-format`)

Add to `ynwa-replay-format/src/lib.rs`:
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TargetCueKind {
    Move,
    Launch,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ReplayEvent {
    StatsSnapshot {
        timestamp_ms: u32,
        team_stats: Vec<BTreeMap<String, f64>>,
    },
    StageChange {
        timestamp_ms: u32,
        stage: ReplayStage,
    },
    TargetCue {
        timestamp_ms: u32,
        player_index: u16,
        cue_kind: TargetCueKind,
        target_x_cm: i16,
        target_z_cm: i16,
    },
    PossessionContest {
        timestamp_ms: u32,
        winner: u16,
        losers: Vec<u16>,
    },
}
```
*(Note: using `cue_kind` avoids collision with the `#[serde(tag = "kind")]` externally-tagged enum discriminator!)*

**Rationale:**
- Compact wire representation (~40–60 bytes raw JSON, ~8–12 bytes gzipped per cue) suitable for future HTTP delivery and chunked streaming.
- No origin coordinates are stored in `TargetCue`: the frontend resolves origin directly from `MatchReplay.frames` (current player position for `Move`, event-time player/ball position for `Launch`).

### 2. Journal projection in `ynwa-recording::ReplaySampler` and `LocalSimulationService`

- Add `ReplaySampler::record_journal_entries(&mut self, game: &Game, entries: &[JournalEntry])` (or integrate a drain step right after `world.step` in `LocalSimulationService`, which attaches `CollectJournalRecorder` via `FootballWorldBuilder::with_journal_sink(...)`—or `game.set_journal_sink(...)`).
- Projection rules inside `ReplaySampler`:
  - **`JournalEvent::DecisionAssigned { player_index, team, decision, .. }`:**
    - Ignore if `matches!(game.state().stage, GameStage::Setup(_))`.
    - `Decision::Stop` -> ignore.
    - `Decision::Run(target)` -> resolve `target` (`Point` or `Region` center via `game.config().field`) in Display Orientation -> emit `ReplayEvent::TargetCue { timestamp_ms, player_index, cue_kind: TargetCueKind::Move, target_x_cm, target_z_cm }`.
    - `Decision::Kick { target, .. }` -> emit `ReplayEvent::TargetCue { timestamp_ms, player_index, cue_kind: TargetCueKind::Launch, target_x_cm, target_z_cm }`.
    - `Decision::Shoot` -> look up `game.config().field.get_zone("goal", Some(team.opposite()))`, compute rectangle center `(center_x, center_z)` -> emit `ReplayEvent::TargetCue { timestamp_ms, player_index, cue_kind: TargetCueKind::Launch, target_x_cm, target_z_cm }`. (If zone is absent in synthetic non-football core tests, skip cleanly.)
  - **`JournalEvent::PossessionContest { candidates, winner, .. }`:**
    - Compute `losers: Vec<u16>` = all `candidate.player_index as u16` where `candidate.player_index != winner.player_index`.
    - Emit `ReplayEvent::PossessionContest { timestamp_ms, winner: winner.player_index as u16, losers }`.
- Keep existing `ReplaySampler::sample(&mut self, game: &Game)` intact for callers that do not attach a journal sink; `LocalSimulationService` attaches `CollectJournalRecorder` and feeds newly pushed entries into `ReplaySampler` each step (draining the shared `Vec<JournalEntry>` so memory stays `O(1)` per step).

### 3. Pure TypeScript cue evaluation (`ynwa-app/src/match/cues.ts`)

Create `ynwa-app/src/match/cues.ts` (parallel to `reactions.ts`) with its own `WeakMap<MatchReplay, CueEventIndex>` so `sampleReplayAt` and `advancePlayTime` in `replay.ts` remain untouched (0% benchmark impact):
- Constants:
  - `MOVE_CUE_DURATION_MS = 500`
  - `LAUNCH_CUE_DURATION_MS = 650`
  - `CONTEST_RING_DURATION_MS = 500`
- `activeTargetCues(replay, frame, playTimeMs)`:
  - Binary search `targetCues` for the window `[playTimeMs - maxDuration, playTimeMs]`.
  - For `Move`: keep only the **latest** active `Move` cue per `player_index` (replacing any earlier uncompleted `Move` cue for the same player); origin is `frame.players[player_index]`.
  - For `Launch`: keep all active `Launch` cues in the `650 ms` window; origin is sampled from `replay` at `cue.timestamp_ms` (player's position at launch time).
  - Compute `progress = age / duration` in `[0, 1]`, shrinking tail `tail = lerp(origin, target, progress)`, and smooth fade-out alpha over the final 25% of the window (`progress > 0.75`).
- `activeContestRings(replay, playTimeMs)`:
  - Binary search `contestEvents` for `[playTimeMs - 500, playTimeMs]`.
  - Emit one `'winner'` ring for `winner` and one `'loser'` ring per `loser`, with `progress = age / 500` and `alpha = 1 - progress`.

### 4. Canvas rendering (`renderer2d.ts`) and UI toggle (`MatchScreen.svelte`)

- In `renderer2d.ts`:
  - Extend `RenderSceneOptions` with `showCues?: boolean` (defaults to `false`).
  - When `showCues` is `true` and `replay && frame && playTimeMs !== undefined`:
    - Draw shrinking target arrows **under** players (above turf/grid markings):
      - `Move`: pale slate/white (`rgba(226, 234, 242, alpha)` with base alpha `0.38`, `lineWidth = 1.5`), small chevron head if screen length `>= 6 px`.
      - `Launch`: bright cyan/amber (`rgba(56, 189, 248, alpha)` with base alpha `0.78`, `lineWidth = 2.0`), crisp arrowhead if screen length `>= 6 px`.
    - Draw expanding contest rings **around** players (radius scaling smoothly from `~0.6 * spriteSize` to `~1.5 * spriteSize`, `lineWidth = 2`):
      - `winner`: `#4ade80` (high-contrast bright green against `#1b4332` turf).
      - `loser`: `#f87171` (bright coral red).
- In `MatchScreen.svelte`:
  - Add `let showCues = $state(false);` and pass `showCues` into `renderMatch(...)` (tracked by `$effect`, so toggling redraws immediately even while paused).
  - Render a compact, styled checkbox label (`data-testid="match-cues-toggle"`) in the bottom `match-controls` footer bar with localized copy from `src/i18n/ru.ts`.

### 5. Abstraction boundary verification

- `ynwa-replay-format` has zero engine dependencies and contains only sport-agnostic presentation primitives (`TargetCue`, `PossessionContest`).
- `ynwa-recording` owns the engine-to-presentation projection (`JournalEvent` -> `ReplayEvent`).
- `ynwa-app-service` only wires `CollectJournalRecorder` into `LocalSimulationService`; future `HttpSimulationService` simply passes through `MatchReplay` unchanged.
- `ynwa-app/src-tauri` is untouched.
- `ynwa-app/src/match/cues.ts` is pure TypeScript with zero DOM/Canvas dependencies.

## Risks / Trade-offs

- **`replay.ts` event filtering:** `replayEventIndex` in `ynwa-app/src/match/replay.ts` currently uses `if (event.kind === 'stats_snapshot') ... else { stageEvents.push(event); }`. Adding new `ReplayEvent` variants would break that `else` branch unless updated to `else if (event.kind === 'stage_change')`! Must be updated and unit-tested explicitly.
- **Arrow readability for short moves:** Very short `Move` steps (< 6 px on screen) can look like noisy dots; skipping rendering below a small pixel threshold keeps the pitch clean.
- **Visual clutter on high-activity ticks:** Shrinking the tail linearly over `500 ms` and replacing stale `Move` cues per player keeps average simultaneous arrows low (5–12 short strokes) and readable.

## Test strategy

Every requirement and boundary is covered across four layers:

1. **`ynwa-replay-format` unit tests (`ynwa-replay-format/src/lib_tests.rs`):**
   - *Traces to `TargetCue and PossessionContest events round-trip in MatchReplay without engine types`:*
     - JSON serialization/deserialization round-trip for `ReplayEvent::TargetCue` (`Move` and `Launch`, including negative off-pitch cm coordinates) and `ReplayEvent::PossessionContest` (single and multiple losers).
     - Verifies tagged `"kind": "target_cue"` with `"cue_kind": "move" | "launch"` and `"kind": "possession_contest"` wire shape.

2. **`ynwa-recording` & `ynwa-app-service` tests (`ynwa-recording/src/replay_sampler_tests.rs`, `ynwa-app-service/src/simulation_service_tests.rs`):**
   - *Traces to `ReplaySampler projects non-Setup Run, Kick, and Shoot decisions into Display-Orientation TargetCue events`, `ReplaySampler projects PossessionContest journal entries into winner and losers`, and `Setup stage decisions and Stop decisions do not emit TargetCue events`:*
     - Parameterized `ReplaySampler` tests for `Run(Point)`, `Run(Region)` (verifying region center resolution), `Kick { target }`, `Shoot` (verifying opponent goal center for both `Team::A` and `Team::B`), `Stop` (no event), and `Setup` stage (no `TargetCue`).
     - `PossessionContest` projection test with 2 and 3 candidates verifying `winner` and ascending `losers` excluding `winner`.
     - `LocalSimulationService` integration test confirming a simulated match emits `TargetCue` and/or `PossessionContest` events in `MatchReplay.events` with zero `TargetCue` timestamps occurring during `Setup`.

3. **Frontend pure-TS & component tests (`ynwa-app/src/match/cues.test.ts`, `replay.test.ts`, `renderer2d.test.ts`, `MatchScreen.test.ts`):**
   - *Traces to `Shrinking target arrows contract toward the target point for Move and Launch cues`, `Possession contest renders a bright green expanding ring on the winner and red expanding rings on losers`, `Bottom match controls include a single pitch-cues toggle disabled by default`, and `Toggling pitch cues updates rendering immediately including while paused without re-running simulation`:*
     - `replay.test.ts`: regression test confirming `stageAt`, `scoreAt`, and `advancePlayTime` ignore `target_cue` and `possession_contest` events cleanly (fixing the `else` branch in `replayEventIndex`).
     - `cues.test.ts`: parameterized tests for `Move` and `Launch` shrinking geometry (`progress = 0, 0.5, 0.9, 1.0`), replacement of older active `Move` cue by a newer `Move` cue for the same player, expiration at `500 ms` / `650 ms`, out-of-window exclusion, and `PossessionContest` winner/loser ring radius & alpha progression.
     - `renderer2d.test.ts`: verifies `renderMatch` draws zero cue strokes/arcs when `showCues` is `false` (default), draws shrinking arrow paths for `Move`/`Launch` and green (`#4ade80`) + red (`#f87171`) arcs for `PossessionContest` when `showCues` is `true`, and skips degenerate sub-threshold arrows.
     - `MatchScreen.test.ts`: verifies `match-cues-toggle` renders unchecked by default in `match-controls`, passes `showCues: false` initially, toggling while playing or paused immediately redraws with `showCues: true`/`false` without re-calling `runMatch` or altering `playTimeMs`.

4. **Playwright E2E tests (`ynwa-app/e2e/match.spec.ts`) & playback benchmark (`replay.bench.ts`):**
   - *Traces to all `Match Playback Pitch Cues` scenarios:*
     - Verifies `match-cues-toggle` is visible in `match-controls` and unchecked by default, toggles on/off while paused and playing without triggering extra `run_match` calls.
     - Runs `npx --prefix ynwa-app vitest bench --run --reporter=verbose` before and after to confirm zero throughput degradation.

