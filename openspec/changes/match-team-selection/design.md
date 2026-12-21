# Design

## Context

See [proposal.md](proposal.md) for motivation and scope.

Stage 1 item 1 (`tauri-app-shell`) introduced `ynwa-app-service` (`TeamService`, `FsTeamService`, `TeamSummary`, `ServiceError`), `ynwa-app/src-tauri` (`AppState` holding `Arc<dyn TeamService>` and `Arc<dyn SimulationService>`), and the Svelte 5 frontend in `ynwa-app/`. Currently there are no Tauri IPC commands, no `@tauri-apps/api` dependency in `ynwa-app/`, and clicking `"Матч"` on the Home screen is a no-op.

`context/arch/mvp-roadmap.md` (Section 1, item 8) establishes that the frontend must remain portable to a plain web SPA: `.svelte` components must not import `@tauri-apps/api` directly, and all backend communication must pass through a thin typed `src/api/` layer.

## Goals / Non-Goals

**Goals:**
- Add the first Tauri IPC command (`list_teams`) in `ynwa-app/src-tauri` with clean transport DTOs (`TeamSummaryDto`, `ApiErrorCode`, `ApiErrorDto`) separated from `ynwa-app-service` domain types.
- Establish the web-portable frontend API boundary in `ynwa-app/src/api/` (`types.ts`, `teams.ts`) used by UI components.
- Implement `MatchSetupModal.svelte` matching the agreed UX refinements over `context/prototypes/index.html` and `context/prototypes/css/match.css`, and wire `"Матч"` in `HomeScreen.svelte` to open it.
- Establish the Playwright IPC-mocking pattern (`e2e/tauri-mock.ts`) so browser E2E tests exercise the full frontend including `src/api/` without leaking test branches into production code.

**Non-Goals:**
- Compiling or validating teams during `list_teams` (all listed teams are treated as valid in Stage 1 item 2).
- Adding team colors to `meta.toml` or `TeamSummary` (team list renders `display_name` only).
- Caching team lists or adding filesystem watchers / backend push invalidation (fetch on every modal open; caching can be added later if network latency warrants it).
- Cross-language type codegen (`ts-rs` / `tauri-specta`) at this stage (explicitly deferred until the DTO surface grows; documented in code comments).
- Match simulation execution or match playback screen (Stage 1 items 3–4) and `tauri-driver` native smoke tests (Stage 1 item 10).

## Decisions

### 1. IPC DTOs and structured errors in `ynwa-app/src-tauri/src/dto.rs`
- **Decision:** Keep all IPC serialization structs in `ynwa-app/src-tauri/src/dto.rs` (per project rule 10: `Dto` suffix, separate from service types):
  - `TeamSummaryDto { pub team_id: String, pub display_name: String }` with `From<TeamSummary>`.
  - `ApiErrorCode` (`StorageError`, `NotImplemented`, serialized as `SCREAMING_SNAKE_CASE`: `"STORAGE_ERROR"`, `"NOT_IMPLEMENTED"`).
  - `ApiErrorDto { pub code: ApiErrorCode, pub message: String }` with an exhaustive `From<ServiceError>` `match` (no wildcard `_ =>`), so adding a new `ServiceError` variant forces a compile-time update in `src-tauri`.
- **Rust ↔ TypeScript contract boundary:** Because Rust and TypeScript are compiled separately, unit/mocked tests do not automatically catch a renamed DTO field or error code across the language boundary. Both `ynwa-app/src-tauri/src/dto.rs` and `ynwa-app/src/api/types.ts` SHALL include a concise comment documenting this manual sync boundary and noting that cross-language codegen (`ts-rs` or `tauri-specta`) should be considered once the IPC surface grows.
- **Alternative considered:** `Result<Vec<TeamSummaryDto>, String>` — rejected because string-only errors prevent localized error handling by error code and diverge from the structured JSON errors needed on the CRUD/Simulation HTTP stages.

### 2. Tauri command wiring in `ynwa-app/src-tauri/src/commands.rs`
- **Decision:** Add `#[tauri::command] pub async fn list_teams(state: tauri::State<'_, AppState>) -> Result<Vec<TeamSummaryDto>, ApiErrorDto>` in `src/commands.rs` and register it in `src/lib.rs` via `.invoke_handler(tauri::generate_handler![commands::list_teams])`.
- **Rationale:** Keeps `src/lib.rs` focused on app bootstrap while isolating command handlers in `src/commands.rs` as more commands are added in Stage 1 items 4–9.

