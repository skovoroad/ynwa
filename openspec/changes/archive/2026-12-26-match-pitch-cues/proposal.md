# Proposal

## Why

During match playback, users cannot see where players intended to run, pass, or shoot (making it difficult to distinguish script-logic errors from `shot_accuracy` spread), nor can they clearly tell when a ball-possession contest occurred and which player won it. A single default-off "Решения" toggle renders quiet, proportional team-colored run dot trails, team-colored launch arrows, and a winner-only contest ring, giving immediate tactical feedback without text clutter while keeping `MatchReplay` strictly sport-agnostic and ready for future HTTP-based simulation servers.

## What Changes

- Extend `ynwa-replay-format` with two sport-agnostic presentation `ReplayEvent` variants:
  - `TargetCue { timestamp_ms, player_index, kind: TargetCueKind (Move | Launch), target_x_cm, target_z_cm }`
  - `PossessionContest { timestamp_ms, winner }`
- Extend `ynwa-recording::ReplaySampler` (and wire `LocalSimulationService` in `ynwa-app-service` with a journal sink) to project `JournalEvent::DecisionAssigned` (`Run` -> `Move`, `Kick` / `Shoot` -> `Launch`, ignoring `Stop` and ignoring `Setup` stage) and `JournalEvent::PossessionContest` (the winning player) into `MatchReplay.events`, resolving `DecisionTarget::Region` and `Decision::Shoot` (opponent goal center) to Display-Orientation `(x_cm, z_cm)` on the simulator side.
- Add a pure TypeScript cue-indexing and animation module (`ynwa-app/src/match/cues.ts`) with its own `WeakMap` index (zero impact on `sampleReplayAt`/`advancePlayTime` benchmark):
  - coalesce repeated `Move` cues for the same player when the target changes by less than `200 cm` within `1500 ms` of the previous `Move` cue, so the cue does not restart on every repeated decision;
  - keep the latest active `Move` cue per player when the target changes meaningfully (`400 ms` lifetime, fading from halfway through the window);
  - keep active `Launch` cues in a `650 ms` window;
  - emit one expanding contest ring (`500 ms`) around the winner only, colored in the winner's team kit color.
- Render cues in `ynwa-app/src/match/renderer2d.ts` behind a single `showCues` flag, coloring per-player cues with the player's team kit color (`playerKitColor(team_index, number)`):
  - **Run cues**: a team-colored dot trail in front of the player whose length is proportional to on-screen distance to target (`D * 0.25`, bounded to `6..96 px`), so far targets show longer trails instead of saturating at `~6 m`; the dot count adapts to the current trail length with bounded `~6.5 px` spacing (`2..12` dots) and dot radii scale with spacing (`0.8..2.2 px`) with a slight taper; the trail shrinks toward the player (staying at the minimum visible length) and fades fast. Degenerate cues below the minimum visible length are skipped and no separate target dot is drawn.
  - **Ball cues**: a team-colored `Launch` arrow shrinking toward the target and a single expanding contest ring (`9 → 24 px` radius) around the winner in the winning team's kit color; no other contest participants receive rings.
- Add a single checkbox `match-cues-toggle` in the bottom `match-controls` bar of `MatchScreen.svelte`, disabled by default, with localized label `Решения` in `src/i18n/`, enabling all cue layers together.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `recording-and-replay`:
  - Adds requirement `Sport-Agnostic MatchReplay Cue Events and Projection` with scenarios:
    - `TargetCue and PossessionContest events round-trip in MatchReplay without engine types`
    - `ReplaySampler projects non-Setup Run, Kick, and Shoot decisions into Display-Orientation TargetCue events`
    - `ReplaySampler projects PossessionContest journal entries into the winner`
    - `Setup stage decisions and Stop decisions do not emit TargetCue events`
- `desktop-app`:
  - Adds requirement `Match Playback Pitch Cues (Dot Trails, Launch Arrows, Contest Rings)` with scenarios:
    - `Bottom match controls include a single pitch-cues toggle disabled by default`
    - `Run cues render a fading team-colored dot trail and coalesce repeated targets`
    - `Ball cues render team-colored Launch arrows and a winner-colored contest ring`
    - `Toggling pitch cues updates rendering immediately including while paused without re-running simulation`

## Impact

- `ynwa-replay-format/src/lib.rs` (+ `lib_tests.rs`): new `TargetCueKind` enum and `ReplayEvent::{TargetCue, PossessionContest}` variants.
- `ynwa-recording/src/replay_sampler.rs` (+ `replay_sampler_tests.rs`): journal-fed projection of `TargetCue` and `PossessionContest` (with `Region` and `Shoot` resolution).
- `ynwa-recording/src/replay_journal.rs`: filtered `ReplayJournalRecorder` storing only `DecisionAssigned`/`PossessionContest` events and reusing its drain buffer across steps.
- `ynwa-app-service/src/local_simulation_service.rs` (+ `simulation_service_tests.rs`): attaches `ReplayJournalRecorder::sink()` to the game and drains entries into `ReplaySampler` each step.
- `ynwa-app/src/api/types.ts`: TypeScript union additions for `target_cue` and `possession_contest`.
- `ynwa-app/src/match/cues.ts` (+ `cues.test.ts`), `renderer2d.ts` (+ `renderer2d.test.ts`), `MatchScreen.svelte` (+ `MatchScreen.test.ts`), `src/i18n/ru.ts`, `src/styles/match.css`, `e2e/match-playback.spec.ts`.
- No changes to `ynwa-core`, `ynwa-football`, or `ynwa-app/src-tauri` IPC signatures (same `MatchReplay` payload).
