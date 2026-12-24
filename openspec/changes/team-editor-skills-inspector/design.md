# Design

## Context

See `proposal.md` for motivation and scope, and `context/arch/team-editor-decomposition.md` for the multi-change plan. Currently:
- `EditorScreen.svelte` renders `<TacticalPitchPane>` in the left pane, `<CodeEditorPane>` in the center pane, and leaves `editor-right-body` empty unless an optional `rightPane` snippet prop is provided.
- `EditorPaneContext` (`src/editor/session.ts`) already exposes `team` (with `static_attributes` for all 11 players) and `selectedPlayerNumber`.
- `context/prototypes/js/config.js` and `context/prototypes/css/editor.css` define the 5-skill order, the 10-tier color palette (`SKILL_LEVEL_COLORS`, where tier 5 / `50` matches `--ide-accent`), and the slim read-only bar styling.

## Goals / Non-Goals

**Goals:**
- Extract reusable, UI-agnostic skill primitives in `src/editor/skillsModel.ts` (canonical 5-skill order, scale constants `10..100` step `10`, 10-tier palette `SKILL_LEVEL_COLORS`, and tier/color/segment helpers) so the future interactive Skills Editor modal reuses the exact same rules and palette.
- Mount `SkillsInspectorPane.svelte` as the default right panel body inside `EditorScreen.svelte` while preserving the optional `rightPane` snippet override for existing shell tests.
- Keep the inspector strictly read-only with a single collapsible "Скиллы · `#NN`" accordion section (no "Изменить" button, no AI section, no top "Инспектор" heading).

**Non-Goals:**
- Interactive skill editing, skill budgets (`400`/`3600`), or the Skills Editor modal (deferred to a separate change).
- AI assistant dialog or placeholder UI.
- Any Rust backend changes.

## Decisions

### 1. Reusable skill domain module (`src/editor/skillsModel.ts`)

- **Decision:** Create `ynwa-app/src/editor/skillsModel.ts` exporting:
  - `SkillId = keyof PlayerStaticAttributes` and `SKILL_IDS: readonly SkillId[] = ['speed_rate', 'reaction_rate', 'tackle_rate', 'shot_power', 'shot_accuracy']`.
  - `SKILL_MIN = 10`, `SKILL_MAX = 100`, `SKILL_STEP = 10`, `SKILL_TIERS = [10, 20, 30, 40, 50, 60, 70, 80, 90, 100] as const`.
  - `SKILL_LEVEL_COLORS: readonly string[]` (the 10 prototype IDE colors from `#475569` at `10` through `#10b981` at `50` to `#f43f5e` at `100`).
  - `getSkillTierIndex(value: number): number` — clamps `Math.floor(value / SKILL_STEP) - 1` into `0..9` (handling non-finite or out-of-range inputs safely).
  - `getSkillColor(value: number): string` — returns `SKILL_LEVEL_COLORS[getSkillTierIndex(value)]`.
  - `buildSkillSegments(value: number): SkillSegment[]` — returns 10 `{ tier: number; filled: boolean; color: string }` items (`filled = value >= tier`).
- **Rationale:** Gives both this read-only inspector and the upcoming Skills Editor modal a single source of truth for skill ordering, scale bounds, tier calculation, and color palette, without prematurely coupling read-only bars and interactive budget-aware cubes into one complex Svelte component.

### 2. Extensible i18n dictionary structure (`src/i18n/ru.ts`)

- **Decision:** Add `messages.editor.skills` with `sectionTitle: (playerNumber: number) => string` (e.g., `Скиллы · #01`) and `items: Record<SkillId, { name: string }>` containing localized names for all 5 skills.
- **Rationale:** Future skill-editing work can add `short` and `desc` fields directly onto `items[skillId]` without breaking existing inspector references.

### 3. `SkillsInspectorPane.svelte` and `EditorScreen` integration

