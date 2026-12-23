# Design

## Context

See `proposal.md` for motivation and scope, and `context/arch/team-editor-decomposition.md` for the agreed multi-change plan. Currently:
- `ynwa-app/src/App.svelte` switches between `HomeScreen` and `MatchScreen`.
- `TeamSelectModal.svelte` already accepts an `onselect: (team: TeamSummary) => void` callback, but `HomeScreen.svelte` did not pass it, making confirmation a no-op.
- `ynwa-app/src/api/teams.ts` (`getTeam`, `saveTeam`) and `ynwa-app/src/api/simulation.ts` (`checkTeam`) are implemented and tested; all backend calls are isolated in `src/api/`.
- `ynwa-app/src/styles/` holds shared IDE tokens (`tokens.css`), reusable dialog/button styles (`components.css`), and screen-specific CSS (`screens.css`, `team-picker.css`, `match.css`).

## Goals / Non-Goals

**Goals:**
- Deliver a clean, self-contained Team Editor shell (`EditorScreen.svelte`) with zero pane content, ready for Changes 3 (pitch), 4 (code/errors), and 5 (skills) to mount directly into its left, center, and right pane slots.
- Model the editor session state machine (`src/editor/session.ts`) and splitter geometry (`src/editor/layout.ts`) as pure TypeScript modules so every state transition (position edit vs code edit, save, revert, check, error recovery, stale-response guarding) is thoroughly unit-tested even before Changes 3–4 add interactive editors.
- Follow the exact visual palette and conventions of `context/prototypes/css/editor.css` (green IDE theme, `46px` toolbar, crisp borders, splitters, collapsible inspector rail) while omitting prototype-only controls.
- Extend `e2e/tauri-mock.ts` to support `get_team` and `check_team` so Playwright E2E tests cover the full Home → Team Select → Editor → Home flow deterministically without shipping untested `save_team` mock paths before Change 3.

**Non-Goals:**
- 2D tactical pitch canvas or player selector (Change 3).
- Handlers accordion, preamble editor, or compiler errors panel (Change 4).
- Read-only player skills inspector content (Change 5).
- Keyboard shortcuts (`Ctrl+S`, `Ctrl+1`/`Ctrl+2`) or contextual help `?` buttons.
- Any Rust backend changes.

## Decisions

### 1. Screen routing in `App.svelte` and `HomeScreen.svelte`

- **Decision:** Extend the discriminated union `Screen` in `App.svelte` with `{ kind: 'editor'; team: TeamSummary }`, pass `onedit={openEditor}` to `HomeScreen`, and wire `TeamSelectModal`'s `onselect` in `HomeScreen` to close the modal and invoke `onedit(team)`.
- **Rationale:** Mirrors the existing `onstart` → `MatchScreen` flow in `App.svelte` and `HomeScreen.svelte` with zero global store boilerplate.

### 2. Pure editor session state module (`src/editor/session.ts`)

- **Decision:** Encapsulate the editor state transitions and `CheckTeamRequest` projection in a pure TypeScript module (`src/editor/session.ts`) used by `EditorScreen.svelte`:
  - `cloneTeam(team: TeamDetails): TeamDetails` (deep snapshot for `savedTeam` vs `draftTeam`).
  - `toCheckTeamRequest(team: TeamDetails): CheckTeamRequest` (extracts `{ preamble, players: [{ number, handlers }] }`).
  - `hasCodeChanged(saved: TeamDetails, draft: TeamDetails): boolean` (compares `preamble` and all 7 handlers across all players; revert always restores the entire `TeamDetails` — both positions and code — and uses `hasCodeChanged` only to decide whether `checkTeam` must re-run after reverting).
  - Explicit `CheckButtonState = 'idle' | 'checking' | 'ok' | 'error' | 'stale'` and pure transition functions:
    - `markPositionsEdited(state)` → `isDirty = true`, leaves `checkState` untouched.
    - `markCodeEdited(state)` → `isDirty = true`, `checkState = 'stale'` (clears red error dot).
    - `applyCheckResult(state, result)` → `checkState = result.errors.length > 0 ? 'error' : 'ok'`, stores `diagnostics`.
    - `applyCheckFailure(state)` → `checkState = 'stale'` (so "Проверить" stays bright/retryable).
    - `applySaveSuccess(state)` → `savedTeam = cloneTeam(draftTeam)`, `isDirty = false`, leaves `checkState` untouched.
    - `applyRevert(state)` → restores `draftTeam = cloneTeam(savedTeam)`, `isDirty = false`, returns `{ shouldRecheck: hasCodeChanged(prevDraft, savedTeam) }`.
