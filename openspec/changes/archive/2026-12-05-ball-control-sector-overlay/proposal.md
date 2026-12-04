# Proposal

## Why

Tactical ball control is computed from a geometric forward sector (`ynwa-core/src/ball_control.rs`), but the sector itself is invisible to the person watching a match. During live play and replays there is no way to see why the simulation reports `team_has_ball` versus `ball_is_free` after a kick, which makes the control model hard to verify and debug visually.

## What Changes

- Extract the free-ball sector geometry into a pure `ball_control_sector(state: &BallState) -> Option<BallControlSector>` in `ynwa-core`, so the geometry (apex, unit direction, half-angle, radius, team) has a single source of truth.
- Refactor `ball_control_team(game: &Game) -> Option<Team>` to reuse `ball_control_sector` for the free-ball case; its externally observable behavior is unchanged.
- Add a pale-gray outline of the control sector to `ynwa-player`, behind a `--show-ball-control-sector` command-line flag that is off by default (all modes: `Play`, `Record`, `Replay`), drawn from the same geometry function. The sector is drawn only when the flag is passed, the ball is free, and it has a `last_possessing_team`; no sector is drawn by default, for a possessed ball, or for a stopped ball.
- Add unit tests for the extracted geometry helper and the outline point computation, plus a spec requirement describing the overlay.

## Capabilities

### New Capabilities

<!-- None -->

### Modified Capabilities

- `player-client`: adds a requirement that `ynwa-player` renders the tactical ball-control sector as a pale-gray outline when a free moving ball has a `last_possessing_team`, and renders no sector when the ball is possessed or stationary.

## Impact

- `ynwa-core/src/ball_control.rs`: new `BallControlSector` type and `ball_control_sector` pure function; `ball_control_team` refactored to reuse it. `ball_control` is already exported from `lib.rs`.
- `ynwa-core/src/tests/ball_control_tests.rs`: unit tests for the new geometry helper; existing `ball_control_team` tests must stay green.
- `ynwa-player/src/renderer.rs`: new outline computation helper and `draw_ball_control_sector`, wired into `render_field` behind the `show_ball_control_sector` flag.
- `ynwa-player/src/cli.rs`, `ynwa-player/src/main.rs`: new `--show-ball-control-sector` boolean flag (default off) threaded from `Cli` to `render_scene`/`render_field` in all modes.
- `ynwa-player/src/renderer_tests.rs`: unit tests for the outline helper.
- `ynwa-player/src/cli_tests.rs`: tests for the new flag's default, enablement, and duplicate rejection.
- No changes to `GameState`, `BallState`, `JournalEvent`, replay/record formats, or out-of-bounds refereeing.
