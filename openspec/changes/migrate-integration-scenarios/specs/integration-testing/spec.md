# Spec Delta

## MODIFIED Requirements

### Requirement: Scenario Directory Layout and `{team, number}` Player Resolution

Every scenario in `ynwa-integration-testing/scenarios/<name>/` SHALL contain `initial_state.toml`, `scenario.toml`, optional `final_state.toml`, and `teams/` (`team_a/` and `team_b/` in task-based `players/<NN>/tasks.toml` layout compiled in partial-fixture mode), sharing `<workspace>/ynwa-scripts/preambles/` and `<workspace>/templates/`. All TOML player references MUST use `{ team = "A" | "B", number = u32 }` (`number >= 1`) resolving to a unique player on that team.

#### Scenario: Team loading and tactical number uniqueness validation
- **WHEN** a scenario directory is loaded
- **THEN** `"team_a"` and `"team_b"` are compiled from `teams/` via `FsCompiledTeamRepository` in explicit partial-fixture mode requiring `players/<NN>/tasks.toml` with all 7 handler sections (resolving referenced templates from the configured templates path, defaulting to `<workspace>/templates/`), `final_state.toml` is parsed only when present, and a missing `tasks.toml`, an omitted handler section, an unknown template reference, a FootballScript compile error, or referencing `number = 0`, an unknown tactical number, or a duplicate tactical number on a team fails scenario loading with an error

## REMOVED Requirements

### Requirement: Scenario Team Sets as Canonical Visual Review Data
**Reason**: `ynwa-player` enforces strict 11-player rosters and is being simplified toward replay-only playback, so partial-fixture scenario `teams/` trees cannot and do not need to load directly into `ynwa-player`.
**Migration**: Run the scenario via `cargo test -p ynwa-integration-testing` (optionally with `YNWA_SCENARIO=<name>`) and inspect the persisted `<home>/.ynwa/scenarios/<name>.jsonl` recording via `./tools/replay.sh`.

