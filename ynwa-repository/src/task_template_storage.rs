use std::path::{Path, PathBuf};

use ynwa_tasks::TaskTemplate;

use crate::dto::{read_toml, write_toml, TaskTemplateTomlDto};
use crate::fs_team_storage::FsStorageError;
use crate::template_id::validate_template_id;

/// Pure filesystem storage for `<base>/<template_id>.toml` task templates.
#[derive(Debug, Clone)]
pub struct TaskTemplateStorage {
    base: PathBuf,
}

impl TaskTemplateStorage {
    pub fn new(base: impl Into<PathBuf>) -> Self {
        Self { base: base.into() }
    }

    pub fn list_templates(&self) -> Result<Vec<TaskTemplate>, String> {
        let directory = std::fs::read_dir(&self.base)
            .map_err(|e| format!("Cannot read '{}': {}", self.base.display(), e))?;
        let mut templates = Vec::new();

        for entry in directory {
            let entry =
                entry.map_err(|e| format!("Cannot read '{}': {}", self.base.display(), e))?;
            let path = entry.path();
            if !path.is_file()
                || path.extension().and_then(|extension| extension.to_str()) != Some("toml")
            {
                continue;
            }
            let id = path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .unwrap_or_default()
                .to_string();
            validate_template_id(&id)?;
            templates.push(read_template(&path, id)?);
        }

        templates.sort_by(|left, right| left.id.cmp(&right.id));
        Ok(templates)
    }

    pub fn load_template(&self, id: &str) -> Result<TaskTemplate, String> {
        validate_template_id(id)?;
        let path = self.base.join(format!("{id}.toml"));
        read_template(&path, id.to_string())
    }

    /// Loads `<base>/<id>.toml` only when it exists and the id is valid, returning `None` otherwise.
    pub fn load_referenced_template(&self, id: &str) -> Result<Option<TaskTemplate>, String> {
        if validate_template_id(id).is_err() {
            return Ok(None);
        }
        let path = self.base.join(format!("{id}.toml"));
        if !path.exists() {
            return Ok(None);
        }
        read_template(&path, id.to_string()).map(Some)
    }

    pub fn save_template(&self, template: &TaskTemplate) -> Result<(), FsStorageError> {
        validate_template_id(&template.id).map_err(FsStorageError::InvalidInput)?;
        if template.name.trim().is_empty() {
            return Err(FsStorageError::InvalidInput(
                "template name must not be blank".to_string(),
            ));
        }
        std::fs::create_dir_all(&self.base).map_err(|e| {
            FsStorageError::Storage(format!("Cannot create '{}': {}", self.base.display(), e))
        })?;
        let path = self.base.join(format!("{}.toml", template.id));
        write_toml(&path, &TaskTemplateTomlDto::from(template)).map_err(FsStorageError::Storage)
    }
}

fn read_template(path: &Path, id: String) -> Result<TaskTemplate, String> {
    let dto: TaskTemplateTomlDto = read_toml(path)?;
    Ok(dto.into_template(id))
}
