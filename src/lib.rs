mod ast;
mod interpreter;
mod lexer;
mod parser;

#[cfg(test)]
mod tests;

use std::fmt;

pub use ast::*;
use interpreter::interpret;
use parser::parse;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LanguageError {
    pub line: usize,
    pub column: usize,
    pub end_column: usize,
    pub message: String,
}

impl LanguageError {
    pub(crate) fn new(line: usize, message: impl Into<String>) -> Self {
        Self {
            line,
            column: 1,
            end_column: 1,
            message: message.into(),
        }
    }

    pub(crate) fn at(
        line: usize,
        column: usize,
        end_column: usize,
        message: impl Into<String>,
    ) -> Self {
        Self {
            line,
            column,
            end_column,
            message: message.into(),
        }
    }
}

impl fmt::Display for LanguageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "Linea {}, columna {}: {}",
            self.line, self.column, self.message
        )
    }
}

impl std::error::Error for LanguageError {}

pub fn run(source: &str) -> Result<String, LanguageError> {
    let tokens = lexer::lex(source)?;
    let program = parse(tokens)?;
    interpret(&program)
}
