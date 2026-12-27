//! Utbytte i samme år fra et datterselskap selskapet eier mer enn 90 % av (helt fritatt) og
//! fra en eierpost på 20 til 90 % (tre prosent skattepliktig). Hvert utbytte følger eierandelen
//! i selskapet det kom fra (skatteloven § 2-38 sjette ledd). Tallene er syntetiske.

use ekorn_core::dokumenter::{self as d, ConfigInn};
use ekorn_core::innsending::{config, skatt};
use ekorn_core::spor::{sjekk, Selskap};
use ekorn_core::veiviser::{self as v, Grunnlag, Svar, Svarliste};

mod brreg_skjema;
mod innsending_felles;

use innsending_felles::kontroller;

/// Selskapet eier 30 % av Fjordheim Teknologi AS og 100 % av Alfa AS.
const SELSKAP: &str = r#"
selskap:
  navn: "Test Holding AS"
  org_nummer: "999999999"
  daglig_leder: "Kari Eier"
  styreleder: "Kari Eier"
  forretningsadresse: "Testgata 1, 0001 Oslo"
  kontakt_epost: "kari@example.no"
  stiftelsesaar: 2020
  stiftelsesdato: "2020-03-14"
  aksjekapital: 30000
aksjonaerer:
  - navn: "Kari Eier"
    fodselsnummer: "24847799354"
    antall_aksjer: 100
    aksjeklasse: "ordinære"
    innbetalt_kapital_per_aksje: 300
aapningsbalanse:
  bankinnskudd: 50000
  annen_egenkapital: 90000
eierposter:
  - selskap: "Fjordheim Teknologi AS"
    org_nummer: "987654321"
    eierandel_prosent: 30
    kostpris: 50000
  - selskap: "Alfa AS"
    org_nummer: "912345678"
    eierandel_prosent: 100
    kostpris: 20000
"#;

