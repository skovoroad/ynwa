# Tasks

## 1. Repository Load Validation (`ynwa-repository`)

- [x] 1.1 Red: add parameterized unit tests in `ynwa-repository/src/fs_team_storage_tests.rs` asserting `FsTeamStorage::load_team` rejects invalid `team_id` values (empty, blank, path-traversal, and disallowed characters) and confirm they fail with `cargo test -p ynwa-repository`
- [x] 1.2 Green: call `validate_team_id(team_id)?` in `FsTeamStorage::load_team` (`ynwa-repository/src/fs_team_storage.rs`) and verify `cargo test -p ynwa-repository` passes

## 2. Service-Layer Team Load and Save (`ynwa-app-service`)

- [x] 2.1 Red: add `ServiceError::InvalidInput(String)` and service-owned team types (`TeamDetails`, `TeamPlayer`, `PlayerStaticAttributes`, `PlayerHandlers`, `HandlerId`), extend `TeamService` with `get_team` and `save_team` (`todo!()` stubs in `FsTeamService`), write tests in `ynwa-app-service/src/fs_team_service_tests.rs` covering:
  - valid load (with and without `meta.toml`, ordered `1..=11`, distinct content across all 7 handlers, `play_positions`, `set_piece_positions` including `"on_ball"`, accepted `team_id` with hyphens/underscores)
  - draft round-trip save (edited fields, boundary static attributes `10` and `100`, unordered input players `11..=1` loaded back as `1..=11`, distinct 7 handlers, syntactically invalid FootballScript, empty player names)
  - parameterized `get_team` errors: invalid `team_id` → `ServiceError::InvalidInput`; missing team, missing `preamble.fs`, missing handler `.fs`, corrupted `meta.toml`/`static.toml`/`tactical.toml` → `ServiceError::Storage` with descriptive messages
  - parameterized `save_team` validation errors (invalid `team_id`, roster sizes `0`/`10`/`12`, duplicate/out-of-range player numbers `0`/`12`, boundary failures `9` and `101` across all 5 static attributes) → `ServiceError::InvalidInput`
  and confirm they fail with `cargo test -p ynwa-app-service`
- [x] 2.2 Green: implement upfront request validation and `FsTeamService::get_team` / `save_team` over `FsTeamStorage::load_team` / `save_team` and verify `cargo test -p ynwa-app-service` passes

## 3. Service-Layer FootballScript Compilation Check (`ynwa-app-service`)

- [x] 3.1 Add `ynwa-fs-compiler` dependency to `ynwa-app-service/Cargo.toml` and verify `cargo check -p ynwa-app-service` succeeds
- [x] 3.2 Red: add check types (`CheckTeamRequest`, `CheckPlayerSource`, `CheckTeamResult`, `CheckDiagnostic`, `CheckDiagnosticLocation`, `DiagnosticSeverity`), extend `SimulationService` with `check_team` (`todo!()` stub in `LocalSimulationService`), write tests in `ynwa-app-service/src/simulation_service_tests.rs` covering:
  - clean valid 11-player team (including with nonexistent `teams_dir` to verify pure in-memory compilation)
  - valid team with compiler warnings (unused preamble block `Warning` at `Preamble` with 1-based line/col, plus handler-level warning if supported)
  - preamble syntax and semantic errors (`Preamble` location, `Error`, 1-based line/col)
  - parameterized handler errors across all 7 `HandlerId` variants (syntax and semantic) and multi-error aggregation across multiple players/handlers
  - parameterized malformed check requests (empty `0` players, missing player `10`, extra player `12`, duplicate number, out-of-range `0` and `12`, and invalid roster combined with preamble syntax error) returning `Err(ServiceError::InvalidInput)`
  and confirm they fail with `cargo test -p ynwa-app-service`
- [x] 3.3 Green: implement upfront request roster validation and `LocalSimulationService::check_team` using `ynwa_fs_compiler::team::assemble_team` and `ynwa_repository::analysis_config(ynwa_football::DEFAULT_GRID_DIMENSIONS)` on `tokio::task::spawn_blocking`, and verify `cargo test -p ynwa-app-service` passes

## 4. Tauri IPC DTOs and Commands (`ynwa-app/src-tauri`)

- [x] 4.1 Red: add `ApiErrorCode::InvalidInput`, define editor DTOs (`TeamDetailsDto`, `TeamPlayerDto`, `PlayerStaticAttributesDto`, `PlayerHandlersDto`, `HandlerIdDto`, `SaveTeamRequestDto`, `CheckTeamRequestDto`, `CheckPlayerSourceDto`, `CheckTeamResultDto`, `CheckDiagnosticDto`, `CheckDiagnosticLocationDto`, `DiagnosticSeverityDto`) and stub `get_team`, `save_team`, `check_team` commands (and `*_for_state` helpers), write DTO wire-format tests in `ynwa-app/src-tauri/src/dto_tests.rs` (`INVALID_INPUT`, all 7 `snake_case` `HandlerIdDto` variants, and `CheckDiagnosticDto` combinations with `scope: "preamble" | "handler"` and `severity: "error" | "warning"`) and command delegation + parameterized `ServiceError` (`InvalidInput`, `Storage`, `Simulation`, `NotImplemented`) → `ApiErrorDto` mapping + `tauri::test::mock_app()` tests for all 3 commands in `ynwa-app/src-tauri/src/commands_tests.rs`, and confirm they fail with `cargo test --manifest-path ynwa-app/src-tauri/Cargo.toml`
- [x] 4.2 Green: implement DTO conversions, `get_team`, `save_team`, and `check_team` commands in `ynwa-app/src-tauri/src/dto.rs` and `commands.rs`, register all three commands in `tauri::generate_handler!` in `ynwa-app/src-tauri/src/lib.rs`, and verify `cargo test --manifest-path ynwa-app/src-tauri/Cargo.toml` passes

## 5. Frontend API Wrappers (`ynwa-app`)

- [x] 5.1 Red: add `'INVALID_INPUT'` to `ApiErrorCode` and matching TypeScript interfaces/unions in `ynwa-app/src/api/types.ts`, add failing unit tests in `ynwa-app/src/api/teams.test.ts` (for `getTeam`, `saveTeam`), `ynwa-app/src/api/simulation.test.ts` (for `checkTeam`, including `preamble` and `handler` diagnostic locations), and `ynwa-app/src/i18n/errors.test.ts` (for `INVALID_INPUT` formatting) asserting exact IPC command names, payload shapes, return types, and `ApiError` propagation, and confirm they fail with `npm --prefix ynwa-app test`
- [x] 5.2 Green: add `INVALID_INPUT` localized error messages to `ynwa-app/src/i18n/ru.ts`, implement `getTeam` and `saveTeam` in `ynwa-app/src/api/teams.ts` and `checkTeam` in `ynwa-app/src/api/simulation.ts`, and verify `npm --prefix ynwa-app test` and `npm --prefix ynwa-app run check` pass

## 6. Cross-Workspace Verification

- [x] 6.1 Run full validation across Rust and frontend (`cargo test`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check`, `cargo test --manifest-path ynwa-app/src-tauri/Cargo.toml`, `cargo clippy --manifest-path ynwa-app/src-tauri/Cargo.toml --all-targets -- -D warnings`, `cargo fmt --manifest-path ynwa-app/src-tauri/Cargo.toml --check`, `npm --prefix ynwa-app run check`, `npm --prefix ynwa-app test`, `npm --prefix ynwa-app run test:e2e`) and confirm all pass with zero warnings

