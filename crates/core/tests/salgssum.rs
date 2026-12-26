//! Aksjer som er solgt uten at hele salgssummen er betalt per 31.12: salget føres det året
//! aksjene ble solgt, og det kjøperen skylder, er en fordring. Betalingen året etter er ikke
//! en ny inntekt. Tallene er syntetiske.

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

/// Svarer på hvert spørsmål til veiviseren er ferdig, mangler et svar eller avviser et. Et
/// spørsmål om en banklinje kjennes igjen på en bit av teksten i banken.
fn kjor(g: &mut Grunnlag, svar: Svarene, linjer: Svarene) -> v::Veiviser {
    let mut forrige = String::new();
    loop {
        let vv = v::kjor(g).unwrap();
        let Some(s) = vv.neste.as_ref().filter(|s| s.feil.is_none()) else { return vv };
        let funnet = if s.id.starts_with("linje-") { linjer.iter().find(|(bit, _, _)| s.tekst.contains(bit)) } else { svar.iter().find(|(id, _, _)| s.id == *id) };
        let Some((_, valg, felt)) = funnet else { return vv };
        if forrige == s.id {
            return vv;
        }
        forrige.clone_from(&s.id);
        g.svar.legg_til(Svar::ny(s, valg, felt));
    }
}

fn ferdig(vv: &v::Veiviser) -> &str {
    assert!(vv.utenfor.is_none(), "{:?}", vv.utenfor);
    assert!(vv.neste.is_none(), "venter på {:?}", vv.neste.as_ref().map(|s| (&s.id, &s.tekst, &s.feil)));
    vv.regnskap_md.as_deref().expect("regnskapet er skrevet")
}

fn rad(md: &str, start: &str) -> String {
    md.lines().find(|l| l.starts_with(&format!("| {start}"))).unwrap_or_else(|| panic!("mangler raden {start}:\n{md}")).to_string()
}

fn med<'a>(svar: Svarene<'a>, id: &'a str, valg: &'a str, felt: &'a [(&'a str, &'a str)]) -> Vec<(&'a str, &'a str, &'a [(&'a str, &'a str)])> {
    svar.iter().map(|s| if s.0 == id { (id, valg, felt) } else { *s }).collect()
}

/// Aksjene i Fjordheim ble solgt i desember 2026 for 80 000 kr. Kjøperen betalte i januar 2027.
const SVAR_2026: Svarene = &[
    ("fremfoert", "ingen", &[]),
    ("fjor", "ingen", &[]),
    ("kontoer", "nei", &[]),
    ("utenfor_ekorn", "salg_ubetalt", &[("solgt", "0"), ("kostpris", "50000"), ("salgssum", "80000")]), ("verdifall", "ja", &[]),
    ("salgssum", "ok", &[]),
    ("saldo", "oppgi", &[("belop", "49100")]),
    ("ubetalte", "ingen", &[]),
    ("utbytte", "ingen", &[]),
];

fn aaret_2026() -> String {
    let mut g = grunnlag(2026, SELSKAP, BANK_2026, None);
    let vv = kjor(&mut g, SVAR_2026, &[]);
    ferdig(&vv).to_string()
}

#[test]
fn et_salg_uten_betaling_foeres_i_salgsaaret() {
    let md = aaret_2026();
    let selskap = Selskap::les(SELSKAP).unwrap();
    assert_eq!(sjekk(&md, Some(&selskap)).unwrap().avvik, Vec::<String>::new(), "{md}");
    // Den formelle modellen kontrollerer det samme året (tests/test_tla_sjekk.py).
    let fixtur = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/regnskap/regnskap.salgssum.2026.md");
    if std::env::var("EKORN_SKRIV_FIXTUR").is_ok() {
        std::fs::write(fixtur, &md).unwrap();
    }
    assert!(std::fs::read_to_string(fixtur).is_ok_and(|f| f == md), "tests/fixtures/regnskap/regnskap.salgssum.2026.md er ikke lenger det veiviseren skriver. Skriv det på nytt med EKORN_SKRIV_FIXTUR=1.");
    assert!(rad(&md, "Gevinst ved realisasjon av aksjer").contains("30 000"), "{md}");
    assert!(rad(&md, "Kortsiktige fordringer").contains("80 000"), "{md}");
    assert!(rad(&md, "Andre aksjer").contains("| 0 |"), "{md}");
    assert!(rad(&md, "Bankinnskudd").contains("49 100"), "{md}");
    // Gevinsten er skattefri etter fritaksmetoden.
    assert!(rad(&md, "Skattekostnad").contains("| 0 |"), "{md}");
    assert!(md.contains("## Fordringer"), "{md}");
    assert!(rad(&md, "Solgt og ikke betalt 31.12: Fjordheim Teknologi AS (andre aksjer, kostpris 50000)").contains("80 000"), "{md}");
    assert!(rad(&md, "**Salgssum til gode 31.12**").contains("80 000"), "{md}");
    // Uten utbytte til gode står ikke de radene der.
    assert!(!md.contains("Utbytte til gode"), "{md}");
}

