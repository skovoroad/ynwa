# Proposal

## Why

With the Tauri desktop application (`ynwa-app`) covering interactive play and team editing, and `ynwa-simulator` covering headless match simulation and `.jsonl` recording, the legacy `macroquad` desktop client (`ynwa-player`, ~3,355 LOC) has lost almost all of its purpose. Its sole remaining use case is visual inspection of recorded `.jsonl` runs (integration-test scenarios, simulator matches, and tournament matches), which does not need live simulation, scores, match statistics, goal celebrations, or a second 2D pitch renderer.

## What Changes

- **BREAKING** Remove the `ynwa-player` crate (and the `macroquad` dependency from the Rust workspace) along with `tools/record_game.sh`.
- Rename the `ynwa-simulator` workspace crate to `ynwa-utils` while preserving its `ynwa-simulator` binary unchanged and adding a second binary, `ynwa-replay`, that reads a `.jsonl` `Record` (including truncated crash-recovery prefixes), re-simulates physics via `create_football_replay_world`, projects it through `ReplaySampler` at `60 Hz` by default, and writes a `MatchReplay` JSON payload.
- Add an isolated dev-only browser replay viewer in `ynwa-app/dev-replay/` (outside `ynwa-app/src/`, excluded from `dist/` and Tauri bundles, but type-checked with `ynwa-app`) that reuses `ynwa-app/src/match/*` directly to render the pitch, players, ball, and optional cues, with minimal playback controls (play/pause/replay, timeline scrubber, single-frame/jump stepping, `0.25x`–`8x` speed selector, elapsed/duration clock, cues toggle) and no score, statistics, or goal celebrations.
- Update `tools/replay.sh` to rebuild `ynwa-app/dist-replay/replay-viewer.iife.js` when stale, convert the input `.jsonl` with `ynwa-replay`, assemble a self-contained `/tmp/ynwa-replay-<name>.html`, print its path, and open it in the default browser via `xdg-open` without leaving a background server running.
- Add `/ynwa-app/dist-replay` to `.gitignore`.

## Capabilities

### New Capabilities

- `replay-viewer`: Headless `.jsonl`-to-`MatchReplay` projection CLI (`ynwa-replay`), dev-only browser pitch viewer (`ynwa-app/dev-replay/`) reusing `ynwa-app/src/match/*`, and self-contained HTML launcher (`tools/replay.sh`).
  - Added scenarios:
    - `CLI flag validation and stdout/file JSON output`
    - `Projecting a recorded run to 60 Hz MatchReplay with cues`
    - `Recovering step count for a truncated recording without footer`
    - `Standalone dev-replay bundle reuses src/match renderer outside production app`
    - `Minimal playback controls, scrubbing, stepping, speed, and cues toggle`
    - `Linear playback speed without hidden Setup acceleration`
    - `Self-contained HTML generation and browser launch via tools/replay.sh`

### Modified Capabilities

- `player-client`: **BREAKING** Remove all 13 requirements (and their scenarios) for the retired `macroquad` desktop client `ynwa-player` (`CLI Modes, Flag Validation, and Recording Paths`, `Simulation Pacing and Keyboard Controls`, `Replay Seek`, `Setup-Stage Accelerated Pacing`, `Top-Down 2D Field Projection and Pitch/Zone Rendering`, `Pixel-Art Player Sprites and Ball Rendering`, `Contest Winner Feedback Selection`, `Contest Winner Feedback Appearance`, `Ball Control Sector Overlay Rendering`, `Right-Hand Control Panel and Replay Events Panel`, `Goal Celebration Pause`, `Goal Feedback Selection`, `Goal Feedback Appearance`).
- `architecture`: Update `Acyclic Workspace Crate Dependency Graph` and `Sport, Storage, and UI Isolation of Core Engine` to remove `ynwa-player`, rename the `ynwa-simulator` crate to `ynwa-utils` (hosting `ynwa-simulator` and `ynwa-replay`), and reflect that desktop visualization lives in `ynwa-app`.
  - Modified scenarios:
    - `Prohibiting reverse and cross-layer dependencies` (updated crate topology: `ynwa-utils` replaces `ynwa-simulator`, `ynwa-player` removed)

## Impact

- **Rust workspace**: `Cargo.toml`, `Cargo.lock` (`macroquad` removed), `ynwa-player/` deleted, `ynwa-simulator/` moved/renamed to `ynwa-utils/` (`Cargo.toml` package name `ynwa-utils`, binaries `ynwa-simulator` and `ynwa-replay`, `serde_json` moved from `[dev-dependencies]` to `[dependencies]`).
- **Frontend (`ynwa-app/`)**: new isolated `ynwa-app/dev-replay/` directory (`main.ts`, `controller.ts`, `controller.test.ts`, `vite.config.ts`), `ynwa-app/tsconfig.json` updated to include `dev-replay/**/*.ts`, `ynwa-app/package.json` script `build:replay-viewer`, `.gitignore` updated with `/ynwa-app/dist-replay`. Zero changes to `ynwa-app/src/`, `ynwa-app/src-tauri/`, or `ynwa-app-service/`.
- **Tooling**: `tools/record_game.sh` deleted, `tools/replay.sh` rewritten. `tools/run_tournament.sh` and `tools/tournament.py` remain unaffected because they build/invoke `--bin ynwa-simulator`.

