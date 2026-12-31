## REMOVED Requirements

### Requirement: FootballScript Roster Compilation
**Reason**: Team-level task compilation (both strict 11x7 teams and partial 1..=11 test fixtures) is now owned by `ynwa-tasks` (`compile_team` / `compile_partial_team` in the `task-templates` specification). Removing `ynwa-fs-compiler::team` keeps `ynwa-fs-compiler` a pure single-handler FootballScript compiler with no roster or team concepts.
**Migration**: Call `ynwa_tasks::compile_team` or `ynwa_tasks::compile_partial_team` over `TeamTasks` and a template map instead of `ynwa_fs_compiler::team::{assemble_team, assemble_partial_team, TeamSource, PlayerSource}`.

