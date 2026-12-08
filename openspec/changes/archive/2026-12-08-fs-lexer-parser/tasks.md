# Tasks

## 1. Structured Diagnostics (`src/diagnostics.rs`)

- [x] 1.1 Stub `ynwa-fs-compiler/src/diagnostics.rs` (`Position`, `Span`, `Severity`, `Diagnostic`, `DiagnosticKind`, `code()`, `Display`, `Serialize`) with `todo!()` and wire it into `src/lib.rs`, then write failing unit tests in `ynwa-fs-compiler/src/diagnostics_tests.rs` covering 1-based spans, stable `code()` values, `Display`, and deterministic `serde_json` tagged serialization; verify `cargo test -p ynwa-fs-compiler` is red
- [x] 1.2 Implement `diagnostics.rs` and verify `cargo test -p ynwa-fs-compiler` passes all diagnostic tests

## 2. Handwritten Lexer (`src/lexer.rs`)

- [x] 2.1 Stub `ynwa-fs-compiler/src/lexer.rs` (`Token`, `TokenKind`, `tokenize`) with `todo!()` and write failing parameterized positive and negative tests in `ynwa-fs-compiler/src/lexer_tests.rs` covering all 28 keywords (cross-checked with `types::is_keyword`), identifiers, integer/decimal forms (including `.5` and `10.`), unescaped strings (including `\`), `#` comments, `\r\n`/`\n` 1-based `line:col` spans, operators/punctuation (`...`, `==`, `!=`, `<=`, `>=`), and fail-fast lexical errors (`1e5`, `/`, unterminated string, newline in string, stray `!`/`.`/`..`/`@`/`;`); verify `cargo test -p ynwa-fs-compiler` is red
- [x] 2.2 Implement `lexer.rs` and verify all `lexer_tests` pass (`cargo test -p ynwa-fs-compiler`)

## 3. AST and Recursive Descent + Pratt Parser (`src/ast.rs`, `src/parser.rs`)

- [x] 3.1 Define the spanned AST types in `ynwa-fs-compiler/src/ast.rs` (`Program`, `TopLevelItem`, `BlockDecl`, `Stmt`, `ForStmt`, `OrderBy`, `SortDirection`, `DecisionStmt`, `Expr`, `BinOp`, `UnaryOp`, `CallExpr`, `NamedArg`, `DomainLit`, `GridCell`, `PlayerListLit`), stub `parse(src) -> Result<Program, Diagnostic>` in `ynwa-fs-compiler/src/parser.rs` with `todo!()`, and write failing parameterized positive tests in `ynwa-fs-compiler/src/parser_tests.rs` covering blocks, all 6 statements, both orders of `order by`/`where`, all 7 precedence levels + associativity + `--x`, `decision:` optional argument disambiguation, all domain literals (including case-insensitive `region a1` normalization, `region A0`, `teammate 0`/`12`), and `foo()`; verify `cargo test -p ynwa-fs-compiler` is red
- [x] 3.2 Implement `parser.rs` (Recursive Descent for `program`, `block`, statements, domain literals, and Pratt parser for expressions) and verify all positive `parser_tests` pass (`cargo test -p ynwa-fs-compiler`)

## 4. Negative Parser Tests and Example Smoke Verification

- [x] 4.1 Add comprehensive parameterized negative tests in `ynwa-fs-compiler/src/parser_tests.rs` covering positional arguments (`foo(x)`), chained comparisons (`a < b < c`, `a == b == c`, `x in a in b`), duplicate `order by`/`where`, invalid sort direction, mismatched `end` keywords, unclosed blocks/statements/delimiters, nested `block`, excessive nesting depth (`((((...`, `----...1`, deeply nested `if`/`for` triggering `NestingTooDeep`), malformed `region` cells (`A`, `12`, `A1_B`), non-integer/overflowing player numbers (`teammate 1.5`, `teammate -1`), keywords as identifiers, missing delimiters (`=`, `then`, `do`, `:`), and expressions as statements — asserting exact `DiagnosticKind` and 1-based `Span` (fixing any edge cases uncovered in `parser.rs`)
- [x] 4.2 Add a smoke test verifying `parse` succeeds on valid FootballScript programs drawn from `context/football-script/examples/*.dsl` (excluding any file-level metadata headers if present) and confirm all workspace checks pass (`cargo test`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check`)

