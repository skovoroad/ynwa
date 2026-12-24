# Design

## Context

`ynwa-core` currently defines `PlayerStatic` (holding `reaction_rate`, `speed_rate`, `tackle_rate`, `shot_power`, `shot_accuracy`) and uses those attributes in simulation physics (`physics_util.rs`, `player_reaction.rs`, `ball_possession.rs`). It has no concept of skill cost or team budget validation.

Per `context/arch/skill-budget-model.md`, skill budgeting is split cleanly across layers:
- `ynwa-core` owns only the pure pricing math and standalone validation against an arbitrary `Option<u32>` budget.
- Preset league budgets (`300`, `500`, `750`, `1000`, unlimited) belong to the application/server layer (`ynwa-app-service`), NOT `ynwa-core`.
- Match simulation (`World`, `FootballWorldBuilder`) remains completely independent of budgets.

## Goals / Non-Goals

**Goals:**
- Provide a pure, data-driven `ynwa_core::skill_budget` module with zero external dependencies and zero side effects.
- Express the progressive `1 -> 2 -> 4 -> 8` cost table as a single static constant array so `skill_cost` and `skill_cost_table` cannot diverge.
- Make `validate_team_budget` operate on `&[PlayerStatic]` and `Option<u32>` so callers (`ynwa-app-service`, future tournament/CRUD services) can validate any roster against any numeric cap or unlimited mode.
- Keep all types and functions simple, plain Rust structs/enums/functions (no premature trait or model-versioning hierarchy).

**Non-Goals:**
- Defining league preset enums (`Budget300`, `Budget500`, etc.) in `ynwa-core`.
- Adding a multi-model (`ProgressiveV1` / `ProgressiveV2`) abstraction before a second model exists.
- Enforcing budgets inside `World`, `GameBuilder`, or `FootballWorldBuilder`.
- Changing `meta.toml`, `ynwa-repository`, `ynwa-app-service`, `teams/`, or UI (covered by follow-up changes).

## Decisions

### 1. Data-driven static cost table as single source of truth
Define a constant array of 10 entries in `ynwa-core/src/skill_budget.rs`:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SkillCostEntry {
    pub value: u32,
    pub step_cost: u32,
    pub cumulative_cost: u32,
}

pub const SKILL_COST_TABLE: [SkillCostEntry; 10] = [
    SkillCostEntry { value: 10,  step_cost: 0, cumulative_cost: 0  },
    SkillCostEntry { value: 20,  step_cost: 1, cumulative_cost: 1  },
    SkillCostEntry { value: 30,  step_cost: 1, cumulative_cost: 2  },
    SkillCostEntry { value: 40,  step_cost: 1, cumulative_cost: 3  },
    SkillCostEntry { value: 50,  step_cost: 2, cumulative_cost: 5  },
    SkillCostEntry { value: 60,  step_cost: 2, cumulative_cost: 7  },
    SkillCostEntry { value: 70,  step_cost: 4, cumulative_cost: 11 },
    SkillCostEntry { value: 80,  step_cost: 4, cumulative_cost: 15 },
    SkillCostEntry { value: 90,  step_cost: 8, cumulative_cost: 23 },
    SkillCostEntry { value: 100, step_cost: 8, cumulative_cost: 31 },
];
```

- **Rationale:** Matches project style ("prefer data-driven description over algorithms"), eliminates arithmetic bugs, and lets upper layers expose `skill_cost_table()` directly to the UI so step costs (`+1`, `+2`, `+4`, `+8`) are never duplicated.
- **Lookup:** `skill_cost(value: u32)` validates `(10..=100).contains(&value) && value % 10 == 0` and indexes `SKILL_COST_TABLE[(value / 10 - 1) as usize].cumulative_cost`.

### 2. Structured error enum (`SkillBudgetError`)
```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SkillBudgetError {
    InvalidSkillValue {
        value: u32,
    },
    BudgetExceeded {
        spent: u32,
        limit: u32,
    },
}
```
Implement `Display` and `std::error::Error` for `SkillBudgetError`.
- **Rationale:** Structured variants allow callers (`ynwa-app-service`, tests, future API responses) to inspect exact `value`, `spent`, and `limit` without parsing error strings.
- **Alternative considered:** Including player index and skill field name in `InvalidSkillValue`. Deferred because `skill_cost(value)` has no player context and callers needing player context can either map or inspect player-by-player via `player_cost`; keeps the API minimal and cohesive.

### 3. Function signatures and module API
```rust
pub fn skill_cost_table() -> &'static [SkillCostEntry]
pub fn skill_cost(value: u32) -> Result<u32, SkillBudgetError>
pub fn player_cost(player: &PlayerStatic) -> Result<u32, SkillBudgetError>
pub fn team_cost(players: &[PlayerStatic]) -> Result<u32, SkillBudgetError>
pub fn validate_team_budget(players: &[PlayerStatic], limit: Option<u32>) -> Result<u32, SkillBudgetError>
```
- **Rationale:**
  - `Option<u32>` cleanly represents arbitrary numeric limits (`Some(limit)`) and unlimited mode (`None`) without leaking league presets into `ynwa-core`.
  - Returning `Result<u32, SkillBudgetError>` from `validate_team_budget` gives callers the spent total on success without requiring a second pass.
  - `player_cost` and `team_cost` operate directly on `PlayerStatic` (already in `ynwa-core::repository`), avoiding redundant wrapper structs.

## Risks / Trade-offs

- **Empty roster edge case:** `team_cost(&[])` returns `Ok(0)` and `validate_team_budget(&[], Some(0))` returns `Ok(0)`. Roster size validation (e.g. "must have 11 players") stays a separate concern in `ynwa-football` / `ynwa-app-service`, keeping `ynwa-core` sport-agnostic.
- **Future cost models:** If a second pricing model is ever needed, adding a `model` parameter or a new sibling function is straightforward without breaking `World` or storage.

## Test Strategy

All unit tests live in `ynwa-core/src/skill_budget_tests.rs` (included via `#[cfg(test)] #[path = "skill_budget_tests.rs"] mod tests;`) and use parameterized test tables:

