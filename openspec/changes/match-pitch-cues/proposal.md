# Proposal

## Why

During match playback, users cannot see where players intended to run, pass, or shoot (making it difficult to distinguish script-logic errors from `shot_accuracy` spread), nor can they clearly tell when a ball-possession contest occurred and who won or lost it. Adding optional, toggleable geometric pitch cues—shrinking target arrows and expanding contest rings—gives immediate tactical feedback without text clutter while keeping `MatchReplay` strictly sport-agnostic and ready for future HTTP-based simulation servers.

## What Changes

- Extend `ynwa-replay-format` with two sport-agnostic presentation `ReplayEvent` variants:
  - `TargetCue { timestamp_ms, player_index, kind: TargetCueKind (Move | Launch), target_x_cm, target_z_cm }`
  - `PossessionContest { timestamp_ms, winner, losers }`
- Extend `ynwa-recording::ReplaySampler` (and wire `LocalSimulationService` in `ynwa-app-service` with a journal sink) to project `JournalEvent::DecisionAssigned` (`Run` -> `Move`, `Kick` / `Shoot` -> `Launch`, ignoring `Stop` and ignoring `Setup` stage) and `JournalEvent::PossessionContest` (`winner` + `losers`) into `MatchReplay.events`, resolving `DecisionTarget::Region` and `Decision::Shoot` (opponent goal center) to Display-Orientation `(x_cm, z_cm)` on the simulator side.
- Add a pure TypeScript cue-indexing and animation module (`ynwa-app/src/match/cues.ts`) with its own `WeakMap` index (zero impact on `sampleReplayAt`/`advancePlayTime` benchmark) computing:
  - shrinking target arrows whose tail contracts toward the target point (`Move`: `500 ms`, `Launch`: `650 ms`, replacing any older active `Move` cue for the same player);
  - expanding contest rings (`500 ms`) in bright green for the winner and bright red for each loser.
- Render active cues in `ynwa-app/src/match/renderer2d.ts` when enabled, and add a single toggle checkbox (disabled by default) in the bottom `match-controls` bar of `MatchScreen.svelte` with localized label in `src/i18n/`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `recording-and-replay`:
  - Adds requirement `Sport-Agnostic MatchReplay Cue Events and Projection` with scenarios:
    - `TargetCue and PossessionContest events round-trip in MatchReplay without engine types`
    - `ReplaySampler projects non-Setup Run, Kick, and Shoot decisions into Display-Orientation TargetCue events`
    - `ReplaySampler projects PossessionContest journal entries into winner and losers`
    - `Setup stage decisions and Stop decisions do not emit TargetCue events`
- `desktop-app`:
  - Adds requirement `Match Playback Pitch Cues (Shrinking Target Arrows and Contest Rings)` with scenarios:
    - `Bottom match controls include a single pitch-cues toggle disabled by default`
    - `Shrinking target arrows contract toward the target point for Move and Launch cues`
    - `Possession contest renders a bright green expanding ring on the winner and red expanding rings on losers`
    - `Toggling pitch cues updates rendering immediately including while paused without re-running simulation`

## Impact

- `ynwa-replay-format/src/lib.rs` (+ `lib_tests.rs`): new `TargetCueKind` enum and `ReplayEvent::{TargetCue, PossessionContest}` variants.
- `ynwa-recording/src/replay_sampler.rs` (+ `replay_sampler_tests.rs`): journal-fed projection of `TargetCue` and `PossessionContest` (with `Region` and `Shoot` resolution).
- `ynwa-app-service/src/local_simulation_service.rs` (+ `simulation_service_tests.rs`): attaches `CollectJournalRecorder` to `FootballWorldBuilder` and drains journal entries into `ReplaySampler` each step.
- `ynwa-app/src/api/types.ts`: TypeScript union additions for `target_cue` and `possession_contest`.
- `ynwa-app/src/match/cues.ts` (+ `cues.test.ts`), `renderer2d.ts` (+ `renderer2d.test.ts`), `MatchScreen.svelte` (+ `MatchScreen.test.ts`), `src/i18n/ru.ts`, `src/styles/match.css`, `e2e/match.spec.ts`.
- No changes to `ynwa-core`, `ynwa-football`, or `ynwa-app/src-tauri` IPC signatures (same `MatchReplay` payload).

