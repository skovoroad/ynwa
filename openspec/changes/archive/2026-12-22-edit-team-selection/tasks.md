# Tasks

## 1. Shared API Error Formatter

- [x] 1.1 Red: write failing parameterized unit tests in `ynwa-app/src/i18n/errors.test.ts` covering `formatApiError` for all `ApiErrorCode` values (`STORAGE_ERROR`, `SIMULATION_ERROR`, `NOT_IMPLEMENTED`), unknown error codes, and non-`ApiError` rejections; confirm `npm test -- src/i18n/errors.test.ts` fails.
- [x] 1.2 Green: implement `ApiErrorMessages` and `formatApiError` in `ynwa-app/src/i18n/errors.ts` and adopt it in `MatchSetupModal.svelte` and `MatchScreen.svelte`; verify `npm test -- src/i18n/errors.test.ts src/components/MatchSetupModal.test.ts src/components/MatchScreen.test.ts` passes.

## 2. Shared Team Picker Column and Themeable Styles

- [x] 2.1 Refactor shared picker and modal CSS in `ynwa-app/src/styles/` to use scoped CSS custom properties (`.modal-ucl` for Match blue theme, `.modal-ide` for IDE green theme using `--ide-*` / `--bg-*` tokens) and extract `ynwa-app/src/components/TeamPickerColumn.svelte`; update `MatchSetupModal.svelte` to use `TeamPickerColumn` and verify `npm run check` and `npm test -- src/components/MatchSetupModal.test.ts` pass with no regressions.

## 3. Edit Team Selection Modal (`TeamSelectModal`)

- [x] 3.1 Red: add `messages.teamSelect` keys to `ynwa-app/src/i18n/ru.ts` and write failing component tests in `ynwa-app/src/components/TeamSelectModal.test.ts` covering deferred loading, stale-response guard, IDE-themed single-column layout (`display_name` only, no header bar, `"Выбрать"` left of `"Отмена"`), filter-aware selection switching and zero-match disabling, search reset and refetch on reopen, empty/error/fallback states, no-op confirmation (`"Выбрать"`, `dblclick`, `Enter`), and dismissal (`"Отмена"`, `✕`, `Escape`, backdrop); confirm `npm test -- src/components/TeamSelectModal.test.ts` fails.
- [x] 3.2 Green: implement `ynwa-app/src/components/TeamSelectModal.svelte` using `TeamPickerColumn.svelte`, `listTeams()`, `formatApiError()`, and `.modal-ide` styling; verify `npm test -- src/components/TeamSelectModal.test.ts` passes.

## 4. Home Screen Integration

- [x] 4.1 Red: update `ynwa-app/src/components/HomeScreen.test.ts` so clicking `"Мои команды"` expects `team-select-dialog` to open, `listTeams()` to be called, and closing to return focus to `home-my-teams-btn`; confirm `npm test -- src/components/HomeScreen.test.ts` fails.
- [x] 4.2 Green: wire `"Мои команды"` in `ynwa-app/src/components/HomeScreen.svelte` to open `TeamSelectModal` (with confirmation as no-op) and restore focus to `home-my-teams-btn` on close; verify `npm test -- src/components/HomeScreen.test.ts` passes.

## 5. Browser E2E Tests and Full Verification

- [x] 5.1 Red: update `ynwa-app/e2e/home.spec.ts` for `"Мои команды"` opening `team-select-dialog` and add `ynwa-app/e2e/team-select.spec.ts` (reusing `e2e/tauri-mock.ts`) covering layout, IDE green styling, deferred loading, search filtering and filter-aware selection, no-op confirmation (`"Выбрать"`, `dblclick`, `Enter`), empty/error/fallback states, closing with focus return, and search reset + refetch on reopen; confirm `npm run test:e2e -- e2e/home.spec.ts e2e/team-select.spec.ts` fails if any expectation is unmet, or run to verify.
- [x] 5.2 Green: fix any E2E or styling discrepancies and run full frontend verification in `ynwa-app/`: `npm run check && npm test && npm run test:e2e && npm run build`, confirming all checks, unit/component tests, Playwright E2E specs, and production build pass cleanly.