### 3. Web-portable frontend API layer (`ynwa-app/src/api/`)
- **Decision:** Add `@tauri-apps/api` to `ynwa-app/package.json` and create:
  - `src/api/types.ts`: `TeamSummary`, `ApiErrorCode`, `ApiError`, and `isApiError(err)` type guard.
  - `src/api/teams.ts`: `listTeams(): Promise<TeamSummary[]>` calling `invoke<TeamSummary[]>('list_teams')`.
- **Rationale:** `.svelte` components import only from `../api/teams` and `../api/types`, never `@tauri-apps/api`. Moving to a web SPA later replaces `invoke(...)` with `fetch(...)` inside `src/api/` without touching components.
- **Error fallback:** The modal maps known `ApiErrorCode` values via `src/i18n/ru.ts` and falls back to a generic localized error message (with optional details) for unknown codes or unexpected rejections.

### 4. Match Team Selection modal UX & layout (`MatchSetupModal.svelte`)
- **Decision:** Port the UCL dark-blue modal styling from `context/prototypes/css/match.css` into `ynwa-app/src/styles/match.css` (imported in `src/main.ts`), applying the agreed refinements:
  - **No `"Настройка матча"` header bar:** omit the title bar and place a compact `✕` close button in the top-right corner of the dialog card; preserve `role="dialog"`, `aria-modal="true"`, and `aria-label` (from `src/i18n/ru.ts`) for accessibility and tests.
  - **Side headers:** label the left selector `"Хозяева"` and the right selector `"Гости"` (`.side-label`).
  - **Centered swap button (`⇄`):** remove the prototype's broken CSS `order: 2` rule on `.vs-col` so the 3-column grid (`1fr auto 1fr`) places `"Хозяева"` on the left, `⇄` in the center, and `"Гости"` on the right.
  - **Minimal team items:** render `display_name` only (no color swatches, no `!` validity badges).
  - **Footer button order:** `"Начать матч"` (primary, no arrow `→`) on the left, `"Отмена"` on the right — matching the agreed standard for application modals. Clicking `"Начать матч"` is a no-op in Stage 1 item 2.
  - **Fetch-on-open & stale-response guard:** on every transition `open: false -> true`, increment a request counter, set `loading = true`, clear previous error, and call `listTeams()`. Ignore stale responses if the modal was closed and reopened before an earlier promise settled. While `loading`, disable `"Начать матч"` and suppress `"Нет доступных команд"` without rendering an animated spinner.
  - **Selection behavior:** auto-select `homeTeamId = teams[0].team_id` and `awayTeamId = (teams[1] ?? teams[0]).team_id` when current selections are unset or no longer present; preserve selections across search filtering; allow mirror matches (`homeTeamId === awayTeamId`); clicking `⇄` swaps `homeTeamId` and `awayTeamId`.
  - **Focus restoration:** return focus to the `"Матч"` trigger button in `HomeScreen.svelte` when the modal closes (via `"Отмена"`, `✕`, `Escape`, or backdrop click).

### 5. Playwright E2E IPC mocking (`ynwa-app/e2e/tauri-mock.ts`)
- **Decision:** Keep production `src/api/` completely free of test/mock branches. In Playwright tests (`e2e/match-setup.spec.ts`), inject a lightweight `window.__TAURI_INTERNALS__` mock via `page.addInitScript` through a shared helper `e2e/tauri-mock.ts` supporting per-test responses (list of teams, empty list, rejected `ApiError`, or delayed resolution).
- **Rationale:** Tests the real frontend bundle including `src/api/teams.ts` and `@tauri-apps/api/core::invoke` in headless Chromium, cleanly separating frontend browser E2E from native `tauri-driver` smoke tests (Stage 1 item 10).
- **Alternative considered:** Embedding `if (!isTauri()) return mockTeams` inside `src/api/` — rejected because it mixes test fixtures into production code and complicates testing error/empty/loading scenarios.

## Test strategy

All Rust unit tests live in companion `*_tests.rs` files per project code style:
- **`ynwa-app/src-tauri/src/dto_tests.rs`** (traces to `architecture`: *IPC DTO and Structured Error Translation Boundary*, `desktop-app`: *IPC Team Listing Command*):
  - Verifies `TeamSummaryDto::from(TeamSummary)` serializes to JSON with exact keys `team_id` and `display_name`.
  - Parameterized verification of `ApiErrorDto::from(ServiceError)` for `ServiceError::Storage` (`"STORAGE_ERROR"`) and `ServiceError::NotImplemented` (`"NOT_IMPLEMENTED"`), asserting exact serialized JSON `{ code, message }`.
