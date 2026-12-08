# FootballScript Specification

## Purpose

Defines the FootballScript compiler crate (`ynwa-fs-compiler`) and its declarative standard-library symbol registry (`ynwa-scripts/stdlib.toml`), which serves as the single source of truth for built-in globals, functions, `decision:` actions, and `order by` keys across the compiler, Lua contract tests, and external editor tooling.

## Requirements

### Requirement: Declarative Standard-Library Symbol Registry (`stdlib.toml`)

`ynwa-fs-compiler` SHALL load and validate the declarative standard-library symbol registry from `ynwa-scripts/stdlib.toml` into an immutable, strongly typed `StdlibRegistry` model covering four sections: `globals`, `functions`, `actions`, and `order_by_keys`. Overloaded parameters and action arguments SHALL be represented as non-empty sets of allowed FootballScript `Type` values (`player`, `player_list`, `area`, `position`, `number`, `boolean`, `string`). `StdlibRegistry` MUST provide both `from_toml(&str)` parsing and a `builtin()` constructor backed by `ynwa-scripts/stdlib.toml`, expose lookup and iteration APIs for all four sections plus a cross-section `contains_name(&str)` check, and support deterministic `serde::Serialize` output for downstream tooling.

#### Scenario: Builtin registry loads and covers the agreed stdlib catalog
- **WHEN** `StdlibRegistry::builtin()` is called
- **THEN** it succeeds and contains exactly the symbols declared in `ynwa-scripts/stdlib.toml` — every global, function (with parameter names, positional order, allowed parameter type lists, and return type), action (with arity and allowed argument type lists), and `order by` key (with ascending and descending Lua iterator names) — together with their `lua_fn` / `lua_iterator_*` mappings

#### Scenario: Registry lookup and reserved-name queries
- **WHEN** a caller queries `StdlibRegistry` by symbol name
- **THEN** `global(name)`, `function(name)`, `action(name)`, and `order_by_key(name)` return the matching typed entry (or `None` when absent), and `contains_name(name)` returns `true` for any name declared in any of the four sections and `false` otherwise

#### Scenario: Registry rejects malformed or inconsistent definitions
- **WHEN** `StdlibRegistry::from_toml` receives TOML containing an unknown type name, an invalid or empty identifier, a FootballScript reserved keyword used as a symbol name, duplicate symbol names within or across sections, duplicate parameter names in a function, an empty or duplicate type list for a parameter or single-argument action, or an empty Lua target name (`lua_fn`, `lua_iterator_asc`, `lua_iterator_desc`)
- **THEN** `from_toml` returns a descriptive `Err(...)` and never produces a partially valid `StdlibRegistry`

#### Scenario: Registry serializes cleanly for external tooling
- **WHEN** `StdlibRegistry::builtin()` is serialized to JSON via `serde_json`
- **THEN** serialization succeeds deterministically and preserves all four sections, symbol names, parameter names/order, allowed type lists, return types, and Lua target mappings

### Requirement: Structured Compiler Diagnostics

`ynwa-fs-compiler` SHALL report compiler errors and warnings via a structured `Diagnostic` carrying `severity` (`Error` | `Warning`), 1-based `span` (`Position { offset, line, col }`), and a typed `DiagnosticKind` enum carrying stable `snake_case` codes and structured parameters. `Diagnostic` MUST implement `Display` (English fallback) and deterministic `serde::Serialize` for external localization and UI consumption.

#### Scenario: Diagnostic carries exact 1-based span, severity, and structured code
- **WHEN** the lexer or parser reports an error on multi-line FootballScript input
- **THEN** the returned `Diagnostic` has `severity == Severity::Error`, exact 1-based `line` and `col` (and byte `offset`) covering the offending token or character, and a `DiagnosticKind` with a stable `code()` string and human-readable `Display` output

#### Scenario: Diagnostic serializes cleanly to JSON for external localization and UI
- **WHEN** a `Diagnostic` is serialized via `serde_json`
- **THEN** the JSON output includes `severity`, `span` (`start`/`end` with `offset`, `line`, `col`), and the tagged `kind` object (`"code": "<snake_case>"` plus its structured fields)

### Requirement: FootballScript Lexer

`ynwa-fs-compiler` SHALL provide a handwritten, fail-fast lexer (`tokenize`) for UTF-8 FootballScript source text. It MUST recognize all 28 reserved keywords, ASCII identifiers, integers, decimal numbers (including `.5` and `10.`, rejecting scientific notation `1e5`), unescaped single-line `"..."` strings, `#` line comments, operators, punctuation (`:`, `,`, `(`, `)`, `[`, `]`, `...`), and emit a dedicated `DivisionNotSupported` error for `/`.

