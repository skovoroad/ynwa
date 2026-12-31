# Design

## Context

See `proposal.md` for motivation and scope.

Three tools in the repository emit `.jsonl` `Record` files: `ynwa-integration-testing` (`~/.ynwa/scenarios/<name>.jsonl`), `ynwa-simulator` (`~/.ynwa/games/...jsonl`), and `tools/tournament.py`. Meanwhile, `ynwa-app/src/match/` (`renderer2d.ts`, `replay.ts`, `sprites.ts`, `cues.ts`, `layout.ts`) already implements a pure TypeScript + HTML5 Canvas 2D pitch renderer with zero Svelte, Tauri, or external asset dependencies, operating solely on `MatchReplay` JSON.

Constraints from `openspec/specs/architecture/spec.md` and `openspec/specs/desktop-app/spec.md`:
- `ynwa-app/src-tauri` and `ynwa-app-service` must stay free of developer `.jsonl` inspection paths and maintain Web SPA portability.
- Production `ynwa-app/src/` screens (`App.svelte`, `MatchScreen.svelte`) must not gain dev-only branches or controls.
- Workspace crates must remain strictly acyclic with clear responsibilities.

## Goals / Non-Goals

**Goals:**
- Eliminate the `ynwa-player` crate, the `macroquad` dependency, and the duplicate 2D pitch renderer.
- Consolidate standalone developer/headless CLI binaries into one workspace crate `ynwa-utils` (`ynwa-simulator` and `ynwa-replay`) without breaking existing `--bin ynwa-simulator` callers (`tools/run_tournament.sh`, `tools/tournament.py`).
- Reuse `ynwa-app/src/match/*` unmodified in an isolated dev-only browser viewer (`ynwa-app/dev-replay/`) that is type-checked and unit-tested with `ynwa-app` but excluded from production `dist/` and Tauri bundles.
- Keep the developer workflow a single command (`./tools/replay.sh <recording.jsonl>`) that opens a self-contained HTML file in the browser and exits immediately with no lingering background server.

**Non-Goals:**
- Adding file-based replay loading or dev controls to the production Tauri/Web `ynwa-app` UI.
- Preserving `ynwa-player` `Play`/`Record` modes, `tools/record_game.sh`, scoreboard, match statistics, goal celebration pauses, raw journal event log panel, or `--show-ball-control-sector`.
- Designing a shared UI controller abstraction for post-MVP in-app saved-match playback (the reusable boundary is `ynwa-app/src/match/*` and `MatchReplay`).

## Decisions

### 1. Rename `ynwa-simulator` crate to `ynwa-utils` with two binaries

Move `ynwa-simulator/` to `ynwa-utils/` (`package.name = "ynwa-utils"`) with `src/lib.rs` exposing `pub mod simulator;` and `pub mod replay;`, plus two thin binary entrypoints:
- `[[bin]] name = "ynwa-simulator"` (`src/bin/ynwa-simulator.rs`) — preserves all existing CLI flags, behavior, and `target/release/ynwa-simulator` output path.
- `[[bin]] name = "ynwa-replay"` (`src/bin/ynwa-replay.rs`) — converts `.jsonl` `Record` files into `MatchReplay` JSON.

Dependencies of `ynwa-utils`: `ynwa-core`, `ynwa-football`, `ynwa-recording`, `ynwa-replay-format`, `ynwa-repository`, `chrono`, `env_home`, `serde_json`.

*Alternatives considered:*
- Creating a separate `ynwa-replay` crate: cleaner minimal dependency set, but adds another workspace member solely for a ~100-line dev utility.
- Keeping the crate named `ynwa-simulator` with a second binary: smaller git diff, but misnames the package once it hosts a non-simulator utility.

### 2. Physics-only `Record -> MatchReplay` projection at 60 Hz default

