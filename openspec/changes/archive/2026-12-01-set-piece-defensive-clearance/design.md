# Design

## Context

In `Setup(reason)`, defending players are positioned either by Lua scripts (`"throw in"`, and future `"free kick"`) or by `tactical.toml` (`"corner"`, `"kick off"`, `"goal kick"`). Nothing currently prevents a defender from targeting or standing illegally close to the restart spot. See `proposal.md` for motivation.

## Goals / Non-Goals

**Goals:**
- Provide a single, uniform defensive-clearance mechanism in `FootballGameManager` parameterized by set-piece reason (`clearance_radius(reason)`) that covers all current set pieces and establishes the frame for future ones (e.g., `"free kick"`).
- Guarantee that no defending player finishes `Setup(reason)` closer than `R_min` to the restart spot whenever `restart_team` is set.
- Keep all geometry and football clearance constants strictly inside `ynwa-football`.

**Non-Goals:**
- Extra taker pass when no attacker is near the ball (already implemented via `assign_floating_extra_taker`).
- Rectangular penalty-area exclusion for `"goal kick"` (uniform radial `9.15` m clearance is used here; a box exclusion can replace it later if needed).
- Enforcing clearance when `restart_team == None` (neutral initial kickoff before `set-piece-restart-stage` has no defending team).

## Decisions

### 1. Uniform per-reason radial push-out in `FootballGameManager`

Define a small lookup helper in `ynwa-football/src/game_manager.rs`:
- `"throw in"` -> `Some(2.0)`
- `"corner"` | `"kick off"` | `"goal kick"` -> `Some(9.15)`
- unknown reason -> `None`

In `FootballGameManager::update` during `Setup(reason)`, run the clearance pass immediately after `assign_setup_decisions` and before `check_player_readiness` (so fixed set-piece targets are pushed out on the same tick and any violating `Stop` defender is reset before readiness/transition checks). Whenever `restart_team == Some(team)` and `clearance_radius(reason) == Some(r_min)`, let `origin = restart_position.unwrap_or(ball.initial_position)` and inspect each defending player (`player_team != team`):
- Resolve the violating point from `player_state.current_decision()`: for `Decision::Run(target)`, the resolved 2D target point; for `Decision::Stop`, `player_state.position`.
- If `distance_2d(point, origin) < r_min`:
  - Compute unit direction `dir` along `(point - origin)`.
  - If `distance_2d(point, origin) < 1e-4` (coincident), fall back to unit direction toward the defender's own goal center.
  - Compute `pushed = clamp(origin + dir * (r_min + 0.5), [0, W] x [0, L])`. The `0.5` m margin is `ynwa_core`'s public `ARRIVAL_THRESHOLD_METERS` (the `DecisionSystem` arrival threshold); without it a player pushed to exactly `r_min` would be stopped within `0.5` m of that target, land inside the radius, and be re-pushed every tick, livelocking `Setup`.
  - If clamping near a corner leaves `distance_2d(pushed, origin) < r_min + 0.5`, fall back to `origin + unit(pitch_center - origin) * (r_min + 0.5)`.
  - Set `player_state.decision = DecisionState::Pending(Decision::Run(DecisionTarget::Point(pushed)))`, reset `is_ready = false`, and emit `JournalEvent::DecisionAssigned { reason: None }`.

Rationale: one uniform geometric pass enforces fair restarts for both scripted floating set pieces and static `tactical.toml` set pieces, prevents exploits across the board, and makes adding future set pieces (such as `"free kick"` -> `9.15` m) a single match arm.

## Risks / Trade-offs

- [One-tick delay before push-out on scripted set pieces] Because `FootballGameManager` runs before `DecisionSystem`, a violating script decision runs for 1 tick (`dt ≈ 0.02` s, `< 0.25` m) before `FootballGameManager` redirects it on the next tick. → Negligible, corrected long before arrival.
- [Existing fixtures with defenders closer than `9.15` m on `corner`/`kick off`/`goal kick`] Any existing `teams/*/tactical.toml` or `ynwa-integration-testing` scenario placing a defender within `9.15` m of a corner, kickoff center, or goal-kick spot will now have that defender pushed out. → Audit and adjust any violating test fixtures in `tasks.md`.
- [Spec overlap with `set-piece-restart-stage`] Both changes modify `FootballGameManager Setup Orchestration and Readiness Transition` in `football-rules/spec.md`. → Re-sync `specs/football-rules/spec.md` against the main spec if `set-piece-restart-stage` archives first.

## Migration Plan

None beyond adjusting any existing test fixture that places a defender closer than `9.15` m on `corner`/`kick off`/`goal kick`.

## Test strategy

| Test (in `ynwa-football/src/tests/game_manager_tests.rs`) | Boundary / edge case | Traces to |
|---|---|---|
| Parameterized defensive push-out tests by set-piece reason | `"throw in"` (`R_min = 2.0` m), `"corner"` (`9.15` m), `"kick off"` (`9.15` m around `ball.initial_position` when `restart_team = Some(_)`), `"goal kick"` (`9.15` m) — covering defender `Run` target `< R_min`, defender `Stop` `< R_min`, coincident point (own-goal fallback), corner-boundary outward ray (pitch-center fallback), and defender at `>= R_min` (untouched); pushed point at `R_min + 0.5` m | `Defensive clearance push-out during set pieces` |
| Attacking players and neutral kickoff (`restart_team == None`) are never pushed out | attacking player (`player_team == restart_team`) targeting `origin` (`0.0` m) keeps their decision untouched; `Setup("kick off")` with `restart_team == None` does not push either team | `Defensive clearance push-out during set pieces` |
