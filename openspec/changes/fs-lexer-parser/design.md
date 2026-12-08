# Design

## Context

`ynwa-fs-compiler` currently provides `types.rs` (`Type`, `is_keyword`, `is_valid_ident`) and `registry/` (`StdlibRegistry` backed by `ynwa-scripts/stdlib.toml`). This change adds the compiler front end: structured diagnostics (`diagnostics`), the handwritten lexer (`lexer`), the spanned AST (`ast`), and the handwritten Recursive Descent + Pratt parser (`parser`), all with zero dependencies on other YNWA crates.

See `proposal.md` for scope and `specs/football-script/spec.md` for behavioral requirements.

## Goals / Non-Goals

**Goals:**
- Establish a reusable, localization-ready `Diagnostic` model (`Position`, `Span`, `Severity`, `Diagnostic`, `DiagnosticKind`) shared by all compiler phases.
- Implement a clean, fail-fast handwritten lexer and Recursive Descent + Pratt parser matching the updated EBNF in `context/football-script/dsl-spec.md`.
- Keep the parser independent of file-role rules (preamble vs handler) and domain bounds (`1..11`, grid size, `A0`), deferring those to `fs-semantic-analysis`.
- Achieve comprehensive parameterized positive and negative test coverage across all tokens, grammar rules, precedence levels, and error diagnostics (including exact `line:col` spans).

**Non-Goals:**
- External locale file loading / Fluent integration (tracked separately in `fs-diagnostic-localization`).
- Semantic analysis, name resolution, type checking, or `StdlibRegistry` lookups (`fs-semantic-analysis`).
- Error recovery / multi-error parsing (by spec, lexer and parser are fail-fast).
- Lua code generation (`fs-lua-codegen`).

## Decisions

### 1. Structured, localization-ready diagnostics (`src/diagnostics.rs`)
- `Position { offset: usize, line: u32, col: u32 }` (1-based `line` and `col`; byte `offset` for slicing/UI).
- `Span { start: Position, end: Position }`.
- `Severity { Error, Warning }` (file-role context such as preamble/handler belongs to higher-level semantic/assembly layers, not the syntax-level `Diagnostic`).
- `DiagnosticKind` is a typed enum with `#[serde(tag = "code", rename_all = "snake_case")]` carrying structured fields (e.g., `UnexpectedCharacter { ch: char }`, `ExpectedToken { expected: String, found: String }`, `MismatchedEndKeyword { expected: String, found: String }`, `DivisionNotSupported`, `ScientificNotationNotSupported`, `UnterminatedString`, `NewlineInString`, `InvalidGridCell { raw: String }`, `PositionalArgumentNotAllowed`, `ChainedComparisonNotAllowed`, `DuplicateForClause { clause: String }`, `NestingTooDeep { max_depth: usize }`, `IntegerOverflow { raw: String }`, etc.).
- `DiagnosticKind::code(&self) -> &'static str` exposes stable machine-readable codes; `fmt::Display` provides clean English fallback messages until `fs-diagnostic-localization` externalizes templates.

### 2. Handwritten lexer (`src/lexer.rs`)
- Single-pass scanner over `&str` tracking `offset`, `line`, and `col` (handling both `\n` and `\r\n`).
- Distinguishes `TokenKind::IntLit(String)` (`[0-9]+`) from `TokenKind::FloatLit(String)` (`[0-9]+\.[0-9]*` or `\.[0-9]+`) so the parser can require `IntLit` inside `teammate`/`opponent`/`teammates[...]`/`opponents[...]` while accepting both in numeric expressions (`Expr::Number(f64)`).
- Rejects `1e5` / `1E-3` / `2.5e1` immediately after scanning digits when followed by `e`/`E` with `ScientificNotationNotSupported`.
- Rejects `/` with `DivisionNotSupported` (no `TokenKind::Slash`, no dead `BinOp::Div` in AST).
- Strings `"..."` treat `\` as a literal character (no escaping per `dsl-spec.md` §1.1); `\n`/`\r` inside a string yields `NewlineInString`, EOF before closing `"` yields `UnterminatedString`.
- `...` scans as `TokenKind::Ellipsis`; a single `.` followed by a digit starts a float literal (`.5`); a stray `.` or `..` returns `UnexpectedCharacter` / `InvalidToken`.
- Reuses keyword classification in sync with `types::is_keyword` (tested to stay 1:1 with all 28 keywords).

