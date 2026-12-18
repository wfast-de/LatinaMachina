use crate::{run, run_with_input};

#[test]
fn parametri_impliciti_ordine_primae_occurrence_inferuntur() {
    let source = r#"additio
    A + B

differentia
    B - A

dic additio cum 20 22
dic differentia cum 10 3
"#;

    assert_eq!(run(source).unwrap(), "42\n7\n");
}

#[test]
fn data_localia_et_exteriora_parametri_impliciti_non_sunt() {
    let source = r#"Basis sit 10

calcula
    Internum sit 2
    Basis + A + Internum

dic calcula cum 5
"#;

    assert_eq!(run(source).unwrap(), "17\n");
}

#[test]
fn functio_sine_parametris_quaque_invocatione_exsequitur() {
    let source = r#"responsum
    dic "computatur"
    42

dic responsum cum
dic responsum cum
"#;

    assert_eq!(run(source).unwrap(), "computatur\n42\ncomputatur\n42\n");
}

#[test]
fn accipit_parametros_et_genera_explicita_definit() {
    let source = r#"additio A numerus et B numerus accipit et numerum reddit
    A + B

dic additio cum 20 22
"#;
    assert_eq!(run(source).unwrap(), "42\n");

    let error = run(r#"additio A numerus et B numerus accipit
    A + B

dic additio cum "viginti" 22
"#)
    .unwrap_err();
    assert!(error.message.contains("Parameter A"));
    assert!(error.message.contains("numerus"));
    assert!(error.message.contains("textus"));
}

#[test]
fn collectio_parametrum_et_collectionem_reddit_declarant() {
    let source = r#"primum Elementa collectio accipit
    Elementa 0

identitas Elementa collectio accipit et collectionem reddit
    Elementa

Numeri sint 10 20 30
Valor sit primum Numeri
Copia sit identitas Numeri

dic Valor
dic Copia
"#;

    assert_eq!(run(source).unwrap(), "10\n(10, 20, 30)\n");

    let wrong_parameter = run(r#"primum Elementa collectio accipit
    Elementa 0

Valor sit primum 42
"#)
    .unwrap_err();
    assert!(wrong_parameter.message.contains("Parameter Elementa"));
    assert!(wrong_parameter.message.contains("collectio"));
    assert!(wrong_parameter.message.contains("numerus"));

    let wrong_return = run(r#"malum collectionem reddit
    42

Valor sit malum
"#)
    .unwrap_err();
    assert!(wrong_return.message.contains("collectio"));
    assert!(wrong_return.message.contains("numerus"));
}

#[test]
fn reddit_genus_restituti_optionaliter_probat() {
    let source = r#"salutatio textum reddit
    "Salve"

dic salutatio cum
"#;
    assert_eq!(run(source).unwrap(), "Salve\n");

    let error = run(r#"salutatio numerum reddit
    "Salve"

dic salutatio cum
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

dic absolutum cum -4
dic absolutum cum 5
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

dic primum cum
"#;

    assert_eq!(run(source).unwrap(), "3\n");
}

#[test]
fn argumenta_complexa_parenthesibus_ordinariis_groupantur() {
    let source = r#"additio
    A + B

dic additio cum (1 + 2) (3 * 4)
"#;

    assert_eq!(run(source).unwrap(), "15\n");
}

#[test]
fn invocationes_aritatem_et_nomen_functionis_probant() {
    let arity = run(r#"additio
    A + B

dic additio cum 1
"#)
    .unwrap_err();
    assert!(arity.message.contains("2 parametros"));
    assert!(arity.message.contains("1 accepit"));

    let missing = run("dic ignota 1").unwrap_err();
    assert!(missing.message.contains("Functio ignota"));
    assert!(missing.message.contains("non definita"));
}

#[test]
fn effectus_functionis_dato_assignari_et_in_expressione_adhiberi_potest() {
    let source = r#"additio
    A + B

Effectus sit additio cum 20 22
dic Effectus + additio cum 3 4
"#;

    assert_eq!(run(source).unwrap(), "49\n");
}

#[test]
fn functiones_se_ipsas_recursive_invocare_possunt() {
    let source = r#"factorialis N numerus accipit et numerum reddit
    si N <= 1
        redde 1

    N * factorialis (N - 1)

dic factorialis cum 5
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

dic additio cum 1
"#)
    .unwrap_err();
    assert!(error.message.contains("B"));
    assert!(error.message.contains("non declarata"));
}

#[test]
fn plus_non_est_operator_sed_nomen_functionis_licet() {
    let source = r#"plus
    A + B

dic plus cum 20 22
"#;

    assert_eq!(run(source).unwrap(), "42\n");
}

#[test]
fn functio_est_valor_qui_assignari_et_invocari_potest() {
    let source = r#"incrementum X numerus accipit et numerum reddit
    X + 1

Operatio functio sit Incrementum
dic Operatio cum 41
"#;

    assert_eq!(run(source).unwrap(), "42\n");
}

#[test]
fn functiones_in_collectionibus_servari_possunt() {
    let source = r#"incrementum X numerus accipit
    X + 1

duplicatio X numerus accipit
    X * 2

Operationes sint Incrementum Duplicatio
repete per Operationes
    dic Pars cum 5
"#;

    assert_eq!(run(source).unwrap(), "6\n10\n");
}

#[test]
fn functio_alteri_functioni_ut_parameter_traditur() {
    let source = r#"incrementum X numerus accipit
    X + 1

applica Operatio functio et X numerus accipit et numerum reddit
    Operatio X

dic applica cum Incrementum 41
"#;

    assert_eq!(run(source).unwrap(), "42\n");
}

#[test]
fn functio_ex_functione_reddi_potest() {
    let source = r#"incrementum X numerus accipit
    X + 1

elige functionem reddit
    redde Incrementum

Operatio functio sit elige cum
dic Operatio cum 41
"#;

    assert_eq!(run(source).unwrap(), "42\n");
}

#[test]
fn cum_invocationem_nested_ab_argumentis_exterioribus_separat() {
    let source = r#"additio A numerus et B numerus accipit
    A + B

combina A numerus et B numerus accipit
    A + B

dic combina cum additio cum 1 2 5
"#;

    assert_eq!(run(source).unwrap(), "8\n");
}

#[test]
fn cum_omissum_omnia_argumenta_functioni_exteriori_tradit() {
    let error = run(r#"additio A numerus et B numerus accipit
    A + B

dic additio 20 22
"#)
    .unwrap_err();

    assert!(error.message.contains("dic unum argumentum"));
    assert!(error.message.contains("3 accepit"));
}

#[test]
fn nomen_minusculum_invocat_et_maiusculum_functionem_refert() {
    let source = r#"responsum numerum reddit
    42

Valor sit responsum
Referentia functio sit Responsum
dic Valor
dic Referentia cum
"#;

    assert_eq!(run(source).unwrap(), "42\n42\n");
}

#[test]
fn dic_est_functio_quae_servari_tradi_et_invocari_potest() {
    let source = r#"applica Operatio functio et Valor textus accipit
    Operatio Valor

Operationes sint Dic
repete per Operationes
    Pars "ex collectione"

applica Dic "ut parameter"
"#;

    assert_eq!(run(source).unwrap(), "ex collectione\nut parameter\n");
}

#[test]
fn numera_est_functio_quae_collectionis_copiam_reddit() {
    let source = r#"Nomina sint "Marcus" "Julia" "Anna"
Vacua sint

Copia numerus sit numera Nomina
Nulla numerus sit numera Vacua
Calculator functio sit Numera
Altera sit Calculator Nomina

dic Copia
dic Nulla
dic Altera
"#;

    assert_eq!(run(source).unwrap(), "3\n0\n3\n");

    let error = run("Copia sit numera 42").unwrap_err();
    assert!(error.message.contains("numera"));
    assert!(error.message.contains("collectio"));
    assert!(error.message.contains("numerus"));
}

#[test]
fn nomen_maiusculum_functionis_datum_ordinarium_esse_non_potest() {
    let post_function = run(r#"additio
    A + B

Additio sit 42
"#)
    .unwrap_err();
    assert!(post_function.message.contains("Additio"));
    assert!(post_function.message.contains("functionis additio"));

    let ante_function = run(r#"Additio sit 42

additio
    A + B
"#)
    .unwrap_err();
    assert!(ante_function.message.contains("Additio"));
    assert!(ante_function.message.contains("additio"));
}

#[test]
fn accipe_lineam_recipit_et_in_fine_nihil_reddit() {
    let source = r#"Nomen textus sit accipe
Vacuum textus sit accipe
Finis textus sit accipe

dic Nomen
dic Vacuum
dic Finis
"#;

    assert_eq!(
        run_with_input(source, "Marcus\r\n\n").unwrap(),
        "Marcus\n\nnihil\n"
    );
}

#[test]
fn accipe_est_functio_referenda_et_nested_invocanda() {
    let source = r#"Lector functio sit Accipe
dic Lector cum
"#;

    assert_eq!(run_with_input(source, "Julia\n").unwrap(), "Julia\n");

    let error = run_with_input("accipe \"nimis\"", "").unwrap_err();
    assert!(error.message.contains("0 parametros"));
    assert!(error.message.contains("1 accepit"));
}
