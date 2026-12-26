//! Børsnoterte aksjer i selskaper i andre EØS-land på konto hos megler: fritaksmetoden gjelder
//! som for norske aksjer, og kildeskatt trukket i utlandet er skattekostnad. Tallene er syntetiske.

use ekorn_core::megler::les_megler;
use ekorn_core::spor::{sjekk, Selskap};
use ekorn_core::veiviser::{self as v, Grunnlag, Svar, Svarliste};

const VOLVO: &str = "SE0000115446";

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
  bankinnskudd: 100000
  annen_egenkapital: 70000
"#;

const BANK: &str = "dato,beskrivelse,belop\n2026-02-01,Til megler,-50000\n2026-03-31,Gebyr nettbank,-300\n";
/// 100 Volvo kjøpes for 25 000 kr. Utbyttet er 1 000 kr, og Sverige trekker 150 kr i kildeskatt.
const MEGLER: &str = "dato;type;verdipapir;isin;antall;belop
2026-02-02;innskudd;;;;50000
2026-02-03;kjop;Volvo B;SE0000115446;100;25000
2026-04-10;utbytte;Volvo B;SE0000115446;;1000
2026-04-10;kildeskatt;Volvo B;SE0000115446;;150
";

type Svarene<'a> = &'a [(&'a str, &'a str, &'a [(&'a str, &'a str)])];

/// 27 100 kr står igjen hos megleren. Andelene er verdt 19 000 kr og aksjene 3 500 kr 31.12.
fn grunnlag(aar: i32, selskap: &str, bank: &str, megler: &str, fjor: Option<&str>) -> Grunnlag {
    Grunnlag { aar, selskap: Selskap::les(selskap).unwrap(), bank: v::les_bankeksport(bank, aar).unwrap(), fjor_md: fjor.map(str::to_string), svar: Svarliste::default(), megler: Some(les_megler(megler, aar).unwrap()) }
}

/// Svarer på hvert spørsmål etter id-en, til veiviseren er ferdig, mangler et svar eller avviser et.
fn kjor(g: &mut Grunnlag, svar: Svarene) -> v::Veiviser {
    let mut forrige = String::new();
    loop {
        let vv = v::kjor(g).unwrap();
        let Some(s) = vv.neste.as_ref().filter(|s| s.feil.is_none()) else { return vv };
        let Some((_, valg, felt)) = svar.iter().find(|(id, _, _)| s.id == *id) else { return vv };
        // Et svar veiviseren ikke tar imot, stilles på nytt: da er det ikke mer å svare.
        if forrige == s.id {
            return vv;
        }
        forrige.clone_from(&s.id);
        g.svar.legg_til(Svar::ny(s, valg, felt));
    }
}

fn ferdig(vv: &v::Veiviser) -> &str {
    assert!(vv.utenfor.is_none(), "{:?}", vv.utenfor);
    assert!(vv.neste.is_none(), "venter på {:?}", vv.neste.as_ref().map(|s| (&s.id, &s.feil)));
    vv.regnskap_md.as_deref().expect("regnskapet er skrevet")
}

fn rad(md: &str, start: &str) -> String {
    md.lines().find(|l| l.starts_with(&format!("| {start}"))).unwrap_or_else(|| panic!("mangler raden {start}:\n{md}")).to_string()
}


/// 25 850 kr står igjen hos megleren, og aksjene er verdt 26 000 kr 31.12.
const SVAR: Svarene = &[
    ("fremfoert", "ingen", &[]),
    ("fjor", "ingen", &[]),
    ("kontoer", "nei", &[]),
    ("utenfor_ekorn", "nei", &[]), ("verdifall", "ja", &[]),
    ("megler_papirer", "fond", &[(VOLVO, "aksje")]),
    ("megler_saldo", "oppgi", &[("belop", "25850")]),
    ("markedsverdi", "oppgi", &[(VOLVO, "26000")]),
    ("saldo", "oppgi", &[("belop", "49700")]),
    ("ubetalte", "ingen", &[]),
    ("utbytte", "ingen", &[]),
];

fn linjer(rader: &[&str]) -> String {
    format!("dato;type;verdipapir;isin;antall;belop\n{}\n", rader.join("\n"))
}

#[test]
fn fila_tar_aksjer_i_andre_eos_land_og_stopper_paa_resten() {
    let l = les_megler(MEGLER, 2026).unwrap();
    assert_eq!(l.iter().map(|x| x.isin.as_str()).collect::<Vec<_>>(), ["", VOLVO, VOLVO, VOLVO]);
    // USA er utenfor EØS, og Irland er ikke blant landene Ekorn fører.
    for isin in ["US0378331005", "IE00B4BNMY34"] {
        let feil = les_megler(&linjer(&[&format!("2026-02-03;kjop;Aksje;{isin};1;1000")]), 2026).unwrap_err();
        assert!(feil.contains(&isin[..2]) && feil.contains("Sverige"), "{feil}");
    }
}

#[test]
fn kildeskatt_gjelder_et_utenlandsk_verdipapir() {
    let norsk = les_megler(&linjer(&["2026-04-10;kildeskatt;Equinor;NO0010096985;;150"]), 2026).unwrap_err();
    assert!(norsk.contains("norsk"), "{norsk}");
    let uten = les_megler(&linjer(&["2026-04-10;kildeskatt;;;;150"]), 2026).unwrap_err();
    assert!(uten.contains("ISIN"), "{uten}");
}

#[test]
fn kildeskatten_foeres_etter_utbyttet_samme_dag() {
    let snudd = MEGLER.replace("2026-04-10;utbytte;Volvo B;SE0000115446;;1000\n2026-04-10;kildeskatt;Volvo B;SE0000115446;;150\n", "2026-04-10;kildeskatt;Volvo B;SE0000115446;;150\n2026-04-10;utbytte;Volvo B;SE0000115446;;1000\n");
    assert_ne!(snudd, MEGLER);
    let mut g = grunnlag(2026, SELSKAP, BANK, &snudd, None);
    ferdig(&kjor(&mut g, SVAR));
}

/// Utbyttet står med hele beløpet, tre prosent av det er skattepliktig, og kildeskatten er
/// skattekostnad uten fradrag i norsk skatt (skatteloven § 16-20 første ledd).
#[test]
fn et_aar_med_aksjer_i_et_svensk_selskap() {
    let mut g = grunnlag(2026, SELSKAP, BANK, MEGLER, None);
    let vv = kjor(&mut g, SVAR);
    let md = ferdig(&vv);
    assert_eq!(sjekk(md, Some(&g.selskap)).unwrap().avvik, Vec::<String>::new(), "{md}");
    // Året kontrolleres også gjennom TLC (tests/test_tla_sjekk.py).
    let fixtur = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/regnskap/regnskap.kildeskatt.2026.md");
    if std::env::var("EKORN_SKRIV_FIXTUR").is_ok() {
        std::fs::write(fixtur, md).unwrap();
    }
    assert!(std::fs::read_to_string(fixtur).is_ok_and(|f| f == md), "tests/fixtures/regnskap/regnskap.kildeskatt.2026.md er ikke lenger det veiviseren skriver. Skriv det på nytt med EKORN_SKRIV_FIXTUR=1.");
    assert!(rad(md, "Utbytte fra andre aksjer").contains("1 000"), "{md}");
    // Resultat før skatt er 1 000 - 300 = 700. Skattepliktig: 30 - 300 = -270, så ingen norsk skatt.
    assert!(rad(md, "Skattekostnad").contains("| 150 "), "{md}");
    assert!(rad(md, "Kildeskatt på utbytte fra utlandet").contains("150"), "{md}");
    assert!(rad(md, "Beregnet skatt").contains("| 0 "), "{md}");
    assert!(rad(md, "**Årsresultat**").contains("550"), "{md}");
    assert!(md.lines().any(|l| l.contains("Kildeskatt Volvo B (SE0000115446)") && l.contains("Kildeskatt på utbytte fra utlandet")), "{md}");
    assert!(md.contains("Sverige"), "{md}");
    assert!(rad(md, "Innskudd hos megler").contains("25 850"), "{md}");
}

#[test]
fn et_utenlandsk_verdipapir_maa_bekreftes_for_seg() {
    let svar: Vec<_> = SVAR.iter().map(|s| if s.0 == "megler_papirer" { ("megler_papirer", "ja", &[][..]) } else { *s }).collect();
    let mut g = grunnlag(2026, SELSKAP, BANK, MEGLER, None);
    let vv = kjor(&mut g, &svar);
    let s = vv.neste.as_ref().expect("spørsmålet stilles på nytt");
    assert_eq!(s.id, "megler_papirer");
    assert!(s.feil.as_deref().is_some_and(|f| f.contains("Volvo B") && f.contains("Sverige")), "{:?}", s.feil);
    // Et utenlandsk verdipapir kan ikke være et norsk aksjefond.
    let svar: Vec<_> = SVAR.iter().map(|s| if s.0 == "megler_papirer" { ("megler_papirer", "fond", &[(VOLVO, "fond")][..]) } else { *s }).collect();
    let mut g = grunnlag(2026, SELSKAP, BANK, MEGLER, None);
    let vv = kjor(&mut g, &svar);
    let s = vv.neste.as_ref().expect("spørsmålet stilles på nytt");
    assert_eq!(s.id, "megler_papirer");
    assert!(s.feil.as_deref().is_some_and(|f| f.contains("utenlandsk") && f.contains("Sverige")), "{:?}", s.feil);
}

#[test]
fn kildeskatt_over_utbyttet_stopper_med_en_melding() {
    let mye = MEGLER.replace(";;150\n", ";;1500\n");
    let mut g = grunnlag(2026, SELSKAP, BANK, &mye, None);
    let feil = v::kjor(&g).err().or_else(|| { let vv = kjor(&mut g, SVAR); vv.utenfor.clone().or_else(|| vv.neste.as_ref().and_then(|s| s.feil.clone())) }).expect("året stopper");
    assert!(feil.contains("ildeskatt"), "{feil}");
}

/// Innsendingen: skattekostnaden er kildeskatten, den legges til i skattemeldingen, og
/// aksjene teller med markedsverdien i formuen bak aksjene i selskapet.
#[test]
fn innsendingen_for_et_aar_med_kildeskatt() {
    use ekorn_core::dokumenter::{self as d, ConfigInn};
    use ekorn_core::innsending::skattemelding::{self as sm, Skjema};
    let mut g = grunnlag(2026, SELSKAP, BANK, MEGLER, None);
    let md = ferdig(&kjor(&mut g, SVAR)).to_string();
    let config = d::config(&md, SELSKAP, &ConfigInn { formuesverdi_aksjer: Some(0), ..Default::default() }).unwrap();
    for linje in ["\n  skattekostnad: 150\n", "  utbytte_fra_andre_aksjer: 1000\n", "      markedsbaserte_aksjer: 25000\n", "  markedsverdi_boersnoterte_aksjer: 26000\n"] {
        assert!(config.contains(linje), "mangler {linje:?} i\n{config}");
    }
    let b = sm::bygg_etter(Skjema::Aar2026, &config, 123_456, None, false).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!((b.beregning.skattepliktig_inntekt_brutto, b.beregning.nytt_underskudd, b.beregning.beregnet_skatt), (-270.0, 270.0, 0.0));
    assert_eq!(b.formue, Some((26_000 + 49_700 + 25_850, 0)));
    let ns = &b.naeringsspesifikasjon;
    assert!(ns.contains("positivSkattekostnad"), "{ns}");
}
