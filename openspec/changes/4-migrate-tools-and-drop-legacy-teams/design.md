# Design

## Context

See `proposal.md`. `3-integrate-fs-into-engine` switched `ynwa-simulator` and `ynwa-player` to `--db <path>` + `--list-teams` + required `--team-a`/`--team-b`. This final cleanup change updates the external CLI wrappers (`tools/`), removes `teams/`-coupled unit tests from `ynwa-repository`, and deletes the obsolete `teams/` Lua directory.

## Goals / Non-Goals

**Goals:**
- Replace `--teams <dir>` in `tools/tournament.py` and `tools/run_tournament.sh` with optional `--db <path>` (defaulting to `ynwa-simulator`'s built-in default SQLite path when omitted).
- Validate tournament team queries upfront using `ynwa-simulator --list-teams` (with `--db` when passed) so unknown or duplicate/ambiguous team queries fail fast before running matches.
- Update `tools/record_game.sh` usage comments to match required `--team-a` / `--team-b` flags.
- Remove `teams/arsenal` and `teams/bournemouth`-dependent tests in `ynwa-repository/src/player_tests.rs` (keeping all self-contained `tempfile` tests for `LuaFixtureTeamRepository`).
- Delete the legacy `teams/` directory and verify zero remaining references across the workspace.

**Non-Goals:**
- Changing Rust engine, repository, or compiler logic (completed in changes 1–3).
- Modifying `ynwa-integration-testing/scenarios/*/teams/` (those are self-contained raw-Lua test fixtures loaded by `LuaFixtureTeamRepository`).

## Decisions

### 1. Tournament team validation via `ynwa-simulator --list-teams`
- `tools/tournament.py` replaces `--teams <dir>` with optional `--db <path>` (default `None`).
- During `validate(parser, args)`:
  1. Keep `< 2` teams, simulator binary existence, and numeric range checks.
  2. Invoke `<simulator> [--db <path>] --list-teams` (which also auto-seeds a fresh SQLite DB) and parse `UUID | display_name` lines.
  3. Verify every requested team query matches exactly one listed team using the same matching rules (exact UUID, unique UUID prefix, or case-insensitive exact `display_name`); reject missing or ambiguous queries with an error to `stderr` and non-zero exit before launching any match.
- When invoking `ynwa-simulator` for each match, pass `--db <path>` only if `--db` was specified, and never pass `--teams`.
- `results.txt` and `standings.txt` continue using the team identifiers passed on the CLI (e.g., `arsenal`, `derby`, or UUID prefixes) so reports remain readable and deterministic.

### 2. Shell wrappers (`tools/run_tournament.sh`, `tools/record_game.sh`)
- `tools/run_tournament.sh`: drop `--teams teams` from `ARGS` (optionally forwarding `--db` if configured/passed) and update header comments to refer to SQLite team queries rather than folders under `teams/`.
- `tools/record_game.sh`: update header comments to show required `--team-a <query> --team-b <query>` arguments (e.g., `./tools/record_game.sh --team-a arsenal --team-b derby`).

### 3. Removing `teams/`-coupled tests in `ynwa-repository/src/player_tests.rs`
- Delete the `repo()` helper pointing to `<workspace>/teams/` and the four tests coupled to concrete workspace teams (`loads_both_teams`, `player_fields_are_valid`, `player_numbers_form_contiguous_sequence`, `nonexistent_team_returns_error` — or replace `nonexistent_team_returns_error` with a 3-line `tempfile::tempdir()` check so nonexistent-team coverage is preserved).
- All remaining `tempfile`-based `LuaFixtureTeamRepository` tests stay intact.

## Risks / Trade-offs

- **Duplicating `resolve_team` matching in Python vs delegating:** parsing `UUID | display_name` from `ynwa-simulator --list-teams` is ~15 lines of pure Python and avoids spawning N simulator processes for pre-flight validation, while still guaranteeing the SQLite DB is initialized and checked before a long tournament starts.

## Test strategy

1. **`tools/tournament.py` verification** (traces to `Valid invocation with defaults`, `Rejecting malformed input`, `Two aligned text reports`):
   - Run `python3 tools/tournament.py --help` and verify `--db` is present and `--teams` is absent.
   - Verify malformed input (1 team, unknown team query against a temporary SQLite DB, `rounds < 1`) exits non-zero with an error on `stderr`.
   - Run a short real tournament (`--rounds 1 --duration 5 --db <tmp.db> arsenal derby`) with the release `ynwa-simulator` binary and verify `results.txt` and `standings.txt` are generated cleanly.
2. **`ynwa-repository` tests**: verify `cargo test -p ynwa-repository` passes with `teams/` deleted.
3. **Full workspace check**: verify `cargo test`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo fmt --check` pass after deleting `teams/`.

