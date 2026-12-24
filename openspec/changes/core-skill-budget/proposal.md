# Proposal

## Why

Before implementing the team skill editor UI (Stage 1, item 8) and league budgets, the domain needs a single source of truth for progressive skill pricing and team budget validation. Placing this logic in `ynwa-core` as standalone pure functions operating on an arbitrary numeric or unlimited budget keeps match simulation (`World`) unrestricted while preventing league-tier policy from leaking into the core engine.

## What Changes

- Add a pure `skill_budget` module to `ynwa-core` implementing the agreed progressive skill cost model (`context/arch/skill-budget-model.md`):
  - Allowed skill values: integers in `10..=100` with discrete step `10`.
  - Progressive step cost per `+10`: `1` (`10 -> 40`), `2` (`40 -> 60`), `4` (`60 -> 80`), `8` (`80 -> 100`), with base value `10` costing `0` and `100` costing `31`.
  - Pure cost functions: `skill_cost`, `player_cost`, `team_cost`, and `skill_cost_table` (so upper layers can serve pricing data to the UI without duplicating formulas).
  - Standalone validation function `validate_team_budget(players, budget: Option<u32>)` that validates all player skills and checks total cost against `Some(limit)` or allows any total for `None` (unlimited).
  - Structured `SkillBudgetError` reporting invalid skill values and budget overflow (`spent`, `limit`).
- Re-export the `skill_budget` module and its public types/functions from `ynwa-core`.
- Keep `World` and simulation builders completely decoupled from skill budgets (no budget enforcement during match execution).
- Out of scope for this change: league preset lists (`300 / 500 / 750 / 1000 / unlimited`), storing budgets in `meta.toml` (`ynwa-repository`), `TeamService` enforcement (`ynwa-app-service`), and UI changes (`ynwa-app`).

## Capabilities

### New Capabilities
- `skill-budget`: Progressive skill cost calculation and standalone team budget validation in `ynwa-core` against an arbitrary numeric limit or unlimited mode.

### Modified Capabilities
<!-- None -->

## Acceptance Scenarios

This change adds the following spec scenarios under `specs/skill-budget/spec.md`:
- `Skill cost for valid discrete values`
- `Skill cost rejects out-of-range or non-multiple-of-10 values`
- `Skill cost table matches progressive scale`
- `Player cost sums all five static skills`
- `Player cost propagates invalid skill error`
- `Team cost sums all players in the roster`
- `Budget validation passes when team cost is within or equal to numeric limit`
- `Budget validation rejects team when cost exceeds numeric limit`
- `Budget validation passes for unlimited budget with valid skills`
- `Budget validation rejects invalid skills even when budget is unlimited`

## Impact

- New files: `ynwa-core/src/skill_budget.rs`, `ynwa-core/src/skill_budget_tests.rs`.
- Modified file: `ynwa-core/src/lib.rs` (module declaration and re-exports).
- No breaking changes to existing crates, simulation pipelines, or team storage formats.

