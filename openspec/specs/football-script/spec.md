# FootballScript Specification

## Purpose

Defines the FootballScript compiler crate (`ynwa-fs-compiler`) and its declarative standard-library symbol registry (`ynwa-scripts/stdlib.toml`), which serves as the single source of truth for built-in globals, functions, `decision:` actions, and `order by` keys across the compiler, Lua contract tests, and external editor tooling.

## Requirements

### Requirement: Declarative Standard-Library Symbol Registry (`stdlib.toml`)

`ynwa-fs-compiler` SHALL load and validate the declarative standard-library symbol registry from `ynwa-scripts/stdlib.toml` into an immutable, strongly typed `StdlibRegistry` model covering four sections: `globals`, `functions`, `actions`, and `order_by_keys`. Overloaded parameters and action arguments SHALL be represented as non-empty sets of allowed FootballScript `Type` values (`player`, `player_list`, `area`, `position`, `number`, `boolean`, `string`). `StdlibRegistry` MUST provide both `from_toml(&str)` parsing and a `builtin()` constructor backed by `ynwa-scripts/stdlib.toml`, expose lookup and iteration APIs for all four sections plus a cross-section `contains_name(&str)` check, and support deterministic `serde::Serialize` output for downstream tooling.

#### Scenario: Builtin registry loads and covers the agreed stdlib catalog
- **WHEN** `StdlibRegistry::builtin()` is called
- **THEN** it succeeds and contains exactly the symbols declared in `ynwa-scripts/stdlib.toml` — every global, function (with parameter names, positional order, allowed parameter type lists, and return type), action (with arity and allowed argument type lists), and `order by` key (with ascending and descending Lua iterator names) — together with their `lua_fn` / `lua_iterator_*` mappings
- **AND** `is_ahead`, `is_behind`, `is_left`, and `is_right` each declare two parameters in order `pos` and `of`, both accepting `["player", "position"]`, returning `boolean`
- **AND** retired globals `is_ball_ahead` and `is_ball_behind` are absent from the registry
- **AND** both `ball_position` and `ball` are present as `position` globals mapped to `lua_fn = "ball_position"`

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

### Requirement: FootballScript Lua Code Generation

`ynwa-fs-compiler` SHALL generate deterministic Lua 5.4 code from validated IR via `emit_preamble(&CheckedPreamble) -> String` and `emit_handler(HandlerKind, &CheckedHandler) -> String` (for the 7 reaction handlers). Generated Lua MUST isolate compiler-emitted identifiers under `_fs_`, preserve FootballScript semantics, escape strings against injection, and run directly against `core.lua` and `stdlib.lua`.

#### Scenario: Emitting preamble constants, blocks, and handlers produces valid isolated Lua
- **WHEN** `emit_preamble` lowers a `CheckedPreamble` containing literal `let` constants and `block` declarations (including forward `use` calls), and `emit_handler` lowers a `CheckedHandler` for a `HandlerKind`
- **THEN** constants emit as `function _fs_c_<name>() return <literal> end`, blocks emit as `function _fs_blk_<name>() ... end`, local `let`/`for` variables use `_fs_v_<name>`, `use <name>` emits inside `do local _fs_d = _fs_blk_<name>(); if _fs_d ~= nil then return _fs_d end end` so sequential `use` statements release their local slot, and `emit_handler` emits a named global `function <handler_name>() ... end` ready for `stdlib.lua`'s `make_decision()`

#### Scenario: Expressions, operators, typed equality, and unary minus lower safely to Lua
- **WHEN** `emit_preamble` or `emit_handler` lowers arithmetic, string concatenation, logical, comparison, membership, and unary expressions
- **THEN** compound expressions are parenthesized so Lua precedence matches FootballScript and double unary minus (`--x`) never emits `--` (a Lua comment); `+` emits `+` for `number` and `..` for `string`; `==`/`!=` emit `==`/`~=` for `boolean`/`string` and `eq_<type>(a, b)` / `(not eq_<type>(a, b))` for `number`, `position`, `player`, `player_list`, and `area`; and `in` emits `is_in_area(subject, area)`

#### Scenario: Domain literals, calls, and decision statements lower to stdlib Lua contracts
- **WHEN** code generation lowers domain literals, stdlib global reads, stdlib function calls, and `decision:` statements
- **THEN** `teammate N` / `opponent N` emit `teammate(N)` / `opponent(N)`, `region A1:B2` emits `region("A1", "B2")`, `teammates[...]` / `teammates[]` / `teammates[9, 10]` emit `teammates()` / `teammates({})` / `teammates({9, 10})` (and analogously `opponents`), stdlib globals emit `<lua_fn>()`, calls emit `<lua_fn>(arg1, ...)` in positional order, and `decision:` emits `return <lua_fn>(...)` passing 0 or 1 argument plus optional `reason` as the final argument

