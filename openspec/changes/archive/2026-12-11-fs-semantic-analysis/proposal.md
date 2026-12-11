# Proposal

## Why

The FootballScript front end (`ynwa-fs-compiler`) can now tokenize and parse programs into an untyped AST, and `ynwa-fsc` exposes `parse` and `registry`. Before Lua code generation (`fs-lua-codegen`) can emit type-dependent operators (`+` vs `..`, typed `eq_*` helpers) and positionally ordered Lua calls, we need full static semantic analysis producing a validated, typed IR with multi-error collection and warnings.

## What Changes

- Add semantic analysis (`sema`) and typed/resolved IR (`ir`) modules to `ynwa-fs-compiler` exposing `check_preamble` and `check_handler` (with `AnalysisConfig` for registry and grid dimensions, plus optional `current_player` on `check_handler`).
- Extend `DiagnosticKind` with semantic error and warning variants covering file-role validation, name/scope resolution, role mismatches, call/action arguments, type checking, domain bounds (`1..11`, grid bounds, `A0`), `use` cycle detection, Lua local-variable limit, and comprehensive warnings (unused `let`/`for` variables, unreachable code across branches, self-number in `teammates[...]`).
- Add `ynwa-fsc check` subcommand to `ynwa-fsc` for validating preamble and handler files from the command line.
- Add comprehensive parameterized positive and negative tests covering every semantic rule, multi-error collection without cascades, and CLI `check` behavior.

## Capabilities

### New Capabilities

### Modified Capabilities
- `football-script`:
  - Adds requirement `FootballScript Semantic Analysis and Typed IR` with scenarios:
    - `Checking a valid preamble and handler produces a typed, resolved IR`
    - `File-role validation separates preamble declarations from handler statements`
    - `Name resolution, scoping, shadowing, stdlib conflicts, and symbol roles`
    - `Type inference, operator rules, overloaded calls, and decision signatures`
    - `Domain bounds, use-graph acyclicity, and local-variable limit`
    - `Multi-error collection suppresses cascading type errors`
    - `Warnings report unused bindings, unreachable code, and self-player lists without failing compilation`
  - Modifies `FootballScript Compiler CLI (ynwa-fsc)` to add scenario:
    - `Checking preamble and handler files via ynwa-fsc check`

## Impact

- Modified crates: `ynwa-fs-compiler` (new `ir` and `sema` modules, extended `diagnostics`), `ynwa-fsc` (new `check` subcommand and integration tests).
- Updated spec: `openspec/specs/football-script/spec.md`.

