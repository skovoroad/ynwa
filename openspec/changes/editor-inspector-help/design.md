# Design

## Context

The Team Editor right pane currently renders a single `.inspector-accordion` container via `SkillsInspectorPane.svelte` (width `280 px` default, `220 px` min, `44%` max, collapsible to a `34 px` rail). The two FootballScript reference documents (`context/footballscript_stdlib_cheatsheet.md` and `context/footballscript_quick_guide.md`) use 2–4 column Markdown tables and fenced code blocks. Because the app has no Markdown dependency and all UI copy is localized via typed modules under `ynwa-app/src/i18n/`, storing the reformatted help content as typed i18n data rendered with native Svelte markup keeps zero external dependencies, guarantees locale completeness at compile time, and formats cleanly down to `220 px` width.

## Goals / Non-Goals

**Goals:**
- Render `"Справка::Библиотека"` and `"Справка::FootballScript"` as collapsible multi-open sections inside the right inspector accordion below `"Скиллы · #NN"`, both collapsed by default.
- Preserve 100% of the technical information from both source Markdown documents, reformatted into compact narrow-column blocks/indented item lists (no horizontal table overflow at `220–280 px`).
- Support `user-select: text` inside help bodies and `overflow-x: auto` on `<pre>` code blocks so users can select and copy identifiers or code examples to the clipboard.
- Keep documentation cleanly localized in a dedicated typed module (`src/i18n/docs/types.ts` + `src/i18n/docs/ru.ts`, exposed via `messages.editor.help`).
- Preserve open/collapsed state of help sections when the right inspector panel is collapsed (`»`) and re-expanded (`«`).
- Delete `context/footballscript_stdlib_cheatsheet.md` and `context/footballscript_quick_guide.md` once migrated.

**Non-Goals:**
- Adding a Markdown parser dependency (`marked`, etc.).
- Adding search/filter inputs, anchor navigation bars, or per-snippet copy buttons.
- Adding a toolbar "Справка" button or modal/drawer overlay.

## Decisions

### 1. Typed localized doc schema in `src/i18n/docs/`
- **Decision:** Define a compact discriminated-union content schema in `ynwa-app/src/i18n/docs/types.ts` and author the Russian content in `ynwa-app/src/i18n/docs/ru.ts`, referenced from `messages.editor.help` in `src/i18n/ru.ts`:
  - `HelpSectionId = 'stdlib' | 'language'`
  - `HelpDocument`: `{ id: HelpSectionId; title: string; intro?: string; groups: readonly HelpGroup[] }`
  - `HelpGroup`: `{ title: string; intro?: string; blocks: readonly HelpBlock[] }`
  - `HelpBlock` discriminated union:
    - `{ kind: 'heading'; text: string }` (sub-group heading, e.g., "Позиции (`position`)", "Расстояние и относительное положение")
    - `{ kind: 'paragraph'; text: string }` (short note/explanation)
    - `{ kind: 'bullets'; items: readonly string[] }` (bullet list with inline backtick code spans rendered via a tiny pure helper)
    - `{ kind: 'entries'; items: readonly HelpEntry[] }` where `HelpEntry = { signature: string; meta?: string; description: string }` (compact indented item replacing 2–4 column tables: monospace `signature`, optional `meta` for argument type/operator priority, and `description` indented further below; built-in functions omit redundant return-type lines)
    - `{ kind: 'code'; code: string }` (monospace `<pre><code>` block with `overflow-x: auto`)
- **Rationale:** Covers every structural element of both source documents cleanly without raw `{@html ...}` injection, enforces complete translation of any future locale via TypeScript, and makes round-trip conversion to Markdown trivial if ever needed.
- **Inline code formatting:** A small pure helper `parseInlineSegments(text: string)` splits backtick-delimited `` `code` `` and `**bold**` spans into typed tokens (`'text' | 'code' | 'strong'`) rendered safely with Svelte `{#each}` — zero `{@html}` and easy to unit test.

### 2. Clean separation of Skills and Help inside the right inspector accordion
- **Decision:** Keep `SkillsInspectorPane.svelte` focused on skills editing (rendering its `<section class="inspector-sec inspector-sec-skills">` inside or as a child of `.inspector-accordion`), and create a dedicated `HelpInspectorSections.svelte` component that renders the `<section class="inspector-sec inspector-sec-help">` items for `['stdlib', 'language']`. Place the shared `.inspector-accordion` wrapper in `EditorScreen.svelte` (or a thin wrapper) so both components share one vertical scroll container cleanly without coupling skills logic to documentation rendering.
- **Rationale:** Respects single-responsibility module boundaries: `SkillsInspectorPane` remains testable in isolation without needing help fixtures, and `HelpInspectorSections` is testable in isolation against `messages.editor.help`.

