use std::path::PathBuf;

use async_trait::async_trait;
use uuid::Uuid;
use ynwa_repository::{analysis_config, validate_template_id, FsStorageError, TaskTemplateStorage};
use ynwa_tasks::{
    TaskGroup as StorageTaskGroup, TaskTemplate as StorageTaskTemplate, TemplateValidationError,
};

use crate::contracts::{
    CheckTemplateRequest, CheckTemplateResult, CodeDiagnostic, SaveTemplateRequest, ServiceError,
    TaskGroup, TaskTemplate, TaskTemplateService,
};
use crate::diagnostics::code_diagnostic;

pub struct FsTaskTemplateService {
    templates_dir: PathBuf,
    storage: TaskTemplateStorage,
}

impl FsTaskTemplateService {
    pub fn new(templates_dir: impl Into<PathBuf>) -> Self {
        let templates_dir = templates_dir.into();
        Self {
            storage: TaskTemplateStorage::new(templates_dir.clone()),
            templates_dir,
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

    async fn check_template(
        &self,
        request: CheckTemplateRequest,
    ) -> Result<CheckTemplateResult, ServiceError> {
        tokio::task::spawn_blocking(move || check_template_blocking(request))
            .await
            .map_err(|error| ServiceError::Simulation(format!("check template failed: {error}")))?
    }

    async fn save_template(
        &self,
        request: SaveTemplateRequest,
    ) -> Result<TaskTemplate, ServiceError> {
        let templates_dir = self.templates_dir.clone();
        let storage = self.storage.clone();
        tokio::task::spawn_blocking(move || {
            save_template_blocking(&templates_dir, &storage, request)
        })
        .await
        .map_err(|error| ServiceError::Simulation(format!("save template failed: {error}")))?
    }
}

fn check_template_blocking(
    request: CheckTemplateRequest,
) -> Result<CheckTemplateResult, ServiceError> {
    let config = analysis_config(ynwa_football::DEFAULT_GRID_DIMENSIONS);
    let template = StorageTaskTemplate {
        id: "check".to_string(),
        name: "Check".to_string(),
        group: StorageTaskGroup::Play,
        description: request.description,
        code: request.code,
    };
    match ynwa_tasks::validate_template(&template, &config) {
        Ok(warnings) => Ok(CheckTemplateResult {
            errors: vec![],
            warnings: warnings.iter().map(code_diagnostic).collect(),
        }),
        Err(errors) => Ok(CheckTemplateResult {
            errors: errors
                .iter()
                .filter_map(validation_error_diagnostic)
                .collect(),
            warnings: vec![],
        }),
    }
}

fn save_template_blocking(
    templates_dir: &std::path::Path,
    storage: &TaskTemplateStorage,
    request: SaveTemplateRequest,
) -> Result<TaskTemplate, ServiceError> {
    let name = request.name.trim().to_string();
    if name.is_empty() {
        return Err(ServiceError::InvalidInput(
            "template name must not be blank".to_string(),
        ));
    }
    let description = request.description.trim().to_string();
    if let Some(id) = &request.id {
        validate_template_id(id).map_err(ServiceError::InvalidInput)?;
    }

    let existing = if templates_dir.exists() {
        storage.list_templates().map_err(ServiceError::Storage)?
    } else {
        Vec::new()
    };

    if let Some(id) = &request.id {
        if !existing.iter().any(|template| template.id == *id) {
            return Err(ServiceError::InvalidInput(format!(
                "template '{id}' does not exist"
            )));
        }
    }

    let normalized_name = name.to_lowercase();
    if existing.iter().any(|template| {
        Some(template.id.as_str()) != request.id.as_deref()
            && template.name.trim().to_lowercase() == normalized_name
    }) {
        return Err(ServiceError::InvalidInput(format!(
            "template name '{name}' already exists"
        )));
    }

    let id = match request.id {
        Some(id) => id,
        None => generate_unique_id(&existing),
    };

    let template = StorageTaskTemplate {
        id,
        name,
        group: storage_group_from_contract(request.group),
        description,
        code: request.code,
    };

    let config = analysis_config(ynwa_football::DEFAULT_GRID_DIMENSIONS);
    if let Err(errors) = ynwa_tasks::validate_template(&template, &config) {
        let messages = errors
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("; ");
        return Err(ServiceError::InvalidInput(messages));
    }

    storage
        .save_template(&template)
        .map_err(|error| match error {
            FsStorageError::InvalidInput(message) => ServiceError::InvalidInput(message),
            FsStorageError::Storage(message) => ServiceError::Storage(message),
        })?;
    Ok(template_from_storage(template))
}

fn generate_unique_id(existing: &[StorageTaskTemplate]) -> String {
    loop {
        let candidate = Uuid::new_v4().to_string();
        if !existing.iter().any(|template| template.id == candidate) {
            return candidate;
        }
    }
}

fn validation_error_diagnostic(error: &TemplateValidationError) -> Option<CodeDiagnostic> {
    match error {
        TemplateValidationError::BlankName => None,
        TemplateValidationError::Compiler(diagnostic) => Some(code_diagnostic(diagnostic)),
    }
}

fn storage_group_from_contract(group: TaskGroup) -> StorageTaskGroup {
    match group {
        TaskGroup::Play => StorageTaskGroup::Play,
        TaskGroup::SetPiece => StorageTaskGroup::SetPiece,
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
