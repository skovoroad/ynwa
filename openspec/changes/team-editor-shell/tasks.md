# Tasks

## 1. Pure Editor Session and Layout Logic (`ynwa-app/src/editor/`)

- [ ] 1.1 Red: add unit tests in `ynwa-app/src/editor/session.test.ts` covering `cloneTeam` deep isolation (nested `play_positions`, `set_piece_positions`, `static_attributes`, `handlers`, `players`), `toCheckTeamRequest` projection, parameterized `hasCodeChanged` across `preamble` and all 7 handlers (`true`) vs position/name/attribute edits (`false`), and parameterized state transitions from every starting `checkState` (`idle`, `checking`, `ok`, `error`, `stale`) for `markPositionsEdited`, `markCodeEdited`, `applyCheckResult` (0 errors / warnings-only / errors), `applyCheckFailure`, `applySaveSuccess`, and `applyRevert` (full snapshot restore of both positions and code, preserving `checkState` with `shouldRecheck: false` for position-only edits vs `shouldRecheck: true` for code edits), and confirm they fail with `npm --prefix ynwa-app test`
- [ ] 1.2 Green: implement `ynwa-app/src/editor/session.ts` and verify `npm --prefix ynwa-app test` and `npm --prefix ynwa-app run check` pass
- [ ] 1.3 Red: add parameterized unit tests in `ynwa-app/src/editor/layout.test.ts` covering `clampLeftPaneWidth`, `clampRightPaneWidth`, and `clampPaneWidthsForViewport` across wide, narrow, and ultra-narrow/zero viewports, expanded vs collapsed right panel, min/max bounds, and center-pane minimum width preservation without `NaN` or negative widths, and confirm they fail with `npm --prefix ynwa-app test`
- [ ] 1.4 Green: implement `ynwa-app/src/editor/layout.ts` and verify `npm --prefix ynwa-app test` and `npm --prefix ynwa-app run check` pass

## 2. Editor Copy, Modals, and Shell Screen (`ynwa-app/src/components/`)

- [ ] 2.1 Red/Green: add `editor` localized strings and error dictionaries (`loadErrors`, `checkErrors`, `saveErrors` covering `INVALID_INPUT`, `STORAGE_ERROR`, `SIMULATION_ERROR`, `NOT_IMPLEMENTED`, `unknown`) to `ynwa-app/src/i18n/ru.ts`, add parameterized dictionary coverage in `ynwa-app/src/i18n/errors.test.ts`, and verify `npm --prefix ynwa-app run check` and `npm --prefix ynwa-app test` pass
- [ ] 2.2 Red: add component unit tests in `ynwa-app/src/components/EditorScreen.test.ts` (using optional Svelte 5 snippet slots for live edit callbacks) covering:
  - toolbar layout (`display_name` on left; "Проверить", "Сохранить", "Отменить", "Назад" on right; no skills/tactic/version/match controls) and empty left/center/right pane containers when no snippets are passed
  - loading lifecycle (actions disabled while `getTeam` pending; automatic initial `checkTeam`; clean `ok` muted button vs `error` muted button with bright red dot)
  - live edit/check/save/revert flows: position edits vs code edits, manual "Проверить" (without saving, disabled while `checking`), stale `checkTeam` resolution/rejection discarded when code changes mid-flight, manual "Сохранить" (without checking, disabled while `saving`, preserving `checkState`), and Revert confirmation modal (cancel keeps draft, confirm restores both positions and code and re-checks only when code differed)
  - pointer-drag resizing (`pointerdown` → `pointermove` → `pointerup`/`pointercancel`) on both splitters and right inspector collapse (`»`) / expand (`« Инспектор`) preserving previous width
  - localized IDE error modals for `getTeam` (closing exits to Home), `checkTeam` (closing stays in editor with "Проверить" active for retry), and `saveTeam` (closing stays in editor preserving dirty draft), parameterized across all `ApiErrorCode` values + unknown, plus modal dismissal via button, backdrop click, and `Escape` (ignoring inner-card clicks and not exiting the editor on `Escape`)
  - Back exiting immediately when clean (including while loading) and discarding late-settling `getTeam`/`checkTeam`/`saveTeam` responses; Back while dirty opening `EditorConfirmModal` (cancel stays, confirm exits without saving)
  and confirm they fail with `npm --prefix ynwa-app test`
- [ ] 2.3 Green: implement `ynwa-app/src/styles/editor.css`, `ynwa-app/src/components/EditorErrorModal.svelte`, `ynwa-app/src/components/EditorConfirmModal.svelte`, and `ynwa-app/src/components/EditorScreen.svelte` (with optional `leftPane`/`centerPane`/`rightPane` snippet slots, imported into `src/main.ts`), and verify `npm --prefix ynwa-app test` and `npm --prefix ynwa-app run check` pass

## 3. Navigation Wiring (`App.svelte`, `HomeScreen.svelte`, `TeamSelectModal.svelte`)

- [ ] 3.1 Red: update `ynwa-app/src/App.test.ts` and `ynwa-app/src/components/HomeScreen.test.ts` (and `TeamSelectModal.test.ts` if needed) to assert that confirming a team in `TeamSelectModal` closes the modal and navigates to `EditorScreen` for the selected team, and that exiting `EditorScreen` returns to `HomeScreen`, and confirm they fail with `npm --prefix ynwa-app test`
- [ ] 3.2 Green: wire `onedit` in `ynwa-app/src/components/HomeScreen.svelte` and `{ kind: 'editor'; team: TeamSummary }` screen routing in `ynwa-app/src/App.svelte`, and verify `npm --prefix ynwa-app test` and `npm --prefix ynwa-app run check` pass

## 4. Playwright Mocks and End-to-End Tests (`ynwa-app/e2e/`)

- [ ] 4.1 Extend `ynwa-app/e2e/tauri-mock.ts` with `createMockTeamDetails` and mock support for `get_team` and `check_team` (including deferred responses, error injection, and call recording), and verify `npm --prefix ynwa-app run check` passes
- [ ] 4.2 Update `ynwa-app/e2e/team-select.spec.ts` so confirming selection via "Выбрать", row double-click, and `Enter` verifies navigation to `EditorScreen`, and add `ynwa-app/e2e/team-editor.spec.ts` covering deferred loading + initial check (`ok` and `error` red dot), load error modal returning to Home, check error modal retrying, dragging both splitters within clamped bounds, collapsing/expanding the right inspector rail, and clean exit while in-flight, and verify `npm --prefix ynwa-app run test:e2e` passes

## 5. Cross-Workspace Verification

- [ ] 5.1 Run full frontend verification (`npm --prefix ynwa-app run check`, `npm --prefix ynwa-app test`, `npm --prefix ynwa-app run test:e2e`, `npm --prefix ynwa-app run build`) and confirm all pass with zero warnings

