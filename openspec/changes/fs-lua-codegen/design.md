# Design

## Context

See `proposal.md` for motivation. `ynwa-fs-compiler` already produces fully resolved, type-checked IR (`CheckedPreamble`, `CheckedHandler`, `CheckedStmt`, `CheckedExpr`) in `src/ir.rs`. All lowering rules are specified in `context/football-script/dsl-spec.md` §4 and security constraints in `context/football-script/compiler-plan.md` §5. `ynwa-scripts/preambles/stdlib.lua` already exposes the exact target runtime helpers (`teammate`, `opponent`, `teammates`, `opponents`, `region`, `each`, `order_by_*`, `is_in_area`, `eq_*`, all actions, and `make_decision()`).

## Goals / Non-Goals

**Goals:**
- Define `HandlerKind` (7 reaction handlers) and `codegen` (`emit_preamble`, `emit_handler`) in `ynwa-fs-compiler` as a pure, deterministic `LuaWriter` over `String` with zero re-resolution and zero dependencies on other YNWA crates.
- Guarantee complete identifier isolation via `_fs_*` prefixes, Lua 5.4 local-slot conservation via `do ... end`, parenthesized expression safety (including `--x`), and injection-safe string escaping.
- Expose `ynwa-fsc compile` in `ynwa-fsc`.
- Verify compiled Lua end-to-end in a real Lua VM in `ynwa-script-tests`.

**Non-Goals:**
- Team-level assembly across 11 players × 7 handlers (`fs-team-assembly`).
- Lua VM memory limits or runtime sandboxing changes in `ynwa-decisions`.
- Code optimization or dead-code elimination beyond clean deterministic emission.

## Decisions

### 1. Public API: `HandlerKind` and `codegen` module
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HandlerKind {
    IHaveBall,
    BallIsFree,
    TeamHasBall,
    OpponentHasBall,
    TeamHasSetPiece,
    OpponentHasSetPiece,
    IHaveSetPiece,
}

impl HandlerKind {
    pub const ALL: [HandlerKind; 7] = [ /* ... */ ];
    pub fn as_str(self) -> &'static str { /* ... */ }
}
// plus impl FromStr for HandlerKind (for CLI `--handler <name>` and future team assembly)

pub fn emit_preamble(preamble: &CheckedPreamble) -> String;
pub fn emit_handler(kind: HandlerKind, handler: &CheckedHandler) -> String;
```
- **Why `HandlerKind` instead of `&str`:** makes invalid or injected handler names unrepresentable in Rust types, matches `stdlib.lua`'s 7 global handler names verbatim, and will be reused directly by `fs-team-assembly`.

### 2. Name mangling (`_fs_*`) and Lua 5.4 local-slot conservation
- Every compiler-emitted identifier uses the single-underscore lowercase prefix `_fs_` (safe under Lua 5.4 §3.1 which reserves `_UPPER`, avoids metamethod `__*`, and cannot collide with `core.lua`/`stdlib.lua` globals):
  - Local `let` and `for` variables: `_fs_v_<name>`
  - Preamble constants: `_fs_c_<name>` (emitted as `function _fs_c_<name>() return <literal> end`, read as `_fs_c_<name>()`)
  - Preamble blocks: `_fs_blk_<name>` (emitted as `function _fs_blk_<name>() ... end`)
  - `use` return temporary: `_fs_d`
  - `for ... where ... order by` filter list temporary: `_fs_t1`, `_fs_t2`, ... (counter incremented per nesting depth inside a function, decremented on exit).
- **Slot conservation via `do ... end`:**
  - `use foo` emits:
    ```lua
    do
        local _fs_d = _fs_blk_foo()
        if _fs_d ~= nil then
            return _fs_d
        end
    end
    ```
  - `for` with both `where` and `order by` wraps the entire filter+sort loop in `do ... end` so `_fs_tN` is released immediately after the loop. Sequential `use` and `for` statements never accumulate Lua local slots against the 200-local limit.

### 3. Expression lowering, parenthesization, and string/number formatting
- **Parenthesization:** every unary and binary expression emits wrapped in parentheses:
  - `Unary(Neg, e)` → `(-(<e>))` — guarantees `--x` emits `(-(-(_fs_v_x)))`, never `--` (which starts a Lua comment).
  - `Unary(Not, e)` → `(not <e>)`.
  - Binary operators: `(<left> <lua_op> <right>)`, where `+` uses `..` when `left.ty == Type::String` and `+` when `left.ty == Type::Number`.
  - Equality (`==` / `!=`):
    - `Boolean` / `String`: `(<left> == <right>)` / `(<left> ~= <right>)`.
    - `Number` / `Position` / `Player` / `PlayerList` / `Area`: `eq_<type>(<left>, <right>)` for `==`, `(not eq_<type>(<left>, <right>))` for `!=`.
  - Membership (`in`): `is_in_area(<left>, <right>)`.
- **String escaping:** emit `"..."` escaping `\` → `\\`, `"` → `\"`, `\n` → `\n`, `\r` → `\r`, `\0` → `\0`.
- **Number formatting:** normalize `-0.0` to `0`, emit finite `f64` values via Rust's `Display` (integers without trailing `.0`, decimals cleanly formatted).

