# Design

## Context

`BallPossessionSystem` in `ynwa-core/src/systems/ball_possession.rs` currently has two coupled flaws:
1. It excludes `owner_team` (including the owner itself) when `possessed_by == Some(owner)`, so any single opponent entering `POSSESSION_RADIUS` (`1.0` m) steals automatically without invoking `select_winner`.
2. It shares a single `POSSESSION_COOLDOWN = 0.2` s with `ActionSystem` (`Decision::Kick`). While `0.2` s lets a `17` m/s pass clear the `2.0` m contest zone (`~0.12–0.16` s) so short passes can be received, a player winning a head-on tackle runs at `6.79` m/s (`speed_rate = 50`) or down to `3.33` m/s (`speed_rate = 10`) and needs `0.295–0.60` s to clear the `2.0` m diameter past the former owner. As observed in live match logs, `0.2` s causes immediate `~0.22` s tackle-back jitter.

See `proposal.md` for full motivation.

## Goals / Non-Goals

**Goals:**
- Make `tackle_rate` govern 1v1 and 1vN duels whenever opponents contest a possessed ball.
- Eliminate tackle-back jitter by restoring a `1.0` s tackle cooldown while keeping a `0.2` s kick cooldown so short passes (`>= 3.4` m) remain receivable.
- Prevent `50–60` Hz per-tick re-rolling after a failed tackle from collapsing owner retention odds to zero.
- Keep tie-breaking symmetric between Team A and Team B when an owner defends possession.
- Keep `ReplayDriver` and lockstep replay tests consistent when failed tackles advance the cooldown without emitting journal events.

**Non-Goals:**
- Introducing a separate `dribbling` or `shielding` player attribute (both attacker retention and defender tackling use `tackle_rate`).
- Adding a new `JournalEvent` variant for failed tackle attempts.
- Synchronizing `ball_state.position` inside `BallPossessionSystem` (remains owned by `PhysicsSystem`).

## Decisions

### 1. Replace `last_possession_change_time` with `possession_cooldown_until` and split kick/tackle durations

In `ynwa-core/src/game.rs`:
- Replace `BallState::last_possession_change_time: f32` with `BallState::possession_cooldown_until: f32`.
- Initialize `possession_cooldown_until: 0.0` in both `BallState::default()` and `GameBuilder::build()` (eliminating the `-1.0` sentinel currently set in `GameBuilder::build`, since `timestamp < 0.0` is false for all `t >= 0.0`).

Split the cooldown constants by physical mechanism:
- `ActionSystem` (`ynwa-core/src/systems/action.rs`): `const KICK_COOLDOWN: f32 = 0.2;` — on `Decision::Kick`, set `ball_state.possession_cooldown_until = timestamp + KICK_COOLDOWN`.
- `BallPossessionSystem` (`ynwa-core/src/systems/ball_possession.rs`): `const TACKLE_COOLDOWN: f32 = 1.0;` — keep the existing `Setup(_)`/`Restart(_)` early return, then check `if timestamp < game.state.ball_state.possession_cooldown_until { return; }`, and set `ball_state.possession_cooldown_until = timestamp + TACKLE_COOLDOWN` on every tackle contest and free-ball pickup.

Rationale: storing the deadline (`possession_cooldown_until`) keeps `BallState` to a single `f32` field while allowing `ActionSystem` and `BallPossessionSystem` to apply different cooldown durations cleanly without coupling them to each other's constants. `1.0` s comfortably exceeds the worst-case `2.0 / 3.333 = 0.60` s crossing time for `speed_rate = 10` and restores the pre-recalibration anti-jitter feel.

Alternative considered: keep `last_possession_change_time` and add a second field `last_tackle_time` or an enum `CooldownKind`. Rejected — a single deadline field `possession_cooldown_until` is simpler, cannot represent conflicting timestamps, and needs only one comparison in `BallPossessionSystem`.

### 2. Include the current owner in `candidates` only when at least one opponent is nearby

In `ynwa-core/src/systems/ball_possession.rs`:
- Keep `find_nearby_players` collecting opponents (`team != owner_team`) when `possessed_by == Some(owner)`, and all nearby players when `possessed_by == None`.
- If the collected list is empty, return immediately (no contest, no cooldown update — teammates alone never trigger anything).
- If `possessed_by == Some(owner)` and the opponent list is non-empty, form the contest candidates by inserting `owner` in ascending `player_index` order alongside the nearby opponents, so `select_winner` always evaluates `owner` vs all nearby opponents in deterministic ascending `player_index` order (preserving RNG draw order determinism).

