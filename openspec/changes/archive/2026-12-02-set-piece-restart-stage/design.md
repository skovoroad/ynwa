# Design

## Context

`GameState` currently has zero boolean stage flags and models match lifecycle via `GameStage::{Play, Setup(String)}`. Transitioning directly from `Setup` to `Play` causes the set-piece taker to execute `i_have_ball` and dribble instead of kicking the ball into play. Additionally, initial `Setup("kick off")` in `FootballWorldBuilder` currently leaves `restart_team = None`, creating an unnecessary special case compared to post-goal kick-offs. See `proposal.md` for motivation and `specs/*/spec.md` for exact behavioral contracts.

## Goals / Non-Goals

**Goals:**
- Model the restart-kick moment as a first-class `GameStage::Restart(String)` variant rather than adding boolean flags to `GameState`.
- Make initial match kick-off a standard set piece (`restart_team = Some(Team::A)` in `FootballWorldBuilder`).
- Execute only the taker's `i_have_set_piece` decision during `Restart(_)`, with a simple nearest-teammate pass default and automatic fallback if the handler returns a non-`Kick` or errors.
- Keep `ynwa-core` sport-agnostic and cleanly integrate `GameStage::Restart(String)` into `ynwa-football` and `ynwa-player`.

**Non-Goals:**
- Corner-specific predicates (`is_corner()`) or `kick_to_region` — handled in the separate `stdlib-corner-kick-helpers` change.
- Free-teammate heuristics in `default_set_piece_kick` (simple nearest teammate only; users override `i_have_set_piece` for custom logic).

## Decisions

1. **New `GameStage::Restart(String)` instead of a `GameState` boolean flag**
   - *Decision*: Extend `GameStage` to `{ Play, Setup(String), Restart(String) }`.
   - *Rationale*: Keeps `GameState` free of boolean flags, makes invalid states (`Play` + pending restart) unrepresentable, isolates the taker's kick so the other 21 players do not move or contest possession before the ball is kicked, and records `StageChange { stage: Restart(reason) }` in the replay journal automatically.

2. **Taker handoff on `Setup -> Restart` and completion on `Restart -> Play`**
   - *Decision*: When `Setup(reason)` finishes (`all is_ready` and the taker is within `1.0` m of the ball), `FootballGameManager` identifies the taker as the player of `restart_team` assigned to run to the restart point (the `on_ball` player for fixed set pieces, or the extra-pass-selected player for `"throw in"`), sets `ball_state.possessed_by = Some(taker)` and `ball_state.last_possessing_team = Some(team)`, sets `DecisionState::Requested` on `taker` and non-`Requested` on all other players, emits `PossessionChange` and `StageChange { stage: Restart(reason) }`.
   - On the same step: `PlayerReactionSystem` and `BallPossessionSystem` are no-ops in `Restart(_)`, `DecisionSystem` runs `DecisionMaker` only for `taker`, and `ActionSystem` executes `Decision::Kick` (setting `possessed_by = None`, launching the ball, and starting the `0.2` s cooldown).
   - On the next tick: `FootballGameManager` observes `GameStage::Restart(_)` with `ball_state.possessed_by.is_none()`, sets `DecisionState::Requested` on all players, and transitions to `GameStage::Play`.
   - *Fallback for `restart_team == None`*: If a test constructs `Setup` with `restart_team == None` (no taker), `FootballGameManager` transitions directly to `Play` as before.

3. **Non-`Kick` / error fallback in `DecisionSystem` during `Restart(_)`**
   - *Decision*: If `DecisionMaker` returns `Decision::Run`, `Decision::Stop`, or `Err` during `GameStage::Restart(_)`, `DecisionSystem` records `last_error` and constructs a fallback `Decision::Kick { target: nearest_teammate_pos, speed: 17.0 }` (or toward field center if a 1-player test has no teammates), transitions the taker to `DecisionState::Pending(Kick)`, and emits `DecisionAssigned`.
   - *Rationale*: Enforces the "must kick on set piece" rule in the engine itself (not only in Lua `stdlib.lua`), guarantees `Restart` always completes in 1 tick, and never hangs the match on a buggy user script.

