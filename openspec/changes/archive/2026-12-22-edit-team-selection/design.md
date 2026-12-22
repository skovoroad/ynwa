# Design

## Context

See [proposal.md](proposal.md) for motivation and scope.

`ynwa-app-service` (`TeamService::list_teams`), `ynwa-app/src-tauri` (`list_teams` IPC command, `TeamSummaryDto`, `ApiErrorDto`), and `ynwa-app/src/api/` (`listTeams()`, `TeamSummary`, `ApiError`, `isApiError`) are already implemented and tested. Currently:
- Clicking `"Мои команды"` in `HomeScreen.svelte` performs no action.
- `MatchSetupModal.svelte` duplicates its single-column picker markup (label, search input, loading/empty/no-results states, team list) twice for Home and Away.
- `MatchSetupModal.svelte` and `MatchScreen.svelte` each duplicate the `knownErrorMessages` + `errorMessageFor` helper for mapping `ApiErrorCode` values to localized strings.
- `tokens.css` already defines both the Play/Match palette (`--ucl-*`) and the Work/IDE palette (`--bg-*`, `--ide-*`).

## Goals / Non-Goals

**Goals:**
- Wire `"Мои команды"` in `HomeScreen.svelte` to open `TeamSelectModal.svelte` and return focus to `"Мои команды"` on close.
- Implement `TeamSelectModal.svelte` aligned in layout and interaction structure with `MatchSetupModal.svelte`, adapted for selecting a single team in the green IDE theme.
- Extract `TeamPickerColumn.svelte` and themeable CSS custom properties so `MatchSetupModal` (`.modal-ucl`) and `TeamSelectModal` (`.modal-ide`) share one picker component and base stylesheet without merging the two modals.
- Extract a shared `formatApiError` helper in `src/i18n/` and adopt it in `MatchSetupModal.svelte`, `MatchScreen.svelte`, and `TeamSelectModal.svelte`.
- Maintain 100% compatibility with existing `MatchSetupModal` and `MatchScreen` behavior and tests.

**Non-Goals:**
- Changes to Rust crates (`ynwa-app-service`, `ynwa-app/src-tauri`, `ynwa-repository`) or extending `TeamSummary` with colors, tactic counts, or compilation status.
- Building the Team Editor screen or navigating away from the modal on confirmation (Stage 1 items 6–8; confirmation is a no-op in item 5).
- Creating a new team from the modal (Stage 1 item 9).
- Merging `MatchSetupModal` and `TeamSelectModal` into a single parameterized multi-mode modal component.

## Decisions

### 1. Shared `TeamPickerColumn.svelte` without merging the modals
- **Decision:** Extract a focused presentation component `ynwa-app/src/components/TeamPickerColumn.svelte` that renders one selector column:
  - Props: optional `label` and `labelTestId` (omitted by the single-team modal, which needs no column label), `teams`, `loading`, `hasError`, `selectedTeamId`, `search` (`$bindable`), `searchPlaceholder`, `searchAriaLabel`, `emptyText`, `noResultsText`, test-id strings (`pickerTestId`, `searchTestId`, `listTestId`), `onselect: (teamId: string) => void`, plus optional `onconfirm?: (teamId: string) => void` (for double-click on a row) and `onsearchsubmit?: () => void` (for `Enter` in the search input, ignoring IME composition).
  - Pure filtering stays inside or alongside `TeamPickerColumn` (`teams.filter(t => t.display_name.toLowerCase().includes(normalized))`).
  - `MatchSetupModal.svelte` renders two `TeamPickerColumn` instances (preserving its existing `data-testid` values and preserving selection across filtering).
  - `TeamSelectModal.svelte` renders one `TeamPickerColumn` instance.
- **Rationale:** Eliminates 3x duplication (Home picker, Away picker, Edit Team picker) while keeping each modal thin and explicit for its own workflow (`MatchSetupModal` has two sides + swap + mirror match; `TeamSelectModal` has single selection + filter-follows-selection + future Create Team entry point in item 9).
- **Alternative considered:** Merging both modals into a single `TeamModal` with `mode="single" | "double"` — rejected because the two modals diverge in callbacks, selection semantics, width, theme, and future item 9 capabilities.

