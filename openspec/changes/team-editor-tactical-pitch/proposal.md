# Proposal

## Why

The Team Editor shell (`team-editor-shell`) currently leaves its left pane empty, so users cannot view or edit tactical formations, select an active player, or assign set-piece takers (`"on_ball"`). Implementing the left 2D tactical pitch editor and player selector (Change 3 of `context/arch/team-editor-decomposition.md`, Stage 1 item 6 of `context/arch/mvp-roadmap.md`) makes tactical position editing, reverting, and persisting end-to-end usable while keeping the center code editor and right skills inspector cleanly isolated for Changes 4 and 5.

## What Changes

- Add pure tactical pitch domain, coordinate, and canvas-rendering modules under `ynwa-app/src/editor/`:
  - `pitchModel.ts`: all 10 real engine modes (2 paired play modes `basic+attack` / `basic+defence` and 8 single set-piece modes: `kick off own/opp`, `goal kick own/opp`, `corner own/opp left/right`), grid notation parsing/formatting (`A1..Z40` on `26×40` grid, own goal at bottom row `1`, opponent goal at top row `40`), static ball orientation points for set pieces, and `"on_ball"` taker lookup and role-swap mutation (assigning a new taker swaps the former taker onto the new taker's freed cell).
  - `pitchRenderer.ts`: 2D `<canvas>` geometry/hit-testing (`cellToPx`, `pxToCell`, `computePitchMetrics`, `hitTestPitchMarker`) and rendering (discrete `26×40` grid, `A..Z`/`1..40` labels, hover crosshair, regulation pitch markings, paired arrows + ghost markers for play modes, 10 positional markers on `own` set pieces / 11 on `opp` set pieces, static set-piece ball landmark, selected-player highlight, and red compiler-error badges on players with handler errors).
- Implement `TacticalPitchPane.svelte` and mount it into `EditorScreen.svelte`'s left pane slot:
  - Compact 10-mode selector bar grouped into Play (`Атака`, `Защита`) and Set Pieces (8 buttons).
  - Responsive `<canvas>` supporting pointer click to select a player and pointer drag-and-drop snapped to `A1..Z40` cells (mutating `play_positions` or `set_piece_positions` via `onPositionsChange`).
  - Fixed-height bottom bar under the pitch (preventing canvas height jumps across modes): legend in play modes, dedicated `"on_ball"` taker slot (`Исполнитель: [⚽ NN]` + `Назначить #MM` button) in the 4 `own` set-piece modes, and neutral caption in the 4 `opp` set-piece modes.
- Track `selectedPlayerNumber` (default `1`) and per-player compiler error set in `EditorScreen.svelte` / `EditorPaneContext` so upcoming center and right panes read the same selection, and keep `EditorScreen`'s `leftPane` snippet overrideable for unit tests.
- Extend `ynwa-app/e2e/tauri-mock.ts` with `save_team` mock support (deferred responses, error injection, call recording) and expand `ynwa-app/e2e/team-editor.spec.ts` to cover end-to-end position dragging, `"on_ball"` reassignment, reverting, and saving.
- Keep all Rust crates unchanged and leave center and right pane contents empty for Changes 4 and 5.

## Capabilities

### New Capabilities
<!-- None; this change extends the existing desktop-app capability. -->

### Modified Capabilities
- `desktop-app`:
  - Modify requirement **Team Editor Shell Layout, Splitters, and Collapsible Inspector**:
    - Update the left pane description in *Top toolbar displays team name on the left and action controls with Back on the right* from an empty container to the 2D tactical pitch pane (while center and right panes remain empty).
  - Add requirement **Team Editor Tactical Pitch and Set-Piece Taker Slot** with scenarios:
    - *Switching across all 10 real engine modes renders the corresponding formation and static set-piece ball landmark*
    - *Clicking and dragging markers selects players and updates grid coordinates while marking the editor dirty without invalidating code check*
    - *Own set-piece modes display 10 positional markers on the pitch and a dedicated taker slot below that supports selection and role swap*
    - *Saving and reverting persist or restore tactical positions and set-piece taker assignments*
    - *Players with compiler errors display error badges on pitch markers and in the taker slot*

## Impact

- `ynwa-app/src/editor/pitchModel.ts`, `pitchModel.test.ts`, `pitchRenderer.ts`, `pitchRenderer.test.ts`, `session.ts`.
- `ynwa-app/src/components/TacticalPitchPane.svelte`, `TacticalPitchPane.test.ts`, `EditorScreen.svelte`, `EditorScreen.test.ts`.
- `ynwa-app/src/styles/editor.css`, `ynwa-app/src/i18n/ru.ts`.
- `ynwa-app/e2e/tauri-mock.ts`, `ynwa-app/e2e/team-editor.spec.ts`.
- `openspec/specs/desktop-app/spec.md` (updated via delta spec upon sync/archive).

