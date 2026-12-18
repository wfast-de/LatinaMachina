use crate::run;

#[test]
fn comparationes_requirunt_numeros() {
    let source = r#"Nomen sit "Marcus"
si Nomen > 1
    dic "Numquam"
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
    dic "verum"
alioquin
    dic "falsum"
"#
        );
        let expected_output = if expected { "verum\n" } else { "falsum\n" };
        assert_eq!(run(&source).unwrap(), expected_output, "{comparison}");
    }
}

#[test]
fn omnes_operatores_arithmetici_operantur() {
    let source = r#"dic 1 + 2
dic 7 - 2
dic 3 * 4
dic 8 / 2
dic 5 / 2
dic 1e-3 + 0.001"#;

    assert_eq!(run(source).unwrap(), "3\n5\n12\n4\n2.5\n0.002\n");
}

#[test]
fn prioritas_parentheses_et_associativitas_arithmeticae_operantur() {
    let source = r#"dic 1+2*3
dic (1+2)*3
dic 10-3-2
dic 20/5/2"#;

    assert_eq!(run(source).unwrap(), "7\n9\n5\n2\n");
}

#[test]
fn signum_negativum_operatur() {
    let source = r#"Numerus sit -5
dic Numerus
dic --5
dic -(2 + 3)"#;

    assert_eq!(run(source).unwrap(), "-5\n5\n-5\n");
}

#[test]
fn expressiones_arithmeticae_in_sit_et_fit_operantur() {
    let source = r#"Resultatum numerus sit 2 + 3 * 4
dic Resultatum
Resultatum fit (Resultatum - 2) / 3
dic Resultatum

Recte veritas sit Resultatum aequalis 4
dic Recte"#;

    assert_eq!(run(source).unwrap(), "14\n4\nverum\n");
}

#[test]
fn expressiones_arithmeticae_in_condicionibus_et_intervallis_operantur() {
    let source = r#"Initium sit 1
Finis sit 5

si 2 + 3 * 4 aequalis 14
    dic "prioritas"


repete ab Initium + 1 ad Finis - 1
    dic Pars
"#;

    assert_eq!(run(source).unwrap(), "prioritas\n2\n3\n4\n");
}

#[test]
fn expressiones_arithmeticae_in_collectionibus_et_adde_operantur() {
    let source = r#"Numeri sint 1 + 1 (2 + 3) * 2
adde 20 / 2 + 1 ad Numeri

repete per Numeri
    dic Pars
"#;

    assert_eq!(run(source).unwrap(), "2\n10\n11\n");
}

#[test]
fn errores_arithmetici_clare_nuntiantur() {
    let division = run("dic 1 / 0").unwrap_err();
    assert!(division.message.contains("Divisio"));
    assert!(division.message.contains("zerum"));

    let wrong_type = run("dic \"X\" + 1").unwrap_err();
    assert!(wrong_type.message.contains("Operatio arithmetica"));
    assert!(wrong_type.message.contains("textus"));
    assert!(wrong_type.message.contains("numerus"));

    let wrong_negation = run("dic -\"X\"").unwrap_err();
    assert!(wrong_negation.message.contains("'-'"));
    assert!(wrong_negation.message.contains("textus"));

    let overflow = run("dic 1e308 * 1e308").unwrap_err();
    assert!(overflow.message.contains("finitus"));
}

#[test]
fn parenthesis_claudens_requiritur() {
    let error = run("dic (1 + 2").unwrap_err();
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
    dic "verum"
alioquin
    dic "falsum"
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
    dic "et"

si Administrator vel Moderator
    dic "vel"

si Administrator aut Moderator
    dic "aut"

si non Gesperrt
    dic "non"
"#;

    assert_eq!(run(source).unwrap(), "et\nvel\naut\nnon\n");
}

#[test]
fn prioritas_operatorum_logicorum_definita_est() {
    let source = r#"si verum aut verum et falsum
    dic "et ante aut"

si falsum aut verum vel verum aut verum
    dic "aut ante vel"

si non falsum et verum
    dic "non ante et"
"#;

    assert_eq!(
        run(source).unwrap(),
        "et ante aut\naut ante vel\nnon ante et\n"
    );
}

#[test]
fn et_et_vel_partem_dextram_breviter_circumeunt() {
    let source = r#"si falsum et Ignota
    dic "Numquam"

si verum vel Ignota
    dic "breviter"
"#;

    assert_eq!(run(source).unwrap(), "breviter\n");

    let error = run("si verum aut Ignota\n    dic \"X\"").unwrap_err();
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
        let source = format!("si {condition}\n    dic \"X\"");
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
    dic "textus"

si Activus aequalis verum
    dic "veritas"

si Vacuum aequalis nihil
    dic "nihil"

si Nomen inaequalis "Julia"
    dic "inaequalis"
"#;

    assert_eq!(run(source).unwrap(), "textus\nveritas\nnihil\ninaequalis\n");
}

#[test]
fn aequalis_genera_diversa_reicit() {
    let error = run(r#"si 1 aequalis "1"
    dic "Numquam"
"#)
    .unwrap_err();
    assert!(error.message.contains("genera eadem"));
    assert!(error.message.contains("numerus"));
    assert!(error.message.contains("textus"));
}

#[test]
fn collectiones_ordine_et_valore_recursive_comparantur() {
    let source = r#"InternaPrima sint 20 30
InternaSecunda sint 20 30
InternaAlia sint 30 20

Prima sint 10 "Marcus" InternaPrima Dic
Secunda sint 10 "Marcus" InternaSecunda Dic
Alia sint 10 "Marcus" InternaAlia Dic
TypusAlius sint 10 20
TypusTextus sint 10 "20"
Copia sit Prima

si Prima aequalis Secunda
    dic "aequales"
si Prima aequalis Copia
    dic "copia aequalis"
si Prima inaequalis Alia
    dic "ordo differt"
si TypusAlius inaequalis TypusTextus
    dic "genus interius differt"
"#;

    assert_eq!(
        run(source).unwrap(),
        "aequales\ncopia aequalis\nordo differt\ngenus interius differt\n"
    );
}

#[test]
fn signa_aequalitatis_et_inaequalitatis_permittuntur() {
    let source = r#"si 1 == 1
    dic "aequalis"

si 1 != 2
    dic "inaequalis"
"#;

    assert_eq!(run(source).unwrap(), "aequalis\ninaequalis\n");
}

#[test]
fn syntax_conditionalis_invalida_reicitur() {
    let sin_extra = run("sin verum\n    dic \"X\"").unwrap_err();
    assert!(sin_extra.message.contains("sin"));

    let alioquin_extra = run("alioquin\n    dic \"X\"").unwrap_err();
    assert!(alioquin_extra.message.contains("alioquin"));

    let repeated_alioquin = run(r#"si falsum
    dic "A"
alioquin
    dic "B"
alioquin
    dic "C"
"#)
    .unwrap_err();
    assert!(repeated_alioquin.message.contains("alioquin"));

    let sin_after_alioquin = run(r#"si falsum
    dic "A"
alioquin
    dic "B"
sin verum
    dic "C"
"#)
    .unwrap_err();
    assert!(sin_after_alioquin.message.contains("sin"));

    let missing_indentation = run("si verum\ndic \"X\"").unwrap_err();
    assert!(missing_indentation.message.contains("indent"));
}

#[test]
fn alias_est_nomen_functionis_non_alternativa_ad_alioquin() {
    let output = run(r#"si falsum
    dic "A"
alias
    dic "B"

alias
"#)
    .unwrap();
    assert_eq!(output, "B\n");
}
