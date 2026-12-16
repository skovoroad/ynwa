# Design

## Context

Directional predicates currently live in two layers:
- `ynwa-scripts/preambles/stdlib.lua` implements single-argument `is_ahead(player)`, `is_behind(player)`, `is_left(player)`, `is_right(player)` with `DIRECTION_TOLERANCE = 0.5` m against `my_position()`, plus zero-argument `is_ball_ahead()` and `is_ball_behind()` with `0.0` m tolerance.
- `ynwa-scripts/stdlib.toml` declares those symbols for `ynwa-fs-compiler`, which enforces mandatory named arguments on every function call and validates all symbols against `preambles/{core,stdlib}.lua` via `ynwa-script-tests`.

Because `stdlib.lua` already provides `to_position(value)` for `player | position` dispatch (used by `distance`, `is_in_area`, `count_*_around`, and `position_*`), and `StdlibRegistry` already maps each FootballScript global name independently to a `lua_fn`, the change requires no compiler architecture changes — only updates to the Lua preamble, the TOML registry, tests, team scripts, and documentation.

## Goals / Non-Goals

**Goals:**
- Unify `is_ahead`, `is_behind`, `is_left`, and `is_right` into explicit two-argument predicates `(pos, of)` where both arguments accept `player | position`.
- Eliminate perspective ambiguity and dead-zone inconsistency by using strict (`0.0` m) coordinate comparison in Team Orientation.
- Retire `is_ball_ahead` and `is_ball_behind` cleanly with no compatibility shims.
- Provide `ball` as a FootballScript global alias for `ball_position` without duplicating Layer 1 Lua functions in `core.lua`.
- Keep all team scripts (`teams/`), tests, and docs (`context/user-docs/`, `context/football-script/`) consistent with the updated API.

**Non-Goals:**
- Renaming `my_position` (or `basic_position` / `attack_position` / `defence_position`) or adding a `me` global.
- Adding `area` support to directional predicates.
- Changing `core.lua` (Layer 1 keeps `ball_position()` as the single underlying function).
- Changing FootballScript grammar, type system, or codegen rules.

## Decisions

### 1. Explicit two-argument signatures: `is_{ahead,behind,left,right}(pos, of)`
Both parameters accept `player | position` and resolve through `to_position`:
- `is_ahead(pos, of)` → `to_position(pos).z > to_position(of).z`
- `is_behind(pos, of)` → `to_position(pos).z < to_position(of).z`
- `is_left(pos, of)` → `to_position(pos).x < to_position(of).x`
- `is_right(pos, of)` → `to_position(pos).x > to_position(of).x`

*Rationale:* Mandatory named arguments in FootballScript make `is_ahead(pos = p, of = my_position)` and `is_behind(pos = ball, of = my_position)` self-documenting, consistent with `distance(from = ..., to = ...)`, and strictly more expressive (e.g., `is_ahead(pos = p, of = ball)`). Parameter name `pos` matches existing `player | position` parameters in `stdlib.toml` (`count_*_around`, `position_*`).

*Alternatives considered:* Single-argument `is_ahead_of_me` / `is_behind_me` / `is_left_of_me` / `is_right_of_me` (rejected: awkward English asymmetry between `ahead_of_me` and `behind_me`, and cannot compare two arbitrary entities such as a teammate against the ball); inverted `am_i_ahead(of = ...)` (rejected: forces mental inversion inside `for p in targets where ...` filters).

### 2. Zero tolerance (`0.0` m) and strict self-comparison
Remove `DIRECTION_TOLERANCE` from `stdlib.lua`. All four predicates use strict `<` / `>` comparisons. Equal coordinates on the compared axis — including self-comparison (`is_ahead(pos = my_position, of = my_position)` or comparing a player against themselves) — return `false` without raising an error.

*Rationale:* Eliminates the 1 m dead zone (`±0.5` m) and aligns player and ball directional semantics so branching like `if is_behind(pos = ball, of = my_position) then ... else ...` has no gap.

### 3. `ball` alias in `stdlib.toml` only
Declare both `ball_position` and `ball` in `ynwa-scripts/stdlib.toml` with `type = "position"` and `lua_fn = "ball_position"`. `core.lua` remains unchanged.

*Rationale:* `StdlibRegistry` already decouples FootballScript symbol names from `lua_fn` targets and does not require `lua_fn` uniqueness across globals. Keeping `ball_position` preserves clarity alongside `my_position`, while `ball` makes spatial expressions concise without adding a redundant Lua wrapper to Layer 1.

