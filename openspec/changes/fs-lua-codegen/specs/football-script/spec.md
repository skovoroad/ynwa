## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: FootballScript Compiler CLI (`ynwa-fsc`)

`ynwa-fsc` SHALL wrap `ynwa-fs-compiler` with `parse`, `check`, `compile`, `registry`, and `--help`/`-h` subcommands. It MUST exit with `0` on success, `1` on compiler diagnostics, and `2` on invalid CLI usage or I/O errors.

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

#### Scenario: Compiling preamble and handler files via `ynwa-fsc compile`
- **WHEN** `ynwa-fsc compile <file | ->` runs with `--preamble-only` or `--handler <name>` (optionally with `--preamble <file>`, `--columns <N>`, `--rows <N>`, `--player <N>`)
- **THEN** valid input writes the generated Lua code to `stdout` (and any warnings to `stderr`) and exits with status `0`; syntax or semantic errors write diagnostics to `stderr` with nothing written to `stdout` and exit with status `1`; and missing/conflicting `--preamble-only`/`--handler`, an unknown handler name, invalid flags, or unreadable files exit with status `2`
