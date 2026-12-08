# Proposal

## Why

`ynwa-fs-compiler` is a pure library crate, so experimenting with FootballScript snippets or running an external corpus of test scripts currently requires writing and recompiling Rust tests. Adding a thin standalone CLI binary crate (`ynwa-fsc`) right after `fs-lexer-parser` enables instant interactive experimentation and automated corpus testing without adding CLI or filesystem dependencies to `ynwa-fs-compiler`.

## What Changes

- Add a new binary workspace crate `ynwa-fsc` depending only on `ynwa-fs-compiler` (and `serde_json` for JSON output), using zero-dependency `std::env::args` parsing consistent with `ynwa-player` and `ynwa-simulator`.
- Implement initial subcommands designed to grow naturally as later compiler phases land:
  - `ynwa-fsc parse <file | -> [--json]` — reads FootballScript source from a file or `stdin` (`-`), runs `ynwa_fs_compiler::parse`, prints the AST (`Debug` or JSON) to `stdout` on success (exit code `0`), or prints the diagnostic (human-readable with `line:col` or JSON) to `stderr` on failure (exit code `1`).
  - `ynwa-fsc registry [--json]` — dumps `StdlibRegistry::builtin()` in JSON for external tooling inspection.
  - `--help` / `-h` — prints concise usage and exits with code `0`; invalid CLI arguments or unreadable files print an error to `stderr` and exit with code `2`.
- Keep `ynwa-fs-compiler` completely free of CLI/stdin/filesystem concerns.

## Capabilities

### New Capabilities

### Modified Capabilities
- `football-script`:
  - Adds requirement `FootballScript Compiler CLI (ynwa-fsc)` with scenarios:
    - `Parsing a valid FootballScript file or stdin exits with status 0`
    - `Lexical or syntax errors report diagnostics to stderr and exit with status 1`
    - `Registry subcommand outputs the builtin stdlib catalog as JSON`
    - `Invalid CLI usage or unreadable input exits with status 2`
- `architecture`:
  - Modifies `Acyclic Workspace Crate Dependency Graph` to register `ynwa-fsc` -> `ynwa-fs-compiler` (adds scenario `Standalone FootballScript CLI crate`).

## Impact

- New crate: `ynwa-fsc/` added to root `Cargo.toml` workspace members.
- Prerequisite: `fs-lexer-parser` (provides `ynwa_fs_compiler::parse`, `Program`, and `Diagnostic`).
- Updated specs: `openspec/specs/football-script/spec.md`, `openspec/specs/architecture/spec.md`.