#### Scenario: For loops support all combinations of where and order by with nested slot isolation
- **WHEN** code generation lowers `for` loops with neither `where` nor `order by`, with `where` only, with `order by` only, or with both `where` and `order by` (including nested loops)
- **THEN** `for` without `order by` iterates via `each(<src>)` (wrapping the body in `if <where> then ... end` when `where` is present), `for` with `order by` only iterates via `<lua_iterator>(<src>)`, and `for` with both `where` and `order by` wraps a `do ... end` block that filters into a nesting-scoped temporary table `_fs_tN` via `each(<src>)` before iterating `<lua_iterator>(_fs_tN)`

#### Scenario: String literal escaping prevents Lua code injection
- **WHEN** a FootballScript string literal contains backslashes (`\`), double quotes (`"`), control characters, or sequences such as `\" .. os.exit() .. \"`
- **THEN** code generation escapes `\`, `"`, `\n`, `\r`, and `\0` so the emitted Lua string evaluates to the exact original literal text without executing injected code

#### Scenario: Compiled FootballScript executes end-to-end in the Lua VM
- **WHEN** FootballScript preambles and handlers (including preamble constants, forward `use`, nested `if`/`for` with `where` + `order by`, early `decision:` exit through `use`, all 7 types with `==`/`!=`, string escaping, and a handler that reaches its end without `decision:`) are compiled and executed in a real Lua VM with `core.lua` and `stdlib.lua`
- **THEN** `make_decision()` returns the exact expected `Decision` and `reason` for every case, including the `stop("no decision")` fallback when no `decision:` executes

### Requirement: FootballScript Team Assembly

`ynwa-fs-compiler` SHALL provide team-level compilation via `assemble_team` over 1 preamble and 11 players (`1..=11`, 7 handlers each), plus `assemble_partial_team` for test fixtures with `1..=11` distinct players. Both MUST fail fast on preamble errors, collect roster validation errors without skipping handler checks, collect handler errors tagged with `(player, HandlerKind)`, report cross-team unused preamble warnings, and return `CompiledTeam { preamble_lua, player_scripts }`.

#### Scenario: Assembling a valid 11x7 team compiles preamble and all player scripts
- **WHEN** `assemble_team` compiles a valid `TeamSource` with 1 preamble and 11 players each providing all 7 `HandlerKind` handlers
- **THEN** it returns `Ok((CompiledTeam, warnings))` where `preamble_lua` is the emitted team preamble and each of the 11 `player_scripts` contains all 7 global Lua handler functions ready for `stdlib.lua`'s `make_decision()`

#### Scenario: Assembling a partial test roster compiles 1..=11 players with full validation
- **WHEN** `assemble_partial_team` compiles a `TeamSource` with `N` distinct players (`1 <= N <= 11`, each with squad number in `1..=11` and all 7 handlers)
- **THEN** it runs full preamble and per-handler syntax/semantic validation and returns `Ok((CompiledTeam, warnings))` with `N` compiled player scripts
- **AND** an empty roster (`N == 0`), duplicate player numbers, or out-of-range player numbers return `Err(...)`, while `assemble_team` continues to require all 11 players (`1..=11`)
- **AND** roster validation errors are reported as roster errors without a source span, collected alongside any handler errors instead of skipping handler validation

#### Scenario: Preamble errors short-circuit team assembly without cascading across 77 handlers
- **WHEN** the team preamble contains a syntax or semantic error and one or more handlers also contain errors
- **THEN** `assemble_team` stops after preamble validation and returns `Err` containing only `Preamble`-tagged diagnostics without running handler checks

#### Scenario: Handler errors are collected and grouped by player and handler kind
- **WHEN** the preamble is valid and multiple handlers across different players contain syntax or semantic errors (even if other handlers or the preamble emit warnings)
- **THEN** `assemble_team` validates all 77 handlers, returns `Err` containing only error diagnostics tagged by their exact `(player_number, HandlerKind)`, and preserves deterministic player (`1..=11`) and `HandlerKind::ALL` ordering

#### Scenario: Cross-team warnings detect unused preamble blocks and constants
- **WHEN** a valid team compiles with preamble blocks or constants that are never referenced by any handler (directly or transitively via `use`), or with warnings inside preamble blocks or handlers
- **THEN** `assemble_team` succeeds (`Ok`) and returns all `Severity::Warning` diagnostics: retained preamble-internal warnings and cross-team `UnusedPreambleBlock`/`UnusedPreambleConstant` warnings tagged with `Preamble`, alongside any per-handler warnings (including `SelfInTeammatesList` for `current_player = Some(n)`)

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
