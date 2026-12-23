# Tasks

## 1. Pure Tactical Pitch Model (`ynwa-app/src/editor/pitchModel.ts`)

- [ ] 1.1 Red: add unit tests in `ynwa-app/src/editor/pitchModel.test.ts` covering:
  - parameterized `parseGridCell` and `formatGridCell` across valid boundaries (`A1`, `Z40`, lowercase `g24`), clamping, and invalid inputs (`""`, `"A0"`, `"A41"`, `"AA1"`, `"A1:B2"`, `"on_ball"`)
  - `PITCH_MODES` completeness for all 10 real engine modes (2 paired play modes + 8 set-piece modes, `requiresOnBall` flags, and ball landmark coordinates)
  - `movePlayerPosition` immutability and no-op behavior when target cell is unchanged
  - parameterized `findSetPieceTaker` and `assignSetPieceTaker` across all 4 `own` set-piece keys (role swap onto freed cell and assigning current taker as no-op)
  and confirm they fail with `npm --prefix ynwa-app test`
- [ ] 1.2 Green: implement `ynwa-app/src/editor/pitchModel.ts` and verify `npm --prefix ynwa-app test` and `npm --prefix ynwa-app run check` pass

## 2. Canvas Geometry, Hit-Testing, and Renderer (`ynwa-app/src/editor/pitchRenderer.ts`)

- [ ] 2.1 Red: add unit tests in `ynwa-app/src/editor/pitchRenderer.test.ts` covering:
  - `computePitchMetrics`, `cellToPx`, and `pxToCell` round-trip, boundary clamping, and zero-size container returning `null`
  - `hitTestPitchMarker` priority (selected player on top, base marker over co-located ghost marker in pair modes, shifted marker when separated, `"on_ball"` taker skipped on `own` set pieces, miss returning `null`)
  - `drawTacticalPitch` with mock `CanvasRenderingContext2D` across paired play modes (`attack`, `defence`), `own` set-piece mode (10 markers + ball landmark), `opp` set-piece mode (11 markers + ball landmark), hover crosshair, and compiler-error dots
  and confirm they fail with `npm --prefix ynwa-app test`
- [ ] 2.2 Green: implement `ynwa-app/src/editor/pitchRenderer.ts` and verify `npm --prefix ynwa-app test` and `npm --prefix ynwa-app run check` pass

## 3. Session Selection & Error Players + TacticalPitchPane Component (`ynwa-app/src/components/`)

- [ ] 3.1 Red: add unit tests in `ynwa-app/src/editor/session.test.ts` for deriving `errorPlayerNumbers` from `CheckTeamResult` (handler errors included, preamble errors excluded, warnings excluded, `null` diagnostics → empty set) and confirm they fail with `npm --prefix ynwa-app test`
- [ ] 3.2 Green: add `getErrorPlayerNumbers` and extend `EditorPaneContext` (`selectedPlayerNumber`, `onSelectPlayer`, `errorPlayerNumbers`) in `ynwa-app/src/editor/session.ts`, add localized pitch mode labels, legend, taker slot, and opp caption strings to `ynwa-app/src/i18n/ru.ts`, and verify `npm --prefix ynwa-app test` and `npm --prefix ynwa-app run check` pass
- [ ] 3.3 Red: add component unit tests in `ynwa-app/src/components/TacticalPitchPane.test.ts` covering:
  - rendering all 10 mode buttons in Play and Set-Piece groups, switching modes, and updating the fixed-height bottom bar (play legend / `own` taker slot / `opp` neutral caption)
  - pointer click selecting a player and pointer drag (`pointerdown` → `pointermove` → `pointerup`/`pointercancel`) snapping to a new cell and emitting updated `TeamDetails`
  - clicking the taker badge `[⚽ NN]` to select the taker (disabling assign), selecting another player to enable `Назначить #MM`, clicking assign to swap `"on_ball"` and emit updated `TeamDetails`, and rendering an error badge on the taker badge when in `errorPlayerNumbers`
  and confirm they fail with `npm --prefix ynwa-app test`
- [ ] 3.4 Green: implement `ynwa-app/src/components/TacticalPitchPane.svelte` and styles in `ynwa-app/src/styles/editor.css`, and verify `npm --prefix ynwa-app test` and `npm --prefix ynwa-app run check` pass

## 4. EditorScreen Integration (`ynwa-app/src/components/EditorScreen.svelte`)

- [ ] 4.1 Red: update `ynwa-app/src/components/EditorScreen.test.ts` to assert that once loaded, `editor-left-pane` renders `TacticalPitchPane` by default (while `editor-center-pane` and `editor-right-body` stay empty), `selectedPlayerNumber` defaults to `1`, real pitch edits mark `isDirty` without altering `checkState`, `Revert` restores tactical positions and `"on_ball"` without calling `checkTeam`, and `Save` persists updated positions via `saveTeam`, and confirm the new/updated tests fail with `npm --prefix ynwa-app test`
- [ ] 4.2 Green: wire `selectedPlayerNumber`, `errorPlayerNumbers`, and default `<TacticalPitchPane>` rendering in `ynwa-app/src/components/EditorScreen.svelte`, and verify `npm --prefix ynwa-app test` and `npm --prefix ynwa-app run check` pass

## 5. Playwright Mocks and End-to-End Tests (`ynwa-app/e2e/`)

- [ ] 5.1 Extend `ynwa-app/e2e/tauri-mock.ts` with `saveTeam` mock support (`isSaveTeamPending`, `releaseSaveTeam`, `getSaveTeamCalls`, deferred responses, error injection) and verify `npm --prefix ynwa-app run check` passes
- [ ] 5.2 Expand `ynwa-app/e2e/team-editor.spec.ts` to cover switching across play and set-piece modes with stable canvas height, dragging a player marker on `<canvas>` (enabling Save/Revert without changing Check), reverting positions without calling `check_team`, reassigning an `"on_ball"` set-piece taker via the bottom slot, and saving the updated `TeamDetails` payload via `save_team`, and verify `npm --prefix ynwa-app run test:e2e` passes

## 6. Cross-Workspace Verification

- [ ] 6.1 Run full frontend verification (`npm --prefix ynwa-app run check`, `npm --prefix ynwa-app test`, `npm --prefix ynwa-app run test:e2e`, `npm --prefix ynwa-app run build`) and confirm all pass with zero warnings

