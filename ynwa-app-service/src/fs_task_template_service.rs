use std::path::PathBuf;

use async_trait::async_trait;
use ynwa_repository::TaskTemplateStorage;
use ynwa_tasks::{TaskGroup as StorageTaskGroup, TaskTemplate as StorageTaskTemplate};

use crate::contracts::{ServiceError, TaskGroup, TaskTemplate, TaskTemplateService};

pub struct FsTaskTemplateService {
    storage: TaskTemplateStorage,
}

impl FsTaskTemplateService {
    pub fn new(templates_dir: impl Into<PathBuf>) -> Self {
        Self {
            storage: TaskTemplateStorage::new(templates_dir),
        }
    }
}

#[async_trait]
impl TaskTemplateService for FsTaskTemplateService {
    async fn list_templates(&self) -> Result<Vec<TaskTemplate>, ServiceError> {
        let templates = self
            .storage
            .list_templates()
            .map_err(ServiceError::Storage)?;
        Ok(templates.into_iter().map(template_from_storage).collect())
    }
}

fn template_from_storage(template: StorageTaskTemplate) -> TaskTemplate {
    TaskTemplate {
        id: template.id,
        name: template.name,
        group: match template.group {
            StorageTaskGroup::Play => TaskGroup::Play,
            StorageTaskGroup::SetPiece => TaskGroup::SetPiece,
        },
        description: template.description,
        code: template.code,
    }
}

#[cfg(test)]
#[path = "fs_task_template_service_tests.rs"]
mod fs_task_template_service_tests;
