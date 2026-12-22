# Proposal

## Why

Stage 1 items 1–4 delivered the Tauri shell, team listing IPC (`list_teams`), match team selection, local batch simulation, and 2D match playback, while the Home screen `"Мои команды"` button remained a no-op. Implementing Stage 1 item 5 from `context/arch/mvp-roadmap.md` adds the modal for selecting a single existing team for editing—styled in the green IDE theme and aligned with `MatchSetupModal`—and factors out shared team-picker and API-error formatting logic ahead of the team editor stages (items 6–9).

## What Changes

- Wire `"Мои команды"` on `HomeScreen.svelte` to open a new `TeamSelectModal.svelte` modal dialog and restore focus to `"Мои команды"` when the modal closes.
- Implement `TeamSelectModal.svelte` in `ynwa-app/` aligned with `MatchSetupModal.svelte` but adapted for single-team selection in the green IDE color palette (`--ide-*` / `--bg-*` tokens):
  - Omit the modal title header bar; place a top-right `✕` close button clear of the selector column, a single unlabeled team selector column with a search input, `"Выбрать"` (bright IDE green primary button matching the width and prominence of `"Начать матч"`) on the left, and `"Отмена"` on the right. Selector panels use the modal background without a distinct fill, and footer buttons share `MatchSetupModal` sans-serif typography (primary action bold, secondary action normal weight).
  - Fetch teams via `listTeams()` on every modal open with stale-response protection; handle `loading` (logical state without an animated spinner, disabling `"Выбрать"` and suppressing `"Нет доступных команд"`), `empty` (`"Нет доступных команд"`), `noSearchResults` (`"Команды не найдены"`), and structured `ApiError` states (localized known codes plus safe fallback for unknown codes).
  - Render each team's `display_name` only (no color swatches, tactic counts, or compilation-validity badges).
  - Reset the search query on each open; auto-select the first team when no valid selection exists; when search filtering hides the currently selected team, switch selection to the first visible matching team (and disable `"Выбрать"` when no teams match the filter).
  - Support confirming via `"Выбрать"`, double-clicking a team row (`dblclick`), or pressing `Enter` in the search input; keep confirmation as a no-op in Stage 1 item 5 (no navigation or side effect until the team editor screen is introduced in item 6).
  - Support closing via `"Отмена"`, `✕`, `Escape`, and backdrop click, restoring focus to `"Мои команды"`.
- Extract shared frontend building blocks without merging the two modals:
  - Extract `TeamPickerColumn.svelte` (label, search input, loading/empty/no-results states, team list rendering, selection and optional double-click / Enter callbacks) and themeable CSS custom properties so `MatchSetupModal.svelte` (blue `.modal-ucl` theme) and `TeamSelectModal.svelte` (green `.modal-ide` theme) share one picker component and base stylesheet.
  - Extract a shared `formatApiError` helper in `src/i18n/` and reuse it across `MatchSetupModal.svelte`, `MatchScreen.svelte`, and `TeamSelectModal.svelte`.
- Add Vitest unit/component tests and Playwright E2E tests (`e2e/team-select.spec.ts`) reusing `e2e/tauri-mock.ts`, and update `HomeScreen` tests for the new `"Мои команды"` behavior.

## Capabilities

### New Capabilities

_(none — extends `desktop-app`)_

### Modified Capabilities

- `desktop-app`: Replace `Home Screen Layout` with `Home Screen Layout and Navigation` so clicking `"Мои команды"` opens the Edit Team Selection modal (removing the shell-stage no-op scenario), and add the `Edit Team Selection Modal` requirement covering single-team loading, search, selection, IDE green theming, no-op confirmation, error/empty states, and modal dismissal.

### Spec Scenarios Added or Modified

- `desktop-app` (modified):
  - Replaces `Home Screen Layout` with `Home Screen Layout and Navigation`:
    - Preserves `"Home screen displays prototype layout"` and `"Opening match team selection from Home screen"`
    - Removes `"Primary navigation buttons perform no action in shell stage"`
    - Adds `"Opening edit team selection from Home screen"`
  - Adds `Edit Team Selection Modal`:
    - `Loading and displaying selectable teams in the IDE-themed single-team modal`
    - `Searching, selecting, and resetting search on reopen`
    - `Handling empty team list and backend loading errors`
    - `Confirming selection is a no-op and closing works via all exit controls`

## Impact

- `ynwa-app/src/`: adds `src/components/TeamPickerColumn.svelte`, `src/components/TeamSelectModal.svelte`, `src/components/TeamSelectModal.test.ts`, and shared `formatApiError` helper (+ unit tests) in `src/i18n/`; updates `src/components/HomeScreen.svelte`, `src/components/HomeScreen.test.ts`, `src/components/MatchSetupModal.svelte`, `src/components/MatchScreen.svelte`, `src/i18n/ru.ts`, `src/styles/match.css` (or shared picker/modal CSS), and `src/main.ts`.
- `ynwa-app/e2e/`: adds `e2e/team-select.spec.ts` and updates any Home-screen no-op expectation if present.
- No changes to Rust crates (`ynwa-app-service`, `ynwa-app/src-tauri`, `ynwa-repository`, `ynwa-core`, `ynwa-football`, `ynwa-recording`, `ynwa-replay-format`).
