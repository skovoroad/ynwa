# Proposal

## Why

During `Setup(reason)` restarts — both scripted floating set pieces (`"throw in"`, and future `"free kick"`) and fixed set pieces (`"corner"`, `"kick off"`, `"goal kick"`) — a defending player's script or `tactical.toml` position can place them illegally close to the restart spot, causing unfair tick-1 steals or accidental overlaps. Enforcing a uniform geometric defensive clearance rule inside `FootballGameManager` parameterized by set-piece reason (`clearance_radius(reason)`) guarantees fair restarts across all current and future set pieces without leaking football rules into `ynwa-core`.

## What Changes

- Update `FootballGameManager` (`ynwa-football`) to enforce defensive clearance on every `Setup(reason)` tick whenever `restart_team == Some(team)` using a per-reason clearance radius table (`"throw in"` -> `2.0` m; `"corner"`, `"kick off"`, `"goal kick"` -> `9.15` m; extensible to future `"free kick"` -> `9.15` m) around `restart_position.unwrap_or(ball.initial_position)`:
  - For every defending player (`player_team != team`), if `current_decision` is `Run(target)` resolving to `< R_min` from the restart spot, or `Stop` with `player_pos` `< R_min` from the restart spot, rewrite `current_decision` to `Run(Point(pushed))` at distance `R_min` from the restart spot (clamped to `[0, W] x [0, L]`, with fallbacks for coincident points and corner clamping), reset `is_ready = false`, `decision_processed = false`, `needs_decision = false`, and emit `DecisionAssigned { reason: None }`.
- Update `football-rules` (`FootballGameManager Setup Orchestration and Readiness Transition` — adds `Defensive clearance push-out during set pieces` scenario covering all set-piece reasons).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `football-rules`:
  - `FootballGameManager Setup Orchestration and Readiness Transition`: enforces per-reason `R_min` defensive push-out (`2.0` m for `"throw in"`, `9.15` m for `"corner"`, `"kick off"`, `"goal kick"`) during `Setup(reason)` whenever `restart_team` is set (adds `Defensive clearance push-out during set pieces` scenario).

## Impact

- `ynwa-football/src/game_manager.rs` and `ynwa-football/src/tests/game_manager_tests.rs`.
- Existing `teams/*/tactical.toml` and `ynwa-integration-testing/scenarios/{kick_off,corner,goal_kick}_*` may need minor position adjustments if any defending fixture currently stands within `9.15` m of the restart spot.
- No `ynwa-core` or `ynwa-scripts` changes.
- Depends on `floating-throw-in-handlers` (independent of `floating-set-piece-taker-fallback`).