### 2. CSS custom property theming (`.modal-ucl` blue vs `.modal-ide` green)
- **Decision:** Refactor the shared modal/picker styles in `ynwa-app/src/styles/match.css` (or a dedicated `ynwa-app/src/styles/team-picker.css` imported in `src/main.ts`) so picker and modal footer rules consume scoped CSS custom properties (`--picker-label-color`, `--picker-input-bg`, `--picker-input-hover-bg`, `--picker-accent`, `--picker-item-hover`, `--picker-item-selected`, etc.); selector panels are transparent so they match the dialog background in both themes, and footer buttons use shared sans-serif typography with the primary action bold and the secondary action normal weight:
  - `.dialog-card.modal-ucl` sets the Champions League blue/cyan values (unchanged visual appearance for `MatchSetupModal`).
  - `.dialog-card.modal-ide` sets the green IDE values from `tokens.css` (`--bg-surface`, `--bg-elevated`, `--ide-accent`, `--ide-accent-text`, `--ide-accent-soft`, `--ide-accent-border`), narrower single-column width (e.g., `420px`, `max-width: 94vw`), extra top padding so the corner `✕` button sits clear of the search input, and emerald top border / focus / selection accents, using `.btn-ide-primary` styled as a wide bright green primary button (matching `.btn-ucl-primary` width and prominence) for `"Выбрать"`.
- **Rationale:** Visual alignment between the two modals is guaranteed by construction without duplicating layout, typography, focus, hover, or scrollbar rules.

### 3. Shared `formatApiError` helper in `ynwa-app/src/i18n/`
- **Decision:** Add `ynwa-app/src/i18n/errors.ts` exporting `ApiErrorMessages` (`Record<ApiErrorCode, string> & { unknown: string }`) and `formatApiError(error: unknown, dictionary: ApiErrorMessages): string` using `isApiError` from `../api/types`. Replace the duplicated `knownErrorMessages` + `errorMessageFor` blocks in `MatchSetupModal.svelte` and `MatchScreen.svelte`, and use it in `TeamSelectModal.svelte`.
- **Rationale:** Single source of truth for structured IPC error translation and safe unknown-code fallback; TypeScript enforces exhaustive `ApiErrorCode` coverage across all i18n error dictionaries.

### 4. `TeamSelectModal.svelte` lifecycle and single-selection behavior
- **Decision:**
  - **Fetch-on-open & stale-response guard:** On `open: false -> true`, increment `requestCounter`, reset `search = ''`, set `loading = true`, clear `errorMessage`, clear `teams`, and invoke `listTeams()`. Discard stale settlements whose `requestId !== requestCounter`. Keep the loading state logical (no animated spinner, `"Выбрать"` disabled, empty-state text suppressed).
  - **Initial selection:** If `selectedTeamId` is unset or no longer present in `loaded`, select `loaded[0]?.team_id ?? null`.
  - **Filter-aware selection:** Derive `filteredTeams` from `teams` and `search`. Whenever `!loading && !errorMessage`, if `filteredTeams.length === 0`, `canConfirm` is `false` (and `"Команды не найдены"` is rendered); if `filteredTeams.length > 0` and `selectedTeamId` is not in `filteredTeams`, update `selectedTeamId = filteredTeams[0].team_id` so the user always sees which team `"Выбрать"` / `Enter` will confirm.
  - **Confirmation (no-op in Stage 1 item 5):** Provide an optional `onselect?: (team: TeamSummary) => void` prop triggered by `"Выбрать"`, row `dblclick`, and `Enter` in the search input (only when `canConfirm` is true and the team is in `filteredTeams`). `HomeScreen.svelte` does not pass `onselect` (or passes a no-op), so confirming keeps the modal open with no navigation or side effect until item 6.
  - **Dismissal & focus:** Close on `"Отмена"`, top-right `✕`, `Escape`, or backdrop click; `HomeScreen.svelte` returns focus to `home-my-teams-btn` via `await tick()`.
  - **i18n keys:** Add `messages.teamSelect` in `src/i18n/ru.ts` (`title`, `closeLabel`, `searchLabel`, `searchPlaceholder`, `confirm`, `cancel`, `noTeams`, `noSearchResults`, `errors`).

## Test strategy

All frontend tests follow project rule 13 (stable `data-testid` locators, i18n dictionary references instead of duplicated copy literals, structural assertions, deterministic deferred promises instead of sleeps):

- **`ynwa-app/src/i18n/errors.test.ts`** (traces to `architecture`: *IPC DTO and Structured Error Translation Boundary*, `desktop-app`: *Edit Team Selection Modal*):
  - Parameterized over all `ApiErrorCode` values (`STORAGE_ERROR`, `SIMULATION_ERROR`, `NOT_IMPLEMENTED`) to verify exact dictionary lookup.
  - Verifies fallback to `dictionary.unknown` for unrecognized error codes, plain `Error` instances, strings, and `null`/`undefined`.
