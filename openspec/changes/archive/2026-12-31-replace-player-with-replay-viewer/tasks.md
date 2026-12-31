# Tasks

## 1. Workspace restructuring: `ynwa-utils` and removal of `ynwa-player`

- [x] 1.1 Capture baseline frontend playback benchmark (`npx --prefix ynwa-app vitest bench --run --reporter=verbose`) before code changes for post-change comparison
- [x] 1.2 Rename `ynwa-simulator/` to `ynwa-utils/` (`package.name = "ynwa-utils"`), move `serde_json` to `[dependencies]`, add `ynwa-replay-format` dependency, restructure simulator sources under `src/simulator/` with `src/lib.rs` and `[[bin]] name = "ynwa-simulator"` at `src/bin/ynwa-simulator.rs`, update root `Cargo.toml`, and verify `cargo test -p ynwa-utils` stays green
- [x] 1.3 Remove `ynwa-player/` from the repository and root `Cargo.toml` workspace members, remove `tools/record_game.sh`, update `Cargo.lock` (dropping `macroquad`), and verify `cargo test --workspace` compiles cleanly

## 2. `ynwa-replay` CLI and physics-only `Record -> MatchReplay` projection

- [x] 2.1 Red: add `ynwa-utils/src/replay/cli.rs` stub (`todo!()`) and failing parameterized tests in `ynwa-utils/src/replay/cli_tests.rs` covering valid flags (positional input, default `--sample-rate 60`, `--out`, `--sample-rate <hz>`) and invalid flags (missing/extra positionals, unknown/duplicate flags, `--sample-rate 0`, non-numeric sample rate), and confirm tests fail
- [x] 2.2 Green: implement `ynwa-utils/src/replay/cli.rs` and confirm `cli_tests.rs` passes
- [x] 2.3 Red: add `ynwa-utils/src/replay/project.rs` stub (`todo!()`) and failing tests in `ynwa-utils/src/replay/project_tests.rs` covering 60 Hz projection of a recorded run with `TargetCue`/`PossessionContest`/`StageChange`/`StatsSnapshot` events, crash-recovery step count (`footer.total_steps == 0` with non-empty and empty journals), invalid sample rate / timestep rejection, and writing valid JSON via `--out` with missing parent directory creation, and confirm tests fail
- [x] 2.4 Green: implement `ynwa-utils/src/replay/project.rs`, wire `[[bin]] name = "ynwa-replay"` at `ynwa-utils/src/bin/ynwa-replay.rs`, and confirm `cargo test -p ynwa-utils` passes

## 3. Isolated `ynwa-app/dev-replay/` browser viewer

- [x] 3.1 Wire `ynwa-app/tsconfig.json` (`dev-replay/**/*.ts`), `ynwa-app/vite.config.ts` (`test.include` for `dev-replay/**/*.test.ts`), `ynwa-app/package.json` (`build:replay-viewer`), and `.gitignore` (`/ynwa-app/dist-replay`)
- [x] 3.2 Red: add `ynwa-app/dev-replay/controller.ts` stub and failing unit tests in `ynwa-app/dev-replay/controller.test.ts` covering linear `deltaMs * speed` advancement across `setup` and `play` stages without hidden `Setup` speedup, speed preset stepping/clamping (`0.25x`–`8x`), paused single-frame stepping across `replay.frames` (including clamping and duplicate/empty frame boundaries), playing ±2 s jumping, and seconds formatting, and confirm `npm --prefix ynwa-app test` fails
- [x] 3.3 Green: implement `ynwa-app/dev-replay/controller.ts` and confirm `npm --prefix ynwa-app test` passes
- [x] 3.4 Implement `ynwa-app/dev-replay/main.ts` (reading `#replay-data` JSON, reusing `computePitchSize`, `sampleReplayAt`, and `renderMatch` from `../src/match/`, rendering only the 2D pitch and minimal control bar with `Space`/button play-pause-replay, scrubber, `Left`/`Right` step/jump, `0.25x`–`8x` speed, seconds clock, and `Cues` toggle off by default) and `ynwa-app/dev-replay/vite.config.ts` (`build.lib` IIFE output to `../dist-replay/replay-viewer.iife.js`)
- [x] 3.5 Verify `npm --prefix ynwa-app run check`, `npm --prefix ynwa-app run build:replay-viewer`, and `npm --prefix ynwa-app run build` (confirming `dist-replay/replay-viewer.iife.js` is produced and production `dist/` contains no `dev-replay` code)

## 4. Self-contained HTML launcher (`tools/replay.sh`)

- [x] 4.1 Rewrite `tools/replay.sh` to validate the input `.jsonl` path, rebuild `ynwa-app/dist-replay/replay-viewer.iife.js` when missing or stale relative to `ynwa-app/src/match/` and `ynwa-app/dev-replay/`, run `ynwa-replay`, safely escape `</` in embedded JSON, write `ynwa-replay-<basename>.html` to a browser-readable directory (`/tmp`, or `$HOME/Downloads`/`$HOME` for snap-confined default browsers), print its path, launch `xdg-open`, and exit immediately
- [x] 4.2 Smoke-test `tools/replay.sh` error handling on a missing file and verify standalone HTML generation against a real recorded scenario `.jsonl`

## 5. Full verification

- [x] 5.1 Run Rust verification: `cargo test --workspace`, `cargo clippy --workspace --all-targets`, and `cargo fmt --check`
- [x] 5.2 Run frontend verification: `npm --prefix ynwa-app run check`, `npm --prefix ynwa-app test`, `npx --prefix ynwa-app vitest bench --run --reporter=verbose` (comparing against baseline from 1.1), `npm --prefix ynwa-app run build:replay-viewer`, and `npm --prefix ynwa-app run test:e2e`

