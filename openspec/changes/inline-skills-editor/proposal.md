# Proposal

## Why

In practice, the standalone Team Skills Editor modal has two UX drawbacks: the "По скиллу" tab is unused under the team-wide budget model, and the plain player list on the "По игроку" tab gives no spatial sense of which player on the pitch is being edited. Meanwhile, the Team Editor already has a 2D tactical pitch selector on the left and a dedicated right-hand Skills Inspector panel showing the selected player's 5 attributes. Moving skill editing directly into the right inspector eliminates modal context switching, reuses the main pitch selector, and allows removing the separate skill-only persistence API across the stack.

## What Changes

- **Inline skills editing in the right inspector (`SkillsInspectorPane.svelte`):**
  - Keep the collapsible `"Скиллы · #NN"` accordion section (open by default) to preserve room for future inspector sections.
  - Render a compact team budget bar inside the accordion above the skill rows: `Бюджет команды` + `spent / limit`, progress bar, and remaining/overflow status (`Свободно: X` / red `Перерасход: +X`); for unlimited teams (`skill_budget === null`), render `Без ограничений` + `spent / 1705` with no over-budget state.
  - Replace the read-only 10-tier bars and "Изменить" button with a two-row layout per skill (row 1: localized skill name on the left, color-matched numeric value on the right; row 2: 10 interactive color-coded cubes `10..100` step `10` showing each step's cost `0`/`1`/`2`/`4`/`8` inside every cube) sized to fit down to `RIGHT_PANE_MIN_WIDTH` (`220 px`).
  - Clicking any cube updates `draftTeam`'s `static_attributes` for the selected player immediately (soft-cap: temporary overflow is permitted).
- **Unified save, revert, dirty, and over-budget indicators (`EditorScreen.svelte`, `session.ts`):**
  - Remove the top toolbar "Скиллы" button.
  - Skill edits mark the editor dirty (`isDirty = true`) without invalidating the compiler check state ("Проверить").
  - When `overBudget` is true, disable the main "Сохранить" button with red error styling and a tooltip (`title`) showing the overflow message, and show a red over-budget indicator on the collapsed right panel rail (`«`) when the inspector is collapsed.
  - Keep "Отменить" enabled while `isDirty` (including when `overBudget`), reverting skills along with positions and code (re-running `checkTeam` only if code changed). "Назад" prompts confirmation when skills are edited.
- **BREAKING (internal API & modal removal) — full-stack cleanup of separate skills persistence:**
  - Remove `SkillsModal.svelte`, `SkillsModal.test.ts`, modal CSS rules (`.skills-modal*`, `.skills-axis-*`, `.skills-roster-*`, `.skills-editor-col`, `.skills-context-bar`, `.skills-detail-*`, `.skills-validation-msg`, `.skills-cancel-btn`), obsolete inspector/toolbar CSS rules (`.inspector-skill-bars`, `.inspector-skill-bar`, `.inspector-skill-bar.filled`, `.inspector-skills-actions`, `.inspector-edit-skills-btn`, `.editor-toolbar-skills-btn`), unused i18n keys (including `items[skillId].short`), `applySkillsSaved`, `getSkillTeamCost`, `buildSkillSegments`, `SkillSegment`, `SKILL_MIN`, and `SKILL_MAX`.
  - Remove `saveTeamSkills` / `PlayerSkillsUpdate` from `ynwa-app/src/api/`, `save_team_skills` / `PlayerSkillsUpdateDto` / `SaveTeamSkillsRequestDto` from `ynwa-app/src-tauri/`, `TeamService::save_team_skills` / `PlayerSkillsUpdate` from `ynwa-app-service`, `FsTeamStorage::save_team_skills` / `FsPlayerStaticUpdate` from `ynwa-repository`, and their unit/E2E mocks and tests.
  - Keep `get_skill_budget_rules` / `getSkillBudgetRules()` and `save_team` skill and budget validation intact.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `desktop-app`:
  - **Removed requirement:** `Team Skills Editor Modal` (replaced by inline editing in the right inspector).
  - **Modified requirement:** `Team Editor Player Skills Inspector` — adds inline budget bar, two-row interactive 10-cube skill rows, soft-cap overflow, unlimited-team display, and removal of the "Изменить" button.
    - Modified/added scenarios: updates `Skills inspector displays the selected player's 5 static attributes with 10-tier color bars and edit button` (inline budget bar and interactive cubes instead of read-only bars/edit button), `Switching active players on the pitch or via the set-piece taker slot updates the inspector header and skill values`, `Inspector skills accordion section toggles open and closed independently of the right panel collapse rail`; adds `Soft-cap skill editing updates team budget, blocks Save with red styling on overflow, and shows overflow indicator on collapsed rail` and `Unlimited team displays no-limit budget bar without blocking Save`.
  - **Modified requirement:** `Team Editor Shell Layout, Splitters, and Collapsible Inspector` — removes the top toolbar "Скиллы" button and adds the collapsed rail over-budget indicator.
    - Modified scenarios: `Top toolbar displays team name on the left and action controls with Back on the right`, `Right inspector panel collapses to a vertical rail and re-expands to its previous width`.
  - **Modified requirement:** `Team Editor Lifecycle, Button-Indicators, and Confirmation Modals` — integrates skill edits into unified `isDirty`, `saveTeam`, `applyRevert`, and `overBudget` Save-blocking behavior.
    - Modified scenarios: `Button-indicators reflect clean check, compiler errors with a bright red dot, code edits, position edits, save, and revert`, `Back exits immediately when clean, prompts when dirty, and discards stale in-flight responses`.
  - **Modified requirement:** `Async Team Load and Save Service` — removes `save_team_skills` while keeping `get_team`, `save_team` (with skill & budget validation), and `get_skill_budget_rules`.
    - Modified scenarios: `Rejecting invalid request payloads with invalid-input errors and storage failures with storage errors`; `Saving an edited team including uncompilable FootballScript drafts` covers persisting updated `static_attributes` within `skill_budget` via `save_team`.
  - **Modified requirement:** `IPC Team Editor Commands and Frontend API` — removes `save_team_skills` / `saveTeamSkills` while keeping `get_team`, `save_team`, `get_skill_budget_rules`, and `check_team`.
    - Modified scenarios: `Fetching skill budget rules and saving team skills through IPC commands` (updated to `get_skill_budget_rules` only), `Consuming team editor contracts exclusively through src/api/`.

## Impact

- `ynwa-repository`: remove `FsTeamStorage::save_team_skills`, `FsPlayerStaticUpdate`, and their unit tests.
- `ynwa-app-service`: remove `TeamService::save_team_skills`, `PlayerSkillsUpdate`, and their unit tests.
- `ynwa-app/src-tauri`: remove `save_team_skills` command, `PlayerSkillsUpdateDto`, `SaveTeamSkillsRequestDto`, and their unit tests.
- `ynwa-app`: delete `SkillsModal.svelte` & `SkillsModal.test.ts`; refactor `SkillsInspectorPane.svelte`, `EditorScreen.svelte`, `src/editor/session.ts`, `src/editor/skillsModel.ts`, `src/api/teams.ts`, `src/api/types.ts`, `src/i18n/ru.ts`, `src/styles/editor.css`, `e2e/tauri-mock.ts`, and unit/E2E tests.

