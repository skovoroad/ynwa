# Spec Delta

## ADDED Requirements

### Requirement: Ball Control Sector Overlay Rendering

`ynwa-player` SHALL render the tactical ball-control forward sector as a pale-gray outline only when the `--show-ball-control-sector` command-line flag is passed; the overlay SHALL be off by default. When enabled, it SHALL be drawn in all three modes (`Play`, `Record`, `Replay`) and only while the ball is free and has a `last_possessing_team`. The outline SHALL originate at the ball, extend along the planar velocity direction, and terminate at the sector radius.

#### Scenario: Sector drawn when the flag is passed and the ball is in flight

- **WHEN** `ynwa-player` is started with `--show-ball-control-sector`, `ball_state.possessed_by` is `None`, `ball_state.last_possessing_team` is `Some(team)`, and planar ball speed is `>= 1.0` m/s
- **THEN** `ynwa-player` renders a pale-gray outline of the forward sector: two straight edges from the ball position along the velocity direction at the sector half-angle, joined by an arc at the sector radius

#### Scenario: Sector is hidden by default

- **WHEN** `ynwa-player` is started without `--show-ball-control-sector`, regardless of ball state
- **THEN** no ball-control sector outline is rendered

#### Scenario: No sector for a possessed ball

- **WHEN** `--show-ball-control-sector` is passed and `ball_state.possessed_by` is `Some(index)`
- **THEN** no ball-control sector outline is rendered, and the ball is drawn attached to its possessor

#### Scenario: No sector for a stationary or neutral free ball

- **WHEN** `--show-ball-control-sector` is passed and `ball_state.possessed_by` is `None` and either `ball_state.last_possessing_team` is `None` or planar ball speed is `< 1.0` m/s
- **THEN** no ball-control sector outline is rendered

## MODIFIED Requirements

### Requirement: CLI Modes, Flag Validation, and Recording Paths

`ynwa-player` SHALL parse `[<teams_path="teams">] [<preambles_path="ynwa-scripts/preambles">] [--team-a <id="team_a">] [--team-b <id="team_b">] [--duration <seconds=120.0>] [--record [--out <dir>]] [--replay <file>] [--show-ball-control-sector]` into `Play`, `Record`, or `Replay` mode. It MUST reject duplicate flags, `--record` with `--replay`, `--out` without `--record`, `--duration` with `--replay`, `--team-a` or `--team-b` with `--replay`, non-positive/non-finite `--duration`, unknown `--*` flags, or `> 2` positional arguments. `--record` MUST stream JSON Lines output to `<out_or_~/.ynwa/games>/game_YYYYMMDD-HHMMSS[_2..].jsonl`.

#### Scenario: Mutually exclusive CLI flags and root shell wrappers
- **WHEN** `ynwa-player` is invoked directly or via `./tools/record_game.sh` / `./tools/replay.sh <recording.jsonl>`
- **THEN** `./tools/record_game.sh` forwards arguments to `ynwa-player --record`, `./tools/replay.sh` opens the `.jsonl` recording in replay mode, and invalid flag combinations (`--record --replay`, `--out` without `--record`, `--duration` with `--replay`, `--duration <= 0`, or `--team-a`/`--team-b` with `--replay`) print an error to `stderr` and exit with code `1`

#### Scenario: Selecting custom team directories in Play and Record modes
- **WHEN** `ynwa-player` is invoked with `--team-a high_press --team-b deep_block`
- **THEN** it loads `<teams_path>/high_press` as `Team::A` and `<teams_path>/deep_block` as `Team::B`

#### Scenario: Truncated replay step count recovery
- **WHEN** `ynwa-player` loads a crashed recording via `--replay` where `record.footer.total_steps == 0`
- **THEN** it computes `effective_steps = ceil(last_journal_timestamp / timestep) as u64` (`0` if `journal` is empty) so playback advances through all recovered events

#### Scenario: Optional ball-control sector flag in every mode
- **WHEN** `ynwa-player` is invoked with `--show-ball-control-sector` alongside `--replay <file>`, `--record`, or no mode flag
- **THEN** the flag is accepted in all three modes (default off), a repeated `--show-ball-control-sector` is rejected, and the overlay is enabled for the session