4. **Initial kick-off uses `restart_team = Some(Team::A)` in `FootballWorldBuilder`**
   - *Decision*: In `FootballWorldBuilder::create_game`, when `stage == GameStage::Setup("kick off")`, initialize `game.state.restart_team = Some(Team::A)`.
   - *Rationale*: Unifies initial kick-off with post-goal kick-offs so Team A's `"on_ball"` taker starts the match via `Setup("kick off") -> Restart("kick off") -> Play`, while `Game::with_stage` in `ynwa-core` stays sport-agnostic (`restart_team: None`).

5. **Replay & Viewer (`ynwa-player`, `ynwa-football/src/replay.rs`)**
   - *Decision*: `ynwa-player/src/main.rs` runs `Restart(_)` at normal simulation speed (`simulation.speed()`), UI formats `GameStage::Restart(r)` as `"Stage: Restart ({r})"`, and `ReplaySetupBallPlacer` only pins the ball during `Setup(_)` (not `Restart(_)`).

## Risks / Trade-offs

- **Existing tests expecting `Setup("kick off") -> Play` directly**: Any test in `ynwa-football` asserting `StageChange { stage: Play }` immediately after `Setup` will now observe `Setup -> Restart -> Play` (1 tick later) and must be updated accordingly.
- **Exhaustive `GameStage` matches**: Adding a variant requires updating match arms in `ynwa-core`, `ynwa-football`, and `ynwa-player` (compiler-checked).

## Test strategy

- **`ynwa-core` (`player_reaction`, `ball_possession`, `decision_system`, `scripted_decision_maker`, `serde_tests`)**:
  - `GameStage::Restart("corner")` serde round-trip (traces to `GameStage` serialization).
  - `PlayerReactionSystem` and `BallPossessionSystem` no-op in `GameStage::Restart(_)` (traces to *Reaction and possession systems are inactive during Restart*).
  - `DecisionSystem` in `Restart(_)`: invokes `DecisionMaker` only for players in `DecisionState::Requested`, passes through `Decision::Kick`, and falls back to nearest-teammate `Decision::Kick` + `last_error` on `Decision::Run`, `Decision::Stop`, and `Err` (traces to *Restart stage executes only taker decision and falls back to nearest-teammate pass on non-Kick or error*).
  - `ScriptedDecisionMaker` serializes `context.game.stage == "restart"` in `Restart(_)` (traces to *Per-Decision `context` JSON Schema and Semantics*).
- **`ynwa-football` (`lib.rs`, `game_manager_tests.rs`, `journal_integration_tests.rs`)**:
  - `FootballWorldBuilder::build()` sets `restart_team == Some(Team::A)` for default `Setup("kick off")` (traces to *Initial kick-off assigns restart_team to Team A*).
  - `Setup(reason) -> Restart(reason)` transition: grants possession to the taker, sets `DecisionState::Requested` only on the taker, and emits `PossessionChange` + `StageChange { stage: Restart(reason) }` (traces to *Setup transitions through Restart stage before Play*).
  - `Restart(reason) -> Play` transition: with `possessed_by == None` after the taker's `Kick`, sets all players `DecisionState::Requested` and emits `StageChange { stage: Play }` (traces to *Setup transitions through Restart stage before Play*).
  - `Setup(reason) -> Play` fallback: with `restart_team == None` (no taker), transitions directly to `Play` without entering `Restart` (preserves the sport-agnostic `Game::with_stage` path).
  - End-to-end `Restart` fallback: with a Lua `i_have_set_piece` returning a non-`Kick` decision or an error, `DecisionSystem` substitutes a nearest-teammate `Kick`, and the `Restart(reason) -> Play` transition still completes (traces to *Restart stage executes only taker decision and falls back to nearest-teammate pass on non-Kick or error*).
- **`ynwa-script-tests` (`dispatch_tests.rs`, `stdlib_functions.rs`)**:
  - `make_decision()` in `Restart` dispatches `player_play.i_have_set_piece` -> `team_play.i_have_set_piece` -> `default_set_piece_kick` (traces to *Restart stage dispatches `i_have_set_piece` with nearest-teammate pass default*).
  - `default_set_piece_kick` selects the nearest teammate (excluding self) and returns a `pass_to` kick decision.
- **`ynwa-player` (`ui_tests.rs`)**:
  - Stage label formatting for `GameStage::Restart("corner")`.
  - `ReplaySetupBallPlacer` pins the ball only in `Setup(_)`, not in `Restart(_)`.

