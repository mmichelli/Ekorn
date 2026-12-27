//! Utbytte en eierpost har vedtatt, men ikke betalt per 31.12: inntekt i vedtaksåret og en
//! fordring. Betalingen året etter er ikke en ny inntekt. Tallene er syntetiske.

use ekorn_core::spor::{sjekk, Selskap};
use ekorn_core::veiviser::{self as v, Grunnlag, Svar, Svarliste};

/// Selskapet eier 10 % av Fjordheim Teknologi AS, til kostpris 50 000 kr.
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
  annen_egenkapital: 70000
eierposter:
  - selskap: "Fjordheim Teknologi AS"
    org_nummer: "987654321"
    eierandel_prosent: 10
    kostpris: 50000
"#;

const BANK_2026: &str = "dato,beskrivelse,belop\n2026-03-31,Gebyr nettbank,-900\n";

type Svarene<'a> = &'a [(&'a str, &'a str, &'a [(&'a str, &'a str)])];

fn grunnlag(aar: i32, selskap: &str, bank: &str, fjor: Option<&str>) -> Grunnlag {
    Grunnlag { aar, selskap: Selskap::les(selskap).unwrap(), bank: v::les_bankeksport(bank, aar).unwrap(), fjor_md: fjor.map(str::to_string), svar: Svarliste::default(), megler: None }
}

/// Svarer på hvert spørsmål etter id-en, til veiviseren er ferdig, mangler et svar eller avviser et.
/// Et annet selskap i konsernet gir oversikten over rentene, når testen ikke sier noe annet.
const RENTEBEGRENSNING: (&str, &str, &[(&str, &str)]) = ("rentebegrensning", "annet", &[("navn", "Konsernregnskap AS"), ("org_nummer", "911111128")]);

fn kjor(g: &mut Grunnlag, svar: Svarene) -> v::Veiviser {
    let mut forrige = String::new();
    loop {
        let vv = v::kjor(g).unwrap();
        let Some(s) = vv.neste.as_ref().filter(|s| s.feil.is_none()) else { return vv };
        let Some((_, valg, felt)) = svar.iter().find(|(id, _, _)| s.id == *id).or((s.id == RENTEBEGRENSNING.0).then_some(&RENTEBEGRENSNING)) else { return vv };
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

/// Fjordheim vedtok 20 000 kr i utbytte til selskapet i 2026, betalt i 2027.
const SVAR_2026: Svarene = &[
    ("fremfoert", "ingen", &[]),
    ("fjor", "ingen", &[]),
    ("kontoer", "nei", &[]),
    ("utenfor_ekorn", "utbytte_til_gode", &[("post0", "20000")]), ("verdifall", "ja", &[]),
    ("saldo", "oppgi", &[("belop", "49100")]),
    ("ubetalte", "ingen", &[]),
    ("utbytte", "ingen", &[]),
];

fn aaret_2026() -> String {
    let mut g = grunnlag(2026, SELSKAP, BANK_2026, None);
    let vv = kjor(&mut g, SVAR_2026);
    ferdig(&vv).to_string()
}

#[test]
fn utbytte_til_gode_er_inntekt_i_aaret_det_ble_vedtatt() {
    let md = aaret_2026();
    let selskap = Selskap::les(SELSKAP).unwrap();
    assert_eq!(sjekk(&md, Some(&selskap)).unwrap().avvik, Vec::<String>::new(), "{md}");
    assert!(rad(&md, "Utbytte fra andre aksjer").contains("20 000"), "{md}");
    assert!(rad(&md, "Kortsiktige fordringer").contains("20 000"), "{md}");
    assert!(rad(&md, "Bankinnskudd").contains("49 100"), "{md}");
    // Tre prosent av utbyttet er skattepliktig, men gebyret på 900 kr er større: ingen skatt.
    assert!(rad(&md, "Skattepliktig del av utbyttet").contains("600"), "{md}");
    assert!(md.contains("## Fordringer"), "{md}");
    assert!(rad(&md, "Vedtatt og ikke betalt 31.12: Fjordheim Teknologi AS (eierandel 10 %)").contains("20 000"), "{md}");
    assert!(rad(&md, "**Utbytte til gode 31.12**").contains("20 000"), "{md}");
}

#[test]
fn protokollen_fra_selskapet_som_delte_ut_er_paakrevd_bilag() {
    let mut g = grunnlag(2026, SELSKAP, BANK_2026, None);
    let vv = kjor(&mut g, SVAR_2026);
    let krav = vv.bilag.iter().find(|b| b.id == "utbytte-til-gode-1").expect("bilagskravet");
    assert!(krav.paakrevd && krav.dokument.contains("Fjordheim Teknologi AS"), "{:?}", krav.dokument);
}

#[test]
fn uten_utbytte_til_gode_staar_det_ingen_fordring() {
    let svar: Vec<_> = SVAR_2026.iter().map(|s| if s.0 == "utenfor_ekorn" { ("utenfor_ekorn", "nei", &[][..]) } else { *s }).collect();
    let mut g = grunnlag(2026, SELSKAP, BANK_2026, None);
    let vv = kjor(&mut g, &svar);
    let md = ferdig(&vv);
    assert!(!md.contains("## Fordringer"), "{md}");
    assert!(rad(md, "Kortsiktige fordringer").contains("| 0 |"), "{md}");
}

#[test]
fn et_svar_uten_beloep_tas_ikke_imot() {
    let svar: Vec<_> = SVAR_2026.iter().map(|s| if s.0 == "utenfor_ekorn" { ("utenfor_ekorn", "utbytte_til_gode", &[("post0", "0")][..]) } else { *s }).collect();
    let mut g = grunnlag(2026, SELSKAP, BANK_2026, None);
    let vv = kjor(&mut g, &svar);
    let s = vv.neste.as_ref().expect("spørsmålet stilles på nytt");
    assert_eq!(s.id, "utenfor_ekorn");
    assert!(s.feil.as_deref().is_some_and(|f| f.contains("over 0")), "{:?}", s.feil);
}

const SVAR_2027: Svarene = &[
    ("fremfoert", "ingen", &[]),
    ("kontoer", "nei", &[]),
    ("utenfor_ekorn", "nei", &[]), ("verdifall", "ja", &[]),
    ("saldo", "oppgi", &[("belop", "68800")]),
    ("ubetalte", "ingen", &[]),
    ("utbytte", "ingen", &[]),
];

/// Pengene kommer i 2027. Ekorn spør, også når teksten sier utbytte og navngir eierposten.
#[test]
fn betalingen_aaret_etter_er_ikke_en_ny_inntekt() {
    let fjor = aaret_2026();
    let bank = "dato,beskrivelse,belop\n2027-02-10,Utbytte Fjordheim Teknologi AS,20000\n2027-03-31,Gebyr nettbank,-300\n";
    let mut g = grunnlag(2027, SELSKAP, bank, Some(&fjor));
    let vv = kjor(&mut g, SVAR_2027);
    let s = vv.neste.as_ref().expect("Ekorn spør om innbetalingen");
    assert!(s.valg.iter().any(|v| v.id == "til_gode"), "{:?}", s.valg.iter().map(|v| &v.id).collect::<Vec<_>>());
    assert!(s.hjelp.iter().any(|h| h.contains("20 000 kr i utbytte til gode")), "{:?}", s.hjelp);
    let id = s.id.clone();
    let mut svar = SVAR_2027.to_vec();
    svar.push((&id, "til_gode", &[]));
    let vv = kjor(&mut g, &svar);
    let md = ferdig(&vv);
    let selskap = Selskap::les(SELSKAP).unwrap();
    assert_eq!(sjekk(md, Some(&selskap)).unwrap().avvik, Vec::<String>::new(), "{md}");
    assert!(rad(md, "Utbytte fra andre aksjer").contains("| 0 | 20 000 |"), "{md}");
    assert!(rad(md, "Kortsiktige fordringer").contains("| 0 | 20 000 |"), "{md}");
    assert!(rad(md, "Bankinnskudd").contains("68 800"), "{md}");
    assert!(rad(md, "Betalt inn i året").contains("20 000"), "{md}");
    assert!(md.contains("Utbytte selskapet hadde til gode"), "{md}");
}

/// Kommer det mer enn selskapet har til gode, kan ikke hele beløpet være den betalingen.
#[test]
fn en_innbetaling_over_fordringen_stopper_med_tallene() {
    let fjor = aaret_2026();
    let bank = "dato,beskrivelse,belop\n2027-02-10,Utbytte Fjordheim Teknologi AS,25000\n";
    let mut g = grunnlag(2027, SELSKAP, bank, Some(&fjor));
    let vv = kjor(&mut g, SVAR_2027);
    let s = vv.neste.as_ref().expect("Ekorn spør om innbetalingen");
    let sperret = s.valg.iter().find(|v| v.id == "til_gode").and_then(|v| v.sperret.clone()).expect("valget er sperret");
    assert!(sperret.contains("20 000") && sperret.contains("25 000"), "{sperret}");
}

/// Står utbyttet ubetalt også ved neste årsskifte, blir fordringen stående, med en merknad.
#[test]
fn en_fordring_som_ikke_betales_blir_staaende_med_en_merknad() {
    let fjor = aaret_2026();
    let bank = "dato,beskrivelse,belop\n2027-03-31,Gebyr nettbank,-300\n";
    let svar: Vec<_> = SVAR_2027.iter().map(|s| if s.0 == "saldo" { ("saldo", "oppgi", &[("belop", "48800")][..]) } else { *s }).collect();
    let mut g = grunnlag(2027, SELSKAP, bank, Some(&fjor));
    let vv = kjor(&mut g, &svar);
    let md = ferdig(&vv);
    assert!(rad(md, "Kortsiktige fordringer").contains("| 20 000 | 20 000 |"), "{md}");
    assert!(md.contains("fortsatt 20 000 kr i utbytte til gode"), "{md}");
}

/// Første året i Ekorn: utbyttet selskapet hadde til gode 01.01 står i selskap.yaml.
#[test]
fn utbytte_til_gode_i_aapningsbalansen() {
    let selskap = SELSKAP.replace("  annen_egenkapital: 70000\n", "  annen_egenkapital: 90000\n  utbytte_til_gode: 20000\n");
    let bank = "dato,beskrivelse,belop\n2026-02-10,Utbytte Fjordheim Teknologi AS,20000\n";
    let mut g = grunnlag(2026, &selskap, bank, None);
    let svar: Vec<_> = SVAR_2026.iter().map(|s| match s.0 { "saldo" => ("saldo", "oppgi", &[("belop", "70000")][..]), "utenfor_ekorn" => ("utenfor_ekorn", "nei", &[][..]), _ => *s }).collect();
    let vv = kjor(&mut g, &svar);
    let id = vv.neste.as_ref().expect("Ekorn spør om innbetalingen").id.clone();
    let mut svar = svar.clone();
    svar.push((&id, "til_gode", &[]));
    let vv = kjor(&mut g, &svar);
    let md = ferdig(&vv);
    assert_eq!(sjekk(md, Some(&Selskap::les(&selskap).unwrap())).unwrap().avvik, Vec::<String>::new(), "{md}");
    assert!(rad(md, "Utbytte fra andre aksjer").contains("| 0 |"), "{md}");
    assert!(rad(md, "Utbytte til gode 01.01").contains("20 000"), "{md}");
}

/// Fullt fritak (eierandel over 90 %) krever konsern 31.12. Er et datterselskap solgt i året,
/// avgjør ikke Ekorn det for et utbytte som ikke er betalt.
#[test]
fn utbytte_til_gode_fra_et_konsernselskap_stopper_naar_et_datterselskap_er_solgt() {
    let selskap = SELSKAP.replace("    eierandel_prosent: 10\n", "    eierandel_prosent: 100\n    solgt_aar: 2026\n");
    let bank = "dato,beskrivelse,belop\n2026-06-01,Salg aksjer Fjordheim Teknologi AS,60000\n";
    let mut g = grunnlag(2026, &selskap, bank, None);
    let vv = kjor(&mut g, SVAR_2026);
    let id = vv.neste.as_ref().expect("Ekorn spør om salget").id.clone();
    let mut svar = SVAR_2026.to_vec();
    svar.push((&id, "salg", &[("slag", "datter"), ("kostpris", "50000")]));
    let vv = kjor(&mut g, &svar);
    let s = vv.neste.as_ref().expect("spørsmålet stilles på nytt");
    assert_eq!(s.id, "utenfor_ekorn", "{:?}", s.feil);
    assert!(s.feil.as_deref().is_some_and(|f| f.contains("eierandelen 31.12")), "{:?}", s.feil);
}

/// Et utbytte til gode fra et heleid datterselskap er helt fritatt, og står på linjen for
/// datterselskap.
#[test]
fn utbytte_til_gode_fra_et_heleid_datterselskap_er_helt_fritatt() {
    let selskap = SELSKAP.replace("    eierandel_prosent: 10\n", "    eierandel_prosent: 100\n");
    let mut g = grunnlag(2026, &selskap, BANK_2026, None);
    let vv = kjor(&mut g, SVAR_2026);
    let md = ferdig(&vv);
    assert_eq!(sjekk(md, Some(&Selskap::les(&selskap).unwrap())).unwrap().avvik, Vec::<String>::new(), "{md}");
    assert!(rad(md, "Utbytte fra datterselskap og tilknyttet selskap").contains("20 000"), "{md}");
    assert!(rad(md, "Skattepliktig del av utbyttet").contains("| 0 |"), "{md}");
    assert!(rad(md, "Vedtatt og ikke betalt 31.12: Fjordheim Teknologi AS (eierandel 100 %)").contains("20 000"), "{md}");
}

/// Året etter: utbyttet fra 2026 kommer inn, og Fjordheim vedtar 15 000 kr til som ikke er
/// betalt 31.12.2027. Året kontrolleres også gjennom TLC (tests/test_tla_sjekk.py).
#[test]
fn aaret_etter_med_innbetaling_og_nytt_utbytte_til_gode() {
    let fjor = aaret_2026();
    let bank = "dato,beskrivelse,belop\n2027-02-10,Utbytte Fjordheim Teknologi AS,20000\n2027-03-31,Gebyr nettbank,-900\n";
    let mut g = grunnlag(2027, SELSKAP, bank, Some(&fjor));
    let mut svar: Vec<_> = SVAR_2027.iter().map(|s| match s.0 { "saldo" => ("saldo", "oppgi", &[("belop", "68200")][..]), "utenfor_ekorn" => ("utenfor_ekorn", "utbytte_til_gode", &[("post0", "15000")][..]), _ => *s }).collect();
    let vv = kjor(&mut g, &svar);
    let id = vv.neste.as_ref().expect("Ekorn spør om innbetalingen").id.clone();
    svar.push((&id, "til_gode", &[]));
    let vv = kjor(&mut g, &svar);
    let md = ferdig(&vv);
    assert_eq!(sjekk(md, Some(&g.selskap)).unwrap().avvik, Vec::<String>::new(), "{md}");
    let fixtur = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/regnskap/regnskap.fordring.2027.md");
    if std::env::var("EKORN_SKRIV_FIXTUR").is_ok() {
        std::fs::write(fixtur, md).unwrap();
    }
    assert!(std::fs::read_to_string(fixtur).is_ok_and(|f| f == md), "tests/fixtures/regnskap/regnskap.fordring.2027.md er ikke lenger det veiviseren skriver. Skriv det på nytt med EKORN_SKRIV_FIXTUR=1.");
    // Bare det nye utbyttet er inntekt i 2027.
    assert!(rad(md, "Utbytte fra andre aksjer").contains("| 15 000 | 20 000 |"), "{md}");
    assert!(rad(md, "Kortsiktige fordringer").contains("| 15 000 | 20 000 |"), "{md}");
    assert!(rad(md, "Utbytte til gode 01.01").contains("20 000"), "{md}");
    assert!(rad(md, "Betalt inn i året").contains("20 000"), "{md}");
    assert!(rad(md, "**Utbytte til gode 31.12**").contains("15 000"), "{md}");
}

/// Selskapet kan ha vedtatt et eget utbytte som ikke er betalt ut, og samtidig ha et utbytte
/// til gode. Begge oppgis i det samme svaret.
#[test]
fn eget_ubetalt_utbytte_og_utbytte_til_gode_i_samme_svar() {
    let eget: &[(&str, &str)] = &[("belop", "10000"), ("vedtaksdato", "2026-11-20"), ("slag", "tillegg"), ("fjor_godkjent", "2026-06-01"), ("betalingsdag", "2027-02-01"), ("post0", "20000")];
    let svar: Vec<_> = SVAR_2026.iter().map(|s| if s.0 == "utenfor_ekorn" { ("utenfor_ekorn", "utbytte_ubetalt", eget) } else { *s }).collect();
    let mut g = grunnlag(2026, SELSKAP, BANK_2026, None);
    let vv = kjor(&mut g, &svar);
    let md = ferdig(&vv);
    assert_eq!(sjekk(md, Some(&g.selskap)).unwrap().avvik, Vec::<String>::new(), "{md}");
    assert!(rad(md, "Utbytte vedtatt i året, ikke betalt per 31.12").contains("10 000"), "{md}");
    assert!(rad(md, "Kortsiktige fordringer").contains("20 000"), "{md}");
    assert!(rad(md, "Utbytte fra andre aksjer").contains("20 000"), "{md}");
    // Uten beløpet for eierposten er det bare selskapets eget utbytte.
    let uten: Vec<_> = svar.iter().map(|s| if s.0 == "utenfor_ekorn" { ("utenfor_ekorn", "utbytte_ubetalt", &eget[..5]) } else { *s }).collect();
    let mut g = grunnlag(2026, SELSKAP, BANK_2026, None);
    let vv = kjor(&mut g, &uten);
    let md = ferdig(&vv);
    assert!(rad(md, "Kortsiktige fordringer").contains("| 0 |") && !md.contains("## Fordringer"), "{md}");
}

/// Uten eierandelen kan ikke utbyttet føres: den avgjør linja i resultatet og skatten.
/// Veiviseren stopper før spørsmålene.
#[test]
fn en_eierpost_uten_eierandel_stopper_foer_spoersmaalene() {
    let selskap = SELSKAP.replace("    eierandel_prosent: 10\n", "");
    let g = grunnlag(2026, &selskap, BANK_2026, None);
    let feil = v::kjor(&g).err().expect("veiviseren stopper");
    assert!(feil.contains("eierandel_prosent"), "{feil}");
}

/// Eierandelen i tallgrunnlaget er den utbyttet kom fra, også når utbyttet ikke er betalt:
/// et heleid datterselskap uten utbytte i året skal ikke gjøre utbyttet fra en eierpost på
/// 30 % helt fritatt i skattemeldingen.
#[test]
fn utbytte_til_gode_fra_en_mindre_eierpost_faar_sjablonen_i_tallgrunnlaget() {
    use ekorn_core::dokumenter::{self as d, ConfigInn};
    use ekorn_core::innsending::{config, skatt};
    let selskap = SELSKAP.replace("    eierandel_prosent: 10\n    kostpris: 50000\n", "    eierandel_prosent: 30\n    kostpris: 50000\n  - selskap: \"Alfa AS\"\n    org_nummer: \"912345678\"\n    eierandel_prosent: 100\n    kostpris: 20000\n").replace("annen_egenkapital: 70000", "annen_egenkapital: 90000");
    let bank = "dato,beskrivelse,belop\n2026-03-31,Gebyr nettbank,-900\n2026-06-30,Renter,5000\n";
    let mut g = grunnlag(2026, &selskap, bank, None);
    let mut svar = SVAR_2026.to_vec();
    svar[3] = ("utenfor_ekorn", "utbytte_til_gode", &[("post0", "20000"), ("post1", "0")]);
    svar[5] = ("saldo", "oppgi", &[("belop", "54100")]);
    let vv = kjor(&mut g, &svar);
    let md = ferdig(&vv);
    assert!(rad(md, "Skattepliktig del av utbyttet").contains("600"), "{md}");
    assert!(rad(md, "Skattekostnad").contains("1 034"), "{md}");
    let yaml = d::config(md, &selskap, &ConfigInn { formuesverdi_aksjer: Some(70_000), ..Default::default() }).unwrap();
    let (r, konfig) = config::les_skattemelding(&config::les_raa(&yaml).unwrap()).unwrap();
    let b = skatt::beregn_skatt(&r.resultat, &konfig);
    assert_eq!((b.skattepliktig_utbytte, b.beregnet_skatt), (600.0, 1_034.0), "{yaml}");
}