#[test]
fn salgsavtalen_er_paakrevd_bilag() {
    let mut g = grunnlag(2026, SELSKAP, BANK_2026, None);
    let vv = kjor(&mut g, SVAR_2026, &[]);
    let krav = vv.bilag.iter().find(|b| b.id == "salg-ubetalt-avtale").expect("bilagskravet");
    assert!(krav.paakrevd && krav.dokument.contains("Salgsavtale"), "{:?}", krav.dokument);
}

/// Ekorn fører bare en salgssum som forfaller innen ett år, uten renter, fra en kjøper som
/// ikke er aksjonær eller aksjonærens nærstående. Resten stopper året.
#[test]
fn salgssum_til_gode_utenfor_det_ekorn_foerer_stopper_aaret() {
    for valg in ["naerstaaende", "langsiktig", "betinget", "tap"] {
        let svar = med(SVAR_2026, "salgssum", valg, &[]);
        let mut g = grunnlag(2026, SELSKAP, BANK_2026, None);
        let vv = kjor(&mut g, &svar, &[]);
        assert!(vv.utenfor.is_some(), "{valg} skal stoppe året");
        assert!(vv.regnskap_md.is_none(), "{valg}");
    }
    // Svaret om kjøperen viser til loven.
    let svar = med(SVAR_2026, "salgssum", "naerstaaende", &[]);
    let mut g = grunnlag(2026, SELSKAP, BANK_2026, None);
    let hva = kjor(&mut g, &svar, &[]).utenfor.unwrap();
    assert!(hva.contains("aksjeloven § 8-7") && hva.contains("skatteloven § 10-11"), "{hva}");
}

#[test]
fn et_svar_uten_salgssum_eller_kostpris_tas_ikke_imot() {
    for felt in [&[("solgt", "0"), ("kostpris", "50000"), ("salgssum", "0")][..], &[("solgt", "0"), ("kostpris", "0"), ("salgssum", "80000")][..]] {
        let svar = med(SVAR_2026, "utenfor_ekorn", "salg_ubetalt", felt);
        let mut g = grunnlag(2026, SELSKAP, BANK_2026, None);
        let vv = kjor(&mut g, &svar, &[]);
        let s = vv.neste.as_ref().expect("spørsmålet stilles på nytt");
        assert_eq!(s.id, "utenfor_ekorn");
        assert!(s.feil.is_some(), "{felt:?}");
    }
    // Kostprisen kan ikke være større enn det som står på linjen i balansen.
    let svar = med(SVAR_2026, "utenfor_ekorn", "salg_ubetalt", &[("solgt", "0"), ("kostpris", "60000"), ("salgssum", "80000")]);
    let mut g = grunnlag(2026, SELSKAP, BANK_2026, None);
    let vv = kjor(&mut g, &svar, &[]);
    let s = vv.neste.as_ref().expect("spørsmålet stilles på nytt");
    assert!(s.feil.as_deref().is_some_and(|f| f.contains("50 000")), "{:?}", s.feil);
}

const SVAR_2027: Svarene = &[
    ("fremfoert", "ingen", &[]),
    ("kontoer", "nei", &[]),
    ("utenfor_ekorn", "nei", &[]), ("verdifall", "ja", &[]),
    ("saldo", "oppgi", &[("belop", "128200")]),
    ("ubetalte", "ingen", &[]),
    ("utbytte", "ingen", &[]),
];

const SELSKAP_2027: fn() -> String = || SELSKAP.replace("    kostpris: 50000\n", "    kostpris: 50000\n    solgt_aar: 2026\n");

