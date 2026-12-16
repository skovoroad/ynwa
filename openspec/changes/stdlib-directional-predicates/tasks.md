# Tasks

## 1. Unified directional predicates in `stdlib.lua`

- [ ] 1.1 (Red) Update `test_directional_predicates` in `ynwa-script-tests/tests/stdlib_functions.rs` to assert two-argument `is_ahead(pos, of)`, `is_behind(pos, of)`, `is_left(pos, of)`, and `is_right(pos, of)` across `player`/`position` combinations with zero tolerance (`0.1` m and `0.5` m offsets return `true`, equal coordinates and self-comparison return `false`), unknown player errors in either `pos` or `of`, and `is_ball_ahead == nil` / `is_ball_behind == nil`; confirm the test fails.
- [ ] 1.2 (Red) Add a Team B symmetry test for `is_ahead`, `is_behind`, `is_left`, and `is_right` in `ynwa-script-tests/tests/team_orientation.rs`; confirm the test fails.
- [ ] 1.3 (Green) Update `ynwa-scripts/preambles/stdlib.lua`: change `is_ahead`, `is_behind`, `is_left`, and `is_right` to two-argument `(pos, of)` using `to_position` with strict (`0.0` m) comparisons, remove `DIRECTION_TOLERANCE`, and delete `is_ball_ahead` and `is_ball_behind`; confirm the `ynwa-script-tests` directional tests pass.

## 2. Standard-library symbol registry (`stdlib.toml`) and `ball` alias

- [ ] 2.1 (Red) Update `ynwa-fs-compiler/src/registry/registry_tests.rs` to expect `is_{ahead,behind,left,right}` with `[(pos, [Player, Position]), (of, [Player, Position])] -> Boolean`, absence of `is_ball_ahead` and `is_ball_behind`, and presence of both `ball_position` and `ball` mapped to `lua_fn = "ball_position"`; confirm `cargo test -p ynwa-fs-compiler` fails.
- [ ] 2.2 (Red) Add semantic analysis and codegen tests in `ynwa-fs-compiler` verifying `is_ahead(pos = ..., of = ...)` (both argument orders and `player`/`position` combinations), `ball` lowering to `ball_position()`, and `let ball = ...` stdlib-conflict rejection; confirm they fail.
- [ ] 2.3 (Green) Update `ynwa-scripts/stdlib.toml` with the revised `is_{ahead,behind,left,right}` parameter specs, removal of `is_ball_ahead`/`is_ball_behind`, and addition of the `ball` global alias (`type = "position"`, `lua_fn = "ball_position"`); confirm `cargo test -p ynwa-fs-compiler` and `ynwa-script-tests` registry-sync tests pass.

## 3. Team FootballScript migration

- [ ] 3.1 Migrate all call sites of `is_ahead`, `is_behind`, `is_left`, `is_right`, `is_ball_ahead`, and `is_ball_behind` in `teams/bournemouth/preamble.fs`, `teams/coventry/preamble.fs`, `teams/coventry/players/06/team_has_ball.fs`, and `teams/derby/preamble.fs` to the two-argument `(pos = ..., of = ...)` form, and confirm no team script declares a conflicting `ball` identifier.
- [ ] 3.2 Run team compilation and integration tests (`cargo test -p ynwa-script-tests`) to confirm all team scripts compile and execute cleanly.

## 4. Documentation and workspace verification

- [ ] 4.1 Update `context/user-docs/scripting_player.md`, `context/user-docs/footballscript_guide.md`, and `context/football-script/dsl-spec.md` to document two-argument `is_{ahead,behind,left,right}(pos, of)` with zero tolerance, removal of `is_ball_ahead`/`is_ball_behind`, and the `ball` global alias alongside `ball_position`.
- [ ] 4.2 Run full workspace checks (`cargo test`, `cargo clippy --all-targets`, `cargo fmt --check`) and confirm all pass with zero warnings.

