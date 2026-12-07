# Proposal

## Why

The current 4-layer Lua scripting layout (`preamble.lua` with `team_play`, optional `players/<NN>/script.lua` with `player_play`, and implicit `stdlib.lua` fallbacks for set pieces) introduces a 3-level inheritance chain (`player_play -> team_play -> stdlib`) that is hard for non-programmer users to reason about and does not match the target FootballScript / UI data model (`context/football-script/dsl-handler-structure.md`). Simplifying the handler model first establishes the exact Lua target structure for the upcoming stdlib changes and FootballScript compiler without temporary shims.

## What Changes

- **BREAKING**: Simplify `make_decision()` in `ynwa-scripts/preambles/stdlib.lua` to dispatch directly to 7 global reaction handler functions (`i_have_ball`, `ball_is_free`, `team_has_ball`, `opponent_has_ball`, `team_has_set_piece`, `opponent_has_set_piece`, `i_have_set_piece`) without `player_play`, `team_play`, or built-in set-piece fallbacks.
- Raise a Lua error when the handler function for the current state is not defined; return `stop("no decision")` when a handler completes and returns `nil`.
- **BREAKING**: Require `players/<NN>/script.lua` to exist in `FsTeamRepository` (`ynwa-repository`) instead of defaulting missing scripts to an empty string.
- Migrate all remaining teams (`arsenal`, `bournemouth`, `coventry`, `derby`) to the 2-level structure: shared helper functions only in `preamble.lua` (no `team_play` or role tables) and explicit definitions of all 7 handlers in each `players/<NN>/script.lua` (no `player_play` table or player-level preamble code).
- Update `ynwa-script-tests` and `ynwa-integration-testing` to match the direct 7-handler dispatch model.

## Capabilities

### New Capabilities

### Modified Capabilities
- `scripting-and-protocols`:
  - Modify `Engine Preamble Layer Boundaries (Layers 1 and 2)` — update `Layer 2 stdlib.lua utilities, actions, and make_decision() dispatch`, `Setup stage dispatch and built-in set-piece defaults`, and `Restart stage dispatches i_have_set_piece with nearest-teammate pass default` scenarios to remove `player_play`/`team_play`/set-piece fallbacks and add a scenario for `nil` handler return falling back to `stop("no decision")` and missing handler raising an error.
  - Modify `Team and Player Script Authoring Rules (Layers 3 and 4)` — replace `Partial player_play override falling back to team_play` with explicit 7-handler authoring rules (no `team_play`, no `player_play`, no player preamble).
  - Modify `TeamRepository Contract and Filesystem Team Layout` — make `players/<NN>/script.lua` mandatory and add a scenario for missing `script.lua` returning a load error.

## Impact

- `ynwa-scripts/preambles/stdlib.lua`
- `ynwa-repository/src/fs_team_repository.rs` and repository tests
- `teams/{arsenal,bournemouth,coventry,derby}/preamble.lua` and `players/*/script.lua`
- `ynwa-script-tests` and `ynwa-integration-testing`
- `openspec/specs/scripting-and-protocols/spec.md`

