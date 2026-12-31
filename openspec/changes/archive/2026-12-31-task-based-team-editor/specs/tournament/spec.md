## MODIFIED Requirements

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

### Requirement: Match Execution via the Simulator and Score Extraction

For each scheduled match the runner SHALL invoke the `ynwa-simulator` binary with the home team as `--team-a`, the away team as `--team-b`, `--teams`, `--templates`, `--preambles`, the configured simulation parameters, an explicit output recording path, and a per-match seed; it SHALL then read the two final scores from the recording footer's `team_stats` `score` values and map them back to home and away. A non-zero simulator exit status SHALL abort the tournament with a non-zero exit status.

#### Scenario: Home/away score mapping and failure propagation
- **WHEN** a match is run with team `X` as home (`--team-a`) and team `Y` as away (`--team-b`)
- **THEN** `ynwa-simulator` receives `--templates <templates_dir>`, the recorded `Team::A` score is credited to `X` and the `Team::B` score to `Y`
- **AND** if `ynwa-simulator` exits non-zero the tournament aborts with a non-zero exit status instead of writing a partial result

