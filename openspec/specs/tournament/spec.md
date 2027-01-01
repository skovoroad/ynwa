# Tournament Specification

## Purpose

Runs a round-robin tournament over a list of teams by driving the `ynwa-simulator` binary, extracting final scores from match recordings, and reporting aggregate standings.

## Requirements

### Requirement: Tournament CLI Parameters and Defaults

The tournament runner SHALL accept, as command-line arguments: a list of team identifiers, the teams directory, the templates directory (`--templates`, defaulting to `templates`), the preambles directory, the simulator binary path, the number of rounds, match duration, timestep, temperature, an optional seed, the output directory, a run name, and a recording-retention flag.

#### Scenario: Valid invocation with defaults
- **WHEN** the tournament runner is invoked with a valid team list and defaults for the remaining parameters
- **THEN** it runs a tournament over those teams using `teams`, `templates`, and `ynwa-scripts/preambles` with a non-zero temperature and random per-match seeds

### Requirement: Tournament CLI Validation

The runner MUST reject fewer than two teams, a missing teams directory, a missing templates directory, a team identifier whose folder is missing from the teams directory, a non-positive or non-finite duration or timestep, a temperature outside `0.0..=1.0`, or a round count below `1`, printing an error to stderr and exiting non-zero.

#### Scenario: Rejecting malformed input
- **WHEN** the tournament runner is invoked with one team, a missing team folder, a missing `--templates` directory, a non-finite duration, or `rounds < 1`
- **THEN** it prints an error to stderr and exits non-zero

### Requirement: Double Round-Robin Schedule

The tournament SHALL generate a double round-robin schedule: within one round every ordered pair `(home, away)` of distinct teams plays exactly once, and the schedule repeats this for the configured number of rounds, so every unordered pair meets an equal number of times as each side.

#### Scenario: Balanced home-and-away pairings
- **WHEN** a tournament of `N` teams and `R` rounds is scheduled
- **THEN** each round contains exactly `N * (N - 1)` matches, each ordered pair `(home, away)` appears exactly `R` times, and each unordered pair appears `2 * R` times total (equally split between the two sides)

### Requirement: Match Execution via the Simulator and Score Extraction

For each scheduled match the runner SHALL invoke `ynwa-simulator` with home as `--team-a`, away as `--team-b`, `--teams`, `--templates`, `--preambles`, simulation parameters, an output path, and a per-match seed. It SHALL extract `header.config.players` (team and number only), `footer.elapsed_time`, `team_stats`, and `player_stats` (`Team::A` home, `Team::B` away), aborting non-zero on simulator failure.

#### Scenario: Home/away score mapping and failure propagation
- **WHEN** a match is run with team `X` as home (`--team-a`) and team `Y` as away (`--team-b`)
- **THEN** `ynwa-simulator` receives `--templates <templates_dir>`, `Team::A`'s score, team statistics, and player statistics are credited to `X`, and `Team::B`'s score, team statistics, and player statistics are credited to `Y`
- **AND** if `ynwa-simulator` exits non-zero the tournament aborts with a non-zero exit status instead of writing a partial result

### Requirement: Reproducible Per-Match Seeding

The runner SHALL assign a fresh random seed to every match by default and MUST record the seed used for each match in the results output. When a fixed `--seed` is provided, the runner SHALL derive each match's seed deterministically from it so the entire tournament is reproducible.

#### Scenario: Random seeds are recorded and a fixed seed is deterministic
- **WHEN** a tournament runs with the default (random) seeding
- **THEN** every match row in `results.txt` includes the seed that produced it, so any single match can be re-run identically
- **AND** running the same tournament twice with the same fixed `--seed`, team list, and parameters produces identical `results.txt`

### Requirement: Release Build Before Running

Before running any matches, the tournament tool SHALL ensure the release `ynwa-simulator` binary is built, so the tournament works even when the project has only been built in debug.

#### Scenario: Missing release binary is built first
- **WHEN** the tournament tool starts
- **THEN** it ensures the release `ynwa-simulator` binary is built before the first match is executed

### Requirement: Standings Computation and Ordering

The runner SHALL accumulate, per team, matches played, wins, draws, losses, goals for, goals against, and goal difference, and SHALL assign points on a 3-point system (3 for a win, 1 for a draw, 0 for a loss). The standings SHALL be ordered by points descending, then goal difference descending, then goals for descending, then team identifier ascending.

#### Scenario: Points and deterministic tie-break ordering
- **WHEN** all matches of a tournament are complete
- **THEN** each team's points equal `3 * wins + draws`, and goals for and goals against sum across all its matches (home and away)
- **AND** teams are ordered by points, then goal difference, then goals for, then team identifier

### Requirement: Result File Output

The runner SHALL write four human-readable, space-aligned files under `<output>/<run>/`: `results.txt`, `standings.txt`, `team_stats.txt`, and `player_stats.txt`. The recording column in `results.txt` SHALL hold `matches/<file>.jsonl` when recordings are retained and `-` otherwise, and team identifiers SHALL be the `teams/` folder names.

