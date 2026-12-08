## ADDED Requirements

### Requirement: FootballScript Compiler CLI (`ynwa-fsc`)

`ynwa-fsc` SHALL provide a standalone command-line wrapper over `ynwa-fs-compiler` supporting `parse <file | -> [--json]`, `registry [--json]`, and `--help`/`-h`. It MUST exit with code `0` on success, code `1` on compiler diagnostics, and code `2` on invalid CLI usage or I/O errors.

#### Scenario: Parsing a valid FootballScript file or stdin exits with status 0
- **WHEN** `ynwa-fsc parse <file>` or `ynwa-fsc parse -` receives valid FootballScript source
- **THEN** it prints the parsed AST to `stdout` (or JSON when `--json` is passed) and exits with status `0`

#### Scenario: Lexical or syntax errors report diagnostics to stderr and exit with status 1
- **WHEN** `ynwa-fsc parse <file | ->` receives FootballScript source with a lexical or syntax error
- **THEN** it writes the diagnostic (with 1-based `line:col`, code, and message, or structured JSON when `--json` is passed) to `stderr` and exits with status `1`

#### Scenario: Registry subcommand outputs the builtin stdlib catalog as JSON
- **WHEN** `ynwa-fsc registry` (or `ynwa-fsc registry --json`) is invoked
- **THEN** it prints the serialized JSON of `StdlibRegistry::builtin()` to `stdout` and exits with status `0`

#### Scenario: Invalid CLI usage or unreadable input exits with status 2
- **WHEN** `ynwa-fsc` is invoked with an unknown subcommand, missing required path, unknown flag, or a non-existent file path
- **THEN** it writes a concise error message to `stderr` and exits with status `2`

