use std::collections::BTreeMap;
use std::path::Path;

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use ynwa_fs_compiler::codegen::HandlerKind;
use ynwa_tasks::{PlayerTasks, Task, TaskGroup, TaskTemplate};

#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct MetaTomlDto {
    pub display_name: String,
    #[serde(with = "skill_budget_serde")]
    pub skill_budget: Option<u32>,
}

mod skill_budget_serde {
    use super::*;

    #[derive(Deserialize)]
    #[serde(untagged)]
    enum SkillBudgetRepr {
        Limit(u32),
        Mode(String),
    }

    pub fn serialize<S: Serializer>(value: &Option<u32>, serializer: S) -> Result<S::Ok, S::Error> {
        match value {
            Some(limit) => serializer.serialize_u32(*limit),
            None => serializer.serialize_str("unlimited"),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<u32>, D::Error> {
        match SkillBudgetRepr::deserialize(deserializer)? {
            SkillBudgetRepr::Limit(limit) => Ok(Some(limit)),
            SkillBudgetRepr::Mode(mode) if mode == "unlimited" => Ok(None),
            SkillBudgetRepr::Mode(mode) => Err(D::Error::custom(format!(
                "invalid skill_budget {mode:?}: expected a non-negative integer or \"unlimited\""
            ))),
        }
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct StaticTomlDto {
    pub name: String,
    pub reaction_rate: u32,
    pub speed_rate: u32,
    pub tackle_rate: u32,
    pub shot_power: u32,
    pub shot_accuracy: u32,
}

#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct TacticalTomlDto {
    pub number: u32,
    #[serde(default)]
    pub play_positions: std::collections::HashMap<String, String>,
    #[serde(default)]
    pub set_piece_positions: std::collections::HashMap<String, String>,
}

pub(crate) fn read_toml<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T, String> {
    let content = std::fs::read_to_string(path)
        .map_err(|e| format!("Cannot read '{}': {}", path.display(), e))?;
    toml::from_str(&content).map_err(|e| format!("Cannot parse '{}': {}", path.display(), e))
}

pub(crate) fn write_toml<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    let content = toml::to_string(value)
        .map_err(|e| format!("Cannot serialize '{}': {}", path.display(), e))?;
    std::fs::write(path, content).map_err(|e| format!("Cannot write '{}': {}", path.display(), e))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum TaskGroupDto {
    Play,
    SetPiece,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TaskTemplateTomlDto {
    pub name: String,
    pub group: TaskGroupDto,
    pub description: String,
    pub code: String,
}

impl From<&TaskTemplate> for TaskTemplateTomlDto {
    fn from(template: &TaskTemplate) -> Self {
        Self {
            name: template.name.clone(),
            group: match template.group {
                TaskGroup::Play => TaskGroupDto::Play,
                TaskGroup::SetPiece => TaskGroupDto::SetPiece,
            },
            description: template.description.clone(),
            code: template.code.clone(),
        }
    }
}

impl TaskTemplateTomlDto {
    pub(crate) fn into_template(self, id: String) -> TaskTemplate {
        TaskTemplate {
            id,
            name: self.name,
            group: match self.group {
                TaskGroupDto::Play => TaskGroup::Play,
                TaskGroupDto::SetPiece => TaskGroup::SetPiece,
            },
            description: self.description,
            code: self.code,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum TaskEntryDto {
    Template {
        template: String,
        #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
        params: BTreeMap<String, String>,
    },
    Code {
        code: String,
    },
}

impl From<&Task> for TaskEntryDto {
    fn from(task: &Task) -> Self {
        match task {
            Task::Templated {
                template_id,
                params,
            } => TaskEntryDto::Template {
                template: template_id.clone(),
                params: params.clone(),
            },
            Task::InlineCode { code } => TaskEntryDto::Code { code: code.clone() },
        }
    }
}

impl From<TaskEntryDto> for Task {
    fn from(entry: TaskEntryDto) -> Self {
        match entry {
            TaskEntryDto::Template { template, params } => Task::Templated {
                template_id: template,
                params,
            },
            TaskEntryDto::Code { code } => Task::InlineCode { code },
        }
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TasksTomlDto {
    pub i_have_ball: TaskEntryDto,
    pub ball_is_free: TaskEntryDto,
    pub team_has_ball: TaskEntryDto,
    pub opponent_has_ball: TaskEntryDto,
    pub team_has_set_piece: TaskEntryDto,
    pub opponent_has_set_piece: TaskEntryDto,
    pub i_have_set_piece: TaskEntryDto,
}

#[allow(dead_code)]
impl TasksTomlDto {
    pub(crate) fn from_player_tasks(tasks: &PlayerTasks) -> Self {
        let [i_have_ball, ball_is_free, team_has_ball, opponent_has_ball, team_has_set_piece, opponent_has_set_piece, i_have_set_piece] =
            HandlerKind::ALL.map(|kind| TaskEntryDto::from(tasks.task(kind)));
        Self {
            i_have_ball,
            ball_is_free,
            team_has_ball,
            opponent_has_ball,
            team_has_set_piece,
            opponent_has_set_piece,
            i_have_set_piece,
        }
    }

    pub(crate) fn into_player_tasks(self, number: u32) -> PlayerTasks {
        let entries = [
            self.i_have_ball,
            self.ball_is_free,
            self.team_has_ball,
            self.opponent_has_ball,
            self.team_has_set_piece,
            self.opponent_has_set_piece,
            self.i_have_set_piece,
        ];
        let mut tasks = entries.map(|entry| Some(Task::from(entry)));
        PlayerTasks::new(number, |kind| {
            tasks[kind.index()]
                .take()
                .expect("each handler task is built exactly once")
        })
    }
}
