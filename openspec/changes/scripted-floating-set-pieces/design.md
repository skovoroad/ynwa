# Design

## Context

Fixed set pieces (`kick off`, `goal kick`, `corner`) map cleanly to grid cells in `tactical.toml`. Floating set pieces (`throw in`, and future `free kick`) can occur anywhere along the touchline or pitch, causing key explosion in `tactical.toml` and poor positioning. In the existing 6-system live pipeline (`FootballGameManager -> PlayerReactionSystem -> BallPossessionSystem -> DecisionSystem -> ActionSystem -> PhysicsSystem`), `PlayerReactionSystem` already sets `needs_decision = current_decision.is_none()` in `Setup(_)`. See `proposal.md` for motivation and `specs/*/spec.md` for behavioral contracts.

## Goals / Non-Goals

**Goals:**
- Keep fixed set pieces (`kick off`, `goal kick`, `corner`) in `tactical.toml` (reducing mandatory keys from 16 to 8).
- Delegate floating set pieces (`throw in`, extensible to future `free kick`) to optional Lua handlers `team_has_set_piece` and `opponent_has_set_piece` with safe built-in defaults (`run_to_attack_position` / `run_to_defence_position`).
- Guarantee `Setup` convergence via an extra setup pass when no attacking player ends up at the ball, and guarantee fair restarts via geometric push-out (`R_min`) for defending players.
- Keep `ynwa-core` sport-agnostic (all football rules — fixed vs floating classification, `R_min`, touchline clamping, taker fallback — stay in `ynwa-football`).

**Non-Goals:**
- Distinguishing throw-ins vs free kicks in Lua API (no `set_piece_type()` helper yet; only one floating set piece exists today).
- Special-casing goalkeepers in the engine's extra taker pass (handled in team scripts via `goalkeeper_play`).
- New `position_between` or region-getter helpers (deferred to future work; directional helpers are in `stdlib-position-helpers`).

## Decisions

1. **Reuse the existing `Setup` stage and `needs_decision` flag instead of adding a new `GameStage`**
   - *Decision*: For floating set pieces, `FootballGameManager` leaves `current_decision = None`. `PlayerReactionSystem` sets `needs_decision = true`, `DecisionSystem` calls `DecisionMaker` once, and `DecisionSystem` sets `needs_decision = false`. On subsequent `Setup` ticks, `current_decision` is `Some(...)`, so `PlayerReactionSystem` keeps `needs_decision = false` and scripts never re-run.
   - *Rationale*: Zero new stage variants or coordination flags; preserves single-pass convergence of `Setup -> Play`.

2. **Extra setup pass via single-player reset inside `FootballGameManager`**
   - *Decision*: When `all(|p| p.is_ready)` in a floating set piece (`restart_team == Some(team)`), check `any(|p| team_of(p) == team && distance_2d(p.pos, restart_pos) <= 1.0)`. If false, find the player of `team` with minimum `distance_2d(p.pos, restart_pos)` (lowest `player_index` breaks ties), set `is_ready = false`, `current_decision = Some(Run(Point(restart_pos)))`, `decision_processed = false`, `needs_decision = false`, emit `DecisionAssigned`, and stay in `Setup`.
   - *Rationale*: The other 21 players remain `Stop` + `is_ready = true`, so `Setup` naturally waits only for the single taker and transitions to `Play` on the tick after arrival (`< 0.5` m <= `1.0` m).

3. **Geometric defensive push-out in `FootballGameManager` (`R_min = 2.0` m for `"throw in"`)**
   - *Decision*: On every `Setup` tick for floating set pieces, inspect defending players (`player_team != restart_team`). If `current_decision` is `Run(target)` resolving to `< R_min` from `restart_position`, or `Stop` with `player_pos` `< R_min` from `restart_position`, rewrite `current_decision` to `Run(Point(pushed))` at distance `R_min` from `restart_position` along `(point - restart_position)` normalized (falling back to `(own_goal_center - restart_position)` if `distance < 1e-4`), clamped to `[0, W] x [0, L]`.
   - *Rationale*: Prevents both intentional exploits (sending a defender onto `ball_position()` to trigger a tick-1 tackle contest) and honest overlaps (default `run_to_defence_position()` landing near a random touchline throw-in). Lives strictly in `ynwa-football` to preserve `ynwa-core` sport-agnosticism.
   - *Edge case*: Clamping `pushed` back into `[0, W] x [0, L]` near a corner when the ray points outside the pitch could theoretically reduce distance below `R_min`; if the clamped point is still `< R_min` (e.g., ball at a corner and ray points outward), fall back to the direction toward the pitch center `(W/2, L/2)` at distance `R_min` so `distance(pushed, restart_position) >= R_min` always holds.

4. **Clamp `Touchline` `restart_position` onto the pitch boundary**
   - *Decision*: In `FootballGameManager::handle_event` for `FootballEvent::Touchline(pos, last)`, clamp `x` to `[0.0, W]` and `z` to `[0.0, L]` (`y = 0.0`).
   - *Rationale*: `check_touchline` triggers only when `x + 0.11 < 0.0` or `x - 0.11 > W`, so a ball on `x = 0.0` or `x = W` is legally in play when `Setup -> Play` occurs, and a player running to `ball_position()` clamped to `[0, W] x [0, L]` reaches within `0.5` m of the ball.

