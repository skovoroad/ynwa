use std::collections::BTreeMap;

use ynwa_fs_compiler::codegen::HandlerKind;

/// Whether a template is used in open play or during set pieces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskGroup {
    Play,
    SetPiece,
}

/// A reusable, named FootballScript snippet with parameter declarations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskTemplate {
    pub id: String,
    pub name: String,
    pub group: TaskGroup,
    pub description: String,
    pub code: String,
}

/// One assigned player task: either a parameterized template or inline code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Task {
    Templated {
        template_id: String,
        params: BTreeMap<String, String>,
    },
    InlineCode {
        code: String,
    },
}

/// The seven reaction handler tasks of one player.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerTasks {
    number: u32,
    tasks: [Task; 7],
}

impl PlayerTasks {
    pub fn new(number: u32, build: impl FnMut(HandlerKind) -> Task) -> Self {
        Self {
            number,
            tasks: HandlerKind::ALL.map(build),
        }
    }

    pub fn number(&self) -> u32 {
        self.number
    }

    pub fn task(&self, kind: HandlerKind) -> &Task {
        &self.tasks[kind.index()]
    }
}

/// All players of a team with their assigned handler tasks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamTasks {
    pub players: Vec<PlayerTasks>,
}

/// One compiled player script tagged with its squad number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompiledPlayerScript {
    pub number: u32,
    pub script: String,
}

/// A fully compiled team: one script per player.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompiledTeam {
    pub player_scripts: Vec<CompiledPlayerScript>,
}
