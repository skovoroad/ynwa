# Proposal

## Why

`ynwa-fs-compiler` now lexes, parses, and semantically validates FootballScript into a typed, resolved IR (`CheckedPreamble` and `CheckedHandler`), and `ynwa-fsc` exposes `parse`, `check`, and `registry`. To execute FootballScript tactics in the existing Lua decision engine (`ynwa-decisions` + `core.lua`/`stdlib.lua`), we need deterministic Lua code generation from the validated IR, a `ynwa-fsc compile` CLI subcommand, and end-to-end execution tests in a real Lua VM.

## What Changes

- Add `HandlerKind` enum (the 7 reaction handlers: `i_have_ball`, `ball_is_free`, `team_has_ball`, `opponent_has_ball`, `team_has_set_piece`, `opponent_has_set_piece`, `i_have_set_piece`) and a `codegen` module (`emit_preamble(&CheckedPreamble) -> String`, `emit_handler(HandlerKind, &CheckedHandler) -> String`) to `ynwa-fs-compiler`.
- Lower every FootballScript construct according to `context/football-script/dsl-spec.md` §4: `_fs_*` name mangling (`_fs_v_*`, `_fs_c_*`, `_fs_blk_*`, `_fs_d`, `_fs_tN`), `do ... end` scoping for `use` and filtered-sorted `for` loops to release Lua 5.4 local slots, parenthesized expressions (protecting unary `--x` from Lua comments), all 4 `for`/`where`/`order by` combinations, typed `+` (`+` vs `..`), typed `==`/`!=` (`==`/`~=` vs `eq_*`), `in` (`is_in_area`), 0- and 1-argument `decision:` with optional `because`, domain literals, and injection-safe string escaping.
- Add `ynwa-fsc compile` subcommand (`--preamble-only` or `--handler <name>`) printing generated Lua to `stdout` (warnings/errors to `stderr`).
- Add comprehensive unit tests for every lowered construct and string-injection security tests in `ynwa-fs-compiler`, CLI tests in `ynwa-fsc`, and end-to-end Lua VM execution tests in `ynwa-script-tests` (compiling FootballScript → executing against `core.lua` + `stdlib.lua` → asserting `Decision` and `reason`).

## Capabilities

### New Capabilities

### Modified Capabilities
- `football-script`:
  - Adds requirement `FootballScript Lua Code Generation` with scenarios:
    - `Emitting preamble constants, blocks, and handlers produces valid isolated Lua`
    - `Expressions, operators, typed equality, and unary minus lower safely to Lua`
    - `Domain literals, calls, and decision statements lower to stdlib Lua contracts`
    - `For loops support all combinations of where and order by with nested slot isolation`
    - `String literal escaping prevents Lua code injection`
    - `Compiled FootballScript executes end-to-end in the Lua VM`
  - Modifies `FootballScript Compiler CLI (ynwa-fsc)` to add scenario:
    - `Compiling preamble and handler files via ynwa-fsc compile`

## Impact

- Modified crates: `ynwa-fs-compiler` (new `codegen` module and `HandlerKind` type), `ynwa-fsc` (new `compile` subcommand and integration tests), `ynwa-script-tests` (dev/normal dependency on `ynwa-fs-compiler` + e2e Lua VM tests).
- `ynwa-fs-compiler` remains zero-dependency on other YNWA crates.
- Updated spec: `openspec/specs/football-script/spec.md`.

