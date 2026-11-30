mod interpreter;
mod lexer;
mod parser;

use std::fmt;

use interpreter::interpret;
use parser::parse;
pub use parser::{DataType, Statement, Value};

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
    interpret(&program)
}

#[cfg(test)]
mod tests {
    use super::{DataType, Statement, Value, lexer::lex, parser::parse, run};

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
    fn deklarationen_leiten_alle_datentypen_automatisch_ab() {
        let source = r#"Aetas est 40
Temperatura est 36.5
Nomen est "Marcus"
Activus est verum
Absens est falsum
Vacuum est nihil"#;

        let program = parse(lex(source).unwrap()).unwrap();
        assert_eq!(
            program,
            vec![
                Statement::Declaration {
                    name: "Aetas".into(),
                    value: Value::Numerus(40.0),
                    line: 1,
                },
                Statement::Declaration {
                    name: "Temperatura".into(),
                    value: Value::Numerus(36.5),
                    line: 2,
                },
                Statement::Declaration {
                    name: "Nomen".into(),
                    value: Value::Textus("Marcus".into()),
                    line: 3,
                },
                Statement::Declaration {
                    name: "Activus".into(),
                    value: Value::Veritas(true),
                    line: 4,
                },
                Statement::Declaration {
                    name: "Absens".into(),
                    value: Value::Veritas(false),
                    line: 5,
                },
                Statement::Declaration {
                    name: "Vacuum".into(),
                    value: Value::Nihil,
                    line: 6,
                },
            ]
        );

        let inferred_types: Vec<DataType> = program
            .iter()
            .map(|statement| match statement {
                Statement::Declaration { value, .. } => value.data_type(),
                _ => unreachable!(),
            })
            .collect();
        assert_eq!(
            inferred_types,
            vec![
                DataType::Numerus,
                DataType::Numerus,
                DataType::Textus,
                DataType::Veritas,
                DataType::Veritas,
                DataType::Nihil,
            ]
        );
        assert_eq!(run(source).unwrap(), "");
    }

    #[test]
    fn datenbezeichner_muessen_mit_grossbuchstaben_beginnen() {
        let error = run("aetas est 40").unwrap_err();
        assert!(error.message.contains("Großbuchstaben"));
    }

    #[test]
    fn schluesselwoerter_sind_kleingeschrieben_und_case_sensitive() {
        let error = run("Aetas Est 40").unwrap_err();
        assert!(error.message.contains("est"));
    }

    #[test]
    fn erneute_deklaration_ist_keine_neuzuweisung() {
        let error = run("Aetas est 40\nAetas est 41").unwrap_err();
        assert!(error.message.contains("Neuzuweisungen"));
    }

    #[test]
    fn integer_und_littera_sind_keine_datentypen() {
        for source in ["Aetas est integer", "Littera est littera"] {
            assert!(run(source).is_err());
        }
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
