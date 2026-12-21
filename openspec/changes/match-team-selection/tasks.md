# Tasks

## 1. Tauri IPC Layer (`ynwa-app/src-tauri`)

- [x] 1.1 Scaffold `ynwa-app/src-tauri/src/dto.rs` (with `TeamSummaryDto`, `ApiErrorCode`, `ApiErrorDto`, the manual Rust ↔ TypeScript boundary/codegen comment, and `todo!()` `From` impls) and `ynwa-app/src-tauri/src/commands.rs` (stub `list_teams`), register `commands::list_teams` in `src/lib.rs`, and verify `cargo check --manifest-path ynwa-app/src-tauri/Cargo.toml` compiles
- [x] 1.2 [Red] Write failing unit tests in `ynwa-app/src-tauri/src/dto_tests.rs` (included from `dto.rs` via `#[cfg(test)] #[path = "dto_tests.rs"] mod tests;`) verifying `TeamSummaryDto` JSON serialization (`team_id`, `display_name`) and parameterized `ApiErrorDto` conversion/serialization for `ServiceError::Storage` (`"STORAGE_ERROR"`) and `ServiceError::NotImplemented` (`"NOT_IMPLEMENTED"`), and verify `cargo test --manifest-path ynwa-app/src-tauri/Cargo.toml dto` fails
- [x] 1.3 [Green] Implement `TeamSummaryDto` and `ApiErrorDto` conversions in `src/dto.rs` and `commands::list_teams` in `src/commands.rs`, and verify `cargo test --manifest-path ynwa-app/src-tauri/Cargo.toml`, `cargo clippy --manifest-path ynwa-app/src-tauri/Cargo.toml --all-targets -- -D warnings`, and `cargo fmt --manifest-path ynwa-app/src-tauri/Cargo.toml --check` pass

## 2. Frontend API Layer (`ynwa-app/src/api/`)

- [x] 2.1 Add `@tauri-apps/api` to `ynwa-app/package.json`, scaffold `ynwa-app/src/api/types.ts` (with the Rust ↔ TypeScript boundary/codegen comment) and stub `ynwa-app/src/api/teams.ts` (`listTeams()`), and verify `npm install` and `npm run check` in `ynwa-app/` succeed
- [x] 2.2 [Red] Write failing Vitest unit tests in `ynwa-app/src/api/teams.test.ts` verifying `listTeams()` invokes `'list_teams'` via `@tauri-apps/api/core`, returns typed `TeamSummary[]`, and `isApiError` distinguishes structured `ApiError` objects from other errors; verify `npm test` fails
- [x] 2.3 [Green] Implement `isApiError` in `src/api/types.ts` and `listTeams()` in `src/api/teams.ts`, and verify `npm test` and `npm run check` pass

## 3. Match Team Selection Modal & Home Integration (`ynwa-app/src/`)

- [x] 3.1 Add Match Team Selection strings to `ynwa-app/src/i18n/ru.ts`, port and adapt modal styles from `context/prototypes/css/match.css` into `ynwa-app/src/styles/match.css` (imported in `src/main.ts`, centering `⇄` between selectors, omitting the header bar, styling `"Хозяева"`/`"Гости"` labels and footer actions), and scaffold stub `ynwa-app/src/components/MatchSetupModal.svelte`; verify `npm run check` passes
- [x] 3.2 [Red] Update `ynwa-app/src/components/HomeScreen.test.ts` (`"Матч"` opens Match Team Selection modal; `"Мои команды"` remains a no-op) and write failing Vitest component tests in `ynwa-app/src/components/MatchSetupModal.test.ts` covering loading state (disabled `"Начать матч"`, suppressed empty state, no spinner), `"Хозяева"`/`"Гости"` labels, `display_name`-only rows (no swatches/validity badges), initial selection (multiple teams and 1-team mirror), independent search preserving selection, manual selection including mirror `A vs A`, swap `⇄`, empty state, known and unknown `ApiError` handling, `"Начать матч"` positioned left of `"Отмена"` as a no-op, closing via `"Отмена"`/`✕`/`Escape`/backdrop, and refetch on reopen; verify `npm test` fails
- [x] 3.3 [Green] Implement `MatchSetupModal.svelte` (using `src/api/teams.ts` only, with stale-response request counter) and wire it into `HomeScreen.svelte` (returning focus to `"Матч"` on close), and verify `npm test`, `npm run check`, and `npm run build` pass

## 4. Playwright E2E & End-to-End Integration Verification

- [x] 4.1 [Red] Add `ynwa-app/e2e/tauri-mock.ts` (`page.addInitScript` mock for `window.__TAURI_INTERNALS__`), update `ynwa-app/e2e/home.spec.ts` so only `"Мои команды"` is asserted as a no-op, and write Playwright E2E tests in `ynwa-app/e2e/match-setup.spec.ts` covering opening from `"Матч"`, layout checks (`"Хозяева"` left, `⇄` centered between selectors, `"Гости"` right, `"Начать матч"` left of `"Отмена"`, `✕` present, no `"Настройка матча"` heading), search/selection/mirror/swap, empty and error states, `"Начать матч"` no-op, and closing with focus return; run `npm run test:e2e`
- [x] 4.2 [Green] Fix any layout, keyboard, or focus issues surfaced by Playwright and verify `npm run test:e2e` passes cleanly
- [x] 4.3 Run `cargo test`, `cargo clippy --all-targets -- -D warnings`, and `cargo fmt --check` in the repository root, and run `npm run tauri dev` in `ynwa-app/` against `./teams` and against a nonexistent `YNWA_TEAMS_DIR` to verify real IPC loading, selection/swapping, error state, and modal closing end-to-end

