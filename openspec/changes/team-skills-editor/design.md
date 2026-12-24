# Design

## Context

`core-skill-budget` introduces pure progressive skill pricing and team budget validation in `ynwa-core::skill_budget` (`10..=100` step `10`, doubling zones `1 -> 2 -> 4 -> 8`, arbitrary `Option<u32>` budget).

This change wires that model through storage (`ynwa-repository`, `teams/`), the application layer (`ynwa-app-service`), Tauri IPC (`ynwa-app/src-tauri`), and the desktop frontend (`ynwa-app/src/`), delivering Stage 1 item 8 (Team Skills Editor modal).

## Goals / Non-Goals

**Goals:**
- Persist each team's immutable `skill_budget: Option<u32>` in `meta.toml` without coupling `ynwa-repository` to fixed league presets.
- Keep the list of allowed preset budgets (`[Some(300), Some(500), Some(750), Some(1000), None]`) and the progressive cost table served from `ynwa-app-service` (`get_skill_budget_rules`) so the thin client never duplicates pricing rules.
- Persist edited skills immediately via `save_team_skills` without clobbering or secretly saving unsaved tactical positions or FootballScript handlers in `EditorScreen`.
- Deliver a clean, clutter-free `SkillsModal.svelte` matching the agreed UI adjustments over `context/prototypes/index.html`.
- Normalize all 8 built-in teams in `teams/` to `skill_budget = 500` and multiples of `10`.

**Non-Goals:**
- Team creation / cloning UI with budget selection (Stage 1 item 9).
- Displaying league badges on Home/Match selection screens.
- Enforcing budgets in match simulation (`World`, `FootballWorldBuilder`).

## Decisions

