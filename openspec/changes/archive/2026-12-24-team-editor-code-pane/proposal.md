# Proposal

## Why

The Team Editor currently renders the left 2D tactical pitch pane but leaves the center pane empty, so users cannot view or edit a team's FootballScript handlers and preamble or inspect compiler diagnostics returned by `check_team`. Implementing the center code editor and compiler errors panel (Change 4 of `context/arch/team-editor-decomposition.md`, Stage 1 item 7 of `context/arch/mvp-roadmap.md`) completes the full FootballScript editing, checking, reverting, and saving workflow while keeping the right skills inspector isolated for Change 5.

## What Changes

- Add pure code-editor domain and formatting helpers in `ynwa-app/src/editor/codeModel.ts`:
  - Ordered 7-handler metadata grouped into Play (`i_have_ball`, `ball_is_free`, `team_has_ball`, `opponent_has_ball`) and Set Pieces (`i_have_set_piece`, `team_has_set_piece`, `opponent_has_set_piece`).
  - Immutable update helpers (`updatePlayerHandler`, `updateTeamPreamble`), first-non-empty-line preview extraction (`getHandlerPreview`), per-player handler error lookup (`getErrorHandlersForPlayer`), and localized location prefix formatting for compiler diagnostics (via `src/i18n/`, e.g., `Преамбула · стр. L` / `Игрок #NN · <Обработчик> · стр. L` in the `ru` locale + raw `diagnostic.message`).
  - Vertical errors-panel height clamping helper in `ynwa-app/src/editor/layout.ts` (`clampErrorsPaneHeight`).
- Implement `CodeEditorPane.svelte` and mount it as the default center pane inside `EditorScreen.svelte`:
  - Two-tab switcher: **«Обработчики»** (with active player pill `#NN`) and **«Преамбула»**, omitting prototype-only "Панель" toggle, line-count badges, shortcut labels (`Ctrl+1`/`Ctrl+2`), and `?` help buttons.
  - Multi-open accordion of the selected player's 7 handlers (grouped with `Стандарты` header, `i_have_ball` open by default, first-line preview, red `!` error badge on handlers with compiler errors, without per-section height resizers) and plain monospace textarea for the team preamble.
  - Collapsible bottom **«Ошибки компиляции»** panel separated by a pointer-draggable horizontal splitter (`clampErrorsPaneHeight`), collapsed by default when error-free, auto-expanding whenever `checkTeam` returns compiler errors, and displaying plain-text error/warning lines (no click-to-jump navigation) or a clean-status message when empty.
- Pass `diagnostics` and `checkState` through `EditorPaneContext` in `EditorScreen.svelte` while preserving the optional `centerPane` snippet override for unit tests.
- Expand `ynwa-app/e2e/team-editor.spec.ts` to cover end-to-end handler/preamble editing, manual checking (opening the errors panel and updating error badges on handlers and pitch markers), fixing/rechecking, reverting (re-running `check_team`), and saving.
- Keep all Rust crates unchanged and leave the right inspector body empty for Change 5.

## Capabilities

### New Capabilities
<!-- None; this change extends the existing desktop-app capability. -->

### Modified Capabilities
- `desktop-app`:
  - Modify requirement **Team Editor Shell Layout, Splitters, and Collapsible Inspector**:
    - Update *Top toolbar displays team name on the left and action controls with Back on the right* so the center pane renders the code editor and errors panel once loaded while the right pane remains empty.
  - Add requirement **Team Editor Code Pane and Compiler Errors Panel** with scenarios:
    - *Switching between Handlers and Preamble tabs displays the selected player's 7 handlers and the team preamble without prototype-only clutter*
    - *Editing handler or preamble code updates the draft, activates Check, Save, and Revert, and clears any red error dot*
    - *Compiler errors auto-expand the errors panel, mark affected handlers and pitch markers, and display formatted text diagnostics*
    - *Errors panel toggles open/closed and resizes within clamped vertical bounds via its horizontal splitter*
    - *Saving and reverting code edits persist or restore handlers and preamble, with Revert re-running compilation check*

## Impact

- `ynwa-app/src/editor/codeModel.ts`, `codeModel.test.ts`, `layout.ts`, `layout.test.ts`, `session.ts`.
- `ynwa-app/src/components/CodeEditorPane.svelte`, `CodeEditorPane.test.ts`, `EditorScreen.svelte`, `EditorScreen.test.ts`.
- `ynwa-app/src/styles/editor.css`, `ynwa-app/src/i18n/ru.ts`.
- `ynwa-app/e2e/team-editor.spec.ts`.
- `openspec/specs/desktop-app/spec.md` (updated via delta spec upon sync/archive).

