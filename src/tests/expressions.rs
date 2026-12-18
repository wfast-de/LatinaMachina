use crate::run;

#[test]
fn comparationes_requirunt_numeros() {
    let source = r#"Nomen sit "Marcus"
si Nomen > 1
    scribe "Numquam"
"#;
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
        ("2 inaequalis 1", true),
        ("2 inaequalis 2", false),
        ("2 != 1", true),
        ("2 != 2", false),
        ("2 aequalis 2", true),
        ("2 aequalis 1", false),
        ("2 == 2", true),
        ("2 == 1", false),
    ];

    for (comparison, expected) in cases {
        let source = format!(
            r#"si {comparison}
    scribe "verum"
alioquin
    scribe "falsum"
"#
        );
        let expected_output = if expected { "verum\n" } else { "falsum\n" };
        assert_eq!(run(&source).unwrap(), expected_output, "{comparison}");
    }
}

#[test]
fn omnes_operatores_arithmetici_operantur() {
    let source = r#"scribe 1 + 2
scribe 7 - 2
scribe 3 * 4
scribe 8 / 2
scribe 5 / 2
scribe 1e-3 + 0.001"#;

    assert_eq!(run(source).unwrap(), "3\n5\n12\n4\n2.5\n0.002\n");
}

#[test]
fn prioritas_parentheses_et_associativitas_arithmeticae_operantur() {
    let source = r#"scribe 1+2*3
scribe (1+2)*3
scribe 10-3-2
scribe 20/5/2"#;

    assert_eq!(run(source).unwrap(), "7\n9\n5\n2\n");
}

#[test]
fn signum_negativum_operatur() {
    let source = r#"Numerus sit -5
scribe Numerus
scribe --5
scribe -(2 + 3)"#;

    assert_eq!(run(source).unwrap(), "-5\n5\n-5\n");
}

#[test]
fn expressiones_arithmeticae_in_sit_et_fit_operantur() {
    let source = r#"Resultatum numerus sit 2 + 3 * 4
scribe Resultatum
Resultatum fit (Resultatum - 2) / 3
scribe Resultatum

Recte veritas sit Resultatum aequalis 4
scribe Recte"#;

    assert_eq!(run(source).unwrap(), "14\n4\nverum\n");
}

#[test]
fn expressiones_arithmeticae_in_condicionibus_et_intervallis_operantur() {
    let source = r#"Initium sit 1
Finis sit 5

si 2 + 3 * 4 aequalis 14
    scribe "prioritas"


repete ab Initium + 1 ad Finis - 1
    scribe Pars
"#;

    assert_eq!(run(source).unwrap(), "prioritas\n2\n3\n4\n");
}

#[test]
fn expressiones_arithmeticae_in_collectionibus_et_adde_operantur() {
    let source = r#"Numeri sint 1 + 1 (2 + 3) * 2
adde 20 / 2 + 1 ad Numeri

repete per Numeri
    scribe Pars
"#;

    assert_eq!(run(source).unwrap(), "2\n10\n11\n");
}

#[test]
fn errores_arithmetici_clare_nuntiantur() {
    let division = run("scribe 1 / 0").unwrap_err();
    assert!(division.message.contains("Divisio"));
    assert!(division.message.contains("zerum"));

    let wrong_type = run("scribe \"X\" + 1").unwrap_err();
    assert!(wrong_type.message.contains("Operatio arithmetica"));
    assert!(wrong_type.message.contains("textus"));
    assert!(wrong_type.message.contains("numerus"));

    let wrong_negation = run("scribe -\"X\"").unwrap_err();
    assert!(wrong_negation.message.contains("'-'"));
    assert!(wrong_negation.message.contains("textus"));

    let overflow = run("scribe 1e308 * 1e308").unwrap_err();
    assert!(overflow.message.contains("finitus"));
}

#[test]
fn parenthesis_claudens_requiritur() {
    let error = run("scribe (1 + 2").unwrap_err();
    assert!(error.message.contains("Parenthesis"));
    assert!(error.message.contains("')'"));
}

#[test]
fn omnes_operatores_logici_operantur() {
    let cases = [
        ("verum et verum", true),
        ("verum et falsum", false),
        ("falsum et verum", false),
        ("falsum et falsum", false),
        ("verum vel verum", true),
        ("verum vel falsum", true),
        ("falsum vel verum", true),
        ("falsum vel falsum", false),
        ("verum aut verum", false),
        ("verum aut falsum", true),
        ("falsum aut verum", true),
        ("falsum aut falsum", false),
        ("non verum", false),
        ("non falsum", true),
        ("non non verum", true),
    ];

    for (condition, expected) in cases {
        let source = format!(
            r#"si {condition}
    scribe "verum"
alioquin
    scribe "falsum"
"#
        );
        let expected_output = if expected { "verum\n" } else { "falsum\n" };
        assert_eq!(run(&source).unwrap(), expected_output, "{condition}");
    }
}

