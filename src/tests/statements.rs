use crate::run;

#[test]
fn dic_gibt_text_aus() {
    assert_eq!(run("dic \"Salve\"").unwrap(), "Salve\n");
}

#[test]
fn dic_gibt_deklarierte_datenreferenzen_aus() {
    let source = r#"Alter sit 40
Name sit "Markus"
Aktiv sit verum
Inaktiv sit falsum
OhneWert sit nihil

dic Alter
dic Name
dic Aktiv
dic Inaktiv
dic OhneWert"#;

    assert_eq!(run(source).unwrap(), "40\nMarkus\nverum\nfalsum\nnihil\n");
}

#[test]
fn dic_gibt_collectiones_cum_parenthesibus_recursive_aus() {
    let source = r#"incrementum X accipit
    X + 1

Interna sint 20 30
Mixta sint 10 "Marcus" verum nihil Interna Incrementum
Vacua sint

dic Mixta
dic Vacua
"#;

    assert_eq!(
        run(source).unwrap(),
        "(10, \"Marcus\", verum, nihil, (20, 30), Incrementum)\n()\n"
    );
}

#[test]
fn dic_meldet_nicht_deklarierte_datenreferenzen() {
    let error = run("dic Unbekannt").unwrap_err();
    assert!(error.message.contains("Unbekannt"));
    assert!(error.message.contains("non declarata"));
}

#[test]
fn sit_declarat_datum_cum_genere_inferendo_aut_explicito() {
    let source = r#"Aetas sit 40
Nomen textus sit "Marcus"
Activus veritas sit verum

dic Aetas
dic Nomen
dic Activus"#;

    assert_eq!(run(source).unwrap(), "40\nMarcus\nverum\n");
}

#[test]
fn est_et_sunt_ut_verba_obsoleta_reiciuntur() {
    for (source, obsolete) in [("Aetas est 40", "est"), ("Numeri sunt 1 2", "sunt")] {
        let error = run(source).unwrap_err();
        assert!(error.message.contains("Verbum reservatum ignotum"));
        assert!(error.message.contains(obsolete));
    }
}

#[test]
fn fit_valorem_exsistentem_mutat() {
    let source = r#"Aetas sit 40
Nomen sit "Marcus"
AlterNomen sit "Julia"

Aetas fit 41
Nomen fit AlterNomen

dic Aetas
dic Nomen"#;

    assert_eq!(run(source).unwrap(), "41\nJulia\n");
}

#[test]
fn fit_datum_declaratum_requirit_et_datum_dynamicum_genus_mutare_potest() {
    let unknown = run("Ignota fit 1").unwrap_err();
    assert!(unknown.message.contains("Ignota"));
    assert!(unknown.message.contains("non declarata"));

    let source = r#"Datum sit 40
Datum fit "quadraginta"
dic Datum
Datum fit verum
dic Datum
Datum fit nihil
dic Datum"#;
    assert_eq!(run(source).unwrap(), "quadraginta\nverum\nnihil\n");
}

#[test]
fn fit_genus_explicite_declaratum_servat() {
    let conflict = run("Aetas numerus sit 40\nAetas fit \"quadraginta\"").unwrap_err();
    assert!(conflict.message.contains("Conflictus generis"));
    assert!(conflict.message.contains("numerus"));
    assert!(conflict.message.contains("textus"));
}

#[test]
fn fit_in_ambitu_valorem_proximum_mutat() {
    let source = r#"Nomen sit "exterius"

repete 1
    Nomen sit "interius"
    Nomen fit "mutatum"
    dic Nomen


dic Nomen"#;

    assert_eq!(run(source).unwrap(), "mutatum\nexterius\n");
}

#[test]
fn sint_collectionem_declarat_et_fiunt_totam_mutat() {
    let source = r#"Numeri sint 1 2 3
Numeri fiunt 10 20

repete per Numeri
    dic Pars


Numeri fiunt
repete per Numeri
    dic "Numquam"
"#;

    assert_eq!(run(source).unwrap(), "10\n20\n");
}

#[test]
fn fit_et_fiunt_numerum_grammaticalem_servant() {
    let singular_for_collection = run("Numeri sint 1 2\nNumeri fit Numeri").unwrap_err();
    assert!(singular_for_collection.message.contains("fit"));
    assert!(singular_for_collection.message.contains("fiunt"));
    assert!(singular_for_collection.message.contains("singulare"));

    let plural_for_singular = run("Aetas sit 40\nAetas fiunt 41 42").unwrap_err();
    assert!(plural_for_singular.message.contains("fiunt"));
    assert!(plural_for_singular.message.contains("fit"));
    assert!(plural_for_singular.message.contains("collectionem"));
}

#[test]
fn repete_wiederholt_einen_block() {
    let source = "repete 3\n    dic \"Salve\"";
    assert_eq!(run(source).unwrap(), "Salve\nSalve\nSalve\n");
}

#[test]
fn si_fuehrt_einen_zutreffenden_zweig_aus() {
    let source = r#"Aetas sit 20

si Aetas > 18
    dic "Adultus"
"#;

    assert_eq!(run(source).unwrap(), "Adultus\n");
}