5. **`Decision::Kick` rejection in `DecisionSystem` during `Setup(_)`**
   - *Decision*: When `DecisionMaker` returns `Decision::Kick` during `Setup(_)`, `DecisionSystem` records `last_error` and assigns `Decision::Stop` (`decision_processed = false`, `needs_decision = false`).
   - *Rationale*: Keeps `Setup` from stalling indefinitely if a user script mistakenly calls `pass_to` or `kick_to_opponent_goal` inside a set-piece handler; if the player is a defender standing within `R_min`, `FootballGameManager` will push them out on the next tick.

6. **Explicit defaults in `stdlib.lua` and `goalkeeper_play` in teams/template**
   - *Decision*: `stdlib.lua`'s `make_decision()` falls back to `run_to_attack_position` (`team_has_set_piece`) and `run_to_defence_position` (`opponent_has_set_piece`) if neither `player_play` nor `team_play` defines them. Existing teams (`teams/*`) and `context/user-docs/template/preamble.lua` also explicitly list `team_has_set_piece` / `opponent_has_set_piece` in `team_play` and override `goalkeeper_play` with `run_to_defence_position` / `default_goalkeeper_cover_position`.
   - *Rationale*: New or minimal teams work out of the box without defining set-piece handlers, while existing teams and the template serve as clear examples and keep goalkeepers near goal.

## Risks / Trade-offs

- **One-tick delay before defensive push-out**: Because `FootballGameManager` runs before `DecisionSystem` in the 6-system pipeline, a defending player's violating script decision is applied for 1 tick in `ActionSystem`/`PhysicsSystem` and redirected on the next tick by `FootballGameManager`. At normal timestep (`dt ≈ 0.016–0.05` s), this is < 0.5 m of movement and is immediately corrected before arrival; keeping `R_min` in `FootballGameManager` avoids leaking football rules into `ynwa-core`.
- **Breaking change to `tactical.toml`**: Removing the 8 `"throw in ..."` keys requires updating all team configs in `teams/` and scenario configs in `ynwa-script-tests/scenarios/`. No backward compatibility shims are added per project policy.

## Test strategy

- **`ynwa-core` (`decision_system` / `scripted_decision_maker` unit tests)**:
  - `DecisionSystem` invokes `DecisionMaker` in `Setup(_)` when `needs_decision == true` and does not re-invoke once `current_decision` is `Some(...)` (traces to *Scripted setup decision invocation when manager leaves decision unset*).
  - `DecisionSystem` rejects `Decision::Kick` during `Setup(_)`, sets `last_error`, and assigns `Decision::Stop` (traces to *Kick decision rejected during Setup with Stop fallback*).
  - `ScriptedDecisionMaker::build_context` serializes `game.stage` (`"play"` / `"setup"`) and `game.restart_team` (`"A"` / `"B"` / `null`) and succeeds in `Setup(_)` (traces to *Lua VM Lifecycle and Stage Gating* and *Per-Decision `context` JSON Schema and Semantics*).
- **`ynwa-football` (`lib.rs` tests, `game_manager_tests.rs`, `journal_integration_tests.rs`)**:
  - Startup validation accepts 8 fixed `SET_PIECE_KEYS` (4 `own` with `on_ball`, 4 `opp` without `on_ball`) and does not require `"throw in ..."` keys (traces to *Exact catalog of 8 mandatory fixed set-piece keys*).
  - `Touchline` event clamps `restart_position` to `[0, W] x [0, L]` (traces to *Restart parameters for Goal, Touchline, Goal Kick, and Corner*).
  - Floating `Setup("throw in")` leaves `current_decision == None` initially, runs scripts via `DecisionSystem`, and transitions to `Play` directly when an attacker is already within `1.0` m of `restart_position` (traces to *FootballGameManager Setup Orchestration and Readiness Transition*).
  - Extra setup pass: when all players are ready and no attacker is within `1.0` m of `restart_position`, closest attacker (with tie-breaking by lowest `player_index`) receives `Run(Point(restart_position))`, holds `Setup`, and transitions to `Play` upon arrival (traces to *Floating set-piece extra pass assigns closest attacking player when none is on the ball*).
  - Defensive push-out: parameterized tests for defender `Run` target `< 2.0` m, defender `Stop` at `< 2.0` m, defender coincident with `restart_position`, and corner-boundary fallback toward pitch center — verifying resulting target is `>= 2.0` m from `restart_position` and inside `[0, W] x [0, L]` (traces to *Defensive clearance push-out during floating set pieces*).
- **`ynwa-script-tests` (`dispatch_tests.rs`)**:
  - `make_decision()` in `Setup` dispatches `team_has_set_piece` vs `opponent_has_set_piece` with priority `player_play` -> `team_play` -> built-in default (`run_to_attack_position` / `run_to_defence_position`) for both `Team::A` and `Team::B` (traces to *Setup stage dispatch and built-in set-piece defaults*).