1. **Valid discrete skill costs (`skill_cost_valid_values`):**
   - Parameterized over all 10 valid inputs `(10, 0), (20, 1), (30, 2), (40, 3), (50, 5), (60, 7), (70, 11), (80, 15), (90, 23), (100, 31)`.
   - Traces to: `Skill cost for valid discrete values`.
2. **Invalid skill values (`skill_cost_rejects_invalid_values`):**
   - Parameterized over boundary and non-multiple-of-10 values: `0, 1, 9, 11, 15, 45, 55, 99, 101, 110, u32::MAX`.
   - Asserts `Err(SkillBudgetError::InvalidSkillValue { value })`.
   - Traces to: `Skill cost rejects out-of-range or non-multiple-of-10 values`.
3. **Cost table consistency (`skill_cost_table_is_consistent`):**
   - Verifies length is 10, values are `10..=100` step 10, `cumulative_cost` equals running sum of `step_cost`, and every entry matches `skill_cost(entry.value)`.
   - Traces to: `Skill cost table matches progressive scale`.
4. **Player cost calculation (`player_cost_sums_all_five_skills`):**
   - Parameterized over all-10 (`0`), all-50 (`25`), mixed specialist `[90, 50, 50, 50, 50]` (`43`), and all-100 (`155`).
   - Traces to: `Player cost sums all five static skills`.
5. **Player cost invalid-skill propagation (`player_cost_rejects_any_invalid_field`):**
   - Parameterized over all 5 skill fields (`reaction_rate`, `speed_rate`, `tackle_rate`, `shot_power`, `shot_accuracy`), each set individually to an invalid value (e.g. `45`, `0`, `105`), verifying none of the 5 fields is skipped.
   - Traces to: `Player cost propagates invalid skill error`.
6. **Team cost aggregation (`team_cost_sums_roster`):**
   - Tests empty slice (`0`), single player, 11 players all-50 (`275`), 11 players all-100 (`1705`), and error propagation when a player in the middle of the roster has an invalid skill.
   - Traces to: `Team cost sums all players in the roster`.
7. **Budget validation — capped (`validate_team_budget_capped_boundaries`):**
   - Parameterized over exact boundary cases: `spent < limit` (`275 <= 300`), `spent == limit` (`300 == 300`, `0 == 0`), and `spent == limit + 1` (`301 > 300`, `1 > 0`).
   - Verifies `Ok(spent)` on pass and `Err(SkillBudgetError::BudgetExceeded { spent, limit })` on overflow.
   - Traces to: `Budget validation passes when team cost is within or equal to numeric limit`, `Budget validation rejects team when cost exceeds numeric limit`.
8. **Budget validation — unlimited (`validate_team_budget_unlimited`):**
   - Verifies all-100 11-player roster (`1705`) returns `Ok(1705)` when `limit` is `None`, and invalid skill in roster still returns `Err(SkillBudgetError::InvalidSkillValue { .. })` when `limit` is `None`.
   - Traces to: `Budget validation passes for unlimited budget with valid skills`, `Budget validation rejects invalid skills even when budget is unlimited`.

