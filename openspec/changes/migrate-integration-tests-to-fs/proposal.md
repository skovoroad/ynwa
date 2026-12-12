# Proposal

> **Status:** Discussion draft — no design, spec deltas, or tasks yet. Open options below should be resolved before formalizing design and specs.

## Why

`ynwa-integration-testing` currently runs its 108 deterministic match scenarios over hand-written raw Lua team directories loaded via `LuaFixtureTeamRepository` (`teams/team_a`, `teams/team_b` with `preamble.lua` and `script.lua`). Once real teams are authored exclusively in FootballScript and compiled through `ynwa-fs-compiler`, keeping integration tests on raw Lua creates a risk of drift: scenario scripts can rely on Lua constructs, direct stdlib calls, or patterns that `ynwa-fs-compiler` never produces (or cannot express), weakening end-to-end confidence. Migrating integration tests to FootballScript also opens the path to removing `LuaFixtureTeamRepository` completely so every match path in the workspace runs through FootballScript.

## What Changes (Discussion Options)

Key design questions to resolve before writing `design.md` and specs:

1. **Handling 1–2 player scenarios vs 11-player FootballScript team assembly:**
   - Existing integration scenarios use minimal 1–2 player rosters (`players/01`, `players/02`) to isolate specific physics/refereeing mechanics, whereas `ynwa_fs_compiler::team::assemble_team` currently enforces a full 11-player team.
   - *Option A:* Allow compiling a partial roster (1..=11 players) in a dedicated compiler/test helper for scenarios while still running full FootballScript parsing, semantic analysis, and Lua codegen on every scenario player.
   - *Option B:* Keep 11-player teams in scenarios (e.g., auto-filling unlisted players with idle `stop` handlers).
2. **Scenario script layout for FootballScript:**
   - *Option A:* Reuse the same `preamble.fs` + 7 `<HandlerKind>.fs` file layout as `teams/` (possibly allowing omitted handlers in test scenarios to default to an idle handler to avoid 1,500+ boilerplate files across 108 scenarios).
   - *Option B:* Allow a compact single-file scenario format (or inline handler blocks) parsed and compiled through the exact same `ynwa-fs-compiler` pipeline.
3. **Removing `LuaFixtureTeamRepository`:**
   - Once all 108 scenarios in `ynwa-integration-testing` compile from FootballScript, evaluate whether `LuaFixtureTeamRepository` has any remaining consumers (or can be deleted cleanly, leaving only FootballScript-compiling repositories in `ynwa-repository`).
   - Check whether any scenarios intentionally exercise low-level engine behaviors unreachable via FootballScript (e.g., exact point kicks or malformed Lua error handling) and whether those belong in `ynwa-script-tests` / `ynwa-core` unit tests instead.

## Capabilities

### New Capabilities

### Modified Capabilities
- `integration-testing` (TBD: scenario team format and FootballScript compilation)
- `scripting-and-protocols` (TBD: potential removal of `LuaFixtureTeamRepository`)

## Impact

- Potentially affected crates: `ynwa-integration-testing`, `ynwa-repository`, `ynwa-fs-compiler`.
- Potentially affected assets: `ynwa-integration-testing/scenarios/` (108 scenarios).

