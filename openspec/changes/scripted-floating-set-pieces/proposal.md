# Proposal

## Why

Fixed grid cells in `tactical.toml` work well for fixed-point restarts (`kick off`, `goal kick`, `corner`), but break down for floating set pieces (`throw in` today, and future `free kick` / `indirect free kick`) where the ball can stop anywhere on the pitch. Currently, `throw in` requires 8 coarse keys per player in `tactical.toml` yet still places players far from the actual restart spot. Moving floating set pieces to optional Lua handlers with sensible defaults, automatic taker fallback, and engine-enforced defensive clearance balances ease of use with full tactical control.

## What Changes

- **BREAKING**: Remove the 8 `"throw in ..."` keys from mandatory `SET_PIECE_KEYS` and `ON_BALL_REQUIRED_KEYS` in `ynwa-football`, leaving the 8 fixed set-piece keys (`kick off`, `goal kick`, `corner`) in `tactical.toml`. Remove `"throw in ..."` entries from all team and test-scenario `tactical.toml` files.
- Allow `DecisionSystem` and `ScriptedDecisionMaker` (`ynwa-core`) to invoke Lua scripts once per player during `GameStage::Setup(_)` when `FootballGameManager` leaves `current_decision = None`, and reject `Decision::Kick` during `Setup(_)` by recording `last_error` and falling back to `Decision::Stop`.
- Extend per-tick `context.game` JSON with `stage` (`"play"` | `"setup"`) and `restart_team` (`"A"` | `"B"` | `null`), expose internal `is_setup_stage()` and `restart_team()` in `core.lua`, and dispatch `"team_has_set_piece"` / `"opponent_has_set_piece"` in `stdlib.lua`'s `make_decision()` with built-in fallbacks (`run_to_attack_position` / `run_to_defence_position`).
- Update `FootballGameManager` (`ynwa-football`) for floating set pieces (`"throw in"`):
  - Clamp `Touchline` `restart_position` onto the pitch boundary (`[0, W] x [0, L]`).
  - Leave initial `current_decision = None` so `DecisionSystem` invokes player scripts.
  - Enforce defensive clearance (`R_min = 2.0` m for `"throw in"`) by geometrically pushing defending players' targets (or `Stop` positions) out to `R_min` from `restart_position`, preventing both opponent-on-ball exploits and accidental overlaps with default `defence` positions.
  - Run an extra setup pass if all players are ready and no player of `restart_team` is within `1.0` m of `restart_position`: assign `Run(Point(restart_position))` to the closest player of `restart_team` (no goalkeeper exclusion) and hold `Setup` until they arrive.
- Add explicit `team_has_set_piece` and `opponent_has_set_piece` handlers to `team_play` and `goalkeeper_play` in all existing teams under `teams/` and in `context/user-docs/template/preamble.lua`.

## Capabilities

### New Capabilities
<!-- None -->

### Modified Capabilities
- `core-simulation`: Modify `Decision System Arrival Check and Setup Guard` so `DecisionSystem` invokes `DecisionMaker` in `Setup(_)` when `needs_decision == true` and rejects `Decision::Kick` in `Setup(_)` with `Stop` fallback:
  - Modifies: `Decision System Arrival Check and Setup Guard`
  - Adds scenarios: `Scripted setup decision invocation when manager leaves decision unset`, `Kick decision rejected during Setup with Stop fallback`
- `scripting-and-protocols`: Modify `Lua VM Lifecycle and Stage Gating`, `Per-Decision context JSON Schema and Semantics`, and `Engine Preamble Layer Boundaries (Layers 1 and 2)` to support `Setup(_)` execution, `context.game.{stage, restart_team}`, internal `core.lua` helpers, and `team_has_set_piece` / `opponent_has_set_piece` dispatch with built-in defaults:
  - Modifies: `Exact context fields, display_notation, and kick ownership retention`, `Layer 1 core.lua function catalog`, `Layer 2 stdlib.lua utilities, actions, and make_decision() dispatch`
  - Adds scenario: `Setup stage dispatch and built-in set-piece defaults`
- `football-rules`: Modify `Mandatory 16 Set-Piece Keys and on_ball Role Validation` (now 8 fixed keys), `FootballGameManager Event Transitions and Restart Assignment` (touchline clamping), and `FootballGameManager Setup Orchestration and Readiness Transition` (floating set-piece delegation, defensive push-out, extra taker pass):
  - Modifies: `Exact catalog of 16 mandatory set-piece keys` -> `Exact catalog of 8 mandatory fixed set-piece keys`, `Restart parameters for Goal, Touchline, Goal Kick, and Corner`, `Perspective-aware set-piece key resolution and Play transition`
  - Adds scenarios: `Floating set-piece extra pass assigns closest attacking player when none is on the ball`, `Defensive clearance push-out during floating set pieces`

## Impact

- `ynwa-core`: `DecisionSystem` (`decision_system.rs`), `ScriptedDecisionMaker` (`scripted_decision_maker.rs`), and unit tests.
- `ynwa-football`: `SET_PIECE_KEYS` / `ON_BALL_REQUIRED_KEYS` (`lib.rs`), `FootballGameManager` (`game_manager.rs`), and test fixtures/tests (`test_utils.rs`, `game_manager_tests.rs`, `journal_integration_tests.rs`).
- `ynwa-scripts/preambles/`: `core.lua`, `stdlib.lua`.
- `ynwa-script-tests`: `dispatch_tests.rs`, `scenarios/*/teams/**/tactical.toml`.
- `teams/` (`team_a`, `team_b`, `team_c`, `team_d`, `deepseekv4`, `hydrogen`) and `context/user-docs/template/`: `tactical.toml` and `preamble.lua`.
- Depends conceptually on `stdlib-position-helpers` for authoring custom relative positioning in user scripts, though engine mechanics work independently with default handlers.

