# Design

## Context

See `proposal.md` for motivation and scope. Currently:
- `ynwa-app-service` defines `TeamService::list_teams` (implemented by `FsTeamService` over `FsTeamStorage`) and `SimulationService::run_match` (implemented by `LocalSimulationService` over `FootballWorldBuilder`).
- `FsTeamStorage` already implements `load_team(&self, team_id)` and `save_team(&self, team_id, &FsTeamData)`, validating `team_id` (non-blank Latin letters, digits, spaces, hyphens, and underscores), roster size (11 players in `Strict` mode), unique numbers `1..=11`, and static attribute bounds `10..=100` (empty player names are permitted), without running the FootballScript compiler.
- `ynwa-fs-compiler::team::assemble_team` compiles a `TeamSource` (`preamble` + 11 `PlayerSource`s) against `AnalysisConfig` and returns `Result<(CompiledTeam, Vec<TeamDiagnostic>), Vec<TeamDiagnostic>>`.
- `ynwa-app/src-tauri` exposes `list_teams` and `run_match` through `commands.rs` and `dto.rs`; `ynwa-app/src/api/` wraps them in `teams.ts` and `simulation.ts`, and `ynwa-app/e2e/tauri-mock.ts` mocks them for Playwright.

## Goals / Non-Goals

**Goals:**
- Define clean, service-owned Rust data types in `ynwa-app-service` for loading, saving, and compiling teams without leaking `ynwa-core`, `ynwa-repository`, or `ynwa-fs-compiler` types across `TeamService` / `SimulationService`.
- Keep `get_team`/`save_team` on `TeamService` (CRUD layer) and `check_team` on `SimulationService` (compilation/simulation layer) so Stages 4 and 6 (HTTP CRUD server + Simulation server) require no contract changes.
- Represent handler sets and diagnostics with type-safe Rust structures and tagged enums so invalid states are unrepresentable.
- Mirror the exact wire JSON format between `ynwa-app/src-tauri/src/dto.rs` and `ynwa-app/src/api/types.ts`.

**Non-Goals:**
- Any Svelte UI components, editor layout, screen navigation, or Playwright editor IPC mocks (deferred to Change 2+, where E2E tests directly exercise them).
- Diagnostic message localization (messages use compiler `Display` as-is; localization is tracked separately in `fs-diagnostic-localization`).
- Skill budget validation (`400`/`3600`) or template read-only protection (deferred to later stages).
- Persisting a team compilation-validity flag in storage.

## Decisions

### 1. Service-owned domain types in `ynwa-app-service`

- **Decision:** Define plain structs/enums in `ynwa-app-service` (`TeamDetails`, `TeamPlayer`, `PlayerStaticAttributes`, `PlayerHandlers`, `HandlerId`, `CheckTeamRequest`, `CheckPlayerSource`, `CheckTeamResult`, `CheckDiagnostic`, `CheckDiagnosticLocation`, `DiagnosticSeverity`) and convert internally to/from `FsTeamData` and `TeamSource`/`TeamDiagnostic`.
- **Rationale:** Satisfies the roadmap invariant that `TeamService` and `SimulationService` contracts never expose `ynwa-core`, `ynwa-football`, or `ynwa-fs-compiler` types, keeping the client decoupled from engine internals for future client/server repo separation.
- **Alternative considered:** Re-exporting `FsTeamData` / `TeamDiagnostic` directly from `ynwa-app-service`. Rejected because it couples `src-tauri` and future HTTP clients to `ynwa-repository` and `ynwa-fs-compiler` internals.

### 2. Fixed 7-field `PlayerHandlers` struct + `HandlerId` enum

- **Decision:** Model a player's 7 handlers as a struct with 7 explicit `String` fields (`i_have_ball`, `ball_is_free`, `team_has_ball`, `opponent_has_ball`, `i_have_set_piece`, `team_has_set_piece`, `opponent_has_set_piece`) rather than a `HashMap<String, String>`, and identify handler diagnostic locations via a `HandlerId` enum serialized in `snake_case`.
- **Rationale:** Every player always has exactly these 7 required handlers; a struct makes missing or misspelled handler keys unrepresentable in both Rust and TypeScript.
- **Alternative considered:** `HashMap<String, String>` keyed by handler name. Rejected because it would require runtime key-completeness validation on every `save_team` and `check_team` call.

### 3. Semantic separation: compiler diagnostics (`Ok`) vs malformed request (`InvalidInput`) vs storage/simulation errors