#[test]
fn sin_und_alioquin_werden_von_oben_nach_unten_geprueft() {
    let program = |age| {
        format!(
            r#"Aetas sit {age}

si Aetas >= 18
    dic "Adultus"
sin Aetas >= 16
    dic "Adulescens"
sin Aetas >= 13
    dic "Iuvenis"
alioquin
    dic "Infans"
"#
        )
    };

    assert_eq!(run(&program(20)).unwrap(), "Adultus\n");
    assert_eq!(run(&program(16)).unwrap(), "Adulescens\n");
    assert_eq!(run(&program(14)).unwrap(), "Iuvenis\n");
    assert_eq!(run(&program(10)).unwrap(), "Infans\n");
}

#[test]
fn conditiones_possunt_esse_nested() {
    let source = r#"Aetas sit 25
Activus sit verum

si Aetas >= 18
    si Activus
        dic "Activus"
    alioquin
        dic "Inactivus"

alioquin
    dic "Minor"
"#;

    assert_eq!(run(source).unwrap(), "Activus\n");
}

#[test]
fn si_post_sit_valorem_rami_electi_reddit() {
    let source = r#"Aetas sit 20
Status sit si Aetas >= 18
    "adultus"
alioquin
    "minor"

dic Status"#;

    assert_eq!(run(source).unwrap(), "adultus\n");
}

#[test]
fn si_in_omni_parte_expressionis_assignatae_adhiberi_potest() {
    let source = r#"A sit 1 + si verum
    2
alioquin
    3

dic A"#;

    assert_eq!(run(source).unwrap(), "3\n");
}

#[test]
fn si_valorem_totum_in_una_linea_reddere_potest() {
    let source = r#"Primus sit si verum 2 alioquin 3
Secundus sit si falsum 2 alioquin 3
Tertius sit si falsum 1 sin verum 2 alioquin 3
Quartus sit si falsum 5

dic Primus
dic Secundus
dic Tertius
dic Quartus"#;

    assert_eq!(run(source).unwrap(), "2\n3\n2\nnihil\n");
}

#[test]
fn finis_non_est_verbum_reservatum() {
    let error = run("finis").unwrap_err();
    assert!(error.message.contains("Functio finis"));
    assert!(error.message.contains("non definita"));
}

#[test]
fn indentatio_pythonica_spatia_consistentia_requirit() {
    let tabs = run("repete 1\n\tdic \"X\"").unwrap_err();
    assert!(tabs.message.contains("Tabulatio"));

    let inconsistent = run("repete 1\n    dic \"X\"\n  dic \"Y\"").unwrap_err();
    assert!(inconsistent.message.contains("Indentatio"));

    let two_spaces = run("repete 1\n  dic \"X\"").unwrap();
    assert_eq!(two_spaces, "X\n");
}

#[test]
fn si_valorem_cum_sin_eligit() {
    let source = r#"Puncta sit 75
Status sit si Puncta >= 90
    "optime"
sin Puncta >= 60
    "probatus"
alioquin
    "reprobatus"

dic Status"#;

    assert_eq!(run(source).unwrap(), "probatus\n");
}

#[test]
fn si_post_sit_sine_alioquin_nihil_reddit() {
    let source = r#"Aetas sit 10
Status sit si Aetas >= 18
    "adultus"

dic Status"#;

    assert_eq!(run(source).unwrap(), "nihil\n");
}

#[test]
fn si_post_fit_valorem_novum_reddit() {
    let source = r#"Activus sit falsum
Status sit "ignotus"
Status fit si Activus
    "activus"
alioquin
    "inactivus"

dic Status"#;

    assert_eq!(run(source).unwrap(), "inactivus\n");
}

#[test]
fn si_dynamicum_genera_diversa_reddere_potest() {
    let source = r#"Datum sit si verum
    "textus"
alioquin
    40

dic Datum

Datum fit si falsum
    "alius"
alioquin
    40

dic Datum"#;

    assert_eq!(run(source).unwrap(), "textus\n40\n");
}

#[test]
fn si_genus_explicite_declaratum_omnes_ramos_probat() {
    let source = r#"Aetas sit 20
Status textus sit si Aetas >= 18
    "adultus"
alioquin
    40
"#;

    let error = run(source).unwrap_err();
    assert!(error.message.contains("Conflictus generis"));
    assert!(error.message.contains("textus"));
    assert!(error.message.contains("numerus"));
}

#[test]
fn si_genus_explicite_declaratum_nihil_accipit() {
    let source = r#"Aetas sit 10
Status textus sit si Aetas >= 18
    "adultus"

dic Status
Status fit "minor"
dic Status"#;

    assert_eq!(run(source).unwrap(), "nihil\nminor\n");
}

#[test]
fn si_extra_sit_aut_fit_expressio_non_est() {
    let dic_error = run(r#"dic si verum
    "X"
"#)
    .unwrap_err();
    assert!(dic_error.message.contains("Expressio"));

    let statement_error = run(r#"si verum
    "X"
"#)
    .unwrap_err();
    assert!(statement_error.message.contains("Praeceptum"));
}

#[test]
fn conditio_debet_esse_veritas() {
    let source = r#"Aetas sit 20
si Aetas
    dic "Numquam"
"#;
    let error = run(source).unwrap_err();
    assert!(error.message.contains("veritas"));
    assert!(error.message.contains("numerus"));
}
