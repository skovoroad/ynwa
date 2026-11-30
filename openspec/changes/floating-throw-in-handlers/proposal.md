# Proposal

## Why

Fixed grid cells in `tactical.toml` work well for fixed-point restarts (`kick off`, `goal kick`, `corner`), but break down for floating set pieces (`throw in` today, and future `free kick`) where the ball can stop anywhere along the touchline. Building on `scripted-setup-decisions`, this change removes the 8 coarse `"throw in ..."` keys from `tactical.toml` and delegates throw-in positioning to Lua `team_has_set_piece` / `opponent_has_set_piece` handlers.

## What Changes

- **BREAKING**: Remove the 8 `"throw in ..."` keys from mandatory `SET_PIECE_KEYS` and `ON_BALL_REQUIRED_KEYS` in `ynwa-football`, leaving the 8 fixed set-piece keys (`kick off`, `goal kick`, `corner`) in `tactical.toml`.
- Update `FootballGameManager` (`ynwa-football`):
  - Clamp `Touchline` `restart_position` onto the pitch boundary (`[0, W] x [0, L]`).
  - Transition `DecisionState::Idle -> DecisionState::Requested` during `Setup("throw in")` so `DecisionSystem` invokes player scripts once.
- Remove `"throw in ..."` entries from all `tactical.toml` files under `teams/`, `context/user-docs/template/`, `ynwa-script-tests/scenarios/`, and `ynwa-integration-testing/scenarios/`.
- Add explicit `team_has_set_piece` (sending the closest teammate to `ball_position()`, others to attack/defence) and `opponent_has_set_piece` handlers to `team_play` and `goalkeeper_play` in `teams/`, `context/user-docs/template/preamble.lua`, and `ynwa-integration-testing/scenarios/throw_in_*` so every existing team and scenario always sends a taker to the ball without relying on an engine fallback pass.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `football-rules`:
  - Removes `Mandatory 16 Set-Piece Keys and on_ball Role Validation` and adds `Mandatory 8 Fixed Set-Piece Keys and on_ball Role Validation` (adds `Exact catalog of 8 mandatory fixed set-piece keys` scenario).
  - Modifies `FootballGameManager Event Transitions and Restart Assignment` (updates `Restart parameters for Goal, Touchline, Goal Kick, and Corner` scenario with touchline clamping).
  - Modifies `FootballGameManager Setup Orchestration and Readiness Transition` (delegates `"throw in"` initial decisions to `DecisionSystem`; updates `Perspective-aware set-piece key resolution and Play transition` and adds `Floating set piece delegates initial positioning to DecisionSystem` scenario).

## Impact

- `ynwa-football`: `lib.rs`, `game_manager.rs`, `test_utils.rs`, `game_manager_tests.rs`, `journal_integration_tests.rs`.
- `teams/`, `context/user-docs/template/`, `ynwa-script-tests/scenarios/`, `ynwa-integration-testing/scenarios/`.
- Depends on `scripted-setup-decisions`. Engine-level safeguards (`floating-set-piece-taker-fallback`, `set-piece-defensive-clearance`, `reject-setup-kick-decisions`) are tracked as separate follow-up changes.

