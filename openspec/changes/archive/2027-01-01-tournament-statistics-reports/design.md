# Design

## Context

`tools/tournament.py` currently parses only `footer["team_stats"]["A"|"B"]["values"]["score"]` from each match's `.jsonl` recording and writes `results.txt` and `standings.txt`. Each `.jsonl` recording already starts with a `header` line containing `config.players` (ordered identically to `footer.player_stats`, each entry carrying `team` `"A"`/`"B"` and `number`; `name` is present in the header but football player names are not a supported tournament report concept and are ignored) and ends with a `footer` line containing `elapsed_time`, `team_stats`, and `player_stats`.

With `expand-match-statistics`, `RecordFooter` carries expanded absolute counters (and per-match percentages) for both teams and all 22 players.

## Goals / Non-Goals

**Goals:**
- Read both `header` (line 1) and `footer` (last non-empty line) of each match recording in `tools/tournament.py` without loading intermediate journal event lines into memory.
- Aggregate absolute team and player stats across all matches of a tournament and recompute percentages from tournament-wide sums.
- Produce clean, space-aligned `team_stats.txt` and `player_stats.txt` (outfield Top 5 / Bottom 5 per metric + dedicated Goalkeepers section) alongside `results.txt` and `standings.txt`.

**Non-Goals:**
- Automated balance-threshold pass/fail checks or synthetic hack-bot runners (separate later task).
- Derived anomaly/concentration indices (e.g., Gini, "invisible player" heuristic flags — explicitly deferred).
- Changing simulator CLI flags or Rust crates.

## Decisions

### 1. Streaming First-and-Last-Line Reading of Recordings
- **Decision**: Read only the first non-empty line (`header`) and the last non-empty line (`footer`) from each `.jsonl` file (iterating line-by-line rather than `read_text().splitlines()`).
- **Rationale**: A 180-second match recording can be several megabytes of journal events; reading line-by-line while retaining only `first_line` and `last_line` keeps memory usage `O(line_size)` even for large multi-round tournaments.

### 2. Data Model for Aggregation
- **Decision**: Introduce two plain `@dataclass` accumulators in `tools/tournament.py`:
  - `TeamStatTotals(team: str)` holding `played`, `elapsed_time`, `opponent_possession_time`, `goals_conceded`, and a `dict[str, float]` of summed absolute team counters.
  - `PlayerStatTotals(team: str, number: int)` keyed by `(team_id, number)` holding `played`, `goals_conceded`, and a `dict[str, float]` of summed absolute player counters.
- **Rationale**: Data-driven metric definitions (a declarative list of metric descriptors specifying key, label, formatting, and optional `(num_key, den_key)` percentage formula) keep formatting, sorting, and test coverage concise without copy-pasting 20 nearly identical blocks.

### 3. Recomputing Percentages from Tournament Sums
- **Decision**: Ignore any `*_pct` keys in `RecordFooter` during tournament aggregation; sum only absolute keys (`possession_time`, `play_time`, `elapsed_time`, `score`, `shots`, `passes`, `accurate_passes`, `tackles`, `successful_tackles`, `dribbles`, `successful_dribbles`, etc.) and recompute percentages from the tournament totals via `safe_pct(num, den)`.
- **Rationale**: Averaging per-match percentages weights low-volume matches equally with high-volume matches and distorts results. Recomputing from sums is exact.

### 4. Outfield Leaderboards and Goalkeeper Separation
- **Decision**: Partition aggregated players into `outfield = [p for p in players if p.number != 1]` and `goalkeepers = [p for p in players if p.number == 1]`; identity is `(team_id, number)` only, with no name column in any player table.
  - For each outfield metric, build Top 5 (`sorted(eligible, key=lambda p: (-val(p), p.team, p.number))[:5]`) and Bottom 5 (`sorted(eligible, key=lambda p: (val(p), p.team, p.number))[:5]`).
  - For percentage metrics, `eligible` filters to players with `denominator > 0`; if `eligible` is empty, print `(no eligible players)` rather than crashing.
  - Render a dedicated `Goalkeepers` table ordered by `(team asc, number asc)` with `team`, `number`, `saves`, `goals_conceded`, `touches`, `passes`, `accurate_passes`, `pass_accuracy_pct`, `recoveries`, `distance_covered`.
- **Rationale**: Including goalkeepers in outfield Bottom 5 tables fills every offensive/distance Bottom 5 with `#1` players and hides under-involved outfield players. Separating them yields actionable tables for both roles.

