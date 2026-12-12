## ADDED Requirements

### Requirement: FootballScript Team Assembly

`ynwa-fs-compiler` SHALL provide team-level compilation via `assemble_team(&TeamSource, &AnalysisConfig)` over 1 preamble and 11 players (`1..=11`) each supplying all 7 `HandlerKind` reaction handlers. It MUST fail fast on preamble errors, collect handler errors tagged with `(player, HandlerKind)`, report cross-team unused preamble block/constant warnings, and return `CompiledTeam { preamble_lua, player_scripts }`.

#### Scenario: Assembling a valid 11x7 team compiles preamble and all player scripts
- **WHEN** `assemble_team` compiles a valid `TeamSource` with 1 preamble and 11 players each providing all 7 `HandlerKind` handlers
- **THEN** it returns `Ok((CompiledTeam, warnings))` where `preamble_lua` is the emitted team preamble and each of the 11 `player_scripts` contains all 7 global Lua handler functions ready for `stdlib.lua`'s `make_decision()`

#### Scenario: Preamble errors short-circuit team assembly without cascading across 77 handlers
- **WHEN** the team preamble contains a syntax or semantic error and one or more handlers also contain errors
- **THEN** `assemble_team` stops after preamble validation and returns `Err` containing only `Preamble`-tagged diagnostics without running handler checks

#### Scenario: Handler errors are collected and grouped by player and handler kind
- **WHEN** the preamble is valid and multiple handlers across different players contain syntax or semantic errors (even if other handlers or the preamble emit warnings)
- **THEN** `assemble_team` validates all 77 handlers, returns `Err` containing only error diagnostics tagged by their exact `(player_number, HandlerKind)`, and preserves deterministic player (`1..=11`) and `HandlerKind::ALL` ordering

#### Scenario: Cross-team warnings detect unused preamble blocks and constants
- **WHEN** a valid team compiles with preamble blocks or constants that are never referenced by any handler (directly or transitively via `use`), or with warnings inside preamble blocks or handlers
- **THEN** `assemble_team` succeeds (`Ok`) and returns all `Severity::Warning` diagnostics: retained preamble-internal warnings and cross-team `UnusedPreambleBlock`/`UnusedPreambleConstant` warnings tagged with `Preamble`, alongside any per-handler warnings (including `SelfInTeammatesList` for `current_player = Some(n)`)

