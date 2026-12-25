# Proposal

## Why

In the Team Editor center pane, all 7 player handlers are currently stacked in a single "Обработчики" tab (4 play handlers plus a "Стандарты" group header and 3 set-piece handlers). Set-piece handlers are semantically distinct and edited far less frequently than regular play handlers, yet their headers permanently occupy vertical space and clutter the main handler accordion. Separating set-piece handlers into their own tab frees vertical space for active play-handler editing and aligns the tab bar with the three distinct code scopes: regular play, set pieces, and team preamble.

## What Changes

- Replace the two-tab code editor bar ("Обработчики" with inline `#NN` pill, "Преамбула") with a three-tab bar: **"Игра"** (play handlers), **"Стандарты"** (set-piece handlers), and **"Преамбула"** (team preamble).
- Move the active player `#NN` pill out of the tab buttons to the right side of the tab bar so all three tabs fit cleanly even at `CENTER_PANE_MIN_WIDTH` (`260 px`) without duplicating `#NN` or shifting tab widths; display the `#NN` pill only when a player-scoped tab ("Игра" or "Стандарты") is active (hide it on the team-scoped "Преамбула" tab).
- Render only the 4 play handlers (`i_have_ball`, `ball_is_free`, `team_has_ball`, `opponent_has_ball`) in the "Игра" tab with all 4 play handlers open by default, and only the 3 set-piece handlers (`i_have_set_piece`, `team_has_set_piece`, `opponent_has_set_piece`) in the "Стандарты" tab with all 3 set-piece handlers open by default.
- Remove the inline "Стандарты" group divider from the handler accordion.
- Keep existing error indication behavior unchanged (no error badges on tab buttons; errors remain indicated on the "Проверить" button, affected handler headers, pitch markers, and the compiler errors panel).
- Keep manual per-handler height resizing and pitch-mode-driven tab auto-switching out of scope for this change.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `desktop-app`: Updates the `Team Editor Code Pane and Compiler Errors Panel` requirement to use the three-tab layout ("Игра", "Стандарты", "Преамбула") with the player `#NN` pill placed on the right side of the tab bar and all play and set-piece handlers open by default.
  - Modified spec scenario (acceptance test): `Switching between Handlers and Preamble tabs displays the selected player's 7 handlers and the team preamble without prototype-only clutter` (updated for the three-tab layout "Игра", "Стандарты", "Преамбула", right-aligned `#NN` pill, and all handler accordion sections open by default on both handler tabs).

## Impact

- Frontend UI & i18n (`ynwa-app`):
  - `src/components/CodeEditorPane.svelte`: three-tab state (`'play' | 'setpiece' | 'preamble'`), filtered handler lists by group, default open set containing all 7 handler IDs, right-aligned player `#NN` pill outside tab buttons, removal of `.handler-acc-group`.
  - `src/i18n/ru.ts`: replace `handlersTab` / `setPieceGroup` with `playTab` ("Игра") and `setPiecesTab` ("Стандарты") (and tablist aria-label if needed).
  - `src/styles/editor.css`: right-aligned `.tab-player-pill` styling and compact tab padding for 3 tabs at narrow center widths; remove unused `.handler-acc-group` rule.
- Tests (`ynwa-app`):
  - `src/components/CodeEditorPane.test.ts`, `src/components/EditorScreen.test.ts`, and `e2e/team-editor.spec.ts` updated for the three tabs (`code-tab-play`, `code-tab-setpiece`, `code-tab-preamble`), external `code-player-pill`, and removal of `handler-group-setpiece`.
- No backend, IPC, service contract, or domain model changes.
