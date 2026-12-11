# Tasks

## 1. Semantic Diagnostics and Typed IR (`diagnostics.rs`, `ir.rs`)

- [ ] 1.1 Extend `DiagnosticKind` in `ynwa-fs-compiler/src/diagnostics.rs` with all semantic error and warning variants (stubbing `code()`/`Display` with `todo!()`), and update `ynwa-fs-compiler/src/diagnostics_tests.rs` so `all_kinds()` covers every new variant (code, `Display`, JSON serialization); verify `cargo test -p ynwa-fs-compiler` is red
- [ ] 1.2 Implement `code()` and English `Display` for all new `DiagnosticKind` variants and define the typed, resolved IR types in `ynwa-fs-compiler/src/ir.rs` (`CheckedPreamble`, `CheckedConstant`, `CheckedBlock`, `CheckedHandler`, `CheckedStmt`, `CheckedIfStmt`, `CheckedForStmt`, `CheckedOrderBy`, `CheckedDecisionStmt`, `CheckedExpr`, `CheckedExprKind` including `PreambleConst`), verifying `cargo test -p ynwa-fs-compiler` is green

## 2. Core Semantic Analyzer: Structure, Names, Scopes, and Types (`sema/`)

- [ ] 2.1 Stub `ynwa-fs-compiler/src/sema/mod.rs` (`MAX_LOCALS`, `GridDimensions`, `AnalysisConfig`, `check_preamble`, `check_handler`) with `todo!()`, and write failing parameterized unit tests in `ynwa-fs-compiler/src/sema/sema_tests.rs` covering valid typed IR production (forward `use`, preamble literal `let` constants including negative numbers and domain literals referenced from blocks and handlers, all 7 types, all operators, overloaded calls with positional argument reordering, `order by` iterator resolution, sequential scopes), file-role and non-literal preamble constant errors, name/scope/shadowing/stdlib-conflict/preamble-constant-conflict/role-mismatch errors, `set` on preamble constants, self-initialization (`let x = x`, `for p in p`), and the full operator/call/`foo()`/`decision:` type-error matrix; verify `cargo test -p ynwa-fs-compiler` is red
- [ ] 2.2 Implement two-pass `check_preamble` (blocks + literal `let` constants), `check_handler`, lexical scoping, role-mismatch resolution, type inference/checking with internal `CheckedType::Error` cascade suppression, and typed IR construction in `ynwa-fs-compiler/src/sema/mod.rs`, verifying all tests from 2.1 pass

## 3. Domain Bounds, `use` Cycle Detection, `MAX_LOCALS`, Multi-Error Collection, and Warnings

- [ ] 3.1 Add failing parameterized unit tests in `ynwa-fs-compiler/src/sema/sema_tests.rs` covering player number bounds (`0`, `1`, `11`, `12`), `region` grid bounds (`A0`, out-of-range col/row, inverted `from > to`), direct and indirect `use` cycles vs valid diamond DAGs, exact `MAX_LOCALS` boundary (`150` vs `151`, plus non-overlapping scopes), multi-error collection with cascade suppression, and all warnings (unused `let` including write-only `set`, unused `for` var, unreachable code after `decision:` and exhaustive `if`/`else`, `current_player` in explicit `teammates[...]`); verify new tests are red
- [ ] 3.2 Implement domain checks, 3-color DFS cycle detection, `MAX_LOCALS` tracking, and warning emission (`UnusedVariable`, `UnusedLoopVariable`, `UnreachableCode`, `SelfInTeammatesList`), verifying all `ynwa-fs-compiler` tests pass

## 4. CLI `ynwa-fsc check` Subcommand

- [ ] 4.1 Stub `Command::Check` in `ynwa-fsc/src/cli.rs` and `ynwa-fsc/src/main.rs`, and add failing unit tests (`ynwa-fsc/src/cli_tests.rs`) and end-to-end binary tests (`ynwa-fsc/tests/cli_integration.rs`) for `ynwa-fsc check` (valid preamble/handler exit `0`, warnings on `stderr` with exit `0`, semantic/syntax errors exit `1` in text and `--json`, preamble error short-circuiting, invalid flags/missing files exit `2`); verify `cargo test -p ynwa-fsc` is red
- [ ] 4.2 Implement `ynwa-fsc check` in `ynwa-fsc/src/cli.rs` and `ynwa-fsc/src/main.rs`, and verify `cargo test -p ynwa-fsc` is green

## 5. Final Verification

- [ ] 5.1 Run workspace quality checks (`cargo test`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check`) and confirm zero errors or warnings

