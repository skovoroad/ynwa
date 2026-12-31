# Replay Viewer Specification

## Purpose

Defines the lightweight developer replay viewer pipeline for inspecting `.jsonl` match and integration-test recordings: the headless `ynwa-replay` CLI converter, the isolated browser pitch viewer reusing `ynwa-app/src/match/*`, and the `tools/replay.sh` self-contained HTML launcher.

## ADDED Requirements

### Requirement: Replay Projection CLI Flags and Output

`ynwa-replay` SHALL accept one positional `<recording.jsonl>` path plus optional `--out <file>` and `--sample-rate <hz=60>` flags, writing serialized `MatchReplay` JSON to `stdout` when `--out` is omitted or to the specified file path (creating parent directories if needed). It MUST reject missing input, extra positional arguments, unknown or duplicate flags, and zero or non-numeric `--sample-rate` values with an error to `stderr` and exit code `1`.

#### Scenario: CLI flag validation and stdout/file JSON output
- **WHEN** `ynwa-replay <recording.jsonl>` is invoked with default flags, with `--out <path> --sample-rate 20`, or with invalid/duplicate flags or `--sample-rate 0`
- **THEN** valid invocations write valid `MatchReplay` JSON to `stdout` or `<path>` and exit with code `0`
- **AND** invalid invocations print a descriptive error to `stderr` and exit with code `1` without creating an output file

### Requirement: Physics-Only Record Projection to MatchReplay

`ynwa-replay` SHALL read the `.jsonl` `Record`, build a physics-only replay world via `create_football_replay_world`, step it for `effective_steps` at `record.header.timestep`, and project frames and due journal entries through `ReplaySampler` at the configured `sample_rate_hz` (default `60 Hz`). When `record.footer.total_steps == 0`, it MUST recover `effective_steps = ceil(last_journal_timestamp / timestep) as u64` (`0` if the journal is empty).

#### Scenario: Projecting a recorded run to 60 Hz MatchReplay with cues
- **WHEN** `ynwa-replay` projects a completed `.jsonl` recording containing `DecisionAssigned` and `PossessionContest` journal entries at the default `60 Hz` sample rate
- **THEN** the emitted `MatchReplay` has `header.sample_rate_hz == 60`, captures frame `0` and the final state at `header.duration_ms`, and includes projected `TargetCue` and `PossessionContest` events alongside `StageChange` and `StatsSnapshot` events

#### Scenario: Recovering step count for a truncated recording without footer
- **WHEN** `ynwa-replay` projects a truncated `.jsonl` recording whose `footer.total_steps == 0` and whose last journal entry is at `timestamp > 0`
- **THEN** it steps the replay world for `ceil(last_journal_timestamp / timestep)` steps and emits a `MatchReplay` covering all recovered events

### Requirement: Isolated Dev Replay Browser Viewer

The dev replay viewer SHALL live in `ynwa-app/dev-replay/` (outside `ynwa-app/src/`), reuse `ynwa-app/src/match/*` without modifying production `src/` screens, remain excluded from the production `dist/` and Tauri bundles, and compile via Vite into a standalone `dist-replay/replay-viewer.iife.js` bundle checked by `svelte-check`. It MUST render only the 2D pitch and minimal playback controls without score, match statistics, goal celebrations, or live simulation.

#### Scenario: Standalone dev-replay bundle reuses src/match renderer outside production app
- **WHEN** the production app (`vite build`) and the dev replay viewer (`npm --prefix ynwa-app run build:replay-viewer`) are built and type-checked (`npm --prefix ynwa-app run check`)
- **THEN** `dev-replay/` passes type-checking against `ynwa-app/src/match/*`, `dist-replay/replay-viewer.iife.js` builds as a single self-contained IIFE script usable over `file://`, and production `dist/` contains no `dev-replay` code

#### Scenario: Minimal playback controls, scrubbing, stepping, speed, and cues toggle
- **WHEN** a `MatchReplay` is opened in the dev replay viewer
- **THEN** the page renders the responsive 2D pitch canvas with `Space` / button play-pause-replay, an interactive timeline scrubber, `Left` / `Right` single-frame stepping while paused (and fixed-interval jumping while playing), `-` / `+` and buttons for `0.25x`–`8x` speed, elapsed/duration time in seconds, and a `Cues` toggle checkbox (off by default)
- **AND** no scoreboard, match statistics panel, or goal/full-time celebration overlay is rendered

#### Scenario: Linear playback speed without hidden Setup acceleration
- **WHEN** playback advances across both `setup` and `play` stages at a selected speed multiplier `S` in `0.25x`–`8x`
- **THEN** elapsed playback time advances uniformly by `deltaMs * S` (clamped to `[0, duration_ms]`) without applying hidden stage-based speedup during `setup`

### Requirement: Self-Contained HTML Replay Launcher

`tools/replay.sh <recording.jsonl>` SHALL validate that the input file exists, rebuild `ynwa-app/dist-replay/replay-viewer.iife.js` only when missing or older than `ynwa-app/src/match/` or `ynwa-app/dev-replay/`, convert the recording with `ynwa-replay`, assemble a self-contained `ynwa-replay-<basename>.html` in a directory readable by the default browser (`/tmp` normally, or `$HOME/Downloads`/`$HOME` when the default browser is snap-confined) embedding the bundle and `MatchReplay` JSON, print the HTML path, open it via `xdg-open`, and exit immediately without leaving a background process running.

#### Scenario: Self-contained HTML generation and browser launch via tools/replay.sh
- **WHEN** `./tools/replay.sh <recording.jsonl>` is invoked with an existing `.jsonl` recording (from `ynwa-integration-testing`, `ynwa-simulator`, or `tools/tournament.py`)
- **THEN** it produces a standalone `ynwa-replay-<basename>.html` in a browser-readable directory readable directly via `file://`, prints its path, launches it in the browser via `xdg-open`, and exits with code `0` without leaving any server process running
- **AND** when invoked with a missing file path it prints an error and exits with a non-zero status

