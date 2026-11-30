mod interpreter;
mod lexer;
mod parser;

use std::fmt;

use interpreter::interpret;
use parser::parse;
pub use parser::{
    ComparisonOperator, ConditionalBranch, DataType, Expression, ScribeArgument, Statement, Value,
};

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
        write!(formatter, "Linea {}: {}", self.line, self.message)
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
    fn scribe_gibt_deklarierte_datenreferenzen_aus() {
        let source = r#"Alter est 40
Name est "Markus"
Aktiv est verum
Inaktiv est falsum
OhneWert est nihil

scribe Alter
scribe Name
scribe Aktiv
scribe Inaktiv
scribe OhneWert"#;

        assert_eq!(run(source).unwrap(), "40\nMarkus\nverum\nfalsum\nnihil\n");
    }

    #[test]
    fn scribe_meldet_nicht_deklarierte_datenreferenzen() {
        let error = run("scribe Unbekannt").unwrap_err();
        assert!(error.message.contains("Unbekannt"));
        assert!(error.message.contains("non declarata"));
    }

    #[test]
    fn repete_wiederholt_einen_block() {
        let source = "repete 3\n    scribe \"Salve\"\nfinis";
        assert_eq!(run(source).unwrap(), "Salve\nSalve\nSalve\n");
    }

    #[test]
    fn si_fuehrt_einen_zutreffenden_zweig_aus() {
        let source = r#"Aetas est 20

si Aetas > 18
    scribe "Adultus"
finis"#;

        assert_eq!(run(source).unwrap(), "Adultus\n");
    }

    #[test]
    fn sin_und_alioquin_werden_von_oben_nach_unten_geprueft() {
        let program = |age| {
            format!(
                r#"Aetas est {age}

si Aetas >= 18
    scribe "Adultus"
sin Aetas >= 16
    scribe "Adulescens"
sin Aetas >= 13
    scribe "Iuvenis"
alioquin
    scribe "Infans"
finis"#
            )
        };

        assert_eq!(run(&program(20)).unwrap(), "Adultus\n");
        assert_eq!(run(&program(16)).unwrap(), "Adulescens\n");
        assert_eq!(run(&program(14)).unwrap(), "Iuvenis\n");
        assert_eq!(run(&program(10)).unwrap(), "Infans\n");
    }

    #[test]
    fn conditiones_possunt_esse_nested() {
        let source = r#"Aetas est 25
Activus est verum

si Aetas >= 18
    si Activus
        scribe "Activus"
    alioquin
        scribe "Inactivus"
    finis
alioquin
    scribe "Minor"
finis"#;

        assert_eq!(run(source).unwrap(), "Activus\n");
    }

    #[test]
    fn conditio_debet_esse_veritas() {
        let source = r#"Aetas est 20
si Aetas
    scribe "Numquam"
finis"#;
        let error = run(source).unwrap_err();
        assert!(error.message.contains("veritas"));
        assert!(error.message.contains("numerus"));
    }

    #[test]
    fn comparationes_requirunt_numeros() {
        let source = r#"Nomen est "Marcus"
si Nomen > 1
    scribe "Numquam"
finis"#;
        let error = run(source).unwrap_err();
        assert!(error.message.contains("Comparatio"));
        assert!(error.message.contains("textus"));
    }

    #[test]
    fn omnes_operatores_comparationis_operantur() {
        let cases = [
            ("2 > 1", true),
            ("1 > 2", false),
            ("2 >= 2", true),
            ("1 >= 2", false),
            ("1 < 2", true),
            ("2 < 1", false),
            ("2 <= 2", true),
            ("2 <= 1", false),
            ("2 != 1", true),
            ("2 != 2", false),
            ("2 aequalis 2", true),
            ("2 aequalis 1", false),
        ];

        for (comparison, expected) in cases {
            let source = format!(
                r#"si {comparison}
    scribe "verum"
alioquin
    scribe "falsum"
finis"#
            );
            let expected_output = if expected { "verum\n" } else { "falsum\n" };
            assert_eq!(run(&source).unwrap(), expected_output, "{comparison}");
        }
    }

    #[test]
    fn aequalis_et_inaequalitas_omnes_valores_eiusdem_generis_comparant() {
        let source = r#"Nomen est "Marcus"
Activus est verum
Vacuum est nihil

si Nomen aequalis "Marcus"
    scribe "textus"
finis
si Activus aequalis verum
    scribe "veritas"
finis
si Vacuum aequalis nihil
    scribe "nihil"
finis
si Nomen != "Julia"
    scribe "inaequalis"
finis"#;

        assert_eq!(run(source).unwrap(), "textus\nveritas\nnihil\ninaequalis\n");
    }

    #[test]
    fn aequalis_genera_diversa_reicit() {
        let error = run(r#"si 1 aequalis "1"
    scribe "Numquam"
finis"#)
        .unwrap_err();
        assert!(error.message.contains("genera eadem"));
        assert!(error.message.contains("numerus"));
        assert!(error.message.contains("textus"));
    }

    #[test]
    fn duplex_signum_aequalitatis_non_permittitur() {
        let error = run(r#"si 1 == 1
    scribe "Numquam"
finis"#)
        .unwrap_err();
        assert!(error.message.contains("=="));
        assert!(error.message.contains("Verbum reservatum ignotum"));
    }

    #[test]
    fn syntax_conditionalis_invalida_reicitur() {
        let sin_extra = run("sin verum\n    scribe \"X\"\nfinis").unwrap_err();
        assert!(sin_extra.message.contains("sin"));

        let alioquin_extra = run("alioquin\n    scribe \"X\"\nfinis").unwrap_err();
        assert!(alioquin_extra.message.contains("alioquin"));

        let repeated_alioquin = run(r#"si falsum
    scribe "A"
alioquin
    scribe "B"
alioquin
    scribe "C"
finis"#)
        .unwrap_err();
        assert!(repeated_alioquin.message.contains("alioquin"));

        let sin_after_alioquin = run(r#"si falsum
    scribe "A"
alioquin
    scribe "B"
sin verum
    scribe "C"
finis"#)
        .unwrap_err();
        assert!(sin_after_alioquin.message.contains("sin"));

        let missing_finis = run("si verum\n    scribe \"X\"").unwrap_err();
        assert!(missing_finis.message.contains("finis"));
    }

    #[test]
    fn alias_ist_keine_alternative_zu_alioquin() {
        let error = run(r#"si falsum
    scribe "A"
alias
    scribe "B"
finis"#)
        .unwrap_err();
        assert!(error.message.contains("alias"));
        assert!(error.message.contains("Verbum reservatum ignotum"));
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
    fn explizite_typangaben_erzeugen_dieselbe_ast_repraesentation() {
        let declarations = [
            ("Aetas est 40", "Aetas numerus est 40"),
            ("Nomen est \"Marcus\"", "Nomen textus est \"Marcus\""),
            ("Activus est verum", "Activus veritas est verum"),
        ];

        for (inferred, explicit) in declarations {
            let inferred_ast = parse(lex(inferred).unwrap()).unwrap();
            let explicit_ast = parse(lex(explicit).unwrap()).unwrap();
            assert_eq!(explicit_ast, inferred_ast);
        }
    }

    #[test]
    fn explizite_typangaben_pruefen_den_zugewiesenen_wert() {
        let conflicts = [
            ("Aetas numerus est \"quadraginta\"", "numerus", "textus"),
            ("Nomen textus est 40", "textus", "numerus"),
            ("Activus veritas est nihil", "veritas", "nihil"),
        ];

        for (source, expected, actual) in conflicts {
            let error = run(source).unwrap_err();
            assert!(error.message.contains("Conflictus generis"));
            assert!(error.message.contains(expected));
            assert!(error.message.contains(actual));
        }
    }

    #[test]
    fn nihil_ist_als_expliziter_variablentyp_nicht_zulaessig() {
        let error = run("Vacuum nihil est nihil").unwrap_err();
        assert!(error.message.contains("non licet"));
    }

    #[test]
    fn typangabe_veraendert_den_variablennamen_nicht() {
        let source = r#"Aetas numerus est 40
Alter numerus est 41
Age numerus est 42"#;
        let program = parse(lex(source).unwrap()).unwrap();
        let names: Vec<&str> = program
            .iter()
            .map(|statement| match statement {
                Statement::Declaration { name, .. } => name.as_str(),
                _ => unreachable!(),
            })
            .collect();

        assert_eq!(names, ["Aetas", "Alter", "Age"]);
        assert_eq!(run(source).unwrap(), "");
    }

    #[test]
    fn explizite_typangabe_erfordert_est() {
        let missing_est = run("Aetas numerus 40").unwrap_err();
        assert!(missing_est.message.contains("est"));
    }

    #[test]
    fn definita_und_deklinierte_typformen_sind_ungueltig() {
        for obsolete_word in ["definita", "numero", "textu", "veritate", "nihilo"] {
            let source = format!("Datum {obsolete_word} est 1");
            let error = run(&source).unwrap_err();
            assert!(error.message.contains("Verbum reservatum ignotum"));
            assert!(error.message.contains(obsolete_word));
        }
    }

    #[test]
    fn datenbezeichner_muessen_mit_grossbuchstaben_beginnen() {
        let error = run("aetas est 40").unwrap_err();
        assert!(error.message.contains("littera maiuscula"));
    }

    #[test]
    fn schluesselwoerter_sind_kleingeschrieben_und_case_sensitive() {
        let error = run("Aetas Est 40").unwrap_err();
        assert!(error.message.contains("est"));
    }

    #[test]
    fn erneute_deklaration_ist_keine_neuzuweisung() {
        let error = run("Aetas est 40\nAetas est 41").unwrap_err();
        assert!(error.message.contains("assignatio nova"));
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
        assert!(error.message.contains("Textus"));
    }

    #[test]
    fn syntaxfehler_werden_auf_latein_gemeldet() {
        let error = run("Ready veritas falsum").unwrap_err();
        assert_eq!(
            error.to_string(),
            "Linea 1: Declaratio Ready verbum 'est' statim ante valorem exspectat"
        );
    }
}
