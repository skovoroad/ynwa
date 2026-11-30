# Design

## Context

In the 6-system live pipeline (`FootballGameManager -> PlayerReactionSystem -> BallPossessionSystem -> DecisionSystem -> ActionSystem -> PhysicsSystem`), `PlayerReactionSystem` already sets `needs_decision = current_decision.is_none()` in `GameStage::Setup(_)`. However, `DecisionSystem` short-circuits in `Setup(_)` before consulting `DecisionMaker`, and `ScriptedDecisionMaker` returns `Err(RuntimeError)` in `Setup(_)`. See `proposal.md` for motivation.

## Goals / Non-Goals

**Goals:**
- Enable single-shot scripted decision execution in `GameStage::Setup(_)` whenever a sport manager leaves `current_decision == None`.
- Expose `stage` and `restart_team` in `context.game` and dispatch `team_has_set_piece` / `opponent_has_set_piece` in `stdlib.lua` with safe built-in defaults.
- Stay completely non-breaking for existing teams, `tactical.toml` files, and `ynwa-football` set pieces.

**Non-Goals:**
- Switching `"throw in"` from `tactical.toml` to scripted handlers (handled by `floating-throw-in-handlers`).
- Rejecting `Decision::Kick` during `Setup(_)` (handled by `reject-setup-kick-decisions`).
- Engine taker fallback or defensive clearance push-out (handled by `floating-set-piece-taker-fallback` and `set-piece-defensive-clearance`).

## Decisions

### 1. Reuse `Setup(_)` and `needs_decision` without new stage variants or flags

Remove the early `if is_setup { needs_decision = false; continue; }` guard in `DecisionSystem::update` (`ynwa-core/src/systems/decision/decision_system.rs`) so that when `needs_decision == true`, `DecisionSystem` calls `DecisionMaker` identically in `Play` and `Setup(_)`.

Rationale: when `FootballGameManager` assigns fixed set-piece decisions, `current_decision` is `Some(...)`, so `PlayerReactionSystem` sets `needs_decision = false` and `DecisionMaker` is never called. When a manager leaves `current_decision = None`, `PlayerReactionSystem` sets `needs_decision = true`, `DecisionSystem` invokes `DecisionMaker` once, stores `Some(...)`, and clears `needs_decision = false`.

### 2. Extend `context.game` with `stage` and `restart_team`

In `ScriptedDecisionMaker` (`ynwa-core/src/systems/decision/scripted_decision_maker.rs`), remove the `Setup(_)` error gate and add `stage` (`"play"` | `"setup"`) and `restart_team` (`"A"` | `"B"` | `null`) to `context.game`.

Rationale: `core.lua` wraps these into internal `is_setup_stage()` and `restart_team()`, keeping Layer 2 (`stdlib.lua`) free of direct `context` access.

### 3. Built-in set-piece defaults in `stdlib.lua`

In `make_decision()`, when `is_setup_stage()` is `true`, classify state as `"team_has_set_piece"` if `restart_team() == my_team_name()` else `"opponent_has_set_piece"`, and fall back to `run_to_attack_position` / `run_to_defence_position` when neither `player_play` nor `team_play` defines the handler.

Rationale: existing and minimal teams never error during `Setup(_)` even if they omit set-piece handlers.

## Risks / Trade-offs

- [Existing unit test asserting `DecisionSystem` skips `DecisionMaker` in `Setup`] Any `decision_system` or `scripted_decision_maker` unit test that asserts `Setup(_)` returns an error or skips `DecisionMaker` when `needs_decision == true` must be updated to match the new contract. → Covered in `tasks.md`.

## Migration Plan

None (strictly additive until `floating-throw-in-handlers` delegates `"throw in"` to scripts).

## Test strategy

| Test | Boundary / edge case | Traces to |
|---|---|---|
| `ynwa-core` (`decision_system` tests) | `Setup(_)` with `current_decision == None` and `needs_decision == true` invokes `DecisionMaker`, flips `Team::B`, clears `needs_decision`, and does not re-invoke on subsequent ticks while `current_decision == Some(...)` | `core-simulation` / `Scripted setup decision invocation when manager leaves decision unset` |
| `ynwa-core` (`scripted_decision_maker` tests) | `ScriptedDecisionMaker` succeeds in `Setup(_)` and serializes `context.game.stage` (`"play"` / `"setup"`) and `context.game.restart_team` (`"A"` / `"B"` / `null`) | `scripting-and-protocols` / `Lua VM Lifecycle and Stage Gating`, `Per-Decision context JSON Schema and Semantics` |
| `ynwa-script-tests/tests/dispatch_tests.rs` | `make_decision()` in `Setup` dispatches `team_has_set_piece` vs `opponent_has_set_piece` with priority `player_play -> team_play -> built-in default` for both `Team::A` and `Team::B` | `scripting-and-protocols` / `Setup stage dispatch and built-in set-piece defaults` |

