# Tasks

## 1. Migrate `tools/` to SQLite CLI (`tournament.py`, `run_tournament.sh`, `record_game.sh`)

- [ ] 1.1 Update `tools/tournament.py` to replace `--teams` and filesystem folder validation with optional `--db <path>` and pre-flight team resolution against `ynwa-simulator --list-teams`, forwarding `--db` (when provided) to `ynwa-simulator`
- [ ] 1.2 Update `tools/run_tournament.sh` (drop `--teams teams`, update comments) and `tools/record_game.sh` (update comments/usage for SQLite and required `--team-a`/`--team-b`)
- [ ] 1.3 Verify `tools/tournament.py` rejects unknown/ambiguous team queries and runs a short real tournament (`--rounds 1 --duration 5 --db <tmp.db> arsenal derby`) producing valid `results.txt` and `standings.txt`

## 2. Remove Legacy `teams/`-Coupled Tests and Delete `teams/`

- [ ] 2.1 Remove the concrete `teams/arsenal` and `teams/bournemouth` tests in `ynwa-repository/src/player_tests.rs` (keeping `tempfile`-based `LuaFixtureTeamRepository` tests, including `nonexistent_team_returns_error` against an empty `tempfile::tempdir()`); verify `cargo test -p ynwa-repository` passes
- [ ] 2.2 Delete the legacy `teams/` directory and confirm no crate, test, or tool in the workspace references `teams/`

## 3. Final Verification

- [ ] 3.1 Run workspace quality checks (`cargo test`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check`) and confirm zero errors or warnings

