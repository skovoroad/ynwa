## MODIFIED Requirements

### Requirement: Headless Simulator CLI Flags and Validation

`ynwa-simulator` SHALL parse `--teams <dir="teams">`, `--templates <dir="templates">`, `--preambles <dir="ynwa-scripts/preambles">`, `--team-a <id="team_a">`, `--team-b <id="team_b">`, `--out <path>`, `--seed <u64>`, `--temperature <f32=0.7>`, `--timestep <f32=1/60>`, and `--duration <f32=120.0>`. It MUST reject duplicate flags, unknown flags, positional arguments, `--temperature` outside `0.0..=1.0`, non-finite or `<= 0.0` `--timestep`, or non-finite or `<= 0.0` `--duration` with an error to `stderr` and exit code `1`.

#### Scenario: Default CLI execution and flag validation
- **WHEN** `ynwa-simulator` is invoked with no arguments or valid flag overrides
- **THEN** it defaults to `teams/`, `templates/`, `ynwa-scripts/preambles`, `team_a`, `team_b`, `temperature = 0.7`, `timestep = 1.0 / 60.0`, and `duration = 120.0`
- **AND** invalid flags, duplicate flags (including duplicate `--templates`), or out-of-range numeric values print an error to `stderr` and exit with code `1`

