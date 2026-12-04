# Design

## Context

See `proposal.md` for motivation. `BallState::last_possessing_team` is used by `ynwa-football/src/events.rs` for out-of-bounds refereeing (throw-ins, corners, goal kicks) and is cleared only on `GameStage::Setup`. `ScriptedDecisionMaker::build_context` currently serializes `last_possessing_team` directly as `context.ball.owner_team`, which prevents `ball_is_free` from ever triggering in `Play` after the opening touch.

## Goals / Non-Goals

**Goals:**
- Separate tactical ball control (`ball_control_team(game) -> Option<Team>`) from refereeing `last_possessing_team`.
- Provide an intuitive, easy-to-explain geometric model (forward sector anchored to `max_kick_deviation(50)` along planar ball velocity up to `L_stop + 5.0` m) that can later be rendered directly by `ynwa-player` at 60 FPS on both live matches and replays without extending `JournalEvent`.
- Keep per-decision computation negligible (~25–50 ns, scanning only the 11 players of `last_possessing_team` with early exit and no trig/`sqrt` inside the loop).

**Non-Goals:**
- Visual rendering of the sector wedge in `ynwa-player` (future change reusing the same function).
- Modifying `BallState`, `JournalEvent`, `ReplayDriver`, or `ynwa-football` out-of-bounds rules.
- Per-kicker dynamic sector angle based on the actual kicker's `shot_accuracy` (which would paradoxically widen control for inaccurate kickers and require tracking `last_kicker` in state/journal).

## Decisions

### 1. Pure function in `ynwa-core` (`ball_control_team`)
- **Decision:** Implement `pub fn ball_control_team(game: &Game) -> Option<Team>` (in `ynwa-core/src/ball_control.rs`, re-exported from `ynwa-core/src/lib.rs`) using named constants:
  - `BALL_CONTROL_MIN_SPEED: f32 = 1.0` (m/s)
  - `BALL_CONTROL_REFERENCE_ACCURACY: u32 = 50` (derives the sector half-angle via `physics_util::max_kick_deviation(BALL_CONTROL_REFERENCE_ACCURACY)`, `≈ 27.22°`)
  - `BALL_CONTROL_EXTRA_REACH_METERS: f32 = 5.0`
- **Rationale:** Pure function of `&Game` requires zero state in `GameState` or `JournalEvent`, stays 100% consistent between `ScriptedDecisionMaker` (`context.ball.owner_team`) and any future `ynwa-player` overlay, and grounds the sector angle in the existing kick-accuracy physics rather than an arbitrary magic degree constant.

### 2. Receiver-presence forward sector (opponents do not cancel control before interception)
- **Decision:** For a free ball with `last_possessing_team == Some(team)` and planar `speed >= 1.0` m/s:
  - Compute `max_dist = speed_sq / (2.0 * BALL_FRICTION_DECELERATION) + 5.0`, unit direction `(dir_x, dir_z) = (vx / speed, vz / speed)`, and `cos_sq = max_kick_deviation(BALL_CONTROL_REFERENCE_ACCURACY).get::<radian>().cos().powi(2)`.
  - Iterate only over players of `team`: skip if `dist_sq == 0.0`, `dist_sq > max_dist * max_dist`, or `proj = dx * dir_x + dz * dir_z <= 0.0` (players behind the ball, including the passer once the ball moves).
  - Test sector membership without `sqrt`/`acos`: `proj * proj >= dist_sq * cos_sq`.
  - Return `Some(team)` on the first matching player; return `None` if no player of `team` lies in the sector.
- **Rationale:** Simplest possible mental model ("control holds while the ball rolls and at least one teammate is ahead in the sector; if nobody is there or the ball stops, it's free"). Avoids false control drops when a defender stands near the edge of the sector without actually intercepting; if the defender does intercept, `BallPossessionSystem` immediately transfers possession.
- **Alternatives considered:**
  - Nearest player across both teams inside the sector — rejected because an opponent standing near the sector boundary shouldn't cancel control before physically winning the ball.
  - Fixed-width strip or time-to-intercept cone — rejected as less intuitive or prone to crowded-area false negatives.

