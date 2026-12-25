# Design

## Context

Team skill editing currently lives in a full-window modal (`SkillsModal.svelte`) with a "По игроку" / "По скиллу" toggle and a separate immediate persistence pipeline (`saveTeamSkills` -> Tauri `save_team_skills` -> `TeamService::save_team_skills` -> `FsTeamStorage::save_team_skills`). Meanwhile, `EditorScreen.svelte` already renders a 2D tactical pitch on the left (`TacticalPitchPane.svelte`) for selecting players and a right-hand inspector (`SkillsInspectorPane.svelte`) that displays the selected player's 5 static attributes.

Because `save_team` already persists `static_attributes` and validates `skill_budget` end-to-end, moving skill editing directly into `SkillsInspectorPane.svelte` unifies editing under a single draft/save/revert lifecycle and allows removing the modal and the entire separate skill-persistence vertical slice without leaving tech debt.

## Goals / Non-Goals

**Goals:**
- Turn `SkillsInspectorPane.svelte` into an inline soft-cap skill editor inside the collapsible `"Скиллы · #NN"` accordion section, with a compact team budget bar at the top and 5 two-row interactive 10-cube skill controls sized for `RIGHT_PANE_MIN_WIDTH = 220 px` up to `44%`.
- Treat skill edits as part of `EditorSessionState.draftTeam` (`isDirty = true`, no `checkState` invalidation, unified `saveTeam` and `applyRevert`).
- Block the main toolbar "Сохранить" button with red error styling and an overflow tooltip (`title`) whenever `overBudget` is true, and show a red over-budget indicator on the collapsed right panel rail (`«`).
- Cleanly remove `SkillsModal` and the entire `save_team_skills` vertical slice across `ynwa-repository`, `ynwa-app-service`, `ynwa-app/src-tauri`, and `ynwa-app` (no compatibility shims or dead code).

**Non-Goals:**
- Changing `ynwa-core` progressive skill cost rules or `get_skill_budget_rules`.
- Showing per-player spent points on pitch markers or in the inspector.
- Hard-cap blocking of cube clicks (soft-cap temporary overflow remains supported).

## Decisions

### 1. Inline inspector layout & two-row skill controls
- **Decision:** Keep the collapsible `.inspector-sec-skills` accordion in `SkillsInspectorPane.svelte` (open by default). Inside its body, render:
  1. A compact team budget block (`data-testid="inspector-team-budget"`, `data-over-budget`): row 1 has the localized label ("Бюджет команды" or "Без ограничений") on the left and `spent / limit` (or `spent / 1705`) on the right; row 2 is the progress bar; row 3 (capped teams only) shows `Свободно: X` or red `Перерасход: +X`.
  2. Five two-row skill entries (`data-testid="inspector-skill-row-${skillId}"`): row 1 displays the localized skill name on the left and color-matched numeric value on the right; row 2 displays 10 `flex: 1` interactive cube buttons (`data-testid="inspector-skill-cube-${skillId}-${tier}"`) with `gap: 2px` and each step's cost (`0`/`1`/`2`/`4`/`8`) centered inside every cube.
- **Rationale:** At `RIGHT_PANE_MIN_WIDTH = 220 px` (`196 px` inner width), 10 `flex: 1` cubes with `2 px` gaps yield ~`18 px` per cube, comfortably fitting a single step-cost digit at `10 px` font size while scaling cleanly to `~23 px` at default `280 px` width. Putting the team budget inside the accordion hides it when the user explicitly collapses the skills section, keeping the inspector uncluttered for future sections.

### 2. Unified editor session state for skills
- **Decision:** Add a pure `updatePlayerSkill(team, playerNumber, skillId, value)` helper in `src/editor/skillsModel.ts` (immutable clone via `cloneTeam` or local player map) and `markSkillsEdited(state)` in `src/editor/session.ts` (sets `isDirty: true` without altering `checkState`, mirroring `markPositionsEdited`). Remove `applySkillsSaved` from `session.ts`.
- **Rationale:** Skill edits do not affect FootballScript compilation, so `checkState` stays intact while `isDirty` enables "Отменить" and exit confirmation. `applyRevert` already restores `draftTeam = cloneTeam(savedTeam)` and calls `hasCodeChanged` (which inspects only `preamble` and `handlers`), so reverting skills works automatically without spurious `checkTeam` calls.

