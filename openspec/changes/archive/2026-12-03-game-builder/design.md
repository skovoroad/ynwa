# Design

## Context

`Game` is constructed today by two functions in `ynwa-core/src/game.rs`:

- `Game::new(config, rng)` → `Game::with_stage(config, GameStage::default(), rng)`.
- `Game::with_stage(config, stage, rng)` → builds `player_states` (positions and `DecisionState` derived from `stage`: `Setup(_)` places players off-field, `Play`/`Restart(_)` use the `start` region; `Setup(_)`/`Restart(_)` start `Idle`, `Play` starts `Requested`), `referee_states`, `team_stats`, and the `GameState` (with hardcoded `restart_position: None`, `restart_team: None`), then wraps everything in `Game`. `GameStage::Restart(_)` was added by `set-piece-restart-stage` after this change was authored; it does not affect `build()`'s verbatim move.

`GameState` already carries `restart_position: Option<Point3D>` and `restart_team: Option<Team>`; only `restart_team` is needed at construction time (the football kick-off default). `ynwa-core` is constrained to stay sport-agnostic, so the football-specific "kick-off is taken by Team A" rule cannot move into core. The project already uses builders (`FieldBuilder` in `field/mod.rs`, `FootballWorldBuilder` in `ynwa-football/src/lib.rs`) with required arguments in the constructor and optional overrides via `with_*()`.

## Goals / Non-Goals

**Goals:**
- Give `Game` an honest constructor API: a builder whose `.build()` constructs and whose `.with_*()` methods genuinely override one field.
- Let callers set the initial `restart_team` at construction, so `FootballWorldBuilder::create_game` becomes a single expression without post-construction mutation.
- Keep `ynwa-core` sport-agnostic (the kick-off default stays in `ynwa-football`).

**Non-Goals:**
- Expose `restart_position` on the builder (never set at construction today; add later only if needed).
- Change any observable simulation behavior — this is a pure internal refactor.

## Decisions

1. **Introduce `GameBuilder` in `ynwa-core/src/game.rs` and delete `Game::new` / `Game::with_stage`.**
   - `GameBuilder` is a plain struct: `config: GameConfig`, `rng: Box<dyn RngManager>`, `stage: GameStage`, `restart_team: Option<Team>`.
   - `build(self) -> Game` moves the current `with_stage` body verbatim, replacing the hardcoded `restart_team: None` with `self.restart_team`.
   - *Why:* `.with_stage()` then genuinely means "override the stage", and `.build()` constructs — fixing the misleading name. A builder is the minimal way to set `restart_team` without post-construction mutation.
   - *Alternative considered:* rename `with_stage` to `new_with_stage` and keep the post-construction `restart_team` mutation in football. Rejected: it leaves the "construct then mutate" smell and does not solve the stated problem.

2. **Required inputs go in `GameBuilder::new(config, rng)`; optional overrides go in `with_*()`.**
   - `.with_stage(stage)` defaults to `GameStage::default()` (`Setup("kick off")`).
   - `.with_restart_team(team)` defaults to `None`.
   - *Why:* `config` and `rng` have no sensible defaults; requiring them in `new` keeps `build()` infallible. This matches `FootballWorldBuilder` / `FieldBuilder`.
   - *Alternative considered:* `GameBuilder::default()` with every field set via `with_*()`. Rejected: `build()` would then need to fail or panic on missing `config`/`rng`.

3. **`build()` returns `Game`, not `Result<Game, _>`.**
   - *Why:* the required inputs are already present, so construction cannot fail. The only panic is the existing `expect("Player must have 'start' region")` for `Play`/`Restart`, preserved from `with_stage`.

4. **Expose only `with_stage` and `with_restart_team` (YAGNI).**
   - *Why:* `restart_position` is still hardcoded to `None` at construction; it is applied post-construction (via `apply_state_spec` for scripts/replays and by the `Restart` flow added in `set-piece-restart-stage`). Do not add `with_restart_position` speculatively.

5. **`FootballWorldBuilder::create_game` computes the kick-off `restart_team` locally and passes it to the builder.**
   - The rule stays in `ynwa-football`: `restart_team = Some(Team::A)` iff `stage == Setup("kick off")`, otherwise `None`.
   - `create_game` returns a single expression:
     `Ok(GameBuilder::new(config, rng).with_stage(stage).with_restart_team(restart_team).build())`.
   - *Why:* preserves the sport-agnostic boundary (architecture requirement "Sport, Storage, and UI Isolation of Core Engine") while restoring single-expression construction.

6. **No compatibility shims (rule 11).**
   - `Game::new` and `Game::with_stage` are removed, not re-exported or delegated. Every call site is migrated.

## Risks / Trade-offs

- **Broad mechanical migration (~50 call sites, mostly `ynwa-core` tests).** → Compile errors enumerate the call sites; migration is a find/replace of `Game::new(a, b)` → `GameBuilder::new(a, b).build()` and `Game::with_stage(a, b, c)` → `GameBuilder::new(a, c).with_stage(b).build()`. The existing test suite is the behavior safety net.
- **Subtle behavior drift during migration.** → `build()` is a verbatim move of `with_stage`'s body; the only change is `restart_team` becoming a field (default `None`, identical to today). No system or journal code changes.

## Test strategy

This is a pure refactor (no spec delta), so no scenario changes. The existing suite pins behavior and must pass unchanged:

- `ynwa-core/src/tests/game_tests.rs` — `play_stage_initializes_players_as_requested`, `setup_stage_initializes_players_as_idle`, `test_player_initial_position_from_start_region` cover the `with_stage`-derived player state now produced by `GameBuilder::with_stage(...).build()`.
- `ynwa-football/src/tests/world_builder_tests.rs` — `build_sets_restart_team_for_initial_kick_off` covers the kick-off `restart_team = Some(Team::A)` now set via `.with_restart_team(...)`.
- `ynwa-core/src/tests/serde_tests.rs` — `game_state_round_trip_preserves_all_fields` covers `GameConfig`/`GameState` serialization and equality (architecture requirement "Immutable GameConfig vs Mutable GameState Separation").
- Add one new `game_builder` unit test for the builder defaults/overrides: `.build()` yields `Setup("kick off")` + `restart_team: None`; `.with_stage(Play)` yields `Requested` decisions; `.with_restart_team(Some(Team::A))` sets `state.restart_team`.