### 5. Compatibility with Existing `play_match` / Test Doubles
- **Decision**: Return a `MatchSummary(home_score, away_score, elapsed_time, home_team_stats, away_team_stats, home_players, away_players)` from `read_match_summary(recording_path)` (and `play_match`), gracefully handling recordings where `header.config.players` or `footer.player_stats` is empty (e.g., minimal unit-test fakes) by defaulting missing stat keys to `0.0`.
- **Rationale**: Keeps `tools/test_tournament.py` clean and prevents brittle failures if a recording omits an optional stat key.

## Risks / Trade-offs

- **Risk: Wide `team_stats.txt` table**. Displaying all 15+ absolute counters, per-match averages, and 6 percentages on a single row would exceed readable terminal width.
  - *Mitigation*: Format `team_stats.txt` as narrow space-aligned tables: a `Matches` table (`team`, `played`), one table per absolute metric (`team`, `total`, `per_match`), and one table per percentage metric (`team`, `pct`). No team results table exceeds four columns.
- **Risk: Small tournaments with fewer than 5 outfield players**. Slicing `[:5]` naturally outputs all available players without error.

## Test strategy

All tests live in `tools/test_tournament.py` (run via `python3 -m unittest discover -s tools -p "test_*.py"`), targeting maximum branch, boundary, and error-path coverage for all new code:

- **Recording summary extraction, streaming & error paths** (traces to *Home/away score mapping and failure propagation*):
  - Multi-line `.jsonl` recording with `header.config.players`, intermediate `event` lines, and `footer.team_stats`/`player_stats`; verifies intermediate lines are skipped, `Team::A` maps to `home`, `Team::B` maps to `away`, and missing stat keys default to `0.0`.
  - Error paths raising `TournamentError`: empty recording file, malformed JSON in header or footer, missing `team_stats`/`A`/`B` in footer, and non-zero simulator exit status.
  - Edge cases: single-line footer-only recording (no header), mismatched `player_stats` vs `header.config.players` lengths without `IndexError`.
- **Team aggregation, all 6 percentages & averages** (traces to *Team statistics sum absolute counters* & *Team possession percentage uses opponent possession totals*):
  - Multi-match test across home and away games explicitly checking all 6 recomputed team percentages (`possession_pct` using opponent totals, `play_time_pct` across matches with differing `elapsed_time`, `pass_accuracy_pct`, `tackle_success_pct`, `dribble_success_pct`, `shot_conversion_pct`), verifying precomputed `*_pct` keys in `RecordFooter` are ignored in favor of exact ratio of sums, plus zero-denominator (`0.0%`) and `played == 0` guard.
  - Verifies per-match averages in `team_stats.txt` and row ordering matching `standings.txt` (`points desc, GD desc, GF desc, team_id asc`).
- **Outfield Top 5 / Bottom 5, home/away merging & goalkeeper exclusion** (traces to *Outfield player leaderboards report Top 5 and Bottom 5*):
  - Synthetic 3-team tournament (30 outfield + 3 goalkeepers) across home (`Team::A`) and away (`Team::B`) matches verifying `(team_id, number)` merges home and away appearances into a single row, exact 5-row Top/Bottom limits, and complete absence of `number == 1` from outfield leaderboards.
  - Small tournament with `< 5` outfield players (e.g., 4 total) confirming all available players are rendered without padding or error.
- **Zero-attempt exclusion & all 4 player percentage metrics** (traces to *Percentage leaderboards exclude players with zero attempts*):
  - Verifies all 4 player percentage metrics (`pass_accuracy_pct`, `tackle_success_pct`, `dribble_success_pct`, `shot_conversion_pct`) recompute from multi-match sums (`1/1` + `0/3` -> `25.0%`, not `50.0%`).
  - Player with `0/3` (`0.0%`, non-zero denominator) is included in Bottom 5 while player with `0/0` is excluded; all-zero eligible set renders `(no eligible players)` cleanly.
- **Goalkeeper summary & goals conceded** (traces to *Goalkeeper summary reports dedicated goalkeeper statistics*):
  - Verifies `#1` rows across teams include `saves`, `goals_conceded` summed across both home (opponent = `away_score`) and away (opponent = `home_score`) matches, `passes`, `accurate_passes`, `pass_accuracy_pct`, `touches`, `recoveries`, `distance_covered`.
- **Deterministic tie-breaking, alignment & recording discard** (traces to *Deterministic tie-breaking* & *Statistics text reports written alongside results and standings*):
  - Verifies equal-value ties order by `(team_id asc, number asc)` in BOTH Top 5 and Bottom 5.
  - End-to-end `tournament.main` test both with `--keep-recordings` and with default temporary recording discard checking all four space-aligned reports (`results.txt`, `standings.txt`, `team_stats.txt`, `player_stats.txt`) exist, are populated, and use `team_id` folder names rather than `display_name`.