### 3. Wiring into `ScriptedDecisionMaker`
- **Decision:** In `ScriptedDecisionMaker::build_context`, replace `state.ball_state.last_possessing_team` with `ball_control_team(game)` when serializing `context.ball.owner_team`.
- **Rationale:** Both `get_ball_owner_team()` and `make_decision()` in `stdlib.lua` automatically observe the new tactical control with zero Lua changes, and the calculation is coordinate-frame invariant (Team A and Team B always observe the exact same `owner_team`).

## Risks / Trade-offs

- [A pass aimed straight at an opponent with a teammate standing further behind them along the same ray retains control briefly until the opponent physically intercepts] → Accepted; interception happens within a fraction of a second (typically shorter than `reaction_interval`), while passes into empty space, out of bounds, or shots without teammates ahead immediately report `ball_is_free`.
- [Existing tests that set `last_possessing_team = Some(Team::A)` on a stationary free ball and assert `owner_team == "A"` will need updating] → Expected and handled explicitly in tasks.

## Test strategy

1. **Unit tests for `ball_control_team` (`ynwa-core/src/tests/ball_control_tests.rs`):**
   - Possessed ball (`possessed_by = Some(idx)`) with zero or non-zero velocity -> returns owner's team.
   - Free ball with `last_possessing_team = None` -> `None`.
   - Free ball with `speed < 1.0` m/s (`0.0`, `0.99`) and teammate ahead -> `None`; at `speed == 1.0` m/s -> evaluated via sector.
   - Parameterized angular boundary tests relative to `half_angle = max_kick_deviation(50)`: teammate at `0°` and `half_angle - 0.5°` (`Some(team)`), teammate at `half_angle + 0.5°` (`None`), and teammate behind ball (`proj <= 0` -> `None`, passer excluded).
   - Distance / extra-reach boundary tests: teammate inside `L_stop`, between `L_stop` and `L_stop + 5.0` m (`Some(team)`), and beyond `L_stop + 5.0` m (`None`).
   - Opponent presence tests: opponent inside sector closer to ball does NOT cancel control when a teammate is also in the sector (`Some(team)`); only opponents in the sector (no teammate) -> `None`; empty sector -> `None`.
   - Symmetry across `Team::A` and `Team::B` and diagonal ball velocity vectors.
   - Traces to: `core-simulation` (`Tactical Ball Control Team Computation` — all 5 scenarios).

2. **`ScriptedDecisionMaker` context tests (`ynwa-core/src/systems/decision/scripted_decision_maker.rs`):**
   - Update `test_ball_owner_team_in_context` to cover possessed ball (`"A"` / `"B"`), moving pass with teammate in sector (`"A"`), and stopped or empty-sector free ball (`"None"` while `last_possessing_team == Some(Team::A)`).
   - Traces to: `scripting-and-protocols` (`Per-Decision context JSON Schema and Semantics`).

3. **Integration scenarios for visual verification (`ynwa-integration-testing/scenarios/`):**
   - `ball_control_retained_pass_team_{a,b}` (`Play`, 2 scenarios): player 1 passes toward teammate 2 inside the forward sector while an off-ball observer (teammate 3) wakes up during ball flight; asserts teammate 3 dispatches `team_has_ball` (observable via `decision_assigned.reason` and attacking movement) and teammate 2 receives the pass (`PossessionChange`).
   - `ball_control_lost_empty_sector_team_{a,b}` (`Play`, 2 scenarios): player 1 kicks the ball into empty space with no passing-team player in the forward sector (while `last_possessing_team` remains player 1's team and no opponent touches the ball); asserts waking players of both teams dispatch `ball_is_free` (observable via `decision_assigned.reason` and defensive/chasing movement).
   - Each scenario persists `<home>/.ynwa/scenarios/<name>.jsonl` for visual inspection via `./tools/replay.sh` and `ynwa-player`.
   - Traces to: `core-simulation` (`Tactical Ball Control Team Computation`), `scripting-and-protocols` (`Per-Decision context JSON Schema and Semantics`), and `integration-testing` (`Scenario Team Sets as Canonical Visual Review Data`).

4. **Workspace regression check:**
   - Run `cargo test` across `ynwa-core`, `ynwa-football`, `ynwa-script-tests`, and `ynwa-integration-testing` to verify `make_decision()` dispatch and out-of-bounds refereeing remain intact.