#[test]
fn operadores_logici_comparationes_componunt() {
    let source = r#"Aetas sit 20
Activus sit verum
Administrator sit falsum
Moderator sit verum
Gesperrt sit falsum

si Aetas >= 18 et Activus
    scribe "et"

si Administrator vel Moderator
    scribe "vel"

si Administrator aut Moderator
    scribe "aut"

si non Gesperrt
    scribe "non"
"#;

    assert_eq!(run(source).unwrap(), "et\nvel\naut\nnon\n");
}

#[test]
fn prioritas_operatorum_logicorum_definita_est() {
    let source = r#"si verum aut verum et falsum
    scribe "et ante aut"

si falsum aut verum vel verum aut verum
    scribe "aut ante vel"

si non falsum et verum
    scribe "non ante et"
"#;

    assert_eq!(
        run(source).unwrap(),
        "et ante aut\naut ante vel\nnon ante et\n"
    );
}

#[test]
fn et_et_vel_partem_dextram_breviter_circumeunt() {
    let source = r#"si falsum et Ignota
    scribe "Numquam"

si verum vel Ignota
    scribe "breviter"
"#;

    assert_eq!(run(source).unwrap(), "breviter\n");

    let error = run("si verum aut Ignota\n    scribe \"X\"").unwrap_err();
    assert!(error.message.contains("Ignota"));
    assert!(error.message.contains("non declarata"));
}

#[test]
fn operatores_logici_veritatem_requirunt() {
    for (condition, operator, actual_type) in [
        ("1 et verum", "et", "numerus"),
        ("falsum vel 1", "vel", "numerus"),
        ("verum aut 1", "aut", "numerus"),
        ("non 1", "non", "numerus"),
    ] {
        let source = format!("si {condition}\n    scribe \"X\"");
        let error = run(&source).unwrap_err();
        assert!(error.message.contains("Operatio logica"), "{condition}");
        assert!(error.message.contains(operator), "{condition}");
        assert!(error.message.contains(actual_type), "{condition}");
        assert!(error.message.contains("veritas"), "{condition}");
    }
}

#[test]
fn aequalis_et_inaequalitas_omnes_valores_eiusdem_generis_comparant() {
    let source = r#"Nomen sit "Marcus"
Activus sit verum
Vacuum sit nihil

si Nomen aequalis "Marcus"
    scribe "textus"

si Activus aequalis verum
    scribe "veritas"

si Vacuum aequalis nihil
    scribe "nihil"

si Nomen inaequalis "Julia"
    scribe "inaequalis"
"#;

    assert_eq!(run(source).unwrap(), "textus\nveritas\nnihil\ninaequalis\n");
}

#[test]
fn aequalis_genera_diversa_reicit() {
    let error = run(r#"si 1 aequalis "1"
    scribe "Numquam"
"#)
    .unwrap_err();
    assert!(error.message.contains("genera eadem"));
    assert!(error.message.contains("numerus"));
    assert!(error.message.contains("textus"));
}

#[test]
fn signa_aequalitatis_et_inaequalitatis_permittuntur() {
    let source = r#"si 1 == 1
    scribe "aequalis"

si 1 != 2
    scribe "inaequalis"
"#;

    assert_eq!(run(source).unwrap(), "aequalis\ninaequalis\n");
}

#[test]
fn syntax_conditionalis_invalida_reicitur() {
    let sin_extra = run("sin verum\n    scribe \"X\"").unwrap_err();
    assert!(sin_extra.message.contains("sin"));

    let alioquin_extra = run("alioquin\n    scribe \"X\"").unwrap_err();
    assert!(alioquin_extra.message.contains("alioquin"));

    let repeated_alioquin = run(r#"si falsum
    scribe "A"
alioquin
    scribe "B"
alioquin
    scribe "C"
"#)
    .unwrap_err();
    assert!(repeated_alioquin.message.contains("alioquin"));

    let sin_after_alioquin = run(r#"si falsum
    scribe "A"
alioquin
    scribe "B"
sin verum
    scribe "C"
"#)
    .unwrap_err();
    assert!(sin_after_alioquin.message.contains("sin"));

    let missing_indentation = run("si verum\nscribe \"X\"").unwrap_err();
    assert!(missing_indentation.message.contains("indent"));
}

#[test]
fn alias_est_nomen_functionis_non_alternativa_ad_alioquin() {
    let output = run(r#"si falsum
    scribe "A"
alias
    scribe "B"

alias
"#)
    .unwrap();
    assert_eq!(output, "B\n");
}
