## MODIFIED Requirements

### Requirement: Scenario Directory Layout and `{team, number}` Player Resolution

Every scenario in `ynwa-integration-testing/scenarios/<name>/` SHALL contain `initial_state.toml`, `scenario.toml`, optional `final_state.toml`, and `teams/` (`team_a/` and `team_b/` in FootballScript layout compiled in partial-fixture mode, without `preamble.fs`), sharing `<workspace>/ynwa-scripts/preambles/`. All TOML player references MUST use `{ team = "A" | "B", number = u32 }` (`number >= 1`) resolving to a unique player on that team.

#### Scenario: Team loading and tactical number uniqueness validation
- **WHEN** a scenario directory is loaded
- **THEN** `"team_a"` and `"team_b"` are compiled from FootballScript in `teams/` via `FsCompiledTeamRepository` in explicit partial-fixture mode (omitted handler files default to `decision: stop`), `final_state.toml` is parsed only when present, and FootballScript compile errors or referencing `number = 0`, an unknown tactical number, or a duplicate tactical number on a team fails scenario loading with an error

### Requirement: Deterministic Execution, Script Error Fail-Fast, Tolerances, and Artifacts

Scenario execution SHALL build the world strictly at `temperature = 0.0` with a fixed RNG seed, evaluate `run.stop` in declaration order after each step, fail the scenario on any player Lua script error (unlike live play, which logs and continues), and always save `<home>/.ynwa/scenarios/<name>.jsonl` even when assertions fail. `YNWA_SCENARIO=<exact_name>` MUST run only that scenario (or fail listing available names).

#### Scenario: Stop satisfaction, comparison tolerances, accumulated diffs, and replay artifact
- **WHEN** a scenario finishes stepping and compares expectations
- **THEN** `steps` stop triggers at `steps >= limit` and `time` stop triggers at `elapsed_time >= limit`, positions/velocities/stat deltas compare within `1e-4` tolerance, non-empty `expect.journal` requires `1:1` parity in `"exact"` mode or ordered inclusion in `"subsequence"` mode, all mismatches are accumulated into a single readable diff report, and `<home>/.ynwa/scenarios/<name>.jsonl` remains on disk for `./tools/replay.sh` even on failure

