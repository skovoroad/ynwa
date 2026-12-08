# Proposal

## Why

The current directional predicates in `stdlib.lua` and `ynwa-scripts/stdlib.toml` have two usability issues for FootballScript authors:

1. **Inconsistent argument types:** `is_ahead`, `is_behind`, `is_left`, and `is_right` accept only `player`, whereas ball direction is exposed via separate zero-argument globals (`is_ball_ahead`, `is_ball_behind`) with different tolerance semantics (`0.0` m vs `0.5` m) and no left/right counterparts.
2. **Ambiguous perspective:** Reading `is_behind(target)` does not make it immediately obvious whether the **caller** is behind the target or the **target** is behind the caller.

Additionally, renaming `ball_position` to `ball` (and reviewing related naming) could make directional and spatial expressions read more naturally in FootballScript.

This proposal captures these issues at a high level for future design discussion before implementation.

## What Changes

- Revisit directional predicates (`is_ahead`, `is_behind`, `is_left`, `is_right`, `is_ball_ahead`, `is_ball_behind`) and position naming (`ball_position` vs `ball`) across `stdlib.lua`, `ynwa-scripts/stdlib.toml`, and FootballScript docs.
- Open design questions to resolve before writing specs/design:
  - Unifying directional predicates to accept `player | position` (allowing uniform checks for both players and the ball, and deciding whether `is_ball_ahead` / `is_ball_behind` should be retired).
  - Resolving the tolerance mismatch (`0.5` m for player predicates vs `0.0` m for ball predicates).
  - Making the subject/reference perspective unambiguous in predicate and parameter naming (e.g., who is ahead/behind whom).
  - Whether to rename `ball_position` to `ball` (and whether `my_position` should stay as-is or also be revisited).

## Capabilities

### New Capabilities

### Modified Capabilities
- `scripting-and-protocols`:
  - Modify `Engine Preamble Layer Boundaries (Layers 1 and 2)` — update `Directional predicates in team orientation` and `Ball directional predicates without tolerance` scenarios once the unified API and tolerance policy are decided.
- `football-script`:
  - Modify `Declarative Standard-Library Symbol Registry (stdlib.toml)` — update `Builtin registry loads and covers the agreed stdlib catalog` to reflect the revised directional predicate signatures and any global renames.

## Impact

- `ynwa-scripts/preambles/stdlib.lua` and `ynwa-scripts/stdlib.toml`
- `ynwa-script-tests` and `ynwa-fs-compiler` tests
- `teams/` Lua scripts
- `context/football-script/dsl-spec.md` and `openspec/specs/{scripting-and-protocols,football-script}/spec.md`

