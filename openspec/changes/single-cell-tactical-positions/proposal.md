# Proposal

## Why

Tactical positions in `tactical.toml` currently accept arbitrary multi-cell rectangular regions (`"A1:B2"`), which introduces ambiguity when positions are exposed as values in FootballScript (`distance`, `position_ahead`, `count_opponents_around`) and complicates tactical board UIs where players are placed as points rather than overlapping rectangles. At the same time, `"kick off opp"` is implicitly aliased as `"start"` even though a kick-off defending position cannot serve as a neutral open-play position; replacing that legacy alias with an explicit `basic` play position gives teams a clean three-phase shape (`basic`, `attack`, `defence`).

## What Changes

- **BREAKING** Restrict all tactical positions in `tactical.toml` — both `[play_positions]` and `[set_piece_positions]` — to single grid cells (`GridCell`, e.g. `"M1"`, plus `"on_ball"` for the 4 `own` set-piece keys). Reject multi-cell region ranges (`"A1:B2"`) during team loading and validation.
- **BREAKING** Require a third play position `basic` alongside `attack` and `defence` in `[play_positions]`.
- **BREAKING** Remove the implicit `"start"` region alias previously registered from `"kick off opp"`.
- Update all team definitions in `teams/`, `context/user-docs/template/`, and `ynwa-integration-testing/scenarios/` (converting multi-cell goalkeeper entries such as `"M1:N1"`/`"M5:N5"` to single cells and adding `basic`).
- Preserve the goalkeeper's existing run-to-defence behavior: in the template goalkeeper's `team_has_ball.fs` / `team_has_set_piece.fs`, replace `run_to_defence_position` with an explicit `run_to region M1:N1` (the former multi-cell value), since the tactical profile can no longer express a multi-cell region.
- Update user documentation in `context/user-docs/` to reflect single-cell tactical positions and the `basic` play position.

## Capabilities

### New Capabilities

### Modified Capabilities
- `coordinate-system`: Restrict `tactical.toml` tactical and set-piece position parsing to single `GridCell` values rather than multi-cell `Region` ranges.
  - Modifies scenario: *Rejecting malformed, inverted, or out-of-bounds TOML grid notation* (adds rejection of multi-cell ranges in `tactical.toml` while keeping `Region` syntax valid for FootballScript `region A1:B2` and `Decision::Run(Region)`).
- `scripting-and-protocols`: Update `TeamRepository` / `FsTeamStorage` `tactical.toml` schema to require single-cell `basic`, `attack`, and `defence` play positions and drop the implicit `"start"` alias from `"kick off opp"`.
  - Modifies scenario: *Player TOML schemas, tactical squad numbers, and custom play regions* and *FsTeamStorage lists, loads, and saves FootballScript team directories* (adds single-cell validation and mandatory `basic` play position; removes `"start"` alias).
- `core-simulation`: Update `GameBuilder::with_stage(GameStage::Play)` initial player placement from `regions["start"]` to `regions["basic"]`.
  - Modifies scenario: *Immediate initial ball pickup readiness and selective spec override* (players starting in `Play` spawn at `regions["basic"].center()`).

## Impact

- Affected crates: `ynwa-core`, `ynwa-football`, `ynwa-repository`, `ynwa-integration-testing`, `ynwa-script-tests`.
- Affected assets: `teams/*/players/*/tactical.toml`, `context/user-docs/template/players/*/tactical.toml`, `context/user-docs/template/players/01/{team_has_ball,team_has_set_piece}.fs`, `ynwa-integration-testing/scenarios/`, `context/user-docs/`.
- Intended sequence: execute after `migrate-integration-tests-to-fs` and before `simplify-stdlib-actions`.

