# Tasks

## 1. Pure Code Model and Vertical Errors-Panel Clamping (`ynwa-app/src/editor/`)

- [x] 1.1 Red: add unit tests in `ynwa-app/src/editor/codeModel.test.ts` covering:
  - `HANDLERS` completeness (exact 7 `HandlerId` entries ordered as 4 `'play'` + 3 `'setpiece'`)
  - parameterized `updatePlayerHandler` across all 7 `HandlerId`s (immutable update, no-op when unchanged, no-op for unknown player) and `updateTeamPreamble` (immutable update, no-op when unchanged)
  - parameterized `getHandlerPreview` (single line, leading blank lines, whitespace-only, empty string → `emptyLabel`)
  - `getErrorHandlersForPlayer` (includes only handler errors for target player; excludes other players, preamble errors, warnings, and `null` diagnostics)
  - parameterized `formatDiagnosticText` across preamble error/warning and handler error/warning for all 7 `HandlerId`s (zero-padded `#01`..`#11`, localized handler label, 1-based line, raw compiler message)
  and confirm they fail with `npm --prefix ynwa-app test`
- [x] 1.2 Green: implement `ynwa-app/src/editor/codeModel.ts` and verify `npm --prefix ynwa-app test` and `npm --prefix ynwa-app run check` pass
- [x] 1.3 Red: add parameterized unit tests in `ynwa-app/src/editor/layout.test.ts` for `clampErrorsPaneHeight` across tall, medium, short, and zero/NaN center heights (enforcing min `90`, max `320`, and `CODE_AREA_MIN_HEIGHT` preservation without `NaN` or negative heights) and confirm they fail with `npm --prefix ynwa-app test`
- [x] 1.4 Green: implement `clampErrorsPaneHeight` and constants in `ynwa-app/src/editor/layout.ts` and verify `npm --prefix ynwa-app test` and `npm --prefix ynwa-app run check` pass

## 2. i18n, Session Context, and CodeEditorPane Component (`ynwa-app/src/components/`)

- [x] 2.1 Add localized code-pane strings (tab labels, 7 handler names, set-piece group header, preamble title, empty preview label, compiler errors header, clean-status message, location prefix formatters) to `ynwa-app/src/i18n/ru.ts`, extend `EditorPaneContext` in `ynwa-app/src/editor/session.ts` with `diagnostics` and `checkState`, and verify `npm --prefix ynwa-app run check` and `npm --prefix ynwa-app test` pass
- [x] 2.2 Red: add component unit tests in `ynwa-app/src/components/CodeEditorPane.test.ts` covering:
  - two-tab bar ("Обработчики" with `#NN` pill, "Преамбула") with zero panel-toggle, line-count, shortcut-hint, `?` help, or per-handler resizer elements
  - 7-handler multi-open accordion (4 play + `Стандарты` + 3 set-piece, `i_have_ball` open by default, toggling multiple sections open/closed, switching `selectedPlayerNumber` updates `#NN` pill and textarea values)
  - editing handler or preamble emits updated `TeamDetails` and updates handler first-line preview
  - errors panel collapsed by default when clean (shows clean status when opened), auto-expands on new `diagnostics` with errors, renders formatted plain-text errors and warnings (non-interactive items, no click-to-jump), marks affected handlers with `!` badges, and preserves manual collapse until a subsequent failing check arrives
  - horizontal splitter pointer drag (`pointerdown` → `pointermove` → `pointerup`/`pointercancel`) clamps height when open and is a no-op when collapsed
  and confirm they fail with `npm --prefix ynwa-app test`
- [x] 2.3 Green: implement `ynwa-app/src/components/CodeEditorPane.svelte` and styles in `ynwa-app/src/styles/editor.css`, and verify `npm --prefix ynwa-app test` and `npm --prefix ynwa-app run check` pass

## 3. EditorScreen Integration (`ynwa-app/src/components/EditorScreen.svelte`)

- [x] 3.1 Red: update `ynwa-app/src/components/EditorScreen.test.ts` to assert that once loaded, `editor-center-pane` renders `CodeEditorPane` by default (while `editor-right-body` remains empty), editing handler or preamble code enables "Проверить", "Сохранить", and "Отменить" and clears any red error dot, clicking "Проверить" updates errors panel and error badges on both handlers and pitch markers, clicking "Сохранить" persists edited code without re-checking, and confirming "Отменить" restores saved code and re-runs `checkTeam`, and confirm the new/updated tests fail with `npm --prefix ynwa-app test`
- [x] 3.2 Green: pass `diagnostics` and `checkState` through `paneContext` and mount default `<CodeEditorPane>` inside `editor-center-pane` in `ynwa-app/src/components/EditorScreen.svelte`, and verify `npm --prefix ynwa-app test` and `npm --prefix ynwa-app run check` pass

## 4. Playwright End-to-End Tests (`ynwa-app/e2e/`)

- [x] 4.1 Expand `ynwa-app/e2e/team-editor.spec.ts` to cover selecting a player on the pitch updating `#NN` in "Обработчики", editing a handler and preamble (enabling Check/Save/Revert), clicking "Проверить" with errors (auto-expanding errors panel, showing `!` badge and red toolbar dot), fixing and re-checking, dragging the horizontal errors splitter within clamped bounds, reverting code (re-running `check_team`), and saving edited code via `save_team`, and verify `npm --prefix ynwa-app run test:e2e` passes

## 5. Cross-Workspace Verification

- [x] 5.1 Run full frontend verification (`npm --prefix ynwa-app run check`, `npm --prefix ynwa-app test`, `npm --prefix ynwa-app run test:e2e`, `npm --prefix ynwa-app run build`) and confirm all pass with zero warnings

