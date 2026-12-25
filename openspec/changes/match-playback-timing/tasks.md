# Tasks

## 1. Replay format: `ReplayStage` and `ReplayEvent::StageChange`

- [ ] 1.1 Red: Add parameterized JSON round-trip and wire-tag tests for `ReplayStage` (`Setup`, `Play`) and `ReplayEvent::StageChange` in `ynwa-replay-format/src/lib_tests.rs`, confirming `cargo test -p ynwa-replay-format` fails before implementation.
- [ ] 1.2 Green: Add `ReplayStage` and `ReplayEvent::StageChange { timestamp_ms, stage }` to `ynwa-replay-format/src/lib.rs` and verify `cargo test -p ynwa-replay-format` passes.

## 2. Recording: emit `StageChange` from `ReplaySampler`

- [ ] 2.1 Red: Add parameterized tests in `ynwa-recording/src/replay_sampler_tests.rs` covering initial `StageChange` at `timestamp_ms = 0` for each `GameStage` variant (`Setup -> Setup`, `Restart -> Play`, `Play -> Play`), single `Play` emission across `Setup -> Restart -> Play` plus `Play -> Setup`, deduplication across unchanged projected stages (including different `Setup` reasons), and final-step stage transition in `finish()`, confirming `cargo test -p ynwa-recording` fails.
- [ ] 2.2 Green: Track `last_stage: ReplayStage` in `ReplaySampler` (`ynwa-recording/src/replay_sampler.rs`) and emit `ReplayEvent::StageChange` in `new`, `sample`, and `finish`; verify `cargo test -p ynwa-recording` passes.

## 3. Application service: 240 s default match duration

- [ ] 3.1 Red: Add/update assertions in `ynwa-app-service/src/simulation_service_tests.rs` verifying `LocalSimulationConfig::default().duration_seconds == 240.0` and initial `StageChange` alongside `StatsSnapshot` at `timestamp_ms = 0`, confirming `cargo test -p ynwa-app-service` fails.
- [ ] 3.2 Green: Update `LocalSimulationConfig::default().duration_seconds` to `240.0` in `ynwa-app-service/src/local_simulation_service.rs` and verify `cargo test -p ynwa-app-service` passes.

## 4. Frontend replay helpers: stage lookup and `2x` setup stepping

- [ ] 4.1 Red: Add `ReplayStage` (`'setup' | 'play'`) and `stage_change` to `ReplayEvent` in `ynwa-app/src/api/types.ts`, and write failing unit tests in `ynwa-app/src/match/replay.test.ts` for `scoreAt` with interleaved `stage_change` events, `stageAt` (before/at/after transitions and empty stage list), and `advancePlayTime` (`2x` in `setup`, `1x` in `play`/missing stages, exact boundary clamping on `setup <-> play` crossings, multi-transition delta, and clamping to `duration_ms`); confirm `npm --prefix ynwa-app test` fails.
- [ ] 4.2 Green: Implement cached event-kind indexing, updated `scoreAt`, `stageAt`, and `advancePlayTime` in `ynwa-app/src/match/replay.ts`; verify `npm --prefix ynwa-app test` passes for `replay.test.ts`.

## 5. MatchScreen: auto-start and stage-aware playback speed

- [ ] 5.1 Red: Update and expand `ynwa-app/src/components/MatchScreen.test.ts` to assert auto-start immediately when `runMatch` resolves (including after retry from error), `2x` advancement during `setup` and `1x` during `play`, `Space` pause/resume/replay behavior from auto-started playback, and clean `finished` transition on zero-duration replays; confirm `npm --prefix ynwa-app test` fails.
- [ ] 5.2 Green: Update `ynwa-app/src/components/MatchScreen.svelte` to call `beginPlaying()` (or transition to `finished` when `duration_ms === 0`) on `runMatch` resolution and use `advancePlayTime` in `stepPlayback`; verify `npm --prefix ynwa-app test` passes.

## 6. E2E tests and full verification

- [ ] 6.1 Red/Green: Update match playback E2E tests under `ynwa-app/tests/e2e/` for auto-start on load, pause/resume, and full-time replay flow, verifying `npm --prefix ynwa-app run test:e2e` passes.
- [ ] 6.2 Run full verification suite: `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`, `cargo test --manifest-path ynwa-app/src-tauri/Cargo.toml`, `npm --prefix ynwa-app run check`, `npm --prefix ynwa-app test`, and `npm --prefix ynwa-app run test:e2e`.

