# Design

## Context

See `proposal.md` and `context/football-script/dsl-handler-structure.md` for motivation. Currently `stdlib.lua`'s `make_decision()` resolves handlers through `player_play[state] -> team_play[state] -> built-in set-piece default -> error`, and `FsTeamRepository` treats `players/<NN>/script.lua` as optional (`None` -> empty script inheriting `team_play`).

## Goals / Non-Goals

**Goals:**
- Replace the 3-level dispatch chain in `stdlib.lua` with direct global handler lookup for the 7 standardized states.
- Return `stop("no decision")` when a handler completes with `nil`, while raising a Lua `error(...)` if a handler is missing.
- Make `players/<NN>/script.lua` mandatory in `FsTeamRepository`.
- Migrate all 4 teams (`arsenal`, `bournemouth`, `coventry`, `derby`) and test suites to the flat 2-level structure.

**Non-Goals:**
- Changing any `stdlib.lua` query, predicate, or action signatures (handled in changes 2–5).
- Adding compile-time validation of the 7 handlers in Rust (runtime dispatch errors in Lua are sufficient for this stage; team-level validation belongs to the FootballScript compiler).

## Decisions

### 1. Direct global dispatch in `make_decision()`
Because `DecisionEngine` runs each player's `script.lua` in an isolated VM and globals live in the VM's environment, `make_decision()` can map the classified `state` string directly to a local dispatch table of the 7 global function references (or check `_ENV` / explicit `if/elseif` mapping to `i_have_ball`, `ball_is_free`, `team_has_ball`, `opponent_has_ball`, `team_has_set_piece`, `opponent_has_set_piece`, `i_have_set_piece` — note `_G` is nilled out in the sandbox!).

Using an explicit dispatch table inside `make_decision()` (constructed per call so freshly loaded `script.lua` bindings are picked up):
```lua
local handlers = {
    i_have_ball = i_have_ball,
    ball_is_free = ball_is_free,
    team_has_ball = team_has_ball,
    opponent_has_ball = opponent_has_ball,
    team_has_set_piece = team_has_set_piece,
    opponent_has_set_piece = opponent_has_set_piece,
    i_have_set_piece = i_have_set_piece,
}
local handler = handlers[state]
if type(handler) ~= "function" then
    error("make_decision: missing handler '" .. state .. "'")
end
local decision = handler()
if decision == nil then
    return stop("no decision")
end
return decision
```
Why not `_G[state]`: `_G` is explicitly nilled out by the sandbox (`scripting-and-protocols` spec). An explicit table avoids touching `_G` and documents the exact 7 handler names.

### 2. Mandatory `script.lua` in `FsTeamRepository`
Without `team_play`, an empty player script can never succeed at runtime. Changing `FsTeamRepository` to return `Err` when `players/<NN>/script.lua` is missing catches broken team definitions at load time.

### 3. Migrating `teams/`
- `arsenal`, `bournemouth`, `derby`: remove `team_play` and `goalkeeper_play` from `preamble.lua`; export shared helper functions (`press_or_attack`, `press_or_defend`, `take_or_hold_attack`, etc.) as globals in `preamble.lua`; assign all 7 handlers in every `players/<NN>/script.lua`. In `derby`, `players/{09,10,11}/script.lua` keep a thin wrapper `function i_have_ball() return forward_with_ball(9) end` until change 4 introduces `teammates(...)`.
- `coventry`: move shared goalkeeper helper from `players/01/script.lua` into `preamble.lua`, inline single-handler logic of `players/{02,03,06}/script.lua` directly into `function <handler_name>() ... end`, and assign all 7 handlers explicitly.

## Risks / Trade-offs

- **Existing test harnesses in `ynwa-script-tests` and `ynwa-integration-testing`**: tests that previously defined `team_play = { ... }` or `player_play = { ... }` must be updated to define the global handler(s) needed by the scenario. Using a shared test helper for default stub handlers keeps test code concise.

## Test strategy

- **Missing handler error** (`ynwa-script-tests`): parameterized test over all 7 states (`i_have_ball`, `ball_is_free`, `team_has_ball`, `opponent_has_ball`, `team_has_set_piece`, `opponent_has_set_piece`, `i_have_set_piece`) with the handler omitted -> asserts `DecisionEngineError` (traces to *Missing handler raises an error*, *Setup stage direct dispatch*, *Restart stage direct dispatch to `i_have_set_piece`*).
- **Nil return fallback** (`ynwa-script-tests`): handler function returns nothing (`nil`) -> asserts `Decision::Stop` with reason `"no decision"` (traces to *Handler returning `nil` falls back to `stop("no decision")`*).
- **Direct 7-handler dispatch** (`ynwa-script-tests`): test every state dispatches directly to its global handler without `team_play` / `player_play` (traces to *Layer 2 `stdlib.lua` utilities, actions, and `make_decision()` dispatch*).
- **Repository missing `script.lua`** (`ynwa-repository`): unit test loading a team fixture where one player lacks `script.lua` -> asserts `Err` (traces to *Missing player `script.lua` fails team loading*).
- **Real team smoke/integration** (`ynwa-integration-testing` + `ynwa-repository`): verify all 4 teams (`arsenal`, `bournemouth`, `coventry`, `derby`) load cleanly and execute full simulation scenarios without missing-handler errors (traces to *Explicit 7-handler player script referencing team preamble helpers*).