- **Decision:** Add `ServiceError::InvalidInput(String)` mapped to `ApiErrorCode::InvalidInput` (`"INVALID_INPUT"`), and model `CheckDiagnostic` as a flat source-only struct `{ location: CheckDiagnosticLocation, severity: DiagnosticSeverity, line: u32, col: u32, message: String }` where `CheckDiagnosticLocation` is a tagged enum (`Preamble` | `Handler { player, handler }`, serialized with `#[serde(tag = "scope", rename_all = "snake_case")]`).
- **Rationale:**
  - FootballScript syntax/semantic errors in a valid check request are normal domain outcomes returned as `Ok(CheckTeamResult { errors, warnings })` (future HTTP `200 OK`) and displayed in the editor's compiler errors panel.
  - Malformed requests (wrong player count, duplicate/out-of-range player numbers in `check_team` or `save_team`, invalid `team_id` outside the stage-one naming rule including path-traversal values in `get_team`/`save_team`, static attributes outside `10..=100`) are caller/protocol errors returned as `Err(ServiceError::InvalidInput(...))` (future HTTP `400 Bad Request`) and handled as system request errors in the UI rather than FootballScript code errors. Empty player names are permitted.
  - Because invalid rosters are rejected upfront before invoking `assemble_team`, `CheckDiagnostic` needs no `source` vs `roster` wrapper enum.
- **Alternative considered:** Returning `TeamDiagnostic::Roster` inside `CheckTeamResult.errors`. Rejected because UI code-editor workflows cannot produce roster errors and mixing request validation errors with FootballScript compiler diagnostics blurs error handling on the frontend.

### 4. Upfront request validation in `FsTeamService` and `FsTeamStorage::load_team`

- **Decision:**
  - Add `validate_team_id(team_id)?` in `FsTeamStorage::load_team` (matching `FsTeamStorage::save_team`) so storage itself never allows path traversal.
  - Validate request inputs upfront in `FsTeamService::get_team` (`team_id`) and `FsTeamService::save_team` (`team_id`, 11 players, unique numbers `1..=11`, attributes `10..=100`) to return `Err(ServiceError::InvalidInput(...))`, reserving `Err(ServiceError::Storage(...))` for filesystem/parse failures (missing team, I/O errors, corrupted TOML). Empty player names are accepted.
- **Rationale:** Gives the UI and future HTTP CRUD server a clean 400 (`INVALID_INPUT`) vs 404/500 (`STORAGE_ERROR`) distinction while keeping `FsTeamStorage` safe when called directly.

### 5. `LocalSimulationService::check_team` execution

- **Decision:** Validate the submitted roster upfront (11 players, unique numbers `1..=11`) and return `Err(ServiceError::InvalidInput(...))` immediately if invalid — even if the preamble also contains syntax errors. For valid requests, run `ynwa_fs_compiler::team::assemble_team` using `ynwa_repository::analysis_config(ynwa_football::DEFAULT_GRID_DIMENSIONS)` on a `tokio::task::spawn_blocking` worker thread (consistent with `run_match`). Map `Ok((_, warnings))` to `CheckTeamResult { errors: vec![], warnings }` and `Err(errors)` to `CheckTeamResult { errors, warnings: vec![] }`.
- **Rationale:** Uses the exact same `AnalysisConfig` as `LocalSimulationService::run_match`, guaranteeing that a team passing `check_team` compiles identically for match execution, while keeping request validation independent of preamble parsing order.

### 6. IPC command signatures and manual Rust ↔ TS DTO mirroring

- **Decision:** Follow the existing pattern in `ynwa-app/src-tauri/src/commands.rs`, `dto.rs`, and `ynwa-app/src/api/`:
  - `get_team(team_id: String)` -> `Result<TeamDetailsDto, ApiErrorDto>` (TS: `getTeam(teamId)`)
  - `save_team(request: SaveTeamRequestDto)` where `SaveTeamRequestDto { team_id, team }` -> `Result<(), ApiErrorDto>` (TS: `saveTeam(teamId, team)`)
  - `check_team(request: CheckTeamRequestDto)` where `CheckTeamRequestDto { preamble, players }` -> `Result<CheckTeamResultDto, ApiErrorDto>` (TS: `checkTeam(request)`)
  - Helper functions `get_team_for_state`, `save_team_for_state`, `check_team_for_state` keep command tests concise while `tauri::test::mock_app()` tests verify `tauri::State<'_, AppState>` wiring.
- **Alternative considered:** Introducing `ts-rs` or `tauri-specta` codegen now. Deferred to keep this change small and focused; wire-format tests on both sides keep the boundary verified.

## Risks / Trade-offs

- **Manual Rust ↔ TS DTO drift** → Mitigated by explicit JSON snapshot assertions in Rust (`dto_tests.rs` / `commands_tests.rs`) and matching TypeScript unit tests in `src/api/teams.test.ts` and `src/api/simulation.test.ts`.
- **Save-time validation vs match-time validation** → `save_team` validates roster shape and static attributes (`10..=100`) via `FsTeamStorage::save_team`, while FootballScript compilation is checked independently by `check_team` and tactical key completeness is validated at match build time. This intentionally allows saving drafts in progress.

## Test strategy

All tests trace directly to the scenarios in `specs/desktop-app/spec.md`:

