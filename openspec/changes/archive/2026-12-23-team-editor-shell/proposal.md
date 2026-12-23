# Proposal

## Why

With the backend and frontend API contracts for `get_team`, `save_team`, and `check_team` in place, confirming a team in the Edit Team Selection modal is still a no-op and no Team Editor screen exists yet. Building the Team Editor screen shell first (Change 2 of `context/arch/team-editor-decomposition.md`) delivers end-to-end navigation, team loading/checking/saving/reverting/exiting lifecycle, the top toolbar, resizable 3-column layout, and collapsible right inspector container without mixing in canvas or code-editor complexity.

## What Changes

- Wire team selection confirmation in `TeamSelectModal` (button click, row double-click, `Enter` in search input) through `HomeScreen` and `App.svelte` to close the modal and navigate to the new `EditorScreen` for the selected team.
- Implement `EditorScreen` in the green IDE theme with:
  - Top toolbar showing `display_name` on the left and independent "Проверить", "Сохранить", "Отменить", and "Назад" controls on the right (omitting prototype-only skills button, tactic/version selectors, match launch button, and separate dirty/compile toolbar dots).
  - Pure editor session state machine (`src/editor/session.ts`) and splitter layout clamping helpers (`src/editor/layout.ts`) supporting independent button-indicator states (`ok`, `error` with bright red dot, `stale`, `checking`, `saved`, `dirty`, `saving`), revert confirmation, exit confirmation when dirty, and stale in-flight response discarding.
  - Background loading via `getTeam(team_id)` immediately followed by initial `checkTeam(...)`, with styled IDE-themed error and confirmation modals (`EditorErrorModal`, `EditorConfirmModal`).
  - Three-column workspace shell with empty structural pane containers for the upcoming left (pitch), center (code/errors), and right (inspector) panes, pointer-draggable vertical splitters between left/center and center/right, and a collapsible right inspector panel (`»` collapse button and `«` collapsed rail without an "Инспектор" heading).
- Extend `ynwa-app/e2e/tauri-mock.ts` to mock `get_team` and `check_team` (with deferred responses, error injection, and call recording; `save_team` mock support is deferred to Change 3 when UI edits can trigger saves), update `ynwa-app/e2e/team-select.spec.ts` for navigation on confirm, and add `ynwa-app/e2e/team-editor.spec.ts`.
- Keep all Rust crates unchanged and leave left/center/right pane contents empty for Changes 3, 4, and 5.

## Capabilities

### New Capabilities
<!-- None; this change extends the existing desktop-app capability. -->

### Modified Capabilities
- `desktop-app`:
  - Replace requirement **Edit Team Selection Modal** with **Edit Team Selection and Launch** (updating confirmation from a shell-stage no-op to navigating to the Team Editor screen).
  - Add requirement **Team Editor Shell Layout, Splitters, and Collapsible Inspector** with scenarios:
    - *Top toolbar displays team name on the left and action controls with Back on the right*
    - *Three-column shell supports pointer-draggable splitters with clamped bounds*
    - *Right inspector panel collapses to a vertical rail and re-expands to its previous width*
  - Add requirement **Team Editor Lifecycle, Button-Indicators, and Confirmation Modals** with scenarios:
    - *Entering the editor loads the team and runs an initial compilation check*
    - *Button-indicators reflect clean check, compiler errors with a bright red dot, code edits, position edits, save, and revert*
    - *Load, check, and save failures display localized IDE error modals with appropriate recovery*
    - *Back exits immediately when clean, prompts when dirty, and discards stale in-flight responses*

## Impact

- `ynwa-app/src/App.svelte`, `ynwa-app/src/components/HomeScreen.svelte`, `ynwa-app/src/components/TeamSelectModal.svelte` (navigation wiring and tests).
- `ynwa-app/src/components/EditorScreen.svelte`, `EditorConfirmModal.svelte`, `EditorErrorModal.svelte`, `ynwa-app/src/editor/session.ts`, `ynwa-app/src/editor/layout.ts`, `ynwa-app/src/styles/editor.css`, `ynwa-app/src/i18n/ru.ts`, and unit tests.
- `ynwa-app/e2e/tauri-mock.ts`, `ynwa-app/e2e/team-select.spec.ts`, `ynwa-app/e2e/team-editor.spec.ts`.
- `openspec/specs/desktop-app/spec.md` (updated via delta spec upon sync/archive).
