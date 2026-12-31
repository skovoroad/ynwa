# Change Proposal: `task-based-team-editor`

## Why

Teams currently store raw FootballScript handlers across 7 separate `*.fs` files per player and expose a raw-code editor with manual Check/Save/Revert buttons, global compiler error panels, and soft-cap over-budget editing. Following `remove-team-preambles` (Change 1) and `task-template-library` (Change 2), teams and the desktop editor must now transition onto `players/<NN>/tasks.toml`, reusable task templates from `templates/`, strict budget enforcement on load/edit, and an auto-saving task-based team editor UI while removing all superseded raw-handler compiler, service, and UI machinery so no legacy tech debt remains.

## What Changes

- **BREAKING (storage & repository):** Switch `FsTeamStorage` and `FsCompiledTeamRepository` in `ynwa-repository` from 7 `*.fs` files per player to `players/<NN>/tasks.toml` + `TaskTemplateStorage`, delegating team compilation to `ynwa-tasks`. Enforce `validate_team_budget` on load and save in `TeamLoadMode::Strict` (rejecting over-budget or non-step-10 teams on disk), while `TeamLoadMode::PartialFixture` retains `1..=11` players and `10..=100` skills without budget validation but requires all 7 sections in `tasks.toml` (no `decision: stop` defaulting). Load templates lazily by referenced `template_id` inside `FsCompiledTeamRepository`.
- **BREAKING (compiler crate cleanup):** Remove `ynwa-fs-compiler::team` (`assemble_team`, `assemble_partial_team`, `TeamSource`, `PlayerSource`, `TeamDiagnostic`, `RosterError`) so `ynwa-fs-compiler` remains a pure single-handler compiler, and migrate `ynwa-script-tests/tests/fs_team_assembly.rs` to `ynwa-tasks`.
- **Built-in teams migration:** Migrate all 4 built-in teams (`arsenal`, `bournemouth`, `coventry`, `derby`) in `teams/` to `players/<NN>/tasks.toml` (using templates from `templates/` and inline code where needed) and delete all obsolete `*.fs` files under `teams/`.
- **CLI, tools, tests, and integration harness wiring for `templates/`:**
  - Add `--templates <dir="templates">` to `ynwa-simulator`, `ynwa-player` (forbidden with `--replay`), `tools/tournament.py`, and `tools/run_tournament.sh`.
  - Add `templates_dir` (`YNWA_TEMPLATES_DIR`, default `../../templates`) to `ynwa-app/src-tauri/src/config.rs` (`AppPaths`).
  - Update `ynwa-football` tests to construct `FsCompiledTeamRepository` with `TaskTemplateStorage`.
  - Update `ynwa-integration-testing` (`ScenarioLoader::with_templates_path`, default `../templates`), migrate the 2 synthetic fixtures (`tests/fixtures/{valid,failing}`) to `tasks.toml`, update `loader_tests.rs`, and temporarily mark the 2 scenario-tree integration tests (`tests/scenarios.rs::run_all_scenarios` and `tests/replay.rs::recorded_scenario_replays_equivalently`) with `#[ignore]` until Change 4 (`migrate-integration-scenarios`).
- **BREAKING (application service & Tauri IPC):**
  - Replace raw handler strings (`PlayerHandlers`) on `TeamPlayer` with service-owned `PlayerTasks` / `Task` (`Templated { template_id, params }` | `InlineCode { code }`).
  - Add a dedicated `TaskTemplateService` (`FsTaskTemplateService`) exposing `list_templates` (plus `list_templates` IPC command and `src/api/templates.ts`).
  - Replace `SimulationService::check_team` (and IPC command `check_team`) with `SimulationService::check_task_code` accepting `{ code, player_number: Option<u32> }` and returning `{ errors, warnings }` of `{ severity, line, col, message }` without `location`.
  - Remove dead legacy service/IPC types and modules (`PlayerHandlers`, `HandlerId`, `CheckTeam*`, `CheckPlayerSource`, `CheckDiagnosticLocation`, `roster_validation.rs`, `handlers.rs`).
