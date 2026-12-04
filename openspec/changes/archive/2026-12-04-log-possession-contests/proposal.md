# Proposal

## Why

When a ball owner wins a tackle contest and retains possession, `BallPossessionSystem` returns without emitting any journal event. As a result, match logs and the player UI cannot distinguish between a defender losing a tackle contest and a defender never entering the contest radius (for example, being blocked by cooldown or missing the ball), and downstream statistics/UI have no record of tackles defended or contested loose-ball duels.

## What Changes

- Add a `PossessionContest` variant to `JournalEvent` (expanding the wire contract from 8 to 9 variants) with self-identifying player references (`JournalPlayerRef { player_index, team, number }`) for `previous_owner: Option<JournalPlayerRef>`, `candidates: Vec<JournalPlayerRef>`, and `winner: JournalPlayerRef`.
- Emit `JournalEvent::PossessionContest` from `BallPossessionSystem` on every multi-candidate contest (`candidates.len() >= 2`) — whether the current owner retains possession, a challenger steals the ball, or multiple players contest a free ball. Do not emit `PossessionContest` for uncontested single-player free-ball pickups.
- Treat `JournalEvent::PossessionContest` as a no-op during physics-only replay in `ynwa-core/src/replay.rs` (like `External`).
- Format `JournalEvent::PossessionContest` in `ynwa-player`'s event panel and handle the new variant in `ynwa-integration-testing`.

## Capabilities

### New Capabilities
<!-- None -->

### Modified Capabilities
- `recording-and-replay`:
  - Modify `Complete 8-Variant JournalEvent Wire Contract` (renamed/updated to 9 variants) to include `PossessionContest` as a diagnostic/semantic event ignored by physics-only replay.
  - Modify `Player-referencing journal events are self-identifying` with added scenario `Possession contest names its participants, previous owner, and winner`.
- `core-simulation`:
  - Modify `Ball Possession Candidate Selection and Cooldown` (`Failed tackle activates cooldown without possession transition`) and `Ball Possession Tackle Contest and Winner-Only Wake-Up` (`Deterministic tie-breaking and winner-only wake-up on possession change`, `Owner defends possession against a weaker or equal challenger`, `Stronger challenger steals possession from owner`) so multi-candidate contests emit `JournalEvent::PossessionContest`, plus added scenario `Uncontested free-ball pickup does not emit PossessionContest`.

## Impact

- `ynwa-core/src/journal.rs`: Add `JournalPlayerRef` and `JournalEvent::PossessionContest`.
- `ynwa-core/src/systems/ball_possession.rs`: Record `JournalEvent::PossessionContest` whenever `candidates.len() >= 2` (before `assign_possession` when ownership changes).
- `ynwa-core/src/replay.rs`: Ignore `JournalEvent::PossessionContest` during replay.
- `ynwa-player/src/ui.rs`: Render `JournalEvent::PossessionContest` in the event log panel.
- `ynwa-integration-testing/src/compare.rs`: Handle `JournalEvent::PossessionContest` in exhaustive `JournalEvent` match.
- Unit tests in `ynwa-core/src/tests/{ball_possession_tests,journal_tests,replay_tests,codec_tests}.rs` and `ynwa-player/src/ui_tests.rs`.