### 4. Statement lowering (`let`, `set`, `if`, `for`, `use`, `decision:`)
- `Let`: `local _fs_v_<name> = <expr>`
- `Set`: `_fs_v_<name> = <expr>`
- `If`: `if <cond> then ... elseif <cond> then ... else ... end`
- `For` (4 combinations):
  1. Neither `where` nor `order by`: `for _fs_v_<var> in each(<src>) do ... end`
  2. `where` only: `for _fs_v_<var> in each(<src>) do if <where> then ... end end`
  3. `order by` only: `for _fs_v_<var> in <lua_iterator>(<src>) do ... end`
  4. Both `where` and `order by`:
     ```lua
     do
         local _fs_tN = {}
         for _fs_v_<var> in each(<src>) do
             if <where> then
                 _fs_tN[#_fs_tN + 1] = _fs_v_<var>
             end
         end
         for _fs_v_<var> in <lua_iterator>(_fs_tN) do
             ...
         end
     end
     ```
- `Decision`: `return <lua_fn>(...)` with 0 or 1 argument followed by optional `reason`.

### 5. CLI `ynwa-fsc compile`
- Syntax:
  - `ynwa-fsc compile <file | -> --preamble-only [--columns <N>] [--rows <N>]`
  - `ynwa-fsc compile <file | -> --handler <name> [--preamble <file>] [--columns <N>] [--rows <N>] [--player <N>]`
- Passing both `--preamble-only` and `--handler`, passing neither, passing `--preamble`/`--player` with `--preamble-only`, or passing an unknown handler name exits with code `2`.
- Valid input prints generated Lua to `stdout` and any warnings to `stderr` (exit `0`). Syntax/semantic errors print diagnostics to `stderr`, print nothing to `stdout`, and exit with code `1`.

## Risks / Trade-offs

- **Extra parentheses in emitted Lua:** always parenthesizing compound expressions makes generated Lua slightly more verbose, but completely eliminates precedence bugs and the `--` comment hazard with trivial writer logic.
- **`ynwa-script-tests` dependency on `ynwa-fs-compiler`:** one-way dependency only; `ynwa-fs-compiler` remains completely standalone.

## Test strategy

1. **`ynwa-fs-compiler/src/codegen/codegen_tests.rs`** (unit tests for exact Lua output):
   - *Preamble & handler structure* (traces to `Emitting preamble constants, blocks, and handlers produces valid isolated Lua`): empty preamble/handler, constants of all literal types (`_fs_c_*`), forward-referencing blocks (`_fs_blk_*`), `use` wrapped in `do ... end` with `_fs_d`, all 7 `HandlerKind` variants (`as_str` / `FromStr` round-trip + `emit_handler` function header).
   - *Expressions & operators* (traces to `Expressions, operators, typed equality, and unary minus lower safely to Lua`): all binary/unary ops, `--x` / `---x` emitting without `--`, `-0.0` normalization, `+` on `Number` vs `String`, `==`/`!=` across all 7 types, `in` on `player`/`position`, `and`/`or`/`not` precedence.
   - *Domain literals, calls, and decisions* (traces to `Domain literals, calls, and decision statements lower to stdlib Lua contracts`): `teammate`/`opponent`, `region A1` & `region A1:B2`, `teammates[...]`/`teammates[]`/`teammates[9, 10]` and `opponents` equivalents, stdlib globals, reordered call arguments, 0-arg and 1-arg `decision:` with and without `because`.
   - *For-loop matrix* (traces to `For loops support all combinations of where and order by with nested slot isolation`): all 4 combinations (`plain`, `where`, `order by`, `where + order by`) plus nested `where + order by` verifying distinct `_fs_t1` / `_fs_t2` inside `do ... end`.
   - *String escaping & security* (traces to `String literal escaping prevents Lua code injection`): backslashes, quotes, control chars, and injection payload `\" .. error(\"pwned\") .. \"` verifying escaped output.
2. **`ynwa-fsc/src/cli_tests.rs` & `ynwa-fsc/tests/cli_integration.rs`** (traces to `Compiling preamble and handler files via ynwa-fsc compile`): CLI flag parsing (including invalid combinations, unknown `--handler`, missing mode), binary tests for `--preamble-only`, `--handler <name>` with `--preamble`, warnings on `stderr` + Lua on `stdout` (exit `0`), errors on `stderr` + empty `stdout` (exit `1`), invalid usage (exit `2`).
3. **`ynwa-script-tests`** (traces to `Compiled FootballScript executes end-to-end in the Lua VM`): compile FootballScript preamble + handlers via `ynwa-fs-compiler` and run them inside `LuaExecutor` / `DecisionEngine` with `core.lua` + `stdlib.lua` — covering preamble constants (`teammates[...]` excluding `me`, `region`, numbers), forward `use` with early `decision:` propagation, `for` with `where` + `order by`, `==`/`!=` on all 7 types, `--x` double negation, string injection payload returning literal `reason` safely, and empty/fallthrough handler returning `stop("no decision")`.

