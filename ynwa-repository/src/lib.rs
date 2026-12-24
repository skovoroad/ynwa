mod dto;
mod fs_compiled_team_repository;
mod fs_team_storage;
mod team_id;

#[cfg(test)]
#[path = "fs_compiled_team_repository_tests.rs"]
mod fs_compiled_team_repository_tests;

#[cfg(test)]
#[path = "fs_team_storage_tests.rs"]
mod fs_team_storage_tests;

#[cfg(test)]
#[path = "team_id_tests.rs"]
mod team_id_tests;

pub use fs_compiled_team_repository::{analysis_config, FsCompiledTeamRepository};
pub use fs_team_storage::{
    FsPlayerData, FsPlayerStaticUpdate, FsStorageError, FsTeamData, FsTeamEntry, FsTeamStorage,
};
pub use team_id::validate_team_id;
