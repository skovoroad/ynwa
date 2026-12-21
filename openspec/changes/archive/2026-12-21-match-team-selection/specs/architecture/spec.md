# Spec Delta

## ADDED Requirements

### Requirement: Web-Portable Frontend API Boundary

The frontend in `ynwa-app/` SHALL isolate all backend transport calls behind a typed `src/api/` module so UI components (`.svelte`) never import `@tauri-apps/api` or call `invoke` directly, and core user flows MUST NOT depend on Tauri-specific OS APIs (native file dialogs, filesystem paths, or OS window menus), preserving portability to a plain web SPA.

#### Scenario: UI components communicate only through the frontend API layer
- **WHEN** a `.svelte` component queries or mutates backend data
- **THEN** it calls typed async functions from `src/api/` without importing `@tauri-apps/api`, so switching transport from Tauri `invoke` to HTTP `fetch` requires changes only inside `src/api/`

### Requirement: IPC DTO and Structured Error Translation Boundary

`ynwa-app/src-tauri` SHALL translate `ynwa-app-service` types and `ServiceError` into transport DTOs (`*Dto` in `src/dto.rs`) and `ApiErrorDto { code, message }` via exhaustive Rust matching. Until type codegen (`ts-rs` / `tauri-specta`) is adopted, `src-tauri/src/dto.rs` and `ynwa-app/src/api/types.ts` SHALL document this manual Rust ↔ TypeScript sync boundary in code comments, and the frontend SHALL fall back safely on unknown error codes.

#### Scenario: Exhaustive Rust error translation to structured IPC DTO
- **WHEN** a `ServiceError` crosses the `ynwa-app/src-tauri` IPC boundary
- **THEN** it is mapped exhaustively to `ApiErrorDto` with a `SCREAMING_SNAKE_CASE` `code` and `message` without leaking internal service types

#### Scenario: Frontend fallback on unknown IPC error code
- **WHEN** the frontend receives an error whose `code` is unrecognized or unstructured
- **THEN** it displays a safe localized fallback error message without crashing
