# Proposal

## Why

Stage 1 item 8 of `context/arch/mvp-roadmap.md` adds player skill editing to the Team Editor. Building on the core progressive skill budget model (`core-skill-budget` and `context/arch/skill-budget-model.md`), this change persists each team's immutable skill budget, exposes budget rules and dedicated skill-saving endpoints through `TeamService` and Tauri IPC, normalizes built-in teams in `teams/`, and delivers the streamlined Team Skills Editor modal in the desktop UI.

## What Changes

- **Storage (`ynwa-repository`) and built-in `teams/`:**
  - **BREAKING** Add a required `skill_budget` field to `meta.toml` (either a numeric point limit such as `500` or `"unlimited"`), mapped to `Option<u32>` on `FsTeamData`.
  - Add a storage method to persist updated player static attributes (`static.toml`) independently of tactical positions, preamble, and handlers.
  - Set `skill_budget = 500` in `meta.toml` and round all non-multiple-of-10 static attributes to multiples of `10` across all 8 built-in teams in `teams/`.
- **Application Service (`ynwa-app-service`):**
  - Add `skill_budget: Option<u32>` to `TeamDetails`.
  - Define the application-owned list of allowed preset budgets (`[Some(300), Some(500), Some(750), Some(1000), None]`) and expose `TeamService::get_skill_budget_rules()` returning the preset budgets alongside the progressive skill cost table from `ynwa-core::skill_budget`.
  - Add `TeamService::save_team_skills(team_id, players)` that validates roster numbers `1..=11`, validates discrete skills and total cost against the team's persisted `skill_budget` via `ynwa_core::skill_budget::validate_team_budget`, and persists only static attributes without touching positions, code, or `skill_budget`.
  - Update `TeamService::save_team` to reject changes to `skill_budget` (immutability) and validate player skills against `ynwa_core::skill_budget::validate_team_budget`.
- **Tauri IPC and Frontend API (`ynwa-app/src-tauri`, `ynwa-app/src/api/`):**
  - Expose `get_skill_budget_rules` and `save_team_skills` IPC commands and `getSkillBudgetRules()` / `saveTeamSkills(teamId, players)` helpers in `src/api/teams.ts`.
  - Mirror `skill_budget: number | null` on `TeamDetailsDto` and `TeamDetails`.
- **Desktop Frontend (`ynwa-app/src/`):**
  - Add two entry points to open the Team Skills Editor modal: a button in the Editor top toolbar next to the team name, and a button inside `SkillsInspectorPane` directly beneath the 5 skill bars in the same accordion section.
  - Implement `SkillsModal.svelte` as a streamlined full-window modal:
    - Compact header with team `display_name`, mode switch (`По игроку` | `По скиллу`), and `✕` close button (no extra explanatory badges or `?` help button).
    - Single team budget bar (no per-player budget); for unlimited teams, display `"Без ограничений"` with a progress bar relative to the theoretical maximum (`1705`).
    - Left column without column-header clutter, player roles, or mini progress bars: shows `#NN Name` + player's spent points ("По игроку") or `SHORT Name` + team's spent points on that skill ("По скиллу").
    - Right column without tier legend, instructional hints, or skill descriptions: 10 clickable color-coded cubes (`10..100` step `10`) with the step cost (`0`/`1`/`2`/`4`/`8`) rendered inside every cube (filled and unfilled) and the numeric value (`10..100`) on the right.
    - Soft-cap editing: temporary budget overflow is allowed while adjusting skills, disabling "Сохранить" with a clear overflow message until within budget.
    - Footer with "Сохранить" on the left and "Отмена" on the right.
    - Immediate save: confirming "Сохранить" persists skills directly via `saveTeamSkills`, updates `static_attributes` in both `savedTeam` and `draftTeam` without altering unsaved position/code edits or `isDirty`, and closes the modal.

## Capabilities

### New Capabilities
<!-- None -->

### Modified Capabilities
- `desktop-app`: Extend team load/save service and IPC contracts with `skill_budget`, `get_skill_budget_rules`, and `save_team_skills`; add toolbar and inspector entry points; and add the Team Skills Editor modal requirement.

## Acceptance Scenarios

This change modifies and adds the following scenarios under `specs/desktop-app/spec.md`:
- Modified in `Async Team Load and Save Service`:
  - `Loading a full team by opaque identifier` (includes `skill_budget`)
  - `Saving an edited team including uncompilable FootballScript drafts` (validates discrete skills and budget immutability)
  - `Rejecting invalid request payloads with invalid-input errors and storage failures with storage errors` (rejects non-multiple-of-10 skills, budget overflow, and mutated `skill_budget`)
  - Added: `Fetching skill budget rules returns preset tiers and core cost table`
  - Added: `Saving team skills persists only static attributes and enforces team budget`
- Modified in `Team Editor Shell Layout, Splitters, and Collapsible Inspector`:
  - `Top toolbar displays team name on the left and action controls with Back on the right` (includes toolbar skills button next to team name)
- Replaced `Team Editor Read-Only Player Skills Inspector` with `Team Editor Player Skills Inspector`:
  - `Skills inspector displays the selected player's 5 static attributes with 10-tier color bars and edit button`
  - `Switching active players on the pitch or via the set-piece taker slot updates the inspector header and skill values`
  - `Inspector skills accordion section toggles open and closed independently of the right panel collapse rail`
- Modified in `IPC Team Editor Commands and Frontend API`:
  - `Fetching skill budget rules and saving team skills through IPC commands`
  - `Consuming team editor contracts exclusively through src/api/`
- Added in `Team Skills Editor Modal`:
  - `Opening the skills modal from toolbar or inspector displays compact layout with step costs inside cubes`
  - `Switching between By Player and By Skill views updates master list totals and editor rows`
  - `Soft-cap editing allows temporary overflow and blocks saving until within team budget`
  - `Unlimited league displays no-limit label with progress bar against theoretical maximum`
  - `Saving skills persists immediately without affecting unsaved tactic or code edits`
  - `Canceling or closing the modal discards skill draft and save errors keep modal open`

## Impact

- Prerequisite: `core-skill-budget` must be implemented before applying this change.
- Affected crates/files: `ynwa-repository`, `teams/*/meta.toml`, `teams/*/players/*/static.toml`, `ynwa-app-service`, `ynwa-app/src-tauri`, `ynwa-app/src/`.
- No changes to match simulation (`ynwa-core::world`, `ynwa-football`).