- **Rationale:** Isolates all subtle state rules (position edit vs code edit, save independence from check, revert re-check, red dot clearing) into pure functions that can be exhaustively tested in `vitest` now and reused directly by Changes 3 and 4 without rewriting `EditorScreen`.

### 3. Request generation guards for async operations

- **Decision:** Track monotonically increasing counters (`loadSeq`, `checkSeq`, `saveSeq`) plus an `active` flag (set `false` on unmount or confirmed exit) in `EditorScreen.svelte`. Any promise resolving/rejecting with a stale sequence number or after exit is discarded silently.
- **Rationale:** Matches the pattern proven in `MatchScreen.svelte` and prevents race conditions when exiting while `getTeam` or `checkTeam` is in flight, or when editing code while an older `checkTeam` is still pending (if code changes while `checking`, incrementing `checkSeq` discards the outdated check result so `checkState` stays `'stale'`).

### 4. Reusable IDE modals (`EditorErrorModal.svelte` and `EditorConfirmModal.svelte`)

- **Decision:** Create two small IDE-themed modal components mirroring `MatchErrorModal.svelte` and `ExitMatchModal.svelte`:
  - `EditorErrorModal`: displays localized error title/message and a single close button (with backdrop click and `Escape` support).
  - `EditorConfirmModal`: parameterized by `title`, `message`, `confirmLabel`, `cancelLabel`, and `testIdPrefix` so both the "Revert changes?" and "Exit without saving?" confirmations share one component without duplicating dialog markup.
- **Rationale:** Keeps the shell consistent with the Match screen's modal UX while avoiding `window.confirm` from the prototype.

### 5. Splitter clamping and collapsible right panel (`src/editor/layout.ts`)

- **Decision:** Extract pure width-clamping helpers in `src/editor/layout.ts`:
  - Defaults: left pane `340px`, right pane `280px`, center pane minimum `260px`, left pane `[260px, 54% of workspace]`, right pane `[220px, 44% of workspace]`, always ensuring `workspaceWidth - leftWidth - rightWidth >= minCenterWidth` (accounting for splitter widths and collapsed rail width `34px`).
  - Provide `clampLeftPaneWidth`, `clampRightPaneWidth`, and `clampPaneWidthsForViewport(workspaceWidth, leftWidth, rightWidth, rightOpen)` so window resizing shrinks panes deterministically and ultra-narrow/zero viewports never produce `NaN` or negative widths.
  - `EditorScreen` stores `rightPanelOpen` (default `true`) and `rightPaneWidth` (preserved across collapse/expand). Collapsing sets `rightPanelOpen = false`, hides the center-right splitter, and renders the narrow vertical `«` rail without a heading; expanding restores `rightPanelOpen = true` with the saved `rightPaneWidth`.
- **Rationale:** Guarantees no pane can be dragged off-screen or crush the center pane, and keeps geometry logic unit-testable without a real layout engine.

### 6. Pane slot extensibility for Changes 3–5 and full component testability

- **Decision:** `EditorScreen.svelte` accepts optional Svelte 5 snippet props (`leftPane`, `centerPane`, `rightPane`) receiving the editor context (`team`, `onPositionsChange`, `onCodeChange`). In production during Change 2 no snippets are passed, so the three pane containers render empty; in Changes 3–5 each pane mounts into its slot, and in `EditorScreen.test.ts` a lightweight test wrapper exercises live dirty/save/revert/check/race paths through real Svelte reactivity.
- **Rationale:** Ensures 100% of `EditorScreen.svelte` code paths (including `saveTeam`, `Revert`, dirty `Back`, and in-flight `checkTeam` races) are reachable and tested in Change 2 rather than sitting untested until Change 3.