#### Scenario: Tokenizing keywords, identifiers, literals, operators, and comments
- **WHEN** `tokenize` scans valid FootballScript input with whitespace, tabs, newlines, `#` comments, keywords, identifiers, numbers, strings (including `\` as an ordinary character), operators (`+`, `-`, `*`, `=`, `==`, `!=`, `<`, `<=`, `>`, `>=`), and punctuation (`...`, `:`, `,`, `(`, `)`, `[`, `]`)
- **THEN** it produces the exact sequence of `Token { kind, span }` values (skipping whitespace and comments) terminated by `Eof`

#### Scenario: Decimal number forms and forbidden scientific notation
- **WHEN** `tokenize` scans `10`, `07`, `10.5`, `0.25`, `.5`, and `10.`
- **THEN** all six tokenize as valid numeric literals (with `10` and `07` distinguishable as integer literals for domain literals), while `1e5`, `1E-3`, and `2.5e1` fail fast with `ScientificNotationNotSupported`

#### Scenario: Lexical errors fail fast with dedicated diagnostic kinds
- **WHEN** `tokenize` encounters an unterminated string, a newline inside a string literal, the `/` operator, a stray `.` or `..`, a stray `!` (not followed by `=`), or an unexpected character (such as `@` or `;`)
- **THEN** it stops at the first error and returns the matching `DiagnosticKind` (`UnterminatedString`, `NewlineInString`, `DivisionNotSupported`, `UnexpectedCharacter`, etc.) with its exact `Span`

### Requirement: FootballScript Parser and AST

`ynwa-fs-compiler` SHALL provide a handwritten Recursive Descent + Pratt parser with a single entry point `parse(src) -> Result<Program, Diagnostic>` that produces a spanned AST for `program = { block_decl | stmt }`. It MUST fail fast on the first syntax error and defer file-structure rules (preamble vs handler) and domain range checks (`1..11`, grid bounds, `A0`) to semantic analysis.

#### Scenario: Parsing blocks, statements, and top-level program items
- **WHEN** `parse` receives top-level `block ... end block` declarations and statements (`let`, `set`, `if`/`else if`/`else`/`end if`, `for`/`end for`, `use`, `decision:`) in any combination
- **THEN** it builds a `Program { items: Vec<TopLevelItem> }` preserving exact `Span`s on every declaration, statement, and expression, while rejecting nested `block` declarations inside statements

#### Scenario: Operator precedence, associativity, and unary minus
- **WHEN** `parse` parses compound expressions combining `or`, `and`, `not`, comparisons/`in`, `+`/`-`, `*`, unary `-` (including `--x`), parentheses, and calls
- **THEN** the AST reflects the 7 precedence levels (`or` lowest through unary `-` highest), left-associativity for `+`, `-`, `*`, `and`, `or`, and rejects chained comparisons (`a < b < c`, `a == b == c`, `x in a in b`) with `ChainedComparisonNotAllowed`

#### Scenario: For loops accept order by and where in either order
- **WHEN** `parse` parses a `for` loop with `order by <key> [asc|desc]` only, `where <expr>` only, `order by ... where ...`, `where ... order by ...`, or neither
- **THEN** all forms produce the same normalized `ForStmt { var, source, order_by, where_clause, body }` AST (defaulting `order by` direction to `Asc`), while duplicate `order by` or duplicate `where` clauses fail fast with `DuplicateForClause`

#### Scenario: Domain literals normalize regions and defer range checks to semantics
- **WHEN** `parse` parses `region a1`, `region A1:b2`, `region A0`, `teammate 0`, `teammate 12`, `opponent 7`, `teammates[]`, `teammates[...]`, `teammates[9, 9, 10]`, or `opponents[1, 2]`
- **THEN** `region` cells matching `[A-Za-z]+[0-9]+` are parsed into uppercase-normalized `GridCell { raw, col, row }` with short form `region a1` normalized to `from = A1, to = A1`; player numbers parse as `u32` without `1..11` rejection; and malformed cells (`region A`, `region 12`, `region A1_B`) or non-integer player numbers (`teammate 1.5`, `teammate -1`) fail fast in the parser

#### Scenario: Optional argument disambiguation in decision statements
- **WHEN** `parse` parses `decision: chase_ball` followed by `because "press"`, another statement (`let`, `set`, `if`, `else`, `end`, `for`, `use`, `decision`), or `EOF`, versus `decision: run_to target because "go"`
- **THEN** the parser produces `arg: None` when the token after the action name is `because`, a statement-starting/block-closing keyword, or `EOF`, and parses `arg: Some(expr)` otherwise

#### Scenario: Syntax errors fail fast with targeted diagnostics
- **WHEN** `parse` encounters a positional call argument (`foo(x)`), mismatched closing keyword (`if ... end for`), missing `then`/`do`/`=`/`:`, unclosed `if`/`for`/`block`/`(`/ `[`, excessive nesting depth (deeply nested parentheses, unary operators, or `if`/`for` blocks), or an expression where a statement is expected
- **THEN** it stops at the first error and returns the targeted `DiagnosticKind` (including `PositionalArgumentNotAllowed`, `MismatchedEndKeyword`, `NestingTooDeep`, `ExpectedToken`, `UnexpectedToken`) with exact `Span`, while still accepting empty-argument calls `foo()` in the AST for semantic-phase diagnostics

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