`ynwa_utils::replay::project::project_record(record: Record, sample_rate_hz: u16) -> Result<MatchReplay, String>` keeps pure projection logic decoupled from CLI parsing and filesystem I/O:
1. Validate `sample_rate_hz > 0` and finite `timestep > 0.0`.
2. Compute `effective_steps`: use `record.footer.total_steps` when `> 0`; otherwise recover `ceil(last_journal_timestamp / timestep) as u64` (`0` if `record.journal` is empty).
3. Clone `record.journal` for cue projection and construct the physics-only replay world via `create_football_replay_world_from_state(record.header.config, record.header.initial_state, record.journal, 0)?`.
4. Initialize `ReplaySampler::new(world.game(), sample_rate_hz)` and maintain `journal_cursor = 0`.
5. For each step `0..effective_steps`:
   - `world.step(timestep)`
   - `sampler.sample(world.game())`
   - Advance `journal_cursor` across all journal entries with `entry.timestamp <= world.game().state().elapsed_time` (matching `ReplayDriver`'s due-event condition) and call `sampler.record_journal_entries(world.game(), &journal[start..journal_cursor])`.
6. Return `Ok(sampler.finish(world.game()))`.

`ynwa-replay` defaults to `--sample-rate 60` so every tick of a standard `1/60 s` integration scenario is inspectable frame-by-frame without 20 Hz downsampling loss, while `--sample-rate <hz>` remains configurable.

*Alternatives considered:*
- Fixed `20 Hz` like `LocalSimulationService`: smaller JSON, but hides single-tick transitions when debugging failing integration scenarios.

### 3. Isolated `ynwa-app/dev-replay/` viewer built as a single Vite IIFE bundle

Place the dev viewer in `ynwa-app/dev-replay/` (parallel to `ynwa-app/e2e/`, outside `ynwa-app/src/`):
- `controller.ts` — pure TypeScript playback state transitions (linear `deltaMs * speed` advancement without hidden `Setup` speedup, speed preset stepping `0.25x..8x`, paused single-frame stepping across `replay.frames`, playing ±2 s jumping, seconds formatting).
- `controller.test.ts` — Vitest unit tests (included via `ynwa-app/vite.config.ts` `test.include`).
- `main.ts` — thin DOM/Canvas 2D shell reading `MatchReplay` from `<script id="replay-data" type="application/json">`, invoking `computePitchSize`, `sampleReplayAt`, and `renderMatch` from `../src/match/`, and rendering only the pitch canvas plus a compact bottom control bar (`Play/Pause/Replay`, timeline `<input type="range">`, step/jump via `Left`/`Right`, `0.25x`–`8x` speed selector, `t / duration` seconds display, `Cues` checkbox off by default).
- `vite.config.ts` — uses Vite's built-in `build.lib` (`formats: ['iife']`, `name: 'YnwaDevReplay'`, `outDir: '../dist-replay'`) with zero extra npm dependencies.

Update `ynwa-app/tsconfig.json` to include `dev-replay/**/*.ts` so `npm --prefix ynwa-app run check` (`svelte-check`) catches any signature drift in `src/match/*`. Keep `ynwa-app/index.html` and the default `vite build` completely untouched so production `dist/` and Tauri bundles never include `dev-replay/`.

*Alternatives considered:*
- Running a `vite` dev server from `tools/replay.sh`: requires keeping a terminal process alive and complicates viewing two recordings side by side.
- Putting the viewer in root `tools/replay-viewer/`: breaks `ynwa-app/` package autonomy and requires cross-directory TS/Vite configuration.

### 4. Self-contained HTML assembly in `tools/replay.sh`

`tools/replay.sh <recording.jsonl>`:
1. Validates the input `.jsonl` file exists and resolves its absolute path.
2. Checks whether `ynwa-app/dist-replay/replay-viewer.iife.js` is missing or older than any non-test file in `ynwa-app/src/match/` or `ynwa-app/dev-replay/`; if stale, runs `npm --prefix ynwa-app run build:replay-viewer`.
3. Runs `cargo run --release --bin ynwa-replay -- "$RECORDING"` to produce `MatchReplay` JSON (escaping `</` as `<\/` before embedding inside `<script id="replay-data" type="application/json">` so arbitrary names cannot close the script tag).
4. Writes `ynwa-replay-<basename>.html` to `/tmp`, or to `$HOME/Downloads`/`$HOME` when the default `text/html` handler is a snap-confined application (snap browsers cannot read the host `/tmp`), embedding the IIFE script and JSON payload, prints the output path, launches `xdg-open "$OUT_HTML"`, and exits immediately.

## Risks / Trade-offs

- [Horizontal pitch orientation differs from vertical `ynwa-player`] -> Intentional trade-off for renderer unification; matches `ynwa-app` and `40x26` `A..Z`/`1..40` grid markings already rendered by `renderer2d.ts`.
- [No `--show-ball-control-sector` or raw 9-variant journal log in browser] -> Accepted per scope; `Cues` covers `Move`/`Launch` targets and `PossessionContest` rings, while raw `.jsonl` files and `ynwa-integration-testing` diffs cover exact journal inspection.
- [Large 60 Hz JSON for long matches (~6-10 MB)] -> Acceptable for local `file://` inspection in modern browsers; users can pass `--sample-rate 20` to `ynwa-replay` when needed.
- [First invocation after touching `src/match/` pays ~0.5 s Vite build] -> Only triggered when source files are newer than `dist-replay/replay-viewer.iife.js`; subsequent runs skip the JS build completely.
- [`xdg-open` unavailable in headless CI environments] -> Automated tests validate `ynwa-replay`, `controller.ts`, `build:replay-viewer`, and HTML generation without requiring a GUI display server.

## Test strategy

Every test below traces to a requirement/scenario in `specs/replay-viewer/spec.md` or `specs/architecture/spec.md`:

- **Rust CLI parsing (`ynwa-utils/src/replay/cli_tests.rs`)** -> traces to *Replay Projection CLI Flags and Output / CLI flag validation and stdout/file JSON output*:
  - Parameterized valid parses: positional input only (defaults `--sample-rate 60`, stdout), positional + `--out <path>`, positional + `--sample-rate 20`, flags before/after positional.
  - Parameterized invalid parses: missing positional, two positionals, unknown flag, duplicate `--out`, duplicate `--sample-rate`, missing flag value, `--sample-rate 0`, non-numeric `--sample-rate`.
- **Rust record projection (`ynwa-utils/src/replay/project_tests.rs`)** -> traces to *Physics-Only Record Projection to MatchReplay*:
  - Completed recorded run with `DecisionAssigned` (`Run`/`Kick`/`Shoot`) and `PossessionContest` entries projects to `60 Hz` `MatchReplay` with frame `0`, final frame at `duration_ms`, and expected `TargetCue`, `PossessionContest`, `StageChange`, and `StatsSnapshot` events (*Projecting a recorded run to 60 Hz MatchReplay with cues*).
  - Truncated recording with `footer.total_steps == 0` and non-empty journal computes `effective_steps = ceil(last_timestamp / timestep)` and projects through all recovered events (*Recovering step count for a truncated recording without footer*).
  - Edge cases: empty journal with `footer.total_steps == 0` yields `0` steps (single initial frame, `duration_ms == 0`); invalid `sample_rate_hz == 0` or non-positive `timestep` returns `Err`; `--out` creates missing parent directories and writes deserializable `MatchReplay` JSON.
- **Rust CLI binary integration (`ynwa-utils/tests/replay_cli.rs`)** -> traces to *Replay Projection CLI Flags and Output / CLI flag validation and stdout/file JSON output*:
  - Default stdout output parses as `MatchReplay` with `60 Hz` sample rate; `--out <nested/path> --sample-rate 20` creates parents and writes JSON; invalid invocations exit with code `1`, print an error to `stderr`, and create no output file.
- **Preserved simulator regression (`ynwa-utils/src/simulator/*_tests.rs`)** -> traces to *Acyclic Workspace Crate Dependency Graph* and `simulator-cli`:
  - All existing `ynwa-simulator` CLI and runner tests continue passing unchanged under `cargo test -p ynwa-utils`.
- **Dev replay DOM smoke (`ynwa-app/dev-replay/main.test.ts`)** -> traces to *Isolated Dev Replay Browser Viewer / Minimal playback controls, scrubbing, stepping, speed, and cues toggle*:
  - Mount from `#replay-data`, `Cues` off by default, `Space`/button play-pause-replay, scrubber updates, `Left`/`Right` stepping while paused and jumping while playing, `-`/`+` and button speed changes, and absence of score/statistics/full-time panels.
- **Frontend controller unit tests (`ynwa-app/dev-replay/controller.test.ts`)** -> traces to *Isolated Dev Replay Browser Viewer*:
  - Linear playback time advancement (`advanceLinearTime`) across both `setup` and `play` stages scales strictly by `deltaMs * speed` with clamping to `[0, duration_ms]` and zero hidden `Setup` speedup (*Linear playback speed without hidden Setup acceleration*).
  - Speed stepping (`increaseSpeed` / `decreaseSpeed`) traverses `0.25x..8x` presets and clamps at both bounds (*Minimal playback controls, scrubbing, stepping, speed, and cues toggle*).
  - Paused frame stepping (`stepFrame`) moves to the strictly previous/next frame timestamp in `replay.frames` and clamps at `0` / `duration_ms`, including duplicate-timestamp and empty-frame edge cases.
  - Playing jump (`jumpTime`) advances/rewinds by the fixed interval and clamps to `[0, duration_ms]`.
  - Seconds formatting (`formatSeconds`) formats fractional seconds cleanly (`0.0s`, `12.4s`).
- **Build isolation & verification checks** -> traces to *Standalone dev-replay bundle reuses src/match renderer outside production app* and *Self-contained HTML generation and browser launch via tools/replay.sh*:
  - `cargo test --workspace`, `cargo clippy --workspace --all-targets`, `cargo fmt --check` verify workspace compilation with `ynwa-player`/`macroquad` removed and `ynwa-utils` hosting both binaries.
  - `npm --prefix ynwa-app run check`, `npm --prefix ynwa-app test`, `npm --prefix ynwa-app run build`, `npm --prefix ynwa-app run build:replay-viewer`, `npx --prefix ynwa-app vitest bench --run --reporter=verbose`, and `npm --prefix ynwa-app run test:e2e` verify zero regressions in production `ynwa-app`, clean `dev-replay` type-checking, and standalone IIFE bundle output.
  - Smoke-check `tools/replay.sh` error handling on missing input file and HTML generation (validating `</script>` escaping and standalone file output).

