//! Innsendingen for et år der selskapet har utsatt skattefordel i balansen: tallgrunnlaget,
//! skattemeldingen med næringsspesifikasjonen og årsregnskapet, kontrollert mot skjemaene.
//! Regnskapene er fixturene fra skattefordel.rs, og tallene er syntetiske.

use ekorn_core::dokumenter::{self as d, ConfigInn};
use ekorn_core::innsending::config::{self, SkattemeldingKonfig};
use ekorn_core::innsending::skattemelding::{self as sm, Skjema};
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
  utsatt_skattefordel: 44000
  annen_egenkapital: 1214000
eierposter:
  - selskap: "Fjordheim Teknologi AS"
    org_nummer: "987654321"
    eierandel_prosent: 10
    kostpris: 1000000
"#;

/// 2025: et underskudd på 10 000 kr. Skattefordelen øker fra 44 000 til 46 200 kr, og
/// skattekostnaden er −2 200 kr.
const MD_2025: &str = include_str!("../../../tests/fixtures/regnskap/skattefordel.2025.md");
/// 2026: 60 000 kr i renter dekkes av underskuddet. Ingenting betales, skattefordelen går ned
/// til 33 000 kr, og skattekostnaden er 13 200 kr.
const MD_2026: &str = include_str!("../../../tests/fixtures/regnskap/skattefordel.2026.md");

fn config_for(md: &str) -> String {
    d::config(md, SELSKAP, &ConfigInn { formuesverdi_aksjer: Some(1_000_000), ..Default::default() }).unwrap()
}

#[test]
fn tallgrunnlaget_har_skattefordelen_og_endringen() {
    let yaml = config_for(MD_2025);
    for linje in ["    utsatt_skattefordel: 46200\n", "      utsatt_skattefordel: 44000\n", "  skattekostnad: -2200\n", "  endring_utsatt_skattefordel: -2200\n"] {
        assert!(yaml.contains(linje), "mangler {linje:?}: {yaml}");
    }
    let r = config::les_aarsregnskap(&yaml).unwrap();
    assert_eq!((r.balanse.utsatt_skattefordel, r.fjor_balanse.utsatt_skattefordel), (46_200.0, 44_000.0));
    assert_eq!((r.resultat.skattekostnad, r.resultat.endring_utsatt_skattefordel), (-2_200.0, -2_200.0));
    assert_eq!(r.resultat.aarsresultat(), -7_800.0);
    assert_eq!(r.balanse.sum_anleggsmidler(), 1_046_200.0);
    assert_eq!(r.balanse.sum_finansielle_anleggsmidler(), 1_000_000.0);
    assert_eq!(r.balanse.sum_eiendeler(), r.balanse.sum_egenkapital_og_gjeld());
    assert_eq!(r.fjor_balanse.sum_eiendeler(), r.fjor_balanse.sum_egenkapital_og_gjeld());
    assert!(aarsregnskap::valider(&r).is_empty(), "{:?}", aarsregnskap::valider(&r));
}

/// Endringen i utsatt skattefordel rører ikke skatten: den er en del av skattekostnaden, som
/// holdes utenfor skattepliktig inntekt.
#[test]
fn endringen_gir_verken_skatt_eller_fradrag() {
    let r = config::les_aarsregnskap(&config_for(MD_2025)).unwrap();
    let b = skatt::beregn_skatt(&r.resultat, &SkattemeldingKonfig::default());
    assert_eq!((b.skattepliktig_inntekt_netto, b.beregnet_skatt), (-10_000.0, 0.0));
}

/// Økningen står på 8322, som trekker skattekostnaden ned, og skattefordelen på 1070.
#[test]
fn skattemeldingen_har_oekningen_som_egen_post() {
    let b = kontroller("utsatt skattefordel 2025", &config_for(MD_2025));
    let ns = &b.naeringsspesifikasjon;
    assert_eq!(post(ns, "1070"), Some(46_200));
    assert_eq!(post(ns, "8322"), Some(2_200));
    assert_eq!((post(ns, "8300"), post(ns, "8321")), (None, None));
    assert_eq!(sum(ns, "sumSkattekostnad"), -2_200);
    assert_eq!(sum(ns, "aarsresultat"), -7_800);
    assert_eq!(sum(ns, "sumBalanseverdiForAnleggsmiddel"), 1_046_200);
    assert_eq!(sum(ns, "skattemessigResultat"), -10_000);
}

