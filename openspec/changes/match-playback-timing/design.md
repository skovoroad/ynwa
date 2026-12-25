# Design

## Context

`MatchReplay` (`ynwa-replay-format`) is a sport-agnostic, engine-independent presentation contract produced by `ReplaySampler` (`ynwa-recording`), passed transparently through `ynwa-app-service` and `ynwa-app/src-tauri`, and consumed by `ynwa-app` (`src/api/types.ts`, `src/match/replay.ts`, `src/components/MatchScreen.svelte`). Currently `ReplayEvent` only carries `StatsSnapshot`, `LocalSimulationConfig::default()` runs `120 s` matches, and `MatchScreen.svelte` pauses on load and always advances at `1x`.

## Goals / Non-Goals

**Goals:**
- Keep `ynwa-core`, `ynwa-football`, simulation determinism, and crate dependency boundaries untouched.
- Surface sport-agnostic stage transitions (`setup` / `play`) in `MatchReplay` so the player can accelerate `setup` playback to `2x`.
- Auto-start playback as soon as `MatchReplay` resolves (including after retrying from an error).
- Increase the default desktop match duration to `240 s` (4 minutes).

**Non-Goals:**
- Changing movement speed or physics inside `ynwa-core` / `ynwa-football`.
- Carrying sport-specific setup reason strings (`"kick off"`, `"corner"`, etc.) in `StageChange` (YAGNI — can be added later if needed).
- Adding toolbar speed badges or manual speed-picker controls.
- Post-match or goal animations (handled in the separate `match-event-animations` change).

## Decisions

