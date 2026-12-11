# Design

## Context

`ynwa-fs-compiler` has `registry` (`StdlibRegistry`), `diagnostics` (`Diagnostic`, `DiagnosticKind`), `lexer`, `ast`, and `parser` (`parse(src) -> Result<Program, Diagnostic>`). `ynwa-fsc` exposes `parse` and `registry`.

Because `fs-lua-codegen` must choose Lua operators and helpers based on static types (`+` vs `..`, 6 equality lowerings for `==`/`!=`, `LocalVar` vs `StdlibGlobal`, positional Lua call arguments), semantic analysis must precede code generation and output a validated, typed IR.

## Goals / Non-Goals

**Goals:**
- Provide `check_preamble` and `check_handler` with `AnalysisConfig` (`registry`, `grid`) and optional `current_player: Option<u32>` on `check_handler`.
- Produce a typed, resolved IR (`CheckedPreamble`, `CheckedHandler`) so `fs-lua-codegen` becomes a simple deterministic printer with zero re-resolution.
- Enforce all static rules from `context/football-script/dsl-spec.md` §2 and `context/football-script/semantic-errors.md`, including two-pass preamble checking, role-mismatch diagnostics, `MAX_LOCALS`, cascade-suppressed multi-error collection, and comprehensive warnings.
- Extend `ynwa-fsc` with `check` so scripts can be type-checked from the shell immediately.

**Non-Goals:**
- Lua code generation (`fs-lua-codegen`).
- Team-level assembly across 11 players × 7 handlers and cross-team unused-block/constant warnings (`fs-team-assembly`).
- External locale files for diagnostic messages (`fs-diagnostic-localization`).

## Decisions

### 1. Public API and separation of `check_preamble` / `check_handler`
```rust
pub const MAX_LOCALS: usize = 150;

pub struct GridDimensions {
    pub columns: u32,
    pub rows: u32,
}

pub struct AnalysisConfig {
    pub registry: StdlibRegistry,
    pub grid: GridDimensions,
}

pub fn check_preamble(
    program: &Program,
    config: &AnalysisConfig,
) -> Result<(CheckedPreamble, Vec<Diagnostic>), Vec<Diagnostic>>;

pub fn check_handler(
    program: &Program,
    preamble: &CheckedPreamble,
    config: &AnalysisConfig,
    current_player: Option<u32>,
) -> Result<(CheckedHandler, Vec<Diagnostic>), Vec<Diagnostic>>;
```
- `current_player` is an explicit parameter of `check_handler` (not part of `AnalysisConfig`), because a preamble is shared across all 11 players while a handler belongs to one player.
- Caching/reusing `CheckedPreamble` across multiple `check_handler` calls is completely up to the caller.
- `CheckedPreamble::empty()` is provided so callers (including `ynwa-fsc check` without `--preamble`) can check standalone handlers cleanly.

### 2. Typed, resolved IR (`src/ir.rs`)
- Mirrors the executable subset of `ast.rs`, but with every semantic resolution baked in:
  - `CheckedPreamble { constants: Vec<CheckedConstant>, blocks: Vec<CheckedBlock> }` (preserving declaration order + fast block-name and constant lookup via `has_block(&str)` / `constant(&str)`), where `CheckedConstant { name: String, value: CheckedExpr, ty: Type, span: Span }`.
  - `CheckedHandler { body: Vec<CheckedStmt> }`.
  - `CheckedExpr { kind: CheckedExprKind, ty: Type, span: Span }`:
    - `LocalVar(String)` vs `PreambleConst(String)` vs `StdlibGlobal { name: String, lua_fn: String }`;
    - `Call { name: String, lua_fn: String, args: Vec<CheckedExpr> }` — arguments already reordered into `StdlibRegistry` positional order;
    - `Binary { op: BinOp, left, right }` — `left.ty` and `right.ty` are guaranteed valid so codegen inspects `left.ty` directly for `+` (`Number` vs `String`) and `==`/`!=` (all 7 types);
    - `Domain(DomainLit)` — validated `1..11` and grid bounds.
  - `CheckedForStmt` carries resolved `order_by: Option<CheckedOrderBy { key, direction, lua_iterator }>`.
  - `CheckedDecisionStmt` carries resolved `lua_fn: String`, `arg: Option<CheckedExpr>`, `reason: Option<CheckedExpr>`.
- `#[derive(Debug, Clone, PartialEq, Serialize)]` so `ynwa-fsc check --json` or future tools can inspect it if needed.