/// Nedgangen året etter står på 8321. Underskuddet dekker inntekten, så ingenting er betalbart.
#[test]
fn skattemeldingen_har_nedgangen_som_egen_post() {
    let b = kontroller("utsatt skattefordel 2026", &config_for(MD_2026));
    let ns = &b.naeringsspesifikasjon;
    assert_eq!(post(ns, "1070"), Some(33_000));
    assert_eq!(post(ns, "8321"), Some(13_200));
    assert_eq!((post(ns, "8300"), post(ns, "8322")), (None, None));
    assert_eq!(sum(ns, "sumSkattekostnad"), 13_200);
    assert_eq!(sum(ns, "aarsresultat"), 46_800);
    assert_eq!(sum(ns, "skattemessigResultat"), 60_000);
}

#[test]
fn aarsregnskapet_har_skattefordelen_som_immateriell_eiendel() {
    let x = underskjema(&config_for(MD_2025));
    assert!(x.contains(r#"<utsattSkattefordel><aarets orid="202">46200</aarets><fjoraarets orid="7076">44000</fjoraarets></utsattSkattefordel>"#), "{x}");
    assert!(x.contains(r#"<sumImmaterielleEiendeler><aarets orid="2400">46200</aarets><fjoraarets orid="8006">44000</fjoraarets></sumImmaterielleEiendeler>"#), "{x}");
    assert!(x.contains(r#"<sumAnleggsmidler><aarets orid="217">1046200</aarets><fjoraarets orid="7108">1044000</fjoraarets></sumAnleggsmidler>"#), "{x}");
    assert!(x.contains(r#"<sumFinansielleAnleggsmidler><aarets orid="5267">1000000</aarets><fjoraarets orid="8014">1000000</fjoraarets></sumFinansielleAnleggsmidler>"#), "{x}");
    // Immaterielle eiendeler står foran de finansielle anleggsmidlene.
    assert!(x.find("<immaterielleEiendelerVarigeDriftsmidler>") < x.find("<balanseFinansielleAnleggsmidler>"), "{x}");
}

/// En egen kodefordeling i configen skal summere til regnskapet. Økningen står med positivt
/// beløp på 8322 og teller med minus: på 8321 ville skattekostnaden blitt 2 200 kr, ikke −2 200.
#[test]
fn en_egen_kodefordeling_teller_oekningen_med_minus() {
    let poster = |kode: &str| {
        let liste: String = [("annenDriftskostnad", "7700", 10_000), ("skattekostnad", kode, 2_200), ("balanseverdiForAnleggsmiddel", "1070", 46_200), ("balanseverdiForAnleggsmiddel", "1350", 1_000_000), ("balanseverdiForOmloepsmiddel", "1920", 199_700), ("egenkapital", "2000", 30_000), ("egenkapital", "2050", 1_206_200), ("kortsiktigGjeld", "2400", 9_700)]
            .iter()
            .map(|(kategori, kode, beloep)| format!("    - kategori: {kategori}\n      kode: \"{kode}\"\n      beloep: {beloep}\n"))
            .collect();
        format!("{}\nnaeringsspesifikasjon:\n  poster:\n{liste}", config_for(MD_2025))
    };
    let b = kontroller("utsatt skattefordel 2025, egen kodefordeling", &poster("8322"));
    assert_eq!(post(&b.naeringsspesifikasjon, "8322"), Some(2_200));
    let feil = sm::bygg_etter(Skjema::Aar2025, &poster("8321"), 123456, Some("dok-1"), false).map(|_| ()).unwrap_err();
    assert!(format!("{feil:?}").contains("skattekostnad"), "{feil:?}");
}

/// Uten utsatt skattefordel har verken tallgrunnlaget eller årsregnskapet linjene.
#[test]
fn et_aar_uten_utsatt_skattefordel_har_ingen_av_linjene() {
    let yaml = include_str!("../../../tests/fixtures/config.golden.yaml");
    assert!(!yaml.contains("utsatt_skattefordel"), "{yaml}");
    let x = underskjema(yaml);
    assert!(!x.contains("utsattSkattefordel") && !x.contains("immaterielle"), "{x}");
}
