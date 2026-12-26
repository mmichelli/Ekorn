//! Innsendingen for et år der selskapet har lån i banken: tallgrunnlaget, skattemeldingen med
//! næringsspesifikasjonen og årsregnskapet med noten om gjelden, kontrollert mot skjemaene.
//! Regnskapet er fixturen fra banklaan.rs, og tallene er syntetiske.

use ekorn_core::dokumenter::{self as d, ConfigInn};
use ekorn_core::innsending::config::{self, SkattemeldingKonfig};
use ekorn_core::innsending::{aarsregnskap, skatt};

mod brreg_skjema;
mod innsending_felles;

use innsending_felles::{kontroller, post, sum, underskjema};

const SELSKAP: &str = r#"
selskap:
  navn: "Eksempel Holding AS"
  org_nummer: "123456789"
  daglig_leder: "Kari Nordmann"
  styreleder: "Kari Nordmann"
  forretningsadresse: "Eksempelgata 1, 0001 Oslo"
  kontakt_epost: "kari@example.no"
  stiftelsesaar: 2022
  stiftelsesdato: "2022-03-14"
  aksjekapital: 30000
aksjonaerer:
  - navn: "Kari Nordmann"
    fodselsnummer: "24847799354"
    antall_aksjer: 1000
    aksjeklasse: "ordinære"
    innbetalt_kapital_per_aksje: 30
aapningsbalanse:
  bankinnskudd: 200000
  annen_egenkapital: 165000
  gjeld_til_kredittinstitusjoner: 1000000
  paaloepte_renter: 5000
eierposter:
  - selskap: "Fjordheim Teknologi AS"
    org_nummer: "987654321"
    eierandel_prosent: 10
    kostpris: 1000000
"#;

/// 2025: lånet i banken er 972 000 kr (1 000 000 kr året før), rentekostnaden er 51 500 kr,
/// og 4 500 kr i renter er påløpt og ikke forfalt (5 000 kr året før).
const MD_2025: &str = include_str!("../../../tests/fixtures/regnskap/banklaan.2025.md");

fn config_2025() -> String {
    d::config(MD_2025, SELSKAP, &ConfigInn { formuesverdi_aksjer: Some(1_000_000), ..Default::default() }).unwrap()
}

#[test]
fn tallgrunnlaget_har_laanet_de_paaloepte_rentene_og_noten() {
    let yaml = config_2025();
    for linje in [
        "    gjeld_til_kredittinstitusjoner: 972000\n",
        "    paaloepte_renter: 4500\n",
        "      gjeld_til_kredittinstitusjoner: 1000000\n",
        "      paaloepte_renter: 5000\n",
        "  rentekostnader: 51500\n",
        "\ngjeldsnote:\n",
        "  forfaller_etter_fem_aar: 600000\n",
        "  sikret_med_pant: 972000\n",
        "  pantsatte_eiendeler: 1000000\n",
    ] {
        assert!(yaml.contains(linje), "mangler {linje:?}: {yaml}");
    }
    let r = config::les_aarsregnskap(&yaml).unwrap();
    assert_eq!(r.balanse.gjeld_til_kredittinstitusjoner, 972_000.0);
    assert_eq!(r.balanse.paaloepte_renter, 4_500.0);
    assert_eq!(r.balanse.sum_langsiktig_gjeld(), 972_000.0);
    assert_eq!(r.balanse.sum_kortsiktig_gjeld(), 4_500.0);
    assert_eq!(r.fjor_balanse.gjeld_til_kredittinstitusjoner, 1_000_000.0);
    assert_eq!(r.balanse.sum_eiendeler(), r.balanse.sum_egenkapital_og_gjeld());
    assert_eq!(r.fjor_balanse.sum_eiendeler(), r.fjor_balanse.sum_egenkapital_og_gjeld());
    let note = r.gjeldsnote.expect("noten om gjelden");
    assert_eq!((note.forfaller_etter_fem_aar, note.sikret_med_pant, note.pantsatte_eiendeler), (600_000.0, 972_000.0, 1_000_000.0));
    assert!(aarsregnskap::valider(&r).is_empty(), "{:?}", aarsregnskap::valider(&r));
}

/// Rentene på lånet gir fradrag (skatteloven § 6-40), også de som er påløpt og ikke forfalt.
/// Utbytte er ikke mottatt, så året gir et underskudd: gebyret 300 og rentene 51 500.
#[test]
fn rentene_gir_fradrag() {
    let r = config::les_aarsregnskap(&config_2025()).unwrap();
    let b = skatt::beregn_skatt(&r.resultat, &SkattemeldingKonfig::default());
    assert_eq!((b.skattepliktig_inntekt_netto, b.beregnet_skatt), (-51_800.0, 0.0));
}

