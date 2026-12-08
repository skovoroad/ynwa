# Design

## Context

Once `fs-lexer-parser` is implemented, `ynwa-fs-compiler` exposes `StdlibRegistry::builtin()`, `parse(&str) -> Result<Program, Diagnostic>`, and structured `Diagnostic` values. Adding a thin binary crate `ynwa-fsc` lets developers and external scripts exercise the compiler from the shell without recompiling Rust or adding CLI/IO dependencies to `ynwa-fs-compiler`.

## Goals / Non-Goals

**Goals:**
- Keep `ynwa-fsc` minimal, fast-compiling, and consistent with `ynwa-player`/`ynwa-simulator` (manual `std::env::args` parsing, no `clap` dependency).
- Provide clean exit-code semantics (`0` success, `1` compiler diagnostic, `2` usage/IO error) suitable for shell scripts and corpus test runners.
- Support both human-readable and `--json` output modes for `parse` and `registry`.
- Structure subcommands cleanly (`enum Command`) so `check`, `compile`, and `build-team` slot in naturally in later changes.

**Non-Goals:**
- Semantic analysis (`check`), Lua codegen (`compile`), or team assembly (`build-team`) — added in their respective compiler changes.
- Terminal syntax highlighting / `ariadne` / `miette` pretty-printing (can be added later once diagnostics stabilize).

## Decisions

### 1. Separate binary crate `ynwa-fsc`
- Lives at `ynwa-fsc/` with workspace dependency on `ynwa-fs-compiler` only (plus `serde_json`).
- Keeps `ynwa-fs-compiler` completely pure and WASM-friendly.

### 2. Zero-dependency CLI parsing (`src/cli.rs`)
- Follows the same pattern as `ynwa-player/src/cli.rs`:
  ```rust
  pub enum InputSource {
      File(PathBuf),
      Stdin,
  }

  pub enum Command {
      Help,
      Parse { input: InputSource, json: bool },
      Registry,
  }
  ```
- Pure `pub fn parse_args(args: &[String]) -> Result<Command, String>` makes all CLI argument combinations trivially unit-testable without spawning processes.

### 3. Execution and output formatting (`src/main.rs`)
- `run(args, stdin, stdout, stderr) -> ExitCode` parses arguments via `cli::parse_args` and delegates to `execute(command, stdin, stdout, stderr) -> ExitCode`. The `Read`/`Write` generics keep command execution IO-free and unit-testable, complemented by a few real binary integration tests via `std::process::Command` in `ynwa-fsc/tests/cli_integration.rs`.
- Exit codes:
  - `0`: valid parse, `registry`, or `--help`/`-h`.
  - `1`: compiler `Diagnostic` (human-readable `<input>:<line>:<col>: error [<code>]: <message>` or JSON when `--json` is set).
  - `2`: CLI argument error or file I/O error.
- Note: if `Program` in `ynwa-fs-compiler` needs `#[derive(Serialize)]` for `parse --json`, add `Serialize` on AST nodes (small, non-breaking addition in `ynwa-fs-compiler/src/ast.rs`). AST enums use `#[serde(rename_all = "snake_case")]` with external tagging, matching the `Type`/`Diagnostic` conventions; internal tagging is not usable because the AST contains newtype variants such as `ExprKind::Number(f64)`.

## Risks / Trade-offs

- **Prerequisite dependency on `fs-lexer-parser`:** `ynwa-fsc` must be applied only after `fs-lexer-parser` is implemented.

## Test strategy

1. **`ynwa-fsc/src/cli_tests.rs`** (traces to `Invalid CLI usage or unreadable input exits with status 2` and subcommand parsing):
   - Parameterized tests for `parse <file>`, `parse -`, `parse <file> --json`, `parse --json <file>`, `registry`, `registry --json`, `--help`, `-h`, empty args, unknown subcommand, unknown flag, missing input path, extra positional args.
2. **`ynwa-fsc/tests/cli_integration.rs`** (traces to all 4 scenarios of `FootballScript Compiler CLI (ynwa-fsc)`):
   - Spawns the compiled `ynwa-fsc` binary via `env!("CARGO_BIN_EXE_ynwa-fsc")`:
     - valid file and valid `stdin` (`parse -`) -> exit `0`, AST on `stdout` (text and `--json`);
     - invalid syntax/lexeme -> exit `1`, diagnostic on `stderr` (text with `line:col` and `--json` with `"code"`);
     - `registry` -> exit `0`, valid JSON containing all 4 sections;
     - invalid args and non-existent file -> exit `2`, message on `stderr`.

