# Proposal

## Why

`Game::with_stage(config, stage, rng)` is misleadingly named: it is the full constructor (it builds `player_states`, `ball_state`, `referee_states`, `team_stats`, and the `Game` shell), not a builder modifier for one field. Its hardcoded `restart_team = None` also forces `FootballWorldBuilder::create_game` to mutate `game.state.restart_team` after construction for the initial kick-off, breaking the single-expression construction style that the surrounding builder-based code uses.

## What Changes

- Introduce `GameBuilder` in `ynwa-core/src/game.rs`, mirroring the existing `FootballWorldBuilder` / `FieldBuilder` convention:
  - `GameBuilder::new(config, rng)` takes the two required inputs.
  - `.with_stage(stage)` overrides the default `GameStage::Setup("kick off")`.
  - `.with_restart_team(team)` sets the initial `restart_team` (default `None`).
  - `.build()` produces the fully-formed `Game`.
- Remove `Game::new` and `Game::with_stage` (**BREAKING** internal API change), migrating every call site to the builder.
- Update `FootballWorldBuilder::create_game` to construct the game in a single expression and set `restart_team = Some(Team::A)` for `Setup("kick off")` via `.with_restart_team(...)`.

## Capabilities

### New Capabilities
<!-- None -->

### Modified Capabilities
<!-- None: pure internal refactor, no spec-level behavior change (`skip_specs: true`). -->

## Impact

- `ynwa-core/src/game.rs`: add `GameBuilder`, remove `Game::new` / `Game::with_stage`.
- Every `Game::new(...)` / `Game::with_stage(...)` call site:
  - `ynwa-core/src/tests/*.rs`, `ynwa-core/src/systems/integration_tests.rs`, and inline tests in `ynwa-core/src/systems/decision/scripted_decision_maker.rs`
  - `ynwa-football/src/lib.rs` (`create_game`), `ynwa-football/src/replay.rs`, `ynwa-football/src/test_utils.rs`
  - `ynwa-script-tests/src/lib.rs`, `ynwa-script-tests/tests/team_orientation.rs`
  - `ynwa-integration-testing` (tests)
  - `ynwa-simulator` (if it constructs `Game`)
- `ynwa-football/src/lib.rs`: `create_game` becomes a single-expression builder call.