#[test]
fn skattemeldingen_har_laanet_og_de_paaloepte_rentene() {
    let b = kontroller("banklån 2025", &config_2025());
    let ns = &b.naeringsspesifikasjon;
    assert_eq!(post(ns, "2220"), Some(972_000));
    assert_eq!(post(ns, "2950"), Some(4_500));
    assert_eq!(post(ns, "8150"), Some(51_500));
    assert_eq!(post(ns, "2290"), None);
    assert_eq!(sum(ns, "sumLangsiktigGjeld"), 972_000);
    assert_eq!(sum(ns, "sumKortsiktigGjeld"), 4_500);
    assert_eq!(sum(ns, "sumFinanskostnad"), 51_500);
}

#[test]
fn aarsregnskapet_har_laanet_paa_egen_linje_og_noten_om_gjelden() {
    let x = underskjema(&config_2025());
    assert!(x.contains(r#"<gjeldKredittinstitusjoner><aarets orid="7150">972000</aarets><fjoraarets orid="7151">1000000</fjoraarets></gjeldKredittinstitusjoner>"#), "{x}");
    assert!(x.contains(r#"<sumLangsiktigGjeld><aarets orid="86">972000</aarets>"#), "{x}");
    // De påløpte rentene er annen kortsiktig gjeld i Brønnøysundregistrenes skjema.
    assert!(x.contains(">4500</aarets>") && x.contains(">5000</fjoraarets>"), "{x}");
    for felt in [
        r#"<noteGjeldForfallerEtterFemAar orid="40005">600000</noteGjeldForfallerEtterFemAar>"#,
        r#"<noteGjeldMedSikkerhetIRegnskapsplEiendeler orid="40006">972000</noteGjeldMedSikkerhetIRegnskapsplEiendeler>"#,
        r#"<noteGjeldBalansefoertVerdiPantsatteEiendeler orid="40008">1000000</noteGjeldBalansefoertVerdiPantsatteEiendeler>"#,
    ] {
        assert!(x.contains(felt), "mangler {felt}: {x}");
    }
}

/// Et lån uten pant, som er nedbetalt innen fem år: noten sier bare det den har tall for.
#[test]
fn noten_har_bare_det_som_gjelder() {
    let yaml = config_2025().replace("  forfaller_etter_fem_aar: 600000\n", "  forfaller_etter_fem_aar: 0\n").replace("  sikret_med_pant: 972000\n", "  sikret_med_pant: 0\n").replace("  pantsatte_eiendeler: 1000000\n", "  pantsatte_eiendeler: 0\n");
    let x = underskjema(&yaml);
    assert!(x.contains("gjeldKredittinstitusjoner") && !x.contains("noteGjeld"), "{x}");
}

/// Noten kan ikke si mer enn lånet er på, og pant uten pantsatte eiendeler henger ikke sammen.
#[test]
fn en_note_som_ikke_henger_sammen_med_laanet_stopper() {
    let for_mye = config_2025().replace("  forfaller_etter_fem_aar: 600000\n", "  forfaller_etter_fem_aar: 980000\n");
    let r = config::les_aarsregnskap(&for_mye).unwrap();
    assert!(aarsregnskap::valider(&r).iter().any(|f| f.contains("forfaller_etter_fem_aar")), "{:?}", aarsregnskap::valider(&r));
    let uten_eiendeler = config_2025().replace("  pantsatte_eiendeler: 1000000\n", "  pantsatte_eiendeler: 0\n");
    let r = config::les_aarsregnskap(&uten_eiendeler).unwrap();
    assert!(aarsregnskap::valider(&r).iter().any(|f| f.contains("pantsatte_eiendeler")), "{:?}", aarsregnskap::valider(&r));
}

/// Uten lån i banken har verken tallgrunnlaget eller årsregnskapet linjene.
#[test]
fn et_aar_uten_laan_i_banken_har_ingen_av_linjene() {
    let yaml = include_str!("../../../tests/fixtures/config.golden.yaml");
    assert!(!yaml.contains("gjeld_til_kredittinstitusjoner") && !yaml.contains("paaloepte_renter"), "{yaml}");
    let x = underskjema(yaml);
    assert!(!x.contains("gjeldKredittinstitusjoner") && !x.contains("noteGjeld"), "{x}");
}
