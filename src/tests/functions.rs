use crate::run;

#[test]
fn parametri_impliciti_ordine_primae_occurrence_inferuntur() {
    let source = r#"additio
    A + B

differentia
    B - A

scribe additio 20 22
scribe differentia 10 3
"#;

    assert_eq!(run(source).unwrap(), "42\n7\n");
}

#[test]
fn data_localia_et_exteriora_parametri_impliciti_non_sunt() {
    let source = r#"Basis sit 10

calcula
    Internum sit 2
    Basis + A + Internum

scribe calcula 5
"#;

    assert_eq!(run(source).unwrap(), "17\n");
}

#[test]
fn functio_sine_parametris_quaque_invocatione_exsequitur() {
    let source = r#"responsum
    scribe "computatur"
    42

scribe responsum
scribe responsum
"#;

    assert_eq!(run(source).unwrap(), "computatur\n42\ncomputatur\n42\n");
}

#[test]
fn accipit_parametros_et_genera_explicita_definit() {
    let source = r#"additio A numerus et B numerus accipit et numerum reddit
    A + B

scribe additio 20 22
"#;
    assert_eq!(run(source).unwrap(), "42\n");

    let error = run(r#"additio A numerus et B numerus accipit
    A + B

scribe additio "viginti" 22
"#)
    .unwrap_err();
    assert!(error.message.contains("Parameter A"));
    assert!(error.message.contains("numerus"));
    assert!(error.message.contains("textus"));
}

#[test]
fn reddit_genus_restituti_optionaliter_probat() {
    let source = r#"salutatio textum reddit
    "Salve"

scribe salutatio
"#;
    assert_eq!(run(source).unwrap(), "Salve\n");

    let error = run(r#"salutatio numerum reddit
    "Salve"

scribe salutatio
"#)
    .unwrap_err();
    assert!(error.message.contains("numerus"));
    assert!(error.message.contains("textus"));
}

#[test]
fn redde_functionem_ante_expressionem_finalem_relinquit() {
    let source = r#"absolutum numerum reddit
    si A < 0
        redde -A

    A

scribe absolutum -4
scribe absolutum 5
"#;

    assert_eq!(run(source).unwrap(), "4\n5\n");
}

#[test]
fn redde_ex_ansis_nested_functionem_relinquit() {
    let source = r#"primum
    repete ab 1 ad 5
        si Pars > 2
            redde Pars

    nihil

scribe primum
"#;

    assert_eq!(run(source).unwrap(), "3\n");
}

#[test]
fn argumenta_complexa_parenthesibus_ordinariis_groupantur() {
    let source = r#"additio
    A + B

scribe additio (1 + 2) (3 * 4)
"#;

    assert_eq!(run(source).unwrap(), "15\n");
}

#[test]
fn invocationes_aritatem_et_nomen_functionis_probant() {
    let arity = run(r#"additio
    A + B

scribe additio 1
"#)
    .unwrap_err();
    assert!(arity.message.contains("2 parametros"));
    assert!(arity.message.contains("1 accepit"));

    let missing = run("scribe ignota 1").unwrap_err();
    assert!(missing.message.contains("Functio ignota"));
    assert!(missing.message.contains("non definita"));
}

#[test]
fn effectus_functionis_dato_assignari_et_in_expressione_adhiberi_potest() {
    let source = r#"additio
    A + B

Effectus sit additio 20 22
scribe Effectus + additio 3 4
"#;

    assert_eq!(run(source).unwrap(), "49\n");
}

#[test]
fn functiones_se_ipsas_recursive_invocare_possunt() {
    let source = r#"factorialis N numerus accipit et numerum reddit
    si N <= 1
        redde 1

    N * factorialis (N - 1)

scribe factorialis 5
"#;

    assert_eq!(run(source).unwrap(), "120\n");
}

#[test]
fn redde_extra_functionem_reicitur() {
    let error = run("redde 1").unwrap_err();
    assert!(error.message.contains("extra functionem"));
}

#[test]
fn signatura_explicita_parametros_implicitos_additos_non_admittit() {
    let error = run(r#"additio A numerus accipit
    A + B

scribe additio 1
"#)
    .unwrap_err();
    assert!(error.message.contains("B"));
    assert!(error.message.contains("non declarata"));
}

#[test]
fn plus_non_est_operator_sed_nomen_functionis_licet() {
    let source = r#"plus
    A + B

scribe plus 20 22
"#;

    assert_eq!(run(source).unwrap(), "42\n");
}