### 3. Over-budget Save blocking and collapsed rail indicator
- **Decision:** Compute `teamSkillCost` and `overBudget` in `EditorScreen.svelte` from `session.draftTeam.players`, `session.draftTeam.skill_budget`, and `budgetRules` via `getTeamSkillCost`.
  - `saveDisabled = loading || !session || saving || !session.isDirty || overBudget`.
  - When `overBudget` is true, apply a red error modifier class (e.g., `is-over-budget`, `data-over-budget="true"`) and `title={messages.editor.skills.overBudget(overflow)}` to `editor-save-btn`.
  - When `!rightPanelOpen && overBudget`, render a red indicator dot (`data-testid="editor-right-rail-over-budget"`) on `editor-right-expand-rail`.
- **Rationale:** Distinguishes "nothing to save" (muted disabled) from "cannot save due to budget overflow" (red disabled with tooltip) and ensures overflow remains visible even when the right inspector is collapsed.

### 4. Vertical-slice deletion of `save_team_skills`
- **Decision:** Delete every layer of separate skill persistence in one pass:
  - `ynwa-repository`: remove `FsTeamStorage::save_team_skills`, `FsPlayerStaticUpdate`, its re-export, and its unit tests.
  - `ynwa-app-service`: remove `TeamService::save_team_skills`, `FsTeamService::save_team_skills`, `PlayerSkillsUpdate`, its re-export, and its unit tests.
  - `ynwa-app/src-tauri`: remove `commands::save_team_skills` / `save_team_skills_for_state`, `lib.rs` handler registration, `PlayerSkillsUpdateDto`, `SaveTeamSkillsRequestDto`, `From<PlayerSkillsUpdateDto>`, and their tests.
  - `ynwa-app`: remove `saveTeamSkills` & `PlayerSkillsUpdate` from `src/api/`, `SkillsModal.svelte` & `SkillsModal.test.ts`, modal CSS & obsolete inspector/toolbar CSS (`.inspector-skill-bars`, `.inspector-skill-bar`, `.inspector-skill-bar.filled`, `.inspector-skills-actions`, `.inspector-edit-skills-btn`, `.editor-toolbar-skills-btn`), unused i18n keys (including `items[skillId].short`), `getSkillTeamCost`, `buildSkillSegments`, `SkillSegment`, `SKILL_MIN`, & `SKILL_MAX` from `skillsModel.ts`, `applySkillsSaved` from `session.ts`, and `save_team_skills` mocks from `e2e/tauri-mock.ts`.
- **Rationale:** Eliminates dead code and duplicate persistence paths while keeping `get_skill_budget_rules` and `save_team`'s budget enforcement intact.

## Risks / Trade-offs

- **Spec scenario cleanup:** Removing `save_team_skills` retires its dedicated service scenario. *Mitigation:* `save_team` already enforces step-10 skills, `skill_budget` immutability, and team budget limits, so no safety invariant is lost.
- **Narrow inspector ergonomics:** At `220 px` minimum right-pane width, 10 cubes per row are ~`18 px` wide. *Mitigation:* `flex: 1` cubes with `22–24 px` height keep tap/click targets comfortable even at minimum width, and users can drag the center-right splitter wider.

## Test strategy

All frontend tests follow project rule 13 (stable `data-testid`/role locators, i18n dictionary references, structural negative assertions, deterministic mocks) and aim for full branch/boundary coverage in new code:

- **Rust unit tests (`ynwa-repository`, `ynwa-app-service`, `ynwa-app/src-tauri`):**
  - Remove `save_team_skills` test cases and verify `save_team` and `get_skill_budget_rules` tests cover both capped and unlimited (`None`) budgets, over-budget rejection, invalid step-10/out-of-range skill values, `skill_budget` immutability, and skill persistence alongside unchanged tactic/code (`cargo test --workspace`, `cargo clippy --workspace --all-targets`). Traces to `Async Team Load and Save Service` and `IPC Team Editor Commands and Frontend API`.
