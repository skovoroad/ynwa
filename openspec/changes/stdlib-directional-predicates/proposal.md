# Proposal

## Why

The current directional predicates in `stdlib.lua` and `ynwa-scripts/stdlib.toml` have two usability issues for FootballScript authors:

1. **Inconsistent argument types and tolerance:** `is_ahead`, `is_behind`, `is_left`, and `is_right` accept only `player` with a `0.5` m tolerance, whereas ball direction is exposed via separate zero-argument globals (`is_ball_ahead`, `is_ball_behind`) with `0.0` m tolerance and no left/right counterparts.
2. **Ambiguous perspective:** Reading `is_behind(player = target)` does not make it immediately obvious whether the **caller** is behind the target or the **target** is behind the caller.

Additionally, providing a concise `ball` alias alongside `ball_position` makes directional and spatial expressions read more naturally in FootballScript (e.g. `is_behind(pos = ball, of = my_position)`).

## What Changes

- **Unify directional predicates to two explicit `player | position` arguments (`pos`, `of`) with strict (`0.0` m) comparisons:**
  - `is_ahead(pos, of)`: `to_position(pos).z > to_position(of).z`
  - `is_behind(pos, of)`: `to_position(pos).z < to_position(of).z`
  - `is_left(pos, of)`: `to_position(pos).x < to_position(of).x`
  - `is_right(pos, of)`: `to_position(pos).x > to_position(of).x`
  - Remove `DIRECTION_TOLERANCE`; self-comparison or equal coordinates strictly return `false`.
- **Retire `is_ball_ahead` and `is_ball_behind`** from `stdlib.lua` and `ynwa-scripts/stdlib.toml`, migrating existing callers to the unified two-argument predicates.
- **Add `ball` global alias** (`type = "position"`, `lua_fn = "ball_position"`) in `ynwa-scripts/stdlib.toml` while keeping `ball_position` intact.
- **Update FootballScript team scripts, tests, and documentation** in `teams/`, `ynwa-fs-compiler`, `ynwa-script-tests`, `context/user-docs/`, and `context/football-script/`.

## Capabilities

### New Capabilities

### Modified Capabilities
- `scripting-and-protocols`:
  - Modify `Engine Preamble Layer Boundaries (Layers 1 and 2)`:
    - Update `Layer 2 stdlib.lua utilities, actions, and make_decision() dispatch` (signatures `is_ahead(pos, of)`, `is_behind(pos, of)`, `is_left(pos, of)`, `is_right(pos, of)`; retire `is_ball_ahead` and `is_ball_behind`).
    - Update `Overloaded player | position queries and is_in_area` to include directional predicates.
    - Update `Directional predicates in team orientation` to specify two-argument strict (`0.0` m) comparison in Team Orientation and self-comparison returning `false`.
    - Update `Ball directional predicates without tolerance` to verify that retired `is_ball_ahead` and `is_ball_behind` do not exist and evaluate to `nil`.
- `football-script`:
  - Modify `Declarative Standard-Library Symbol Registry (stdlib.toml)`:
    - Update `Builtin registry loads and covers the agreed stdlib catalog` to reflect two-argument `is_ahead`/`is_behind`/`is_left`/`is_right` with `pos: player | position` and `of: player | position`, removal of `is_ball_ahead`/`is_ball_behind`, and addition of the `ball` global alias (`lua_fn = "ball_position"`).

## Impact

- `ynwa-scripts/preambles/stdlib.lua` and `ynwa-scripts/stdlib.toml`
- `ynwa-script-tests` (`stdlib_functions.rs`, `team_orientation.rs`) and `ynwa-fs-compiler` (`registry_tests.rs`, `sema_tests.rs`, `codegen_tests.rs` as applicable)
- `teams/` FootballScript scripts (`teams/bournemouth/preamble.fs`, `teams/coventry/preamble.fs`, `teams/coventry/players/06/team_has_ball.fs`, `teams/derby/preamble.fs`)
- `context/user-docs/scripting_player.md`, `context/user-docs/footballscript_guide.md`, and `context/football-script/dsl-spec.md`
- `openspec/specs/{scripting-and-protocols,football-script}/spec.md`
