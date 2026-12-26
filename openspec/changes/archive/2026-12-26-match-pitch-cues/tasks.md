# Tasks

## 1. Pure `cues.ts` coalescing and cue selection

- [x] 1.1 (Red) Update `ynwa-app/src/match/cues.test.ts` for `MOVE_CUE_DURATION_MS = 400`, `Move` cue exposure of `origin`/`target`/`progress`/`alpha`, coalescing of repeated `Move` targets below `200 cm` within `1500 ms`, re-emission after a meaningful target change or long gap, and unchanged `Launch`/`PossessionContest` windows; confirm failure via `npm --prefix ynwa-app test -- src/match/cues.test.ts`.
- [x] 1.2 (Green) Implement coalescing and updated `Move` timing/cue shape in `ynwa-app/src/match/cues.ts`; confirm `npm --prefix ynwa-app test -- src/match/cues.test.ts` passes.

## 2. Renderer cue layers

- [x] 2.1 (Red) Update `ynwa-app/src/match/renderer2d.test.ts` for `showBallCues`/`showRunCues` gating, short dashed grey run arrows capped short of the target plus target dot and shrinking length, sub-threshold skipping, blue `Launch` arrows, and green/red contest rings; confirm failure via `npm --prefix ynwa-app test -- src/match/renderer2d.test.ts`.
- [x] 2.2 (Green) Implement the split run/ball cue layers in `ynwa-app/src/match/renderer2d.ts`; confirm `npm --prefix ynwa-app test -- src/match/renderer2d.test.ts` passes.

## 3. Match screen toggles

- [x] 3.1 (Red) Update `ynwa-app/src/components/MatchScreen.test.ts` for `match-ball-cues-toggle` and `match-run-cues-toggle` (both unchecked in `match-controls` with localized labels) and independent immediate redraws while playing or paused without re-calling `runMatch` or altering `playTimeMs`; confirm failure via `npm --prefix ynwa-app test -- src/components/MatchScreen.test.ts`.
- [x] 3.2 (Green) Update `ynwa-app/src/i18n/ru.ts`, `ynwa-app/src/components/MatchScreen.svelte`, and `ynwa-app/src/styles/match.css` for the two toggles and `showBallCues`/`showRunCues` state; confirm `npm --prefix ynwa-app test -- src/components/MatchScreen.test.ts` and `npm --prefix ynwa-app run check` pass.

## 4. Playwright E2E and full verification

- [x] 4.1 Update `ynwa-app/e2e/match-playback.spec.ts` to verify both toggles are present in `match-controls`, unchecked by default, and toggle independently while playing and paused without extra `run_match` calls.
- [x] 4.2 Run the full verification checklist: `cargo test --workspace`, `cargo clippy --all-targets`, `cargo fmt --check`, `npm --prefix ynwa-app run check`, `npm --prefix ynwa-app test`, `npx --prefix ynwa-app vitest bench --run --reporter=verbose`, and `npm --prefix ynwa-app run test:e2e`.

## 5. Team-colored dot trail for run cues and team-colored Launch arrows

- [x] 5.1 (Red) Update `ynwa-app/src/match/cues.test.ts` for `MOVE_CUE_ALPHA = 0.55` and Move fade starting halfway through the `400 ms` window; confirm failure via `npm --prefix ynwa-app test -- src/match/cues.test.ts`.
- [x] 5.2 (Green) Implement per-kind fade timing and updated Move alpha in `ynwa-app/src/match/cues.ts`; confirm `npm --prefix ynwa-app test -- src/match/cues.test.ts` passes.
- [x] 5.3 (Red) Update `ynwa-app/src/match/renderer2d.test.ts` for 4 team-colored trail dots in front of the player, a brighter team-colored target dot, team-colored `Launch` arrows, fast fade, no dashed line, and skipped sub-threshold cues; confirm failure via `npm --prefix ynwa-app test -- src/match/renderer2d.test.ts`.
- [x] 5.4 (Green) Implement the team-colored dot trail and team-colored `Launch` arrows in `ynwa-app/src/match/renderer2d.ts`; confirm `npm --prefix ynwa-app test -- src/match/renderer2d.test.ts` passes.
- [x] 5.5 Run the full verification checklist: `cargo test --workspace`, `cargo clippy --all-targets`, `cargo fmt --check`, `npm --prefix ynwa-app run check`, `npm --prefix ynwa-app test`, `npx --prefix ynwa-app vitest bench --run --reporter=verbose`, and `npm --prefix ynwa-app run test:e2e`.

