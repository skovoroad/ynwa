# Proposal

## Why

`context.ball.owner_team` currently mirrors `BallState::last_possessing_team`, which is only cleared on `Setup`. Because of this coupling, `last_possessing_team` mixes two different concepts — refereeing last-touch attribution (throw-ins, corners, goal kicks) and tactical ball control for AI dispatch — so an inaccurate pass or loose ball still leaves the kicking team acting in `team_has_ball` while `ball_is_free` never triggers during live play. Separating tactical ball control from `last_possessing_team` via a simple geometric forward sector along the ball's velocity preserves control on purposeful passes toward a teammate and transitions to `ball_is_free` when no teammate lies in the sector or the ball stops.

## What Changes

- Add a pure tactical ball-control function `ball_control_team(game: &Game) -> Option<Team>` in `ynwa-core` (leaving `BallState::last_possessing_team` untouched for refereeing rules and journal/replay):
  - Possessed ball (`possessed_by == Some(idx)`) -> `Some(players[idx].team)`.
  - Free stationary/nearly stopped ball (`ball_speed < 1.0` m/s) or `last_possessing_team == None` -> `None`.
  - Free moving ball (`ball_speed >= 1.0` m/s) -> forward sector along planar `ball_velocity` with half-angle `max_kick_deviation(BALL_CONTROL_REFERENCE_ACCURACY)` (`BALL_CONTROL_REFERENCE_ACCURACY = 50`, i.e., `≈ ±27.22°`) and radius `v² / (2 · BALL_FRICTION_DECELERATION) + 5.0` m (`proj > 0`). If at least one player of `last_possessing_team` lies inside the sector, control remains `last_possessing_team` (opponents inside the sector do not cancel control until they physically win possession); otherwise `None`.
- Update `ScriptedDecisionMaker::build_context` to populate `context.ball.owner_team` from `ball_control_team(game)` instead of raw `last_possessing_team`.
- Update affected tests in `ynwa-core` and add unit tests covering all sector geometry and boundary cases.
- Add paired `Team::A`/`Team::B` integration scenarios in `ynwa-integration-testing/scenarios/` (`ball_control_retained_pass_team_{a,b}` and `ball_control_lost_empty_sector_team_{a,b}`) for end-to-end and visual verification of `team_has_ball` vs `ball_is_free` dispatch.
- Document tactical ball-control semantics in `context/user-docs/scripting_player.md`.

## Capabilities

### New Capabilities
<!-- None -->

### Modified Capabilities
- `core-simulation`:
  - Adds requirement `Tactical Ball Control Team Computation` with scenarios `Possessed ball gives control to owner's team`, `Stopped or neutral free ball has no controlling team`, `Moving free ball retains control when at least one passing-team player is in forward sector`, `Moving free ball becomes free when no passing-team player lies in forward sector`, and `Extra reach beyond stopping point preserves control on slightly underhit passes`.
- `scripting-and-protocols`:
  - Modifies `Per-Decision context JSON Schema and Semantics` so `ball.owner_team` reflects tactical `ball_control_team(game)` rather than raw `last_possessing_team` (updates scenario `Exact context fields, display_notation, and kick ownership retention` and adds scenario `Loose free ball with no teammate in sector reports owner_team = "None"`).

## Impact

- `ynwa-core`: new pure function `ball_control_team` (plus unit tests) and one-line update in `ynwa-core/src/systems/decision/scripted_decision_maker.rs` (plus updated `test_ball_owner_team_in_context`).
- `ynwa-integration-testing/scenarios/ball_control_{retained_pass,lost_empty_sector}_team_{a,b}/`: 4 integration scenarios persisting `.jsonl` replays for visual review.
- `context/user-docs/scripting_player.md`: concise explanation of tactical ball control for script authors.
- No changes to `BallState`, `JournalEvent`, `ReplayDriver`, `ynwa-football` out-of-bounds rules, or `ynwa-player` rendering (which can reuse `ball_control_team` in a future visualization change).