/// Pengene kommer i 2027: fordringen går ned, og det er ikke en ny gevinst. Året kontrolleres
/// også gjennom TLC (tests/test_tla_sjekk.py).
#[test]
fn betalingen_aaret_etter_er_ikke_en_ny_gevinst() {
    let fjor = aaret_2026();
    let selskap = SELSKAP_2027();
    let bank = "dato,beskrivelse,belop\n2027-01-20,Oppgjør aksjer Fjordheim Teknologi AS,80000\n2027-03-31,Gebyr nettbank,-900\n";
    let mut g = grunnlag(2027, &selskap, bank, Some(&fjor));
    let vv = kjor(&mut g, SVAR_2027, &[]);
    let s = vv.neste.as_ref().expect("Ekorn spør om innbetalingen");
    assert!(s.valg.iter().any(|v| v.id == "salgssum_inn"), "{:?}", s.valg.iter().map(|v| &v.id).collect::<Vec<_>>());
    assert!(s.hjelp.iter().any(|h| h.contains("80 000 kr til gode for aksjer")), "{:?}", s.hjelp);
    let vv = kjor(&mut g, SVAR_2027, &[("Oppgjør aksjer", "salgssum_inn", &[])]);
    let md = ferdig(&vv);
    assert_eq!(sjekk(md, Some(&g.selskap)).unwrap().avvik, Vec::<String>::new(), "{md}");
    let fixtur = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/regnskap/regnskap.salgssum.2027.md");
    if std::env::var("EKORN_SKRIV_FIXTUR").is_ok() {
        std::fs::write(fixtur, md).unwrap();
    }
    assert!(std::fs::read_to_string(fixtur).is_ok_and(|f| f == md), "tests/fixtures/regnskap/regnskap.salgssum.2027.md er ikke lenger det veiviseren skriver. Skriv det på nytt med EKORN_SKRIV_FIXTUR=1.");
    assert!(rad(md, "Gevinst ved realisasjon av aksjer").contains("| 0 | 30 000 |"), "{md}");
    assert!(rad(md, "Kortsiktige fordringer").contains("| 0 | 80 000 |"), "{md}");
    assert!(rad(md, "Bankinnskudd").contains("128 200"), "{md}");
    assert!(rad(md, "Salgssum til gode 01.01").contains("80 000"), "{md}");
    assert!(rad(md, "Salgssum betalt inn i året").contains("80 000"), "{md}");
    assert!(md.contains("Salgssum selskapet hadde til gode"), "{md}");
}

/// Kommer det mer enn selskapet har til gode, kan ikke hele beløpet være den betalingen.
#[test]
fn en_innbetaling_over_salgssummen_er_sperret_med_tallene() {
    let fjor = aaret_2026();
    let selskap = SELSKAP_2027();
    let bank = "dato,beskrivelse,belop\n2027-01-20,Oppgjør aksjer Fjordheim Teknologi AS,85000\n";
    let mut g = grunnlag(2027, &selskap, bank, Some(&fjor));
    let vv = kjor(&mut g, SVAR_2027, &[]);
    let s = vv.neste.as_ref().expect("Ekorn spør om innbetalingen");
    let sperret = s.valg.iter().find(|v| v.id == "salgssum_inn").and_then(|v| v.sperret.clone()).expect("valget er sperret");
    assert!(sperret.contains("80 000") && sperret.contains("85 000"), "{sperret}");
}

/// Står salgssummen ubetalt også ved neste årsskifte, spør Ekorn igjen om det som står til gode.
#[test]
fn en_salgssum_som_ikke_betales_gir_spoersmaalet_paa_nytt() {
    let fjor = aaret_2026();
    let selskap = SELSKAP_2027();
    let bank = "dato,beskrivelse,belop\n2027-03-31,Gebyr nettbank,-900\n";
    let svar = med(SVAR_2027, "saldo", "oppgi", &[("belop", "48200")]);
    let mut g = grunnlag(2027, &selskap, bank, Some(&fjor));
    let vv = kjor(&mut g, &svar, &[]);
    let s = vv.neste.as_ref().expect("Ekorn spør om salgssummen");
    assert_eq!(s.id, "salgssum");
    assert!(s.tekst.contains("80 000"), "{}", s.tekst);
    let mut svar = svar.clone();
    svar.push(("salgssum", "ok", &[]));
    let vv = kjor(&mut g, &svar, &[]);
    let md = ferdig(&vv);
    assert!(rad(md, "Kortsiktige fordringer").contains("| 80 000 | 80 000 |"), "{md}");
    assert_eq!(sjekk(md, Some(&g.selskap)).unwrap().avvik, Vec::<String>::new(), "{md}");
}