Rationale: inserting `owner` only when opponents are present guarantees that an unchallenged carrier never runs RNG or updates cooldown, while any 1v1 or 1vN challenge runs through the existing `select_winner` scoring path.

Alternative considered: include `owner` directly inside `find_nearby_players`. Rejected — then an unchallenged owner would produce `candidates.len() == 1`, requiring special-casing to avoid triggering cooldown when no opponent is nearby.

### 3. Owner-favored tie-breaking in `select_winner`

Pass `current_owner: Option<usize>` into `select_winner`. When sorting `(idx, score)` descending:
- Primary key: higher `score`.
- Tie-break 1: `idx == current_owner` wins over any challenger.
- Tie-break 2: lower `player_index` (preserving existing deterministic tie-breaking on a free ball or among multiple challengers).

Rationale: without owner-favored tie-breaking, equal `tackle_rate` at `temperature = 0.0` would let Team A (`player_index` `0..N-1`) always steal from Team B (`N..2N-1`) while Team B could never steal from Team A.

### 4. Activate `TACKLE_COOLDOWN` on failed tackles without transition side effects

When a contest runs and `new_possession == game.state.ball_state.possessed_by` (the owner retained possession):
- Set `game.state.ball_state.possession_cooldown_until = timestamp + TACKLE_COOLDOWN`.
- Do **not** transition players to `DecisionState::Requested`, do **not** emit `JournalEvent::PossessionChange`.

When `new_possession != game.state.ball_state.possessed_by` (ownership changed or free ball claimed):
- Sync `ball_state.velocity` to the winner's velocity and transition all players to `DecisionState::Requested`, then call `Game::assign_possession(winner, timestamp)`, which updates `possessed_by` and `last_possessing_team`, sets `possession_cooldown_until = timestamp + TACKLE_COOLDOWN` (replacing its current `last_possession_change_time = timestamp`), and emits `JournalEvent::PossessionChange`.

Rationale: without updating the cooldown on a failed tackle, a defender staying within `1.0` m would re-roll `select_winner` every tick (`~50–60` Hz), making even a weak defender steal with near-100% probability.

### 5. Exclude `ball_state.possession_cooldown_until` from `ReplayDriver` and lockstep replay equivalence

In `ynwa-core/src/replay.rs` and the lockstep replay helpers (`ynwa-core/src/tests/replay_tests.rs`, `ynwa-football/src/test_utils.rs`, `ynwa-integration-testing/tests/replay.rs`):
- Remove the `last_possession_change_time` assignments from `ReplayDriver::apply_event` (`PossessionChange` and `KickOutcome` arms).
- Exclude `ball_state.possession_cooldown_until` from lockstep state equivalence assertions (observable `BallState` fields remain `position`, `velocity`, `possessed_by`, and `last_possessing_team`).
- Update `recording-and-replay` spec to list `ball_state.possession_cooldown_until` alongside the existing excluded internal coordination fields (`player_states[i].{is_ready, last_error, last_decision_time}`).

Rationale: `ReplayDriver` never runs `BallPossessionSystem`, so `possession_cooldown_until` has zero effect on replayed kinematics, visuals, or events. Because failed tackles advance `possession_cooldown_until` without writing a journal event, keeping it in lockstep assertions would cause false-positive replay mismatches on any match with a defended tackle.

Alternative considered: update `possession_cooldown_until` in `ReplayDriver` on `PossessionChange`/`KickOutcome` and add a new journal event for failed tackles. Rejected — polluting the journal stream with non-visual failed-tackle events solely to mirror an internal cooldown timer violates YAGNI.

## Risks / Trade-offs