### 1. Sport-agnostic `ReplayStage` and `ReplayEvent::StageChange`
Add a standalone enum in `ynwa-replay-format/src/lib.rs`:
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReplayStage {
    Setup,
    Play,
}
```
and extend `ReplayEvent`:
```rust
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
}
```
**Rationale:** `Setup` and `Play` are sport-agnostic presentation concepts. `GameStage::Restart(_)` in `ynwa-core` is an internal 1-tick engine handshake to enforce the set-piece taker's kick before waking other players; projecting it into `ReplayStage::Play` avoids leaking engine coordination details and avoids emitting duplicate `StageChange` events 17 ms apart on every set piece. Defining `ReplayStage` inside `ynwa-replay-format` preserves its zero-dependency boundary. No `reason` field is included yet (YAGNI).

### 2. Stage tracking in `ReplaySampler`
`ReplaySampler` stores `last_stage: ReplayStage` mapped from `&game.state().stage`:
- `GameStage::Setup(_) => ReplayStage::Setup`
- `GameStage::Restart(_) | GameStage::Play => ReplayStage::Play`

In `ReplaySampler::new`, push `ReplayEvent::StageChange { timestamp_ms: 0, stage }` right after the initial `StatsSnapshot`. In `sample` and `finish`, whenever `current_stage != self.last_stage`, push `ReplayEvent::StageChange { timestamp_ms, stage: current_stage }` and update `self.last_stage`.

### 3. Event-kind indexing and boundary-clamped playback step in `ynwa-app`
Because `replay.events` will now mix `stats_snapshot` and `stage_change` entries:
- Cache filtered arrays (`statsEvents`, `stageEvents`) per `MatchReplay` in a `WeakMap` inside `src/match/replay.ts`.
- Update `scoreAt(replay, playTimeMs)` to binary-search `statsEvents` only.
- Add pure helpers in `src/match/replay.ts`:
  - `stageAt(replay, playTimeMs): ReplayStage | null` — binary-search `stageEvents` for the latest event at or before `playTimeMs` (returns `null` if `stageEvents` is empty).
  - `advancePlayTime(replay, currentMs, deltaMs): number` — advances `currentMs` using `SETUP_PLAYBACK_SPEED = 2` during `setup` and `1` otherwise. If a single RAF `deltaMs` crosses one or more `stageEvents` boundaries inside `(currentMs, duration_ms]`, consume the wall-clock time up to the transition at the current multiplier and apply the remaining wall-clock time at the new multiplier, clamping the final result to `replay.header.duration_ms`.

**Rationale:** Extracting `advancePlayTime` into `replay.ts` makes the `2x`/`1x` boundary math pure, deterministic, and exhaustively unit-testable without mocking `requestAnimationFrame`.

### 4. Auto-start in `MatchScreen.svelte`
In `loadSimulation().then(...)`:
- Set `replay = result`, `playTimeMs = 0`, `frame = sampleReplayAt(result, 0)`, `loadState = 'ready'`, and call `beginPlaying()` directly instead of leaving `playbackState = 'paused'`.
- On `duration_ms === 0` (degenerate empty/zero-duration replay), `beginPlaying()` immediately lands at `finished` on the first RAF tick (or transitions straight to `finished` if `duration_ms === 0` — handle explicitly so `playbackState` is never stuck).
- In `stepPlayback(now)`, compute `nextTime = advancePlayTime(replay, playTimeMs, delta)`.

### 5. Default duration `240.0` in `LocalSimulationConfig`
Change `LocalSimulationConfig::default().duration_seconds` from `120.0` to `240.0` in `ynwa-app-service/src/local_simulation_service.rs`. Deterministic tests in `simulation_service_tests.rs` continue using explicit short `LocalSimulationConfig` overrides while adding an explicit assertion on `LocalSimulationConfig::default().duration_seconds == 240.0`.

## Risks / Trade-offs

- **Longer batch simulation time (~2x):** Simulating 240 s instead of 120 s doubles step count (`7,200 -> 14,400`) and frame count (`2,401 -> 4,801`). Acceptable for local desktop simulation; keeps `MatchReplay` around ~1.5–2 MB JSON.
- **Faster clock during `setup`:** Because `setup` plays at `2x`, the match clock ticks twice as fast during set-piece positioning and returns to `1x` on `play`. Accepted as an explicit trade-off to preserve simulation determinism and physics untouched.

## Test strategy

Every new or modified behavior is covered by unit, component, and E2E tests tracing directly to spec requirements:

1. **`ynwa-replay-format/src/lib_tests.rs`** (traces to `Presentation MatchReplay Format` / `MatchReplay serializes and deserializes without engine types`):
   - Parameterized JSON round-trip and wire-format tag assertions (`"kind": "stage_change"`, `"stage": "setup" | "play"`) for all `ReplayStage` variants alongside `StatsSnapshot`.
2. **`ynwa-recording/src/replay_sampler_tests.rs`** (traces to `Single-Pass Streaming MatchReplay Projection` / `Stage transitions are emitted at start and on every stage kind change`):
   - Emits initial `StageChange` at `timestamp_ms = 0` for each initial `GameStage` variant (`Setup` -> `Setup`, `Restart` -> `Play`, `Play` -> `Play`).
   - Emits a single `StageChange { stage: Play }` across `Setup -> Restart -> Play`, and `StageChange { stage: Setup }` on `Play -> Setup`.
   - Deduplicates consecutive ticks in the same projected stage, including switching between different `Setup` reasons (e.g., `Setup("kick off")` -> `Setup("corner")` emits no duplicate).
   - Captures a stage transition occurring on the final step inside `finish()`.
3. **`ynwa-app-service/src/simulation_service_tests.rs`** (traces to `Local Batch Simulation Service` / `Executing local batch simulation into MatchReplay`):
   - Assert `LocalSimulationConfig::default().duration_seconds == 240.0`.
   - Assert `run_match` output `events` contains both initial `StatsSnapshot` and initial `StageChange` at `timestamp_ms = 0`.
4. **`ynwa-app/src/match/replay.test.ts`** (traces to `Match Playback Lifecycle...` / `Setup stages play at 2x speed and return to 1x on play`):
   - `scoreAt` returns accurate scores when `events` interleaves `stats_snapshot` and `stage_change` entries.
   - Parameterized `stageAt` tests: before/at/after transitions, multiple transitions, empty `stage_change` list returns `null`.
   - Parameterized `advancePlayTime` tests:
     - Pure `setup` interval advances at `2x`;
     - Pure `play` interval advances at `1x`;
     - Fallback with no `StageChange` events advances at `1x`;
     - Single RAF delta crossing `setup -> play` consumes time up to boundary at `2x` and remainder at `1x`;
     - Single RAF delta crossing `play -> setup` consumes time up to boundary at `1x` and remainder at `2x`;
     - Multiple transitions within one large delta and clamping at `duration_ms`.
5. **`ynwa-app/src/components/MatchScreen.test.ts`** (traces to `Match Playback Lifecycle...` scenarios):
   - Auto-starts playback immediately upon `runMatch` resolution (button transitions from `preparing` to `pause` without manual click, RAF starts).
   - Advances at `2x` during `setup` and `1x` during `play` across synthetic RAF frames.
   - `Space` pauses auto-started playback, resumes it, and restarts at full-time; still ignored during loading and modals.
   - Error modal -> retry via Start -> auto-starts once retry resolves.
   - Zero-duration replay transitions cleanly to `finished`.
6. **Frontend E2E tests (`ynwa-app/tests/e2e/`)**:
   - Update match launch/playback E2E scenarios to verify auto-start after loading, pause/resume, and full-time replay flow using locale-independent `data-testid` selectors and i18n dictionary references.

