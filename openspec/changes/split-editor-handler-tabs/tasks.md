# Tasks

## 1. Three-Tab Code Editor Component & Styles

- [ ] 1.1 Red: update `ynwa-app/src/components/CodeEditorPane.test.ts` to expect three tabs (`code-tab-play`, `code-tab-setpiece`, `code-tab-preamble`) with labels from `messages.editor.code` (`playTab`, `setPiecesTab`, `preambleTab`), no tab-level error badges, `code-player-pill` rendered outside the tab buttons on "Игра" and "Стандарты" and hidden on "Преамбула", 4 play handlers with `i_have_ball` open by default on "Игра", 3 set-piece handlers with `i_have_set_piece` open by default on "Стандарты" (and no `handler-group-setpiece`), preserved open states across tab switches, and editing/error-badge behavior on both handler tabs; verify `npm test -- --run src/components/CodeEditorPane.test.ts` in `ynwa-app` fails before implementation
- [ ] 1.2 Green: update `ynwa-app/src/i18n/ru.ts` (replace `handlersTab` and `setPieceGroup` with `playTab: 'Игра'` and `setPiecesTab: 'Стандарты'`), `ynwa-app/src/components/CodeEditorPane.svelte` (three-tab state `'play' | 'setpiece' | 'preamble'`, default `openHandlers = ['i_have_ball', 'i_have_set_piece']`, filtered handler lists without group divider, right-aligned `code-player-pill` outside `role="tablist"` hidden on `'preamble'`), and `ynwa-app/src/styles/editor.css` (right-aligned `.tab-player-pill`, compact tab padding for `CENTER_PANE_MIN_WIDTH`, remove unused `.handler-acc-group`); verify `npm test -- --run src/components/CodeEditorPane.test.ts` in `ynwa-app` passes

## 2. Editor Integration & E2E Tests

- [ ] 2.1 Red: update `ynwa-app/src/components/EditorScreen.test.ts` and `ynwa-app/e2e/team-editor.spec.ts` to use `code-tab-play` and `code-tab-setpiece`, assert set-piece tab rendering and player switching, and assert `code-player-pill` visibility across all three tabs; verify any missing wiring fails before adjustments (or confirm tests align with the new `CodeEditorPane` contract)
- [ ] 2.2 Green: resolve any remaining integration or E2E failures and verify full frontend checks pass (`npm run check`, `npm test -- --run`, and `npm run test:e2e -- e2e/team-editor.spec.ts` in `ynwa-app`)

