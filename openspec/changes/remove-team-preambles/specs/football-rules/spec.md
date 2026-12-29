## REMOVED Requirements

### Requirement: FootballWorldBuilder vs `create_football_world` Error Policy
**Reason**: Team preambles and `.with_placeholder_fallback()` are removed, and `create_football_world` no longer exists.
**Migration**: Replaced by `FootballWorldBuilder Strict Error Policy`.

## ADDED Requirements

### Requirement: FootballWorldBuilder Strict Error Policy

`FootballWorldBuilder::new(repo, preambles_path)` SHALL load `team_a_id` then `team_b_id` (defaulting to `"team_a"` and `"team_b"`), store team IDs and `display_name`s in `GameConfig`, flip `Team::B` regions, load `core.lua` and `stdlib.lua`, default to `PLAYER_RNG_TEMPERATURE = 0.7` (unseeded) and `Setup("kick off")` with `restart_team = Some(Team::A)`, and wire the 6-system live pipeline. `build()` MUST return `Err` on any repository, tactics, preamble-file, or `ScriptedDecisionMaker` failure.

#### Scenario: Missing system preamble fails build
- **WHEN** `FootballWorldBuilder::new(repo, preambles).build()` is called with a `preambles_path` missing `core.lua` or `stdlib.lua`
- **THEN** `build()` returns `Err` describing the missing preamble file

#### Scenario: Custom team identifiers and display name loading
- **WHEN** `FootballWorldBuilder::new(repo, preambles).with_teams("pressing", "counter").build()` is called
- **THEN** `repo.load_team("pressing")` is loaded as `Team::A` and `repo.load_team("counter")` as `Team::B`, `GameConfig` stores both their IDs (`"pressing"`, `"counter"`) and their loaded `display_name` values, and validation errors reference the configured team identifiers

#### Scenario: Initial kick-off assigns restart_team to Team A
- **WHEN** `FootballWorldBuilder::new(repo, preambles).build()` builds a default match starting in `Setup("kick off")`
- **THEN** `game.state.restart_team` is `Some(Team::A)` so `Team::A` resolves `"kick off own"` (including its `"on_ball"` taker) and `Team::B` resolves `"kick off opp"`