/// En del av salgssummen er betalt i salgsåret: banklinjen er oppgjøret, og resten oppgis der.
#[test]
fn et_salg_der_en_del_er_betalt_i_salgsaaret() {
    let bank = "dato,beskrivelse,belop\n2026-03-31,Gebyr nettbank,-900\n2026-12-15,Oppgjør aksjer Fjordheim Teknologi AS,30000\n";
    let svar = med(SVAR_2026, "utenfor_ekorn", "nei", &[]);
    let svar = med(&svar, "saldo", "oppgi", &[("belop", "79100")]);
    let linjer: Svarene = &[("Oppgjør aksjer", "salg", &[("slag", "andre"), ("kostpris", "50000"), ("til_gode", "50000")])];
    let mut g = grunnlag(2026, SELSKAP, bank, None);
    let vv = kjor(&mut g, &svar, linjer);
    let md = ferdig(&vv);
    assert_eq!(sjekk(md, Some(&g.selskap)).unwrap().avvik, Vec::<String>::new(), "{md}");
    // Hele gevinsten på 30 000 kr føres i salgsåret, på én linje.
    assert!(rad(md, "Gevinst ved realisasjon av aksjer").contains("30 000"), "{md}");
    assert!(rad(md, "Tap ved realisasjon av aksjer").contains("| 0 |"), "{md}");
    assert!(rad(md, "Kortsiktige fordringer").contains("50 000"), "{md}");
    assert!(rad(md, "Bankinnskudd").contains("79 100"), "{md}");
    assert!(md.contains("Salg av eierpost (andre aksjer, kostpris 50000, til gode 50000)"), "{md}");
    assert!(rad(md, "Til gode etter salg der en del er betalt i året").contains("50 000"), "{md}");
    assert!(rad(md, "**Salgssum til gode 31.12**").contains("50 000"), "{md}");
    // Uten noe til gode er det et vanlig salg, og spørsmålet om salgssummen stilles ikke.
    let linjer: Svarene = &[("Oppgjør aksjer", "salg", &[("slag", "andre"), ("kostpris", "50000")])];
    let mut g = grunnlag(2026, SELSKAP, bank, None);
    let vv = kjor(&mut g, &svar, linjer);
    let md = ferdig(&vv);
    assert!(rad(md, "Kortsiktige fordringer").contains("| 0 |") && !md.contains("## Fordringer"), "{md}");
    assert!(rad(md, "Tap ved realisasjon av aksjer").contains("20 000"), "{md}");
}

/// Første året i Ekorn: salgssummen selskapet hadde til gode 01.01 står i selskap.yaml.
#[test]
fn salgssum_til_gode_i_aapningsbalansen() {
    let selskap = SELSKAP.replace("  annen_egenkapital: 70000\n", "  annen_egenkapital: 100000\n  salgssum_til_gode: 80000\n").replace("    kostpris: 50000\n", "    kostpris: 50000\n    solgt_aar: 2025\n");
    let bank = "dato,beskrivelse,belop\n2026-01-20,Oppgjør aksjer Fjordheim Teknologi AS,80000\n";
    let svar = med(SVAR_2026, "utenfor_ekorn", "nei", &[]);
    let svar = med(&svar, "saldo", "oppgi", &[("belop", "130000")]);
    let mut g = grunnlag(2026, &selskap, bank, None);
    let vv = kjor(&mut g, &svar, &[("Oppgjør aksjer", "salgssum_inn", &[])]);
    let md = ferdig(&vv);
    assert_eq!(sjekk(md, Some(&g.selskap)).unwrap().avvik, Vec::<String>::new(), "{md}");
    assert!(rad(md, "Gevinst ved realisasjon av aksjer").contains("| 0 |"), "{md}");
    assert!(rad(md, "Salgssum til gode 01.01").contains("80 000"), "{md}");
    assert!(rad(md, "Kortsiktige fordringer").contains("| 0 | 80 000 |"), "{md}");
}

/// Utbytte til gode og salgssum til gode kan stå samme år: begge oppgis i det samme svaret,
/// og står hver for seg under «Fordringer».
#[test]
fn utbytte_til_gode_og_salgssum_til_gode_samme_aar() {
    let felt: &[(&str, &str)] = &[("solgt", "0"), ("kostpris", "50000"), ("salgssum", "80000"), ("post0", "20000")];
    let svar = med(SVAR_2026, "utenfor_ekorn", "salg_ubetalt", felt);
    let mut g = grunnlag(2026, SELSKAP, BANK_2026, None);
    let vv = kjor(&mut g, &svar, &[]);
    let md = ferdig(&vv);
    assert_eq!(sjekk(md, Some(&g.selskap)).unwrap().avvik, Vec::<String>::new(), "{md}");
    assert!(rad(md, "Kortsiktige fordringer").contains("100 000"), "{md}");
    assert!(rad(md, "**Utbytte til gode 31.12**").contains("20 000"), "{md}");
    assert!(rad(md, "**Salgssum til gode 31.12**").contains("80 000"), "{md}");
    assert!(rad(md, "Utbytte fra andre aksjer").contains("20 000"), "{md}");
}