### 7. `e2e/tauri-mock.ts` extension

- **Decision:** Extend `TauriTeamsMockConfig` in `ynwa-app/e2e/tauri-mock.ts` with optional `getTeam` and `checkTeam` mock handlers (supporting static response, sequence of responses, `{ error }`, `{ deferred: true }`), helper controls (`isGetTeamPending`/`releaseGetTeam`, `isCheckTeamPending`/`releaseCheckTeam`, `getGetTeamCalls`, `getCheckTeamCalls`), and a `createMockTeamDetails(teamId, displayName)` factory producing a valid 11-player `TeamDetails` fixture. (`saveTeam` E2E mock controls are deferred to Change 3 when UI edits can trigger saves.)
- **Rationale:** Provides deterministic, timeout-free Playwright tests for every active IPC path in Change 2 without introducing dead mock code.

## Risks / Trade-offs

- **Empty pane slots in Change 2** → While Change 2's UI has no controls that mutate positions or code directly yet, all mutation/save/revert/check transitions are covered by `src/editor/session.test.ts` and `EditorScreen.test.ts` (including component-level checks with test callbacks or props where needed) and will be wired to live UI in Changes 3 and 4.
- **Viewport narrowing with custom splitter widths** → Re-clamping widths on `ResizeObserver` / window resize via `src/editor/layout.ts` ensures the center pane never collapses on smaller windows.

## Test strategy

All tests trace directly to the modified and added scenarios in `specs/desktop-app/spec.md`:

- **Pure editor session logic (`ynwa-app/src/editor/session.test.ts`):**
  - Parameterized state transition tests from every starting `checkState` (`idle`, `checking`, `ok`, `error`, `stale`) covering: `markPositionsEdited` (sets `isDirty`, preserves `checkState`), `markCodeEdited` (sets `isDirty`, sets `checkState = 'stale'`, clears red dot), `applyCheckResult` (0 errors → `'ok'`, `>= 1` errors → `'error'`, warnings only → `'ok'`), `applyCheckFailure` (`'stale'`), `applySaveSuccess` (clears `isDirty`, updates `savedTeam` snapshot, preserves `checkState`), `applyRevert` (restores entire `savedTeam` including both positions and code, clears `isDirty`, preserves `checkState` and returns `shouldRecheck: false` when only positions changed, returns `shouldRecheck: true` when preamble or any of the 7 handlers changed) → traces to *Button-indicators reflect clean check, compiler errors with a bright red dot, code edits, position edits, save, and revert*.
  - `toCheckTeamRequest` strips static/position fields and preserves `preamble` and all 11 players' 7 handlers; `hasCodeChanged` parameterized across `preamble` and all 7 handler fields (`true`) vs position/name/attribute edits (`false`); `cloneTeam` deep isolation verified across nested `play_positions`, `set_piece_positions`, `static_attributes`, `handlers`, and `players`.
- **Pure splitter layout logic (`ynwa-app/src/editor/layout.test.ts`):**
  - Parameterized clamping tests for `clampLeftPaneWidth`, `clampRightPaneWidth`, and `clampPaneWidthsForViewport` across wide, narrow, and ultra-narrow/zero viewports, expanded vs collapsed right panel, minimum/maximum bounds, and center-pane minimum width preservation without `NaN` or negative widths → traces to *Three-column shell supports pointer-draggable splitters with clamped bounds*.
- **i18n error dictionaries (`ynwa-app/src/i18n/errors.test.ts`):**
  - Parameterized tests verifying `ru.editor.loadErrors`, `ru.editor.checkErrors`, and `ru.editor.saveErrors` localize all 4 `ApiErrorCode` values (`INVALID_INPUT`, `STORAGE_ERROR`, `SIMULATION_ERROR`, `NOT_IMPLEMENTED`) and fall back to `unknown` → traces to *Load, check, and save failures display localized IDE error modals with appropriate recovery*.
