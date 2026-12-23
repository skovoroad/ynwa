# Design

## Context

See `proposal.md` for motivation and scope, `context/arch/team-editor-decomposition.md` for the agreed multi-change plan, and `openspec/specs/coordinate-system/spec.md` for the canonical `26×40` grid (`A..Z` left to right, row `1` own goal at bottom, row `40` opponent goal at top). Currently:
- `EditorScreen.svelte` renders a 3-column shell with optional `leftPane`/`centerPane`/`rightPane` snippets, owns `session` (`savedTeam`, `draftTeam`, `isDirty`, `checkState`, `diagnostics`), and handles `getTeam`, `checkTeam`, `saveTeam`, revert, and exit.
- `ynwa-app/src/api/teams.ts` (`saveTeam`) is implemented and tested, while `ynwa-app/e2e/tauri-mock.ts` does not yet mock `save_team`.
- `context/prototypes/js/renderers/tactical-pitch.js` provides the visual reference for the IDE dark turf (`#0c1714`), `26×40` grid, axis labels, hover crosshair, square player markers, pair-mode arrows/ghost markers, and red error dots.

## Goals / Non-Goals

**Goals:**
- Separate pure tactical pitch data/coordinate transformations (`src/editor/pitchModel.ts`) and canvas geometry/rendering (`src/editor/pitchRenderer.ts`) from the Svelte UI component (`TacticalPitchPane.svelte`) so every rule is fast, deterministic, and unit-tested without browser flakiness.
- Map all 11 real engine position keys (`basic`/`attack`/`defence` + 8 `set_piece_positions` keys) across the 10 pitch modes (2 paired play modes + 8 set-piece modes) directly with zero prototype-only synthetic keys.
- Guarantee the engine's `"on_ball"` invariant via the dedicated taker slot below the pitch (role swap onto the freed cell) while preventing any layout height jump between modes.
- Keep `selectedPlayerNumber` (default `1`) and `errorPlayerNumbers` in `EditorScreen` / `EditorPaneContext` so Changes 4 and 5 plug in seamlessly.
- Add `save_team` support to `e2e/tauri-mock.ts` and cover live position editing, `"on_ball"` reassignment, revert, and save in Playwright.

**Non-Goals:**
- Center panel code editor (handlers accordion, preamble, compiler errors list — Change 4).
- Right panel read-only skills inspector (Change 5).
- Contextual `?` help buttons or keyboard shortcuts.
- Any Rust backend changes.

## Decisions

### 1. Real engine pitch modes and ball landmarks (`src/editor/pitchModel.ts`)

- **Decision:** Define a data-driven `PITCH_MODES` registry covering all 10 modes in two groups:
  - **Play (`kind: 'pair'`, `group: 'play'`):**
    - `play_attack`: `baseKey: 'basic'`, `shiftKey: 'attack'`, `tone: 'attack'`
    - `play_defence`: `baseKey: 'basic'`, `shiftKey: 'defence'`, `tone: 'defense'`
  - **Set pieces (`kind: 'set_piece'`, `group: 'setpiece'`):**
    - `kick_off_own` (`key: 'kick off own'`, `requiresOnBall: true`, `tone: 'attack'`, `ballLandmark: { c: 13.5, r: 20.5 }`)
    - `kick_off_opp` (`key: 'kick off opp'`, `requiresOnBall: false`, `tone: 'defense'`, `ballLandmark: { c: 13.5, r: 20.5 }`)
    - `goal_kick_own` (`key: 'goal kick own'`, `requiresOnBall: true`, `tone: 'attack'`, `ballLandmark: { c: 13.5, r: 3 }`)
    - `goal_kick_opp` (`key: 'goal kick opp'`, `requiresOnBall: false`, `tone: 'defense'`, `ballLandmark: { c: 13.5, r: 38 }`)
    - `corner_own_left` (`key: 'corner own left'`, `requiresOnBall: true`, `tone: 'attack'`, `ballLandmark: { c: 1, r: 40 }`)
    - `corner_own_right` (`key: 'corner own right'`, `requiresOnBall: true`, `tone: 'attack'`, `ballLandmark: { c: 26, r: 40 }`)
    - `corner_opp_left` (`key: 'corner opp left'`, `requiresOnBall: false`, `tone: 'defense'`, `ballLandmark: { c: 1, r: 1 }`)
    - `corner_opp_right` (`key: 'corner opp right'`, `requiresOnBall: false`, `tone: 'defense'`, `ballLandmark: { c: 26, r: 1 }`)
- **Rationale:** Matches `ynwa-football/src/lib.rs` (`PLAY_POSITION_KEYS`, `SET_PIECE_KEYS`, `ON_BALL_REQUIRED_KEYS`) 1-to-1 and gives clear visual orientation for left/right corners and own/opp restarts.

### 2. Grid notation parsing and formatting (`src/editor/pitchModel.ts`)

