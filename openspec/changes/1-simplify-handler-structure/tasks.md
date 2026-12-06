## 1. Repository contract (`ynwa-repository`)

- [ ] 1.1 Red: add unit test in `ynwa-repository` asserting `FsTeamRepository::load_team` returns `Err` when a player directory lacks `script.lua`, and confirm it fails.
- [ ] 1.2 Green: update `FsTeamRepository` to require `players/<NN>/script.lua` (removing the optional `None` fallback) and verify `cargo test -p ynwa-repository` passes.

## 2. Direct 7-handler dispatch in `stdlib.lua`

- [ ] 2.1 Red: add tests in `ynwa-script-tests` for direct 7-handler dispatch, missing handler error across all 7 states (including set-piece states without built-in defaults), and `nil`-return fallback to `stop("no decision")`; confirm they fail.
- [ ] 2.2 Green: refactor `make_decision()` in `ynwa-scripts/preambles/stdlib.lua` to dispatch directly to the 7 global handler functions with error on missing handler and `stop("no decision")` on `nil` return.
- [ ] 2.3 Update remaining `ynwa-script-tests` harnesses/tests from `team_play`/`player_play` to direct global handlers and confirm `cargo test -p ynwa-script-tests` passes.

## 3. Migrate teams to 2-level handler structure

- [ ] 3.1 Migrate `teams/arsenal` (`preamble.lua` + 11 `players/*/script.lua`).
- [ ] 3.2 Migrate `teams/bournemouth` (`preamble.lua` + 11 `players/*/script.lua`).
- [ ] 3.3 Migrate `teams/coventry` (`preamble.lua` + 11 `players/*/script.lua`, moving shared goalkeeper helper into `preamble.lua` and removing player-level preamble code).
- [ ] 3.4 Migrate `teams/derby` (`preamble.lua` + 11 `players/*/script.lua`).

## 4. Verification

- [ ] 4.1 Update any `ynwa-integration-testing` fixtures using `team_play`/`player_play` and run full `cargo test`, `cargo clippy --all-targets`, and `cargo fmt --check`.