### 1. Explicit `skill_budget` serialization in `meta.toml` (`ynwa-repository`)
In `MetaTomlDto`, `skill_budget` is a **required** field (no `#[serde(default)]` fallback, per project rule #11) serialized via a dedicated untagged/custom serde helper:
- Numeric cap: `skill_budget = 500` -> `Some(500)`
- Unlimited: `skill_budget = "unlimited"` -> `None`
- Missing field or invalid string/negative value -> deserialization error (`Storage` error).

**Rationale:** Prevents a missing `skill_budget` line in a hand-edited `meta.toml` from silently granting unlimited budget, while keeping `FsTeamData.skill_budget` as plain `Option<u32>`.

### 2. Dedicated `save_team_skills` across `FsTeamStorage`, `TeamService`, and IPC
Add:
- `FsTeamStorage::save_team_skills(&self, team_id: &str, players: &[FsPlayerStaticUpdate]) -> Result<(), String>` (writes only `players/{NN}/static.toml`, preserving `name` and updating the 5 attributes — or accepts `Vec<(u32, PlayerStatic)>` / `Vec<TeamPlayerSkills>` where `name` is preserved from disk or passed through; passing `(number, PlayerStaticAttributes)` and preserving `name` on disk ensures `save_team_skills` cannot accidentally overwrite player names or tactical/script files).
- `TeamService::save_team_skills(&self, team_id: &str, players: Vec<PlayerSkillsUpdate>) -> Result<(), ServiceError>`:
  1. Validates `team_id` and roster numbers `1..=11`.
  2. Loads current team from storage to obtain its persisted `skill_budget` (single source of truth for immutability).
  3. Builds `PlayerStatic` slice and calls `ynwa_core::skill_budget::validate_team_budget(&statics, existing.skill_budget)`.
  4. Persists only the updated attributes via `FsTeamStorage::save_team_skills`.
- `TeamService::save_team(&self, team_id: &str, team: TeamDetails)` additionally:
  1. Loads existing team's `skill_budget` and rejects with `ServiceError::InvalidInput` if `team.skill_budget != existing.skill_budget`.
  2. Calls `ynwa_core::skill_budget::validate_team_budget` on `team.players`.

**Rationale:** Satisfies immediate skill persistence from `SkillsModal` while keeping unsaved positions/code isolated in `EditorScreen`, and mirrors the future Stage 2 DB separation (`Team` vs `TacticVersion`).

### 3. `get_skill_budget_rules()` as single source of truth for UI
Define in `ynwa-app-service`:
```rust
pub const ALLOWED_SKILL_BUDGETS: &[Option<u32>] = &[
    Some(300),
    Some(500),
    Some(750),
    Some(1000),
    None,
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillBudgetRules {
    pub preset_budgets: Vec<Option<u32>>,
    pub cost_table: Vec<ynwa_core::SkillCostEntry>,
}
```
Exposed via `TeamService::get_skill_budget_rules(&self) -> Result<SkillBudgetRules, ServiceError>`, IPC `get_skill_budget_rules`, and `src/api/teams.ts::getSkillBudgetRules()`.

`EditorScreen` fetches `getSkillBudgetRules()` alongside `getTeam(team_id)` on mount (or caches it for the session), passing `rules` into `SkillsModal.svelte`. All live cost calculations in TypeScript (`src/editor/skillsModel.ts`) use `rules.cost_table` — zero duplicated pricing constants in the frontend.

### 4. Editor state synchronization on immediate skill save (`src/editor/session.ts`)
Add a pure helper `applySkillsSaved(session: EditorSessionState, updates: PlayerSkillsUpdate[]): EditorSessionState`:
- Updates `static_attributes` for each matching player number in **both** `session.savedTeam` and `session.draftTeam`.
- Leaves `session.isDirty`, `session.checkState`, `session.diagnostics`, tactical positions, preamble, and handlers completely unchanged.

**Rationale:** If the user had unsaved code/position edits, `isDirty` remains `true`, main "Отменить" reverts only positions/code (restoring `savedTeam`, which now contains the newly saved skills), and main "Сохранить" persists the positions/code along with the newly saved skills.

### 5. Streamlined `SkillsModal.svelte` layout & unlimited bar
- **Entry points:**
  - Top toolbar in `EditorScreen.svelte`: compact `"Скиллы"` button (`data-testid="editor-toolbar-skills"`) next to `display_name`, disabled while `loading || !session || !budgetRules`.
  - Right inspector in `SkillsInspectorPane.svelte`: edit button (`data-testid="inspector-edit-skills"`) directly beneath the 5 skill rows inside the same accordion body.
- **Header:** team `display_name`, segmented toggle `По игроку | По скиллу`, `✕` close button. No scope badge, no team swatch, no `?` help button.
- **Team budget bar:**
  - Capped (`skill_budget !== null`): `spent / limit`, remaining (`Свободно: N`) or overflow (`Перерасход: +N`), progress bar (`spent / limit`, clamped `0..100%`, warn `>= 90%`, over `> limit`).
  - Unlimited (`skill_budget === null`): label `"Без ограничений"`, `spent / maxTotal` (where `maxTotal = players.length * 5 * maxCumulativeCost`, i.e., `1705`), progress bar `spent / maxTotal`, never in over-budget state.
- **Master-detail body:**
  - Left column: no column header bar, no player roles, no mini progress bars.
    - "По игроку": `#NN Name` + player's spent points (`data-testid="skills-player-row-{number}"`).
    - "По скиллу": `SHORT Name` + team's spent points on that skill (`data-testid="skills-skill-row-{skillId}"`).
  - Right column: no tier legend, no per-player budget bar, no helper hint text, no skill descriptions.
    - Context title: `#NN · Name` ("По игроку") or localized skill name ("По скиллу").
    - Each row: 10 clickable cubes (`10..100` step `10`, `data-testid="skill-cube-{rowKey}-{value}"`) displaying `step_cost` inside every cube (filled and unfilled), plus numeric skill value (`10..100`) on the right.
- **Footer:** validation message slot on the left; `"Сохранить"` on the left (disabled when over budget or while saving) and `"Отмена"` on the right.
- **Error & close handling:** while `saving` is in flight, disable Save/Cancel/`✕`/Escape/backdrop close; on `saveTeamSkills` rejection, keep modal open with the draft preserved and display a localized error message in the footer validation slot.

### 6. Built-in `teams/` normalization
All 8 directories in `teams/` (`arsenal`, `bournemouth`, `coventry`, `deepseek`, `derby`, `neon`, `opus`, `template`) receive `skill_budget = 500` in `meta.toml` and have any non-multiple-of-10 static attributes rounded to the nearest multiple of `10` (e.g. `45 -> 50`, `46 -> 50`, `48 -> 50`, `49 -> 50`, `52 -> 50`, `55 -> 60` or `50` — all well within `500`).

## Risks / Trade-offs

- **Existing tests with non-multiple-of-10 skills:** `ynwa-app-service/src/fs_team_service_tests.rs` and `ynwa-repository/src/fs_team_storage_tests.rs` construct fixture teams with values like `10 + base` (`11`, `12`, ...) or without `skill_budget` in `meta.toml`. Those test fixtures will be updated cleanly to include `skill_budget` and multiples of `10` (consistent with project rule #11).
- **Manual Rust <-> TS DTO mirroring:** `TeamDetailsDto`, `SkillBudgetRulesDto`, and `PlayerSkillsUpdateDto` in `ynwa-app/src-tauri/src/dto.rs` must stay in exact lockstep with `ynwa-app/src/api/types.ts`, verified by unit tests on both sides.

## Test Strategy

1. **Storage (`ynwa-repository/src/fs_team_storage_tests.rs`):**
   - Parameterized `meta.toml` round-trip for numeric `skill_budget` (`300`, `500`), `"unlimited"` (`None`), and rejection of missing or invalid `skill_budget`.
   - `save_team_skills` updates only `static.toml` attributes while leaving `name`, `tactical.toml`, `preamble.fs`, handlers, and `meta.toml` untouched.
   - Built-in `teams/` verification test ensuring all 8 teams load cleanly with valid `skill_budget` and discrete skills.
   - Traces to: `Async Team Load and Save Service`.
2. **Application service (`ynwa-app-service/src/fs_team_service_tests.rs`):**
   - `get_skill_budget_rules` returns `[Some(300), Some(500), Some(750), Some(1000), None]` and the 10-entry core cost table.
   - `save_team_skills` succeeds within budget and in unlimited mode, preserves positions/code/names/`skill_budget`, and rejects invalid `team_id`, wrong roster count, non-multiple-of-10 skill, and budget overflow (`ServiceError::InvalidInput`).
   - `save_team` rejects mutated `skill_budget` (immutability), non-multiple-of-10 skills, and budget overflow.
   - Traces to: `Async Team Load and Save Service`.
3. **Tauri IPC & frontend API (`ynwa-app/src-tauri/src/commands_tests.rs`, `ynwa-app/src/api/teams.test.ts`):**
   - Command delegation and DTO/error mapping for `get_skill_budget_rules` and `save_team_skills`, plus `skill_budget` field on `get_team`/`save_team`.
   - Traces to: `IPC Team Editor Commands and Frontend API`.
4. **Pure frontend models (`ynwa-app/src/editor/skillsModel.test.ts`, `ynwa-app/src/editor/session.test.ts`):**
   - Cost lookup from `SkillBudgetRules`, player cost, per-skill team cost, total team cost, theoretical max (`1705`), and `applySkillsSaved` preserving `isDirty`, `checkState`, positions, and code while syncing `savedTeam` and `draftTeam`.
   - Traces to: `Team Skills Editor Modal`.
5. **Component & E2E tests (`SkillsModal.test.ts`, `SkillsInspectorPane.test.ts`, `EditorScreen.test.ts`, Playwright E2E):**
   - Locale-independent tests using `data-testid` and `messages` from `src/i18n/` covering:
     - Opening modal from both top toolbar and inspector (pre-selecting active player).
     - Compact layout assertions (step cost rendered inside every cube, Save left of Cancel, no per-player budget bar, no role/legend/help elements).
     - Mode switching (`По игроку` <-> `По скиллу`) and live total updates.
     - Soft-cap overflow disabling Save and re-enabling once back within budget.
     - Unlimited league rendering `"Без ограничений"` with progress bar against `1705`.
     - Immediate `saveTeamSkills` persistence preserving unsaved position/code edits and `isDirty` (and subsequent main Revert keeping saved skills).
     - Cancel / `✕` / `Escape` / backdrop discard, and save-error retention of modal draft.
   - Traces to: `Team Editor Shell Layout, Splitters, and Collapsible Inspector`, `Team Editor Read-Only Player Skills Inspector`, `Team Skills Editor Modal`.

