mod interpreter;
mod lexer;
mod parser;

use std::fmt;

use interpreter::interpret;
pub use parser::Statement;
use parser::parse;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LanguageError {
    pub line: usize,
    pub message: String,
}

impl LanguageError {
    pub(crate) fn new(line: usize, message: impl Into<String>) -> Self {
        Self {
            line,
            message: message.into(),
        }
    }
}

impl fmt::Display for LanguageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Zeile {}: {}", self.line, self.message)
    }
}

impl std::error::Error for LanguageError {}

pub fn run(source: &str) -> Result<String, LanguageError> {
    let tokens = lexer::lex(source)?;
    let program = parse(tokens)?;
    Ok(interpret(&program))
}

#[cfg(test)]
mod tests {
    use super::run;

    #[test]
    fn scribe_gibt_text_aus() {
        assert_eq!(run("scribe \"Salve\"").unwrap(), "Salve\n");
    }

    #[test]
    fn repete_wiederholt_einen_block() {
        let source = "repete 3\n    scribe \"Salve\"\nfinis";
        assert_eq!(run(source).unwrap(), "Salve\nSalve\nSalve\n");
    }

    #[test]
    fn verschachtelte_repete_bloecke_werden_korrekt_ausgefuehrt() {
        let source = r#"repete 3
    scribe "Salve"
    repete 2
        scribe "Mundus"
    finis
finis

scribe "Finis""#;
        let expected =
            "Salve\nMundus\nMundus\nSalve\nMundus\nMundus\nSalve\nMundus\nMundus\nFinis\n";
        assert_eq!(run(source).unwrap(), expected);
    }

    #[test]
    fn fehlendes_finis_wird_gemeldet() {
        let error = run("repete 2\nscribe \"Salve\"").unwrap_err();
        assert!(error.message.contains("finis"));
    }

    #[test]
    fn ungueltiger_string_wird_gemeldet() {
        let error = run("scribe \"Salve").unwrap_err();
        assert!(error.message.contains("String"));
    }
}
