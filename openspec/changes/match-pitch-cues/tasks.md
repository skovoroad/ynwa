# Tasks

## 1. Sport-agnostic `TargetCue` and `PossessionContest` in `ynwa-replay-format`

- [ ] 1.1 (Red) Add JSON round-trip and tagged wire-format unit tests in `ynwa-replay-format/src/lib_tests.rs` for `TargetCueKind` (`Move`, `Launch`), `ReplayEvent::TargetCue` (including negative cm coordinates), and `ReplayEvent::PossessionContest` (single and multiple losers); confirm failure via `cargo test -p ynwa-replay-format`.
- [ ] 1.2 (Green) Implement `TargetCueKind` and `ReplayEvent::{TargetCue, PossessionContest}` in `ynwa-replay-format/src/lib.rs`; confirm `cargo test -p ynwa-replay-format` passes.

## 2. Journal projection in `ynwa-recording` and `ynwa-app-service`

- [ ] 2.1 (Red) Add parameterized unit tests in `ynwa-recording/src/replay_sampler_tests.rs` covering `Run(Point)`, `Run(Region)` (center resolution), `Kick`, `Shoot` (opponent goal center for Team A and Team B), `Stop` (ignored), `Setup` stage (ignored), and `PossessionContest` (2 and 3 candidates -> `winner` + ascending `losers`); confirm failure via `cargo test -p ynwa-recording`.
- [ ] 2.2 (Green) Implement journal entry projection in `ynwa-recording/src/replay_sampler.rs` so `ReplaySampler` emits `TargetCue` and `PossessionContest` in Display-Orientation centimeters; confirm `cargo test -p ynwa-recording` passes.
- [ ] 2.3 (Red) Add an integration test in `ynwa-app-service/src/simulation_service_tests.rs` asserting that `LocalSimulationService::run_match` populates non-`Setup` `TargetCue` events in `MatchReplay.events` (and emits zero `TargetCue` events during `Setup`); confirm failure via `cargo test -p ynwa-app-service`.
- [ ] 2.4 (Green) Attach `CollectJournalRecorder` in `ynwa-app-service/src/local_simulation_service.rs` and drain journal entries into `ReplaySampler` on each simulation step; confirm `cargo test -p ynwa-app-service` passes.

## 3. Frontend types, `replay.ts` event filtering, and pure `cues.ts` module

- [ ] 3.1 (Red) Update `ynwa-app/src/api/types.ts` with `target_cue` and `possession_contest` `ReplayEvent` variants, add regression tests in `ynwa-app/src/match/replay.test.ts` confirming `stageAt`/`scoreAt`/`advancePlayTime` ignore the new event variants, and write parameterized tests in `ynwa-app/src/match/cues.test.ts` for shrinking `Move`/`Launch` arrow geometry (`tail = lerp(origin, target, progress)`), latest-`Move`-per-player replacement, `500 ms`/`650 ms` windows, and `PossessionContest` winner/loser rings; confirm failure via `npm --prefix ynwa-app test`.
- [ ] 3.2 (Green) Fix `replayEventIndex` in `ynwa-app/src/match/replay.ts` to match `event.kind === 'stage_change'` explicitly and implement `ynwa-app/src/match/cues.ts` with a dedicated `WeakMap` index; confirm `npm --prefix ynwa-app test` passes.

## 4. Canvas rendering (`renderer2d.ts`) and Match screen toggle (`MatchScreen.svelte`)

- [ ] 4.1 (Red) Add unit tests in `ynwa-app/src/match/renderer2d.test.ts` verifying that `renderMatch` draws no cues when `showCues` is `false` (default), draws shrinking `Move`/`Launch` arrows and bright green (`#4ade80`) winner / bright red (`#f87171`) loser rings when `showCues` is `true`, and skips sub-threshold arrows; confirm failure via `npm --prefix ynwa-app test`.
- [ ] 4.2 (Green) Implement cue drawing in `ynwa-app/src/match/renderer2d.ts` gated by `showCues`; confirm `npm --prefix ynwa-app test` passes.
- [ ] 4.3 (Red) Add component tests in `ynwa-app/src/components/MatchScreen.test.ts` verifying `match-cues-toggle` renders unchecked by default in `match-controls` with localized label, and toggling while playing or paused immediately redraws with updated `showCues` without re-calling `runMatch` or altering `playTimeMs`; confirm failure via `npm --prefix ynwa-app test`.
- [ ] 4.4 (Green) Add localized toggle label in `ynwa-app/src/i18n/ru.ts`, wire `showCues` state and `match-cues-toggle` checkbox in `ynwa-app/src/components/MatchScreen.svelte`, and style it in `ynwa-app/src/styles/match.css`; confirm `npm --prefix ynwa-app test` and `npm --prefix ynwa-app run check` pass.

## 5. Playwright E2E tests and full verification

- [ ] 5.1 (Red) Add Playwright E2E test in `ynwa-app/e2e/match.spec.ts` verifying `match-cues-toggle` is present in `match-controls`, unchecked by default, and toggles cleanly while playing and paused without extra `run_match` calls.
- [ ] 5.2 (Green) Confirm all Playwright E2E tests pass via `npm --prefix ynwa-app run test:e2e`.
- [ ] 5.3 Run the full verification checklist: `cargo test`, `cargo clippy --all-targets`, `cargo fmt --check`, `npm --prefix ynwa-app run check`, `npm --prefix ynwa-app test`, `npx --prefix ynwa-app vitest bench --run --reporter=verbose` (compare playback benchmark before/after), and `npm --prefix ynwa-app run test:e2e`.