- **Decision:**
  - `SkillsInspectorPane.svelte` accepts `{ team, selectedPlayerNumber }`, derives the selected player (`team.players.find(p => p.number === selectedPlayerNumber)`), and renders a single collapsible accordion section (open by default, toggled via its header `<button>` with `aria-expanded`).
  - Inside the section body, renders the 5 skill rows (`data-testid="inspector-skill-row-<skillId>"`), each with localized name, 10 `<span>` bars (`data-testid="inspector-skill-bar"`, `class:filled`, `--bar-color`), and numeric value (`data-testid="inspector-skill-val-<skillId>"`, `--bar-val-color`).
  - In `EditorScreen.svelte`, render `<SkillsInspectorPane team={paneContext.team} selectedPlayerNumber={paneContext.selectedPlayerNumber} />` inside `editor-right-body` whenever `paneContext` is present and no custom `rightPane` snippet prop is passed.
- **Rationale:** Mirrors the exact slot pattern used for `TacticalPitchPane` and `CodeEditorPane`, keeping existing `EditorScreen.test.ts` snippet harnesses working.

## Risks / Trade-offs

- **Existing `EditorScreen.test.ts` assertion on empty `editor-right-body`** → One layout test currently asserts `editor-right-body` is empty; it will be updated to assert that `editor-right-body` renders `SkillsInspectorPane` once loaded.
- **Accordion open state across right-panel collapse/expand** → Because `EditorScreen.svelte` unmounts `editor-right-body` when `rightPanelOpen` is `false` (via `{#if rightPanelOpen}`), re-expanding mounts `SkillsInspectorPane` in its default open state, which is clean and expected.

## Test strategy

All tests trace directly to the modified and added scenarios in `specs/desktop-app/spec.md`:

- **Pure skills model (`ynwa-app/src/editor/skillsModel.test.ts`):**
  - `SKILL_IDS` completeness (all 5 `PlayerStaticAttributes` keys in canonical order), `SKILL_TIERS` (`10..100` step `10`), and `SKILL_LEVEL_COLORS` length (`10`, tier `50` = `#10b981`).
  - Parameterized `getSkillTierIndex` and `getSkillColor` across every tier boundary (`10`, `20`, ..., `100`), intermediate values (`19`, `55`, `99`), and clamped/non-finite edge values (`0`, `-10`, `150`, `NaN`, `Infinity`, `-Infinity`).
  - Parameterized `buildSkillSegments` across `0`, `10`, `50`, `85`, `100`, `105` verifying exact segment count (`10`), filled count, and per-tier palette colors → traces to *Skills inspector displays the selected player's 5 static attributes with 10-tier color bars and no edit or AI controls*.
- **Component tests (`ynwa-app/src/components/SkillsInspectorPane.test.ts`, `EditorScreen.test.ts`):**
  - Renders single accordion section open by default with zero-padded `#NN` title (verifying both single-digit `#01`/`#09` and two-digit `#10`/`#11` formatting), all 5 skill rows in canonical order with localized names, exact filled-bar counts and color CSS variables, and matching numeric values; asserts zero edit buttons and zero AI sections → traces to *Skills inspector displays the selected player's 5 static attributes with 10-tier color bars and no edit or AI controls*.
  - Updating `selectedPlayerNumber` updates the `#NN` title and all 5 skill rows/values immediately; clicking the accordion header collapses and re-expands the skill rows (`aria-expanded`); switching players while collapsed updates `#NN` while keeping the section collapsed; unknown `selectedPlayerNumber` (not in `team.players`) renders safely without throwing → traces to *Switching active players on the pitch or via the set-piece taker slot updates the inspector header and skill values* and *Inspector skills accordion section toggles open and closed independently of the right panel collapse rail*.
  - Updated `EditorScreen.test.ts`: default `rightPane` renders `SkillsInspectorPane` once loaded; selecting a player on the pitch or via the `"on_ball"` taker slot updates `SkillsInspectorPane` header and values; saving and reverting keep `SkillsInspectorPane` rendering the selected player; collapsing/expanding the right panel hides and restores `SkillsInspectorPane`.
- **Playwright E2E tests (`ynwa-app/e2e/team-editor.spec.ts`):**
  - Opening the editor displays `#01` skills in the right inspector with 5 rows and no edit/AI controls; selecting another player on the pitch and clicking the `"on_ball"` taker badge updates the inspector `#NN` title and values; toggling the skills accordion header collapses/expands the rows; collapsing/expanding the right panel via `»`/`«` hides and restores the inspector cleanly.