- **Decision:** Implement `parseGridCell(raw: string): GridCell | null` (accepting uppercase/lowercase `A1..Z40`, rejecting empty strings, ranges like `A1:B2`, `on_ball`, `A0`, `A41`, `AA1`) and `formatGridCell(cell: GridCell): string` (clamped to `1..=26`, `1..=40`, uppercase `A1..Z40`).
- **Boundary assumption:** Load-time validation of tactical position completeness and `"on_ball"` invariants (both backend and frontend) is tracked in the dedicated change `team-tactical-position-validation`; the pitch model and renderer operate on valid tactical positions without silent drawing fallbacks (`basic`/`N20`) or self-healing mutations.

### 3. Dedicated `"on_ball"` taker slot and role-swap mutation (`src/editor/pitchModel.ts`)

- **Decision:** Provide pure helpers:
  - `findSetPieceTaker(team, key): number | null` — returns the player number whose `set_piece_positions[key] === 'on_ball'`.
  - `movePlayerPosition(team, playerNumber, source, key, cell): TeamDetails` — returns a cloned `TeamDetails` with the updated `formatGridCell(cell)` (no-op if unchanged).
  - `assignSetPieceTaker(team, key, newTakerNumber): TeamDetails` — returns a cloned `TeamDetails` where:
    - if `newTakerNumber` is already the taker, returns unchanged;
    - otherwise, records the newly assigned taker's current cell for `key`, sets `newTaker.set_piece_positions[key] = 'on_ball'`, and moves the previous taker onto that freed cell.
- **Bottom bar layout:** Fixed-height footer strip under `<canvas>` (same height in all 10 modes so canvas dimensions never jump):
  - Play modes: legend dots (`Стандартная` + `Атака ↑` / `Защита ↓`).
  - 4 `own` set-piece modes: taker label + clickable square badge `[⚽ NN]` (styled like a pitch marker, highlighted when selected, shows red error dot if `errorPlayers.has(NN)`) + button `Назначить #MM` (disabled when selected player is already the taker).
  - 4 `opp` set-piece modes: neutral caption (`Чужой стандарт · все 11 на позициях`).
- **Rationale:** Keeps all 10 positional markers on the pitch freely draggable, makes the `"on_ball"` role unmistakable, preserves the 10-player formation on swap, and keeps canvas height rock-solid across mode switches.

### 4. Canvas geometry, hit-testing, and rendering (`src/editor/pitchRenderer.ts`)

- **Decision:** Mirror the clean separation used by `src/match/renderer2d.ts`:
  - `computePitchMetrics(availW, availH, dpr)` computes integer square `cell` size (`>= 1`) and padding (`padL`, `padR`, `padT`, `padB`) for `26×40`, returning `null` if container has zero size.
  - `cellToPx(metrics, c, r)` and `pxToCell(metrics, x, y)` (clamped to `1..=26`, `1..=40`).
  - `hitTestPitchMarker(metrics, team, mode, selectedPlayerNumber, mx, my)`:
    - tests selected player first (matching draw order where selected player is rendered last on top);
    - in pair modes, tests base markers before shifted ghost markers so dragging a co-located base/shifted pair grabs the base marker predictably;
    - in `own` set-piece modes, skips any player with `set_piece_positions[key] === 'on_ball'` (drawn in the bottom slot, not on the pitch).
  - `drawTacticalPitch(ctx, metrics, params)` draws background, hover crosshair, `26×40` grid, `A..Z` & `1..40` labels, regulation pitch lines & goals, static ball landmark in set-piece modes, markers/arrows/ghosts, selected halo, and red error dots for `errorPlayerNumbers`.
- **Rationale:** Pure functions with injected `CanvasRenderingContext2D` allow fast, exact unit tests in `vitest` (`pitchRenderer.test.ts`) covering all 10 modes, hit-test priority, and error dots.

### 5. `EditorScreen` integration (`selectedPlayerNumber`, `errorPlayerNumbers`, `leftPane`)

- **Decision:**
  - Add `selectedPlayerNumber` (default `1`, reset to `1` on team load) and `onSelectPlayer(number: number)` + `errorPlayerNumbers: ReadonlySet<number>` (derived from `session.diagnostics.errors` where `location.scope === 'handler'`) to `EditorPaneContext` in `src/editor/session.ts`.
  - In `EditorScreen.svelte`, render `<TacticalPitchPane ... />` by default inside `editor-left-pane` when `session` is loaded and no custom `leftPane` snippet prop is passed (keeping the `leftPane` snippet override so existing `EditorScreen.test.ts` snippet-harness tests continue working unchanged).
  - Re-measure/redraw `TacticalPitchPane`'s canvas via `ResizeObserver` on `.pitch-canvas-wrap` so dragging the left splitter or resizing the window immediately rescales the pitch cleanly.

### 6. `e2e/tauri-mock.ts` `save_team` extension

- **Decision:** Add `saveTeam` mock config (`{ error?, deferred? } | Array<...>`) and controls (`isSaveTeamPending`, `releaseSaveTeam`, `getSaveTeamCalls`) to `ynwa-app/e2e/tauri-mock.ts` (matching the existing `getTeam`/`checkTeam` pattern).
- **Rationale:** Enables deterministic Playwright E2E testing of live position dragging, `"on_ball"` reassignment, revert, and save (including verifying the exact `TeamDetails` payload sent to `save_team`).

