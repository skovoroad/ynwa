# Design

## Context

See `proposal.md` for motivation. `BallPossessionSystem::update` (`ynwa-core/src/systems/ball_possession.rs`) resolves all possession contests and currently emits `JournalEvent::PossessionChange` only when `Some(winner) != current_owner`. `JournalEvent` (`ynwa-core/src/journal.rs`) is matched exhaustively in `ynwa-core/src/replay.rs`, `ynwa-player/src/ui.rs`, and `ynwa-integration-testing/src/compare.rs`.

## Goals / Non-Goals

**Goals:**
- Record every multi-candidate possession contest (`candidates.len() >= 2`) — defended tackles, won tackles, and contested loose-ball pickups — as a self-identifying `JournalEvent::PossessionContest`.
- Keep replay kinematics and observable-state equivalence unchanged.
- Display possession contests in `ynwa-player`'s event panel.

**Non-Goals:**
- Recording uncontested single-player free-ball pickups as contests (they already emit `PossessionChange`).
- Adding tackle/dribble stat counters to `team_stats` / `player_stats` (can be built on top of this event later).
- Changing tackle contest scoring, tie-breaking, or cooldown rules (cooldown on uncontested pickup is handled in a separate change).

## Decisions

### Decision 1: `JournalPlayerRef` struct + `JournalEvent::PossessionContest` variant
Introduce a small plain struct in `ynwa-core/src/journal.rs`:

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JournalPlayerRef {
    pub player_index: usize,
    pub team: Team,
    pub number: u32,
}
```

And add to `JournalEvent`:

```rust
PossessionContest {
    previous_owner: Option<JournalPlayerRef>,
    candidates: Vec<JournalPlayerRef>,
    winner: JournalPlayerRef,
}
```

**Rationale:**
- Satisfies the self-identifying player-referencing event requirement without duplicating parallel `Vec<usize>`, `Vec<Team>`, `Vec<u32>` arrays.
- Covers both tackles (`previous_owner: Some(owner)`) and contested loose-ball duels (`previous_owner: None`) with a single sport-agnostic core variant.
- `candidates` preserves the ascending `player_index` order already produced by `find_nearby_players`, keeping serialization deterministic.

**Alternative considered:** Emitting `PossessionContest` only on defended tackles (when `winner == current_owner`). Rejected because won tackles and loose-ball duels would be invisible as contests unless correlated heuristically with `PossessionChange`, making downstream stats (`tackles_won`, `tackles_lost`) inconsistent.

### Decision 2: Emit only when `candidates.len() >= 2`, immediately before `PossessionChange`
In `BallPossessionSystem::update`, after `select_winner`, if `candidates.len() >= 2`, call `game.record(timestamp, JournalEvent::PossessionContest { ... })` before the early return for `Some(winner) == current_owner` and before `game.assign_possession(winner, timestamp)`.
- Ordering: on a tackle steal or loose-ball duel, `PossessionContest` precedes `PossessionChange` at the same timestamp (cause before effect).
- Overhead: gated by `TACKLE_COOLDOWN = 1.0` s, so a 3-minute match adds ~20–60 entries (~1–2% of journal size).

### Decision 3: Downstream handling in replay, player UI, and integration testing
- `ynwa-core/src/replay.rs`: `JournalEvent::PossessionContest { .. } => {}` (no-op, identical to `External`).
- `ynwa-player/src/ui.rs`: format concisely for the event panel:
  - `previous_owner == Some(owner)` and `winner == owner` -> e.g. `Contest: <owner> kept ball vs <challengers>`
  - `previous_owner == Some(owner)` and `winner != owner` -> e.g. `Contest: <winner> tackled <owner>`
  - `previous_owner == None` -> e.g. `Contest: <winner> won loose ball`
- `ynwa-integration-testing/src/compare.rs`: match `JournalEvent::PossessionContest { .. }` as a non-matching event against existing `ExpectedEventDto` variants (no new test DSL syntax needed in this change).

## Risks / Trade-offs

- **Journal volume**: +20–60 lines per 3-minute match. → Negligible (~1–2% of current ~2900-line JSONL).
- **Existing tests asserting exact journal event lists**: Tests in `ynwa-core/src/tests/ball_possession_tests.rs` or `ynwa-football` that assert exact event counts on contested pickups/tackles will now observe `PossessionContest` before `PossessionChange`. → Update those assertions to include the new event where a multi-candidate contest occurs.

## Test strategy

- **`ynwa-core/src/tests/ball_possession_tests.rs`** (traces to `core-simulation` requirements):
  - *Defended tackle emits `PossessionContest` only*: owner retains against weaker/equal challenger -> journal contains `PossessionContest { previous_owner: Some(owner), candidates, winner: owner }` and no `PossessionChange`.
  - *Won tackle emits `PossessionContest` then `PossessionChange`*: stronger challenger steals -> journal contains `PossessionContest { previous_owner: Some(owner), candidates, winner: challenger }` followed by `PossessionChange`.
  - *Contested free-ball pickup emits `PossessionContest` then `PossessionChange`*: 2+ candidates on free ball -> journal contains `PossessionContest { previous_owner: None, candidates, winner }` followed by `PossessionChange`.
  - *Uncontested free-ball pickup emits no `PossessionContest`*: single candidate on free ball -> journal contains only `PossessionChange`.
  - *Teammates-only nearby emits no `PossessionContest`*: owner with only teammates inside `1.0` m -> no journal events.
- **`ynwa-core/src/tests/journal_tests.rs` & `codec_tests.rs`** (traces to `Complete 9-Variant JournalEvent Wire Contract` and `Player-referencing journal events are self-identifying`):
  - JSON Lines serialization round-trip of `JournalEvent::PossessionContest` (both `previous_owner: Some(_)` and `None`).
- **`ynwa-core/src/tests/replay_tests.rs`** (traces to `Possession contest event is serialized and ignored by physics-only replay`):
  - Replaying a journal containing `PossessionContest` (without `PossessionChange`) leaves `ball_state` and `player_states` unchanged.
- **`ynwa-player/src/ui_tests.rs`**:
  - Formatting tests for all three contest display cases (defended, tackled, loose ball).

