# Proposal

## Why

The desktop application currently exposes only team listing (`list_teams`) and batch match simulation (`run_match`), leaving no backend or frontend API contract to load, save, or compile a team for the upcoming Team Editor screen (Stage 1 of `context/arch/mvp-roadmap.md`, Change 1 of `context/arch/team-editor-decomposition.md`). Establishing the typed service, IPC, and frontend API contracts first isolates data modeling, serialization, and validation from UI work and preserves the future Stage 4–6 split between the CRUD team service and the simulation/compilation service.

## What Changes

- Extend `TeamService` in `ynwa-app-service` with asynchronous `get_team(team_id)` and `save_team(team_id, team)` backed by `FsTeamStorage::load_team` and `FsTeamStorage::save_team`, using service-owned domain structs (no raw `ynwa-core` or `ynwa-repository` types leaked across the service boundary), validating `team_id` as a non-blank identifier of Latin letters, digits, spaces, hyphens, and underscores, and allowing uncompilable FootballScript drafts and empty player names to be saved.
- Extend `SimulationService` in `ynwa-app-service` with asynchronous `check_team(request)` backed by `ynwa_fs_compiler::team::assemble_team` (with standard football `AnalysisConfig`), returning structured source compilation diagnostics (errors and warnings with typed location `preamble` or `handler(player, handler_id)`, 1-based line/column, severity, and rendered `Display` message) without writing to storage.
- Add `ServiceError::InvalidInput` / `ApiErrorCode::InvalidInput` (`INVALID_INPUT`) to distinguish malformed request payloads (such as invalid `team_id`, invalid roster shape, or out-of-range static attributes) from FootballScript compiler diagnostics (`Ok(CheckTeamResult)`) and storage/simulation failures.
- Expose Tauri IPC commands `get_team`, `save_team`, and `check_team` in `ynwa-app/src-tauri` with explicit request/response DTOs in `dto.rs`, delegating to `AppState.team_service` and `AppState.simulation_service` and mapping failures to `ApiErrorDto`.
- Add matching TypeScript DTOs, `INVALID_INPUT` i18n error entries, and typed API wrappers (`getTeam`, `saveTeam` in `ynwa-app/src/api/teams.ts`, `checkTeam` in `ynwa-app/src/api/simulation.ts`).
- Keep all UI components and screen navigation unchanged in this change.

## Capabilities

### New Capabilities
<!-- None; this change extends the existing desktop-app capability. -->

### Modified Capabilities
- `desktop-app`:
  - Add requirement **Async Team Load and Save Service** with scenarios:
    - *Loading a full team by opaque identifier*
    - *Saving an edited team including uncompilable FootballScript drafts*
    - *Rejecting invalid request payloads with invalid-input errors and storage failures with storage errors*
  - Add requirement **Team FootballScript Compilation Check Service** with scenarios:
    - *Checking a valid team returns no errors and preserves compiler warnings*
    - *Checking a team with preamble or handler errors returns structured diagnostics with locations*
    - *Rejecting malformed check requests with invalid-input errors*
  - Add requirement **IPC Team Editor Commands and Frontend API** with scenarios:
    - *Loading and saving a team through `get_team` and `save_team` IPC commands*
    - *Checking a team through the `check_team` IPC command*
    - *Consuming team editor contracts exclusively through `src/api/`*

## Impact

- `ynwa-app-service` (`Cargo.toml`, `src/lib.rs`, team/simulation service modules and unit tests): adds direct dependency on `ynwa-fs-compiler`, `ServiceError::InvalidInput`, new service structs, and async trait methods.
- `ynwa-app/src-tauri` (`src/dto.rs`, `src/commands.rs`, `src/lib.rs`, unit tests): adds `ApiErrorCode::InvalidInput`, `get_team`, `save_team`, and `check_team` IPC commands and DTOs.
- `ynwa-app` (`src/api/types.ts`, `src/api/teams.ts`, `src/api/simulation.ts`, `src/i18n/ru.ts`, API unit tests): adds `INVALID_INPUT` error code/copy, typed frontend wrappers, and contract tests.
- `openspec/specs/desktop-app/spec.md`: updated via delta spec upon sync/archive.

