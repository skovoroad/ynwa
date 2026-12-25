## MODIFIED Requirements

### Requirement: FootballScript Compiler CLI (`ynwa-fsc`)

`ynwa-fsc` SHALL wrap `ynwa-fs-compiler` with `parse`, `check`, `compile`, `registry`, `catalog`, and `--help`/`-h` subcommands. It MUST exit with `0` on success, `1` on compiler diagnostics, and `2` on invalid CLI usage or I/O errors.

#### Scenario: Parsing a valid FootballScript file or stdin exits with status 0
- **WHEN** `ynwa-fsc parse <file>` or `ynwa-fsc parse -` receives valid FootballScript source
- **THEN** it prints the parsed AST to `stdout` (or JSON when `--json` is passed) and exits with status `0`

#### Scenario: Lexical or syntax errors report diagnostics to stderr and exit with status 1
- **WHEN** `ynwa-fsc parse <file | ->` receives FootballScript source with a lexical or syntax error
- **THEN** it writes the diagnostic (with 1-based `line:col`, code, and message, or structured JSON when `--json` is passed) to `stderr` and exits with status `1`

#### Scenario: Registry subcommand outputs the builtin stdlib catalog as JSON
- **WHEN** `ynwa-fsc registry` (or `ynwa-fsc registry --json`) is invoked
- **THEN** it prints the serialized JSON of `StdlibRegistry::builtin()` to `stdout` and exits with status `0`

#### Scenario: Catalog subcommand outputs the editor language catalog as JSON
- **WHEN** `ynwa-fsc catalog` is invoked
- **THEN** it prints a deterministic, sorted JSON object containing `keywords`, `globals`, `functions`, `actions`, and `order_by_keys` derived from `ynwa-fs-compiler::lexer::KEYWORDS` and `StdlibRegistry::builtin()` to `stdout` and exits with status `0`

#### Scenario: Invalid CLI usage or unreadable input exits with status 2
- **WHEN** `ynwa-fsc` is invoked with an unknown subcommand, missing required path, unknown flag, or a non-existent file path
- **THEN** it writes a concise error message to `stderr` and exits with status `2`

#### Scenario: Checking preamble and handler files via `ynwa-fsc check`
- **WHEN** `ynwa-fsc check <file | ->` runs in preamble mode (`--preamble-only` / checking a preamble) or handler mode (optionally with `--preamble <file>`, `--columns <N>`, `--rows <N>`, `--player <N>`, `--json`)
- **THEN** valid input exits with status `0` (printing any warnings to `stderr`), semantic or syntax errors print all diagnostics to `stderr` and exit with status `1`, and invalid CLI flags or unreadable files exit with status `2`

#### Scenario: Compiling preamble and handler files via `ynwa-fsc compile`
- **WHEN** `ynwa-fsc compile <file | ->` runs with `--preamble-only` or `--handler <name>` (optionally with `--preamble <file>`, `--columns <N>`, `--rows <N>`, `--player <N>`)
- **THEN** valid input writes the generated Lua code to `stdout` (and any warnings to `stderr`) and exits with status `0`; syntax or semantic errors write diagnostics to `stderr` with nothing written to `stdout` and exit with status `1`; and missing/conflicting `--preamble-only`/`--handler`, an unknown handler name, invalid flags, or unreadable files exit with status `2`

