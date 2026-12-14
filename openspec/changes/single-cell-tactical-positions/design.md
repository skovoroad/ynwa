# Design

## Context

`tactical.toml` currently stores `[play_positions]` (`attack`, `defence`) and `[set_piece_positions]` (8 mandatory keys) as arbitrary `HashMap<String, String>` entries parsed into `Region` via `Region::from_grid_notation` in `ynwa-football/src/lib.rs`. During conversion into `PlayerDef`, `"kick off opp"` is also duplicated into `regions["start"]` (`REGION_START_POSITION`), which `GameBuilder::with_stage(GameStage::Play)` uses for initial player placement.

This change prepares the data model for exposing tactical positions as `position` globals in FootballScript (in `simplify-stdlib-actions`) and for point-based tactical board UIs. See `proposal.md` for motivation.

## Goals / Non-Goals

**Goals:**
- Enforce single-cell (`GridCell`) notation for every `[play_positions]` and `[set_piece_positions]` entry (other than `"on_ball"` on the 4 `own` set-piece keys).
- Make `basic`, `attack`, and `defence` mandatory in `[play_positions]`.
- Replace `REGION_START_POSITION = "start"` with `REGION_BASIC_POSITION = "basic"` and remove the implicit `"kick off opp"` -> `"start"` alias.
- Keep `Region` intact for FootballScript `region A1:B2` literals and `Decision::Run(Region)`.

**Non-Goals:**
- Changing FootballScript `stdlib.toml` or `stdlib.lua` globals/actions (handled in `simplify-stdlib-actions`).
- Renaming `PlayerDef::regions` or `context.me.regions` wire format (single-cell `Region::new(cell, cell)` preserves existing `context.me.regions` JSON structure without unnecessary churn).

## Decisions

### 1. Single-cell validation at team loading (`GridCell` parsing)
- **Decision:** Add a `GridCell::from_grid_notation(s: &str, dims: GridDimensions) -> Result<GridCell, String>` (or reuse `GridCell::from_notation` + `dims` bounds check) in `ynwa-core::region` that rejects any string containing `:` (including degenerate `"A1:A1"`) as well as malformed or out-of-bounds cell notations. Use it in `ynwa-football`'s team loader (and in `FsTeamStorage` validation if applicable) for all `[play_positions]` and `[set_piece_positions]` values (except `"on_ball"`).
- **Rationale:** Parsing directly as `GridCell` before constructing `Region::new(cell, cell)` guarantees single-cell invariants at the boundary without removing `Region` support for FootballScript `region A1:B2` literals or `DecisionTarget::Region`.
- **Alternative considered:** Changing `PlayerDef::regions` to `HashMap<String, GridCell>`. Rejected to minimize churn across `ynwa-core` movement/orientation/serialization while still enforcing the single-cell invariant at every team-loading boundary.

### 2. Mandatory `[play_positions]` keys (`basic`, `attack`, `defence`)
- **Decision:** Add `PLAY_POSITION_KEYS = &["basic", "attack", "defence"]` and `validate_play_position_keys` in `ynwa-football/src/lib.rs` (mirroring `SET_PIECE_KEYS` and `validate_set_piece_keys`).
- **Rationale:** Guarantees that every loaded football team has all three play positions before a match starts, so `GameBuilder::with_stage(GameStage::Play)` and future `basic_position` / `attack_position` / `defence_position` stdlib globals can rely on their presence.

### 3. Replacing `"start"` with `"basic"` in `ynwa-core`
- **Decision:** Rename `REGION_START_POSITION` (`"start"`) to `REGION_BASIC_POSITION` (`"basic"`) in `ynwa-core/src/game.rs`, remove the `"kick off opp"` -> `"start"` alias in `ynwa-football/src/lib.rs`, and update `GameBuilder::with_stage(GameStage::Play)` to spawn players at `regions["basic"].center()`.
- **Rationale:** Follows project rule 11 (no backward-compatibility shims). `"kick off opp"` is a defensive set-piece position and does not represent a player's neutral open-play position.

