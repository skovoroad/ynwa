# Tasks

> Documentation-only change. The project's "red → green" task convention targets code with
> tests and does not apply here; each task below states its verification criterion instead.

## 1. Complete the public API catalog

- [x] 1.1 Add `teammate_numbers()` and `opponent_numbers()` to the Queries table in section 3.2, with returns "squad numbers of teammates excluding me" and "squad numbers of opponents" respectively. Verify the wording matches `stdlib.lua` `teammate_numbers`/`opponent_numbers` and the spec's Layer 2 queries list.
- [x] 1.2 Add a new "Iterators" subsection to section 3 documenting `each(numbers)` (yields each number in list order) and `order_by_distance_asc(numbers)` (yields numbers by ascending distance to me, stable on ties). Verify against the spec's "Bounded Loop Iterators in `stdlib.lua`" requirement.
- [x] 1.3 Add `pass_to(number, reason?)` to the Decision-Making Functions table in section 3.4 with the action "lead a teammate and pass to them". Verify the signature matches `stdlib.lua` `pass_to` and the spec's "Lead-targeted `pass_to`" scenario.

## 2. Correct decision-function signatures

- [x] 2.1 Fix `kick_to_position` from `kick_to_position(pos, reason?)` to `kick_to_position(pos, speed, reason?)`, and update its Parameters column to "opaque position, speed (m/s), reason". Verify against `stdlib.lua` `kick_to_position` (second parameter is `speed`, third is `reason`) and the spec's "Kick to an opaque position" scenario.
- [x] 2.2 Add the optional trailing `reason` argument to `chase_ball`, `run_to_region`, `run_to_start_position`, `run_to_attack_position`, `run_to_defence_position`, `run_to_opponent_penalty_area`, `kick_to_opponent_goal`, `default_goalkeeper_cover_position`, and `default_goalkeeper_with_ball` (they currently show no `reason`). Verify each matches its `stdlib.lua` definition and the spec's Layer 2 actions list.

## 3. Correct the ball-owner-number nuance

- [x] 3.1 Update the `ball_owner_number()` row in section 3.2 to state it returns `nil` also during an in-flight pass (while `get_ball_owner_team()` still reports the passing team). Verify against the spec's "Ball owner number" scenario.

## 4. Repair links

- [x] 4.1 Fix the file links in sections 3.1–3.4, 4, and 5 from one `../` to `../../` (e.g. `../../ynwa-scripts/preambles/core.lua`, `../../teams/team_a/preamble.lua`). Verify each link resolves from `context/user-docs/` to an existing file.
- [x] 4.2 Remove the three header cross-references to non-existent `protocols.md`, `project_overview.md`, and `scripting_developer.md`. Verify no dead links remain in the header.

## 5. Final consistency pass

- [x] 5.1 Re-read `context/user-docs/scripting_player.md` against the `scripting-and-protocols` spec and `ynwa-scripts/preambles/{core,stdlib}.lua`, and confirm every listed function name, signature, and description matches. Verify no remaining discrepancies.
