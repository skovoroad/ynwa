## MODIFIED Requirements

### Requirement: Client-Driven Model-Time Simulation Loop

`ynwa-simulator` SHALL assemble a live football `World` via `FootballWorldBuilder` (failing immediately on repository, tactics, or Lua initialization errors) and advance `World::step(timestep)` synchronously in model time without frame pacing while `world.game().state().elapsed_time < duration`, then call `finish_journal()` and exit with code `0`.

#### Scenario: Normal match completion and seeded determinism
- **WHEN** two `ynwa-simulator` runs execute on the same platform with identical teams, `--seed`, `--temperature`, `--timestep`, and `--duration`
- **THEN** both runs step until `elapsed_time >= duration`, finalize their `.jsonl` recordings with identical events and `RecordFooter` statistics, and exit with code `0`