*Note on symbol reservation:* Adding `ball` to `stdlib.toml` reserves `ball` in FootballScript variable/block/constant namespaces (enforced by `StdlibRegistry::contains_name`). Existing `teams/` scripts should be checked to ensure no local variable or constant is named `ball`.

### 4. Retire `is_ball_ahead` and `is_ball_behind`
Remove `is_ball_ahead` and `is_ball_behind` from `stdlib.lua` and `stdlib.toml`, and migrate call sites in `teams/coventry/preamble.fs` and `teams/coventry/players/06/team_has_ball.fs` to `is_behind(pos = ball, of = my_position)` (or `ball_position`).

## Risks / Trade-offs

- **Slightly more verbose calls in `where` clauses:** `is_ahead(player = p)` becomes `is_ahead(pos = p, of = my_position)`. Accepted trade-off for unambiguous perspective and general two-point comparisons.
- **Reserving `ball` as a stdlib global:** Any FootballScript script declaring `let ball = ...` will now fail semantic analysis with a stdlib conflict error. Low risk — `teams/` scripts are in-repo and verified by compilation tests.
- **Removing `0.5` m tolerance:** Players running nearly level may flip between `ahead` and `behind` across ticks if coordinates oscillate slightly. Acceptable and consistent with how `is_ball_ahead`/`is_ball_behind` already behaved.

## Test strategy

Every test below traces directly to the modified scenarios in `scripting-and-protocols` and `football-script`:

1. **Registry catalog & alias tests (`ynwa-fs-compiler/src/registry/registry_tests.rs`):**
   - *Traces to:* `Declarative Standard-Library Symbol Registry (stdlib.toml)` → `Builtin registry loads and covers the agreed stdlib catalog`.
   - Verify `is_ahead`, `is_behind`, `is_left`, `is_right` declare `[(pos, [Player, Position]), (of, [Player, Position])] -> Boolean`.
   - Verify `is_ball_ahead` and `is_ball_behind` are absent from `StdlibRegistry::builtin()`.
   - Verify both `ball_position` and `ball` exist with `Type::Position` and `lua_fn == "ball_position"`.
2. **Compiler semantic & codegen tests (`ynwa-fs-compiler`):**
   - *Traces to:* `Declarative Standard-Library Symbol Registry (stdlib.toml)` & `FootballScript Semantic Analysis and Typed IR`.
   - Verify named-argument calls in both orders (`is_ahead(pos = p, of = ball)` and `is_ahead(of = my_position, pos = p)`) type-check for all combinations of `player` and `position` and lower to `is_ahead(pos_lua, of_lua)` in positional order.
   - Verify `ball` resolves as a `position` global lowering to `ball_position()`, and `let ball = ...` is rejected as a stdlib conflict.
3. **Lua directional predicate contract & edge-case tests (`ynwa-script-tests/tests/stdlib_functions.rs`):**
   - *Traces to:* `Engine Preamble Layer Boundaries (Layers 1 and 2)` → `Directional predicates in team orientation`, `Overloaded player | position queries and is_in_area`, `Ball directional predicates without tolerance`, `Unknown player number error handling`.
   - Parameterized/matrix checks for all four predicates across `player`/`player`, `player`/`position`, `position`/`player`, and `position`/`position` combinations.
   - Zero-tolerance boundary: small offset (`0.1` m, and previously-excluded `0.5` m) returns `true`; exact equality (`0.0` m offset) and self-comparison (`pos == of`, e.g., `is_ahead(my_position(), my_position())`, `is_ahead(teammate(2), teammate(2))`) return `false`.
   - Unknown squad number (`teammate(99)` / `opponent(99)`) in either `pos` or `of` raises a Lua error.
   - Retired `is_ball_ahead` and `is_ball_behind` evaluate to `nil` in public scope; `DIRECTION_TOLERANCE` is absent.
4. **Team B symmetry tests (`ynwa-script-tests/tests/team_orientation.rs`):**
   - *Traces to:* `Engine Preamble Layer Boundaries (Layers 1 and 2)` → `Directional predicates in team orientation`.
   - Verify that for symmetric Display Orientation positions, `Team::A` and `Team::B` evaluate opposite directional results (`ahead` ↔ `behind`, `left` ↔ `right`) for `is_{ahead,behind,left,right}(pos, of)`.
5. **Team script compilation & stdlib sync tests (`ynwa-script-tests`):**
   - *Traces to:* `Declarative Standard-Library Symbol Registry (stdlib.toml)` and `Engine Preamble Layer Boundaries (Layers 1 and 2)`.
   - Verify all `teams/` `.fs` scripts compile cleanly against the updated `stdlib.toml` and that every `lua_fn` target in `stdlib.toml` (including `ball` → `ball_position`) exists as a function in the Lua VM.