- **BREAKING (desktop Team Editor UI):**
  - Replace `CodeEditorPane` / `codeModel` / global compilation errors panel with a task-based center pane (`TasksEditorPane`, `TaskPickerModal`, `tasksModel`):
    - Two player-scoped tabs («Задания игрока №N» and «Стандарты игрока №N», no `#NN` pill), 7-situation accordion with task cards, inline `<input>` fields editing only parameter values (no `let name =`), and read-only `{name}` back-references showing the current parameter value.
    - "Изменить задание" modal with two tabs: «Выбор шаблона» (`Игра | Стандарт | Все` filter defaulting to slot group, current template always visible, preserving `params` when re-selecting the same template, collapsible description and read-only code preview) and «Прямой код» ("Взять код текущего шаблона", CodeMirror editor, side `HelpInspectorSections`, "Проверить", errors & warnings drawer, Apply blocked on errors but allowed on warnings).
  - Switch editor persistence to serialized/coalesced auto-save on every committed edit (pitch drag end, set-piece taker swap, skill click, template selection, inline code apply, parameter input `blur` and editor exit — no debounce), removing Check/Save/Revert buttons from the toolbar and prompting exit confirmation on "Назад" only if the last auto-save failed.
  - Enforce hard-cap skill budget in `SkillsInspectorPane` (cubes exceeding `skill_budget` are disabled) and remove all over-budget UI states and collapsed-rail red dot.
  - Remove `HelpInspectorSections` from the right inspector pane (moved into the Direct Code modal) and remove compiler-error markers (`errorPlayerNumbers`) from `TacticalPitchPane` and `pitchRenderer`.
  - Clean up dead CSS rules, i18n keys, layout helpers (`clampErrorsPaneHeight`), session helpers, and rewrite unit and E2E tests for maximum coverage of the new behavior.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `architecture`: Add `ynwa-tasks` to `ynwa-app-service` and `ynwa-script-tests` dependency graph; include `TaskTemplateService` in service-owned application contracts and explicitly prohibit re-exporting/exposing `ynwa-tasks` types from `ynwa-app-service`.
- `football-script`: Remove `FootballScript Roster Compilation` (`ynwa-fs-compiler::team`).
- `scripting-and-protocols`: Update `TeamRepository Contract and Filesystem Team Layout` for `players/<NN>/tasks.toml`, `TaskTemplateStorage`, lazy template loading, `ynwa-tasks` compilation, and strict-mode `skill_budget` enforcement on load/save.
- `simulator-cli`: Add `--templates <dir="templates">` flag to `Headless Simulator CLI Flags and Validation`.
- `player-client`: Add `--templates <dir="templates">` flag (forbidden with `--replay`) to `CLI Modes, Flag Validation, and Recording Paths`.
- `tournament`: Add `--templates <dir="templates">` flag, validation, and forwarding to `ynwa-simulator`.
- `desktop-app`: Update team load/save, simulation config, directory resolution, IPC/API contracts, and Team Editor UI requirements to the task-based auto-saving editor, `TaskTemplateService`, `check_task_code`, and hard-cap skills inspector; remove global team check, right-pane help, and over-budget UI requirements.

### Added, Modified, and Removed Spec Scenarios

- `architecture`:
  - Modified: `Application service public API exposes only service-owned types and MatchReplay` (explicitly covers `ynwa-tasks` and `TaskTemplateService`).
  - Modified: `Replacing core engine implementation does not alter ynwa-app-service public contract` (includes `TaskTemplateService`).
- `football-script`:
  - Removed: `Assembling a valid 11x7 team compiles all player scripts`, `Assembling a partial test roster compiles 1..=11 players with full validation`, `Handler errors are collected and grouped by player and handler kind` (moved to `task-templates` in Change 2).
- `scripting-and-protocols`:
  - Modified: `Player TOML schemas, tactical squad numbers, and custom play regions` (reads `tasks.toml` + templates instead of `*.fs`).
  - Modified: `Missing player script.lua fails team loading` -> updated for missing `tasks.toml` / missing handler sections in both strict and partial-fixture modes (no `decision: stop` defaulting).
  - Modified: `FsTeamStorage lists, loads, and saves FootballScript team directories` -> updated for `tasks.toml` persistence and strict-mode `skill_budget` enforcement on load and save.
  - Modified: `FsCompiledTeamRepository loads and compiles a FootballScript team directory` -> updated for `TaskTemplateStorage`, lazy loading of referenced templates, `ynwa-tasks` compilation, and unknown-template / compile error reporting.
- `simulator-cli`:
  - Modified: `Default CLI execution and flag validation` (includes `--templates`).
- `player-client`:
  - Modified: `Mutually exclusive CLI flags and root shell wrappers` (includes `--templates` and `--templates` with `--replay` rejection).
  - Modified: `Selecting custom team directories in Play and Record modes` (includes `--templates`).
- `tournament`:
  - Modified: `Valid invocation with defaults` (includes `--templates`).
  - Modified: `Rejecting malformed input` (includes missing `--templates` directory).
  - Modified: `Home/away score mapping and failure propagation` (forwards `--templates` to `ynwa-simulator`).
