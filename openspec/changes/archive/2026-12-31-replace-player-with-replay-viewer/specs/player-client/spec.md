## REMOVED Requirements

### Requirement: CLI Modes, Flag Validation, and Recording Paths
**Reason**: The legacy `macroquad` desktop client `ynwa-player` and its `tools/record_game.sh` wrapper are superseded by `ynwa-app` (interactive play), `ynwa-simulator` (headless match recording), and `ynwa-replay` + `ynwa-app/dev-replay/` (visual inspection of `.jsonl` recordings).
**Migration**: Use `ynwa-app` for interactive matches, `ynwa-simulator` for recording `.jsonl` runs, and `./tools/replay.sh <recording.jsonl>` (backed by `ynwa-replay` and `ynwa-app/dev-replay/`) for replaying recordings.

### Requirement: Simulation Pacing and Keyboard Controls
**Reason**: `ynwa-player` is retired along with its `macroquad` window and live simulation loop.
**Migration**: Use `ynwa-app` for interactive match playback and `ynwa-app/dev-replay/` via `./tools/replay.sh` for inspecting recorded `.jsonl` runs with play/pause, scrubbing, stepping, and `0.25x`–`8x` speed controls.

### Requirement: Replay Seek
**Reason**: `ynwa-player` is retired; replay navigation is now provided by the browser dev replay viewer in `ynwa-app/dev-replay/`.
**Migration**: Use the timeline scrubber and `Left`/`Right` stepping controls in `ynwa-app/dev-replay/` via `./tools/replay.sh`.

### Requirement: Setup-Stage Accelerated Pacing
**Reason**: `ynwa-player` is retired; the dev replay viewer intentionally plays at linear `1x * speed` without hidden `Setup` speedup, while `ynwa-app` retains its own `2x` `Setup` pacing in `desktop-app`.
**Migration**: Adjust playback speed directly (`0.25x`–`8x`) in `ynwa-app/dev-replay/` or watch matches in `ynwa-app`.

### Requirement: Top-Down 2D Field Projection and Pitch/Zone Rendering
**Reason**: Maintaining a second `macroquad` 2D pitch renderer duplicates `ynwa-app/src/match/renderer2d.ts`.
**Migration**: Pitch, grid, zone, and goal rendering are unified in `ynwa-app/src/match/renderer2d.ts` and reused by `ynwa-app/dev-replay/`.

### Requirement: Pixel-Art Player Sprites and Ball Rendering
**Reason**: Maintaining a second `macroquad` sprite renderer duplicates `ynwa-app/src/match/sprites.ts`.
**Migration**: Player sprite and ball rendering are unified in `ynwa-app/src/match/sprites.ts` and reused by `ynwa-app/dev-replay/`.

### Requirement: Contest Winner Feedback Selection
**Reason**: `ynwa-player` is retired; `PossessionContest` feedback is already projected into `MatchReplay` and rendered by `ynwa-app/src/match/`.
**Migration**: Enable the `Cues` toggle in `ynwa-app` or `ynwa-app/dev-replay/` to view contest winner rings.

### Requirement: Contest Winner Feedback Appearance
**Reason**: `ynwa-player` is retired; contest ring styling is owned by `ynwa-app/src/match/renderer2d.ts`.
**Migration**: Enable the `Cues` toggle in `ynwa-app` or `ynwa-app/dev-replay/`.

### Requirement: Ball Control Sector Overlay Rendering
**Reason**: `ynwa-player` is retired and the ball-control sector debug overlay is not needed in the minimal dev replay viewer.
**Migration**: Inspect `TargetCue` and `PossessionContest` overlays in `ynwa-app/dev-replay/`, or verify ball-control behavior via `ynwa-integration-testing` scenarios (`ball_control_event` matchers).

### Requirement: Right-Hand Control Panel and Replay Events Panel
**Reason**: Scoreboard, live statistics, and the raw journal panel are not needed for visual pitch inspection of recorded runs, and `ynwa-player` is retired.
**Migration**: Inspect recorded `.jsonl` files directly for raw journal entries, use `ynwa-integration-testing` diffs for assertions, and use `ynwa-app/dev-replay/` for visual pitch inspection.

### Requirement: Goal Celebration Pause
**Reason**: `ynwa-player` is retired; goal celebration pauses are not needed in the dev replay viewer and remain owned by `ynwa-app` (`desktop-app`).
**Migration**: Watch interactive matches in `ynwa-app` for goal reactions; `ynwa-app/dev-replay/` plays continuously without celebration freezes.

### Requirement: Goal Feedback Selection
**Reason**: `ynwa-player` is retired; goal feedback is owned by `ynwa-app` (`desktop-app`).
**Migration**: Watch interactive matches in `ynwa-app`.

### Requirement: Goal Feedback Appearance
**Reason**: `ynwa-player` is retired; goal visual feedback is owned by `ynwa-app` (`desktop-app`).
**Migration**: Watch interactive matches in `ynwa-app`.

