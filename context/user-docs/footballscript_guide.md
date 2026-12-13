# FootballScript Language Guide

FootballScript is a small, statically typed domain-specific language (DSL) for writing football player decision logic in YNWA. This guide covers everything you need to write valid team preambles and player handlers from scratch.

For the complete catalog of built-in globals, functions, actions, and `order by` sort keys, see **[`scripting_player.md`](./scripting_player.md)**. For team directory layout and authoring rules, see **[`team_tactics_authoring_guide.md`](./team_tactics_authoring_guide.md)**.

---

## 1. Execution Model & File Roles

Whenever a player needs to make a decision, the simulator invokes **one of 7 reaction handlers** corresponding to the current match situation (`i_have_ball`, `ball_is_free`, `team_has_ball`, `opponent_has_ball`, `team_has_set_piece`, `opponent_has_set_piece`, `i_have_set_piece`).

- **Stateless per tick**: local variables are created fresh on every invocation and do not persist across ticks.
- **Two file roles**:
  1. **Team preamble (`preamble.fs`)**: shared across all 11 players. May contain **only** top-level `block ... end block` declarations and read-only literal `let` constants.
  2. **Player reaction handler (`players/<NN>/<handler>.fs`)**: bare statements (no function wrapper and no `block` declarations).

---

## 2. Lexical Rules & Formatting

