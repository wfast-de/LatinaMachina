use crate::run;

#[test]
fn repete_per_intervallum_utrosque_terminos_includit() {
    let source = r#"repete ab 0 ad 10
    dic Pars
"#;
    assert_eq!(run(source).unwrap(), "0\n1\n2\n3\n4\n5\n6\n7\n8\n9\n10\n");
}

#[test]
fn repete_per_intervallum_terminos_dynamicos_semel_aestimat() {
    let source = r#"Initium sit 2
Terminus sit 5

repete ab Initium ad Terminus
    Terminus sit 100
    dic Pars
"#;
    assert_eq!(run(source).unwrap(), "2\n3\n4\n5\n");
}

#[test]
fn repete_per_intervallum_vacuum_est_si_initium_maius_est() {
    let source = r#"repete ab 5 ad 2
    dic "Numquam"
"#;
    assert_eq!(run(source).unwrap(), "");
}

#[test]
fn pars_et_pars_prior_relative_ad_ansam_innermost_referunt() {
    let source = r#"repete ab 1 ad 2
    repete ab 10 ad 11
        dic Pars prior
        dic Pars

"#;
    assert_eq!(run(source).unwrap(), "1\n10\n1\n11\n2\n10\n2\n11\n");
}

#[test]
fn pars_prior_semper_unum_gradum_exteriorem_significat() {
    let source = r#"repete ab 1 ad 1
    repete ab 10 ad 10
        repete ab 100 ad 100
            dic Pars
            dic Pars prior


"#;
    assert_eq!(run(source).unwrap(), "100\n10\n");
}

#[test]
fn praeteri_et_exi_in_intervallo_operantur() {
    let source = r#"repete ab 0 ad 10
    si Pars aequalis 5
        praeteri


    si Pars aequalis 8
        exi


    dic Pars
"#;
    assert_eq!(run(source).unwrap(), "0\n1\n2\n3\n4\n6\n7\n");
}

#[test]
fn praeteri_et_exi_in_repete_simplici_operantur() {
    let continue_source = r#"repete 3
    dic "ante"
    praeteri
    dic "post"
"#;
    assert_eq!(run(continue_source).unwrap(), "ante\nante\nante\n");

    let break_source = r#"repete 3
    dic "semel"
    exi
    dic "numquam"
"#;
    assert_eq!(run(break_source).unwrap(), "semel\n");
}

#[test]
fn praeteri_et_exi_in_collectione_operantur() {
    let source = r#"Numeri sint 1 2 3 4

repete per Numeri
    si Pars aequalis 2
        praeteri

    si Pars aequalis 4
        exi

    dic Pars
"#;
    assert_eq!(run(source).unwrap(), "1\n3\n");
}

#[test]
fn exi_tantum_ansam_innermost_relinquit() {
    let source = r#"repete ab 1 ad 2
    repete ab 1 ad 3
        si Pars aequalis 2
            exi

        dic Pars

    dic "exterior pergit"
"#;
    assert_eq!(
        run(source).unwrap(),
        "1\nexterior pergit\n1\nexterior pergit\n"
    );
}

#[test]
fn exi_prior_ansam_superiorem_relinquit() {
    let source = r#"repete ab 1 ad 3
    dic Pars
    repete ab 1 ad 3
        si Pars aequalis 2
            exi prior

        dic Pars

    dic "numquam"

dic "post ansam""#;
    assert_eq!(run(source).unwrap(), "1\n1\npost ansam\n");
}

#[test]
fn praeteri_prior_iterationem_superiorem_proximam_incipit() {
    let source = r#"repete ab 1 ad 3
    dic Pars
    repete ab 1 ad 3
        si Pars aequalis 2
            praeteri prior

        dic Pars

    dic "numquam"
"#;
    assert_eq!(run(source).unwrap(), "1\n1\n2\n1\n3\n1\n");
}

