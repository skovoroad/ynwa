# Design

## Context

See `proposal.md` for motivation and scope, and `context/arch/team-editor-decomposition.md` for the multi-change plan. Currently:
- `EditorScreen.svelte` renders `<TacticalPitchPane>` in the left pane, leaves the center and right panes empty unless optional snippet props are provided, and already owns `session` (`savedTeam`, `draftTeam`, `isDirty`, `checkState`, `diagnostics`), `selectedPlayerNumber`, `handleCodeChange`, `runCheck`, `handleSave`, and `confirmRevert` (which calls `runCheck()` whenever `hasCodeChanged` is true).
- `CheckTeamResult` (`src/api/types.ts`) carries `errors: CheckDiagnostic[]` and `warnings: CheckDiagnostic[]`, where each `CheckDiagnostic` has `{ location: { scope: 'preamble' } | { scope: 'handler', player, handler }, severity, line, col, message }`.
- `context/prototypes/index.html` and `context/prototypes/css/editor.css` provide the IDE visual styling for the center tabbar, multi-open handler accordion, preamble textarea, horizontal splitter, and collapsible compiler errors panel.

## Goals / Non-Goals

**Goals:**
- Keep code-editor metadata, immutable team-code updates, preview extraction, per-player handler error indexing, and diagnostic text formatting in a pure TypeScript module (`src/editor/codeModel.ts`), and vertical errors-panel height clamping in `src/editor/layout.ts`.
- Render `CodeEditorPane.svelte` as the default center pane inside `EditorScreen.svelte` while preserving the optional `centerPane` snippet override for existing shell unit tests.
- Follow all agreed scope reductions from `team-editor-decomposition.md`: no "Панель" toggle, no line-count labels, no hotkey hints (`Ctrl+1`/`Ctrl+2`), no `?` help buttons, no per-handler height resizers, and no click-to-jump on errors.

**Non-Goals:**
- Right inspector skills panel content (Change 5).
- Diagnostic message localization (compiler `Display` text is appended as-is after the localized location prefix).
- Syntax highlighting, autocomplete, or keyboard shortcuts.
- Any Rust backend changes.

## Decisions

### 1. Pure code-editor model (`src/editor/codeModel.ts`)

- **Decision:** Define a data-driven `HANDLERS` registry (7 entries in display order: 4 `'play'` handlers followed by 3 `'setpiece'` handlers) and pure helpers:
  - `updatePlayerHandler(team, playerNumber, handlerId, source): TeamDetails` — returns a cloned `TeamDetails` (reusing `cloneTeam` from `src/editor/session.ts`) with the updated handler text, or returns `team` unchanged if identical or player not found.
  - `updateTeamPreamble(team, preamble): TeamDetails` — returns a cloned `TeamDetails` with the updated preamble, or returns `team` unchanged if identical.
  - `getHandlerPreview(source, emptyLabel): string` — returns the trimmed first non-empty line of `source`, or `emptyLabel` (`"(пусто)"`) if all lines are blank.
  - `getErrorHandlersForPlayer(diagnostics, playerNumber): ReadonlySet<HandlerId>` — collects handler IDs from `diagnostics.errors` matching `{ scope: 'handler', player: playerNumber }` (ignoring preamble errors and warnings).
  - `formatDiagnosticText(diagnostic, labels): string` — formats a localized location prefix (from the active `src/i18n/` dictionary) + raw compiler message:
    - preamble: `${labels.preamble} · ${labels.line(diagnostic.line)}: ${diagnostic.message}`
    - handler: `${labels.player(player)} · ${labels.handlers[handler]} · ${labels.line(diagnostic.line)}: ${diagnostic.message}`
- **Rationale:** Keeps all formatting, immutability, and error-lookup logic pure and exhaustively unit-testable in `vitest`.

### 2. Vertical errors-panel height clamping (`src/editor/layout.ts`)

- **Decision:** Add `ERRORS_PANE_DEFAULT_HEIGHT = 150`, `ERRORS_PANE_MIN_HEIGHT = 90`, `ERRORS_PANE_MAX_HEIGHT = 320`, `CODE_AREA_MIN_HEIGHT = 120`, and `clampErrorsPaneHeight(centerHeight, desiredHeight): number` to `src/editor/layout.ts`.
  - Ensures the errors panel stays within `[min, max]` while guaranteeing the code area above retains at least `CODE_AREA_MIN_HEIGHT` (accounting for the horizontal splitter height) and never produces `NaN` or negative heights on tiny/zero containers.
- **Rationale:** Matches the existing pure clamping pattern used for the left/right vertical splitters.

### 3. `CodeEditorPane.svelte` state and auto-expand behavior

- **Decision:**
  - Local UI state inside `CodeEditorPane.svelte`:
    - `activeTab: 'handlers' | 'preamble'` (default `'handlers'`).
    - `openHandlers: HandlerId[]` (default `['i_have_ball']`; clicking a handler header toggles membership, allowing 0..7 open sections simultaneously).
    - `errorsOpen: boolean` (default `false`); tracks the last `CheckTeamResult` object reference (`lastDiagnostics`) via `$effect` so whenever a **new** `diagnostics` result arrives with `diagnostics.errors.length > 0`, `errorsOpen` automatically flips to `true`. Manual collapse/expand via the errors header remains respected until a subsequent check returns errors.
    - `errorsHeight: number` (default `ERRORS_PANE_DEFAULT_HEIGHT`, resized via pointer drag on the horizontal splitter only when `errorsOpen === true`, clamped via `clampErrorsPaneHeight`).
  - Pass `diagnostics` and `checkState` through `EditorPaneContext` in `src/editor/session.ts` and `EditorScreen.svelte` so `CodeEditorPane` renders errors, warnings, header status badge (`✓` / `!` / `•`), and handler `!` badges directly from `session`.
