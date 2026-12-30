//! Task templates and task-based team compilation.

pub mod compile;
pub mod expand;
pub mod model;
pub mod placeholders;

pub use compile::{
    compile_partial_team, compile_team, validate_inline_code, validate_template, RosterError,
    TaskDiagnosticLocation, TeamTaskDiagnostic, TemplateValidationError,
};
pub use expand::{compensate_diagnostic, expand_template_source, ExpandedSource};
pub use model::{
    CompiledPlayerScript, CompiledTeam, PlayerTasks, Task, TaskGroup, TaskTemplate, TeamTasks,
};
pub use placeholders::{extract_params, parse_description, DescriptionPart, TemplateParam};

#[cfg(test)]
#[path = "compile_tests.rs"]
mod compile_tests;

#[cfg(test)]
#[path = "expand_tests.rs"]
mod expand_tests;

#[cfg(test)]
#[path = "placeholders_tests.rs"]
mod placeholders_tests;