## 6. Single cue toggle and longer run dot trail without target dot

- [x] 6.1 (Red) Update `ynwa-app/src/match/renderer2d.test.ts` for a single `showCues` flag, 4 team-colored run dots up to `48 px` shrinking from the player with no target dot, and all layers drawn together; update `ynwa-app/src/components/MatchScreen.test.ts` for a single `match-cues-toggle`; confirm failures via `npm --prefix ynwa-app test -- src/match/renderer2d.test.ts src/components/MatchScreen.test.ts`.
- [x] 6.2 (Green) Implement the single `showCues` flag, `48 px` dot trail without target dot, and single call to `activeTargetCues` per frame in `ynwa-app/src/match/renderer2d.ts`; collapse `MatchScreen.svelte`, `src/i18n/ru.ts` back to one `match-cues-toggle`; confirm tests and `npm --prefix ynwa-app run check` pass.
- [x] 6.3 Update `ynwa-app/e2e/match-playback.spec.ts` for the single `match-cues-toggle` and run the full verification checklist.

## 7. Non-linear distance-dependent run trail length and dot count

- [x] 7.1 (Red) Update `ynwa-app/src/match/renderer2d.test.ts` with parameterized on-screen target distances verifying saturating trail length `min(D, 64 * (1 - exp(-D / 40)))`, adaptive dot count `clamp(round(trailLength / 6.5), 2, 10)`, spacing-scaled radii, more dots for farther targets, and no target dot; confirm failure via `npm --prefix ynwa-app test -- src/match/renderer2d.test.ts`.
- [x] 7.2 (Green) Implement saturating trail length, adaptive dot count, and spacing-scaled radii in `ynwa-app/src/match/renderer2d.ts`; confirm `npm --prefix ynwa-app test -- src/match/renderer2d.test.ts` passes.
- [x] 7.3 Run the full verification checklist: `cargo test --workspace`, `cargo clippy --all-targets`, `cargo fmt --check`, `npm --prefix ynwa-app run check`, `npm --prefix ynwa-app test`, `npx --prefix ynwa-app vitest bench --run --reporter=verbose`, and `npm --prefix ynwa-app run test:e2e`.

## 8. Proportional run trail length with bounded top end

- [x] 8.1 (Red) Update `ynwa-app/src/match/renderer2d.test.ts` for proportional trail length `clamp(D * 0.25, 6, 96) px`, `6 px` shrink floor, `2..12` adaptive dots from bounded `6.5 px` spacing, and parameterized distance cases including the `96 px` saturation ceiling; confirm failure via `npm --prefix ynwa-app test -- src/match/renderer2d.test.ts`.
- [x] 8.2 (Green) Implement the proportional trail length and updated dot bounds in `ynwa-app/src/match/renderer2d.ts`; confirm `npm --prefix ynwa-app test -- src/match/renderer2d.test.ts` passes.
- [x] 8.3 Run the full verification checklist: `cargo test --workspace`, `cargo clippy --all-targets`, `cargo fmt --check`, `npm --prefix ynwa-app run check`, `npm --prefix ynwa-app test`, `npx --prefix ynwa-app vitest bench --run --reporter=verbose`, and `npm --prefix ynwa-app run test:e2e`.

## 9. Visible contest rings matching the terminal player radius

