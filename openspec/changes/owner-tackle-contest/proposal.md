# Proposal

## Why

Two closely related issues in `BallPossessionSystem` break live-match tackling:

1. **No owner defense in tackle contests**: when the ball is possessed by a player, `find_nearby_players` excludes the entire possessing team — including the current owner. Any single opponent entering the `1.0` m radius steals the ball automatically without invoking `select_winner`, leaving `tackle_rate` effectively unused during live matches.
2. **Tackle bounce / jitter after `POSSESSION_COOLDOWN` was lowered to `0.2` s**: `recalibrate-speed-and-shot-power` reduced the single shared `POSSESSION_COOLDOWN` from `1.0` s to `0.2` s so short passes (`PASS_SPEED = 17` m/s) can be received (`>= 3.4` m). However, on a head-on tackle the new carrier must cross the full `2.0` m capture diameter (`2 × POSSESSION_RADIUS`) past the former owner — which takes `0.295` s at average speed (`6.79` m/s) and up to `0.60` s at minimum speed (`3.33` m/s). At `0.2` s cooldown, the former owner immediately re-contests and steals the ball back `~0.22` s later.

## What Changes

- **Split kick vs tackle cooldowns via `BallState::possession_cooldown_until` (`ynwa-core`)** (**BREAKING**):
  - Replace `BallState::last_possession_change_time: f32` with `BallState::possession_cooldown_until: f32` (initialized to `0.0` so pickup is immediately allowed at `t >= 0.0`).
  - `BallPossessionSystem` keeps its existing `Setup(_)`/`Restart(_)` early return and otherwise skips possession resolution while `timestamp < ball_state.possession_cooldown_until`; it sets `possession_cooldown_until = timestamp + TACKLE_COOLDOWN` (`1.0` s) on every tackle contest (won or defended) and free-ball claim.
  - `ActionSystem` sets `possession_cooldown_until = timestamp + KICK_COOLDOWN` (`0.2` s) on `Decision::Kick`, preserving short-pass reception (`>= 3.4` m) without reintroducing tackle jitter.
- **Owner participation in tackle contests (`ynwa-core`)**:
  - When `ball_state.possessed_by == Some(owner)` and at least one opponent is within `POSSESSION_RADIUS` (`1.0` m), include `owner` alongside the nearby opponents in the `tackle_rate` contest (`select_winner`). Teammates of `owner` remain excluded, and if no opponents are within `1.0` m no contest occurs.
  - Break ties in favor of the current `owner` (so equal `tackle_rate` at `temperature = 0.0` is symmetric between Team A and Team B rather than favoring lower `player_index`); ties on a free ball or solely among challengers continue to break by lower `player_index`.
  - Apply `TACKLE_COOLDOWN` (`1.0` s) after **any** tackle contest, including when the owner retains possession (updating `possession_cooldown_until = timestamp + 1.0` without emitting `PossessionChange` or transitioning players to `DecisionState::Requested`), preventing `0.02` s per-tick re-rolling from collapsing owner retention odds.
- **Exclude `ball_state.possession_cooldown_until` from replay equivalence (`ynwa-core`, `ynwa-football`, `ynwa-integration-testing`)**:
  - `ReplayDriver` does not run `BallPossessionSystem`, and failed tackle attempts advance `possession_cooldown_until` without emitting journal events. Stop updating the cooldown timestamp in `ReplayDriver` and exclude `ball_state.possession_cooldown_until` from lockstep replay state equivalence assertions alongside internal player coordination fields (`is_ready`, `last_error`, `last_decision_time`).
- **Specs & Tests**:
  - Update `core-simulation` (`Game Initialization and Partial State Merging`, `Ball Possession Candidate Selection and Cooldown`, `Ball Possession Tackle Contest and Transition Side Effects`, `Action System Kick Mechanics`).
  - Update `recording-and-replay` (`Replay Pipeline and Observable State Equivalence Contract`).
  - Update unit and replay tests across `ynwa-core`, `ynwa-football`, and `ynwa-integration-testing`.
  - Add two integration scenarios (`tackle_no_bounce_back`, `carrier_retains_vs_weaker_chaser`, each mirrored `_team_a`/`_team_b`) in `ynwa-integration-testing/scenarios/`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `core-simulation`:
  - `Game Initialization and Partial State Merging`: `BallState` initializes `possession_cooldown_until = 0.0` instead of `last_possession_change_time = -1.0`.
  - `Ball Possession Candidate Selection and Cooldown`: return immediately in `Setup(_)`/`Restart(_)` or while `timestamp < possession_cooldown_until`; when `possessed_by == Some(owner)` and opponents are within `1.0` m, `owner` participates in the contest alongside nearby opponents; failed tackle activates the `1.0` s tackle cooldown without possession transition.
  - `Ball Possession Tackle Contest and Transition Side Effects`: `tackle_rate` contest resolves owner-vs-challenger duels with owner-favored tie-breaking, sets `possession_cooldown_until = timestamp + 1.0` on every contest (and free-ball claim), while transition side effects (`ball_state.velocity` sync, `DecisionState::Requested`, `PossessionChange`) still fire only when ownership actually changes.
  - `Action System Kick Mechanics`: `Decision::Kick` sets `possession_cooldown_until = timestamp + 0.2` (`KICK_COOLDOWN`) instead of `last_possession_change_time = timestamp`.
- `recording-and-replay`:
  - `Replay Pipeline and Observable State Equivalence Contract`: exclude `ball_state.possession_cooldown_until` from replay equivalence guarantees alongside `player_states[i].{is_ready, last_error, last_decision_time}`.

## Impact

- `ynwa-core`: `game.rs`, `systems/ball_possession.rs`, `systems/action.rs`, `replay.rs`, and their tests (`ball_possession_tests.rs`, `action_tests.rs`, `replay_tests.rs`).
- `ynwa-football`: lockstep helper in `test_utils.rs` and contest expectation in `tests/serialization_tests.rs`.
- `ynwa-integration-testing`: lockstep helper in `tests/replay.rs`, plus two new scenarios (`tackle_no_bounce_back`, `carrier_retains_vs_weaker_chaser`) with mirrored `_team_a`/`_team_b` variants.
- No Lua preamble, journal event schema, or `ynwa-football` rule changes.
