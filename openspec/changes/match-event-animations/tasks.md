# Tasks

## 1. Recording: capture a frame on every `StatsSnapshot` change

- [ ] 1.1 Red: Add tests in `ynwa-recording/src/replay_sampler_tests.rs` verifying that when `team_stats` changes on a non-20 Hz step, `frames` captures that exact step's `timestamp_ms` and state without drifting subsequent 20 Hz samples, and when `team_stats` changes on a regular 20 Hz sample step, no duplicate frame is emitted; confirm `cargo test -p ynwa-recording` fails.
- [ ] 1.2 Green: Update `ReplaySampler::sample` in `ynwa-recording/src/replay_sampler.rs` to capture a frame when `team_stats` changes (guarded by `game.state().step_count != self.last_captured_step`) and verify `cargo test -p ynwa-recording` passes.

## 2. Frontend reaction model: `reactions.ts`

- [ ] 2.1 Red: Create `ynwa-app/src/match/reactions.test.ts` with parameterized tests for `goalEvents`, `nextGoalBetween` (before/crossing/exact/already-triggered/multi-goal/at-duration_ms), and `resolvePlayerReaction` (`null`, `goal` scoring vs conceding, `fulltime` draw vs home win vs away win, progress clamping); confirm `npm --prefix ynwa-app test` fails.
- [ ] 2.2 Green: Implement `ynwa-app/src/match/reactions.ts` (`PlayerPose`, `GoalMoment`, `ReactionScene`, `PlayerReaction`, `GOAL_REACTION_DURATION_MS`, `FULLTIME_REACTION_DURATION_MS`, `goalEvents`, `nextGoalBetween`, `resolvePlayerReaction`) and verify `npm --prefix ynwa-app test` passes for `reactions.test.ts`.

## 3. Sprites and 2D renderer: reaction poses and stationary ball

- [ ] 3.1 Red: Add unit tests in `ynwa-app/src/match/renderer2d.test.ts` (and/or a dedicated `ynwa-app/src/match/sprites.test.ts`) verifying rendering for `stand_front`, `celebrate` (early vs raised-arms phases), `disappointed` (early vs lowered-head phases), `collapse` (kneeling vs lying phases), and stationary ball rendering during active `ReactionScene`; confirm `npm --prefix ynwa-app test` fails.
- [ ] 3.2 Green: Implement pose renderers in `ynwa-app/src/match/sprites.ts` and integrate `reaction?: ReactionScene | null` into `RenderSceneOptions` / `drawEntities` in `ynwa-app/src/match/renderer2d.ts`; verify `npm --prefix ynwa-app test` passes for renderer/sprite tests.

## 4. MatchScreen: goal reaction pause and full-time reaction lifecycle

- [ ] 4.1 Red: Add unit/component tests in `ynwa-app/src/components/MatchScreen.test.ts` covering goal pause clamping to `goal.timestamp_ms`, scoreboard update without extra toolbar goal badge, `playTimeMs` staying frozen during `GOAL_REACTION_DURATION_MS`, automatic resume without re-triggering, pause/resume mid-goal-reaction via button and `Space`, full-time draw (`stand_front`, no extra RAF loop), full-time win/loss (`FULLTIME_REACTION_DURATION_MS` RAF then stop), and immediate replay restart cancelling an active reaction and re-enabling goal triggers; confirm `npm --prefix ynwa-app test` fails.
- [ ] 4.2 Green: Wire `reaction`, `lastTriggeredGoalMs`, goal-pause stepping, and full-time reaction stepping into `ynwa-app/src/components/MatchScreen.svelte`; verify `npm --prefix ynwa-app test` passes.

## 5. E2E tests and full verification

- [ ] 5.1 Red/Green: Add or update match playback E2E coverage under `ynwa-app/tests/e2e/` verifying goal and full-time playback transitions and immediate replay restart, and verify `npm --prefix ynwa-app run test:e2e` passes.
- [ ] 5.2 Run full verification suite: `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`, `cargo test --manifest-path ynwa-app/src-tauri/Cargo.toml`, `npm --prefix ynwa-app run check`, `npm --prefix ynwa-app test`, and `npm --prefix ynwa-app run test:e2e`.

