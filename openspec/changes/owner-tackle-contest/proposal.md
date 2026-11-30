# Proposal

## Why

In `BallPossessionSystem`, when the ball is possessed by a player, `find_nearby_players` excludes the entire possessing team — including the current owner. As a result, any single opponent entering the `1.0` m radius steals the ball automatically without invoking `select_winner`, leaving `tackle_rate` effectively unused during live matches (two players rarely enter `1.0` m of a free ball on the exact same `0.02` s tick, and a carrier can never defend possession).

## What Changes

- **Owner participation in tackle contests (`ynwa-core`)**:
  - When `ball_state.possessed_by == Some(owner)` and at least one opponent is within `POSSESSION_RADIUS` (`1.0` m), include `owner` alongside the nearby opponents in the `tackle_rate` contest (`select_winner`). Teammates of `owner` remain excluded, and if no opponents are within `1.0` m no contest occurs.
  - Break ties in favor of the current `owner` (so equal `tackle_rate` at `temperature = 0.0` is symmetric between Team A and Team B rather than favoring lower `player_index`); ties on a free ball or solely among challengers continue to break by lower `player_index`.
  - Apply `POSSESSION_COOLDOWN` (`0.2` s) after **any** tackle contest, including when the owner retains possession (updating `last_possession_change_time = timestamp` without emitting `PossessionChange` or waking players), preventing `0.02` s per-tick re-rolling from turning low steal odds into near-certain steals.
- **Specs & Tests**:
  - Update `core-simulation` (`Ball Possession Candidate Selection and Cooldown` and `Ball Possession Tackle Contest and Transition Side Effects` — adds scenarios for owner-defended 1v1 tackle contests, symmetric owner-favored tie-breaking, and cooldown after a failed tackle).
  - Update existing `ynwa-core/src/tests/ball_possession_tests.rs` tests that relied on automatic 1v1 steals and add unit tests covering owner retention, challenger win, equal-rate tie retention, multi-opponent vs owner contest, and failed-tackle cooldown.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `core-simulation`:
  - `Ball Possession Candidate Selection and Cooldown`: when `possessed_by == Some(owner)` and opponents are within `1.0` m, `owner` participates in the contest alongside nearby opponents (adds `Failed tackle activates cooldown without possession transition` scenario).
  - `Ball Possession Tackle Contest and Transition Side Effects`: `tackle_rate` contest now resolves owner-vs-challenger duels with owner-favored tie-breaking, while transition side effects (`needs_decision`, `PossessionChange`) still fire only when ownership actually changes (adds `Owner defends possession against a weaker or equal challenger` scenario; updates `Deterministic tie-breaking and global wake-up on possession change` scenario).

## Impact

- `ynwa-core/src/systems/ball_possession.rs` and `ynwa-core/src/tests/ball_possession_tests.rs`.
- No replay-format or `ReplayDriver` changes (`ReplayDriver` replays journaled `PossessionChange` events and does not run `BallPossessionSystem`).
- No Lua preamble or `ynwa-football` rule changes.

