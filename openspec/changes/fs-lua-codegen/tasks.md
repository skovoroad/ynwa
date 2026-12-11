# Tasks

## 1. `HandlerKind` and Core Lua Code Generator (`ynwa-fs-compiler/src/codegen/`)

- [ ] 1.1 Define `HandlerKind` (7 reaction handlers with `ALL`, `as_str`, `FromStr`) and stub `emit_preamble` / `emit_handler` with `todo!()` in `ynwa-fs-compiler/src/codegen/mod.rs` (wired into `lib.rs`), and write failing parameterized unit tests in `ynwa-fs-compiler/src/codegen/codegen_tests.rs` covering `HandlerKind` round-trip, preamble constants (`_fs_c_*`) and blocks (`_fs_blk_*`), `use` inside `do ... end` with `_fs_d`, all expressions/operators (`--x`, `-0.0`, `+` number vs string, `==`/`!=` across all 7 types, `in`), domain literals, stdlib globals/calls, 0- and 1-arg `decision:` with/without `because`, all 4 `for` (`where`/`order by`) combinations including nested `_fs_t1`/`_fs_t2`, and string escaping / Lua injection payloads; verify `cargo test -p ynwa-fs-compiler` is red
- [ ] 1.2 Implement `HandlerKind` and the deterministic `LuaWriter` lowering (`emit_preamble`, `emit_handler`) in `ynwa-fs-compiler/src/codegen/mod.rs`; verify `cargo test -p ynwa-fs-compiler` is green

## 2. CLI `ynwa-fsc compile` Subcommand (`ynwa-fsc`)

- [ ] 2.1 Stub `Command::Compile` in `ynwa-fsc/src/cli.rs` and `ynwa-fsc/src/main.rs`, and write failing unit tests (`ynwa-fsc/src/cli_tests.rs`) and end-to-end binary tests (`ynwa-fsc/tests/cli_integration.rs`) for `ynwa-fsc compile` (`--preamble-only`, `--handler <name>` with/without `--preamble`, warnings on `stderr` + Lua on `stdout` with exit `0`, syntax/semantic errors on `stderr` + empty `stdout` with exit `1`, invalid/conflicting flags and unknown handler name with exit `2`); verify `cargo test -p ynwa-fsc` is red
- [ ] 2.2 Implement `ynwa-fsc compile` in `ynwa-fsc/src/cli.rs` and `ynwa-fsc/src/main.rs`; verify `cargo test -p ynwa-fsc` is green

## 3. End-to-End Lua VM Execution Tests (`ynwa-script-tests`)

- [ ] 3.1 Add `ynwa-fs-compiler` dependency to `ynwa-script-tests/Cargo.toml` and write failing end-to-end tests executing compiled FootballScript preambles and handlers in a real Lua VM with `core.lua` + `stdlib.lua` (covering preamble constants including `teammates[...]` excluding `me`, forward `use` with early `decision:` propagation, `for` with `where` + `order by`, `==`/`!=` across all 7 types, `--x` double negation, string-injection payload returning literal `reason` safely, and fallthrough handler returning `stop("no decision")`); verify `cargo test -p ynwa-script-tests` runs and exercises the compiled pipeline
- [ ] 3.2 Resolve any runtime/lowering edge cases surfaced by the Lua VM e2e tests and verify `cargo test -p ynwa-script-tests` is green

## 4. Final Verification

- [ ] 4.1 Run workspace quality checks (`cargo test`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check`) and confirm zero errors or warnings

