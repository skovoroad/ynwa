# Proposal

## Why

The Team Editor currently renders the left 2D tactical pitch pane and center code editor pane, while the right inspector panel body remains empty, leaving users without visibility into the selected player's static attributes while writing FootballScript handlers or adjusting positions. Implementing the read-only player skills inspector (Change 5 of `context/arch/team-editor-decomposition.md`) completes the first iteration of the Team Editor and establishes reusable skill scale, palette, and metadata primitives for the future Skills Editor modal.

## What Changes

- Add reusable skill domain primitives in `ynwa-app/src/editor/skillsModel.ts`:
  - Canonical 5-skill registry (`SKILL_IDS`: `speed_rate`, `reaction_rate`, `tackle_rate`, `shot_power`, `shot_accuracy` typed as `keyof PlayerStaticAttributes`).
  - Scale constants (`SKILL_MIN = 10`, `SKILL_MAX = 100`, `SKILL_STEP = 10`, `SKILL_TIERS`) and the 10-tier IDE color palette (`SKILL_LEVEL_COLORS`, where tier 5 / `50` matches `--ide-accent`).
  - Pure tier/color/segment helpers (`getSkillTierIndex`, `getSkillColor`, `buildSkillSegments`) reusable in both the read-only inspector bars and the future interactive skills modal.
- Add localized skill labels and inspector section copy under `messages.editor.skills` in `ynwa-app/src/i18n/ru.ts`.
- Implement `SkillsInspectorPane.svelte` and mount it as the default right panel content inside `EditorScreen.svelte` (preserving the optional `rightPane` snippet override for unit tests):
  - Single-section collapsible accordion tab **"Скиллы · `#NN`"** (expanded by default, no "Изменить" button and no AI assistant section).
  - Five read-only skill rows showing localized skill name, 10 color-coded level bars (filled up to the player's value), and color-matched numeric value, updating reactively whenever the selected player changes on the pitch or via the set-piece taker slot.
- Expand `ynwa-app/e2e/team-editor.spec.ts` to verify the skills inspector updates when switching players (including via the `"on_ball"` taker slot), toggles its accordion section open/closed, and collapses/re-expands cleanly with the right panel.
- Keep all Rust crates unchanged and defer skill editing, budgets (`400`/`3600`), and the skills modal to a later change.

## Capabilities

### New Capabilities
<!-- None; this change extends the existing desktop-app capability. -->

### Modified Capabilities
- `desktop-app`:
  - Modify requirement **Team Editor Shell Layout, Splitters, and Collapsible Inspector**:
    - Update *Top toolbar displays team name on the left and action controls with Back on the right* so the right pane renders the read-only skills inspector once loaded.
  - Add requirement **Team Editor Read-Only Player Skills Inspector** with scenarios:
    - *Skills inspector displays the selected player's 5 static attributes with 10-tier color bars and no edit or AI controls*
    - *Switching active players on the pitch or via the set-piece taker slot updates the inspector header and skill values*
    - *Inspector skills accordion section toggles open and closed independently of the right panel collapse rail*

## Impact

- `ynwa-app/src/editor/skillsModel.ts`, `skillsModel.test.ts`.
- `ynwa-app/src/components/SkillsInspectorPane.svelte`, `SkillsInspectorPane.test.ts`, `EditorScreen.svelte`, `EditorScreen.test.ts`.
- `ynwa-app/src/styles/editor.css`, `ynwa-app/src/i18n/ru.ts`.
- `ynwa-app/e2e/team-editor.spec.ts`.
- `openspec/specs/desktop-app/spec.md` (updated via delta spec upon sync/archive).

