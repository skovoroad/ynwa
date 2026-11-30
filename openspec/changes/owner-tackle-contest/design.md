# Design

## Context

`BallPossessionSystem` in `ynwa-core/src/systems/ball_possession.rs` currently excludes `owner_team` (including the owner itself) when `possessed_by == Some(owner)`. Because simulation ticks run at `50` Hz (`0.02` s), two players almost never enter `POSSESSION_RADIUS` (`1.0` m) of a free ball on the same tick, and a single opponent approaching a carrier steals automatically without calling `select_winner`. See proposal.md - Why.

## Goals / Non-Goals

**Goals:**
- Make `tackle_rate` govern 1v1 and 1vN duels whenever opponents contest a possessed ball.
- Prevent `50` Hz per-tick re-rolling after a failed tackle from collapsing owner retention odds to zero.
- Keep tie-breaking symmetric between Team A and Team B when an owner defends possession.

**Non-Goals:**
- Introducing a separate `dribbling` or `shielding` player attribute (both attacker retention and defender tackling use `tackle_rate`).
- Adding a separate `last_tackle_time` field to `BallState` (reusing `last_possession_change_time` and `POSSESSION_COOLDOWN` keeps `BallState` and serialization unchanged).
- Changing `ReplayDriver` or journal event schemas.

## Decisions

### 1. Include the current owner in `candidates` only when at least one opponent is nearby

In `ynwa-core/src/systems/ball_possession.rs`:
- Keep `find_nearby_players` collecting opponents (`team != owner_team`) when `possessed_by == Some(owner)`, and all nearby players when `possessed_by == None`.
- If the collected list is empty, return immediately (no contest, no cooldown update — teammates alone never trigger anything).
- If `possessed_by == Some(owner)` and the opponent list is non-empty, form the contest candidates by inserting `owner` in ascending `player_index` order alongside the nearby opponents, so `select_winner` always evaluates `owner` vs all nearby opponents in deterministic ascending `player_index` order (preserving RNG draw order determinism).

Rationale: inserting `owner` only when opponents are present guarantees that an unchallenged carrier never runs RNG or updates cooldown, while any 1v1 or 1vN challenge runs through the existing `select_winner` scoring path.

Alternative considered: include `owner` directly inside `find_nearby_players`. Rejected — then an unchallenged owner would produce `candidates.len() == 1`, requiring special-casing to avoid triggering cooldown when no opponent is nearby.

### 2. Owner-favored tie-breaking in `select_winner`

Pass `current_owner: Option<usize>` into `select_winner`. When sorting `(idx, score)` descending:
- Primary key: higher `score`.
- Tie-break 1: `idx == current_owner` wins over any challenger.
- Tie-break 2: lower `player_index` (preserving existing deterministic tie-breaking on a free ball or among multiple challengers).

Rationale: without owner-favored tie-breaking, equal `tackle_rate` at `temperature = 0.0` would let Team A (`player_index` `0..N-1`) always steal from Team B (`N..2N-1`) while Team B could never steal from Team A.

### 3. Activate `POSSESSION_COOLDOWN` on failed tackles without transition side effects

When a contest runs and `new_possession == game.state.ball_state.possessed_by` (the owner retained possession):
- Set `game.state.ball_state.last_possession_change_time = timestamp`.
- Do **not** set `needs_decision = true`, do **not** emit `JournalEvent::PossessionChange`.

Rationale: without updating the cooldown timestamp on a failed tackle, a defender staying within `1.0` m would re-roll `select_winner` 25 times in `0.5` s (`0.02` s per tick), making even a weak defender steal with near-100% probability. Reusing `last_possession_change_time` and `POSSESSION_COOLDOWN` (`0.2` s) avoids adding new state fields and requires no replay changes (`ReplayDriver` does not run `BallPossessionSystem`).

Alternative considered: introduce a separate `TACKLE_COOLDOWN` (e.g. `0.5` s) and `last_tackle_attempt_time` on `BallState`. Rejected for now under YAGNI — `POSSESSION_COOLDOWN` (`0.2` s) already guards possession contests and can be split later if match playtesting shows `0.2` s is too short.

## Risks / Trade-offs

- [Existing unit tests expecting automatic 1v1 steals] Some tests in `ynwa-core/src/tests/ball_possession_tests.rs` (e.g. `test_two_player_contest_does_not_bounce_after_change`, where Player 0 has `tackle_rate = 80` and Player 1 has `70`) relied on the owner being excluded from the contest. → Update those tests so the stealing challenger has higher `tackle_rate` (or wins via `SequenceRngManager`), and add dedicated tests for owner retention and failed-tackle cooldown.
- [Existing `ynwa-integration-testing` scenarios] Scenarios where all players have `tackle_rate = 50` and a player steals from an owner would now have the owner retain possession. → Verify `cargo test -p ynwa-integration-testing` during implementation; note that `possessed-ball-velocity` already sets `tackle_rate = 100` on the chaser vs `10` on the carrier.
- [Spec overlap with in-flight `possessed-ball-velocity`] Both changes modify `Ball Possession Tackle Contest and Transition Side Effects` in `core-simulation/spec.md`. → Re-sync the delta against the updated main spec if the other change archives first (noted in `tasks.md`).

## Migration Plan

None.

## Test strategy

| Test (in `ynwa-core/src/tests/ball_possession_tests.rs`) | Boundary / edge case | Traces to |
|---|---|---|
| Owner retains possession against weaker challenger (`temperature = 0.0`) | `owner.tackle_rate > challenger.tackle_rate` → `possessed_by` unchanged, no `PossessionChange`, `needs_decision` stays `false` | `Owner defends possession against a weaker or equal challenger` |
| Owner retains possession on equal `tackle_rate` tie for both Team A and Team B owners (`temperature = 0.0`) | symmetric tie-break: Team B owner (`idx = 1`) retains against Team A challenger (`idx = 0`) and vice versa | `Owner defends possession against a weaker or equal challenger` |
| Stronger challenger steals from owner (`temperature = 0.0`) and probabilistic upset steals at `temperature = 1.0` | `challenger > owner` or RNG upset → `possessed_by` updates, `PossessionChange` emitted, all players get `needs_decision = true` | `Stronger challenger steals possession from owner` |
| Failed tackle activates `0.2` s cooldown | after owner defends at `t = 1.0`, a stronger challenger entering/contesting at `t = 1.1` (< `0.2` s) is blocked by cooldown, and succeeds at `t = 1.21` | `Failed tackle activates cooldown without possession transition` |
| Multi-opponent contest includes owner (`[owner, opp1, opp2]`) | owner with highest `tackle_rate` retains against two weaker opponents; strongest opponent wins when exceeding owner | `Ball Possession Candidate Selection and Cooldown`, `Ball Possession Tackle Contest and Transition Side Effects` |
| Existing free-ball tie-break and teammate-exclusion tests | free ball ties still break by lowest `player_index`; teammates within `1.0` m with no opponents neither run RNG nor update cooldown | `Teammates never steal from current ball owner`, `Deterministic tie-breaking and global wake-up on possession change` |

