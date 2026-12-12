## MODIFIED Requirements

### Requirement: Tournament CLI Parameters and Defaults

The tournament runner SHALL accept, as command-line arguments: a list of team identifiers (resolved against SQLite via `ynwa-simulator`), an optional SQLite database path (`--db <path>`, defaulting to `ynwa-simulator`'s default database when omitted), the preambles directory, the simulator binary path, the number of rounds, match duration, timestep, temperature, an optional seed, the output directory, a run name, and a recording-retention flag.

#### Scenario: Valid invocation with defaults
- **WHEN** the tournament runner is invoked with a valid team list and defaults for the remaining parameters
- **THEN** it runs a tournament over those teams against the SQLite database with a non-zero temperature and random per-match seeds

### Requirement: Tournament CLI Validation

The runner MUST reject fewer than two teams, a team identifier that does not uniquely resolve against `ynwa-simulator --list-teams` (missing or ambiguous), a non-positive or non-finite duration or timestep, a temperature outside `0.0..=1.0`, or a round count below `1`, printing an error to stderr and exiting non-zero.

#### Scenario: Rejecting malformed input
- **WHEN** the tournament runner is invoked with one team, an unknown or ambiguous team identifier, a non-finite duration, or `rounds < 1`
- **THEN** it prints an error to stderr and exits non-zero

### Requirement: Result File Output

The runner SHALL write two human-readable, space-aligned files under `<output>/<run>/`: `results.txt` (one row per match, listing round, home team, away team, home score, away score, seed, and recording file) and `standings.txt` (team identifier, played, wins, draws, losses, goals for, goals against, goal difference, and points). The recording column SHALL hold the match recording path relative to the run directory (`matches/<file>.jsonl`) when recordings are retained, and `-` when the recording has been discarded. Team identifiers SHALL be the CLI team identifiers passed to the runner.

#### Scenario: Two aligned text reports
- **WHEN** a tournament completes
- **THEN** `results.txt` and `standings.txt` are written under `<output>/<run>/` with space-aligned columns using the team identifiers passed on the CLI
- **AND** every `results.txt` row ends with the recording file reference for that match

