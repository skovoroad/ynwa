# Design

## Context

After `decision-state-enum`, `PlayerState::decision` uses the explicit `DecisionState` enum (`Idle`, `Requested`, `Pending(Decision)`, `Active(Decision)`), `PlayerReactionSystem` is a no-op in `Setup(_)`, and `DecisionSystem` dispatches on `DecisionState::Requested`. However, `ScriptedDecisionMaker` still returns `Err(RuntimeError)` in `Setup(_)`, and `context.game` / `core.lua` / `stdlib.lua` do not yet expose setup stage or set-piece dispatch. See `proposal.md` for motivation.

## Goals / Non-Goals

**Goals:**
- Enable single-shot scripted decision execution in `GameStage::Setup(_)` whenever a sport manager sets `DecisionState::Requested`.
- Expose `stage` and `restart_team` in `context.game` and dispatch `team_has_set_piece` / `opponent_has_set_piece` in `stdlib.lua` with safe built-in defaults.
- Stay completely non-breaking for existing teams, `tactical.toml` files, and `ynwa-football` set pieces.

**Non-Goals:**
- Switching `"throw in"` from `tactical.toml` to scripted handlers (handled by `floating-throw-in-handlers`).
- Rejecting `Decision::Kick` during `Setup(_)` (handled by `reject-setup-kick-decisions`).
- Engine taker fallback or defensive clearance push-out (handled by `floating-set-piece-taker-fallback` and `set-piece-defensive-clearance`).

## Decisions

### 1. Reuse `Setup(_)` and `DecisionState::Requested` without new stage variants or flags

`DecisionSystem::update` handles `DecisionState::Requested` identically in `Play` and `Setup(_)` (transitioning `Requested -> Pending(display_decision)`).

Rationale: `FootballGameManager` assigns `Pending(d)` for fixed set pieces and leaves `Idle` on transition/error ticks, so `DecisionMaker` runs in `Setup(_)` only when the manager explicitly sets `DecisionState::Requested` (introduced for `"throw in"` in `floating-throw-in-handlers`).

### 2. Extend `context.game` with `stage` and `restart_team`

In `ScriptedDecisionMaker` (`ynwa-core/src/systems/decision/scripted_decision_maker.rs`), remove the `Setup(_)` error gate and add `stage` (`"play"` | `"setup"`) and `restart_team` (`"A"` | `"B"` | `null`) to `context.game`.

Rationale: `core.lua` wraps these into internal `is_setup_stage()` and `restart_team()`, keeping Layer 2 (`stdlib.lua`) free of direct `context` access.

### 3. Built-in set-piece defaults in `stdlib.lua`

In `make_decision()`, when `is_setup_stage()` is `true`, classify state as `"team_has_set_piece"` if `restart_team() == my_team_name()` else `"opponent_has_set_piece"`, and fall back to `run_to_attack_position` / `run_to_defence_position` when neither `player_play` nor `team_play` defines the handler.

Rationale: existing and minimal teams never error during `Setup(_)` even if they omit set-piece handlers.

## Risks / Trade-offs

- [Existing unit test asserting `DecisionSystem` skips `DecisionMaker` in `Setup`] Any `decision_system` or `scripted_decision_maker` unit test that asserts `Setup(_)` returns an error or skips `DecisionMaker` when the player is in `DecisionState::Requested` must be updated to match the new contract. → Covered in `tasks.md`.

## Migration Plan

None (strictly additive until `floating-throw-in-handlers` delegates `"throw in"` to scripts).

## Test strategy

| Test | Boundary / edge case | Traces to |
|---|---|---|
| `ynwa-core` (`decision_system` tests) | `Setup(_)` with the player in `DecisionState::Requested` invokes `DecisionMaker`, flips `Team::B` output to Display Orientation, transitions to `DecisionState::Pending(display_decision)`, and does not re-invoke on subsequent ticks while `Pending(_)`/`Active(_)` | `core-simulation` / `Scripted setup decision invocation when manager requests a decision` |
| `ynwa-core` (`scripted_decision_maker` tests) | `ScriptedDecisionMaker` succeeds in `Setup(_)` and serializes `context.game.stage` (`"play"` / `"setup"`) and `context.game.restart_team` (`"A"` / `"B"` / `null`) | `scripting-and-protocols` / `Lua VM Lifecycle and Stage Gating`, `Per-Decision context JSON Schema and Semantics` |
| `ynwa-script-tests/tests/dispatch_tests.rs` | `make_decision()` in `Setup` dispatches `team_has_set_piece` vs `opponent_has_set_piece` with priority `player_play -> team_play -> built-in default` for both `Team::A` and `Team::B` | `scripting-and-protocols` / `Setup stage dispatch and built-in set-piece defaults` |