### 3. Two-pass preamble checking, literal constants & `use` cycle detection
- **Pass 1 (`check_preamble`):** iterate `program.items`:
  - for `TopLevelItem::Block(block)`: register block name while reporting `DuplicateBlockName` (or conflict with an already-declared preamble constant) and `NameConflictsWithStdlib`;
  - for `TopLevelItem::Stmt(Stmt::Let { name, value, span })`: validate that `name` does not conflict with `StdlibRegistry`, existing preamble blocks, or existing preamble constants; validate that `value` is a pure literal (`Number`, `String`, `Bool`, `Domain` with range/grid checks, or `Unary(Neg, Number)`) — rejecting calls, identifiers/stdlib globals, and other operators with `NonLiteralPreambleConstant`; record the validated `CheckedConstant`;
  - for any other `TopLevelItem::Stmt` (`Set`, `If`, `For`, `Use`, `Decision`): report `TopLevelStatementInPreamble`.
- **Pass 2:** check every block's body (with all valid preamble block names and read-only preamble constants visible for forward references), recording `use` edges `caller -> callee`.
- **Cycle detection:** run 3-color DFS (`Unvisited`, `Visiting`, `Visited`) over the `use` graph; report `CyclicBlockUse { cycle: Vec<String> }` on back-edges without duplicating the same cycle endlessly.

### 4. Internal `CheckedType` for cascade suppression
- Internal to `sema`: `enum CheckedType { Known(Type), Error }`.
- Any expression whose sub-expression fails produces `CheckedType::Error`; subsequent operators/statements encountering `CheckedType::Error` skip redundant type-mismatch diagnostics so only root causes are reported.
- A `let x = <bad_expr>` binds `x` with `CheckedType::Error` so references to `x` later in the block do not trigger false `UnknownIdentifier` or cascading type mismatches.

