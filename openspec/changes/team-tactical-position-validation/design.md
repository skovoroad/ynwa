# Design

## Context

See `proposal.md` for motivation and scope. Currently:
- `ynwa-football/src/lib.rs` defines `PLAY_POSITION_KEYS`, `SET_PIECE_KEYS`, `ON_BALL_REQUIRED_KEYS`, and `DEFAULT_GRID_DIMENSIONS` (`26×40`), and validates them inside `FootballWorldBuilder` at match startup.
- `ynwa-app-service/src/lib.rs` validates `team_id`, 11 unique player numbers `1..=11`, and static attribute bounds `10..=100` in `FsTeamService::save_team`, but does not yet validate `play_positions` or `set_piece_positions` in `get_team` or `save_team`.
- `ynwa-app/src/components/EditorScreen.svelte` calls `getTeam(team.team_id)` and already handles load failures by displaying `EditorErrorModal` (`messages.editor.loadErrors`) and returning to the Home screen on close.

## Goals / Non-Goals

**Goals:**
- Enforce identical tactical position invariants at both boundaries:
  1. Backend (`ynwa-app-service`): `get_team` returns `ServiceError::Storage` on corrupted stored positions; `save_team` returns `ServiceError::InvalidInput` before touching storage.
  2. Frontend (`ynwa-app`): load-time `validateTeamPositions(team)` runs immediately after `getTeam` in `EditorScreen.svelte` and routes violations through the existing load-error modal without invoking `checkTeam` or rendering the pitch.
- Reuse existing canonical key constants and `GridCell` parsing in Rust rather than re-implementing grid notation rules.

**Non-Goals:**
- Silent drawing fallbacks in `pitchModel.ts` / `pitchRenderer.ts` / `TacticalPitchPane.svelte`.
- Validating FootballScript compilation on `get_team` or `save_team` (uncompilable FootballScript drafts remain saveable).

## Decisions

### 1. Shared Rust tactical position validator in `ynwa-app-service`

- **Decision:** Add a single helper `validate_team_positions(players: &[TeamPlayer]) -> Result<(), String>` in `ynwa-app-service` that checks:
  - Every player has all keys in `ynwa_football::PLAY_POSITION_KEYS`, each parsing as a valid `GridCell` within `ynwa_football::DEFAULT_GRID_DIMENSIONS` (`26×40`) (never `"on_ball"`).
  - Every player has all keys in `ynwa_football::SET_PIECE_KEYS`; for `"on_ball"` values, the key must be an `own` key (`kick off own`, `goal kick own`, `corner own left`, `corner own right`), and all non-`"on_ball"` values must parse as a valid `GridCell` within `26×40`.
  - Across the 11 players, each of the 4 `own` set-piece keys has **exactly one** `"on_ball"` player and each of the 4 `opp` set-piece keys has **zero** `"on_ball"` players.
- **Error mapping:**
  - In `FsTeamService::get_team`: `validate_team_positions(&details.players).map_err(ServiceError::Storage)?;`
  - In `FsTeamService::save_team`: `validate_team_positions(&team.players).map_err(ServiceError::InvalidInput)?;` (called before `self.storage.save_team`).
- **Note on existing `FsTeamService` tests:** Existing test fixtures in `fs_team_service_tests.rs` that only populated a subset of `set_piece_positions` will be updated to declare all 8 canonical set-piece keys (with valid `"on_ball"` on the 4 `own` keys).

### 2. Frontend load-time validation (`validateTeamPositions`)

- **Decision:** Add `validateTeamPositions(team: TeamDetails): string | null` in `ynwa-app/src/editor/pitchModel.ts` (reusing `PITCH_MODES` and `parseGridCell` so key lists are defined once on the frontend), returning a descriptive error string on violation or `null` when valid.
- **Integration in `EditorScreen.svelte`:** Inside `loadTeam()`, immediately after `getTeam(team.team_id)` resolves (before setting `session` or calling `runCheck()`), check `validateTeamPositions(loaded)`. If non-null, treat it as a load failure (`errorModal = { kind: 'load', message: messages.editor.loadErrors.STORAGE_ERROR }`), so closing the modal returns to Home and the pitch never renders invalid data.

## Risks / Trade-offs

- **Key-list duplication between Rust and TypeScript** → Mitigated by keeping both declarative over the same 3 play + 8 set-piece keys and covering all keys with parameterized unit tests on both sides.

## Test strategy

All tests trace directly to the scenarios in `specs/desktop-app/spec.md`:

- **Backend service tests (`ynwa-app-service/src/fs_team_service_tests.rs`):**
  - Parameterized `get_team` failure tests: missing each `play_positions` key (`basic`, `attack`, `defence`), missing each of the 8 `set_piece_positions` keys, invalid/out-of-bounds/range cell (`""`, `"A0"`, `"Z41"`, `"A1:B2"`), `"on_ball"` on a play key, `"on_ball"` on each `opp` key, `0` `"on_ball"` players on each `own` key, and `2` `"on_ball"` players on each `own` key → all return `Err(ServiceError::Storage(_))` → traces to *Backend `get_team` rejects corrupted or incomplete tactical positions as storage errors*.
  - Parameterized `save_team` failure tests covering the exact same matrix → all return `Err(ServiceError::InvalidInput(_))` and do not modify existing files on disk → traces to *Backend `save_team` rejects invalid tactical position payloads as invalid-input errors*.
- **Frontend unit & component tests (`ynwa-app/src/editor/pitchModel.test.ts`, `ynwa-app/src/components/EditorScreen.test.ts`):**
  - Parameterized `validateTeamPositions` tests covering valid 11-player team (`null`) and every violation category (wrong roster size, missing play/set-piece key, invalid/out-of-bounds/range cell, `"on_ball"` on play/`opp` key, `0` or `2` `"on_ball"` on `own` key) → traces to *Frontend editor validates loaded tactical positions at load time and surfaces a load error modal on failure*.
  - `EditorScreen.test.ts`: when `getTeam` resolves with invalid tactical positions, `EditorScreen` does not call `checkTeam`, does not render the pitch, opens `EditorErrorModal` with `messages.editor.loadErrors.STORAGE_ERROR`, and returns to Home when closed.
- **Playwright E2E (`ynwa-app/e2e/team-editor.spec.ts`):**
  - Loading a mocked team with corrupted tactical positions shows `editor-error-dialog` and closing returns to Home.