- **Encoding**: UTF-8.
- **Case-sensitive**: all keywords and built-in symbols use `snake_case`. Uppercase letters are allowed in your own identifiers (and grid coordinates inside `region` literals are case-insensitive).
- **Free formatting**: spaces, tabs, and newlines separate tokens. There are **no semicolons (`;`)** — every statement starts with a keyword.
- **Comments**: single-line comments start with `#` and run to the end of the line.
- **Identifiers**: `[A-Za-z_][A-Za-z0-9_]*`, not matching any reserved keyword.
- **Numbers**: integers (`10`, `07`) and decimals (`10.5`, `0.25`, `.5`, `10.`). Scientific notation (`1e5`, `2.5E-1`) is **not supported**.
- **Strings**: single-line text in double quotes `"..."` with **no escape sequences** (`\` is an ordinary character; `"` and newlines cannot appear inside a string).

### Reserved Keywords (28)

These words cannot be used as variable or block names:

```text
and       asc       because   block     by        decision  desc
do        else      end       false     for       if        in
let       not       opponent  opponents or        order     region
set       teammate  teammates then      true      use       where
```

---

## 3. Types & Literals

FootballScript is **statically and strictly typed**. There are no type annotations in syntax — the compiler infers every variable's type from its initializer, and there are **no implicit or explicit type conversions**.

| Type | Meaning | Examples |
|---|---|---|
| `number` | Distance, count, numeric value | `10`, `3.5`, `-2`, `distance(...)` |
| `boolean` | Truth value | `true`, `false`, `is_corner`, `is_free(...)` |
| `string` | Text (mainly for `because` reasons) | `"press ball"`, `"switch play"` |
| `position` | 2D point on the pitch | `my_position`, `ball_position`, `position_ahead(...)` |
| `area` | Grid region or named pitch zone | `region I27:R40`, `opponent_penalty_area`, `left_half` |
| `player` | A specific teammate or opponent | `teammate 10`, `opponent 7`, a `for` loop variable |
| `player_list` | Immutable ordered list of players | `teammates[...]`, `teammates[9, 10, 11]`, `opponents[...]` |

### Domain Literals

- **Single player**:
  - `teammate <N>` or `opponent <N>`, where `<N>` is an integer literal from `1` to `11` (e.g., `teammate 9`, `opponent 1`).
- **Player lists**:
  - `teammates[...]` — all teammates **excluding the current player**, in ascending squad-number order.
  - `teammates[9, 10, 11]` — explicit list of teammates in the given order. The current player is **automatically excluded** at runtime (putting a player's own number in a list used by that player triggers a compiler warning). Duplicates such as `teammates[9, 9]` are allowed.
  - `teammates[]` — empty player list.
  - `opponents[...]`, `opponents[1, 2]`, `opponents[]` — all opponents, explicit list of opponents, or empty list.
- **Grid regions**:
  - `region <cell>` — single grid cell (shorthand for `region <cell>:<cell>`, e.g., `region M20`).
  - `region <from>:<to>` — inclusive rectangular region from top-left `<from>` to bottom-right `<to>` (e.g., `region I27:R40`).
  - Cell format is `<column><row>` (`A`–`Z` and `1`–`40` on the standard 26×40 pitch; letters are case-insensitive). Inverted ranges (`region R40:I27`) and out-of-bounds cells (`region A0`, `region AA1`) are compile errors.

---

## 4. Variables & Scoping

### Declaring and Updating Variables

```fs
let press_radius = 12
let target = opponent_penalty_area

if distance(from = my_position, to = ball_position) < press_radius then
    set press_radius = press_radius + 3
end if
```

- `let <name> = <expr>` declares a new local variable whose type is fixed to the type of `<expr>`.
- `set <name> = <expr>` reassigns an existing local variable. The new value must have the **exact same type**.

### Scoping Rules

- Each `block` and each handler has its own lexical scope.
- `if` / `else if` / `else` branches and `for` loops open nested scopes; variables declared inside them are not visible outside.
- **No shadowing**: declaring `let x = ...` or `for x in ...` when `x` already exists in the current or any enclosing scope of the same block/handler is a compile error. Sequential, non-overlapping scopes may reuse a name (for example, two consecutive `for p in ... end for` loops).
- **No self-initialization**: `let x = x` and `for p in p` are compile errors.
- **Immutable bindings**: you cannot `set` a preamble constant, a built-in global (`ball_position`, `is_corner`, etc.), or a `for` loop variable.
- **No name conflicts**: variable names and block names cannot match any built-in symbol (global, function, action, or `order by` key), any preamble constant, or any preamble block.
- **Local limit**: at most `150` simultaneously active local variables per block or handler.

---

## 5. Operators & Precedence

From **lowest** to **highest** precedence:

| Level | Operators | Associativity | Operand & Result Types |
|---|---|---|---|
| 1 (lowest) | `or` | Left | `(boolean, boolean) -> boolean` (short-circuit) |
| 2 | `and` | Left | `(boolean, boolean) -> boolean` (short-circuit) |
| 3 | `not` | Right (unary) | `boolean -> boolean` |
| 4 | `==`, `!=` | Non-associative | `(T, T) -> boolean` (any matching type `T`) |
| 4 | `<`, `<=`, `>`, `>=` | Non-associative | `(number, number) -> boolean` |
| 4 | `in` | Non-associative | `(player \| position, area) -> boolean` |
| 5 | `+` | Left | `(number, number) -> number` or `(string, string) -> string` |
| 5 | `-` | Left | `(number, number) -> number` |
| 6 | `*` | Left | `(number, number) -> number` |
| 7 (highest) | `-` (unary) | Right (unary) | `number -> number` |

Use parentheses `( ... )` to override precedence.

### Important Operator Rules

- **No division (`/`)**: the `/` operator is intentionally unsupported and rejected by the lexer. Multiply by a decimal instead (for example, `dist * 0.5` instead of `dist / 2`).
- **No chained comparisons**: `a < b < c`, `a == b == c`, or `x in a in b` are syntax errors. Write `a < b and b < c`.
- **No `string + number`**: `+` concatenates two strings or adds two numbers, never a mix.
- **Equality semantics (`==`, `!=`)**:
  - `boolean`, `string`: exact value comparison.
  - `number`: floating-point comparison with small tolerance (`1e-6`).
  - `position`: X and Z comparison with small tolerance (Y is ignored).
  - `player`: exact match on side (`teammate`/`opponent`) and squad number.
  - `player_list`: exact element-by-element match (same length, order, and elements).
  - `area`: grid regions compare by normalized `from`/`to` corners; named zones compare by metric bounds. A grid region and a named zone are **always unequal (`false`)**, even if their coordinates coincide.

---

## 6. Calling Built-in Functions & Reading Globals

### Named Arguments Are Mandatory

Every built-in function call **must** pass all arguments by name using `param = expr`:

```fs
# Valid:
let d = distance(from = my_position, to = ball_position)
let close = is_among_closest_to_ball(count = 3)
let ahead_point = position_ahead(pos = ball_position, dist = 8)

# INVALID (syntax error — positional arguments are forbidden):
# let d = distance(my_position, ball_position)
```

- Argument order does not matter (`distance(to = ball_position, from = my_position)` is valid).
- Missing, duplicated, or unknown parameter names are compile errors.

### Built-in Globals Take No Parentheses

Zero-argument state queries are **globals**, not functions:

```fs
# Valid:
if is_ball_behind and my_position in own_half then
    decision: run_to_defence_position
end if

# INVALID (compile error — do not add parentheses to globals):
# if is_ball_behind() then ...
```

---

## 7. Control Flow

### `if` / `else if` / `else`

```fs
if my_position in opponent_penalty_area then
    decision: kick_to_opponent_goal because "in box"
else if distance(from = my_position, to = ball_position) < 10 then
    decision: chase_ball because "close press"
else
    decision: run_to_defence_position
end if
```

Every condition must have type `boolean`. `else if` and `else` are optional; the statement always ends with `end if`.

### `for` Loops over Players

```fs
for p in teammates[9, 10, 11]
where is_free(player = p) and is_ahead(player = p)
order by distance_to_opponent_goal asc
do
    decision: pass_to p because "forward pass"
end for
```

- Source expression after `in` must have type `player_list`.
- Loop variable `p` has type `player` and is read-only inside `where` and `do`.
- `where <boolean_expr>` and `order by <key> [asc | desc]` are both **optional**, may appear in **either order**, and each may appear at most once.
- When `order by` omits the direction, `asc` is the default.
- Supported `order by` keys: `distance_to_me`, `distance_to_ball`, `distance_to_opponent_goal`, `distance_to_own_goal`.
- **Evaluation order**:
  1. Evaluate the source `player_list`.
  2. Filter with `where` (if present), preserving original order.
  3. Stable-sort by `order by` (if present) — ties preserve the previous order.
  4. Execute the `do ... end for` body for each remaining player.
- If the resulting list is empty, the body runs zero times.
- Nested `for` loops are supported (use distinct loop variable names such as `p` and `q`).

---

## 8. Decisions (`decision:`)

```fs
decision: <action>
decision: <action> because <string_expr>
decision: <action> <arg_expr>
decision: <action> <arg_expr> because <string_expr>
```

Examples:

```fs
decision: chase_ball
decision: kick_to_opponent_goal because "clear shot"
decision: pass_to p because "free midfielder"
decision: run_to position_ahead(pos = ball_position, dist = 6) because "overlap"
decision: kick_to region L36:O39 because "cross to box"
```

- **Immediate exit**: executing `decision:` immediately returns that decision from the entire reaction handler, exiting all enclosing `if`, `for`, and `use` calls. Code after `decision:` in the same path does not run (and triggers an unreachable-code warning).
- **`because` reason**: optional `string` expression attached to the decision for match logs and debugging.
- **Fallback**: if a handler finishes without executing any `decision:`, the simulator falls back to `stop` with reason `"no decision"`. Always ensure every execution path reaches a `decision:` intentionally.

---

## 9. Team Preamble: Constants, `block`, and `use`

### Preamble Rules (`preamble.fs`)

`preamble.fs` may contain **only**:

1. **Top-level literal constants**: `let <name> = <literal>`
   - Allowed right-hand sides: numeric literal (including unary `-`, e.g. `-5`), string literal, `true`/`false`, `region ...`, `teammate N` / `opponent N`, `teammates[...]` / `opponents[...]`.
   - **Not allowed** in top-level preamble constants: function calls, built-in globals (`my_position`, `left_half`), other identifiers, or binary operators (`1 + 2`).
   - Preamble constants are read-only and visible inside all preamble blocks and all 77 player handlers.
2. **Reusable blocks**: `block <name> ... end block`
   - Contains any statements (`let`, `set`, `if`, `for`, `use`, `decision:`).
   - Blocks and constants can reference each other regardless of declaration order (forward references are allowed).

Top-level `set`, `if`, `for`, `use`, and `decision:` statements are **forbidden** in `preamble.fs`.

### Calling Blocks with `use`

```fs
# In preamble.fs:
block try_forward_pass
    for p in teammates[9, 10, 11]
    where is_free(player = p) and is_ahead(player = p)
    order by distance_to_me asc
    do
        decision: pass_to p because "pass forward"
    end for
end block

block midfielder_with_ball
    use try_forward_pass
    if my_position in opponent_penalty_area then
        decision: kick_to_opponent_goal
    end if
    decision: run_to opponent_penalty_area
end block
```

```fs
# In players/08/i_have_ball.fs:
use midfielder_with_ball
```

- **Fall-through composition**: if `try_forward_pass` executes `decision: pass_to p`, the entire handler returns immediately. If no free forward is ahead, `try_forward_pass` ends without a decision and execution continues at the `if` statement in `midfielder_with_ball`.
- **Isolated locals**: `use` does not pass local variables into the called block.
- **No cycles**: direct or indirect recursion via `use` (e.g., `block A` uses `B` and `block B` uses `A`) is a compile error.

---

## 10. Compiler Warnings & Common Pitfalls

The compiler reports non-blocking warnings for:
- **Unused `let` variable** (even if assigned via `set`, if never read) or **unused `for` loop variable**.
- **Unreachable code** after `decision:` or after an exhaustive `if ... else ... end if` where every branch ends with `decision:`.
- **Self in `teammates[...]`**: a player's own squad number appearing in an explicit `teammates[...]` list used by that player (it is excluded at runtime anyway; prefer defining role lists cleanly or checking player numbers).
- **Unused preamble `block` or `let` constant** across all 77 handlers.

### Quick Checklist Before Finishing

1. Did you use **named arguments** on every function call (`distance(from = ..., to = ...)`)?
2. Did you omit parentheses on **globals** (`my_position`, `ball_position`, `is_corner`, `opponent_penalty_area`)?
3. Did you avoid `/` (division) and chained comparisons (`a < b < c`)?
4. Are all `preamble.fs` top-level items strictly `block ... end block` or pure literal `let` constants?
5. Are all player `.fs` files bare statements (no `block` declarations)?
6. Are all `region` bounds within `A1`–`Z40` with `from <= to`, and all player numbers in `1..11`?
7. Does every `pass_*_to` target a **teammate** (never an `opponent`)?
8. Does every handler reach a `decision:` on all paths?

