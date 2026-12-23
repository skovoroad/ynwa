## ADDED Requirements

### Requirement: Async Team Load and Save Service

The application service layer SHALL extend `TeamService` with asynchronous `get_team(team_id)` and `save_team(team_id, team)` operations over service-owned team data types (opaque `team_id`, `display_name`, `preamble`, and 11 players with static attributes, play positions, set-piece positions, and all 7 FootballScript handlers). `team_id` MUST be a non-blank identifier containing only Latin letters, digits, spaces, hyphens, and underscores. The service SHALL allow uncompilable FootballScript drafts and empty player names to be saved while validating roster integrity and static attribute bounds.

#### Scenario: Loading a full team by opaque identifier
- **WHEN** `get_team` is invoked with the opaque `team_id` of an existing valid filesystem team
- **THEN** it returns the team's `team_id`, `display_name`, `preamble`, and all 11 players ordered by tactical number `1..=11`, each carrying its static attributes, `play_positions`, `set_piece_positions`, and all 7 FootballScript handlers without exposing filesystem paths

#### Scenario: Saving an edited team including uncompilable FootballScript drafts
- **WHEN** `save_team` is invoked with an existing `team_id` and updated positions, preamble, player names (including empty names), or syntactically invalid FootballScript handlers
- **THEN** it persists the complete team to storage without running the FootballScript compiler, and a subsequent `get_team` returns the exact saved data

#### Scenario: Rejecting invalid request payloads with invalid-input errors and storage failures with storage errors
- **WHEN** `get_team` or `save_team` is invoked with an invalid `team_id` (including path-traversal values), wrong roster size, duplicate/out-of-range player numbers, or static attribute outside `10..=100`, OR `get_team` is invoked for a nonexistent or corrupted team on disk
- **THEN** invalid request payloads return `Err(ServiceError::InvalidInput(...))` and missing/corrupted storage entries return `Err(ServiceError::Storage(...))` with descriptive messages without panicking

### Requirement: Team FootballScript Compilation Check Service

The application service layer SHALL extend `SimulationService` with an asynchronous `check_team(request)` operation that validates the request roster upfront, compiles the supplied FootballScript preamble and player handlers using standard football analysis rules without reading or writing team storage, and returns structured source errors and warnings with typed locations, 1-based line/column, and rendered diagnostic messages.

#### Scenario: Checking a valid team returns no errors and preserves compiler warnings
- **WHEN** `check_team` is invoked with a valid 11-player FootballScript team (including a team containing an unused preamble block)
- **THEN** it returns `Ok(CheckTeamResult)` with an empty `errors` list and any emitted compiler warnings (e.g., unused preamble block) carrying `severity: Warning`, typed location (`preamble` or `handler(player, handler_id)`), 1-based `line`/`col`, and rendered `message`

#### Scenario: Checking a team with preamble or handler errors returns structured diagnostics with locations
- **WHEN** `check_team` is invoked with a FootballScript syntax or semantic error in the preamble or in one or more player handlers
- **THEN** it returns `Ok(CheckTeamResult)` whose `errors` contain structured source diagnostics with `severity: Error`, exact location (`preamble` or `handler(player, handler_id)`), 1-based `line`/`col`, and rendered `message`

#### Scenario: Rejecting malformed check requests with invalid-input errors
- **WHEN** `check_team` is invoked with a malformed request (such as wrong player count, missing player number, duplicate player number, or out-of-range player number — even if the preamble also contains syntax errors)
- **THEN** it rejects the request upfront with `Err(ServiceError::InvalidInput(...))` rather than returning a compilation result

### Requirement: IPC Team Editor Commands and Frontend API

The Tauri shell SHALL expose async `get_team`, `save_team`, and `check_team` IPC commands backed by `AppState.team_service` and `AppState.simulation_service` with serialized DTOs and `ApiErrorDto` error mapping (including `INVALID_INPUT`), consumed by the frontend exclusively through `getTeam`/`saveTeam` in `src/api/teams.ts` and `checkTeam` in `src/api/simulation.ts`.

#### Scenario: Loading and saving a team through `get_team` and `save_team` IPC commands
- **WHEN** `get_team` or `save_team` is invoked against `AppState`
- **THEN** it delegates to `TeamService::get_team` or `TeamService::save_team` and returns serialized team DTO / unit success, or maps `ServiceError` to `ApiErrorDto` (`INVALID_INPUT`, `STORAGE_ERROR`, `SIMULATION_ERROR`, or `NOT_IMPLEMENTED`)

#### Scenario: Checking a team through the `check_team` IPC command
- **WHEN** `check_team` is invoked against `AppState` with preamble and player handler sources
- **THEN** it delegates to `SimulationService::check_team` and returns serialized `CheckTeamResultDto` (`errors` and `warnings` with source location `preamble`/`handler`, severity, line, col, and message), or maps `ServiceError` to `ApiErrorDto` (`INVALID_INPUT`, `SIMULATION_ERROR`, `STORAGE_ERROR`, or `NOT_IMPLEMENTED`)

#### Scenario: Consuming team editor contracts exclusively through `src/api/`
- **WHEN** frontend code calls `getTeam(teamId)`, `saveTeam(teamId, team)`, or `checkTeam(source)` in `src/api/teams.ts` and `src/api/simulation.ts`
- **THEN** each helper invokes the corresponding Tauri command with the expected payload shape and returns typed `Promise` DTOs matching the Rust serialization contract