#### Scenario: Two aligned text reports
- **WHEN** a tournament completes
- **THEN** `results.txt` and `standings.txt` are written under `<output>/<run>/` with space-aligned columns, team identifiers are folder names rather than display names, and every `results.txt` row ends with the recording file reference for that match

#### Scenario: Statistics text reports written alongside results and standings
- **WHEN** a tournament completes
- **THEN** `team_stats.txt` and `player_stats.txt` are also written under `<output>/<run>/` with space-aligned columns using team folder names, `team_stats.txt` uses narrow per-metric tables rather than one wide team row, and players are identified by team folder name and squad number without player names

### Requirement: Tournament-Wide Team Statistics Aggregation and Report

The runner SHALL sum all absolute team statistics across home and away matches, compute per-match averages and tournament percentages from sums (`0.0` on missing key or zero denominator), and write `team_stats.txt`. The report SHALL use narrow per-section tables: `Matches` (`team`, `played`), one table per absolute metric (`team`, `total`, `per_match`), and one table per percentage metric (`team`, `pct`).

#### Scenario: Team statistics sum absolute counters across home and away matches and recompute percentages
- **WHEN** team `alpha` plays two matches: Match 1 (`passes = 10`, `accurate_passes = 8`, `shots = 4`, `score = 2`) and Match 2 (`passes = 30`, `accurate_passes = 12`, `shots = 6`, `score = 0`)
- **THEN** `team_stats.txt` reports `alpha` with total `passes = 40`, `accurate_passes = 20`, `pass_accuracy_pct = 50.0%` (not `(80% + 40%) / 2 = 60%`), total `shots = 10`, and `shot_conversion_pct = 20.0%` in separate narrow per-metric tables

#### Scenario: Team possession percentage uses opponent possession totals across the tournament
- **WHEN** team `alpha` plays Match 1 with `possession_time = 60.0` vs opponent `40.0`, and Match 2 with `possession_time = 30.0` vs opponent `70.0`
- **THEN** `alpha`'s tournament `possession_pct` is `100 * (60 + 30) / (60 + 40 + 30 + 70) = 45.0%`

### Requirement: Tournament-Wide Player Statistics Leaderboards and Goalkeeper Report

The runner SHALL aggregate absolute player statistics keyed by `(team_id, squad_number)` across the tournament without reading player names, recompute per-player percentages from tournament sums, track `goals_conceded` for goalkeepers (`number == 1`), and write `player_stats.txt` with Top-5 and Bottom-5 tables across all outfield players (`number != 1`) per metric plus a dedicated Goalkeepers table; players SHALL be identified only by `team` and `number` columns.

#### Scenario: Outfield player leaderboards report Top 5 and Bottom 5 across all teams excluding goalkeepers
- **WHEN** a tournament of 3 teams (30 outfield players and 3 goalkeepers) finishes
- **THEN** `player_stats.txt` reports at most 5 entries in Top 5 and at most 5 entries in Bottom 5 for each outfield metric (`touches`, `possession_time`, `distance_covered`, `goals`, `assists`, `shots`, `shot_conversion_pct`, `passes`, `accurate_passes`, `pass_accuracy_pct`, `passes_received`, `tackles`, `successful_tackles`, `tackle_success_pct`, `dribbles`, `successful_dribbles`, `dribble_success_pct`, `recoveries`, `turnovers`), and no player with `number == 1` appears in any outfield Top 5 or Bottom 5 table

#### Scenario: Percentage leaderboards exclude players with zero attempts
- **WHEN** an outfield player has `shots = 0` across the entire tournament while other outfield players have `shots > 0`
- **THEN** that player is excluded from the `shot_conversion_pct` Top 5 and Bottom 5 tables instead of appearing with `0.0%`

#### Scenario: Goalkeeper summary reports dedicated goalkeeper statistics including goals conceded
- **WHEN** a tournament completes with 3 teams
- **THEN** `player_stats.txt` includes a Goalkeepers section with one row per team's `#1` player showing `saves`, `goals_conceded`, `touches`, `passes`, `accurate_passes`, `pass_accuracy_pct`, `recoveries`, and `distance_covered`, with no player name column

#### Scenario: Deterministic tie-breaking in player leaderboards
- **WHEN** multiple outfield players share the same metric value
- **THEN** Top 5 orders ties by `(team_id asc, number asc)` and Bottom 5 orders ties by `(team_id asc, number asc)` so repeated runs on identical inputs produce byte-identical `player_stats.txt`

#### Scenario: Player names are not reported
- **WHEN** a recording header contains player `name` fields
- **THEN** `player_stats.txt` identifies players only by `team` and `number` columns and does not include any player names

### Requirement: Recording Retention

The runner SHALL write each match recording to a temporary location and delete it after extracting the score, unless a retention flag is set, in which case recordings SHALL be kept under `<output>/<run>/matches/`.

#### Scenario: Default discard vs retained recordings
- **WHEN** a tournament runs without the retention flag
- **THEN** no recording files remain after the run
- **AND** with the retention flag set, each match's `.jsonl` recording is kept under `<output>/<run>/matches/`
