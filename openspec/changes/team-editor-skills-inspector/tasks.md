# Tasks

## 1. Reusable Skills Domain Model (`ynwa-app/src/editor/skillsModel.ts`)

- [x] 1.1 Red: add unit tests in `ynwa-app/src/editor/skillsModel.test.ts` covering:
  - `SKILL_IDS` completeness (all 5 `PlayerStaticAttributes` keys in canonical order), `SKILL_TIERS` (`10..100` step `10`), and `SKILL_LEVEL_COLORS` (`10` colors, tier `50` matching `#10b981`)
  - parameterized `getSkillTierIndex` and `getSkillColor` across all 10 tier boundaries (`10`..`100`), intermediate values (`19`, `55`, `99`), and clamped/non-finite inputs (`0`, `-10`, `150`, `NaN`, `Infinity`, `-Infinity`)
  - parameterized `buildSkillSegments` across `0`, `10`, `50`, `85`, `100`, `105` asserting exact segment count (`10`), filled flags, and per-tier colors
  and confirm they fail with `npm --prefix ynwa-app test`
- [x] 1.2 Green: implement `ynwa-app/src/editor/skillsModel.ts` and verify `npm --prefix ynwa-app test` and `npm --prefix ynwa-app run check` pass

## 2. i18n and SkillsInspectorPane Component (`ynwa-app/src/components/`)

- [x] 2.1 Add `messages.editor.skills` (`sectionTitle` formatter and `items[skillId].name` for all 5 skills) to `ynwa-app/src/i18n/ru.ts` and verify `npm --prefix ynwa-app run check` and `npm --prefix ynwa-app test` pass
- [x] 2.2 Red: add component unit tests in `ynwa-app/src/components/SkillsInspectorPane.test.ts` covering:
  - rendering a single collapsible accordion section open by default with zero-padded `#NN` title (both single-digit `#01`/`#09` and two-digit `#10`/`#11`), all 5 skill rows in canonical order with localized names, 10 bars per row with exact filled counts and `--bar-color` / `--bar-val-color` styles, matching numeric values, and zero edit buttons or AI sections
  - updating `selectedPlayerNumber` updates the `#NN` title and all 5 skill values immediately (and handles unknown `selectedPlayerNumber` safely without throwing)
  - clicking the accordion header collapses and re-expands the 5 skill rows (`aria-expanded`), and switching players while collapsed updates `#NN` while keeping the section collapsed
  and confirm they fail with `npm --prefix ynwa-app test`
- [x] 2.3 Green: implement `ynwa-app/src/components/SkillsInspectorPane.svelte` and styles in `ynwa-app/src/styles/editor.css`, and verify `npm --prefix ynwa-app test` and `npm --prefix ynwa-app run check` pass

## 3. EditorScreen Integration (`ynwa-app/src/components/EditorScreen.svelte`)

- [x] 3.1 Red: update `ynwa-app/src/components/EditorScreen.test.ts` to assert that once loaded, `editor-right-body` renders `SkillsInspectorPane` by default for `#01`, selecting another player on the pitch or via the `"on_ball"` taker slot updates the skills inspector header and values, saving and reverting keep `SkillsInspectorPane` rendering the selected player, and collapsing/expanding the right panel hides and restores the skills inspector; confirm the new/updated tests fail with `npm --prefix ynwa-app test`
- [x] 3.2 Green: mount default `<SkillsInspectorPane>` inside `editor-right-body` in `ynwa-app/src/components/EditorScreen.svelte` (preserving optional `rightPane` snippet override), and verify `npm --prefix ynwa-app test` and `npm --prefix ynwa-app run check` pass

## 4. Playwright End-to-End Tests (`ynwa-app/e2e/`)

- [x] 4.1 Expand `ynwa-app/e2e/team-editor.spec.ts` to cover `#01` skills rendering in the right inspector with 5 rows and no edit/AI controls, selecting another player on the pitch and clicking the `"on_ball"` taker badge updating the inspector `#NN` header and values, toggling the skills accordion header open/closed, and collapsing/re-expanding the right panel via `»`/`«`, and verify `npm --prefix ynwa-app run test:e2e` passes

## 5. Cross-Workspace Verification

- [x] 5.1 Run full frontend verification (`npm --prefix ynwa-app run check`, `npm --prefix ynwa-app test`, `npm --prefix ynwa-app run test:e2e`, `npm --prefix ynwa-app run build`) and confirm all pass with zero warnings