- **Repository boundary (`ynwa-repository`):**
  - Parameterized `FsTeamStorage::load_team`/`save_team` tests rejecting invalid `team_id` values (empty, blank, path-traversal, and disallowed characters) in both strict and partial-fixture modes → traces to *Rejecting invalid request payloads with invalid-input errors and storage failures with storage errors*.
- **Service layer (`ynwa-app-service`):**
  - `FsTeamService::get_team`: loads a valid 11-player fixture (with and without `meta.toml`), returns players ordered `1..=11`, preserves all 7 distinct handler slots, `play_positions`, and `set_piece_positions` (including `"on_ball"`). Parameterized error tests: invalid `team_id` returns `ServiceError::InvalidInput`, while missing team, missing `preamble.fs`, missing handler `.fs`, and corrupted `meta.toml`/`static.toml`/`tactical.toml` return `ServiceError::Storage` with descriptive messages → traces to *Loading a full team by opaque identifier* and *Rejecting invalid request payloads with invalid-input errors and storage failures with storage errors*.
  - `FsTeamService::save_team`: round-trips edited `display_name`, `preamble`, empty player names, positions (including `"on_ball"`), boundary static attributes (`10` and `100`), unordered input players (`11..=1` returned sorted `1..=11`), distinct content in all 7 handler slots, and syntactically invalid FootballScript drafts → traces to *Saving an edited team including uncompilable FootballScript drafts*.
  - Parameterized `FsTeamService::save_team` validation failures: invalid `team_id` (empty, blank, path-traversal, and disallowed characters), roster sizes (`0`, `10`, `12`), duplicate player number, out-of-range player numbers (`0`, `12`), and out-of-range values (`9` and `101`) across all 5 static attributes (`reaction_rate`, `speed_rate`, `tackle_rate`, `shot_power`, `shot_accuracy`) all return `ServiceError::InvalidInput` → traces to *Rejecting invalid request payloads with invalid-input errors and storage failures with storage errors*.
  - `LocalSimulationService::check_team`:
    - Clean valid 11-player team (also verified against a nonexistent `teams_dir` to prove pure in-memory compilation independent of filesystem storage) → traces to *Checking a valid team returns no errors and preserves compiler warnings*.
    - Valid team with compiler warnings (unused preamble block with `Preamble` location and 1-based line/col, plus handler-level warning if emitted by the compiler), asserting rendered `Display` messages and exact line/col → traces to *Checking a valid team returns no errors and preserves compiler warnings*.
    - Preamble syntax error and preamble semantic error (`Preamble` location, `Error`, exact 1-based line/col, rendered `Display` message) → traces to *Checking a team with preamble or handler errors returns structured diagnostics with locations*.
    - Parameterized test placing an error in each of the 7 `HandlerId` variants (covering both syntax and semantic errors, exact line/col, and rendered `Display` messages) plus a multi-error test across multiple players and handlers verifying all errors are returned → traces to *Checking a team with preamble or handler errors returns structured diagnostics with locations*.
    - Parameterized malformed request test covering empty `0` players, missing player (`10` players), extra player (`12` players), duplicate number, out-of-range numbers (`0` and `12`), and invalid roster combined with preamble syntax error — all returning `Err(ServiceError::InvalidInput)` → traces to *Rejecting malformed check requests with invalid-input errors*.
    - `check_team` runs off the async runtime thread, and the defensive `TeamDiagnostic::Roster` mapping branch returns `InvalidInput` → traces to *Team FootballScript Compilation Check Service*.
- **Tauri IPC & DTO layer (`ynwa-app/src-tauri`):**
  - `dto_tests.rs`: exact JSON wire-format assertions for `TeamDetailsDto`, `SaveTeamRequestDto`, `CheckTeamRequestDto`, `ApiErrorCode::InvalidInput` (`"INVALID_INPUT"`), all 7 `snake_case` `HandlerIdDto` variants and `HandlerId -> HandlerIdDto` conversions, and `CheckDiagnosticDto` combinations (`scope: "preamble" | "handler"`, `severity: "error" | "warning"`).
  - `commands_tests.rs`: delegation, parameterized `ServiceError` (`InvalidInput`, `Storage`, `Simulation`, `NotImplemented`) → `ApiErrorDto` mapping, and `tauri::test::mock_app()` state integration for all 3 commands (`get_team`, `save_team`, `check_team`) → traces to *Loading and saving a team through `get_team` and `save_team` IPC commands* and *Checking a team through the `check_team` IPC command*.
- **Frontend API & i18n (`ynwa-app`):**
  - `src/api/teams.test.ts` and `src/api/simulation.test.ts`: verify `getTeam`, `saveTeam`, and `checkTeam` invoke the exact command names and payload shapes, return typed DTOs (including `preamble` and `handler` diagnostics), and propagate structured `ApiError` rejections (including `INVALID_INPUT`) → traces to *Consuming team editor contracts exclusively through `src/api/`*.
  - `src/i18n/errors.test.ts`: verify `INVALID_INPUT` formats cleanly through `formatApiError` and `ru.ts` dictionaries.