- [Existing unit tests expecting automatic 1v1 steals or `0.2` s tackle cooldown] Tests in `ynwa-core/src/tests/ball_possession_tests.rs` (e.g. `test_two_player_contest_does_not_bounce_after_change`, cooldown boundary tests) relied on `last_possession_change_time`, `0.2` s tackle cooldown, and automatic steals. → Update them to `possession_cooldown_until`, `1.0` s tackle cooldown, and challenger-wins-contest setups; add dedicated tests for owner retention, failed-tackle cooldown, and kick (`0.2` s) vs tackle (`1.0` s) cooldown separation.
- [Ball-contest serialization test expectation] `ynwa-football/src/tests/serialization_tests.rs` (`replay_reproduces_a_multi_player_ball_contest`) currently asserts `65` possession changes calibrated for `0.2` s automatic flips. → Re-derive the expected count under `TACKLE_COOLDOWN = 1.0` s and owner-participating contests during implementation.
- [Existing `ynwa-integration-testing` scenarios] Scenarios where all players have `tackle_rate = 50` and an opponent steals from a carrier at `temperature = 0.0` would now have the owner retain possession. → Verify `cargo test -p ynwa-integration-testing` during implementation; note that `chase_ball_carrier_*` already uses `tackle_rate = 100` on the chaser vs `10` on the carrier. Add two new scenarios (`tackle_no_bounce_back`, `carrier_retains_vs_weaker_chaser`) to pin the time-stepped end-to-end behaviors that unit tests cannot express.

## Migration Plan

None (no backward compatibility required for recordings or internal `BallState` JSON fields).

## Test strategy

| Test | Boundary / edge case | Traces to |
|---|---|---|
| `game_tests.rs` — initial `BallState` | `possession_cooldown_until == 0.0` allows immediate pickup at `t = 0.0` | `Game Initialization and Partial State Merging` |
| `action_tests.rs` — kick cooldown | `Decision::Kick` sets `possession_cooldown_until == timestamp + 0.2`, blocking pickup at `t + 0.19` and allowing at `t + 0.21` | `Action System Kick Mechanics` |
| `ball_possession_tests.rs` — owner retention (`temperature = 0.0`) | `owner.tackle_rate > challenger.tackle_rate` → `possessed_by` unchanged, no `PossessionChange`, `DecisionState` unchanged | `Owner defends possession against a weaker or equal challenger` |
| `ball_possession_tests.rs` — symmetric equal-rate tie (`temperature = 0.0`) | Team B owner (`idx = 1`) retains against Team A challenger (`idx = 0`) and vice versa | `Owner defends possession against a weaker or equal challenger` |
| `ball_possession_tests.rs` — challenger steal (`temperature = 0.0` & `1.0`) | `challenger > owner` or RNG upset → `possessed_by` and `ball_state.velocity` update, `possession_cooldown_until == timestamp + 1.0`, `PossessionChange` emitted, all players become `DecisionState::Requested` | `Stronger challenger steals possession from owner` |
| `ball_possession_tests.rs` — failed tackle cooldown | owner defends at `t = 1.0` → `possession_cooldown_until == 2.0`, stronger challenger blocked at `t = 1.9`, succeeds at `t = 2.01` | `Failed tackle activates cooldown without possession transition` |
| `ball_possession_tests.rs` — multi-opponent contest (`[owner, opp1, opp2]`) | owner with highest `tackle_rate` retains against two weaker opponents; strongest opponent wins when exceeding owner | `Ball Possession Candidate Selection and Cooldown`, `Ball Possession Tackle Contest and Transition Side Effects` |
| `ball_possession_tests.rs` — free-ball tie-break & teammate exclusion | free ball ties break by lowest `player_index` and set `possession_cooldown_until = timestamp + 1.0`; teammates within `1.0` m with no opponents neither run RNG nor update cooldown | `Teammates never steal from current ball owner`, `Deterministic tie-breaking and global wake-up on possession change` |
| `replay_tests.rs`, `ynwa-football/src/tests/serialization_tests.rs`, `ynwa-integration-testing/tests/replay.rs` | lockstep replay passes including runs with failed tackles; observable `BallState` fields (`position`, `velocity`, `possessed_by`, `last_possessing_team`) match within `1e-4` while `possession_cooldown_until` is excluded | `Replay Pipeline and Observable State Equivalence Contract` |
| `ynwa-integration-testing/scenarios/tackle_no_bounce_back_{team_a,team_b}` | a stronger chaser (`100` vs `10`) wins a head-on tackle and the ball changes hands exactly once — the former owner does not re-steal within the following second (`final_state.possessed_by == chaser`) | `Won tackle is not immediately reversed by the former owner` |
| `ynwa-integration-testing/scenarios/carrier_retains_vs_weaker_chaser_{team_a,team_b}` | a weaker chaser (`10` vs `100`) stays in contact over several seconds but never steals (`final_state.possessed_by == carrier`) | `Weaker challenger cannot steal through repeated contests` |
