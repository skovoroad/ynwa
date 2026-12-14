## MODIFIED Requirements

### Requirement: Scenario Directory Layout and `{team, number}` Player Resolution

Every scenario in `ynwa-integration-testing/scenarios/<name>/` SHALL contain `initial_state.toml`, `scenario.toml`, optional `final_state.toml`, and `teams/` (`team_a/` and `team_b/` in FootballScript layout compiled in partial-fixture mode), sharing `<workspace>/ynwa-scripts/preambles/`. All TOML player references MUST use `{ team = "A" | "B", number = u32 }` (`number >= 1`) resolving to a unique player on that team.

#### Scenario: Team loading and tactical number uniqueness validation
- **WHEN** a scenario directory is loaded
- **THEN** `"team_a"` and `"team_b"` are compiled from FootballScript in `teams/` via `FsCompiledTeamRepository` in explicit partial-fixture mode (omitted handler files default to `decision: stop`, optional `preamble.fs` defaults to empty), `final_state.toml` is parsed only when present, and FootballScript compile errors or referencing `number = 0`, an unknown tactical number, or a duplicate tactical number on a team fails scenario loading with an error
