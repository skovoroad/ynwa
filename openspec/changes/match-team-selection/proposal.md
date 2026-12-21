# Proposal

## Why

Stage 1 item 1 established the Tauri shell, `ynwa-app-service` contracts, and Home screen, but the frontend cannot yet query teams from the backend or select teams for a match. Implementing Stage 1 item 2 from `context/arch/mvp-roadmap.md` introduces the first end-to-end Tauri IPC command (`list_teams`), the web-portable frontend API boundary (`src/api/`), and the Match Team Selection modal so users can pick two existing teams for a match before simulation and playback are wired in items 3–4.

## What Changes

- Expose the first Tauri IPC command (`list_teams`) in `ynwa-app/src-tauri`:
  - Add `src/dto.rs` containing `TeamSummaryDto`, `ApiErrorCode`, and `ApiErrorDto { code, message }` with exhaustive `From<ServiceError>` mapping (with an explicit code comment noting the manual Rust ↔ TypeScript contract boundary and potential future code generation such as `ts-rs` / `tauri-specta`).
  - Register `list_teams` in `tauri::generate_handler!` delegating to `AppState.team_service.list_teams().await`.
- Introduce the thin frontend API layer in `ynwa-app/src/api/` (per `context/arch/mvp-roadmap.md` section 1, item 8):
  - Add `@tauri-apps/api` to `ynwa-app/package.json`.
  - Add `src/api/types.ts` (matching `TeamSummaryDto` and `ApiErrorDto`, with the same boundary/codegen comment) and `src/api/teams.ts` (`listTeams()`) so `.svelte` components never import `@tauri-apps/api` or call `invoke` directly.
- Implement the Match Team Selection modal (`MatchSetupModal.svelte`) in `ynwa-app/` and wire the Home screen `"Матч"` button to open it (`"Мои команды"` remains a no-op):
  - Fetch teams from `listTeams()` on each modal open; handle `loading` (logical state without an animated spinner, disabling `"Начать матч"` and suppressing the empty-state message), `empty`, and `error` states.
  - Render two side-by-side team selectors labeled `"Хозяева"` (left) and `"Гости"` (right) with independent search inputs, a centered swap (`⇄`) button between the two selectors, no `"Настройка матча"` header bar, and a top-right `✕` close button.
  - Display team `display_name` only (no color swatches and no compilation-validity badges; all returned teams are selectable) and allow mirror matches (`A vs A`).
  - Place `"Начать матч"` on the left (no-op on click in Stage 1 item 2; disabled when teams cannot be selected) and `"Отмена"` on the right; support closing via `"Отмена"`, `✕`, `Escape`, and backdrop click.
- Add Vitest unit/component tests and Playwright E2E tests using a test-only Tauri IPC mock helper (`e2e/tauri-mock.ts`) injected via `page.addInitScript`, keeping production `src/api/` free of test branches.

## Capabilities

### New Capabilities

_(none — extends `desktop-app`)_

### Modified Capabilities

- `architecture`: Add client-layer boundary invariants for the web-portable frontend API layer (`src/api/` isolating `@tauri-apps/api`) and the `src-tauri` IPC DTO / structured error translation boundary (`*Dto`, `ApiErrorDto`, manual Rust ↔ TypeScript sync note).
- `desktop-app`: Add the `list_teams` IPC command contract, add the Match Team Selection modal behavior, and update Home screen navigation so `"Матч"` opens the Match Team Selection modal while `"Мои команды"` remains a no-op.

### Spec Scenarios Added or Modified

- `architecture` (modified):
  - Adds `Web-Portable Frontend API Boundary`:
    - `UI components communicate only through the frontend API layer`
  - Adds `IPC DTO and Structured Error Translation Boundary`:
    - `Exhaustive Rust error translation to structured IPC DTO`
    - `Frontend fallback on unknown IPC error code`
- `desktop-app` (modified):
  - Updates `Home Screen Layout`: adds `"Opening match team selection from Home screen"` and narrows `"Primary navigation buttons perform no action in shell stage"` to `"Мои команды"` until the team editor stage.
  - Adds `IPC Team Listing Command`:
    - `Listing teams through the list_teams IPC command`
  - Adds `Match Team Selection Modal`:
    - `Loading and displaying selectable teams for Home and Away`
    - `Searching, selecting, swapping, and allowing mirror matches`
    - `Handling empty team list and backend loading errors`
    - `Starting match is a no-op and closing the modal works via all exit controls`

## Impact

- `ynwa-app/src-tauri/`: adds `src/dto.rs`, `src/dto_tests.rs`, `src/commands.rs`, and updates `src/lib.rs` to register `list_teams`.
- `ynwa-app/`: adds `@tauri-apps/api` dependency, `src/api/types.ts`, `src/api/teams.ts`, `src/components/MatchSetupModal.svelte`, `src/components/MatchSetupModal.test.ts`, `e2e/tauri-mock.ts`, `e2e/match-setup.spec.ts`, and updates `src/components/HomeScreen.svelte`, `src/i18n/ru.ts`, and `src/styles/`.
- No changes to `ynwa-app-service`, `ynwa-repository`, `ynwa-core`, `ynwa-football`, `ynwa-decisions`, `ynwa-fs-compiler`, `ynwa-player`, or `ynwa-simulator`.
