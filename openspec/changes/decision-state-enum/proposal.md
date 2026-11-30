# Proposal

## Why

`PlayerState` currently encodes a player's decision lifecycle with three separate fields (`current_decision: Option<Decision>`, `decision_processed: bool`, `needs_decision: bool`), allowing invalid and ambiguous combinations (such as `current_decision == None` with `decision_processed == true`, or `current_decision == Some(...)` with `decision_processed == false` and `needs_decision == true`). In `GameStage::Setup(_)`, `PlayerReactionSystem` also infers `needs_decision = current_decision.is_none()`, conflating stage-transition ticks, manager error paths (`Setup("bogus")`), and intentional script delegation. Replacing those three fields with a single `DecisionState` enum makes invalid states unrepresentable and establishes an explicit, stage-safe coordination contract before scripted set pieces and `GameStage::Restart(_)` land.

## What Changes

- **BREAKING (internal `ynwa-core` API)**: Replace `PlayerState::{current_decision, decision_processed, needs_decision}` with a single `decision: DecisionState` field (plus a convenience `current_decision(&self) -> Option<&Decision>` accessor):
  - `DecisionState::Idle` — no decision and no script call requested.
  - `DecisionState::Requested` — waiting for `DecisionSystem` to invoke `DecisionMaker`.
  - `DecisionState::Pending(Decision)` — decision assigned (by manager or `DecisionSystem`), waiting for `ActionSystem` to apply it once.
  - `DecisionState::Active(Decision)` — decision applied by `ActionSystem` and currently executing.
- Update core simulation systems and `ReplayDriver`:
  - `Game::new` / `Game::with_stage`: initialize players to `DecisionState::Idle` in `Setup(_)` and `DecisionState::Requested` in `Play`.
  - `PlayerReactionSystem`: no-op in `Setup(_)` (never mutates `decision`); in `Play`, transitions `Idle` or `Active(_)` to `Requested` when `timestamp - last_decision_time >= interval`.
  - `BallPossessionSystem`: on possession change, transitions all players to `DecisionState::Requested`.
  - `DecisionSystem`: single exhaustive `match` on `player_state.decision` — `Active(d) | Pending(d)` runs `< 0.5` m arrival check (`-> Pending(Stop)`), `Requested` invokes `DecisionMaker` (`Ok -> Pending(display_d)`, `Err -> Idle` or `Pending(err_d)`), and `Idle` is a no-op.
  - `ActionSystem`: consumes `Pending(d)` once and transitions it to `Active(d)`; ignores all other variants.
  - `ReplayDriver`: maps `DecisionsReset -> Idle`, `PossessionChange -> Requested`, `DecisionAssigned -> Pending(d) -> Active(d)`.
- Update `FootballGameManager` (`ynwa-football`):
  - `handle_event` (`Goal`, `Touchline`, `GoalLine`) resets players to `DecisionState::Idle` (preventing same-tick `DecisionSystem` interference on the transition tick).
  - `assign_setup_decisions` transitions `Idle -> Pending(d)` for valid fixed set-piece targets and leaves `Idle` on error (`unknown setup reason` / `missing region`) so `last_error` is never overwritten.
  - On `Setup -> Play` transition, sets all players to `DecisionState::Requested` (or lets `PlayerReactionSystem` schedule them on tick 1 of `Play`).
- Update `ynwa-player` UI/renderer and test suites (`ynwa-core`, `ynwa-football`, `ynwa-script-tests`, `ynwa-integration-testing`) to use `DecisionState`, adding comprehensive state-transition unit tests across every system.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `core-simulation`:
  - `Game Initialization and Partial State Merging`: players initialize with `DecisionState::Idle` in `Setup(_)` and `DecisionState::Requested` in `Play`.
  - `Player Reaction System Scheduling`: `PlayerReactionSystem` is a no-op in `Setup(_)` and transitions to `DecisionState::Requested` in `Play` when the reaction interval elapses (adds `Setup stage leaves player decision state untouched` scenario).
  - `Ball Possession Tackle Contest and Transition Side Effects`: possession change transitions all players to `DecisionState::Requested`.
  - `Decision System Arrival Check and Setup Guard`: replaces flag-based arrival/setup checks with an exhaustive `DecisionState` dispatch (`Active`/`Pending` arrival check, `Requested` invokes `DecisionMaker`, `Idle` no-op; adds `Exhaustive DecisionState transitions in DecisionSystem` scenario).
  - `Decision Maker Invocation, Orientation Flip, and Error Isolation`: `DecisionSystem` transitions `Requested -> Pending(d)` on `Ok` and `Requested -> Idle` (or `Pending(err_d)`) on `Err`.
  - `Action System Stop and Run Velocity Computation`: `ActionSystem` consumes `DecisionState::Pending(d)` once and transitions it to `DecisionState::Active(d)`.
- `football-rules`:
  - `FootballGameManager Event Transitions and Restart Assignment`: event resets set players to `DecisionState::Idle` (not `Requested`) so same-tick `DecisionSystem` does not preempt `assign_setup_decisions`.
  - `FootballGameManager Setup Orchestration and Readiness Transition`: `assign_setup_decisions` transitions `Idle -> Pending(d)` and leaves `Idle` on error without triggering `DecisionSystem`.

## Impact

- `ynwa-core`: `game.rs`, `player_reaction.rs`, `ball_possession.rs`, `decision_system.rs`, `action.rs`, `replay.rs`, and unit tests.
- `ynwa-football`: `game_manager.rs`, `test_utils.rs`, and unit/replay tests.
- `ynwa-player`: `ui.rs`, `renderer.rs` (via `player_state.current_decision()`).
- `ynwa-script-tests` and `ynwa-integration-testing` test helpers.
- Prerequisite for `scripted-setup-decisions`, `floating-throw-in-handlers`, `floating-set-piece-taker-fallback`, `set-piece-defensive-clearance`, `reject-setup-kick-decisions`, and `set-piece-restart-stage`.