- **Navigation & Team Select component tests (`App.test.ts`, `HomeScreen.test.ts`, `TeamSelectModal.test.ts`):**
  - Confirming a team via button, double-click, or `Enter` closes `TeamSelectModal` and transitions `App.svelte` to `EditorScreen` with the selected `TeamSummary`; closing via `Отмена`/`✕`/`Escape`/backdrop returns focus to Home → traces to *Confirming selection navigates to the Team Editor screen and closing works via all exit controls*.
- **EditorScreen component tests (`ynwa-app/src/components/EditorScreen.test.ts`):**
  - Toolbar structure: `display_name` on left, "Проверить", "Сохранить", "Отменить", "Назад" on right, zero prototype-only controls; empty left/center/right pane containers → traces to *Top toolbar displays team name on the left and action controls with Back on the right*.
  - Loading lifecycle: actions disabled while `getTeam` is pending; after `getTeam` resolves, `checkTeam` runs automatically; clean check → muted "Проверить" without red dot; compiler errors → muted "Проверить" with bright red dot → traces to *Entering the editor loads the team and runs an initial compilation check*.
  - Live editing, save, check, revert, and concurrency via snippet harness: position edits enable "Сохранить"/"Отменить" without changing "Проверить"; code edits brighten "Проверить" and clear red dot; manual "Проверить" checks draft without saving and disables while `checking` (preventing double-click); code edit while `checkTeam` is in-flight discards stale success/error and keeps `'stale'`; manual "Сохранить" saves without checking, disables while `saving`, and preserves `checkState`; Revert opens `EditorConfirmModal` (cancel keeps draft, confirm restores full `savedTeam` and re-checks only when code differed) → traces to *Button-indicators reflect clean check, compiler errors with a bright red dot, code edits, position edits, save, and revert*.
  - Error modals parameterized over `INVALID_INPUT`, `STORAGE_ERROR`, `SIMULATION_ERROR`, `NOT_IMPLEMENTED`, and unknown error for `getTeam` (closing exits to Home), `checkTeam` (closing stays in editor with "Проверить" active for retry), and `saveTeam` (closing stays in editor with draft preserved); modal dismissal verified via button, backdrop click, and `Escape` (with inner-card clicks ignored and `Escape` not exiting the editor) → traces to *Load, check, and save failures display localized IDE error modals with appropriate recovery*.
  - Pointer drag (`pointerdown` → `pointermove` → `pointerup` / `pointercancel`) on both splitters updates pane widths within bounds; right inspector collapse (`»`) hides center-right splitter and shows `«` rail without a heading, and clicking rail restores previous width and splitter → traces to *Three-column shell supports pointer-draggable splitters with clamped bounds* and *Right inspector panel collapses to a vertical rail and re-expands to its previous width*.
  - Exit while clean exits immediately and ignores late-settling `getTeam`/`checkTeam`/`saveTeam` responses; exit while dirty opens `EditorConfirmModal` (cancel stays, confirm exits without saving via button/backdrop/`Escape`) → traces to *Back exits immediately when clean, prompts when dirty, and discards stale in-flight responses*.
- **Playwright E2E tests (`ynwa-app/e2e/team-select.spec.ts`, `ynwa-app/e2e/team-editor.spec.ts`):**
  - Updated `team-select.spec.ts`: confirming via button, double-click, and `Enter` navigates to `EditorScreen` for the chosen team.
  - New `team-editor.spec.ts`: full Home → Team Select → Editor → Back flow with deferred `get_team`/`check_team`, clean vs error red-dot toolbar states, `get_team` error modal returning to Home, `check_team` error modal staying and retrying, pointer-dragging both splitters with clamped widths, collapsing/expanding the right inspector rail, and exiting while in-flight without errors.

