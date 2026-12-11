## MODIFIED Requirements

### Requirement: Headless Simulator CLI Flags and Validation

`ynwa-simulator` SHALL parse `--db <path>` (default local SQLite database `~/.ynwa/ynwa.db` auto-seeded when absent), `--list-teams`, `--preambles <dir="ynwa-scripts/preambles">`, `--team-a <query>`, `--team-b <query>`, `--out <path>`, `--seed <u64>`, `--temperature <f32=0.7>`, `--timestep <f32=1/60>`, and `--duration <f32=120.0>`. `--team-a` and `--team-b` have no default values and MUST be supplied whenever `--list-teams` is not passed. It MUST reject duplicate/unknown flags, positional arguments, missing `--team-a` or `--team-b` in match mode, `--list-teams` combined with match-execution flags, invalid numeric ranges, or unresolved/ambiguous team queries with an error to `stderr` and exit code `1`.

#### Scenario: Default CLI execution and flag validation
- **WHEN** `ynwa-simulator` is invoked with `--team-a arsenal --team-b derby` (with or without `--db <path>`) or `--list-teams`
- **THEN** it opens/auto-seeds the SQLite database, resolves `--team-a` and `--team-b` via `TeamStore::resolve_team` (or prints `UUID | display_name` and exits `0` for `--list-teams`), defaults `preambles = "ynwa-scripts/preambles"`, `temperature = 0.7`, `timestep = 1.0 / 60.0`, and `duration = 120.0`, and rejects missing `--team-a`/`--team-b`, invalid/conflicting flags, or out-of-range numeric values with an error to `stderr` and exit code `1`
