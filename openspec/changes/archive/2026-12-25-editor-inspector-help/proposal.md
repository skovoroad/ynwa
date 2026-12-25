# Proposal

## Why

Players writing FootballScript AI in the Team Editor frequently need to look up standard library globals, function parameter names, actions, `order by` keys, and language syntax. Currently that reference exists only as two repository Markdown files (`context/footballscript_stdlib_cheatsheet.md` and `context/footballscript_quick_guide.md`), unavailable inside the app. Exposing them as collapsible accordion sections in the right inspector panel keeps both the tactical pitch (player selector) and the code editor visible and editable while consulting the reference.

## What Changes

- Add two collapsible help sections to the right inspector accordion below `"Скиллы · #NN"`, in this exact order:
  1. **`Справка::Библиотека`** (standard library cheatsheet — globals, built-in functions, `decision:` actions, `order by` keys), collapsed by default.
  2. **`Справка::FootballScript`** (language quick guide — comments & literals, variables, operators, functions & globals, `if`/`for`, `decision:`, `block`/`use`), collapsed by default.
- Support independent **multi-open** toggling across all three inspector sections (`Скиллы · #NN`, `Справка::Библиотека`, `Справка::FootballScript`) within the shared vertical scroll of `.inspector-accordion`.
- Store both documents as typed, localized structured data under `ynwa-app/src/i18n/docs/` (`types.ts` + `ru.ts`, wired into `src/i18n/ru.ts`), preserving the full content of both source documents while reformatting wide multi-column tables into compact narrow-column indented lists (`220–280 px`+) with horizontally scrollable code blocks (`overflow-x: auto`).
- Keep the help UI clean and minimal (no search input, no per-snippet copy buttons, no toolbar help button), while enabling `user-select: text` inside the help bodies so users can select and copy identifiers or code snippets to the clipboard.
- Remove the superseded Markdown files `context/footballscript_stdlib_cheatsheet.md` and `context/footballscript_quick_guide.md` so the localized i18n data is the single source of truth.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `desktop-app`:
  - **Added requirement:** `Team Editor Inspector FootballScript Help` — defines the two collapsible help sections (`Справка::Библиотека` and `Справка::FootballScript`) below `Скиллы · #NN` in the right inspector, their default collapsed multi-open behavior, full localized structured content formatted for narrow columns with text selection enabled, and absence of extra search/copy controls.
    - Added spec scenarios (acceptance tests):
      - `Right inspector displays Library and FootballScript help sections collapsed by default below Skills`
      - `Expanding help sections renders full localized reference content with selectable text and multi-open toggling`
      - `Collapsing and re-expanding the right inspector rail preserves help section open state`
  - **Modified requirement:** `Team Editor Player Skills Inspector` — updates the right-pane accordion wording from single-section to multi-section alongside the FootballScript help sections (all 5 existing scenarios remain intact).
    - Modified spec scenario: `Skills inspector displays the selected player's 5 static attributes with 10-tier color bars and edit button` (updated to reflect the presence of the two collapsed help sections in the same right-pane accordion).

## Impact

- `ynwa-app`:
  - New `src/i18n/docs/types.ts` and `src/i18n/docs/ru.ts`, wired into `src/i18n/ru.ts`.
  - New `src/components/HelpInspectorSections.svelte` and `HelpInspectorSections.test.ts`, composed with `SkillsInspectorPane` inside the shared `.inspector-accordion` in `EditorScreen.svelte` (`SkillsInspectorPane.svelte` now renders only its skills section).
  - Styling in `src/styles/editor.css` for compact indented help entries, inline code, `<pre>` horizontal scroll, and `user-select: text`.
  - New tests in `src/i18n/docs/inlineText.test.ts` and `src/components/HelpInspectorSections.test.ts`; updated tests in `src/components/EditorScreen.test.ts` and `e2e/team-editor.spec.ts`.
- Repository docs: delete `context/footballscript_stdlib_cheatsheet.md` and `context/footballscript_quick_guide.md`.
- No backend, IPC, or npm dependency changes.