- **Frontend pure model tests (`src/editor/skillsModel.test.ts`, `src/editor/session.test.ts`, `src/api/teams.test.ts`):**
  - `updatePlayerSkill`: parameterized across all 5 `SKILL_IDS` and boundary tiers (`10`, `100`), verifying immutability (original team untouched, other skills/players and `skill_budget`/positions/preamble/handlers preserved), unchanged-value no-op, and missing-player no-op.
  - `markSkillsEdited`: parameterized across all `CheckButtonState` values (`'idle' | 'checking' | 'ok' | 'error' | 'stale'`), verifying `isDirty: true` while preserving `checkState` and `diagnostics`; combined `applyRevert` cases (skills-only / skills+positions -> `shouldRecheck: false`; skills+code -> `shouldRecheck: true`).
  - Remove `applySkillsSaved`, `getSkillTeamCost`, `buildSkillSegments`, `SKILL_MIN`, `SKILL_MAX`, and `saveTeamSkills` tests. Traces to `Team Editor Lifecycle, Button-Indicators, and Confirmation Modals`.
- **Inspector component tests (`src/components/SkillsInspectorPane.test.ts`):**
  - Accordion header `"Скиллы · #NN"`, compact team budget bar, and exact parameterized budget boundaries: normal (`spent / limit < 0.9`), warning threshold (`spent / limit === 0.9` and `spent === limit` with `remaining = 0`, `overBudget = false`), just over budget (`spent === limit + 1` with `data-over-budget="true"`, `is-over`, `fillPercent` clamped at `100%`), `limit === 0` (no division by zero), and unlimited (`skill_budget === null`, `1705` max).
  - Two-row layout for all 5 skills with 10 interactive cubes showing step costs `0`/`1`/`2`/`4`/`8`, color-matched numeric values, raising/lowering/re-clicking cubes updating `.filled` and invoking `onSkillChange`, switching players updating header and cubes while preserving full-team budget total, collapsing accordion hiding budget and skills, unmatched `selectedPlayerNumber` defensive branch, and no edit button. Traces to `Team Editor Player Skills Inspector`.
- **Editor integration tests (`src/components/EditorScreen.test.ts`):**
  - Top toolbar has 4 buttons ("Проверить", "Сохранить", "Отменить", "Назад" — no "Скиллы" button); `getSkillBudgetRules` load failure displays load error modal and returns to Home on close.
  - Clicking skill cubes in the right inspector marks editor dirty without changing "Проверить", enables "Сохранить" and "Отменить", and saves via `saveTeam` with updated `static_attributes`.
  - Soft-cap overflow: disables "Сохранить" with red styling and overflow tooltip (clicking it does not call `saveTeam`), keeps "Отменить" enabled, still allows code edits and "Проверить" while "Сохранить" stays red/disabled; confirming "Отменить" clears overflow, red Save styling/tooltip, and collapsed rail indicator while canceling "Отменить" preserves them; collapsed right rail `«` shows red indicator if and only if `!rightPanelOpen && overBudget` (clears on re-expand or return within budget).
  - Unlimited team (`skill_budget === null`): maxing skills to `100` never disables or colors "Сохранить" red, never shows collapsed rail indicator, and persists via `saveTeam`.
  - "Назад" with dirty skills: cancel stays in editor with edited skills; confirm exits to Home without calling `saveTeam`. Traces to `Team Editor Shell Layout, Splitters, and Collapsible Inspector`, `Team Editor Player Skills Inspector`, and `Team Editor Lifecycle, Button-Indicators, and Confirmation Modals`.
- **E2E tests (`ynwa-app/e2e/team-editor.spec.ts`):**
  - Replace modal-based skill E2E tests with inline inspector tests covering player selection on pitch, cube clicks, soft-cap overflow blocking Save + collapsed rail indicator, unlimited team display, save via `save_team`, and revert. Traces to all modified `desktop-app` UI scenarios.

