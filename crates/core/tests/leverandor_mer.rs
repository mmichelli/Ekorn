//! En regning fra i fjor som blir betalt med mer enn det som sto ubetalt. Regnskapsførerens
//! avsetning for honoraret er ofte et anslag, og fakturaen kommer på et annet beløp. Det som
//! sto ubetalt gjør opp leverandørgjelden, og resten er en kostnad i år. Tallene er syntetiske.

use ekorn_core::modell::Hendelse;
use ekorn_core::spor::{sjekk, Selskap};
use ekorn_core::veiviser::{self as v, Grunnlag, Svar, Svarliste};

/// Selskapet hadde 8 000 kr i ubetalte regninger ved inngangen til 2026.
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
  annen_egenkapital: 32000
  leverandoergjeld: 8000
eierposter:
  - selskap: "Alfa AS"
    org_nummer: "912345678"
    eierandel_prosent: 10
    kostpris: 20000
"#;

type Svarene<'a> = &'a [(&'a str, &'a str, &'a [(&'a str, &'a str)])];

/// Svarer på hvert spørsmål etter id-en, eller etter en del av tittelen (banklinjene). Hvert
/// svar brukes én gang.
fn foer(bank: &str, svar: Svarene) -> v::Veiviser {
    foer_i(SELSKAP, bank, svar)
}

/// Som `foer`, for et annet selskap enn `SELSKAP`.
fn foer_i(selskap: &str, bank: &str, svar: Svarene) -> v::Veiviser {
    let mut g = Grunnlag { aar: 2026, selskap: Selskap::les(selskap).unwrap(), bank: v::les_bankeksport(bank, 2026).unwrap(), fjor_md: None, svar: Svarliste::default(), megler: None };
    let mut brukt = vec![false; svar.len()];
    loop {
        let vv = v::kjor(&g).unwrap();
        let Some(s) = vv.neste.as_ref().filter(|s| s.feil.is_none()) else { return vv };
        let Some(i) = svar.iter().enumerate().position(|(i, (id, _, _))| !brukt[i] && (s.id == *id || s.tittel.contains(id) || s.tekst.contains(id))) else { return vv };
        brukt[i] = true;
        g.svar.legg_til(Svar::ny(s, svar[i].1, svar[i].2));
    }
}

fn md(vv: &v::Veiviser) -> &str {
    assert!(vv.utenfor.is_none(), "{:?}", vv.utenfor);
    vv.regnskap_md.as_deref().unwrap_or_else(|| panic!("venter på {:?}", vv.neste.as_ref().map(|s| (&s.id, &s.tittel, &s.tekst, &s.feil))))
}

fn rad(md: &str, start: &str) -> String {
    md.lines().find(|l| l.starts_with(&format!("| {start}"))).unwrap_or_else(|| panic!("mangler raden {start}:\n{md}")).to_string()
}

/// Bankgebyr 900 kr, renter 5 000 kr, og regningen fra i fjor betalt i februar med 9 375 kr:
/// 1 375 kr mer enn de 8 000 som sto ubetalt.
const BANK: &str = "dato,beskrivelse,belop\n2026-02-10,Faktura regnskap 2025,-9375\n2026-03-31,Gebyr nettbank,-900\n2026-06-30,Kreditrenter,5000\n";

fn aarsslutt<'a>(saldo: &'a [(&'a str, &'a str)], ekstra: Svarene<'a>) -> Vec<(&'a str, &'a str, &'a [(&'a str, &'a str)])> {
    let faste: Svarene = &[("fremfoert", "ingen", &[]), ("fjor", "ingen", &[]), ("kontoer", "nei", &[]), ("utenfor_ekorn", "nei", &[]), ("verdifall", "ja", &[]), ("ubetalte", "ingen", &[]), ("utbytte", "ingen", &[])];
    faste.iter().copied().chain(std::iter::once(("saldo", "oppgi", saldo))).chain(ekstra.iter().copied()).collect()
}

/// Betalingen er større enn det som sto ubetalt. Svaret for betalingen av regningen er
/// sperret med en forklaring som viser videre, og det er et svar for regningen som ble større.
#[test]
fn betalingen_kan_vaere_stoerre_enn_det_som_sto_ubetalt() {
    let vv = foer(BANK, &aarsslutt(&[("belop", "44725")], &[]));
    let s = vv.neste.as_ref().expect("spørsmålet om betalingen");
    assert!(s.tittel.contains("Faktura regnskap") || s.tekst.contains("Faktura regnskap"), "{} {}", s.tittel, s.tekst);
    let ider: Vec<&String> = s.valg.iter().map(|v| &v.id).collect();
    let mer = s.valg.iter().find(|v| v.id == "leverandor_mer").unwrap_or_else(|| panic!("{ider:?}"));
    assert!(mer.forklaring.contains("8 000 kr") && mer.forklaring.contains("1 375 kr") && mer.sperret.is_none(), "{} {:?}", mer.forklaring, mer.sperret);
    let vanlig = s.valg.iter().find(|v| v.id == "leverandor").unwrap();
    assert!(vanlig.sperret.as_ref().is_some_and(|f| f.contains("8 000 kr") && f.contains("større enn det som var satt av")), "{:?}", vanlig.sperret);
}

/// De 8 000 gjør opp leverandørgjelden, og 1 375 kr er en kostnad i år: gebyret på 900 kr og
/// 1 375 kr er 2 275 kr, renter 5 000 kr minus 2 275 kr er 2 725 kr, og 22 % er 599 kr.
/// Uten ubetalte regninger fra i fjor finnes ikke svaret for regningen som ble større, og
/// forklaringen på det sperrede svaret viser ikke dit.
#[test]
fn uten_ubetalte_regninger_viser_ikke_forklaringen_til_et_svar_som_ikke_finnes() {
    let selskap = SELSKAP.replace("  leverandoergjeld: 8000\n", "").replace("annen_egenkapital: 32000", "annen_egenkapital: 40000");
    assert!(selskap.contains("annen_egenkapital: 40000"));
    assert_ne!(selskap, SELSKAP);
    let vv = foer_i(&selskap, BANK, &aarsslutt(&[("belop", "44725")], &[]));
    let s = vv.neste.as_ref().expect("spørsmålet om fakturaen");
    assert!(s.tekst.contains("Faktura regnskap") || s.tittel.contains("Faktura regnskap"), "{} {}", s.tittel, s.tekst);
    assert!(s.valg.iter().all(|v| v.id != "leverandor_mer"));
    let vanlig = s.valg.iter().find(|v| v.id == "leverandor").unwrap_or_else(|| panic!("{} {} {:?}", s.id, s.tekst, s.valg.iter().map(|v| &v.id).collect::<Vec<_>>()));
    assert!(vanlig.sperret.as_ref().is_some_and(|f| f.contains("0 kr") && !f.contains("velg svaret for det") && !f.contains("gjør opp gjelden")), "{:?}", vanlig.sperret);
}

#[test]
fn det_som_sto_ubetalt_gjoer_opp_gjelden_og_resten_er_aarets_kostnad() {
    let vv = foer(BANK, &aarsslutt(&[("belop", "44725")], &[("Faktura regnskap", "leverandor_mer", &[])]));
    let md = md(&vv);
    let kontroll = sjekk(md, Some(&Selskap::les(SELSKAP).unwrap())).unwrap();
    assert_eq!(kontroll.avvik, Vec::<String>::new(), "{md}");
    assert!(kontroll.spor.iter().any(|p| matches!(p.hendelse, Hendelse::LeverandorBetalt { belop: 800_000 })), "{md}");
    assert!(kontroll.spor.iter().any(|p| matches!(p.hendelse, Hendelse::Driftskostnad { belop: 137_500 })), "{md}");
    assert!(rad(md, "Andre driftskostnader").contains("| 2 275 |"), "{md}");
    assert!(rad(md, "Leverandørgjeld").contains("| 0 | 8 000 |"), "{md}");
    assert!(rad(md, "Skattekostnad").contains("| 599 |"), "{md}");
    let linjer: Vec<&str> = md.lines().filter(|l| l.starts_with("| 2026-02-10 | Faktura regnskap 2025 |")).collect();
    assert_eq!(linjer.len(), 2, "{md}");
    assert!(linjer.iter().any(|l| l.contains("| -8 000 |") && l.ends_with("| Leverandørgjeld |")) && linjer.iter().any(|l| l.contains("| -1 375 |") && l.ends_with("| Andre driftskostnader |")), "{linjer:?}");
    // Fakturaen er bilaget.
    let krav: Vec<&v::Bilagskrav> = vv.bilag.iter().filter(|b| b.gjelder.contains("Faktura regnskap 2025")).collect();
    assert!(krav.len() == 1 && krav[0].paakrevd && krav[0].dokument.contains("Fakturaen"), "{:?}", vv.bilag.iter().map(|b| (&b.gjelder, &b.dokument)).collect::<Vec<_>>());
}

/// En betaling som ikke er større enn det som sto ubetalt, har ikke svaret.
#[test]
fn uten_mer_enn_det_som_sto_ubetalt_er_alt_som_foer() {
    let bank = BANK.replace("-9375", "-8000");
    let vv = foer(&bank, &aarsslutt(&[("belop", "46100")], &[("Faktura regnskap", "leverandor", &[])]));
    let md = md(&vv);
    assert!(rad(md, "Andre driftskostnader").contains("| 900 |"), "{md}");
    assert!(rad(md, "Leverandørgjeld").contains("| 0 | 8 000 |"), "{md}");
    assert!(vv.ferdige.iter().all(|f| f.spoersmaal.as_ref().is_none_or(|s| s.valg.iter().all(|v| v.id != "leverandor_mer"))));
}