### 5. Scoping, initialization order, `MAX_LOCALS`, and warnings
- Lexical scope stack (`Vec<Scope>`) per block/handler.
- **Initialization order:** in `let x = expr`, evaluate `expr` *before* inserting `x`; in `for p in src`, evaluate `src` *before* pushing the loop scope with `p`.
- **Role-mismatch classification:** when resolving an identifier in an expression, check locals → preamble constants (`PreambleConst`) → stdlib globals → if missing, check whether it's a stdlib function, action, `order by` key, or preamble block and emit `SymbolUsedInWrongRole { name, actual_role, expected_role }` instead of generic `UnknownIdentifier`. Similarly, `set` on a stdlib global emits `CannotAssignToStdlibGlobal`, and `set` on a preamble constant emits `CannotAssignToPreambleConstant`. Declaring a local `let` or `for` variable with the same name as a preamble constant is rejected just like a conflict with a preamble block.
- **Empty call `foo()`:** check `StdlibRegistry::global` (emit `CallOnStdlibGlobal` hinting to remove `()`) → `StdlibRegistry::function` (emit `MissingCallArgument` for its required params) → otherwise `UnknownFunction` / `SymbolUsedInWrongRole`.
- **Local-variable limit:** track peak active local count (all `let` + `for` bindings active in nested scopes of a single block/handler); when adding a binding pushes the active count above `MAX_LOCALS` (`150`), emit `TooManyLocals { limit: MAX_LOCALS }`.
- **Warnings:**
  - Every `let` and `for` binding tracks `read: bool`; popping a scope emits `UnusedVariable { name }` or `UnusedLoopVariable { name }` if `!read` (writing via `set` does not set `read`).
  - Statement-list checking returns `always_exits: bool`: `Stmt::Decision` sets `always_exits = true`; `Stmt::If` sets `always_exits = true` iff `!else_body.is_empty()` and every branch (`if`, all `else if`, `else`) has `always_exits == true`. Once `always_exits` is `true`, the first subsequent statement in the same list emits one `UnreachableCode` warning (while still type-checking unreachable statements so real errors aren't hidden).
  - If `current_player == Some(n)` in `check_handler`, any explicit `teammates[...]` containing `n` emits `SelfInTeammatesList { number: n }`.

### 6. CLI `ynwa-fsc check`
- Syntax:
  - `ynwa-fsc check <file | -> [--preamble <file>] [--preamble-only] [--columns <N>] [--rows <N>] [--player <N>] [--json]`
- Defaults: `--columns 26 --rows 40` (standard YNWA pitch grid) when omitted; `--preamble-only` runs `check_preamble`; otherwise runs `check_handler` (loading and checking `--preamble <file>` first if supplied, failing fast on preamble errors per `dsl-spec.md` §5).

## Risks / Trade-offs

- **Default grid dimensions in `ynwa-fsc check`:** hardcoding default `26 x 40` in the CLI is a convenience only; callers can always override with `--columns` / `--rows`, and `ynwa-fs-compiler` itself takes `GridDimensions` explicitly with no hardcoded defaults.

## Test strategy

All unit tests live in co-located `*_tests.rs` files in `ynwa-fs-compiler`, plus CLI integration tests in `ynwa-fsc`:

1. **`ynwa-fs-compiler/src/sema/sema_tests.rs`** (maximum parameterized positive + negative combinatorics):
   - *Valid IR tests* (traces to `Checking a valid preamble and handler produces a typed, resolved IR`): forward `use` references, preamble literal `let` constants (all literal kinds including negative numbers, `region`, `teammate`/`opponent`, `teammates[...]`/`opponents[...]`, referenced from both preamble blocks and handlers including forward references), all 7 types, all operators (including `number + number`, `string + string`, `==`/`!=` on all 7 types, `player in area`, `position in area`), overloaded calls (`distance`, `count_*_around`, `position_*`, `run_to`, `kick_to`), named argument reordering into Lua positional order, `order by` iterator resolution, sequential non-overlapping `let`/`for` scopes, `CheckedPreamble` reuse across multiple handlers.
   - *File-role tests* (traces to `File-role validation separates preamble declarations from handler statements`): disallowed top-level statements (`set`, `if`, `for`, `use`, `decision:`) in preamble, non-literal preamble `let` initializers (stdlib global `ball_position`, function call `distance(...)`, binary operator `1 + 2`, identifier reference), multiple `block`s in handler.
   - *Name/scope/role tests* (traces to `Name resolution, scoping, shadowing, stdlib conflicts, and symbol roles`): undeclared ident, `set` on undeclared / `for` var / preamble constant / every kind of stdlib global, shadowing in same & nested scopes (`let`-`let`, `let`-`for`, `for`-`let`, `for`-`for`), conflict with stdlib global/function/action/order-by-key, conflict with preamble block or constant name (including block-vs-constant conflict in preamble), duplicate block/constant names, unknown `use` block, unknown `order by` key, self-init `let x = x` & `for p in p`, role mismatches (`let d = distance`, `let a = chase_ball`, `let b = my_block`, `let k = distance_to_me`).
   - *Type/call/decision tests* (traces to `Type inference, operator rules, overloaded calls, and decision signatures`): full operator type-error matrix (`+` string+number, `-`/`*`/`<`/`<=`/`>`/`>=` on non-numbers, `and`/`or`/`not` on non-bools, `==`/`!=` mismatched types, `in` wrong left/right, `if`/`else if`/`where` non-bool, `for` non-`player_list`, `set` mismatched type, `because` non-string); `foo()` for stdlib global / stdlib function / unknown / block; unknown/missing/duplicate/wrong-type call args; unknown action, wrong arity (0 vs 1), wrong arg type.
   - *Domain/cycle/limit tests* (traces to `Domain bounds, use-graph acyclicity, and local-variable limit`): `teammate`/`opponent`/`teammates[...]`/`opponents[...]` with `0`, `1`, `11`, `12`; `region A0`, `region A41`, `region AA1` (out of `26x40`), inverted `region B2:A1` / `region A3:A2` / `region B1:A1`; direct cycle `A -> A`, indirect 2- and 3-node cycles `A -> B -> C -> A`, diamond DAG (valid, NOT a cycle!); exact boundary `MAX_LOCALS` (150 passes, 151 fails, sequential non-overlapping scopes reusing slots pass).
   - *Multi-error & cascade suppression tests* (traces to `Multi-error collection suppresses cascading type errors`): multiple independent errors in one block/handler all reported; `let a = unknown; let b = a + 1` reports only `unknown` without secondary error on `a + 1`.
   - *Warning tests* (traces to `Warnings report unused bindings, unreachable code, and self-player lists without failing compilation`): unused `let` (never read, and written-only via `set`), unused `for` var (unread vs read only in `where` vs read only in `do`), unreachable code after `decision:` and after exhaustive `if/else if/else` (single warning on first unreachable stmt, no warning when `else` is missing or one branch doesn't exit), `current_player: Some(7)` with `teammates[7, 9]` vs `None`.
2. **`ynwa-fs-compiler/src/diagnostics_tests.rs`**: update `all_kinds()` to cover every new semantic `DiagnosticKind` (code stability, non-empty `Display`, JSON serialization).
3. **`ynwa-fsc/src/cli_tests.rs` & `ynwa-fsc/tests/cli_integration.rs`** (traces to `Checking preamble and handler files via ynwa-fsc check`): CLI flag parsing and binary exit-code/stderr/JSON tests for `ynwa-fsc check`.

