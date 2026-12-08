//! FootballScript compiler.

pub mod ast;
pub mod diagnostics;
pub mod lexer;
pub mod parser;
pub mod registry;
pub mod types;

#[cfg(test)]
#[path = "diagnostics_tests.rs"]
mod diagnostics_tests;

#[cfg(test)]
#[path = "lexer_tests.rs"]
mod lexer_tests;

#[cfg(test)]
#[path = "parser_tests.rs"]
mod parser_tests;

#[cfg(test)]
#[path = "types_tests.rs"]
mod types_tests;
