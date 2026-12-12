# Tasks

## 1. Team Assembly Diagnostics and API (`diagnostics.rs`, `team/mod.rs`)

- [ ] 1.1 Add `UnusedPreambleBlock` and `UnusedPreambleConstant` to `DiagnosticKind` in `ynwa-fs-compiler/src/diagnostics.rs` (stubbing `code()`/`Display` with `todo!()`), and update `ynwa-fs-compiler/src/diagnostics_tests.rs` so `all_kinds()` covers both; verify `cargo test -p ynwa-fs-compiler` is red
- [ ] 1.2 Implement `code()` and `Display` for `UnusedPreambleBlock` and `UnusedPreambleConstant`; verify `cargo test -p ynwa-fs-compiler` is green

## 2. Core Team Assembly Implementation (`team/`)

- [ ] 2.1 Define `TeamSource`, `PlayerSource` (backed by `[String; 7]` indexed by `HandlerKind::index()`), `CompiledTeam`, `TeamDiagnosticLocation`, `TeamDiagnostic` and stub `assemble_team` with `todo!()` in `ynwa-fs-compiler/src/team/mod.rs` (wired into `lib.rs`), and write failing parameterized unit tests in `ynwa-fs-compiler/src/team/team_tests.rs` covering valid 11×7 assembly, preamble fail-fast short-circuiting, multi-player/multi-handler error collection and ordering (excluding warnings from `Err`), retained preamble-internal warnings, transitive reachability for `UnusedPreambleBlock` / `UnusedPreambleConstant` (including dead block pairs), and per-player `SelfInTeammatesList` warnings; verify `cargo test -p ynwa-fs-compiler` is red
- [ ] 2.2 Implement `assemble_team` (preamble check retaining warnings, 77-handler check, handler-rooted reachability DFS for unused preamble warnings, Lua emission for preamble and 11 player scripts) in `ynwa-fs-compiler/src/team/mod.rs`; verify `cargo test -p ynwa-fs-compiler` is green

## 3. End-to-End Lua VM Team Execution Test (`ynwa-script-tests`)

- [ ] 3.1 Add an end-to-end test in `ynwa-script-tests` that calls `assemble_team` on a full 11×7 FootballScript team and executes `preamble_lua` + `player_scripts` in the real Lua VM (`core.lua` + `stdlib.lua`) via `make_decision()` across multiple game states; verify `cargo test -p ynwa-script-tests` passes

## 4. Final Verification

- [ ] 4.1 Run workspace quality checks (`cargo test`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check`) and confirm zero errors or warnings

