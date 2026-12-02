# Proposal

## Why

When a set piece transitions from `Setup` to `Play`, the taker immediately picks up the ball and executes their regular `i_have_ball` handler, which usually causes them to dribble away from corners, throw-ins, and kick-offs instead of putting the ball into play with a kick. Introducing a dedicated `GameStage::Restart(String)` stage and an optional `i_have_set_piece` handler (with a simple nearest-teammate pass default and non-kick fallback) enforces legal restarts without adding boolean flags to `GameState` or burdening users.

## What Changes

- Add `GameStage::Restart(String)` in `ynwa-core` between `Setup(reason)` and `Play` (no boolean flags on `GameState`).
  - `PlayerReactionSystem` and `BallPossessionSystem` are no-ops during `Restart(_)`.
  - `DecisionSystem` invokes `DecisionMaker` during `Restart(_)` only for players in `DecisionState::Requested` (the taker). If `DecisionMaker` returns a non-`Kick` decision or errors during `Restart(_)`, `DecisionSystem` records `last_error` and falls back to kicking toward the nearest teammate so the restart always completes.
- Update `FootballWorldBuilder` (`ynwa-football`) so initial `Setup("kick off")` starts with `restart_team = Some(Team::A)`, making initial kick-off a standard set piece rather than a neutral special case.
- Update `FootballGameManager` (`ynwa-football`):
  - When `Setup(reason)` completes (all players ready and taker within `1.0` m of ball), grant possession to the taker (`possessed_by = Some(taker)`, `last_possessing_team = Some(taker_team)`), set `DecisionState::Requested` only on the taker (non-`Requested` on all others), and transition to `GameStage::Restart(reason)`.
  - In `GameStage::Restart(_)`, once `possessed_by.is_none()` (the kick was executed by `ActionSystem`), set all players to `DecisionState::Requested` and transition to `GameStage::Play`.
- Extend `context.game.stage` in `ScriptedDecisionMaker` to serialize `"restart"` during `Restart(_)`, add internal `is_restart_stage()` to `core.lua`, and add `default_set_piece_kick(reason?)` (pass to nearest teammate) plus `"i_have_set_piece"` dispatch in `stdlib.lua` (`player_play` -> `team_play` -> `default_set_piece_kick`).
- Add explicit `i_have_set_piece` handlers to `team_play` (`default_set_piece_kick`) and `goalkeeper_play` (`default_goalkeeper_with_ball`) across all teams in `teams/` and in `context/user-docs/template/preamble.lua`.
- Update `GameStage` match arms in `ynwa-player` (`main.rs` and UI display) to handle `GameStage::Restart(reason)`.

## Capabilities

### New Capabilities
<!-- None -->

### Modified Capabilities
- `core-simulation`: Add `GameStage::Restart(_)` handling to `Player Reaction System Scheduling`, `Ball Possession Candidate Selection and Cooldown`, and `Decision System Arrival Check and Setup Guard`:
  - Adds scenarios: `Reaction and possession systems are inactive during Restart`, `Restart stage executes only taker decision and falls back to nearest-teammate pass on non-Kick or error`
- `football-rules`: Update `FootballWorldBuilder vs create_football_world Error Policy` (initial kick-off sets `restart_team = Some(Team::A)`) and `FootballGameManager Setup Orchestration and Readiness Transition` (`Setup -> Restart -> Play`):
  - Modifies: `Strict builder failure vs playable fallback`, `Perspective-aware set-piece key resolution and Play transition`
  - Adds scenarios: `Initial kick-off assigns restart_team to Team A`, `Setup transitions through Restart stage before Play`
- `scripting-and-protocols`: Extend `Per-Decision context JSON Schema and Semantics` (`stage: "restart"`) and `Engine Preamble Layer Boundaries (Layers 1 and 2)` (`is_restart_stage()`, `default_set_piece_kick(reason?)`, `i_have_set_piece` dispatch):
  - Modifies: `Layer 1 core.lua function catalog`, `Layer 2 stdlib.lua utilities, actions, and make_decision() dispatch`
  - Adds scenario: `Restart stage dispatches i_have_set_piece with nearest-teammate pass default`

## Impact

- `ynwa-core`: `GameStage` (`game.rs`), `PlayerReactionSystem`, `BallPossessionSystem`, `DecisionSystem`, `ScriptedDecisionMaker`, and tests.
- `ynwa-football`: `FootballWorldBuilder` (`lib.rs`), `FootballGameManager` (`game_manager.rs`), `replay.rs`, and tests.
- `ynwa-player`: `main.rs`, UI stage label rendering, and `ui_tests.rs`.
- `ynwa-scripts/preambles/`: `core.lua`, `stdlib.lua`.
- `teams/` and `context/user-docs/template/preamble.lua`.
- `ynwa-script-tests/tests/dispatch_tests.rs` and `stdlib_functions.rs`.

