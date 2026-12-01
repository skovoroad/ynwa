# Design

## Context

After `floating-throw-in-handlers`, `Setup("throw in")` delegates initial player positioning to Lua scripts (`team_has_set_piece` / `opponent_has_set_piece`). Built-in defaults in `stdlib.lua` (`run_to_attack_position`) or custom user scripts may not send any attacking player to `restart_position`. See `proposal.md` for motivation.

## Goals / Non-Goals

**Goals:**
- Guarantee that every floating set piece (`"throw in"`) finishes `Setup` with at least one player of `restart_team` within `1.0` m of `restart_position`.
- Keep the fallback strictly inside `ynwa-football` without adding new `GameStage` variants or `GameState` flags.

**Non-Goals:**
- Special-casing goalkeepers in the fallback selection (teams control goalkeeper positioning via `goalkeeper_play`).
- Defensive clearance push-out (handled by `set-piece-defensive-clearance`).

## Decisions

### 1. Single-player readiness reset inside `FootballGameManager`

When `all(|p| p.is_ready)` in a floating set piece (`restart_team == Some(team)` and `restart_position == Some(pos)`):
- Check `any(|(i, p)| team_of(i) == team && distance_2d(&p.position, &pos) <= 1.0)`.
- If true, transition to `Play` as usual.
- If false, pick the player of `team` with minimum `distance_2d(&p.position, &pos)` (lowest `player_index` breaks ties), set `is_ready = false`, `current_decision = Some(Decision::Run(DecisionTarget::Point(pos)))`, `decision_processed = false`, `needs_decision = false`, emit `JournalEvent::DecisionAssigned { reason: None }`, and stay in `Setup`.

Rationale: the other 21 players remain `Stop` + `is_ready = true`, so `Setup` waits only for the single taker and converges on the tick after arrival (`< 0.5` m <= `1.0` m).

## Risks / Trade-offs

- [Spec overlap with `floating-throw-in-handlers`, `set-piece-defensive-clearance`, and `set-piece-restart-stage`] All modify `FootballGameManager Setup Orchestration and Readiness Transition` in `football-rules/spec.md`. → `floating-throw-in-handlers` is already archived, so that precondition is met; re-sync the delta against the main spec if `set-piece-defensive-clearance` archives first. If `set-piece-restart-stage` applies first, its ready→`Restart(reason)`→`Play` flow replaces this change's direct ready→`Play` clauses, so update both scenarios and the matching tests before archiving.

## Migration Plan

None.

## Test strategy

| Test (in `ynwa-football/src/tests/game_manager_tests.rs`) | Boundary / edge case | Traces to |
|---|---|---|
| Extra pass assigns closest attacking player when none is within `1.0` m | all players `is_ready == true`, all attackers `> 1.0` m → stays in `Setup`, closest attacker gets `Run(Point(restart_position))` and `is_ready = false`, `DecisionAssigned` emitted | `Floating set-piece extra pass assigns closest attacking player when none is on the ball` |
| Lowest `player_index` tie-break in extra pass | two attacking players equidistant from `restart_position` → lower `player_index` is selected | `Floating set-piece extra pass assigns closest attacking player when none is on the ball` |
| Direct `Play` transition when an attacker is already within `1.0` m | attacking player at `<= 1.0` m and all `is_ready == true` → transitions immediately to `Play` without extra pass | `Floating set piece delegates initial positioning to DecisionSystem` |

