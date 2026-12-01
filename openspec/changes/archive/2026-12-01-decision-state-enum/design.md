# Design

## Context

`PlayerState` currently tracks decision lifecycle across three independent fields (`current_decision: Option<Decision>`, `decision_processed: bool`, `needs_decision: bool`). Implementing `scripted-setup-decisions` exposed two failures caused by overloading `current_decision == None` + `PlayerReactionSystem` setting `needs_decision = current_decision.is_none()` in `Setup(_)`:
1. On a `Play -> Setup` transition tick (`Goal`), `handle_event` leaves `current_decision = None`, causing `PlayerReactionSystem` + `DecisionSystem` to preempt `assign_setup_decisions` before the next tick.
2. On manager error paths (`Setup("bogus")`), `assign_setup_decisions` sets `last_error` and leaves `current_decision = None`, causing `DecisionSystem` to run a script and overwrite `last_error = None`.

See `proposal.md` for motivation and `specs/*/spec.md` for behavioral contracts.

## Goals / Non-Goals

**Goals:**
- Replace the 3-field flag combination with a single `DecisionState` enum (`Idle`, `Requested`, `Pending(Decision)`, `Active(Decision)`) so invalid states are unrepresentable at compile time.
- Make `PlayerReactionSystem` a no-op in `Setup(_)` so the Sport Game Manager explicitly owns all `Setup` transitions (`Idle -> Pending(d)` or, in future changes, `Idle -> Requested`).
- Simplify `DecisionSystem` into one exhaustive `match` on `DecisionState` with no `previous` payload in `Requested`.
- Achieve exhaustive unit test coverage of every `DecisionState` transition across all systems.

**Non-Goals:**
- Enabling Lua scripts during `Setup(_)` (remains in `scripted-setup-decisions`, which builds directly on this enum).
- Changing `decision_reason: Option<String>` (stays a separate telemetry field on `PlayerState` because arrival `Run -> Stop` preserves `decision_reason`).
- Changing the replay journal format (`JournalEvent` variants stay identical).

## Decisions

### 1. Four-variant `DecisionState` enum without `previous` inside `Requested`

```rust
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum DecisionState {
    #[default]
    Idle,
    Requested,
    Pending(Decision),
    Active(Decision),
}
```

With convenience method on `PlayerState`:
```rust
pub fn current_decision(&self) -> Option<&Decision> {
    match &self.decision {
        DecisionState::Pending(d) | DecisionState::Active(d) => Some(d),
        DecisionState::Idle | DecisionState::Requested => None,
    }
}
```

State machine across the 6-system pipeline:
```text
  Idle --(Manager: fixed set piece)--> Pending(d) --(ActionSystem)--> Active(d)
    |                                      ^                              |
    +--(Manager: floating / Restart)--> Requested <--(Reaction/Possess)---+
                                           |
                                    (DecisionSystem)
                                     Ok  /    \ Err
                                        v      v
                                  Pending(d)  Idle
```

Rationale:
- Eliminates all invalid flag combinations (`None + processed=true`, `Pending + needs_decision=true`, forgetting `decision_processed = false`).
- `Requested` does not need `previous: Option<Decision>`: on the rare `Play` tick where a player arrives at `< 0.5` m on the exact same tick that a reaction timer elapses or possession changes, invoking `DecisionMaker` immediately is strictly better than suppressing the reaction with `Stop`. On all other `Play` and `Setup` ticks, running players are in `Active(Run(t))`, so arrival check works identically.

Alternative considered: `Requested { previous: Option<Decision> }`. Rejected — adds unnecessary state and preserves an accidental legacy priority where arrival check suppressed possession-change reactions.

### 2. `PlayerReactionSystem` is a no-op in `Setup(_)` and `FootballGameManager` explicitly owns `Setup` transitions

- `Game::new` / `Game::with_stage`: initializes players with `DecisionState::Idle` in `Setup(_)` and `DecisionState::Requested` in `Play`.
- `PlayerReactionSystem`: returns immediately in `Setup(_)`. In `Play`, when `timestamp - last_decision_time >= interval`, sets `player_state.decision = DecisionState::Requested`.
- `FootballGameManager::handle_event`: resets all players to `DecisionState::Idle` (not `Requested`).
- `FootballGameManager::assign_setup_decisions`: processes only players in `DecisionState::Idle`; assigns `Pending(d)` on success, leaves `Idle` on error.
- `FootballGameManager::update` (`Setup -> Play`): when all players are `is_ready`, transitions all players to `DecisionState::Requested` before emitting `StageChange { Play }`, so players immediately decide on the first `Play` tick without waiting for a reaction interval.

Rationale: cleanly separates "manager has not assigned yet / errored" (`Idle`) from "script should run now" (`Requested`), directly fixing both root causes discovered during `scripted-setup-decisions`.

### 3. `DecisionSystem` dispatches solely on `DecisionState`

In `DecisionSystem::update`:
- `Pending(d) | Active(d)` -> check `< 0.5` m XZ arrival for `Run(target)` -> `Pending(Decision::Stop)` + `DecisionAssigned { Stop, reason: None }`.
- `Requested` -> invoke `DecisionMaker` -> `Ok(d)` transitions to `Pending(display_d)`; `Err(e)` transitions to `Idle` (or `Pending(error_d)` from `on_error`).
- `Idle` -> no-op.