## Risks / Trade-offs

- **Canvas coordinate testing in Playwright** → Because `<canvas>` pixels are opaque to DOM selectors, `TacticalPitchPane` can expose lightweight read-only `data-selected-player`, `data-pitch-mode`, and `data-taker-player` attributes (plus predictable geometry from `getBoundingClientRect`) so E2E tests drag actual markers cleanly and verify the exact persisted `TeamDetails` payload captured by `getSaveTeamCalls()`.
- **Existing `EditorScreen.test.ts` assertion on empty left pane** → One test in `EditorScreen.test.ts` currently asserts `editor-left-pane` is empty; it will be updated to assert that `editor-left-pane` renders `TacticalPitchPane` once loaded while `editor-center-pane` and `editor-right-body` remain empty.

## Test strategy

All tests trace directly to the modified and added scenarios in `specs/desktop-app/spec.md`:

- **Pure pitch model (`ynwa-app/src/editor/pitchModel.test.ts`):**
  - Parameterized `parseGridCell` and `formatGridCell` across boundaries (`A1`, `Z40`, lowercase `g24`, clamping, invalid/empty/out-of-bounds/range/`on_ball` inputs returning `null`).
  - `PITCH_MODES` completeness check: all 10 real engine modes present, exact keys matching `basic`/`attack`/`defence` and all 8 `set_piece_positions`, exact `requiresOnBall` flags (4 `own` = `true`, 4 `opp` = `false`), and ball landmark coordinates for all 8 set pieces.
  - `movePlayerPosition` immutability (updates target play/set-piece key without mutating original team; no-op when cell unchanged).
  - `findSetPieceTaker` and `assignSetPieceTaker` parameterized across all 4 `own` keys: normal role swap (new taker gets `"on_ball"`, old taker moves to new taker's freed cell) and assigning current taker (no-op) → traces to *Own set-piece modes display 10 positional markers on the pitch and a dedicated taker slot below that supports selection and role swap*.
- **Pure pitch renderer & hit-test (`ynwa-app/src/editor/pitchRenderer.test.ts`):**
  - `computePitchMetrics`, `cellToPx`, `pxToCell` round-trip and clamping (`< 0` and `> canvas` bounds, zero-size container returning `null`).
  - `hitTestPitchMarker` priority: selected player beats overlapping unselected player; base marker beats co-located shifted marker in pair modes; shifted marker hit when separated; `"on_ball"` taker skipped on `own` set pieces; miss outside hit radius returns `null`.
  - `drawTacticalPitch` with mock `CanvasRenderingContext2D` across pair modes (`attack`, `defence`), `own` set-piece mode (10 markers + ball landmark), `opp` set-piece mode (11 markers + ball landmark), hover crosshair, and compiler-error dots → traces to *Switching across all 10 real engine modes renders the corresponding formation and static set-piece ball landmark* and *Players with compiler errors display error badges on pitch markers and in the taker slot*.
- **Session error-player derivation (`ynwa-app/src/editor/session.test.ts`):**
  - Deriving `errorPlayerNumbers` from `CheckTeamResult` (handler errors included, preamble errors excluded, warnings excluded, null diagnostics → empty set) → traces to *Players with compiler errors display error badges on pitch markers and in the taker slot*.
- **Component tests (`ynwa-app/src/components/TacticalPitchPane.test.ts`, `EditorScreen.test.ts`):**
  - Mode bar renders all 10 modes in Play / Set-Piece groups, switches active mode, and swaps bottom bar between legend (play), taker slot (`own` set pieces), and neutral caption (`opp` set pieces).
  - Pointer click selects a player; pointer drag (`pointerdown` → `pointermove` → `pointerup`/`pointercancel`) snaps to new cell and emits updated `TeamDetails`; dragging in `EditorScreen` marks `isDirty` (enabling "Сохранить" and "Отменить") while keeping "Проверить" unchanged.
  - Clicking taker badge `[⚽ NN]` selects taker and disables assign button; selecting another player enables `Назначить #MM`; clicking assign swaps `"on_ball"` and emits updated `TeamDetails`; error badge appears on taker badge when taker has handler errors.
  - Updated `EditorScreen.test.ts`: default `leftPane` renders `TacticalPitchPane` (center and right remain empty), `selectedPlayerNumber` defaults to `1` and resets on load, and `Revert` / `Save` round-trip real pitch edits → traces to all 5 new scenarios and the modified layout scenario.
- **Playwright E2E tests (`ynwa-app/e2e/team-editor.spec.ts`):**
  - Switching across play and set-piece modes preserves canvas height and updates bottom bar (legend / taker slot / opp caption).
  - Dragging a player marker on `<canvas>` enables "Сохранить" and "Отменить" without changing "Проверить"; clicking "Сохранить" sends the updated grid cell in `save_team` (verified via `getSaveTeamCalls`); confirming "Отменить" restores positions without calling `check_team`.
  - In an `own` set-piece mode, selecting another player and clicking "Назначить" swaps the taker badge and persists `"on_ball"` + swapped cell on "Сохранить".