- `desktop-app`:
  - Modified: `Loading a full team by opaque identifier`, `Saving an edited team including uncompilable FootballScript drafts`, `Rejecting invalid request payloads with invalid-input errors and storage failures with storage errors`, `Saving team skills persists only static attributes and enforces team budget` (switched to `tasks`, strict on-disk budget rejection on `get_team`).
  - Added: `Listing task templates via TaskTemplateService`, `Handling missing or unreadable templates directory`.
  - Modified: `Resolving teams directory from environment or default` + Added: `Resolving templates directory from environment or default`.
  - Modified: `Top toolbar displays team name on the left and action controls with Back on the right`, `Right inspector panel collapses to a vertical rail and re-expands to its previous width` (no Check/Save/Revert buttons, no over-budget rail indicator).
  - Modified: `Skills inspector displays the selected player's 5 static attributes with 10-tier color bars and edit button`, `Switching active players on the pitch or via the set-piece taker slot updates the inspector header and skill values`, `Inspector skills accordion section toggles open and closed independently of the right panel collapse rail`, `Unlimited team displays no-limit budget bar without blocking Save`; Replaced `Soft-cap skill editing...` with `Hard-cap skill editing disables cubes exceeding skill budget`.
  - Removed: `Right inspector displays Library and FootballScript help sections collapsed by default below Skills`, `Expanding help sections renders full localized reference content with selectable text and multi-open toggling`, `Collapsing and re-expanding the right inspector rail preserves help section open state` (help moved into Direct Code modal).
  - Replaced `Team Editor Handler Code Pane and Compiler Errors Panel` scenarios with: `Play and Set-Piece task tabs display player-scoped headers and 7 situation cards`, `Editing template parameter values inline updates read-only references and auto-saves on blur`, `Template Picker modal filters templates by group, preserves current template visibility, and keeps params on re-select`, `Direct Code modal copies current template source, displays side FootballScript help, checks code with player context, and blocks Apply on errors while allowing warnings`.
  - Modified: `Clicking and dragging markers selects players and updates grid coordinates...`, `Own set-piece modes display 10 positional markers...`, `Saving and reverting persist or restore tactical positions...`; Removed `Players with compiler errors display error badges on pitch markers and in the taker slot`.
  - Replaced `Team Editor Lifecycle, Button-Indicators, and Confirmation Modals` scenarios with: `Entering the editor loads team, budget rules, and templates without running global check`, `Auto-save serializes and coalesces edits across positions, skills, and tasks without debounce`, `Back awaits active auto-save, exits immediately when clean, and prompts on failed save`, `Load, template-list, check, and save failures display localized IDE error modals`.
  - Modified: `Loading and saving a team through get_team and save_team IPC commands`, `Consuming team editor contracts exclusively through src/api/`; Added: `Listing task templates through the list_templates IPC command`; Replaced `Checking a team through the check_team IPC command` with `Checking inline task code through the check_task_code IPC command`.
  - Modified: `Executing local batch simulation into MatchReplay`, `Reporting team loading or compilation failures as structured errors` (wired with `templates_dir`).
  - Replaced `Team Handler Compilation Check Service` scenarios with: `Checking valid inline task code returns warnings with player context`, `Checking invalid inline task code returns errors without location metadata`.

## Impact

- **Rust crates:** `ynwa-fs-compiler`, `ynwa-repository`, `ynwa-app-service`, `ynwa-app/src-tauri`, `ynwa-simulator`, `ynwa-player`, `ynwa-football` (tests), `ynwa-script-tests`, `ynwa-integration-testing`.
- **Data & tooling:** `teams/{arsenal,bournemouth,coventry,derby}/players/*/tasks.toml` (replacing `*.fs`), `ynwa-integration-testing/tests/fixtures/{valid,failing}/` (replacing `*.fs`), `tools/tournament.py`, `tools/run_tournament.sh`.
- **Frontend (`ynwa-app`):** `src/api/*`, `src/editor/*`, `src/components/*`, `src/i18n/ru.ts`, `src/styles/*`, unit tests (`vitest`), playback benchmark, and Playwright E2E tests (`e2e/*`).
- **Temporary controlled trade-off:** `ynwa-integration-testing/tests/scenarios.rs::run_all_scenarios` and `ynwa-integration-testing/tests/replay.rs::recorded_scenario_replays_equivalently` are `#[ignore]`d until Change 4 (`migrate-integration-scenarios`) migrates the 106 scenario trees in `ynwa-integration-testing/scenarios/`.