### 3. Single parser entry point and spanned AST (`src/ast.rs`, `src/parser.rs`)
- Entry point: `pub fn parse(src: &str) -> Result<Program, Diagnostic>` (runs `tokenize` then Recursive Descent + Pratt parsing).
- `Program { items: Vec<TopLevelItem> }` where `TopLevelItem` is `Block(BlockDecl)` or `Stmt(Stmt)`. Nested `block` inside any statement body is rejected syntactically (`BlockNotAllowedHere`).
- Every AST node carries a `Span` (`Spanned<T>` or `span: Span` field) so semantic analysis and codegen can point to exact source ranges.
- `ForStmt` loops over optional `order by` and `where` clauses in any order (`while` loop checking for `Order` / `Where`), rejecting a repeated clause with `DuplicateForClause`, defaulting `SortDirection` to `Asc`.
- `RegionLit { from: GridCell, to: GridCell }` parses `[A-Za-z]+[0-9]+` after `region` (combining an identifier token or splitting letters+digits cleanly — note: because `A1` lexes as a single `Ident("A1")`, the parser inspects `Ident` after `region` and after `:`, splits `[A-Za-z]+` and `[0-9]+`, uppercases the column letters, computes 1-based column index `A=1..Z=26, AA=27`, parses row as `u32`, and rejects malformed forms like `A`, `A1_B`, or `12` with `InvalidGridCell`). Short form `region a1` normalizes to `from = A1, to = A1`.
- `DecisionStmt { action, action_span, arg: Option<Expr>, reason: Option<Expr>, span }`: after parsing the action `ident`, if the next token is `Because`, `Let`, `Set`, `If`, `Else`, `End`, `For`, `Use`, `Decision`, or `Eof`, `arg` is `None`; otherwise `parse_expr()` parses `arg`.
- `CallExpr { name, name_span, args: Vec<NamedArg>, span }`: inside `( ... )`, accepts empty `()` (for semantic-phase hint), requires `ident = expr` for each argument, and emits `PositionalArgumentNotAllowed` when an argument is not `ident = ...`.
- Pratt expression parser implements the exact 7 precedence levels (`or` < `and` < `not` < `cmp`/`in` < `+`/`-` < `*` < unary `-`) with non-associative comparison check (`ChainedComparisonNotAllowed`).
- **Stack-overflow protection:** the parser tracks recursion/nesting depth across nested expressions (parentheses, prefix `not` / unary `-`, call arguments) and nested statements (`if`, `for`), failing fast with `DiagnosticKind::NestingTooDeep { max_depth }` when depth exceeds `MAX_NESTING_DEPTH` (`64`).

## Risks / Trade-offs

- **Splitting `A1` from `Ident` in the parser:** Because `A1` is a valid identifier lexeme `[A-Za-z_][A-Za-z0-9_]*`, keeping grid-cell recognition strictly contextual inside `region` (as required by `dsl-spec.md` §1.1) means the lexer stays context-free and `A1` remains a legal variable name outside `region`.
- **`decision: act` followed by a typo without a keyword (e.g., `decision: chase_ball foo`):** Parses `foo` as `arg` and will be reported by semantic analysis as an arity error on `chase_ball` rather than a syntax error. This is inherent to semicolon-free syntax and yields an equally clear error for the user.

## Test strategy

All unit tests live in co-located `*_tests.rs` files (`#[cfg(test)] #[path = "..."] mod tests;`) inside `ynwa-fs-compiler`:

1. **`src/diagnostics_tests.rs`** (traces to `Structured Compiler Diagnostics`):
   - Exact 1-based `Span` construction, stable `code()` for every `DiagnosticKind` variant, non-empty `Display`, and deterministic `serde_json` serialization structure (`"code"` tag + structured fields).
2. **`src/lexer_tests.rs`** (traces to `FootballScript Lexer`):
   - Parameterized tests for all 28 keywords (verified against `types::is_keyword`), identifiers, integers (`0`, `07`, `42`), floats (`10.5`, `0.25`, `.5`, `10.`), unescaped strings (empty, spaces, backslashes `\`, UTF-8), `#` comments (inline, full-line, EOF without trailing newline), `\r\n` and `\n` line/col tracking, all operators and punctuation (`...`, `==`, `!=`, `<=`, `>=`, etc.).
   - Parameterized negative tests: `1e5`, `1E-3`, `2.5e1` (`ScientificNotationNotSupported`), `/` (`DivisionNotSupported`), unterminated string (`UnterminatedString`), newline in string (`NewlineInString`), stray `!`, `.`, `..`, `@`, `;` — asserting exact `DiagnosticKind` and 1-based `line:col` span, and fail-fast on first error.
3. **`src/parser_tests.rs`** (traces to `FootballScript Parser and AST`):
   - Positive parameterized tests for every construct: `block ... end block`, `let`, `set`, `if` / multiple `else if` / `else`, `for` with all 5 combinations of `order by` (with `asc`/`desc`/omitted) and `where` (both orders), `use`, `decision:` (0-arg, 1-arg, with/without `because`, followed by every statement-starting keyword and `EOF`), all domain literals (`teammate 0/10/12`, `opponent 7`, `teammates[]`, `teammates[...]`, `teammates[9, 9, 10]`, `opponents[...]`, `region a1`, `region A1:b2`, `region A0`, `region AA10:AB20`), `foo()`, named-arg calls, and all 7 expression precedence levels + left-associativity + `--x` + parentheses.
   - Negative parameterized tests asserting exact `DiagnosticKind` and `Span`: positional argument `foo(x)`, chained comparisons (`a < b < c`, `a == b == c`, `p in r1 in r2`), duplicate `order by` / duplicate `where`, invalid `order by` direction, mismatched `end` (`if ... end for`, `block ... end if`), unclosed `if`/`for`/`block`/`(`/ `[`, nested `block` inside `if`/`block`, excessive nesting depth (`((((...`, `----...1`, deeply nested `if`/`for` exceeding `MAX_NESTING_DEPTH`), malformed grid cells (`region A`, `region 12`, `region A1_B`, `region A1:`), non-integer player literals (`teammate 1.5`, `teammate -1`, `teammate x`, integer overflow), keyword used as identifier (`let if = 1`, `block for`), missing `=`/`then`/`do`/`:`, and expression as statement.
   - Smoke test parsing the real example files in `context/football-script/examples/*.dsl` (adapting or verifying against any intentional syntax differences if present).