### 4. Goalkeeper `"M1:N1"` / `"M5:N5"` migration
- **Decision:** Replace `"M1:N1"` with `"M1"` and `"M5:N5"` with `"M5"` in the goalkeeper template `context/user-docs/template/players/01/tactical.toml` (the only remaining multi-cell goalkeeper entries). `teams/*/players/01/tactical.toml` and `ynwa-integration-testing` scenario goalkeepers are already single-cell and only need `basic` added. Set `basic` equal to `defence` for goalkeepers (e.g. `"M1"` in the template) and choose balanced `basic` cells (between `defence` and `attack`, or equal to `defence` for deep defenders) for outfield players.
- **Decision:** Preserve the goalkeeper's run-to-defence behavior exactly. `run_to_defence_position` targets the region center on both axes, so collapsing `defence = "M1:N1"` to `"M1"` would shift the target by half a cell in X. In the template goalkeeper's `team_has_ball.fs` and `team_has_set_piece.fs`, replace `decision: run_to_defence_position` with the explicit former region `decision: run_to region M1:N1`. This mirrors `teams/coventry/players/01/*.fs`, which already hardcodes former multi-cell regions next to a single-cell profile.
- **Rationale:** `default_goalkeeper_cover_position` only uses `defence`'s Z coordinate and clamps `ball.x` to the goal posts, so `"M1"` behaves identically to `"M1:N1"` there and no change is needed. `attack = "M5:N5"` is not consumed by any goalkeeper handler, so collapsing it to `"M5"` loses no behavior.

## Risks / Trade-offs

- **Risk:** Existing unit/integration tests that construct `PlayerDef` or `tactical.toml` with `"start"` or without `basic` will fail until updated.
  - **Mitigation:** Update `ynwa-core` test builders, `ynwa-repository` tests, `ynwa-football` tests, and `ynwa-integration-testing` scenarios in the same change.
- **Risk:** `stdlib.lua`'s `run_to_start_position` still references `my_regions()["start"]` until `simplify-stdlib-actions` removes it.
  - **Mitigation:** Since no team in `teams/` uses `run_to_start_position`, this only affects `ynwa-script-tests`'s unit test for `run_to_start_position` (which constructs its own test regions); `simplify-stdlib-actions` removes `run_to_start_position` immediately after.

## Test Strategy

| Test | Location | Traces to |
|---|---|---|
| Parameterized `GridCell` bounded notation parsing: valid single cells (`"A1"`, `"m22"`, `"Z40"`), rejected multi-cell ranges (`"A1:B2"`, `"M1:N1"`, `"A1:A1"`), malformed (`""`, `"A0"`, `"1A"`), out-of-bounds (`"AA1"`, `"A41"`) | `ynwa-core/src/region.rs` (`*_tests.rs`) | `coordinate-system` / *Rejecting malformed, inverted, or out-of-bounds TOML grid notation* |
| Team loading rejects multi-cell range in `[play_positions]` or `[set_piece_positions]` and rejects missing `basic` / `attack` / `defence` | `ynwa-football/src/lib.rs` tests | `scripting-and-protocols` / *Multi-cell range or missing `basic` play position in `tactical.toml` fails loading* |
| Team loading stores `"kick off opp"` without creating `"start"` alias, and flips single-cell `Team::B` positions symmetrically | `ynwa-football/src/lib.rs` tests | `scripting-and-protocols` / *Player TOML schemas, tactical squad numbers, and custom play regions* |
| `GameBuilder::with_stage(GameStage::Play)` spawns players at `regions["basic"].center()` and panics if `"basic"` is missing | `ynwa-core/src/tests/game_tests.rs` | `core-simulation` / *Immediate initial ball pickup readiness and selective spec override* |
| `FsTeamStorage` round-trips `basic`, `attack`, `defence` single-cell positions | `ynwa-repository/src/fs_team_storage_tests.rs` | `scripting-and-protocols` / *FsTeamStorage lists, loads, and saves FootballScript team directories* |
| Full workspace verification (`cargo test`, `cargo clippy`, `cargo fmt --check`) including all `teams/` and `ynwa-integration-testing` scenarios | Workspace CI | All modified scenarios |

