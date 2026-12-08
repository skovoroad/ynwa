# Tasks

## 1. Crate Scaffold and Argument Parser (`ynwa-fsc`)

- [ ] 1.1 Scaffold `ynwa-fsc` binary crate in root `Cargo.toml` (depending only on `ynwa-fs-compiler` and `serde_json`), stub `ynwa-fsc/src/cli.rs` (`Command`, `InputSource`, `parse_args`, `USAGE`) with `todo!()`, and write failing parameterized unit tests in `ynwa-fsc/src/cli_tests.rs` covering `parse <file>`, `parse -`, `--json` in any flag position, `registry`, `--help`/`-h`, and all invalid argument combinations; verify `cargo test -p ynwa-fsc` is red
- [ ] 1.2 Implement `ynwa-fsc/src/cli.rs` and verify all `cli_tests` pass (`cargo test -p ynwa-fsc`)

## 2. Command Execution and Integration Tests

- [ ] 2.1 Add `#[derive(Serialize)]` to AST types in `ynwa-fs-compiler/src/ast.rs` (if not already present), stub command runner in `ynwa-fsc/src/main.rs`, and write failing end-to-end binary tests in `ynwa-fsc/tests/cli_integration.rs` covering valid file/`stdin` parsing (exit `0`, text and `--json`), lexical/syntax errors (exit `1`, text with `line:col` and `--json`), `registry` JSON output (exit `0`), and invalid CLI args / missing file (exit `2`); verify `cargo test -p ynwa-fsc` is red
- [ ] 2.2 Implement `ynwa-fsc/src/main.rs` (`parse`, `registry`, `--help`, exit codes `0`/`1`/`2`) and verify all tests in `ynwa-fsc` pass (`cargo test -p ynwa-fsc`)

## 3. Final Verification

- [ ] 3.1 Run workspace quality checks (`cargo test`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check`) and confirm zero errors or warnings

