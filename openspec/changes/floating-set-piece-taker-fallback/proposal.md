# Proposal

## Why

When floating set pieces (`"throw in"`, and future free kicks) are delegated to user-authored Lua scripts (`floating-throw-in-handlers`), a minimal or buggy team script may omit a taker and leave no attacking player near the ball when `Setup` finishes. Adding an engine-side fallback pass in `FootballGameManager` guarantees a taker always arrives at `restart_position` before `Setup` transitions to `Play` (or future `Restart`).

## What Changes

- Update `FootballGameManager` (`ynwa-football`) so that during a floating set piece (`"throw in"`) when `all(|p| p.is_ready)` and no player of `restart_team` is within `1.0` m (2D) of `restart_position`, it runs an extra setup pass:
  - Select the player of `restart_team` with the smallest 2D distance to `restart_position` (lowest `player_index` breaks ties, no goalkeeper exclusion).
  - Reset `is_ready = false`, assign `current_decision = Some(Run(Point(restart_position)))`, `decision_processed = false`, `needs_decision = false`, emit `DecisionAssigned { reason: None }`, and keep `Setup` active until that player arrives.
- Update `football-rules` (`FootballGameManager Setup Orchestration and Readiness Transition` — adds `Floating set-piece extra pass assigns closest attacking player when none is on the ball` scenario).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `football-rules`:
  - `FootballGameManager Setup Orchestration and Readiness Transition`: adds the extra setup pass for floating set pieces when all players are ready but no attacker is within `1.0` m of `restart_position` (adds `Floating set-piece extra pass assigns closest attacking player when none is on the ball` scenario).

## Impact

- `ynwa-football/src/game_manager.rs` and `ynwa-football/src/tests/game_manager_tests.rs`.
- No `ynwa-core`, `ynwa-scripts`, `teams/`, or `tactical.toml` changes.
- Depends on `floating-throw-in-handlers`.

