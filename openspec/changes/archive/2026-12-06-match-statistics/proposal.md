# Proposal

## Why

Only the score is currently counted, journaled, and shown. The user wants possession percentage (excluding free-ball time), shots, passes, pass accuracy, tackles, and dribbles counted during the match, shown in the UI, and persisted in the recording footer so matches can be analyzed in batch from their logs.

## What Changes

- Add a football-side, event-sourced statistics engine that derives per-team stats from the journal: possession time, shots, passes, accurate passes, tackles, successful tackles, dribbles, and successful dribbles.
- Record `BallControlAchieved { team }` and `BallControlLost { team }` journal events (as `External`) in `FootballGameManager`, delimiting tactical control as explicit intervals.
- Provide a pure `compute_match_stats(journal, now)` in `ynwa-football` that is the single source of truth, identical for live UI, replay UI, and footer.
- Materialize computed stats into `team_stats` before journal finalization so they land in `RecordFooter`.
- Derive dribbles as possession contests won by the ball owner: the same duel that is a tackle for the defender is a dribble attempt for the carrier, successful when the carrier retains the ball.
- Display possession %, shots, passes, pass accuracy, tackles, tackle success, dribbles, and dribble success in the right-hand control panel in `Play`, `Record`, and `Replay` modes.
- Extend `ynwa-integration-testing` `[[expect.journal]]` with `ball_control_event` so exact-journal scenarios keep 1:1 parity with the new telemetry.

## Capabilities

### New Capabilities

- `match-statistics`: counting and computing football team statistics (possession, shots, passes, pass accuracy, tackles) from the match journal, and persisting them into the recording footer.

### Modified Capabilities

- `player-client`: `Right-Hand Control Panel and Replay Events Panel` — the panel also shows match statistics, including dribbles and dribble success.
- `integration-testing`: `Journal Expectation Per-Type Schema and Matching Rules` — `[[expect.journal]]` can express ball control intervals.

## Impact

- `ynwa-football`: new `statistics.rs` (`compute_match_stats`, `BallControlEvent { Achieved, Lost }`), `FootballGameManager` records both control events; `TeamStats` and `team_stats` gain `dribbles` and `successful_dribbles`.
- `ynwa-player`: `main.rs` (materialize stats before `finish_journal`), `ui.rs` (stats panel).
- `ynwa-simulator`: `runner.rs` (materialize stats before `finish_journal`).
- `ynwa-integration-testing`: `dto.rs` and `compare.rs` (ball control expectations), exact-journal set-piece scenarios gain the restart achievement entry.
- Tests: `ynwa-football` statistics tests, game-manager journal tests, `ynwa-player` UI tests, `ynwa-integration-testing` DTO and comparison tests.