#[test]
fn praeteri_et_exi_extra_ansam_reiciuntur() {
    let continue_error = run("praeteri").unwrap_err();
    assert!(continue_error.message.contains("praeteri"));
    assert!(continue_error.message.contains("extra ansam"));

    let break_error = run("exi").unwrap_err();
    assert!(break_error.message.contains("exi"));
    assert!(break_error.message.contains("extra ansam"));

    let prior_continue = run("repete 1\n    praeteri prior").unwrap_err();
    assert!(prior_continue.message.contains("praeteri prior"));
    assert!(prior_continue.message.contains("ansam superiorem"));

    let prior_break = run("repete 1\n    exi prior").unwrap_err();
    assert!(prior_break.message.contains("exi prior"));
    assert!(prior_break.message.contains("ansam superiorem"));

    let standalone_prior = run("prior").unwrap_err();
    assert!(standalone_prior.message.contains("prior"));
}

#[test]
fn praeteri_et_exi_parametros_non_accipiunt() {
    let error = run(r#"repete 1
    praeteri 1
"#)
    .unwrap_err();
    assert!(error.message.contains("Praeceptum"));
}

#[test]
fn termini_intervalli_debent_esse_numeri() {
    let invalid_start = run(r#"Initium sit "zero"
repete ab Initium ad 2
    dic Pars
"#)
    .unwrap_err();
    assert!(invalid_start.message.contains("initialis"));
    assert!(invalid_start.message.contains("numerus"));
    assert!(invalid_start.message.contains("textus"));

    let invalid_end = run(r#"Terminus sit falsum
repete ab 0 ad Terminus
    dic Pars
"#)
    .unwrap_err();
    assert!(invalid_end.message.contains("finalis"));
    assert!(invalid_end.message.contains("veritas"));
}

#[test]
fn pars_extra_intervallum_et_assignatio_ad_pars_reiciuntur() {
    let outside = run("dic Pars").unwrap_err();
    assert!(outside.message.contains("Pars"));
    assert!(outside.message.contains("extra iterationem"));

    let assignment = run("Pars sit 3").unwrap_err();
    assert!(assignment.message.contains("Pars"));
    assert!(assignment.message.contains("legi tantum"));

    let inactive_level = run(r#"repete ab 0 ad 0
    dic Pars prior
"#)
    .unwrap_err();
    assert!(inactive_level.message.contains("ansam superiorem"));
}

#[test]
fn pars_interior_post_exitum_iterationis_non_adest() {
    let error = run(r#"repete ab 0 ad 0
    repete ab 0 ad 0
        dic Pars prior

    dic Pars prior
"#)
    .unwrap_err();
    assert!(error.message.contains("ansam superiorem"));
}

#[test]
fn omnia_nomina_pars_reservata_sunt() {
    let pars = run("Pars sit 1").unwrap_err();
    assert!(pars.message.contains("Pars"));
    assert!(pars.message.contains("legi tantum"));

    for old_name in ["Pars-I", "Pars-II", "Pars-III", "Pars-IV"] {
        let source = format!("{old_name} sit 1");
        let error = run(&source).unwrap_err();
        assert!(error.message.contains("Vetus nomen ansae"));
        assert!(error.message.contains(old_name));
    }
}

#[test]
fn syntax_intervalli_invalida_reicitur() {
    let missing_ad = run(r#"repete ab 0 2
    dic Pars
"#)
    .unwrap_err();
    assert!(missing_ad.message.contains("ad"));

    let obsolete_usque = run(r#"repete ab 0 usque ad 2
    dic Pars
"#)
    .unwrap_err();
    assert!(obsolete_usque.message.contains("usque"));
    assert!(obsolete_usque.message.contains("Verbum reservatum ignotum"));

    let missing_indentation = run("repete ab 0 ad 2\ndic Pars").unwrap_err();
    assert!(missing_indentation.message.contains("indent"));
}

#[test]
fn sint_creat_collectionem_et_repete_per_servat_ordinem() {
    let source = r#"Numeri sint 10 20 30

repete per Numeri
    dic Pars
"#;
    assert_eq!(run(source).unwrap(), "10\n20\n30\n");
}

#[test]
fn collectio_indice_post_nomen_elementum_reddit() {
    let source = r#"Numeri sint 10 20 30
IndexElectus sit 1

Primum sit Numeri 0
Secundum numerus sit Numeri IndexElectus
dic Primum
dic Secundum
dic (Numeri 2)
dic Numeri cum 0
"#;

    assert_eq!(run(source).unwrap(), "10\n20\n30\n10\n");
}

#[test]
fn accessus_collectionis_unum_indicem_integrum_validum_requirit() {
    let wrong_arity = run("Numeri sint 10 20\nValor sit Numeri 0 1").unwrap_err();
    assert!(wrong_arity.message.contains("unum indicem"));
    assert!(wrong_arity.message.contains("2 accepit"));

    let wrong_type = run("Numeri sint 10 20\nValor sit Numeri \"0\"").unwrap_err();
    assert!(wrong_type.message.contains("Index collectionis"));
    assert!(wrong_type.message.contains("numerus"));
    assert!(wrong_type.message.contains("textus"));

    for invalid_index in ["1.5", "(0 - 1)"] {
        let source = format!("Numeri sint 10 20\nValor sit Numeri {invalid_index}");
        let error = run(&source).unwrap_err();
        assert!(error.message.contains("integer non negativus"));
    }

    let out_of_bounds = run("Numeri sint 10 20\nValor sit Numeri 2").unwrap_err();
    assert!(out_of_bounds.message.contains("Index 2"));
    assert!(out_of_bounds.message.contains("2 elementis"));

    let empty = run("Vacua sint\nValor sit Vacua 0").unwrap_err();
    assert!(empty.message.contains("Index 0"));
    assert!(empty.message.contains("0 elementis"));
}

#[test]
fn elementum_collectionis_cum_fit_substituitur() {
    let source = r#"Nomina sint "Marcus" "Anna" "Lucius"
Copia sit Nomina
IndexElectus sit 1

Nomina 0 fit "Julia"
Nomina IndexElectus fit "Claudia"
Nomina (1 + 1) fit "Titus"
Copia 2 fit "Gaius"

repete per Nomina
    dic Pars
repete per Copia
    dic Pars
"#;

    assert_eq!(
        run(source).unwrap(),
        "Julia\nClaudia\nTitus\nMarcus\nAnna\nGaius\n"
    );
}

#[test]
fn mutatio_elementi_collectionem_et_indicem_validum_requirit() {
    let unknown = run("Ignota 0 fit 42").unwrap_err();
    assert!(unknown.message.contains("Ignota"));
    assert!(unknown.message.contains("non declarata"));

    let not_collection = run("Aetas sit 40\nAetas 0 fit 41").unwrap_err();
    assert!(not_collection.message.contains("Mutatio elementi"));
    assert!(not_collection.message.contains("collectionem"));
    assert!(not_collection.message.contains("numerus"));

    let wrong_type = run("Numeri sint 10\nNumeri \"0\" fit 20").unwrap_err();
    assert!(wrong_type.message.contains("Index collectionis"));
    assert!(wrong_type.message.contains("textus"));

    let out_of_bounds = run("Numeri sint 10\nNumeri 1 fit 20").unwrap_err();
    assert!(out_of_bounds.message.contains("Index 1"));
    assert!(out_of_bounds.message.contains("1 elementis"));
}

#[test]
fn tolle_elementum_removet_et_sequentia_ad_sinistram_movet() {
    let source = r#"Nomina sint "Marcus" "Anna" "Lucius"
Copia sit Nomina
IndexRemovendus sit 1

tolle Nomina IndexRemovendus
tolle Nomina 0

dic Nomina
dic Copia
"#;

    assert_eq!(
        run(source).unwrap(),
        "(\"Lucius\")\n(\"Marcus\", \"Anna\", \"Lucius\")\n"
    );
}

#[test]
fn tolle_collectionem_et_indicem_validum_requirit() {
    let missing_name = run("tolle").unwrap_err();
    assert!(missing_name.message.contains("nomen collectionis"));

    let unknown = run("tolle Ignota 0").unwrap_err();
    assert!(unknown.message.contains("Ignota"));
    assert!(unknown.message.contains("non declarata"));

    let not_collection = run("Aetas sit 40\ntolle Aetas 0").unwrap_err();
    assert!(not_collection.message.contains("tolle collectionem"));
    assert!(not_collection.message.contains("numerus"));

    let wrong_type = run("Numeri sint 10\ntolle Numeri \"0\"").unwrap_err();
    assert!(wrong_type.message.contains("Index collectionis"));
    assert!(wrong_type.message.contains("textus"));

    let out_of_bounds = run("Numeri sint 10\ntolle Numeri 1").unwrap_err();
    assert!(out_of_bounds.message.contains("Index 1"));
    assert!(out_of_bounds.message.contains("1 elementis"));
}

#[test]
fn repete_per_collectionem_textuum_percurrit() {
    let source = r#"Nomina sint "Marcus" "Julia" "Anna"

repete per Nomina
    dic Pars
"#;
    assert_eq!(run(source).unwrap(), "Marcus\nJulia\nAnna\n");
}

#[test]
fn index_collectionis_a_zero_incipit_et_numerus_est() {
    let source = r#"Nomina sint "Marcus" "Julia" "Anna"

repete per Nomina
    CurrentIndex numerus sit Index
    dic CurrentIndex
    dic Pars
"#;
    assert_eq!(run(source).unwrap(), "0\nMarcus\n1\nJulia\n2\nAnna\n");
}

#[test]
fn index_in_condicione_adhiberi_potest() {
    let source = r#"Nomina sint "Marcus" "Julia" "Anna"

repete per Nomina
    si Index == 1
        dic Pars

"#;
    assert_eq!(run(source).unwrap(), "Julia\n");
}

#[test]
fn elementa_collectionis_possunt_esse_referentiae() {
    let source = r#"Primus sit 10
Secundus sit 20
Numeri sint Primus Secundus 30

repete per Numeri
    dic Pars
"#;
    assert_eq!(run(source).unwrap(), "10\n20\n30\n");
}

#[test]
fn collectio_vacua_nullam_iterationem_facit() {
    let source = r#"Vacua sint

repete per Vacua
    dic "Numquam"
"#;
    assert_eq!(run(source).unwrap(), "");
}

#[test]
fn adde_valores_ad_collectionem_vacuam_appendit() {
    let source = r#"Collecta sint
Nomen sit "Marcus"

adde 10 ad Collecta
adde Nomen ad Collecta
adde verum ad Collecta
adde nihil ad Collecta

repete per Collecta
    dic Pars
"#;
    assert_eq!(run(source).unwrap(), "10\nMarcus\nverum\nnihil\n");
}

#[test]
fn adde_pars_et_index_in_collectionibus_colligit() {
    let source = r#"Fontes sint 10 20 30
Valores sint
Indices sint

repete per Fontes
    adde Pars ad Valores
    adde Index ad Indices


repete per Valores
    dic Pars

repete per Indices
    dic Pars
"#;
    assert_eq!(run(source).unwrap(), "10\n20\n30\n0\n1\n2\n");
}

#[test]
fn adde_copiam_collectionis_non_mutat() {
    let source = r#"Originalia sint 1
Copia sit Originalia

adde 2 ad Originalia

repete per Copia
    dic Pars
"#;
    assert_eq!(run(source).unwrap(), "1\n");
}

#[test]
fn adde_syntaxim_et_collectionem_validam_requirit() {
    let missing_ad = run("Numeri sint\nadde 1 Numeri").unwrap_err();
    assert!(missing_ad.message.contains("adde"));
    assert!(missing_ad.message.contains("ad"));

    let missing_collection = run("adde 1 ad").unwrap_err();
    assert!(missing_collection.message.contains("nomen collectionis"));

    let unknown = run("adde 1 ad Ignota").unwrap_err();
    assert!(unknown.message.contains("Ignota"));
    assert!(unknown.message.contains("non declarata"));

    let not_collection = run("Aetas sit 20\nadde 1 ad Aetas").unwrap_err();
    assert!(not_collection.message.contains("collectionem"));
    assert!(not_collection.message.contains("numerus"));
}

#[test]
fn repete_post_sint_valores_mixtos_colligit_et_nihil_servat() {
    let source = r#"Fontes sint 10 "Marcus" verum nihil
Effectus sint repete per Fontes
    Pars


repete per Effectus
    dic Pars
"#;

    assert_eq!(run(source).unwrap(), "10\nMarcus\nverum\nnihil\n");
}

#[test]
fn repete_post_sint_intervallum_in_collectionem_convertit() {
    let source = r#"Quadrata sint repete ab 1 ad 4
    Pars * Pars


repete per Quadrata
    dic Pars
"#;

    assert_eq!(run(source).unwrap(), "1\n4\n9\n16\n");
}

#[test]
fn repete_colligens_sine_effectu_nihil_reddit() {
    let source = r#"ExNumero sint repete 0
    1

Fontes sint
ExCollectione sint repete per Fontes
    Pars

ExNihil sint repete per nihil
    Pars


dic ExNumero
dic ExCollectione
dic ExNihil"#;

    assert_eq!(run(source).unwrap(), "nihil\nnihil\nnihil\n");
}

#[test]
fn praeteri_valorem_non_colligit_et_exi_effectum_partialem_servat() {
    let source = r#"Numeri sint 1 2 3 4 5
Selecta sint repete per Numeri
    si Pars aequalis 2
        praeteri

    si Pars aequalis 4
        exi

    Pars


repete per Selecta
    dic Pars


Omissa sint repete per Numeri
    praeteri
    Pars

dic Omissa"#;

    assert_eq!(run(source).unwrap(), "1\n3\nnihil\n");
}

#[test]
fn adde_collectionem_pluralem_ex_nihil_materializat() {
    let source = r#"Effectus sint repete 0
    1

adde 7 ad Effectus

repete per Effectus
    dic Pars
"#;

    assert_eq!(run(source).unwrap(), "7\n");

    let error = run("Effectus sit nihil\nadde 7 ad Effectus").unwrap_err();
    assert!(error.message.contains("pluralem"));
    assert!(error.message.contains("sit"));
}

#[test]
fn fiunt_repete_collectionem_substituit_et_numerum_grammaticalem_servat() {
    let source = r#"Numeri sint 1 2
Numeri fiunt repete ab 3 ad 4
    Pars * 10


repete per Numeri
    dic Pars
"#;

    assert_eq!(run(source).unwrap(), "30\n40\n");

    let error = run(r#"Effectus sint repete 0
    1

Effectus fit 4"#)
    .unwrap_err();
    assert!(error.message.contains("fiunt"));
}

#[test]
fn repete_per_nihil_nullam_iterationem_facit() {
    let source = r#"Vacuum sit nihil
repete per Vacuum
    dic "Numquam"

dic "Finis""#;

    assert_eq!(run(source).unwrap(), "Finis\n");
}

#[test]
fn in_valores_primitivos_in_collectione_invenit() {
    let source = r#"Mixta sint 10 "Marcus" verum nihil
Nomen sit "Marcus"

si 10 in Mixta
    dic "numerus"

si Nomen in Mixta
    dic "textus"

si verum in Mixta
    dic "veritas"

si nihil in Mixta
    dic "nihil"
"#;
    assert_eq!(run(source).unwrap(), "numerus\ntextus\nveritas\nnihil\n");
}

#[test]
fn in_falsum_reddit_si_valor_abest_aut_collectio_vacua_est() {
    let source = r#"Numeri sint 10 20
Vacua sint

si 99 in Numeri
    dic "Numquam"
alioquin
    dic "absens"

si 1 in Vacua
    dic "Numquam"
alioquin
    dic "vacua"
"#;
    assert_eq!(run(source).unwrap(), "absens\nvacua\n");
}

#[test]
fn in_collectionem_ad_dextram_et_valorem_primitivum_requirit() {
    let not_collection = run(r#"Aetas sit 20
si 20 in Aetas
    dic "Numquam"
"#)
    .unwrap_err();
    assert!(not_collection.message.contains("'in'"));
    assert!(not_collection.message.contains("collectionem ad dextram"));
    assert!(not_collection.message.contains("numerus"));

    let collection_on_left = run(r#"Interna sint 1
Externa sint Interna
si Interna in Externa
    dic "Numquam"
"#)
    .unwrap_err();
    assert!(collection_on_left.message.contains("'in'"));
    assert!(collection_on_left.message.contains("valorem primitivum"));
}

#[test]
fn pars_prior_in_collectionibus_ad_ansam_superiorem_refert() {
    let source = r#"Numeri sint 1 2
Nomina sint "A" "B"

repete per Numeri
    repete per Nomina
        dic Pars prior
        dic Pars

"#;
    assert_eq!(run(source).unwrap(), "1\nA\n1\nB\n2\nA\n2\nB\n");
}

#[test]
fn index_prior_ad_collectionem_superiorem_refert() {
    let source = r#"Numeri sint 10 20
Nomina sint "A" "B"

repete per Numeri
    repete per Nomina
        dic Index prior
        dic Index

"#;
    assert_eq!(run(source).unwrap(), "0\n0\n0\n1\n1\n0\n1\n1\n");
}

#[test]
fn index_reservatus_et_solo_in_collectionibus_adest() {
    let declaration = run("Index sit 1").unwrap_err();
    assert!(declaration.message.contains("Index"));
    assert!(declaration.message.contains("legi tantum"));

    let outside = run("dic Index").unwrap_err();
    assert!(outside.message.contains("Index"));
    assert!(outside.message.contains("extra iterationem collectionis"));

    let range = run(r#"repete ab 0 ad 1
    dic Index
"#)
    .unwrap_err();
    assert!(range.message.contains("Index"));
    assert!(range.message.contains("extra iterationem collectionis"));

    let missing_prior = run(r#"Numeri sint 1
repete per Numeri
    dic Index prior
"#)
    .unwrap_err();
    assert!(missing_prior.message.contains("Index prior"));
    assert!(missing_prior.message.contains("superiorem"));
}

#[test]
fn repete_per_valorem_non_iterabilem_reicit() {
    let source = r#"Aetas sit 20

repete per Aetas
    dic Pars
"#;
    let error = run(source).unwrap_err();
    assert!(error.message.contains("iterabilem"));
    assert!(error.message.contains("numerus"));
}

#[test]
fn syntax_collectionis_invalida_reicitur() {
    let invalid_element = run("Numeri sint 1 repete 2").unwrap_err();
    assert!(invalid_element.message.contains("Expressio"));
    assert!(invalid_element.message.contains("Numeri"));

    let missing_collection = run("repete per").unwrap_err();
    assert!(missing_collection.message.contains("per"));
}

#[test]
fn verschachtelte_repete_bloecke_werden_korrekt_ausgefuehrt() {
    let source = r#"repete 3
    dic "Salve"
    repete 2
        dic "Mundus"



dic "Finis""#;
    let expected = "Salve\nMundus\nMundus\nSalve\nMundus\nMundus\nSalve\nMundus\nMundus\nFinis\n";
    assert_eq!(run(source).unwrap(), expected);
}
