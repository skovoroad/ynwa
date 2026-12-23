# Proposal

## Why

Currently, `FsTeamService::get_team` and `save_team` pass `play_positions` and `set_piece_positions` through as raw string maps without validating key completeness, `A1..Z40` grid cell syntax, or `"on_ball"` taker invariants; those checks only run when starting a match (`FootballWorldBuilder`). Validating tactical positions at both boundaries — in the Rust application service (`get_team`/`save_team`) and at load time in the desktop frontend (`EditorScreen`) — protects all future clients (Tauri, web SPA, HTTP CRUD) and guarantees the Team Editor fails fast on corrupted team data instead of masking errors during rendering.

## What Changes

- Validate tactical positions in `ynwa-app-service` (`FsTeamService::get_team` and `save_team`) using the football engine's canonical rules (`PLAY_POSITION_KEYS`, `SET_PIECE_KEYS`, `ON_BALL_REQUIRED_KEYS`, and `26×40` single `GridCell` bounds `A1..Z40`):
  - `get_team` rejects corrupted/incomplete tactical positions loaded from storage with `Err(ServiceError::Storage(...))`.
  - `save_team` rejects invalid tactical position payloads from callers with `Err(ServiceError::InvalidInput(...))` before writing to disk.
- Validate tactical positions at load time on the frontend (`validateTeamPositions` in `ynwa-app/src/editor/`), invoked immediately after `getTeam(teamId)` in `EditorScreen.svelte`:
  - Rejects missing play/set-piece keys, malformed/out-of-bounds cells, `"on_ball"` on `opp` keys, or `!= 1` `"on_ball"` takers on any `own` key, surfacing the existing styled `EditorErrorModal` (load error → closing returns to the Home screen) instead of rendering with silent fallbacks.
- Keep canvas rendering and `TacticalPitchPane` free of silent drawing fallbacks.

## Capabilities

### New Capabilities
<!-- None; this change extends the existing desktop-app capability. -->

### Modified Capabilities
- `desktop-app`:
  - Add requirement **Boundary Validation of Team Tactical Positions** with scenarios:
    - *Backend `get_team` rejects corrupted or incomplete tactical positions as storage errors*
    - *Backend `save_team` rejects invalid tactical position payloads as invalid-input errors*
    - *Frontend editor validates loaded tactical positions at load time and surfaces a load error modal on failure*

## Impact

- `ynwa-app-service` (`src/lib.rs`, `src/fs_team_service_tests.rs`): adds tactical position validation on `get_team` and `save_team` (reusing `ynwa-football` constants and `ynwa-core` grid cell parsing).
- `ynwa-app` (`src/editor/pitchModel.ts` or `src/editor/positionValidation.ts`, `EditorScreen.svelte`, unit tests, and Playwright E2E test): adds load-time validation after `getTeam`.
- `openspec/specs/desktop-app/spec.md` (updated via delta spec upon sync/archive).

