mod ast;
mod interpreter;
mod lexer;
mod parser;

#[cfg(test)]
mod tests;

use std::{fmt, io};

pub use ast::*;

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

    /// Formats the error together with the affected source line and a marker.
    pub fn render(&self, source: &str) -> String {
        let Some(line) = source.lines().nth(self.line.saturating_sub(1)) else {
            return self.to_string();
        };

        let line_number_width = self.line.to_string().len();
        let line_length = line.chars().count();
        let start = self.column.clamp(1, line_length.saturating_add(1));
        let end = self.end_column.max(start).min(line_length.max(start));
        let marker_width = end.saturating_sub(start).saturating_add(1);

        format!(
            "{}\n{:width$} |\n{} | {}\n{:width$} | {}{}",
            self,
            "",
            self.line,
            line,
            "",
            " ".repeat(start.saturating_sub(1)),
            "^".repeat(marker_width),
            width = line_number_width,
        )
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
    run_with_input(source, "")
}

/// Executes source code with text supplied as the program's standard input.
pub fn run_with_input(source: &str, input: &str) -> Result<String, LanguageError> {
    let mut input = io::Cursor::new(input.as_bytes());
    let mut output = Vec::new();
    run_with_io(source, &mut input, &mut output)?;
    Ok(String::from_utf8(output).expect("LatinaMachina output is valid UTF-8"))
}

/// Executes source code using streaming input and output.
pub fn run_with_io(
    source: &str,
    input: &mut dyn io::BufRead,
    output: &mut dyn io::Write,
) -> Result<(), LanguageError> {
    let tokens = lexer::lex(source)?;
    let program = parser::parse(tokens)?;
    interpreter::interpret(&program, input, output)
}
