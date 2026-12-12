# Design

## Context

See `proposal.md` for motivation and `context/arch/compiler-integration-and-storage-plan.md` §5. `ynwa-fs-compiler` already provides `parse`, `check_preamble`, `check_handler`, `emit_preamble`, `emit_handler`, and `HandlerKind`. Team assembly is the final compiler layer before integrating FootballScript into `ynwa-repository` and the match engine.

## Goals / Non-Goals

**Goals:**
- Model a complete 11×7 team input (`TeamSource`, `PlayerSource`) so missing players or missing handlers are unrepresentable in Rust types.
- Compile and validate the entire team in one call (`assemble_team`) with fail-fast preamble error handling, deterministic `(player, HandlerKind)` error tagging, and transitive reachability tracking for unused preamble blocks and constants.
- Keep `ynwa-fs-compiler` standalone with zero dependencies on other YNWA crates.

**Non-Goals:**
- Filesystem or SQLite loading of teams (`2-tactic-sqlite-repository`).
- `ynwa-core` / `ynwa-football` engine integration (`3-integrate-fs-into-engine`).

## Decisions

### 1. Type-safe team input and output (`ynwa-fs-compiler/src/team/mod.rs`)
```rust
pub struct TeamSource {
    pub preamble: String,
    pub players: [PlayerSource; 11], // index 0..10 corresponds to tactical number 1..=11
}

pub struct PlayerSource {
    handlers: [String; 7], // indexed by HandlerKind::index() in HandlerKind::ALL order
}
```
- `PlayerSource` stores a fixed `[String; 7]` indexed by `HandlerKind::index()` (matching `HandlerKind::ALL`), constructed via `PlayerSource::new(|kind| ...)` (a single kind-keyed constructor that fills `HandlerKind::ALL` order internally) and accessed via `handler(kind) -> &str`. Missing handlers are unrepresentable in the type (project style rule 9), and `HandlerKind` does not need `Ord` for map keys.
- Output:
```rust
pub struct CompiledTeam {
    pub preamble_lua: String,
    pub player_scripts: [String; 11],
}

pub enum TeamDiagnosticLocation {
    Preamble,
    Handler { player: u32, handler: HandlerKind },
}

pub struct TeamDiagnostic {
    pub location: TeamDiagnosticLocation,
    pub diagnostic: Diagnostic,
}
```

### 2. Compilation flow and reachability for unused preamble symbols
1. Parse and check `source.preamble` via `parse` + `check_preamble`. If any error occurs, return `Err(preamble_errors)` immediately without checking any handler. If preamble check succeeds, retain any preamble warnings (e.g., `UnusedLocal`, `UnreachableCode` inside preamble blocks) tagged with `TeamDiagnosticLocation::Preamble`.
2. For each player `idx` in `0..11` (`player_number = (idx + 1) as u32`) and each `kind` in `HandlerKind::ALL`:
   - `parse` and `check_handler(&program, &checked_preamble, config, Some(player_number))`.
   - Collect errors and warnings separately, each tagged with `TeamDiagnosticLocation::Handler { player: player_number, handler: kind }`.
3. If any handler produced errors, return `Err(all_handler_errors)` containing only error diagnostics (warnings are not mixed into `Err`).
4. Compute used preamble symbols across all 77 `CheckedHandler`s and reachable `CheckedBlock`s:
   - Walk `CheckedStmt`/`CheckedExpr` of all 77 handlers to collect directly referenced `Use(block)` and `PreambleConst(name)`.
   - BFS/DFS from directly used blocks through their `Use(block)` edges to find all transitively used blocks and all `PreambleConst(name)` referenced inside reachable blocks.
   - Append `UnusedPreambleBlock { name }` and `UnusedPreambleConstant { name }` (`Severity::Warning`, `TeamDiagnosticLocation::Preamble`) for any preamble block/constant not reached (preserving preamble declaration order) alongside the retained preamble warnings and per-handler warnings.
   - Note: a block used *only* by another unused block is still reported as unused because reachability starts from the 77 handlers.
5. Emit `preamble_lua = emit_preamble(&checked_preamble)` and for each player concatenate `emit_handler(kind, &checked_handler)` for all 7 `HandlerKind::ALL` separated by blank lines. Return `Ok((compiled, all_warnings))`.

### 3. New diagnostic kinds (`src/diagnostics.rs`)
- `UnusedPreambleBlock { name: String }` (code `"unused_preamble_block"`, `Severity::Warning`)
- `UnusedPreambleConstant { name: String }` (code `"unused_preamble_constant"`, `Severity::Warning`)

## Risks / Trade-offs

- **Transitive unused-block tracking:** computing reachability from the 77 handlers instead of raw reference counts catches dead pairs (`block A` calls `use B`, neither called by any handler), with negligible cost (~30 lines of DFS over `CheckedPreamble`).

## Test strategy

1. **`ynwa-fs-compiler/src/team/team_tests.rs`**:
   - *Valid 11×7 assembly* (traces to `Assembling a valid 11x7 team compiles preamble and all player scripts`): valid team using preamble constants, forward `use` blocks, and player-specific handlers produces `CompiledTeam` with `_fs_c_*`, `_fs_blk_*`, and all 7 `function <handler>()` definitions in every `player_scripts[0..11]`.
   - *Preamble fail-fast* (traces to `Preamble errors short-circuit team assembly without cascading across 77 handlers`): preamble syntax error and preamble semantic error with intentionally broken handlers return only `Preamble` diagnostics.
   - *Multi-handler error grouping* (traces to `Handler errors are collected and grouped by player and handler kind`): syntax error in player 2 `i_have_ball` + semantic errors in player 9 `ball_is_free` and player 11 `i_have_set_piece` all reported in deterministic `(player, HandlerKind)` order.
   - *Cross-team warnings* (traces to `Cross-team warnings detect unused preamble blocks and constants`): unused block, unused constant, transitively-used block/constant (NO warning), dead pair `A -> B` unreferenced by handlers (BOTH warned), retained preamble-internal warning (e.g., `UnusedLocal` inside a preamble block), plus `SelfInTeammatesList` warning for player `n` referencing `teammates[n]`.
2. **`ynwa-fs-compiler/src/diagnostics_tests.rs`**: cover `UnusedPreambleBlock` and `UnusedPreambleConstant` in `all_kinds()`.
3. **`ynwa-script-tests`**: assemble a full 11×7 team via `assemble_team`, load `preamble_lua` + `player_scripts[i]` into a real Lua VM with `core.lua` + `stdlib.lua`, and verify `make_decision()` across game states.