Note: `ScriptedDecisionMaker` still rejects `Setup(_)` until `scripted-setup-decisions` lands, and `FootballGameManager` never sets `Requested` during `Setup(_)` yet, so all live matches and tests remain completely green.

## Risks / Trade-offs

- [Widespread mechanical updates in tests] Tests across `ynwa-core`, `ynwa-football`, `ynwa-script-tests`, `ynwa-player`, and `ynwa-integration-testing` currently read/write `current_decision`, `decision_processed`, and `needs_decision` directly. → Mechanical, compiler-guided migration; `player_state.current_decision()` keeps read sites concise.
- [Replay lockstep] `ReplayDriver` must set `Idle` on `DecisionsReset`, `Requested` on `PossessionChange`, and `Pending(d) -> Active(d)` on `DecisionAssigned`, matching live `PlayerState::decision` at every tick boundary. → Verified by `ynwa-football` replay tests and `ynwa-integration-testing` `replay.rs`.

## Migration Plan

Pure internal refactor landed before `scripted-setup-decisions`. Follow-up changes (`scripted-setup-decisions`, `floating-throw-in-handlers`, `floating-set-piece-taker-fallback`, `set-piece-defensive-clearance`, `reject-setup-kick-decisions`, `set-piece-restart-stage`) are updated to reference `DecisionState`.

## Test strategy

| Test suite / file | Transition / boundary covered | Traces to |
|---|---|---|
| `ynwa-core` (`game_tests.rs`) | `Game::with_stage(Setup)` initializes all players to `DecisionState::Idle`; `Game::with_stage(Play)` initializes all players to `DecisionState::Requested`; `current_decision()` returns `Some` for `Pending`/`Active` and `None` for `Idle`/`Requested` | `Game Initialization and Partial State Merging` |
| `ynwa-core` (`player_reaction_tests.rs`) | Parameterized over all 4 `DecisionState` variants in `Setup(_)` -> all remain unchanged; in `Play` before interval -> `Idle`/`Active`/`Pending`/`Requested` unchanged; in `Play` at/after interval (`rate = 10, 55, 100`) -> `Idle`/`Active` transition to `Requested`, `Requested` stays `Requested` | `Player Reaction System Scheduling` |
| `ynwa-core` (`ball_possession_tests.rs`) | Possession change transitions all players from `Idle`/`Active`/`Pending`/`Requested` -> `Requested`; no possession change leaves every player's `DecisionState` unchanged | `Ball Possession Tackle Contest and Transition Side Effects` |
| `ynwa-core` (`decision_system_tests.rs`) | Exhaustive matrix: `Idle` -> stays `Idle` (no `DecisionMaker` call); `Requested` + `Ok(Run/Stop/Kick)` -> `Pending(display_d)` + `DecisionAssigned`; `Requested` + `Err` -> `Idle` (or `Pending(err_d)` from `on_error`) + `last_error`; `Active(Run)` / `Pending(Run)` at `< 0.5` m -> `Pending(Stop)` preserving `decision_reason`; `Active(Run)` at `>= 0.5` m -> stays `Active(Run)`; `Active(Stop)` / `Active(Kick)` -> stays unchanged | `Decision System Arrival Check and Setup Guard`, `Decision Maker Invocation, Orientation Flip, and Error Isolation` |
| `ynwa-core` (`action_tests.rs`) | Parameterized over all 4 `DecisionState` variants: `Pending(Stop)` -> `Active(Stop)` + `v = 0`; `Pending(Run)` -> `Active(Run)` + speed; `Pending(Kick)` -> `Active(Kick)` + ball velocity (and second tick in `Active(Kick)` does NOT re-kick); `Idle`, `Requested`, `Active(_)` -> no-op | `Action System Stop and Run Velocity Computation` |
| `ynwa-core` (`replay_tests.rs`) | `DecisionsReset` -> `Idle`, `PossessionChange` -> `Requested`, `DecisionAssigned` -> `Active(d)`; live vs replay lockstep matches `DecisionState` | `core-simulation` / replay parity |
| `ynwa-football` (`game_manager_tests.rs`, `replay_tests.rs`) | `handle_event` (`Goal`/`Touchline`/`GoalLine`) resets all players to `Idle` (and same-tick `DecisionSystem` does NOT run); `assign_setup_decisions` transitions `Idle -> Pending(Run)` and skips already `Pending`/`Active`; `Setup("bogus")` / missing region leaves `Idle` + `last_error` (preserved after `PlayerReactionSystem` + `DecisionSystem` run!); `Setup -> Play` transitions all ready players to `Requested`; `replay_reproduces_state_after_a_goal` passes with exact score `1.0` | `FootballGameManager Event Transitions and Restart Assignment`, `FootballGameManager Setup Orchestration and Readiness Transition` |
| `ynwa-integration-testing` (`runner_tests.rs`, `scenarios`, `replay`) | `player_error_fails_the_run` (`Setup("bogus")`) returns `Err`; all scenarios and `replay` lockstep pass | `FootballGameManager Setup Orchestration and Readiness Transition` |