- **Rationale:** Tracking `lastDiagnostics` reference guarantees auto-expand fires on every fresh failing check (initial load or manual "Проверить") without fighting the user when they manually collapse the panel.

### 4. Preserving `EditorScreen` snippet testability

- **Decision:** In `EditorScreen.svelte`, render `<CodeEditorPane ... />` inside `editor-center-pane` whenever `paneContext` is present and no custom `centerPane` snippet prop is passed (identical to how `TacticalPitchPane` is mounted in `editor-left-pane`).
- **Rationale:** Existing `EditorScreen.test.ts` snippet-harness tests keep working while new default-pane tests verify live code editing, checking, reverting, and saving through `CodeEditorPane`.

## Risks / Trade-offs

- **Existing `EditorScreen.test.ts` assertion on empty center pane** → One layout test currently asserts `editor-center-pane` is empty; it will be updated to assert that `editor-center-pane` renders `CodeEditorPane` once loaded while `editor-right-body` remains empty.
- **No click-to-jump on diagnostics** → Diagnostic items render as non-interactive `<div>` elements (`data-testid="code-error-item"` / `data-testid="code-warning-item"`) rather than `<button>` elements, keeping semantics honest.

## Test strategy

All tests trace directly to the modified and added scenarios in `specs/desktop-app/spec.md`:

- **Pure code model (`ynwa-app/src/editor/codeModel.test.ts`):**
  - `HANDLERS` completeness: exact 7 `HandlerId` entries ordered as 4 `'play'` + 3 `'setpiece'`.
  - Parameterized `updatePlayerHandler` across all 7 `HandlerId`s (immutable update, no-op when unchanged, no-op for unknown player) and `updateTeamPreamble` (immutable update, no-op when unchanged) → traces to *Editing handler or preamble code updates the draft, activates Check, Save, and Revert, and clears any red error dot*.
  - Parameterized `getHandlerPreview` (single line, leading blank lines, whitespace-only, empty string → `emptyLabel`).
  - `getErrorHandlersForPlayer` (returns only handler errors for target player; excludes other players, preamble errors, warnings, and `null` diagnostics).
  - Parameterized `formatDiagnosticText` across preamble error, preamble warning, and handler error/warning for all 7 `HandlerId`s (checking zero-padded player number `#01`..`#11`, localized handler label from `labels`, 1-based line, and appended compiler message) → traces to *Compiler errors auto-expand the errors panel, mark affected handlers and pitch markers, and display formatted text diagnostics*.
- **Vertical errors-panel clamping (`ynwa-app/src/editor/layout.test.ts`):**
  - Parameterized `clampErrorsPaneHeight` across tall, medium, short, and zero/NaN center heights, verifying min (`90`), max (`320`), and code-area minimum (`120`) preservation → traces to *Errors panel toggles open/closed and resizes within clamped vertical bounds via its horizontal splitter*.
- **Component tests (`ynwa-app/src/components/CodeEditorPane.test.ts`, `EditorScreen.test.ts`):**
  - Tabs & clutter check: "Обработчики" shows `#NN` pill, 4 play + 3 set-piece handlers with `Стандарты` group header, `i_have_ball` open by default; switching tabs shows preamble textarea; zero line-count labels, hotkey hints, panel toggle, `?` help buttons, or handler resizers → traces to *Switching between Handlers and Preamble tabs displays the selected player's 7 handlers and the team preamble without prototype-only clutter*.
  - Multi-open accordion toggling, switching `selectedPlayerNumber` updates `#NN` pill and textarea values, typing in handler or preamble emits updated `TeamDetails` and updates first-line preview → traces to *Editing handler or preamble code updates the draft, activates Check, Save, and Revert, and clears any red error dot*.
  - Diagnostics & errors panel: collapsed by default when clean (shows clean empty state when opened); auto-expands when new `diagnostics` arrives with errors; renders formatted errors and warnings as non-interactive items; marks affected handlers with `!` badge; manual collapse stays collapsed until a new failing check arrives → traces to *Compiler errors auto-expand the errors panel, mark affected handlers and pitch markers, and display formatted text diagnostics*.
  - Horizontal splitter pointer drag (`pointerdown` → `pointermove` → `pointerup`/`pointercancel`) resizes errors panel within clamped bounds when open and is a no-op when collapsed → traces to *Errors panel toggles open/closed and resizes within clamped vertical bounds via its horizontal splitter*.
  - `EditorScreen.test.ts`: default `centerPane` renders `CodeEditorPane` (while `editor-right-body` remains empty); typing in a handler or preamble activates "Проверить", "Сохранить", "Отменить" and clears the red dot; clicking "Проверить" updates error badges on both handlers and pitch markers and expands the errors panel; clicking "Сохранить" persists edited code without re-checking; confirming "Отменить" restores code and re-runs `checkTeam` → traces to *Saving and reverting code edits persist or restore handlers and preamble, with Revert re-running compilation check* and modified layout scenario.
- **Playwright E2E tests (`ynwa-app/e2e/team-editor.spec.ts`):**
  - Selecting a player on the pitch updates `#NN` in "Обработчики", editing a handler and preamble enables Check/Save/Revert, clicking "Проверить" with errors expands the errors panel and shows the `!` handler badge and red toolbar dot, fixing & re-checking clears errors, dragging the horizontal errors splitter clamps height, confirming "Отменить" restores saved code and re-runs `check_team`, and clicking "Сохранить" sends the updated code in `save_team`.

