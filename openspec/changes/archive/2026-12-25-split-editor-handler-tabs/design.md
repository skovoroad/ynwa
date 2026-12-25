# Design

## Context

`CodeEditorPane.svelte` currently renders a two-tab code editor (`activeTab: 'handlers' | 'preamble'`). The `"handlers"` tab iterates over all 7 entries of `HANDLERS` from `src/editor/codeModel.ts`, inserting a static `.handler-acc-group` divider before `i_have_set_piece`. `HANDLERS` already tags every entry with `group: 'play' | 'setpiece'`.

The center pane minimum width in `src/editor/layout.ts` is `CENTER_PANE_MIN_WIDTH = 260`. Placing the `#NN` player pill inside a tab button worked for two tabs, but with three tabs ("Игра", "Стандарты", "Преамбула"), duplicating or embedding `#NN` inside tab buttons would crowd the 260 px minimum width.

## Goals / Non-Goals

**Goals:**
- Split player handlers into two dedicated tabs — **"Игра"** (4 play handlers) and **"Стандарты"** (3 set-piece handlers) — alongside **"Преамбула"** (team preamble).
- Move the active player `#NN` pill outside the tab buttons to the right side of the tab bar, visible only on player-scoped tabs ("Игра" and "Стандарты").
- Preserve multi-open accordion state across tab switches and player switches, with all 4 play handlers open by default on "Игра" and all 3 set-piece handlers open by default on "Стандарты".
- Keep all changes localized to the frontend code editor pane (`CodeEditorPane.svelte`, `src/i18n/ru.ts`, `src/styles/editor.css`) and its tests, preserving existing abstraction boundaries.

**Non-Goals:**
- Manual per-handler height resizing inside the accordion.
- Automatic tab or handler switching triggered by pitch mode selection.
- Tab-level compiler error indicators (the toolbar "Проверить" red dot, handler `!` badges, pitch error markers, and the compiler errors panel remain the sole error indicators).
- Backend, IPC, or `codeModel.ts` data-shape changes.

## Decisions

### 1. Three-tab state and filtered handler lists
- **Decision:** Change `activeTab` in `CodeEditorPane.svelte` from `'handlers' | 'preamble'` to `'play' | 'setpiece' | 'preamble'`, defaulting to `'play'`. Derive `visibleHandlers` by filtering `HANDLERS` on `handler.group === activeTab` when `activeTab !== 'preamble'`.
- **Rationale:** `HANDLERS` in `src/editor/codeModel.ts` already carries `group: 'play' | 'setpiece'`. Filtering directly avoids duplicating handler lists or adding redundant helper abstractions.
- **Alternative considered:** Separate `playHandlers` and `setPieceHandlers` constants in `codeModel.ts` — unnecessary because `HANDLERS` is already the single canonical ordered list and filtering 7 items is trivial.

### 2. Shared `openHandlers` state with all sections open by default
- **Decision:** Initialize `openHandlers` to all 7 handler IDs (`HANDLERS.map((handler) => handler.id)`). Keep a single `HandlerId[]` array across both handler tabs.
- **Rationale:** Because handler IDs are disjoint between `'play'` and `'setpiece'`, one array cleanly remembers which sections are open in each tab when switching back and forth, while starting with every play and set-piece section open on both tabs so no handler is hidden behind an extra click.

### 3. External right-aligned player pill `#NN`
- **Decision:** Render `<span class="tab-player-pill" data-testid="code-player-pill">{playerPill}</span>` as a direct child of the tab bar container, outside `<div role="tablist">` (or aligned to the right via `margin-left: auto` inside the tab bar header) and only when `activeTab !== 'preamble'`.
- **Rationale:**
  - Keeps `role="tablist"` clean (only the 3 `role="tab"` buttons inside the tablist) and avoids duplicating `#NN` across two tab buttons.
  - Prevents tab button widths from shifting when toggling between player tabs and "Преамбула".
  - With compact tab padding (`padding: 0 10px`) and short labels ("Игра", "Стандарты", "Преамбула"), all 3 tabs plus `#01` fit comfortably within `CENTER_PANE_MIN_WIDTH = 260`.

### 4. Stable test identifiers and i18n keys
- **Decision:**
  - Replace `data-testid="code-tab-handlers"` with `data-testid="code-tab-play"` and add `data-testid="code-tab-setpiece"`, keeping `data-testid="code-tab-preamble"` and `data-testid="code-player-pill"`.
  - Remove `data-testid="handler-group-setpiece"` and unused `.handler-acc-group` CSS rule.
  - Replace `messages.editor.code.handlersTab` and `messages.editor.code.setPieceGroup` in `src/i18n/ru.ts` with `playTab: 'Игра'` and `setPiecesTab: 'Стандарты'` (no legacy aliases).

## Risks / Trade-offs

- **Error discoverability across tabs:** When a compiler error exists in a set-piece handler while the user is on the "Игра" tab, there is no error badge on the "Стандарты" tab button. *Mitigation:* Accepted by design — compilation is on-demand, and the "Проверить" red dot plus the auto-expanded "Ошибки компиляции" panel explicitly report the exact player and handler name.
- **Narrow center pane:** At `260 px` minimum width, three tabs plus `#NN` leave tight horizontal spacing. *Mitigation:* Short tab labels ("Игра", "Стандарты", "Преамбула"), compact horizontal padding (`0 10px`), and `white-space: nowrap` keep the tab bar on a single line without clipping.

## Test strategy

All frontend tests follow project rule 13 (locale-independent `data-testid`/role queries, i18n dictionary references, structural negative assertions, deterministic execution):

- **Component unit tests (`ynwa-app/src/components/CodeEditorPane.test.ts`):**
  - *Three-tab bar & player pill placement:* Verify `code-tabbar` exposes 3 `role="tab"` buttons (`code-tab-play`, `code-tab-setpiece`, `code-tab-preamble`) with labels from `messages.editor.code`, no tab-level error badges, `code-player-pill` rendered outside the tab buttons on "Игра" and "Стандарты", updated on player switch, and absent on "Преамбула". Traces to `Team Editor Code Pane and Compiler Errors Panel` (scenario 1).
  - *Play tab default & accordion behavior:* Verify "Игра" renders only the 4 play handlers in order, no `handler-group-setpiece`, all 4 play handlers open by default, first-line previews, multi-open toggling, and no per-handler resizers. Traces to scenario 1.
  - *Set Pieces tab default & persistence across tab switches:* Verify "Стандарты" renders only the 3 set-piece handlers in order with all 3 set-piece handlers open by default; verify toggling handlers on one tab and switching tabs preserves open state in both tabs. Traces to scenario 1.
  - *Editing & error badges across both handler tabs:* Verify editing a set-piece handler on "Стандарты" calls `onCodeChange` with updated handler source and updates preview; verify `!` error badges appear on affected handlers in both "Игра" and "Стандарты" while tab buttons themselves carry no error badges. Traces to scenarios 2 and 3.
- **Editor integration tests (`ynwa-app/src/components/EditorScreen.test.ts`):**
  - Update existing `code-tab-handlers` clicks to `code-tab-play` and verify switching across `code-tab-play`, `code-tab-setpiece`, and `code-tab-preamble` works with save/revert/check flows. Traces to scenarios 1, 2, 5.
- **E2E tests (`ynwa-app/e2e/team-editor.spec.ts`):**
  - Update `code-tab-handlers` references to `code-tab-play`, verify `code-tab-setpiece` displays set-piece handlers and updates on player selection, and verify `code-player-pill` visibility across all 3 tabs. Traces to scenario 1.

