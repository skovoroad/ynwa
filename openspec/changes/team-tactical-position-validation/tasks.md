# Tasks

## 1. Backend Tactical Position Validation (`ynwa-app-service`)

- [ ] 1.1 Red: update valid team fixtures in `ynwa-app-service/src/fs_team_service_tests.rs` to declare all 3 `play_positions` and 8 `set_piece_positions` keys with valid `"on_ball"` assignments, and add parameterized failure tests for both `FsTeamService::get_team` (`ServiceError::Storage`) and `FsTeamService::save_team` (`ServiceError::InvalidInput`, verifying disk is untouched) covering missing play/set-piece keys, invalid/out-of-bounds/range cells, `"on_ball"` on play/`opp` keys, and `0` or `2` `"on_ball"` players on `own` keys; confirm the new tests fail with `cargo test -p ynwa-app-service`
- [ ] 1.2 Green: implement `validate_team_positions` in `ynwa-app-service/src/lib.rs` (reusing `ynwa-football` key constants / `DEFAULT_GRID_DIMENSIONS` and `ynwa-core` `GridCell` parsing), wire it into `FsTeamService::get_team` (`ServiceError::Storage`) and `FsTeamService::save_team` (`ServiceError::InvalidInput`), and verify `cargo test -p ynwa-app-service` passes

## 2. Frontend Load-Time Tactical Position Validation (`ynwa-app`)

- [ ] 2.1 Red: add parameterized unit tests in `ynwa-app/src/editor/pitchModel.test.ts` for `validateTeamPositions` (valid team returns `null`; missing keys, invalid/out-of-bounds/range cells, `"on_ball"` on play/`opp`, `0`/`2` `"on_ball"` on `own` return descriptive error), and confirm they fail with `npm --prefix ynwa-app test`
- [ ] 2.2 Green: implement `validateTeamPositions` in `ynwa-app/src/editor/pitchModel.ts` and verify `npm --prefix ynwa-app test` and `npm --prefix ynwa-app run check` pass
- [ ] 2.3 Red: add component tests in `ynwa-app/src/components/EditorScreen.test.ts` asserting that when `getTeam` resolves with invalid tactical positions, `EditorScreen` does not call `checkTeam`, shows `EditorErrorModal` with `messages.editor.loadErrors.STORAGE_ERROR`, and returns to Home on close; confirm they fail with `npm --prefix ynwa-app test`
- [ ] 2.4 Green: call `validateTeamPositions(loaded)` inside `loadTeam()` in `ynwa-app/src/components/EditorScreen.svelte` before initializing `session` or calling `runCheck()`, and verify `npm --prefix ynwa-app test` and `npm --prefix ynwa-app run check` pass

## 3. Playwright E2E and Full Verification

- [ ] 3.1 Add a Playwright E2E test in `ynwa-app/e2e/team-editor.spec.ts` verifying that loading a team with invalid tactical positions shows `editor-error-dialog` and returns to Home on close, and verify `npm --prefix ynwa-app run test:e2e` passes
- [ ] 3.2 Run full verification (`cargo test`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check`, `npm --prefix ynwa-app run check`, `npm --prefix ynwa-app test`, `npm --prefix ynwa-app run test:e2e`) and confirm all pass with zero warnings

