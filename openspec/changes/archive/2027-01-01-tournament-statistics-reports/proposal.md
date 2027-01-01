# Proposal

## Why

During tactical balancing of template teams, `tools/tournament.py` currently extracts only final goals (`score`) and produces `results.txt` and `standings.txt`. Without tournament-wide team and player statistical summaries, diagnosing why one formation dominates or spotting under-involved ("invisible") and over-involved players requires manual inspection of individual `.jsonl` recordings.

## What Changes

- Extend `tools/tournament.py` to read both `header.config.players` (mapping player indices to team and squad number; player names are not part of tournament reports) and `footer.team_stats` / `footer.player_stats` from each match recording before discarding temporary files.
- Aggregate absolute team and player statistics across the entire tournament, and recompute percentage metrics (`possession_pct`, `play_time_pct`, `pass_accuracy_pct`, `tackle_success_pct`, `dribble_success_pct`, `shot_conversion_pct`) from tournament-wide sums rather than averaging per-match percentages.
- Write two additional human-readable, space-aligned reports under `<output>/<run>/`:
  - `team_stats.txt`: narrow per-metric tables for each team statistic showing tournament totals and per-match averages, plus separate narrow tables for recomputed percentage metrics.
  - `player_stats.txt`: players identified by `(team_id, number)` only (no player names), per-metric **Top 5** and **Bottom 5** leaderboards across all outfield players (`number != 1`) from all teams (excluding players with zero denominator attempts from percentage bottom/top rankings), plus a dedicated goalkeeper (`number == 1`) summary section (`saves`, `goals_conceded`, `touches`, `passes`, `accurate_passes`, `pass_accuracy_pct`, `recoveries`, `distance_covered`).
- Update `tools/test_tournament.py` (or tournament unit tests) to verify aggregation, percentage recomputation, goalkeeper separation, and report formatting.

## Capabilities

### New Capabilities

_(None — all requirements belong to the existing `tournament` capability.)_

### Modified Capabilities

- `tournament`:
  - **Modifies** `Match Execution via the Simulator and Score Extraction` to extract `team_stats`, `player_stats`, and `header.config.players` metadata from each match recording alongside the final scores.
  - **Adds** `Tournament-Wide Team Statistics Aggregation and Report` defining aggregation across all matches (home and away), exact percentage recomputation from sums, and writing `team_stats.txt`.
  - **Adds** `Tournament-Wide Player Statistics Leaderboards and Goalkeeper Report` defining per-player aggregation keyed by `(team_id, number)`, outfield Top-5 / Bottom-5 rankings per metric (excluding `number == 1` and zero-attempt entries for percentage metrics), dedicated goalkeeper summary, and writing `player_stats.txt`.
  - **Modifies** `Result File Output` so a completed tournament produces four space-aligned reports (`results.txt`, `standings.txt`, `team_stats.txt`, `player_stats.txt`).

### Spec Scenarios Added or Modified

- **Modified**: `Home/away score mapping and failure propagation` (also maps `Team::A`/`Team::B` stats and player slices to home/away teams).
- **Added**:
  - `Statistics text reports written alongside results and standings`
  - `Team statistics sum absolute counters across home and away matches and recompute percentages`
  - `Team possession percentage uses opponent possession totals across the tournament`
  - `Outfield player leaderboards report Top 5 and Bottom 5 across all teams excluding goalkeepers`
  - `Percentage leaderboards exclude players with zero attempts`
  - `Goalkeeper summary reports dedicated goalkeeper statistics including goals conceded`
  - `Deterministic tie-breaking in player leaderboards`
  - `Player names are not reported`

## Impact

- Affected files: `tools/tournament.py`, `tools/test_tournament.py`.
- Depends on `expand-match-statistics` populating expanded `team_stats` and `player_stats` in `RecordFooter` (while gracefully defaulting missing stat keys to `0.0`).
- No Rust crate changes; existing CLI flags and `results.txt` / `standings.txt` formats remain compatible.
