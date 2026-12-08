# Proposal

## Why

With `ynwa-scripts/stdlib.toml` and `StdlibRegistry` in place (`ynwa-fs-compiler`), the next step in building the FootballScript compiler is implementing the front end: structured diagnostics, the lexer, the AST, and the parser. Establishing a clean, fail-fast lexer/parser and a structured, localization-ready diagnostic model now provides the foundation for semantic analysis, Lua code generation, and future UI tooling.

## What Changes

- Add a structured, localization-ready `diagnostics` module to `ynwa-fs-compiler` (exact 1-based spans, typed diagnostic codes/parameters, JSON serialization, and English `Display` fallback).
- Add a handwritten fail-fast `lexer` module tokenizing FootballScript source according to `context/football-script/dsl-spec.md`.
- Add a spanned `ast` module and a unified handwritten `parser` (`parse(src)`) covering the full FootballScript grammar while deferring file-role rules and domain range checks to semantic analysis.
- Add comprehensive parameterized positive and negative test suites for diagnostics, lexer, and parser, plus smoke parsing of `context/football-script/examples/*.dsl`.

## Capabilities

### New Capabilities

### Modified Capabilities
- `football-script`:
  - Adds requirement `Structured Compiler Diagnostics` with scenarios:
    - `Diagnostic carries exact 1-based span, severity, and structured code`
    - `Diagnostic serializes cleanly to JSON for external localization and UI`
  - Adds requirement `FootballScript Lexer` with scenarios:
    - `Tokenizing keywords, identifiers, literals, operators, and comments`
    - `Decimal number forms and forbidden scientific notation`
    - `Lexical errors fail fast with dedicated diagnostic kinds`
  - Adds requirement `FootballScript Parser and AST` with scenarios:
    - `Parsing blocks, statements, and top-level program items`
    - `Operator precedence, associativity, and unary minus`
    - `For loops accept order by and where in either order`
    - `Domain literals normalize regions and defer range checks to semantics`
    - `Optional argument disambiguation in decision statements`
    - `Syntax errors fail fast with targeted diagnostics`

## Impact

- Modified crate: `ynwa-fs-compiler` (new modules: `diagnostics`, `lexer`, `ast`, `parser`, plus `*_tests.rs` test suites).
- Updated spec: `openspec/specs/football-script/spec.md`.

