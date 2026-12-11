## ADDED Requirements

### Requirement: FootballScript Semantic Analysis and Typed IR

`ynwa-fs-compiler` SHALL provide semantic analysis via `check_preamble(program, config)` and `check_handler(program, preamble, config, current_player)` that validate FootballScript static semantics, collect all independent errors in a single pass using cascade suppression, emit non-blocking warnings, and on success return a validated, typed IR (`CheckedPreamble` / `CheckedHandler`) ready for Lua code generation.

#### Scenario: Checking a valid preamble and handler produces a typed, resolved IR
- **WHEN** `check_preamble` validates a preamble with forward-referencing `block` declarations and top-level literal `let` constants (numbers including unary `-`, strings, booleans, `region`, `teammate`/`opponent`, `teammates[...]`/`opponents[...]`), and `check_handler` validates a handler using those blocks and constants, `StdlibRegistry` globals/functions/actions/keys, `let`/`set`, `if`, `for`, and operators
- **THEN** both succeed and produce `CheckedPreamble` and `CheckedHandler` where every expression carries its inferred `Type`, every identifier is resolved to a local variable, preamble constant (`PreambleConst`), or stdlib global (`lua_fn`), every call's arguments are reordered into Lua positional order, and every `for` `order by` carries its resolved Lua iterator name

#### Scenario: File-role validation separates preamble declarations from handler statements
- **WHEN** `check_preamble` receives disallowed top-level statements (`set`, `if`, `for`, `use`, `decision:`) outside `block ... end block` or a top-level `let` whose initializer is not a pure literal (e.g., a function call, stdlib global, identifier, or binary operator), or `check_handler` receives top-level `block` declarations
- **THEN** semantic analysis reports every offending top-level item as a file-role or preamble-constant error (`TopLevelStatementInPreamble` / `NonLiteralPreambleConstant` / `BlockNotAllowedInHandler`) without stopping at the first violation

#### Scenario: Name resolution, scoping, shadowing, stdlib conflicts, and symbol roles
- **WHEN** a block or handler references an undeclared identifier, assigns via `set` to an undeclared variable, a `for` loop variable, a preamble constant, or any stdlib global, shadows an outer `let`/`for` variable, declares a `let`/`for`/`block` conflicting with `StdlibRegistry` or a preamble block or constant name, declares duplicate block or constant names, references an unknown block in `use`, uses an unknown `order by` sort key, self-initializes in `let x = x` or `for p in p`, or uses a function/action/order-by-key/block in a value position
- **THEN** semantic analysis reports the targeted `DiagnosticKind` for each violation while permitting sequential non-overlapping scopes and forward block/constant references

#### Scenario: Type inference, operator rules, overloaded calls, and decision signatures
- **WHEN** expressions and statements are type-checked against `StdlibRegistry`
- **THEN** `set` enforces type equality with the variable's inferred type; `if`/`else if`/`where` require `boolean`; `for` source requires `player_list`; `and`/`or`/`not` require `boolean`; unary `-`, binary `-`, `*`, `<`, `<=`, `>`, `>=` require `number`; `+` accepts `(number, number)` or `(string, string)` only; `==`/`!=` require matching operand types; `in` requires `(player | position, area)`; calls validate function existence, reject `foo()` with a remove-parentheses hint for stdlib globals, reject unknown/missing/duplicate/wrong-type named arguments; and `decision:` validates action existence, arity, argument type, and `string` `because` reason

#### Scenario: Domain bounds, use-graph acyclicity, and local-variable limit
- **WHEN** a program contains player numbers outside `1..11` (including `0` and `12`), `region` coordinates outside `1..columns` or `1..rows` (including `A0`), inverted regions (`from_col > to_col` or `from_row > to_row`), direct or indirect `use` cycles between preamble blocks, or more than `MAX_LOCALS` active local variables in a single block/handler
- **THEN** semantic analysis reports the corresponding domain/structural error (`PlayerNumberOutOfRange`, `RegionOutOfBounds`, `InvertedRegion`, `CyclicBlockUse`, `TooManyLocals`)

#### Scenario: Multi-error collection suppresses cascading type errors
- **WHEN** a single block or handler contains multiple independent semantic errors (e.g., an undeclared variable in `let a = unknown` followed by `let b = a + 1` and a separate type mismatch in `if 123 then ... end if`)
- **THEN** semantic analysis collects both independent errors in one pass while suppressing secondary type-mismatch cascades on `a + 1` via an internal error type

#### Scenario: Warnings report unused bindings, unreachable code, and self-player lists without failing compilation
- **WHEN** a valid block or handler contains a `let` variable that is never read (even if written via `set`), a `for` loop variable never read in `where` or `do`, code after `decision:` or after an exhaustive `if ... else ... end if` where every branch exits via `decision:`, or `current_player` appearing inside an explicit `teammates[...]` literal
- **THEN** semantic analysis succeeds (`Ok`) and returns the corresponding `Severity::Warning` diagnostics without blocking compilation

## MODIFIED Requirements

### Requirement: FootballScript Compiler CLI (`ynwa-fsc`)

`ynwa-fsc` SHALL provide a standalone command-line wrapper over `ynwa-fs-compiler` supporting `parse <file | -> [--json]`, `check <file | -> [--preamble <file>] [--preamble-only] [--columns <N>] [--rows <N>] [--player <N>] [--json]`, `registry [--json]`, and `--help`/`-h`. It MUST exit with code `0` on success, code `1` on compiler diagnostics, and code `2` on invalid CLI usage or I/O errors.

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

#### Scenario: Checking preamble and handler files via `ynwa-fsc check`
- **WHEN** `ynwa-fsc check <file | ->` runs in preamble mode (`--preamble-only` / checking a preamble) or handler mode (optionally with `--preamble <file>`, `--columns <N>`, `--rows <N>`, `--player <N>`, `--json`)
- **THEN** valid input exits with status `0` (printing any warnings to `stderr`), semantic or syntax errors print all diagnostics to `stderr` and exit with status `1`, and invalid CLI flags or unreadable files exit with status `2`

