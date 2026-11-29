# Proposal

## Why

The user-facing scripting reference `context/user-docs/scripting_player.md` has drifted from the authoritative `scripting-and-protocols` spec and the actual `core.lua`/`stdlib.lua` preambles. It mis-documents the public API (wrong `kick_to_position` signature, missing `pass_to`, iterators, and number-list queries), omits the optional trailing `reason` argument on most decision actions, and contains broken cross-reference and file links. A team configurer following the doc would write incorrect scripts.

## What Changes

- Fix the `kick_to_position` signature from `kick_to_position(pos, reason?)` to `kick_to_position(pos, speed, reason?)` (the second parameter is the reference kick speed in m/s, not `reason`).
- Add the missing public `stdlib.lua` functions to section 3: `pass_to(number, reason?)`, `teammate_numbers()`, `opponent_numbers()`, `each(numbers)`, and `order_by_distance_asc(numbers)`.
- Add the optional trailing `reason` argument to the decision functions that accept it: `chase_ball`, `run_to_region`, `run_to_start_position`, `run_to_attack_position`, `run_to_defence_position`, `run_to_opponent_penalty_area`, `kick_to_opponent_goal`, `default_goalkeeper_cover_position`, and `default_goalkeeper_with_ball`.
- Clarify the `ball_owner_number()` edge case: it returns `nil` during an in-flight pass, while `get_ball_owner_team()` still reports the passing team.
- Fix relative file links that are off by one directory level (`../ynwa-scripts/...` → `../../ynwa-scripts/...`, `../teams/...` → `../../teams/...`).
- Repair the header cross-references to non-existent `protocols.md`, `project_overview.md`, and `scripting_developer.md`.
- Align section 3's user-facing API wording with the spec's Layer 1/2 boundary (Layer 1 exposes four functions; Layer 2 exposes queries, predicates, actions, and iterators).

No breaking changes: this is a documentation-only edit.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

None. This is a pure documentation change (`skip_specs: true`); no spec-level behavior changes and no spec scenarios are added or modified.

## Impact

- Affected file: `context/user-docs/scripting_player.md` only.
- No code, API, spec, or test changes.