type Svarene<'a> = &'a [(&'a str, &'a str, &'a [(&'a str, &'a str)])];

/// Et annet selskap i konsernet gir oversikten over rentene, når testen ikke sier noe annet.
const RENTEBEGRENSNING: (&str, &str, &[(&str, &str)]) = ("rentebegrensning", "annet", &[("navn", "Konsernregnskap AS"), ("org_nummer", "911111128")]);

fn foer(bank: &str, svar: Svarene) -> v::Veiviser {
    let mut g = Grunnlag { aar: 2026, selskap: Selskap::les(SELSKAP).unwrap(), bank: v::les_bankeksport(bank, 2026).unwrap(), fjor_md: None, svar: Svarliste::default(), megler: None };
    let mut forrige = String::new();
    loop {
        let vv = v::kjor(&g).unwrap();
        let Some(s) = vv.neste.as_ref().filter(|s| s.feil.is_none()) else { return vv };
        let Some((_, valg, felt)) = svar.iter().find(|(id, _, _)| s.id == *id).or((s.id == RENTEBEGRENSNING.0).then_some(&RENTEBEGRENSNING)) else { return vv };
        if forrige == s.id {
            return vv;
        }
        forrige.clone_from(&s.id);
        g.svar.legg_til(Svar::ny(s, valg, felt));
    }
}

fn md(vv: &v::Veiviser) -> &str {
    assert!(vv.utenfor.is_none(), "{:?}", vv.utenfor);
    vv.regnskap_md.as_deref().unwrap_or_else(|| panic!("venter på {:?}", vv.neste.as_ref().map(|s| (&s.id, &s.tekst, &s.feil))))
}

fn rad(md: &str, start: &str) -> String {
    md.lines().find(|l| l.starts_with(&format!("| {start}"))).unwrap_or_else(|| panic!("mangler raden {start}:\n{md}")).to_string()
}

const BANK: &str = "dato,beskrivelse,belop\n2026-03-31,Gebyr nettbank,-900\n2026-05-20,Utbytte Alfa AS,1000000\n2026-06-10,Utbytte Fjordheim Teknologi AS,100000\n";
const SVAR: Svarene = &[("fremfoert", "ingen", &[]), ("fjor", "ingen", &[]), ("kontoer", "nei", &[]), ("utenfor_ekorn", "nei", &[]), ("verdifall", "ja", &[]), ("saldo", "oppgi", &[("belop", "1149100")]), ("ubetalte", "ingen", &[]), ("utbytte", "ingen", &[])];

/// Regnskapet er også fixturet Python-utgaven av kontrollen kjører gjennom TLC.
fn fixtur(navn: &str, md: &str) {
    let fil = format!("{}/../../tests/fixtures/regnskap/{navn}", env!("CARGO_MANIFEST_DIR"));
    if std::env::var("EKORN_SKRIV_FIXTUR").is_ok() {
        std::fs::write(&fil, md).unwrap();
    }
    assert!(std::fs::read_to_string(&fil).is_ok_and(|f| f == md), "tests/fixtures/regnskap/{navn} er ikke lenger det veiviseren skriver. Skriv det på nytt med EKORN_SKRIV_FIXTUR=1.");
}

/// Begge utbyttene føres uten spørsmål. Bare utbyttet fra eierposten på 30 % gir sjablonen:
/// 3 % av 100 000 kr, minus gebyret på 900 kr, er 2 100 kr i skattepliktig inntekt.
#[test]
fn hvert_utbytte_foelger_eierandelen_i_selskapet_det_kom_fra() {
    let vv = foer(BANK, SVAR);
    let md = md(&vv);
    assert_eq!(sjekk(md, Some(&Selskap::les(SELSKAP).unwrap())).unwrap().avvik, Vec::<String>::new(), "{md}");
    assert!(rad(md, "Utbytte fra datterselskap og tilknyttet selskap").contains("1 100 000"), "{md}");
    assert!(rad(md, "Skattepliktig del av utbyttet").contains("| 3 000 |"), "{md}");
    assert!(rad(md, "Skattekostnad").contains("462"), "{md}");
    fixtur("regnskap.utbytte-blandet.2026.md", md);
}

/// Rekkefølgen i banken spiller ingen rolle.
#[test]
fn rekkefoelgen_spiller_ingen_rolle() {
    let bank = "dato,beskrivelse,belop\n2026-03-31,Gebyr nettbank,-900\n2026-05-20,Utbytte Fjordheim Teknologi AS,100000\n2026-06-10,Utbytte Alfa AS,1000000\n";
    let vv = foer(bank, SVAR);
    assert!(rad(md(&vv), "Skattepliktig del av utbyttet").contains("| 3 000 |"));
}

/// Tallgrunnlaget sier hvor mye av utbyttet fra datterselskap og tilknyttet selskap som får
/// sjablonen, og skattemeldingen regner den samme skatten som regnskapet.
#[test]
fn skattemeldingen_regner_sjablonen_av_det_samme_utbyttet() {
    let vv = foer(BANK, SVAR);
    let yaml = d::config(md(&vv), SELSKAP, &ConfigInn { formuesverdi_aksjer: Some(7_000_000), ..Default::default() }).unwrap();
    assert!(yaml.contains("  utbytte_med_sjablon_fra_datterselskap: 100000\n"), "{yaml}");
    let (r, konfig) = config::les_skattemelding(&config::les_raa(&yaml).unwrap()).unwrap();
    let b = skatt::beregn_skatt(&r.resultat, &konfig);
    assert_eq!((b.utbytte, b.skattepliktig_utbytte, b.fritatt_utbytte, b.beregnet_skatt), (1_100_000.0, 3_000.0, 1_097_000.0, 462.0), "{yaml}");
    kontroller("utbytte-blandet", &yaml);
}

/// Et år med utbytte bare fra den ene siden av 90 % har ikke den nye linja i tallgrunnlaget.
#[test]
fn uten_blanding_er_tallgrunnlaget_som_foer() {
    let bank = "dato,beskrivelse,belop\n2026-03-31,Gebyr nettbank,-900\n2026-05-20,Utbytte Alfa AS,1000000\n";
    let mut svar = SVAR.to_vec();
    svar[5] = ("saldo", "oppgi", &[("belop", "1049100")]);
    let vv = foer(bank, &svar);
    let yaml = d::config(md(&vv), SELSKAP, &ConfigInn { formuesverdi_aksjer: Some(7_000_000), ..Default::default() }).unwrap();
    assert!(!yaml.contains("\n  utbytte_med_sjablon_fra_datterselskap:"), "{yaml}");
    assert!(yaml.contains("  eierandel_for_fritaksmetoden: 100\n"), "{yaml}");
}

/// Øre i utbyttet: sjablonen regnes av hele kroner, likt i regnskapet og i skattemeldingen.
#[test]
fn oere_i_utbyttene_gir_samme_sjablon_i_regnskapet_og_skattemeldingen() {
    let bank = "dato,beskrivelse,belop\n2026-05-20,Utbytte Alfa AS,1000000.40\n2026-06-10,Utbytte Fjordheim Teknologi AS,1633.40\n";
    let mut svar = SVAR.to_vec();
    svar[5] = ("saldo", "oppgi", &[("belop", "1051633.80")]);
    let vv = foer(bank, &svar);
    let md = md(&vv);
    // 3 % av 1 633 kr er 48,99 kr, rundet opp til 49 kr.
    assert!(rad(md, "Skattepliktig del av utbyttet").contains("| 49 |"), "{md}");
    let yaml = d::config(md, SELSKAP, &ConfigInn { formuesverdi_aksjer: Some(7_000_000), ..Default::default() }).unwrap();
    let (r, konfig) = config::les_skattemelding(&config::les_raa(&yaml).unwrap()).unwrap();
    assert_eq!(skatt::beregn_skatt(&r.resultat.i_hele_kroner(), &konfig).skattepliktig_utbytte, 49.0, "{yaml}");
    kontroller("utbytte-blandet-oere", &yaml);
}

/// Utbytte selskapet har til gode blandes på samme måte med utbytte som er betalt.
#[test]
fn utbytte_til_gode_fra_den_ene_og_betalt_utbytte_fra_den_andre() {
    let bank = "dato,beskrivelse,belop\n2026-03-31,Gebyr nettbank,-900\n2026-05-20,Utbytte Alfa AS,1000000\n";
    let mut svar = SVAR.to_vec();
    svar[3] = ("utenfor_ekorn", "utbytte_til_gode", &[("post0", "100000"), ("post1", "0")]);
    svar[5] = ("saldo", "oppgi", &[("belop", "1049100")]);
    let vv = foer(bank, &svar);
    let md = md(&vv);
    assert!(rad(md, "Skattepliktig del av utbyttet").contains("| 3 000 |"), "{md}");
    let yaml = d::config(md, SELSKAP, &ConfigInn { formuesverdi_aksjer: Some(7_000_000), ..Default::default() }).unwrap();
    let (r, konfig) = config::les_skattemelding(&config::les_raa(&yaml).unwrap()).unwrap();
    assert_eq!(skatt::beregn_skatt(&r.resultat, &konfig).skattepliktig_utbytte, 3_000.0, "{yaml}");
}

/// Det som får sjablonen er en del av utbyttet fra datterselskap og tilknyttet selskap. Et
/// tallgrunnlag der det er mer enn utbyttet, eller negativt, blir avvist før noe bygges.
#[test]
fn tallgrunnlaget_kan_ikke_ha_mer_med_sjablon_enn_det_er_utbytte() {
    let vv = foer(BANK, SVAR);
    let yaml = d::config(md(&vv), SELSKAP, &ConfigInn { formuesverdi_aksjer: Some(7_000_000), ..Default::default() }).unwrap();
    for galt in ["1100001", "-1"] {
        let endret = yaml.replace("utbytte_med_sjablon_fra_datterselskap: 100000", &format!("utbytte_med_sjablon_fra_datterselskap: {galt}"));
        let feil = config::les_skattemelding(&config::les_raa(&endret).unwrap()).err().unwrap_or_else(|| panic!("{galt} ble godtatt"));
        assert_eq!(feil.felt, "skattemelding.utbytte_med_sjablon_fra_datterselskap", "{}", feil.melding);
    }
}
