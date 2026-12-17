mod interpreter;
mod lexer;
mod parser;

use std::fmt;

use interpreter::interpret;
use parser::parse;
pub use parser::{
    ArithmeticOperator, ComparisonOperator, ConditionalBranch, ConditionalExpressionBranch,
    DataType, Expression, GrammaticalNumber, LogicalOperator, LoopReference, LoopTarget,
    RepeatSource, ScribeArgument, Statement, Value,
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
    use super::{
        DataType, Expression, GrammaticalNumber, Statement, Value, lexer::lex, parser::parse, run,
    };

    #[test]
    fn scribe_gibt_text_aus() {
        assert_eq!(run("scribe \"Salve\"").unwrap(), "Salve\n");
    }

    #[test]
    fn scribe_gibt_deklarierte_datenreferenzen_aus() {
        let source = r#"Alter sit 40
Name sit "Markus"
Aktiv sit verum
Inaktiv sit falsum
OhneWert sit nihil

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
    fn sit_declarat_datum_cum_genere_inferendo_aut_explicito() {
        let source = r#"Aetas sit 40
Nomen textus sit "Marcus"
Activus veritas sit verum

scribe Aetas
scribe Nomen
scribe Activus"#;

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

scribe Aetas
scribe Nomen"#;

        assert_eq!(run(source).unwrap(), "41\nJulia\n");
    }

    #[test]
    fn fit_datum_declaratum_requirit_et_datum_dynamicum_genus_mutare_potest() {
        let unknown = run("Ignota fit 1").unwrap_err();
        assert!(unknown.message.contains("Ignota"));
        assert!(unknown.message.contains("non declarata"));

        let source = r#"Datum sit 40
Datum fit "quadraginta"
scribe Datum
Datum fit verum
scribe Datum
Datum fit nihil
scribe Datum"#;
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
    scribe Nomen
finis

scribe Nomen"#;

        assert_eq!(run(source).unwrap(), "mutatum\nexterius\n");
    }

    #[test]
    fn sint_collectionem_declarat_et_fiunt_totam_mutat() {
        let source = r#"Numeri sint 1 2 3
Numeri fiunt 10 20

repete per Numeri
    scribe Pars
finis

Numeri fiunt
repete per Numeri
    scribe "Numquam"
finis"#;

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
        let source = "repete 3\n    scribe \"Salve\"\nfinis";
        assert_eq!(run(source).unwrap(), "Salve\nSalve\nSalve\n");
    }

    #[test]
    fn si_fuehrt_einen_zutreffenden_zweig_aus() {
        let source = r#"Aetas sit 20

si Aetas > 18
    scribe "Adultus"
finis"#;

        assert_eq!(run(source).unwrap(), "Adultus\n");
    }

    #[test]
    fn sin_und_alioquin_werden_von_oben_nach_unten_geprueft() {
        let program = |age| {
            format!(
                r#"Aetas sit {age}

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
        let source = r#"Aetas sit 25
Activus sit verum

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
    fn si_post_sit_valorem_rami_electi_reddit() {
        let source = r#"Aetas sit 20
Status sit si Aetas >= 18
    "adultus"
alioquin
    "minor"
finis
scribe Status"#;

        assert_eq!(run(source).unwrap(), "adultus\n");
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
finis
scribe Status"#;

        assert_eq!(run(source).unwrap(), "probatus\n");
    }

    #[test]
    fn si_post_sit_sine_alioquin_nihil_reddit() {
        let source = r#"Aetas sit 10
Status sit si Aetas >= 18
    "adultus"
finis
scribe Status"#;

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
finis
scribe Status"#;

        assert_eq!(run(source).unwrap(), "inactivus\n");
    }

    #[test]
    fn si_dynamicum_genera_diversa_reddere_potest() {
        let source = r#"Datum sit si verum
    "textus"
alioquin
    40
finis
scribe Datum

Datum fit si falsum
    "alius"
alioquin
    40
finis
scribe Datum"#;

        assert_eq!(run(source).unwrap(), "textus\n40\n");
    }

    #[test]
    fn si_genus_explicite_declaratum_omnes_ramos_probat() {
        let source = r#"Aetas sit 20
Status textus sit si Aetas >= 18
    "adultus"
alioquin
    40
finis"#;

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
finis
scribe Status
Status fit "minor"
scribe Status"#;

        assert_eq!(run(source).unwrap(), "nihil\nminor\n");
    }

    #[test]
    fn si_extra_sit_aut_fit_expressio_non_est() {
        let scribe_error = run(r#"scribe si verum
    "X"
finis"#)
        .unwrap_err();
        assert!(scribe_error.message.contains("Expressio"));

        let statement_error = run(r#"si verum
    "X"
finis"#)
        .unwrap_err();
        assert!(statement_error.message.contains("Praeceptum"));
    }

    #[test]
    fn conditio_debet_esse_veritas() {
        let source = r#"Aetas sit 20
si Aetas
    scribe "Numquam"
finis"#;
        let error = run(source).unwrap_err();
        assert!(error.message.contains("veritas"));
        assert!(error.message.contains("numerus"));
    }

    #[test]
    fn comparationes_requirunt_numeros() {
        let source = r#"Nomen sit "Marcus"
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
finis"#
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
finis

repete ab Initium + 1 ad Finis - 1
    scribe Pars
finis"#;

        assert_eq!(run(source).unwrap(), "prioritas\n2\n3\n4\n");
    }

    #[test]
    fn expressiones_arithmeticae_in_collectionibus_et_adde_operantur() {
        let source = r#"Numeri sint 1 + 1 (2 + 3) * 2
adde 20 / 2 + 1 ad Numeri

repete per Numeri
    scribe Pars
finis"#;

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
finis"#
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
finis
si Administrator vel Moderator
    scribe "vel"
finis
si Administrator aut Moderator
    scribe "aut"
finis
si non Gesperrt
    scribe "non"
finis"#;

        assert_eq!(run(source).unwrap(), "et\nvel\naut\nnon\n");
    }

    #[test]
    fn prioritas_operatorum_logicorum_definita_est() {
        let source = r#"si verum aut verum et falsum
    scribe "et ante aut"
finis
si falsum aut verum vel verum aut verum
    scribe "aut ante vel"
finis
si non falsum et verum
    scribe "non ante et"
finis"#;

        assert_eq!(
            run(source).unwrap(),
            "et ante aut\naut ante vel\nnon ante et\n"
        );
    }

    #[test]
    fn et_et_vel_partem_dextram_breviter_circumeunt() {
        let source = r#"si falsum et Ignota
    scribe "Numquam"
finis
si verum vel Ignota
    scribe "breviter"
finis"#;

        assert_eq!(run(source).unwrap(), "breviter\n");

        let error = run("si verum aut Ignota\nfinis").unwrap_err();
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
            let source = format!("si {condition}\nfinis");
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
finis
si Activus aequalis verum
    scribe "veritas"
finis
si Vacuum aequalis nihil
    scribe "nihil"
finis
si Nomen inaequalis "Julia"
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
    fn signa_aequalitatis_et_inaequalitatis_permittuntur() {
        let source = r#"si 1 == 1
    scribe "aequalis"
finis
si 1 != 2
    scribe "inaequalis"
finis"#;

        assert_eq!(run(source).unwrap(), "aequalis\ninaequalis\n");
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
    fn repete_per_intervallum_utrosque_terminos_includit() {
        let source = r#"repete ab 0 ad 10
    scribe Pars
finis"#;
        assert_eq!(run(source).unwrap(), "0\n1\n2\n3\n4\n5\n6\n7\n8\n9\n10\n");
    }

    #[test]
    fn repete_per_intervallum_terminos_dynamicos_semel_aestimat() {
        let source = r#"Initium sit 2
Terminus sit 5

repete ab Initium ad Terminus
    Terminus sit 100
    scribe Pars
finis"#;
        assert_eq!(run(source).unwrap(), "2\n3\n4\n5\n");
    }

    #[test]
    fn repete_per_intervallum_vacuum_est_si_initium_maius_est() {
        let source = r#"repete ab 5 ad 2
    scribe "Numquam"
finis"#;
        assert_eq!(run(source).unwrap(), "");
    }

    #[test]
    fn pars_et_pars_prior_relative_ad_ansam_innermost_referunt() {
        let source = r#"repete ab 1 ad 2
    repete ab 10 ad 11
        scribe Pars prior
        scribe Pars
    finis
finis"#;
        assert_eq!(run(source).unwrap(), "1\n10\n1\n11\n2\n10\n2\n11\n");
    }

    #[test]
    fn pars_prior_semper_unum_gradum_exteriorem_significat() {
        let source = r#"repete ab 1 ad 1
    repete ab 10 ad 10
        repete ab 100 ad 100
            scribe Pars
            scribe Pars prior
        finis
    finis
finis"#;
        assert_eq!(run(source).unwrap(), "100\n10\n");
    }

    #[test]
    fn praeteri_et_exi_in_intervallo_operantur() {
        let source = r#"repete ab 0 ad 10
    si Pars aequalis 5
        praeteri
    finis

    si Pars aequalis 8
        exi
    finis

    scribe Pars
finis"#;
        assert_eq!(run(source).unwrap(), "0\n1\n2\n3\n4\n6\n7\n");
    }

    #[test]
    fn praeteri_et_exi_in_repete_simplici_operantur() {
        let continue_source = r#"repete 3
    scribe "ante"
    praeteri
    scribe "post"
finis"#;
        assert_eq!(run(continue_source).unwrap(), "ante\nante\nante\n");

        let break_source = r#"repete 3
    scribe "semel"
    exi
    scribe "numquam"
finis"#;
        assert_eq!(run(break_source).unwrap(), "semel\n");
    }

    #[test]
    fn praeteri_et_exi_in_collectione_operantur() {
        let source = r#"Numeri sint 1 2 3 4

repete per Numeri
    si Pars aequalis 2
        praeteri
    finis
    si Pars aequalis 4
        exi
    finis
    scribe Pars
finis"#;
        assert_eq!(run(source).unwrap(), "1\n3\n");
    }

    #[test]
    fn exi_tantum_ansam_innermost_relinquit() {
        let source = r#"repete ab 1 ad 2
    repete ab 1 ad 3
        si Pars aequalis 2
            exi
        finis
        scribe Pars
    finis
    scribe "exterior pergit"
finis"#;
        assert_eq!(
            run(source).unwrap(),
            "1\nexterior pergit\n1\nexterior pergit\n"
        );
    }

    #[test]
    fn exi_prior_ansam_superiorem_relinquit() {
        let source = r#"repete ab 1 ad 3
    scribe Pars
    repete ab 1 ad 3
        si Pars aequalis 2
            exi prior
        finis
        scribe Pars
    finis
    scribe "numquam"
finis
scribe "post ansam""#;
        assert_eq!(run(source).unwrap(), "1\n1\npost ansam\n");
    }

    #[test]
    fn praeteri_prior_iterationem_superiorem_proximam_incipit() {
        let source = r#"repete ab 1 ad 3
    scribe Pars
    repete ab 1 ad 3
        si Pars aequalis 2
            praeteri prior
        finis
        scribe Pars
    finis
    scribe "numquam"
finis"#;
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

        let prior_continue = run("repete 1\n    praeteri prior\nfinis").unwrap_err();
        assert!(prior_continue.message.contains("praeteri prior"));
        assert!(prior_continue.message.contains("ansam superiorem"));

        let prior_break = run("repete 1\n    exi prior\nfinis").unwrap_err();
        assert!(prior_break.message.contains("exi prior"));
        assert!(prior_break.message.contains("ansam superiorem"));

        let standalone_prior = run("prior").unwrap_err();
        assert!(standalone_prior.message.contains("prior"));
    }

    #[test]
    fn praeteri_et_exi_parametros_non_accipiunt() {
        let error = run(r#"repete 1
    praeteri 1
finis"#)
        .unwrap_err();
        assert!(error.message.contains("Praeceptum"));
    }

    #[test]
    fn termini_intervalli_debent_esse_numeri() {
        let invalid_start = run(r#"Initium sit "zero"
repete ab Initium ad 2
    scribe Pars
finis"#)
        .unwrap_err();
        assert!(invalid_start.message.contains("initialis"));
        assert!(invalid_start.message.contains("numerus"));
        assert!(invalid_start.message.contains("textus"));

        let invalid_end = run(r#"Terminus sit falsum
repete ab 0 ad Terminus
    scribe Pars
finis"#)
        .unwrap_err();
        assert!(invalid_end.message.contains("finalis"));
        assert!(invalid_end.message.contains("veritas"));
    }

    #[test]
    fn pars_extra_intervallum_et_assignatio_ad_pars_reiciuntur() {
        let outside = run("scribe Pars").unwrap_err();
        assert!(outside.message.contains("Pars"));
        assert!(outside.message.contains("extra iterationem"));

        let assignment = run("Pars sit 3").unwrap_err();
        assert!(assignment.message.contains("Pars"));
        assert!(assignment.message.contains("legi tantum"));

        let inactive_level = run(r#"repete ab 0 ad 0
    scribe Pars prior
finis"#)
        .unwrap_err();
        assert!(inactive_level.message.contains("ansam superiorem"));
    }

    #[test]
    fn pars_interior_post_exitum_iterationis_non_adest() {
        let error = run(r#"repete ab 0 ad 0
    repete ab 0 ad 0
        scribe Pars prior
    finis
    scribe Pars prior
finis"#)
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
    scribe Pars
finis"#)
        .unwrap_err();
        assert!(missing_ad.message.contains("ad"));

        let obsolete_usque = run(r#"repete ab 0 usque ad 2
    scribe Pars
finis"#)
        .unwrap_err();
        assert!(obsolete_usque.message.contains("usque"));
        assert!(obsolete_usque.message.contains("Verbum reservatum ignotum"));

        let missing_finis = run("repete ab 0 ad 2\n    scribe Pars").unwrap_err();
        assert!(missing_finis.message.contains("finis"));
    }

    #[test]
    fn sint_creat_collectionem_et_repete_per_servat_ordinem() {
        let source = r#"Numeri sint 10 20 30

repete per Numeri
    scribe Pars
finis"#;
        assert_eq!(run(source).unwrap(), "10\n20\n30\n");
    }

    #[test]
    fn repete_per_collectionem_textuum_percurrit() {
        let source = r#"Nomina sint "Marcus" "Julia" "Anna"

repete per Nomina
    scribe Pars
finis"#;
        assert_eq!(run(source).unwrap(), "Marcus\nJulia\nAnna\n");
    }

    #[test]
    fn index_collectionis_a_zero_incipit_et_numerus_est() {
        let source = r#"Nomina sint "Marcus" "Julia" "Anna"

repete per Nomina
    CurrentIndex numerus sit Index
    scribe CurrentIndex
    scribe Pars
finis"#;
        assert_eq!(run(source).unwrap(), "0\nMarcus\n1\nJulia\n2\nAnna\n");
    }

    #[test]
    fn index_in_condicione_adhiberi_potest() {
        let source = r#"Nomina sint "Marcus" "Julia" "Anna"

repete per Nomina
    si Index == 1
        scribe Pars
    finis
finis"#;
        assert_eq!(run(source).unwrap(), "Julia\n");
    }

    #[test]
    fn elementa_collectionis_possunt_esse_referentiae() {
        let source = r#"Primus sit 10
Secundus sit 20
Numeri sint Primus Secundus 30

repete per Numeri
    scribe Pars
finis"#;
        assert_eq!(run(source).unwrap(), "10\n20\n30\n");
    }

    #[test]
    fn collectio_vacua_nullam_iterationem_facit() {
        let source = r#"Vacua sint

repete per Vacua
    scribe "Numquam"
finis"#;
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
    scribe Pars
finis"#;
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
finis

repete per Valores
    scribe Pars
finis
repete per Indices
    scribe Pars
finis"#;
        assert_eq!(run(source).unwrap(), "10\n20\n30\n0\n1\n2\n");
    }

    #[test]
    fn adde_copiam_collectionis_non_mutat() {
        let source = r#"Originalia sint 1
Copia sit Originalia

adde 2 ad Originalia

repete per Copia
    scribe Pars
finis"#;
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
finis

repete per Effectus
    scribe Pars
finis"#;

        assert_eq!(run(source).unwrap(), "10\nMarcus\nverum\nnihil\n");
    }

    #[test]
    fn repete_post_sint_intervallum_in_collectionem_convertit() {
        let source = r#"Quadrata sint repete ab 1 ad 4
    Pars * Pars
finis

repete per Quadrata
    scribe Pars
finis"#;

        assert_eq!(run(source).unwrap(), "1\n4\n9\n16\n");
    }

    #[test]
    fn repete_colligens_sine_effectu_nihil_reddit() {
        let source = r#"ExNumero sint repete 0
    1
finis
Fontes sint
ExCollectione sint repete per Fontes
    Pars
finis
ExNihil sint repete per nihil
    Pars
finis

scribe ExNumero
scribe ExCollectione
scribe ExNihil"#;

        assert_eq!(run(source).unwrap(), "nihil\nnihil\nnihil\n");
    }

    #[test]
    fn praeteri_valorem_non_colligit_et_exi_effectum_partialem_servat() {
        let source = r#"Numeri sint 1 2 3 4 5
Selecta sint repete per Numeri
    si Pars aequalis 2
        praeteri
    finis
    si Pars aequalis 4
        exi
    finis
    Pars
finis

repete per Selecta
    scribe Pars
finis

Omissa sint repete per Numeri
    praeteri
    Pars
finis
scribe Omissa"#;

        assert_eq!(run(source).unwrap(), "1\n3\nnihil\n");
    }

    #[test]
    fn adde_collectionem_pluralem_ex_nihil_materializat() {
        let source = r#"Effectus sint repete 0
    1
finis
adde 7 ad Effectus

repete per Effectus
    scribe Pars
finis"#;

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
finis

repete per Numeri
    scribe Pars
finis"#;

        assert_eq!(run(source).unwrap(), "30\n40\n");

        let error = run(r#"Effectus sint repete 0
    1
finis
Effectus fit 4"#)
        .unwrap_err();
        assert!(error.message.contains("fiunt"));
    }

    #[test]
    fn repete_per_nihil_nullam_iterationem_facit() {
        let source = r#"Vacuum sit nihil
repete per Vacuum
    scribe "Numquam"
finis
scribe "Finis""#;

        assert_eq!(run(source).unwrap(), "Finis\n");
    }

    #[test]
    fn in_valores_primitivos_in_collectione_invenit() {
        let source = r#"Mixta sint 10 "Marcus" verum nihil
Nomen sit "Marcus"

si 10 in Mixta
    scribe "numerus"
finis
si Nomen in Mixta
    scribe "textus"
finis
si verum in Mixta
    scribe "veritas"
finis
si nihil in Mixta
    scribe "nihil"
finis"#;
        assert_eq!(run(source).unwrap(), "numerus\ntextus\nveritas\nnihil\n");
    }

    #[test]
    fn in_falsum_reddit_si_valor_abest_aut_collectio_vacua_est() {
        let source = r#"Numeri sint 10 20
Vacua sint

si 99 in Numeri
    scribe "Numquam"
alioquin
    scribe "absens"
finis
si 1 in Vacua
    scribe "Numquam"
alioquin
    scribe "vacua"
finis"#;
        assert_eq!(run(source).unwrap(), "absens\nvacua\n");
    }

    #[test]
    fn in_collectionem_ad_dextram_et_valorem_primitivum_requirit() {
        let not_collection = run(r#"Aetas sit 20
si 20 in Aetas
    scribe "Numquam"
finis"#)
        .unwrap_err();
        assert!(not_collection.message.contains("'in'"));
        assert!(not_collection.message.contains("collectionem ad dextram"));
        assert!(not_collection.message.contains("numerus"));

        let collection_on_left = run(r#"Interna sint 1
Externa sint Interna
si Interna in Externa
    scribe "Numquam"
finis"#)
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
        scribe Pars prior
        scribe Pars
    finis
finis"#;
        assert_eq!(run(source).unwrap(), "1\nA\n1\nB\n2\nA\n2\nB\n");
    }

    #[test]
    fn index_prior_ad_collectionem_superiorem_refert() {
        let source = r#"Numeri sint 10 20
Nomina sint "A" "B"

repete per Numeri
    repete per Nomina
        scribe Index prior
        scribe Index
    finis
finis"#;
        assert_eq!(run(source).unwrap(), "0\n0\n0\n1\n1\n0\n1\n1\n");
    }

    #[test]
    fn index_reservatus_et_solo_in_collectionibus_adest() {
        let declaration = run("Index sit 1").unwrap_err();
        assert!(declaration.message.contains("Index"));
        assert!(declaration.message.contains("legi tantum"));

        let outside = run("scribe Index").unwrap_err();
        assert!(outside.message.contains("Index"));
        assert!(outside.message.contains("extra iterationem collectionis"));

        let range = run(r#"repete ab 0 ad 1
    scribe Index
finis"#)
        .unwrap_err();
        assert!(range.message.contains("Index"));
        assert!(range.message.contains("extra iterationem collectionis"));

        let missing_prior = run(r#"Numeri sint 1
repete per Numeri
    scribe Index prior
finis"#)
        .unwrap_err();
        assert!(missing_prior.message.contains("Index prior"));
        assert!(missing_prior.message.contains("superiorem"));
    }

    #[test]
    fn repete_per_valorem_non_iterabilem_reicit() {
        let source = r#"Aetas sit 20

repete per Aetas
    scribe Pars
finis"#;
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
                    initializer: Expression::Literal(Value::Numerus(40.0)),
                    expected_type: None,
                    number: GrammaticalNumber::Singular,
                    line: 1,
                },
                Statement::Declaration {
                    name: "Temperatura".into(),
                    initializer: Expression::Literal(Value::Numerus(36.5)),
                    expected_type: None,
                    number: GrammaticalNumber::Singular,
                    line: 2,
                },
                Statement::Declaration {
                    name: "Nomen".into(),
                    initializer: Expression::Literal(Value::Textus("Marcus".into())),
                    expected_type: None,
                    number: GrammaticalNumber::Singular,
                    line: 3,
                },
                Statement::Declaration {
                    name: "Activus".into(),
                    initializer: Expression::Literal(Value::Veritas(true)),
                    expected_type: None,
                    number: GrammaticalNumber::Singular,
                    line: 4,
                },
                Statement::Declaration {
                    name: "Absens".into(),
                    initializer: Expression::Literal(Value::Veritas(false)),
                    expected_type: None,
                    number: GrammaticalNumber::Singular,
                    line: 5,
                },
                Statement::Declaration {
                    name: "Vacuum".into(),
                    initializer: Expression::Literal(Value::Nihil),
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
                    initializer: Expression::Literal(value),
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
            "Linea 1: Declaratio Ready verbum 'sit' statim ante valorem exspectat"
        );
    }
}