- **`ynwa-app/src/components/TeamSelectModal.test.ts`** (traces to `desktop-app`: *Edit Team Selection Modal*):
  - Loading state (controllable deferred `listTeams()`): `"Выбрать"` is disabled, list container is empty (no `"Нет доступных команд"`), and resolves cleanly to populated state with first team auto-selected and `"Выбрать"` enabled.
  - Stale response guard: closing and reopening before an earlier deferred `listTeams()` settles ignores the stale response.
  - Layout & minimal row content: no modal heading/header bar or column label, top-right `✕` positioned clear of the search input, each team row renders `display_name` only with no extra child elements, `"Выбрать"` precedes `"Отмена"`, IDE theme class (`modal-ide`) applied.
  - Search & filter-aware selection: filtering narrows the list; when the currently selected team is filtered out, selection switches to the first visible team; when filter matches nothing, `"Команды не найдены"` is displayed and `"Выбрать"` is disabled; clearing the filter restores selectable state.
  - Reopen behavior: reopening resets the search input to `''` and calls `listTeams()` again.
  - Empty list (`[]`) and backend error states (`STORAGE_ERROR` and unknown code fallback): show `"Нет доступных команд"` or localized error message respectively and disable `"Выбрать"`.
  - Confirmation triggers (`"Выбрать"` click, row `dblclick`, `Enter` in search input): invoke `onselect` with the selected `TeamSummary` when provided and perform no side effect / keep modal open when omitted (Stage 1 item 5 no-op); `Enter` does nothing while loading or when no team matches the filter.
  - Dismissal via `"Отмена"`, `✕`, `Escape`, and backdrop click invokes `onclose`.
- **`ynwa-app/src/components/HomeScreen.test.ts`** (traces to `desktop-app`: *Home Screen Layout*):
  - Replaces the old `"Мои команды"` no-op test with verifying that clicking `"Мои команды"` opens `team-select-dialog` and invokes `listTeams()`, and closing returns focus to `home-my-teams-btn`.
- **Existing regression suites (`MatchSetupModal.test.ts`, `MatchScreen.test.ts`)** (traces to `desktop-app`: *Match Team Selection and Launch*, *Match Playback Lifecycle*):
  - Must continue passing unchanged after extracting `TeamPickerColumn.svelte` and `formatApiError`.
- **Playwright E2E tests (`ynwa-app/e2e/team-select.spec.ts` and `ynwa-app/e2e/home.spec.ts`)** (traces to `desktop-app`: *Home Screen Layout*, *Edit Team Selection Modal*):
  - `e2e/home.spec.ts`: updates the Home screen test so clicking `"Мои команды"` opens `team-select-dialog` instead of asserting no dialog.
  - `e2e/team-select.spec.ts` (reusing `e2e/tauri-mock.ts`):
    - Opens from Home `"Мои команды"`, verifies layout (no headings/header bar or column label, `✕` positioned clear of the search input, `"Выбрать"` left of `"Отмена"`, IDE green accent styling distinct from UCL blue).
    - Deferred loading state: list empty and `"Выбрать"` disabled until released.
    - Search filtering, switching selection to first matching team, zero-match disabling `"Выбрать"`, confirming via `"Выбрать"` / `dblclick` / `Enter` as no-op (dialog remains open).
    - Empty team list state, `STORAGE_ERROR`, and unknown error code fallback.
    - Closing via `"Отмена"`, `✕`, `Escape`, and backdrop click with focus returning to `"Мои команды"`.
    - Reopening clears the search input and refetches `list_teams`.
- **Verification commands:** `npm run check`, `npm test`, `npm run test:e2e`, and `npm run build` in `ynwa-app/`.

## Risks / Trade-offs

- **Refactoring `MatchSetupModal` CSS/markup while adding `TeamSelectModal`** → Mitigated by keeping all existing `MatchSetupModal` `data-testid` attributes and UCL visual tokens intact and running the full Vitest + Playwright match-setup and match-playback suites.
- **Filter-driven selection mutation inside Svelte 5 `$effect`** → Updating `selectedTeamId` reactively when `filteredTeams` changes must avoid infinite reactive loops; keep the synchronization guard minimal (`if (filteredTeams.length > 0 && !filteredTeams.some(...))`) and cover it in component tests.