- **Frontend unit/component tests (`ynwa-app/src/api/*.test.ts` and `ynwa-app/src/components/*.test.ts` via Vitest + `@testing-library/svelte`)**:
  - `src/api/teams.test.ts` (traces to `architecture`: *Web-Portable Frontend API Boundary*, `desktop-app`: *IPC Team Listing Command*):
    - Verifies `listTeams()` invokes `'list_teams'` via `@tauri-apps/api/core`, returns typed `TeamSummary[]`, and `isApiError` distinguishes structured `ApiError` objects from unstructured errors.
  - `HomeScreen.test.ts` (traces to `desktop-app`: *Home Screen Layout*):
    - Updates the no-op test so `"Мои команды"` remains a no-op while clicking `"Матч"` opens the Match Team Selection modal and triggers `listTeams()`.
  - `MatchSetupModal.test.ts` (traces to `desktop-app`: *Match Team Selection Modal*, `architecture`: *IPC DTO and Structured Error Translation Boundary*):
    - Loading state: while `listTeams()` is pending, `"Начать матч"` is disabled and `"Нет доступных команд"` is not shown.
    - Loaded state with multiple teams: renders `"Хозяева"` / `"Гости"` labels, `display_name` only (no swatch/validity badge), auto-selects first & second teams, enables `"Начать матч"`.
    - Loaded state with 1 team: auto-selects the same team on both sides (mirror match allowed) and enables `"Начать матч"`.
    - Independent search filtering per side: filters only its own list, shows `"Команды не найдены"` when query matches nothing, preserves already-selected team.
    - Manual selection (including `A vs A`) and swap (`⇄`) exchanging Home and Away selections.
    - Empty team list (`[]`): displays `"Нет доступных команд"` and disables `"Начать матч"`.
    - Error state (`ApiError` with known code `STORAGE_ERROR` and unknown code fallback): displays localized error message and disables `"Начать матч"`.
    - Button order & actions: `"Начать матч"` precedes `"Отмена"` and is a no-op on click; closing works via `"Отмена"`, `✕`, `Escape`, and backdrop click.
    - Reopen refetch: calls `listTeams()` again on subsequent opens.
- **Browser E2E tests (`ynwa-app/e2e/match-setup.spec.ts` via Playwright + `e2e/tauri-mock.ts`)** (traces to `desktop-app`: *Home Screen Layout*, *Match Team Selection Modal*):
  - Opens modal from Home screen `"Матч"` button with mocked teams, verifies layout (`"Хозяева"` left, `⇄` centered between selectors, `"Гости"` right, `"Начать матч"` left of `"Отмена"`, `✕` present, no `"Настройка матча"` title).
  - Verifies independent search, team selection, mirror match `A vs A`, swap `⇄`, and `"Начать матч"` no-op.
  - Verifies empty team list state and IPC error state via per-test mock configuration.
  - Verifies closing via `"Отмена"`, `✕`, `Escape`, and backdrop click, and focus return to `"Матч"`.
- **Workspace & Tauri isolation verification**:
  - `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check` in repository root.
  - `cargo test --manifest-path ynwa-app/src-tauri/Cargo.toml`, `cargo clippy --manifest-path ynwa-app/src-tauri/Cargo.toml --all-targets -- -D warnings`, `cargo fmt --manifest-path ynwa-app/src-tauri/Cargo.toml --check`.
  - `npm run check`, `npm test`, `npm run test:e2e`, `npm run build` in `ynwa-app/`.

## Risks / Trade-offs

- **Manual Rust ↔ TypeScript DTO/error-code sync** → Mitigated by keeping all IPC types in two single-responsibility files (`src-tauri/src/dto.rs` and `src/api/types.ts`), documenting the boundary and future codegen (`ts-rs` / `tauri-specta`) in code comments, adding Rust JSON serialization tests + UI fallback for unknown error codes, and covering the real boundary with `tauri-driver` in Stage 1 item 10.
- **Playwright mock coupled to Tauri v2 `window.__TAURI_INTERNALS__`** → Isolated in a single test helper `e2e/tauri-mock.ts`; if Tauri internals ever change or the app switches to HTTP `fetch`, only that helper changes.
- **Stale async responses when rapidly toggling the modal** → Mitigated by a monotonic request ID inside `MatchSetupModal.svelte` that discards out-of-date `listTeams()` resolutions.