### 3. Preserving help section open state across right-panel collapse
- **Decision:** Hold `openHelpIds = $state<HelpSectionId[]>([])` in `EditorScreen.svelte` (default empty — both collapsed) and pass `openIds` + `onToggle` to `HelpInspectorSections.svelte` (with optional internal fallback state when rendered standalone in unit tests).
- **Rationale:** Because `EditorScreen.svelte` unmounts the right panel body when `!rightPanelOpen`, lifting `openHelpIds` to `EditorScreen.svelte` guarantees that collapsing (`»`) and re-expanding (`«`) the right rail preserves whichever help sections the user had open.

### 4. Stable `data-testid` contract and narrow-pane CSS
- **Decision:**
  - `data-testid="inspector-help-section-${doc.id}"`, `data-testid="inspector-help-header-${doc.id}"`, `data-testid="inspector-help-body-${doc.id}"`.
  - Apply `user-select: text` on `.inspector-help-body` (and descendants), `overflow-x: auto` on `.inspector-help-code`, and `overflow-wrap: anywhere` / `word-break: break-word` on signatures/descriptions so nothing causes horizontal overflow on the right pane at `220 px`.
  - Use a subtle distinct accent border on `.inspector-sec-help .inspector-sec-header` (or neutral hairline + chevron matching `.inspector-sec-header`) to fit seamlessly with `.inspector-sec-skills`.

## Risks / Trade-offs

- **Content drift from source docs:** Deleting `context/footballscript_stdlib_cheatsheet.md` and `context/footballscript_quick_guide.md` removes any duplicate copy, making `src/i18n/docs/ru.ts` the single source of truth. *Mitigation:* Verify every global, function, action, `order by` key, operator, and code example from both Markdown files is present in `src/i18n/docs/ru.ts` and covered by structural data tests.
- **Long code lines at `220 px`:** Code blocks like `where is_free(player = p) and is_ahead(pos = p, of = my_position)` exceed `220 px`. *Mitigation:* Give `.inspector-help-code` `overflow-x: auto` so only the code block scrolls horizontally while prose and indented entries wrap cleanly.

## Test strategy

All frontend tests follow project rule 13 (stable `data-testid`/role locators, i18n dictionary references, structural negative assertions, deterministic execution) with full coverage of new code paths:

- **Inline segment parser & docs integrity unit tests (`ynwa-app/src/i18n/docs/inlineText.test.ts`):**
  - Parameterized tests for `parseInlineSegments`: plain text, single/multiple `` `code` `` spans, `**strong**` spans, mixed code and bold, unclosed backticks/asterisks falling back to plain text, empty string.
  - Structural completeness test on `ruHelpDocs`: verifies exact order `['stdlib', 'language']`, non-empty titles/groups/blocks, and presence of all documented stdlib identifiers (globals, functions, `decision:` actions, `order by` keys) and language guide sections. Traces to `Team Editor Inspector FootballScript Help`.
- **Component unit tests (`ynwa-app/src/components/HelpInspectorSections.test.ts`):**
  - Renders `"Справка::Библиотека"` first and `"Справка::FootballScript"` second, both collapsed by default (`aria-expanded="false"`, bodies absent), with no search inputs or extra buttons (only the 2 accordion header buttons).
  - Clicking each header toggles its body open/closed independently (multi-open); expanding renders all groups, headings, paragraphs, bullets, indented entries (signature, optional meta, description), and `<pre><code>` blocks from `messages.editor.help`.
  - Controlled mode (`openIds` + `onToggle`) invokes `onToggle(id)` and reflects external `openIds` updates. Traces to `Team Editor Inspector FootballScript Help` (scenarios 1 & 2).
- **Editor integration tests (`ynwa-app/src/components/EditorScreen.test.ts`):**
  - Right inspector accordion renders 3 sections in exact order: `"Скиллы · #01"` (open), `"Справка::Библиотека"` (collapsed), `"Справка::FootballScript"` (collapsed); top toolbar still has only 4 buttons (no help button).
  - Toggling skills and both help sections works independently (multi-open); switching players updates `"Скиллы · #NN"` without closing open help sections.
  - Collapsing the right panel (`»`) and re-expanding (`«`) preserves open help sections. Traces to `Team Editor Inspector FootballScript Help` (scenarios 1, 2, 3) and `Team Editor Player Skills Inspector`.
- **E2E tests (`ynwa-app/e2e/team-editor.spec.ts`):**
  - Verify all 3 right-inspector sections appear in order (`Скиллы · #01` open, both help sections collapsed), expanding both help sections renders localized reference content with selectable text (`user-select: text`), and collapsing/re-expanding the right inspector rail preserves open help sections. Traces to `Team Editor Inspector FootballScript Help`.

