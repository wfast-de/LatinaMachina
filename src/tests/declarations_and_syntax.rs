use crate::{
    DataType, Expression, GrammaticalNumber, Initializer, Statement, Value, lexer::lex,
    parser::parse, run,
};

#[test]
fn deklarationen_leiten_alle_datentypen_automatisch_ab() {
    let source = r#"Aetas sit 40
Temperatura sit 36.5
Nomen sit "Marcus"
Activus sit verum
Absens sit falsum
Vacuum sit nihil"#;

    let program = parse(lex(source).unwrap()).unwrap();
    assert_eq!(
        program,
        vec![
            Statement::Declaration {
                name: "Aetas".into(),
                initializer: Initializer::Expression(Expression::Literal(Value::Numerus(40.0))),
                expected_type: None,
                number: GrammaticalNumber::Singular,
                line: 1,
            },
            Statement::Declaration {
                name: "Temperatura".into(),
                initializer: Initializer::Expression(Expression::Literal(Value::Numerus(36.5))),
                expected_type: None,
                number: GrammaticalNumber::Singular,
                line: 2,
            },
            Statement::Declaration {
                name: "Nomen".into(),
                initializer: Initializer::Expression(Expression::Literal(Value::Textus(
                    "Marcus".into()
                ))),
                expected_type: None,
                number: GrammaticalNumber::Singular,
                line: 3,
            },
            Statement::Declaration {
                name: "Activus".into(),
                initializer: Initializer::Expression(Expression::Literal(Value::Veritas(true))),
                expected_type: None,
                number: GrammaticalNumber::Singular,
                line: 4,
            },
            Statement::Declaration {
                name: "Absens".into(),
                initializer: Initializer::Expression(Expression::Literal(Value::Veritas(false))),
                expected_type: None,
                number: GrammaticalNumber::Singular,
                line: 5,
            },
            Statement::Declaration {
                name: "Vacuum".into(),
                initializer: Initializer::Expression(Expression::Literal(Value::Nihil)),
                expected_type: None,
                number: GrammaticalNumber::Singular,
                line: 6,
            },
        ]
    );

    let inferred_types: Vec<DataType> = program
        .iter()
        .map(|statement| match statement {
            Statement::Declaration {
                initializer: Initializer::Expression(Expression::Literal(value)),
                ..
            } => value.data_type(),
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
fn explizite_typangaben_in_ast_servantur() {
    let declarations = [
        ("Aetas numerus sit 40", DataType::Numerus),
        ("Nomen textus sit \"Marcus\"", DataType::Textus),
        ("Activus veritas sit verum", DataType::Veritas),
    ];

    for (source, expected) in declarations {
        let ast = parse(lex(source).unwrap()).unwrap();
        let Statement::Declaration { expected_type, .. } = &ast[0] else {
            unreachable!();
        };
        assert_eq!(*expected_type, Some(expected));
    }
}

#[test]
fn explizite_typangaben_pruefen_den_zugewiesenen_wert() {
    let conflicts = [
        ("Aetas numerus sit \"quadraginta\"", "numerus", "textus"),
        ("Nomen textus sit 40", "textus", "numerus"),
    ];

    for (source, expected, actual) in conflicts {
        let error = run(source).unwrap_err();
        assert!(error.message.contains("Conflictus generis"));
        assert!(error.message.contains(expected));
        assert!(error.message.contains(actual));
    }
}

#[test]
fn nihil_cum_genere_explicito_licet_et_genus_servatur() {
    let source = r#"Nomen textus sit nihil
scribe Nomen
Nomen fit "Marcus"
scribe Nomen
Nomen fit nihil
scribe Nomen"#;

    assert_eq!(run(source).unwrap(), "nihil\nMarcus\nnihil\n");
}

#[test]
fn nihil_ist_als_expliziter_variablentyp_nicht_zulaessig() {
    let error = run("Vacuum nihil sit nihil").unwrap_err();
    assert!(error.message.contains("non licet"));
}

#[test]
fn typangabe_veraendert_den_variablennamen_nicht() {
    let source = r#"Aetas numerus sit 40
Alter numerus sit 41
Age numerus sit 42"#;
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
fn explizite_typangabe_erfordert_sit() {
    let missing_sit = run("Aetas numerus 40").unwrap_err();
    assert!(missing_sit.message.contains("sit"));
}

#[test]
fn definita_und_deklinierte_typformen_sind_ungueltig() {
    for obsolete_word in ["definita", "numero", "textu", "veritate", "nihilo"] {
        let source = format!("Datum {obsolete_word} sit 1");
        let error = run(&source).unwrap_err();
        assert!(error.message.contains("Verbum reservatum ignotum"));
        assert!(error.message.contains(obsolete_word));
    }
}

#[test]
fn datenbezeichner_muessen_mit_grossbuchstaben_beginnen() {
    let error = run("aetas sit 40").unwrap_err();
    assert!(error.message.contains("littera maiuscula"));
}

#[test]
fn schluesselwoerter_sind_kleingeschrieben_und_case_sensitive() {
    let error = run("Aetas Est 40").unwrap_err();
    assert!(error.message.contains("sit"));
}

#[test]
fn erneute_deklaration_ist_keine_neuzuweisung() {
    let error = run("Aetas sit 40\nAetas sit 41").unwrap_err();
    assert!(error.message.contains("fit"));
}

#[test]
fn integer_und_littera_sind_keine_datentypen() {
    for source in ["Aetas sit integer", "Littera sit littera"] {
        assert!(run(source).is_err());
    }
}

#[test]
fn block_ohne_indentation_wird_gemeldet() {
    let error = run("repete 2\nscribe \"Salve\"").unwrap_err();
    assert!(error.message.contains("indent"));
}

#[test]
fn ungueltiger_string_wird_gemeldet() {
    let error = run("scribe \"Salve").unwrap_err();
    assert!(error.message.contains("Textus"));
    assert_eq!((error.line, error.column), (1, 8));
}

#[test]
fn syntaxfehler_werden_auf_latein_gemeldet() {
    let error = run("Ready veritas falsum").unwrap_err();
    assert_eq!(
        error.to_string(),
        "Linea 1, columna 15: Declaratio Ready verbum 'sit' statim ante valorem exspectat"
    );
}

#[test]
fn commentaria_post_signum_canceli_ad_lineae_finem_ignorantur() {
    let source = r##"Aetas sit 40 # commentarium post declarationem
# tota haec linea ignoratur
scribe Aetas
scribe "# non est commentarium in textu""##;

    assert_eq!(
        run(source).unwrap(),
        "40\n# non est commentarium in textu\n"
    );
}

#[test]
fn signum_canceli_solum_commentarium_indentatum_aperit() {
    let source = r#"scribe "ante"
#
    Haec verba syntaxim LatinaMachinae sequi non debent.

    # Etiam commentaria et tabulatio interiora licent.
        Quidquid altius indentatum est ignoratur.
scribe "post""#;

    assert_eq!(run(source).unwrap(), "ante\npost\n");
}

#[test]
fn commentarium_multilineum_in_bloquo_exteriorem_indentationem_servat() {
    let source = r#"si verum
    #
        Hoc commentarium intra condicionem est.
    scribe "recte"

scribe "finis""#;

    assert_eq!(run(source).unwrap(), "recte\nfinis\n");
}
