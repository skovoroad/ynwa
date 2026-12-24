# Tasks

## 1. Extract `PlayerSkills` in `ynwa-core`

- [ ] 1.1 Red: declare `PlayerSkills` in `ynwa-core/src/repository.rs` (re-exported from `ynwa-core/src/lib.rs`), change `PlayerStatic` to `{ name: String, skills: PlayerSkills }`, update `player_cost`, `team_cost`, and `validate_team_budget` signatures in `ynwa-core/src/skill_budget.rs` to take `&PlayerSkills` / `&[PlayerSkills]` with `todo!()` bodies, and update `ynwa-core/src/skill_budget_tests.rs` to pass `PlayerSkills`; verify `cargo test -p ynwa-core` fails (red).
- [ ] 1.2 Green: implement `player_cost`, `team_cost`, and `validate_team_budget` over `PlayerSkills` in `ynwa-core/src/skill_budget.rs`; verify `cargo test -p ynwa-core` passes (green).

## 2. Adopt `PlayerSkills` in `ynwa-repository` and `ynwa-football`

- [ ] 2.1 Red: update `FsPlayerStaticUpdate` in `ynwa-repository/src/fs_team_storage.rs` to `{ number: u32, skills: PlayerSkills }` with `todo!()` in `save_team_skills`, and update `ynwa-repository/src/fs_team_storage_tests.rs`, `ynwa-repository/src/fs_compiled_team_repository_tests.rs`, and `ynwa-football/src/lib.rs` to use `PlayerStatic { name, skills }` and `FsPlayerStaticUpdate { number, skills }`; verify `cargo test -p ynwa-repository` fails (red).
- [ ] 2.2 Green: implement `FsTeamStorage` (`load_player`, `save_team`, `save_team_skills`, `validate_static`, `validate_rates`, `validate_discrete_rates`) over `PlayerSkills` and update `ynwa-football/src/lib.rs` player builder wiring; verify `cargo test -p ynwa-repository -p ynwa-football` passes (green).

## 3. Remove `ynwa_core::SkillCostEntry` Re-Export in `ynwa-app-service`

- [ ] 3.1 Red: replace `pub use ynwa_core::SkillCostEntry;` in `ynwa-app-service/src/lib.rs` with a service-owned `pub struct SkillCostEntry`, put `todo!()` in `FsTeamService::get_skill_budget_rules`, and add/update tests in `ynwa-app-service/src/fs_team_service_tests.rs` verifying `get_skill_budget_rules` returns service-owned `SkillCostEntry` values and `save_team` / `save_team_skills` validate budgets directly via `PlayerSkills`; verify `cargo test -p ynwa-app-service` fails (red).
- [ ] 3.2 Green: map `ynwa_core::SkillCostEntry` to service-owned `SkillCostEntry` in `FsTeamService::get_skill_budget_rules`, convert `PlayerStaticAttributes` directly to `ynwa_core::PlayerSkills` in `save_team`, `save_team_skills`, and `fs_team_data_from_details` (removing dummy `name: String::new()`), and verify `ynwa-app-service/src/lib.rs` has zero `pub use` re-exports of engine/storage/compiler crates; verify `cargo test -p ynwa-app-service` and `cargo test --manifest-path ynwa-app/src-tauri/Cargo.toml` pass (green).

## 4. Strengthen Documentation and Full Verification

- [ ] 4.1 Update rule #12 in `openspec/config.yaml` to explicitly state that `ynwa-app-service`'s public API must own all of its exposed types (except `ynwa_replay_format::MatchReplay`) and must never `pub use` or expose types from `ynwa-core`, `ynwa-football`, `ynwa-repository`, `ynwa-recording`, `ynwa-decisions`, or `ynwa-fs-compiler` so future distributed deployments can run service contracts and clients on hosts without engine crates.
- [ ] 4.2 Run full verification — `cargo test --workspace`, `cargo test --manifest-path ynwa-app/src-tauri/Cargo.toml`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo clippy --manifest-path ynwa-app/src-tauri/Cargo.toml --all-targets -- -D warnings`, and `cargo fmt --check` — verifying all checks pass with zero warnings.

