# Proposal

## Why

Watching a simulated match in the desktop app currently feels sluggish at startup and during set-piece setup: the Match screen waits paused at frame `0` even though the opening phase is just players running onto the pitch, setup positioning plays at the same `1x` speed as active play while nothing tactical happens on screen, and the `120 s` default match duration leaves little active play once kickoff and restart setups are accounted for.

## What Changes

- Extend `ynwa-replay-format` with a sport-agnostic `ReplayStage` (`setup`, `play`) and `ReplayEvent::StageChange { timestamp_ms, stage }` variant, and emit stage transitions from `ReplaySampler` in `ynwa-recording` at match start and whenever the projected `ReplayStage` changes (mapping `GameStage::Setup(_)` to `Setup`, and both `GameStage::Restart(_)` and `GameStage::Play` to `Play`).
- Mirror `ReplayEvent::StageChange` in `ynwa-app/src/api/types.ts` and update `ynwa-app/src/match/replay.ts` to filter `StatsSnapshot` events in `scoreAt` and expose stage lookup / setup-speed helpers.
- Increase `LocalSimulationConfig::default().duration_seconds` in `ynwa-app-service` from `120.0` to `240.0` (4 minutes).
- Update `MatchScreen.svelte` to start playback automatically once `MatchReplay` finishes loading (instead of remaining paused at frame `0`), and advance `playTimeMs` at `2x` speed during `setup` stages while keeping `1x` speed during `play` stages (clamping across `setup` <-> `play` transitions so `play` frames are never overshot at `2x`).

## Capabilities

### New Capabilities

### Modified Capabilities
- `recording-and-replay`:
  - Requirement `Presentation MatchReplay Format`: extend `ReplayEvent` with `StageChange { timestamp_ms, stage }` over sport-agnostic `ReplayStage` (`Setup`, `Play`). Modifies scenario `MatchReplay serializes and deserializes without engine types`.
  - Requirement `Single-Pass Streaming MatchReplay Projection`: emit `ReplayEvent::StageChange` at `timestamp_ms = 0` and on every projected `ReplayStage` change (`Setup` <-> `Play`) without duplicates. Adds scenario `Stage transitions are emitted at start and on every stage kind change`.
- `desktop-app`:
  - Requirement `Local Batch Simulation Service`: change default match duration from `120 s` to `240 s`. Modifies scenario `Executing local batch simulation into MatchReplay`.
  - Requirement `Match Playback Lifecycle, Loading, Error Recovery, and Exit Confirmation`: auto-start playback when `MatchReplay` loads and play `setup` stages at `2x` speed while playing `play` stages at `1x`. Modifies scenarios `Match starts paused during background loading and renders frame 0 once ready` and `Playing at 1x speed updates clock, non-interactive progress bar, live score, and full-time replay state`, and adds scenario `Setup stages play at 2x speed and return to 1x on play`.

## Impact

- `ynwa-replay-format`: `src/lib.rs`, `src/lib_tests.rs` (remains standalone with zero YNWA dependencies).
- `ynwa-recording`: `src/replay_sampler.rs`, `src/replay_sampler_tests.rs`.
- `ynwa-app-service`: `src/local_simulation_service.rs`, `src/simulation_service_tests.rs`.
- `ynwa-app`: `src/api/types.ts`, `src/match/replay.ts`, `src/match/replay.test.ts`, `src/components/MatchScreen.svelte`, `src/components/MatchScreen.test.ts`, and E2E match tests.
- No new crate dependencies; `ynwa-core`, `ynwa-football`, and `ynwa-app/src-tauri` remain unchanged.
