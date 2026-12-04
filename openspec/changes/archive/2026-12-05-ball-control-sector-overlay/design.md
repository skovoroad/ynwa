# Design

## Context

`ball_control_team` in `ynwa-core/src/ball_control.rs` computes the free-ball forward sector inline (half-angle `max_kick_deviation(50)`, radius `v² / (2 · BALL_FRICTION_DECELERATION) + 5.0` m) but returns only `Option<Team>`, so the geometry is not reusable for rendering. `ynwa-player`'s `render_field` receives `&GameConfig` and `&GameState` (not `&Game`), already maps Display Orientation via `screen_x = offset_x + x · scale` and `screen_y = offset_y + (L − z) · scale`, and already draws arcs as line segments in `draw_zones`. See `proposal.md` for motivation.

## Goals / Non-Goals

**Goals:**
- Give the sector geometry a single source of truth shared by tactical control and rendering.
- Add a pale-gray sector outline to `ynwa-player` in all modes without changing state, journal, or record formats.
- Keep `ball_control_team`'s externally observable behavior unchanged.

**Non-Goals:**
- Changing the tactical control algorithm, the sector half-angle, or the radius.
- Caching the sector in `GameState` or extending `JournalEvent`/replay formats.
- Team-colored fill, toggles, or any interactivity for the overlay.

## Decisions

### 1. Extract `BallControlSector` and `ball_control_sector(&BallState)` in `ynwa-core`

Add a plain struct and pure function in `ball_control.rs`:

- `BallControlSector { apex_x, apex_z, dir_x, dir_z, half_angle, radius, team }` (f32 fields, `half_angle` in radians, `radius` in meters).
- `pub fn ball_control_sector(state: &BallState) -> Option<BallControlSector>` returns `None` when `possessed_by.is_some()`, `last_possessing_team` is `None`, or planar speed `< 1.0` m/s; otherwise it computes apex (ball position), unit velocity direction, `half_angle = max_kick_deviation(BALL_CONTROL_REFERENCE_ACCURACY)`, and `radius = speed² / (2 · BALL_FRICTION_DECELERATION) + BALL_CONTROL_EXTRA_REACH_METERS`.
- `ball_control_team(game)` keeps its possessed-ball early return and, for the free ball, delegates geometry to `ball_control_sector` then scans only `team`'s players using the existing `proj > 0` and `proj² >= dist² · cos²(half_angle)` checks.

**Rationale:** the renderer only has `&GameState`/`&BallState`, so a `&BallState`-based function is callable from both consumers; a `&Game`-based function is not. Pure and deterministic, with no new state.

**Alternatives considered:** duplicate the formula in the renderer (rejected: drift risk, violates code-style rule 12); cache the sector in `GameState` (rejected: `GameState` is the serialized state contract for replays/checkpoints, the sector changes every physics step, and `core-simulation` already requires `ball_control_team` to be pure).

### 2. Renderer: pure field-space outline, then map to screen

Add a private `fn sector_outline(sector: &BallControlSector, segments: usize) -> Vec<(f32, f32)>` in `renderer.rs` returning a closed polyline in field meters: apex → edge at `+half_angle` → arc points → edge at `−half_angle` → back to apex. `draw_ball_control_sector` maps each point through the existing `to_screen_x`/`to_screen_y` closures and draws connected lines in pale gray (e.g. `Color::new(0.75, 0.75, 0.75, 0.6)`). It is invoked from `render_field` after `draw_corner_flags` and before `draw_players`, so the outline sits under the sprites.

**Rationale:** keeps the only non-trivial trig in one testable pure function; the draw function becomes thin glue. The existing projection already handles the screen-Y inversion, so the arc curvature renders correctly without special cases.

**Alternatives considered:** inline the trig directly in the draw function (rejected: not unit-testable, weakens the red→green discipline); put the outline polyline in `ynwa-core` (rejected: presentation concern that does not belong in the simulation core).

### 3. Reuse existing sector constants

No new magic numbers: half-angle and radius come from the existing `BALL_CONTROL_REFERENCE_ACCURACY`, `BALL_FRICTION_DECELERATION`, and `BALL_CONTROL_EXTRA_REACH_METERS` used by `ball_control_team`.

### 4. Opt-in overlay via `--show-ball-control-sector` (default off)

Add a boolean `show_ball_control_sector` to `Cli`, parsed from `--show-ball-control-sector` (rejecting duplicates like the other flags), and thread it through `render_scene` into `render_field`. `run_replay` takes the whole `Cli` instead of just the path so the flag reaches replay mode too. `draw_ball_control_sector` is called only when the flag is set.

**Rationale:** the overlay is a debugging aid; defaulting it off keeps normal viewing uncluttered. Accepting the flag in `Replay` matches the design goal of reviewing recorded control decisions.

**Alternatives considered:** a keyboard toggle (rejected: not requested, adds hidden state); an environment variable (rejected: the CLI is the project's established configuration surface).

## Test strategy

**Core (`ynwa-core/src/tests/ball_control_tests.rs`):**
- `ball_control_sector` returns `None` for a possessed ball → traces to `player-client` "No sector for a possessed ball".
- `ball_control_sector` returns `None` when `last_possessing_team` is `None` or speed `< 1.0` m/s → traces to `player-client` "No sector for a stationary or neutral free ball".
- `ball_control_sector` geometry for a free moving ball: apex equals ball position, direction equals normalized planar velocity, `half_angle == max_kick_deviation(50)`, `radius == speed² / 7 + 5.0` → traces to `player-client` "Sector drawn when the flag is passed and the ball is in flight" and to the sector definition in `core-simulation`.
- Existing `ball_control_team` tests remain green after the refactor → traces to `core-simulation` "Tactical Ball Control Team Computation" (behavior unchanged).

**Player (`ynwa-player/src/renderer_tests.rs`):**
- `sector_outline` for an axis-aligned direction (`+X`) yields apex, two edge endpoints at `±half_angle`, arc points at `radius`, and a closed polyline.
- `sector_outline` for a non-axis direction and for a specified `segments` count yields the expected point count and endpoints.
→ traces to `player-client` "Sector drawn when the flag is passed and the ball is in flight".

**CLI (`ynwa-player/src/cli_tests.rs`):**
- `--show-ball-control-sector` defaults to `false`, becomes `true` when passed, is accepted with `--replay` and `--record`, and a duplicate is rejected.
→ traces to `player-client` "Sector is hidden by default" and "Optional ball-control sector flag in every mode".

**Visual verification:** the drawing glue (`draw_ball_control_sector`, `draw_line` calls) is not unit-tested (macroquad); verify it manually via `./tools/replay.sh` against the existing `ball_control_retained_pass_team_{a,b}` scenarios, both with the flag (outline visible in flight) and without it (no outline).

## Risks / Trade-offs

- [Sector radius for hard shots can exceed the pitch size, so the outline extends off-screen] → Accepted; the outline still reflects the true control region and macroquad clips off-screen geometry. No clamping, to avoid misrepresenting the model.
- [Pale gray may be low-contrast against the green pitch] → Choose a light gray with moderate alpha; the color is defined in one place and easy to tune.
- [Renderer recomputes the sector each frame] → Accepted; the computation is nanoseconds, and caching in state was rejected in decision 1.
- [The overlay drawing itself is not unit-tested] → Mitigated by testing `sector_outline` and by visual review scenarios.

## Migration Plan

None — no persisted data, state, journal, or record format changes.

## Open Questions

None.
