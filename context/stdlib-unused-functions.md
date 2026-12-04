# Standard Library: Functions Unused by Teams and Template

Report of public `stdlib.lua` functions that are not referenced in any team in
`teams/` nor in the team template `context/user-docs/template/`.

## Scope and method

- Public API is `ynwa-scripts/preambles/stdlib.lua` (the functions documented in
  `context/user-docs/scripting_player.md`, section 3).
- Checked every public function name (whole-word match) across all `.lua` files
  in `teams/*` and `context/user-docs/template/*`: team preambles and player
  scripts. Both direct calls (`foo(...)`) and function references passed as
  table values (`team_play = { i_have_ball = foo }`) were counted.
- A function is "unused" when it has zero references in those files, regardless
  of internal use inside `stdlib.lua` itself or coverage by script tests.

## Unused functions

27 public functions are not used by any team or the template. 26 of them were
added recently (2026-11-22 and later); 1 is older.

### 1. Corner-kick / set-piece helpers — 7 functions

Introduced in `ec3f70a` ("stdlib-corner-kick-helpers", 2026-12-03).

| Function | Purpose |
|---|---|
| `is_corner()` | set piece being played is a corner kick |
| `is_throw_in()` | set piece being played is a throw-in |
| `is_goal_kick()` | set piece being played is a goal kick |
| `is_kick_off()` | set piece being played is a kick-off |
| `is_in_left_half(pos)` | `pos.x` is on the left side of the midline |
| `is_in_right_half(pos)` | `pos.x` is on the right side of the midline |
| `kick_to_region(from, to, reason?)` | kick to the center of a grid region |

### 2. Position helpers — 4 functions

Introduced in `e837bdd` ("stdlib-position-helpers", 2026-11-30).

| Function | Purpose |
|---|---|
| `position_ahead(pos, d)` | shift `pos` `d` m toward the opponent goal line |
| `position_behind(pos, d)` | shift `pos` `d` m toward the own goal line |
| `position_left(pos, d)` | shift `pos` `d` m toward the left touchline |
| `position_right(pos, d)` | shift `pos` `d` m toward the right touchline |

### 3. Opponent-side queries and predicates — 11 functions

Introduced in `e4c72ea` ("update-lua-stdlib", 2026-11-22) except where noted.

| Function | Purpose |
|---|---|
| `opponent_position(n)` | opponent position by squad number |
| `opponent_numbers()` | squad numbers of all opponents (introduced in `4d1f18f`, 2026-11-28) |
| `is_opponent_free(n)` | no teammate within 5 m of the opponent |
| `is_teammate_behind(n)` | teammate closer to own goal along Z |
| `is_teammate_left(n)` | teammate to the left along X |
| `is_teammate_right(n)` | teammate to the right along X |
| `is_opponent_ahead(n)` | opponent closer to opponent goal along Z |
| `is_opponent_behind(n)` | opponent closer to own goal along Z |
| `is_opponent_left(n)` | opponent to the left along X |
| `is_opponent_right(n)` | opponent to the right along X |
| `kick_to_position(pos, speed, reason?)` | kick to an opaque position |

### 4. Directional lead-pass helpers — 4 functions

Introduced in `70356b3` ("directional-lead-pass applied", 2026-12-03).

| Function | Purpose |
|---|---|
| `pass_ahead_to(number, reason?)` | pass one average player speed ahead of the teammate's position |
| `pass_behind_to(number, reason?)` | pass one average player speed behind the teammate's position |
| `pass_left_to(number, reason?)` | pass one average player speed to the teammate's left |
| `pass_right_to(number, reason?)` | pass one average player speed to the teammate's right |

### 5. Older, also unused — 1 function

| Function | Purpose | Introduced |
|---|---|---|
| `run_to_start_position(reason?)` | run to the center of the `start` region | `8741bf1` (2026-02-23) |

## Notes

- `make_decision()` is the engine entry point: it is invoked by the Rust
  decision engine (`ynwa-decisions`, `ynwa-core`), not by team code. It is not
  listed as unused.
- `kick_to_position()` is not called directly by teams, but it is a building
  block used inside `stdlib.lua` itself by `kick_to_region`, `pass_to`, and
  `kick_to_opponent_goal`.
- `pass_ahead_to()` is used inside `stdlib.lua` itself by
  `default_goalkeeper_with_ball` and `default_set_piece_kick`;
  `pass_behind_to`, `pass_left_to`, and `pass_right_to` are not called
  anywhere, only defined.
- All 27 functions are covered by tests in
  `ynwa-script-tests/tests/stdlib_functions.rs`. They are unused by teams and
  the template, not untested.
