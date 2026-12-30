mod dto;
mod fs_compiled_team_repository;
mod fs_team_storage;
mod task_template_storage;
mod team_id;
mod template_id;

#[cfg(test)]
#[path = "fs_compiled_team_repository_tests.rs"]
mod fs_compiled_team_repository_tests;

#[cfg(test)]
#[path = "fs_team_storage_tests.rs"]
mod fs_team_storage_tests;

#[cfg(test)]
#[path = "task_template_storage_tests.rs"]
mod task_template_storage_tests;

#[cfg(test)]
#[path = "tasks_dto_tests.rs"]
mod tasks_dto_tests;

#[cfg(test)]
#[path = "team_id_tests.rs"]
mod team_id_tests;

#[cfg(test)]
#[path = "template_id_tests.rs"]
mod template_id_tests;

pub use fs_compiled_team_repository::{analysis_config, FsCompiledTeamRepository};
pub use fs_team_storage::{FsPlayerData, FsStorageError, FsTeamData, FsTeamEntry, FsTeamStorage};
pub use task_template_storage::TaskTemplateStorage;
pub use team_id::validate_team_id;
pub use template_id::validate_template_id;