- [x] 9.1 (Red) Update `ynwa-app/src/match/renderer2d.test.ts` to assert contest rings use fixed `6 px -> 16 px` radii independent of the tiny sprite size, with matching winner/loser radius and fading alpha; confirm failure via `npm --prefix ynwa-app test -- src/match/renderer2d.test.ts`.
- [x] 9.2 (Green) Replace the sprite-size-derived radius in `drawContestRings` (`ynwa-app/src/match/renderer2d.ts`) with `6 + 10 * progress` px; confirm `npm --prefix ynwa-app test -- src/match/renderer2d.test.ts` passes.
- [x] 9.3 Run the full verification checklist: `cargo test --workspace`, `cargo clippy --all-targets`, `cargo fmt --check`, `npm --prefix ynwa-app run check`, `npm --prefix ynwa-app test`, `npx --prefix ynwa-app vitest bench --run --reporter=verbose`, and `npm --prefix ynwa-app run test:e2e`.

## 10. Larger contest rings (1.5x)

- [x] 10.1 (Red) Update `ynwa-app/src/match/renderer2d.test.ts` for contest ring radii `9 px -> 24 px`; confirm failure via `npm --prefix ynwa-app test -- src/match/renderer2d.test.ts`.
- [x] 10.2 (Green) Increase `CONTEST_RING_MIN_RADIUS_PX` to `9` and `CONTEST_RING_MAX_RADIUS_PX` to `24` in `ynwa-app/src/match/renderer2d.ts`; confirm `npm --prefix ynwa-app test -- src/match/renderer2d.test.ts` passes.
- [x] 10.3 Run the frontend verification checklist (`npm --prefix ynwa-app run check`, `npm --prefix ynwa-app test`, playback benchmark, `npm --prefix ynwa-app run test:e2e`).

## 11. Rename toggle to "Решения" and simplify contest rings to winner only

- [x] 11.1 (Red) Update `ynwa-app/src/match/cues.test.ts` and `ynwa-app/src/match/renderer2d.test.ts` for winner-only contest rings in the winner's team kit color (no loser rings, no fixed green/red colors) and update `messages.match.cuesToggle` expectation to `Решения`; confirm failure via `npm --prefix ynwa-app test -- src/match/cues.test.ts src/match/renderer2d.test.ts`.
- [x] 11.2 (Green) Remove loser-ring/role dead code from `cues.ts` and `renderer2d.ts`, color the winner ring via `cueKitColor`, rename `cuesToggle` to `Решения`; confirm tests and `npm --prefix ynwa-app run check` pass.
- [x] 11.3 Run the frontend verification checklist (`npm --prefix ynwa-app run check`, `npm --prefix ynwa-app test`, playback benchmark, `npm --prefix ynwa-app run test:e2e`).

## 12. Technical debt cleanup

- [x] 12.1 (Red/Green) Remove unused `losers` from `PossessionContest` across `ynwa-replay-format`, `ynwa-recording`, TS types, fixtures, and OpenSpec; confirm Rust and frontend tests pass.
- [x] 12.2 (Red/Green) Replace the unfiltered `CollectJournalRecorder` in `LocalSimulationService` with a filtered `ReplayJournalRecorder` in `ynwa-recording` that stores only projected event types and reuses its drain buffer; add tests for filtering and drainage.
- [x] 12.3 (Green) Precompute `Launch` cue origins in `cues.ts` index construction so `activeTargetCues` does not call `sampleReplayAt` per frame.
- [x] 12.4 (Green) Extract shared renderer test utilities, move pitch-cue tests into `renderer2d_cues.test.ts`, and review/trim redundant tests.
- [x] 12.5 Run the full verification checklist (`cargo test --workspace`, `cargo clippy --all-targets`, `cargo fmt --check`, `npm --prefix ynwa-app run check`, `npm --prefix ynwa-app test`, playback benchmark, `npm --prefix ynwa-app run test:e2e`).
