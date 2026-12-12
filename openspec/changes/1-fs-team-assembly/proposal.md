# Proposal

## Why

`ynwa-fs-compiler` can parse, type-check, and emit Lua for a single preamble or a single handler, but compiling an entire football team (1 preamble + 11 players × 7 mandatory reaction handlers) requires team-level validation, fail-fast preamble short-circuiting, grouped per-player/per-handler diagnostics, cross-team unused preamble block/constant warnings, and assembling each player's 7 Lua handler functions into a runnable player script.

## What Changes

- Add a `team` assembly module to `ynwa-fs-compiler` exposing `TeamSource`, `PlayerSource`, `CompiledTeam`, `TeamDiagnostic` (tagged by `TeamDiagnosticLocation::{Preamble, Handler { player, handler }}`), and `assemble_team(&TeamSource, &AnalysisConfig) -> Result<(CompiledTeam, Vec<TeamDiagnostic>), Vec<TeamDiagnostic>>`.
- Validate team structure (`11` players numbered `1..=11`, each with all `7` `HandlerKind` entries), parse and check the preamble once (stopping immediately on preamble errors without cascading across 77 handlers), check all 77 handlers with `current_player = Some(n)`, and emit cross-team `UnusedPreambleBlock` and `UnusedPreambleConstant` warnings for preamble symbols never referenced by any reachable block or handler.
- Emit `CompiledTeam { preamble_lua: String, player_scripts: [String; 11] }` where each player's script concatenates its 7 emitted Lua handler functions (`function i_have_ball() ... end`, ..., `function i_have_set_piece() ... end`) ready for `ynwa-decisions`.
- Add comprehensive parameterized unit tests in `ynwa-fs-compiler` and an end-to-end compiled-team test in `ynwa-script-tests`.

## Capabilities

### New Capabilities

### Modified Capabilities
- `football-script`:
  - Adds requirement `FootballScript Team Assembly` with scenarios:
    - `Assembling a valid 11x7 team compiles preamble and all player scripts`
    - `Preamble errors short-circuit team assembly without cascading across 77 handlers`
    - `Handler errors are collected and grouped by player and handler kind`
    - `Cross-team warnings detect unused preamble blocks and constants`

## Impact

- Modified crates: `ynwa-fs-compiler` (new `team` module, `UnusedPreambleBlock` / `UnusedPreambleConstant` diagnostic kinds), `ynwa-script-tests` (e2e compiled-team test).
- `ynwa-fs-compiler` remains zero-dependency on other YNWA crates.
- Updated spec: `openspec/specs/football-script/spec.md`.

