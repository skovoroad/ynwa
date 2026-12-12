## MODIFIED Requirements

### Requirement: CLI Modes, Flag Validation, and Recording Paths

`ynwa-player` SHALL parse `[--db <path>]` (default local SQLite database `~/.ynwa/ynwa.db` auto-seeded when absent), `[--list-teams]`, `[--preambles <dir="ynwa-scripts/preambles">]`, `[--team-a <query>]`, `[--team-b <query>]`, `[--duration <seconds=120.0>]`, `[--record [--out <dir>]]`, `[--replay <file>]`, and `[--show-ball-control-sector]` into `ListTeams`, `Play`, `Record`, or `Replay` mode before initializing the `macroquad` window. `--team-a` and `--team-b` have no default values and MUST be supplied in `Play` and `Record` modes. Invalid flag combinations or values MUST print an error to `stderr` and exit with code `1` without opening a GUI window.

#### Scenario: Mutually exclusive CLI flags and root shell wrappers
- **WHEN** `ynwa-player` is invoked directly or via `./tools/record_game.sh` / `./tools/replay.sh <recording.jsonl>`
- **THEN** `./tools/record_game.sh` forwards arguments to `ynwa-player --record`, `./tools/replay.sh` opens the `.jsonl` recording in replay mode, and invalid flag combinations (`--record --replay`, `--list-teams` with match/replay flags, `--out` without `--record`, `--duration` with `--replay`, `--duration <= 0`, missing `--team-a`/`--team-b` in `Play`/`Record`, or `--team-a`/`--team-b` with `--replay`) print an error to `stderr` and exit with code `1` without opening a GUI window

#### Scenario: Selecting custom team directories in Play and Record modes
- **WHEN** `ynwa-player` is invoked with `--team-a arsenal --team-b derby` (with optional `--db <path>`) or `--list-teams`
- **THEN** it opens/auto-seeds the SQLite database, resolves `Team::A` and `Team::B` via `TeamStore::resolve_team` and compiles them via `CompiledTeamRepo` (or prints `UUID | display_name` and exits `0` without opening a GUI window for `--list-teams`)

#### Scenario: Truncated replay step count recovery
- **WHEN** `ynwa-player` loads a crashed recording via `--replay` where `record.footer.total_steps == 0`
- **THEN** it computes `effective_steps = ceil(last_journal_timestamp / timestep) as u64` (`0` if `journal` is empty) so playback advances through all recovered events

#### Scenario: Optional ball-control sector flag in every mode
- **WHEN** `ynwa-player` is invoked with `--show-ball-control-sector` alongside `--replay <file>`, `--record`, or no mode flag
- **THEN** the flag is accepted in all three modes (default off), a repeated `--show-ball-control-sector` is rejected, and the overlay is enabled for the session
