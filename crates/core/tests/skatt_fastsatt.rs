//! Skatten for fjoråret er fastsatt til et annet beløp enn det som var avsatt. Regnskapet setter
//! av betalbar skatt 31.12, og skatteoppgjøret kommer året etter. Viser det en annen skatt, er
//! forskjellen for lite eller for mye avsatt skatt, og den føres mot skattekostnaden i året
//! skatteoppgjøret kommer: den endrer ikke skattepliktig inntekt. Tallene er syntetiske.

use ekorn_core::dokumenter::{self as d, ConfigInn};
use ekorn_core::innsending::{config, skatt};
use ekorn_core::modell::Hendelse;
use ekorn_core::spor::{sjekk, Selskap};
use ekorn_core::veiviser::{self as v, Grunnlag, Svar, Svarliste};

mod brreg_skjema;
mod innsending_felles;

use innsending_felles::kontroller;

/// Selskapet skyldte 5 000 kr i skatt for 2025 ved inngangen til 2026.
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
  annen_egenkapital: 35000
  betalbar_skatt: 5000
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

/// Regnskapet er også fixturet Python-utgaven av kontrollen kjører gjennom TLC.
fn fixtur(navn: &str, md: &str) {
    let fil = format!("{}/../../tests/fixtures/regnskap/{navn}", env!("CARGO_MANIFEST_DIR"));
    if std::env::var("EKORN_SKRIV_FIXTUR").is_ok() {
        std::fs::write(&fil, md).unwrap();
    }
    assert!(std::fs::read_to_string(&fil).is_ok_and(|f| f == md), "tests/fixtures/regnskap/{navn} er ikke lenger det veiviseren skriver. Skriv det på nytt med EKORN_SKRIV_FIXTUR=1.");
}

/// Renter 5 000 kr, bankgebyr 900 kr: skattepliktig inntekt 4 100 kr, og 22 % er 902 kr.
/// Skatten for 2025 var avsatt med 5 000 kr, og ble fastsatt til 5 500 kr.
const HOYERE: &str = "dato,beskrivelse,belop\n2026-03-31,Gebyr nettbank,-900\n2026-06-30,Kreditrenter,5000\n2026-09-20,Skatteetaten restskatt,-5500\n";
/// Skatten ble fastsatt til 4 000 kr, og det er det selskapet har betalt.
const LAVERE: &str = "dato,beskrivelse,belop\n2026-03-31,Gebyr nettbank,-900\n2026-06-30,Kreditrenter,5000\n2026-09-20,Skatteetaten restskatt,-4000\n";
/// To terminer forskuddsskatt på 2 250 kr, skatten fastsatt til 4 000 kr, og 500 kr tilbake
/// med 10 kr i renter.
const TILBAKE: &str = "dato,beskrivelse,belop\n2026-02-15,Skatteetaten forskuddsskatt 1. termin,-2250\n2026-03-31,Gebyr nettbank,-900\n2026-04-15,Skatteetaten forskuddsskatt 2. termin,-2250\n2026-06-30,Kreditrenter,5000\n2026-10-20,Skatteetaten tilbakebetaling,510\n";
/// To terminer forskuddsskatt på 3 000 kr, 1 000 kr mer enn skatten i balansen. Skatten ble
/// fastsatt til 4 000 kr, så 2 000 kr kommer tilbake.
const FORSKUDD: &str = "dato,beskrivelse,belop\n2026-02-15,Skatteetaten forskuddsskatt 1. termin,-3000\n2026-03-31,Gebyr nettbank,-900\n2026-04-15,Skatteetaten forskuddsskatt 2. termin,-3000\n2026-06-30,Kreditrenter,5000\n2026-10-20,Skatteetaten tilbakebetaling,2000\n";

type Ett<'a> = (&'a str, &'a str, &'a [(&'a str, &'a str)]);

fn aarsslutt<'a>(saldo: &'a [(&'a str, &'a str)], ekstra: Svarene<'a>) -> Vec<Ett<'a>> {
    let faste: Svarene = &[("fremfoert", "ingen", &[]), ("fjor", "tall", &[("andre_finansinntekter", "30000"), ("skattekostnad", "5000")]), ("kontoer", "nei", &[]), ("utenfor_ekorn", "nei", &[]), ("verdifall", "ja", &[]), ("ubetalte", "ingen", &[]), ("utbytte", "ingen", &[])];
    faste.iter().copied().chain(std::iter::once(("saldo", "oppgi", saldo))).chain(ekstra.iter().copied()).collect()
}

fn uten_avvik(md: &str) -> ekorn_core::spor::Sjekk {
    let kontroll = sjekk(md, Some(&Selskap::les(SELSKAP).unwrap())).unwrap();
    assert_eq!(kontroll.avvik, Vec::<String>::new(), "{md}");
    kontroll
}

const RAD: &str = "For lite (+) / for mye (−) avsatt skatt for 2025";

/// Betalingen er større enn skatten i balansen. Spørsmålet har et svar for skatt som ble
/// fastsatt høyere enn avsatt, der eieren skriver skatten slik skatteoppgjøret viser den.
#[test]
fn betalingen_kan_gjelde_en_skatt_som_ble_fastsatt_hoeyere() {
    let vv = foer(HOYERE, &aarsslutt(&[("belop", "48600")], &[]));
    let s = vv.neste.as_ref().expect("spørsmålet om betalingen");
    assert!(s.tekst.contains("Skatteetaten restskatt"), "{}", s.tekst);
    let ider: Vec<&String> = s.valg.iter().map(|v| &v.id).collect();
    let valg = s.valg.iter().find(|v| v.id == "skatt_hoyere").unwrap_or_else(|| panic!("{ider:?}"));
    assert!(valg.forklaring.contains("5 000 kr") && valg.sperret.is_none(), "{} {:?}", valg.forklaring, valg.sperret);
    assert!(valg.felt.iter().any(|f| f.id == "fastsatt" && !f.valgfritt) && valg.felt.iter().any(|f| f.id == "renter" && f.valgfritt), "{:?}", valg.felt.iter().map(|f| (&f.id, f.valgfritt)).collect::<Vec<_>>());
    assert!(s.hjelp.iter().any(|h| h.contains("fastsatt") && h.contains("skatteoppgjøret")), "{:?}", s.hjelp);
}

/// De 5 000 gjør opp skatten i balansen, og de 500 som manglet, er skattekostnad i år: 902 kr
/// i årets skatt og 500 kr er 1 402 kr. Skattepliktig inntekt er den samme.
#[test]
fn for_lite_avsatt_skatt_er_skattekostnad_i_aar() {
    let vv = foer(HOYERE, &aarsslutt(&[("belop", "48600")], &[("Skatteetaten restskatt", "skatt_hoyere", &[("fastsatt", "5500")])]));
    let md = md(&vv);
    let kontroll = uten_avvik(md);
    let har = |h: Hendelse| kontroll.spor.iter().any(|p| p.hendelse == h);
    assert!(har(Hendelse::SkattBetalt { belop: 500_000 }) && har(Hendelse::SkattFastsattHoyere { belop: 50_000 }), "{md}");
    assert!(rad(md, RAD).contains("| 500 |"), "{md}");
    assert!(rad(md, "Skattepliktig inntekt før fradrag").contains("| 4 100 |"), "{md}");
    assert!(rad(md, "Beregnet skatt (22 %)").contains("| 902 |"), "{md}");
    assert!(rad(md, "Skattekostnad").contains("| 1 402 |"), "{md}");
    assert!(rad(md, "Betalbar skatt").contains("| 902 | 5 000 |"), "{md}");
    assert!(rad(md, "**Årsresultat**").contains("2 698"), "{md}");
    let linjer: Vec<&str> = md.lines().filter(|l| l.starts_with("| 2026-09-20 | Skatteetaten restskatt |")).collect();
    assert!(linjer.len() == 2 && linjer.iter().any(|l| l.contains("| -5 000 |") && l.ends_with("| Betalbar skatt |")) && linjer.iter().any(|l| l.contains("| -500 |") && l.ends_with("| Skatt fastsatt høyere enn avsatt |")), "{linjer:?}");
    let krav: Vec<_> = vv.bilag.iter().filter(|b| b.gjelder.contains("Skatteetaten restskatt")).collect();
    assert!(krav.len() == 1 && krav[0].paakrevd && krav[0].dokument.contains("Skatteoppgjøret"), "{:?}", vv.bilag.iter().map(|b| (&b.gjelder, &b.dokument)).collect::<Vec<_>>());
    assert!(vv.merknader.iter().any(|m| m.contains("1 402 kr") && m.contains("500 kr")), "{:?}", vv.merknader);
    fixtur("regnskap.skatt-fastsatt-hoyere.2026.md", md);
}

/// Betalingen kan ha renter i seg: rentene Skatteetaten har lagt på, gir ikke fradrag.
#[test]
fn betalingen_kan_ha_renter_i_seg() {
    let bank = HOYERE.replace("-5500", "-5530");
    let vv = foer(&bank, &aarsslutt(&[("belop", "48570")], &[("Skatteetaten restskatt", "skatt_hoyere", &[("fastsatt", "5500"), ("renter", "30")])]));
    let md = md(&vv);
    let kontroll = uten_avvik(md);
    assert!(kontroll.spor.iter().any(|p| p.hendelse == Hendelse::RenteAvSkatt { belop: 3_000 }), "{md}");
    assert!(rad(md, "Skattepliktig inntekt før fradrag").contains("| 4 100 |"), "{md}");
    assert!(rad(md, "Skattekostnad").contains("| 1 402 |"), "{md}");
    assert!(rad(md, "**Årsresultat**").contains("2 668"), "{md}");
}

/// Ble restskatten i tillegg betalt etter forfall, har betalingen to slags renter: tillegget
/// gir ikke fradrag, og forsinkelsesrentene gjør det. 5 000 − 900 − 40 = 4 060 kr i inntekt.
#[test]
fn restskatten_kan_vaere_betalt_etter_forfall() {
    let bank = HOYERE.replace("-5500", "-5570");
    let felt = [("fastsatt", "5500"), ("renter", "30"), ("forsinkelsesrenter", "40")];
    let vv = foer(&bank, &aarsslutt(&[("belop", "48530")], &[("Skatteetaten restskatt", "skatt_hoyere", &felt)]));
    let md = md(&vv);
    let kontroll = uten_avvik(md);
    let har = |h: Hendelse| kontroll.spor.iter().any(|p| p.hendelse == h);
    assert!(har(Hendelse::SkattFastsattHoyere { belop: 50_000 }) && har(Hendelse::RenteAvSkatt { belop: 3_000 }) && har(Hendelse::Debetrente { belop: 4_000 }), "{md}");
    assert!(rad(md, "Skattepliktig inntekt før fradrag").contains("| 4 060 |"), "{md}");
    // 22 % av 4 060 er 893,20, rundet ned, og de 500 som manglet.
    assert!(rad(md, "Skattekostnad").contains("| 1 393 |"), "{md}");
    // Skatteoppgjøret viser ikke forsinkelsesrentene: kravet er også bilag.
    let krav: Vec<_> = vv.bilag.iter().filter(|b| b.gjelder.contains("Skatteetaten restskatt")).collect();
    assert!(krav.len() == 1 && krav[0].paakrevd && krav[0].dokument.contains("Skatteoppgjøret") && krav[0].dokument.contains("kravet"), "{:?}", krav.iter().map(|b| &b.dokument).collect::<Vec<_>>());
    // Et beløp som ikke er et tall, eller er negativt, godtas ikke, og summen må fortsatt stemme.
    for forsinket in ["-40", "førti", "41"] {
        let felt = [("fastsatt", "5500"), ("renter", "30"), ("forsinkelsesrenter", forsinket)];
        let vv = foer(&bank, &aarsslutt(&[("belop", "48530")], &[("Skatteetaten restskatt", "skatt_hoyere", &felt)]));
        assert!(vv.neste.as_ref().is_some_and(|s| s.feil.is_some()), "{forsinket}");
    }
}

/// Skatten og rentene skal til sammen være betalingen. Ellers spør veiviseren på nytt.
#[test]
fn skatten_og_rentene_skal_stemme_med_betalingen() {
    for felt in [&[("fastsatt", "5400")][..], &[("fastsatt", "5500"), ("renter", "30")], &[("fastsatt", "5000")], &[("fastsatt", "4000")]] {
        let vv = foer(HOYERE, &aarsslutt(&[("belop", "48600")], &[("Skatteetaten restskatt", "skatt_hoyere", felt)]));
        let s = vv.neste.as_ref().unwrap_or_else(|| panic!("{felt:?} ble godtatt"));
        assert!(s.tekst.contains("Skatteetaten restskatt") && s.feil.as_ref().is_some_and(|f| f.contains("5 500 kr")), "{felt:?} {:?}", s.feil);
    }
}

/// Selskapet har betalt 4 000 kr, og 1 000 kr står igjen i balansen. Skatteoppgjøret viste
/// 4 000 kr: resten var for mye avsatt, og går ut mot årets skattekostnad, 902 − 1 000 = −98 kr.
#[test]
fn for_mye_avsatt_skatt_gaar_ut_mot_skattekostnaden() {
    let uten = foer(LAVERE, &aarsslutt(&[("belop", "50100")], &[]));
    let s = uten.neste.as_ref().expect("spørsmålet om skatteoppgjøret");
    assert_eq!(s.id, "skatteoppgjoer");
    let valg = s.valg.iter().find(|v| v.id == "lavere").unwrap_or_else(|| panic!("{:?}", s.valg.iter().map(|v| &v.id).collect::<Vec<_>>()));
    assert!(valg.felt.iter().any(|f| f.id == "fastsatt"), "{:?}", valg.felt.iter().map(|f| &f.id).collect::<Vec<_>>());
    let vv = foer(LAVERE, &aarsslutt(&[("belop", "50100")], &[("skatteoppgjoer", "lavere", &[("fastsatt", "4000")])]));
    let md = md(&vv);
    let kontroll = uten_avvik(md);
    assert!(kontroll.spor.iter().any(|p| p.hendelse == Hendelse::SkattFastsattLavere { belop: 100_000 }), "{md}");
    assert!(rad(md, RAD).contains("| -1 000 |"), "{md}");
    assert!(rad(md, "Beregnet skatt (22 %)").contains("| 902 |"), "{md}");
    assert!(rad(md, "Skattekostnad").contains("| -98 |"), "{md}");
    assert!(rad(md, "Betalbar skatt").contains("| 902 | 5 000 |"), "{md}");
    assert!(rad(md, "**Årsresultat**").contains("4 198"), "{md}");
    let krav: Vec<_> = vv.bilag.iter().filter(|b| b.id == "skatteoppgjoer").collect();
    assert!(krav.len() == 1 && krav[0].paakrevd && krav[0].dokument.contains("Skatteoppgjøret"), "{:?}", vv.bilag.iter().map(|b| (&b.id, &b.dokument)).collect::<Vec<_>>());
    fixtur("regnskap.skatt-fastsatt-lavere.2026.md", md);
}

/// Det som er fastsatt, skal være det selskapet har betalt, og over 0: en skatt som ble
/// fastsatt til 0, kan bety et underskudd Ekorn ikke kjenner.
#[test]
fn det_fastsatte_skal_vaere_det_som_er_betalt() {
    for fastsatt in ["4200", "5000", "0"] {
        let vv = foer(LAVERE, &aarsslutt(&[("belop", "50100")], &[("skatteoppgjoer", "lavere", &[("fastsatt", fastsatt)])]));
        let s = vv.neste.as_ref().unwrap_or_else(|| panic!("{fastsatt} ble godtatt"));
        assert!(s.id == "skatteoppgjoer" && s.feil.as_ref().is_some_and(|f| f.contains("4 000 kr")), "{fastsatt} {:?}", s.feil);
    }
}

/// Selskapet har betalt 4 500 kr i forskuddsskatt, og skatten ble fastsatt til 4 000 kr. De
/// 500 som kommer tilbake og de 500 som sto igjen i balansen, var for mye avsatt. Rentene på
/// tilbakebetalingen er skattefrie.
#[test]
fn penger_tilbake_naar_skatten_ble_fastsatt_lavere() {
    let svar: Ett = ("Skatteetaten tilbakebetaling", "skatt_tilbake_lavere", &[("fastsatt", "4000"), ("renter", "10")]);
    let vv = foer(TILBAKE, &aarsslutt(&[("belop", "50110")], &[svar]));
    let md = md(&vv);
    let kontroll = uten_avvik(md);
    let har = |h: Hendelse| kontroll.spor.iter().any(|p| p.hendelse == h);
    assert!(har(Hendelse::SkattFastsattTilbake { belop: 50_000 }) && har(Hendelse::SkattFastsattLavere { belop: 50_000 }) && har(Hendelse::RenteSkattTilbake { belop: 1_000 }), "{md}");
    assert!(rad(md, RAD).contains("| -1 000 |"), "{md}");
    assert!(rad(md, "Andre finansinntekter").contains("| 5 010 |"), "{md}");
    assert!(rad(md, "Skattepliktig inntekt før fradrag").contains("| 4 100 |"), "{md}");
    assert!(rad(md, "Skattekostnad").contains("| -98 |"), "{md}");
    assert!(rad(md, "Betalbar skatt").contains("| 902 | 5 000 |"), "{md}");
    let inn: Vec<&str> = md.lines().filter(|l| l.starts_with("| 2026-10-20 | Skatteetaten tilbakebetaling |")).collect();
    assert!(inn.len() == 2 && inn.iter().any(|l| l.contains("| 500 |") && l.ends_with("| Skatt fastsatt lavere enn avsatt |")) && inn.iter().any(|l| l.contains("| 10 |") && l.ends_with("| Renter på tilbakebetalt skatt |")), "{inn:?}");
    // Skatten er gjort opp, så spørsmålet om skatteoppgjøret ved årets slutt stilles ikke.
    assert!(vv.ferdige.iter().all(|f| f.id != "skatteoppgjoer"), "{:?}", vv.ferdige.iter().map(|f| &f.id).collect::<Vec<_>>());
    fixtur("regnskap.skatt-fastsatt-tilbake.2026.md", md);
}

/// Forskuddsskatten var større enn skatten i balansen, så 1 000 kr sto til gode. Skatten ble
/// fastsatt 1 000 kr lavere, og 2 000 kr kommer tilbake: 1 000 gjør opp det som sto til gode,
/// og 1 000 var for mye avsatt.
#[test]
fn tilbakebetalingen_kan_vaere_stoerre_enn_det_som_sto_til_gode() {
    let forskudd: Ett = ("forskuddsskatt 2. termin", "skatt_forskudd", &[]);
    // Svaret for skatt til gode alene stemmer ikke, og viser videre.
    let vanlig = foer(FORSKUDD, &aarsslutt(&[("belop", "50100")], &[forskudd, ("Skatteetaten tilbakebetaling", "skatt_tilbake", &[])]));
    assert!(vanlig.neste.as_ref().and_then(|s| s.feil.as_ref()).is_some_and(|f| f.contains("fastsatt")), "{:?}", vanlig.neste.as_ref().map(|s| &s.feil));
    let vv = foer(FORSKUDD, &aarsslutt(&[("belop", "50100")], &[forskudd, ("Skatteetaten tilbakebetaling", "skatt_tilbake_lavere", &[("fastsatt", "4000")])]));
    let md = md(&vv);
    let kontroll = uten_avvik(md);
    let har = |h: Hendelse| kontroll.spor.iter().any(|p| p.hendelse == h);
    assert!(har(Hendelse::SkattTilbake { belop: 100_000 }) && har(Hendelse::SkattFastsattTilbake { belop: 100_000 }), "{md}");
    assert!(rad(md, RAD).contains("| -1 000 |") && rad(md, "Skattekostnad").contains("| -98 |"), "{md}");
}

/// Det som kommer tilbake uten rentene, skal være det selskapet har betalt minus den
/// fastsatte skatten.
#[test]
fn tilbakebetalingen_skal_stemme_med_den_fastsatte_skatten() {
    for felt in [&[("fastsatt", "4100"), ("renter", "10")][..], &[("fastsatt", "4000")], &[("fastsatt", "0"), ("renter", "10")], &[("fastsatt", "5000"), ("renter", "10")]] {
        let vv = foer(TILBAKE, &aarsslutt(&[("belop", "50110")], &[("Skatteetaten tilbakebetaling", "skatt_tilbake_lavere", felt)]));
        let s = vv.neste.as_ref().unwrap_or_else(|| panic!("{felt:?} ble godtatt"));
        assert!(s.tekst.contains("Skatteetaten tilbakebetaling") && s.feil.is_some(), "{felt:?} {:?}", s.feil);
    }
}

/// Uten skatt i balansen ved inngangen til året finnes ikke svarene: en skatt der regnskapet
/// ikke hadde noen, kan bety at underskuddet til fremføring er et annet.
#[test]
fn uten_avsatt_skatt_finnes_ikke_svarene() {
    let selskap = SELSKAP.replace("annen_egenkapital: 35000\n  betalbar_skatt: 5000", "annen_egenkapital: 40000");
    assert!(!selskap.contains("betalbar_skatt"));
    let ut = foer_i(&selskap, HOYERE, &aarsslutt(&[("belop", "48600")], &[]));
    let s = ut.neste.as_ref().expect("spørsmålet om betalingen");
    assert!(s.tekst.contains("Skatteetaten restskatt") && s.valg.iter().all(|v| v.id != "skatt_hoyere"), "{:?}", s.valg.iter().map(|v| &v.id).collect::<Vec<_>>());
    let inn = "dato,beskrivelse,belop\n2026-10-20,Skatteetaten tilbakebetaling,510\n";
    let inn = foer_i(&selskap, inn, &aarsslutt(&[("belop", "50510")], &[]));
    let s = inn.neste.as_ref().expect("spørsmålet om innbetalingen");
    assert!(s.tekst.contains("Skatteetaten tilbakebetaling") && s.valg.iter().all(|v| v.id != "skatt_tilbake_lavere"), "{:?}", s.valg.iter().map(|v| &v.id).collect::<Vec<_>>());
}

/// Skattemeldingen og regnskapet regner samme skatt: det som var for lite avsatt, er
/// skattekostnad og ikke fradrag.
#[test]
fn skattemeldingen_regner_samme_skatt() {
    let vv = foer(HOYERE, &aarsslutt(&[("belop", "48600")], &[("Skatteetaten restskatt", "skatt_hoyere", &[("fastsatt", "5500")])]));
    let yaml = d::config(md(&vv), SELSKAP, &ConfigInn { formuesverdi_aksjer: Some(20_000), ..Default::default() }).unwrap();
    let (r, konfig) = config::les_skattemelding(&config::les_raa(&yaml).unwrap()).unwrap();
    let b = skatt::beregn_skatt(&r.resultat, &konfig);
    assert_eq!((b.skattepliktig_inntekt_brutto, b.beregnet_skatt), (4_100.0, 902.0), "{yaml}");
    assert_eq!(r.resultat.skattekostnad, 1_402.0, "{yaml}");
    kontroller("skatt-fastsatt-hoyere", &yaml);
}

/// Kontrollen fanger et regnskap der det som var for lite avsatt, er ført som en kostnad med
/// fradrag, og et der raden under «Skattemessig» er endret.
#[test]
fn kontrollen_fanger_skatt_som_er_flyttet() {
    let vv = foer(HOYERE, &aarsslutt(&[("belop", "48600")], &[("Skatteetaten restskatt", "skatt_hoyere", &[("fastsatt", "5500")])]));
    let (md, selskap) = (md(&vv), Selskap::les(SELSKAP).unwrap());
    let flyttet = md.replace("| -500 | Skatt fastsatt høyere enn avsatt |", "| -500 | Andre driftskostnader |");
    assert_ne!(flyttet, md);
    assert!(!sjekk(&flyttet, Some(&selskap)).unwrap().avvik.is_empty());
    let raden = rad(md, RAD);
    let endret = md.replace(&raden, &raden.replace("| 500 |", "| 400 |"));
    assert_ne!(endret, md);
    assert!(!sjekk(&endret, Some(&selskap)).unwrap().avvik.is_empty());
}

/// Gjennomgangen viser hva skattekostnaden består av: årets skatt, og det som manglet for i fjor.
#[test]
fn gjennomgangen_viser_det_som_var_for_lite_avsatt() {
    let vv = foer(HOYERE, &aarsslutt(&[("belop", "48600")], &[("Skatteetaten restskatt", "skatt_hoyere", &[("fastsatt", "5500")])]));
    let kontroll = uten_avvik(md(&vv));
    assert_eq!(kontroll.beregnet.iter().find(|(n, _)| *n == "skatt_fastsatt_endring").map(|(_, v)| *v), Some(50_000), "{:?}", kontroll.beregnet);
    let t = tempfile::tempdir().unwrap();
    std::fs::create_dir(t.path().join("2026")).unwrap();
    std::fs::write(t.path().join("selskap.yaml"), SELSKAP).unwrap();
    std::fs::write(t.path().join("2026/regnskap.md"), md(&vv)).unwrap();
    let g = ekorn_core::gjennomgang::bygg(t.path(), 2026, "2027-02-01").unwrap().tekst;
    let rad = |start: &str| g.lines().find(|l| l.starts_with(&format!("| {start}"))).unwrap_or_else(|| panic!("mangler raden {start}:\n{g}")).to_string();
    assert!(rad("Beregnet skatt (22 %").contains("| 902 kr |"), "{g}");
    assert!(rad("Skatt for fjoråret mer (+) eller mindre (−) enn avsatt").contains("| 500 kr |"), "{g}");
    assert!(rad("Skattekostnad i resultatregnskapet").contains("| 1 402 kr |"), "{g}");
}

/// Skatten kan betales i to deler: først det som var avsatt, som føres av seg selv, og så det
/// som manglet.
#[test]
fn det_som_manglet_kan_komme_i_en_egen_betaling() {
    let bank = "dato,beskrivelse,belop\n2026-03-31,Gebyr nettbank,-900\n2026-05-31,Skatteetaten skatt 2025,-5000\n2026-06-30,Kreditrenter,5000\n2026-09-20,Skatteetaten restskatt,-500\n";
    let vv = foer(bank, &aarsslutt(&[("belop", "48600")], &[("Skatteetaten restskatt", "skatt_hoyere", &[("fastsatt", "5500")])]));
    let md = md(&vv);
    let kontroll = uten_avvik(md);
    assert!(kontroll.spor.iter().any(|p| p.hendelse == Hendelse::SkattFastsattHoyere { belop: 50_000 }), "{md}");
    assert!(rad(md, "Skattekostnad").contains("| 1 402 |"), "{md}");
    assert!(rad(md, "Betalbar skatt").contains("| 902 | 5 000 |"), "{md}");
}

/// Kontrollen sier hva som er galt når et år ført for hånd har en skatt fastsatt til 0, eller
/// en skatt fastsatt høyere uten at det var avsatt skatt.
#[test]
fn kontrollen_sier_hvorfor_en_fastsatt_skatt_nektes() {
    let vv = foer(TILBAKE, &aarsslutt(&[("belop", "50110")], &[("Skatteetaten tilbakebetaling", "skatt_tilbake_lavere", &[("fastsatt", "4000"), ("renter", "10")])]));
    let gal = md(&vv).replace("(skatteoppgjøret) | -1 000 |", "(skatteoppgjøret) | -5 000 |");
    assert_ne!(gal, md(&vv));
    let avvik = sjekk(&gal, Some(&Selskap::les(SELSKAP).unwrap())).map(|k| k.avvik).unwrap_or_else(|e| vec![e]);
    assert!(avvik.iter().any(|a| a.contains("over 0")), "{avvik:?}");
}

/// I skattemeldingen står årets betalbare skatt på 8300, det som var for lite avsatt på 8323
/// og det som var for mye avsatt på 8324, som trekker skattekostnaden ned.
#[test]
fn skattemeldingen_har_egne_koder_for_for_lite_og_for_mye_avsatt_skatt() {
    use innsending_felles::post;
    let koder = |navn: &str, vv: &v::Veiviser| {
        let yaml = d::config(md(vv), SELSKAP, &ConfigInn { formuesverdi_aksjer: Some(20_000), ..Default::default() }).unwrap();
        let b = kontroller(navn, &yaml);
        let ns = &b.naeringsspesifikasjon;
        (post(ns, "8300"), post(ns, "8323"), post(ns, "8324"))
    };
    let hoyere = foer(HOYERE, &aarsslutt(&[("belop", "48600")], &[("Skatteetaten restskatt", "skatt_hoyere", &[("fastsatt", "5500")])]));
    assert_eq!(koder("for lite avsatt", &hoyere), (Some(902), Some(500), None));
    let lavere = foer(LAVERE, &aarsslutt(&[("belop", "50100")], &[("skatteoppgjoer", "lavere", &[("fastsatt", "4000")])]));
    assert_eq!(koder("for mye avsatt", &lavere), (Some(902), None, Some(1_000)));
}

/// Skatteoppgjøret kom tidlig: avsatt 5 000 kr, første termin på 2 250 kr betalt, og skatten ble
/// fastsatt til 2 000 kr, så 250 kr kom tilbake og resten gikk ut av balansen. Andre termin ble
/// likevel betalt, og kom tilbake. Kontrollen skal følge samme rekkefølge som veiviseren.
#[test]
fn en_betaling_etter_et_tidlig_skatteoppgjoer_gaar_gjennom_kontrollen() {
    let bank = "dato,beskrivelse,belop\n2026-02-15,Skatteetaten forskuddsskatt 1. termin,-2250\n2026-03-20,Skatteetaten tilbakebetaling,250\n2026-03-31,Gebyr nettbank,-900\n2026-04-15,Skatteetaten forskuddsskatt 2. termin,-2250\n2026-05-10,Skatteetaten andre tilbakebetaling,2250\n2026-06-30,Kreditrenter,5000\n";
    let vv = foer(bank, &aarsslutt(&[("belop", "52100")], &[
        ("Skatteetaten andre tilbakebetaling", "skatt_tilbake", &[]),
        ("Skatteetaten tilbakebetaling", "skatt_tilbake_lavere", &[("fastsatt", "2000")]),
        ("forskuddsskatt 2. termin", "skatt_forskudd", &[]),
    ]));
    let md = md(&vv);
    let kontroll = uten_avvik(md);
    let har = |h: Hendelse| kontroll.spor.iter().any(|p| p.hendelse == h);
    assert!(har(Hendelse::SkattFastsattLavere { belop: 275_000 }) && har(Hendelse::SkattForMye { belop: 225_000 }), "{md}");
    assert!(rad(md, RAD).contains("| -3 000 |") && rad(md, "Skattekostnad").contains("| -2 098 |"), "{md}");
    fixtur("regnskap.skatt-fastsatt-tidlig.2026.md", md);
}

/// Noten om skattekostnaden viser samme beløp som resultatregnskapet.
#[test]
fn noten_om_skattekostnaden_viser_beloepet_i_resultatregnskapet() {
    let vv = foer(HOYERE, &aarsslutt(&[("belop", "48600")], &[("Skatteetaten restskatt", "skatt_hoyere", &[("fastsatt", "5500")])]));
    let md = md(&vv);
    assert!(md.contains("Skattekostnaden for 2026 er 1 402 kr: årets skatt er 902 kr"), "{md}");
    assert!(md.contains("Skattekostnaden er betalbar skatt for året og for lite eller for mye avsatt skatt for året før."), "{md}");
}

/// Selskapet har betalt 6 000 kr i forskuddsskatt mot 5 000 kr avsatt, og har 1 000 kr til gode.
/// Skatten ble fastsatt til 5 500 kr, så bare 500 kr kommer tilbake. De 500 som ikke kommer,
/// er for lite avsatt skatt, og går fra skatt til gode til skattekostnaden.
const MINDRE_TILBAKE: &str = "dato,beskrivelse,belop\n2026-02-15,Skatteetaten forskuddsskatt 1. termin,-3000\n2026-03-31,Gebyr nettbank,-900\n2026-04-15,Skatteetaten forskuddsskatt 2. termin,-3000\n2026-06-30,Kreditrenter,5000\n2026-10-20,Skatteetaten tilbakebetaling,500\n";

#[test]
fn tilbakebetalingen_kan_vaere_mindre_enn_det_som_sto_til_gode() {
    let forskudd: Ett = ("forskuddsskatt 2. termin", "skatt_forskudd", &[]);
    // Svaret for skatt til gode alene stemmer ikke, og viser videre.
    let vanlig = foer(MINDRE_TILBAKE, &aarsslutt(&[("belop", "48600")], &[forskudd, ("Skatteetaten tilbakebetaling", "skatt_tilbake", &[])]));
    assert!(vanlig.neste.as_ref().and_then(|s| s.feil.as_ref()).is_some_and(|f| f.contains("fastsatt høyere")), "{:?}", vanlig.neste.as_ref().map(|s| &s.feil));
    let vv = foer(MINDRE_TILBAKE, &aarsslutt(&[("belop", "48600")], &[forskudd, ("Skatteetaten tilbakebetaling", "skatt_tilbake_hoyere", &[("fastsatt", "5500")])]));
    let md = md(&vv);
    let kontroll = uten_avvik(md);
    let har = |h: Hendelse| kontroll.spor.iter().any(|p| p.hendelse == h);
    assert!(har(Hendelse::SkattTilbake { belop: 50_000 }) && har(Hendelse::SkattFastsattMotTilGode { belop: 50_000 }), "{md}");
    assert!(rad(md, RAD).contains("| 500 |") && rad(md, "Skattekostnad").contains("| 1 402 |"), "{md}");
    assert!(rad(md, "Betalbar skatt").contains("| 902 | 5 000 |"), "{md}");
    assert!(rad(md, "**Årsresultat**").contains("2 698"), "{md}");
    assert!(vv.bilag.iter().any(|b| b.paakrevd && b.dokument.contains("Skatteoppgjøret")), "{:?}", vv.bilag.iter().map(|b| &b.dokument).collect::<Vec<_>>());
    fixtur("regnskap.skatt-fastsatt-mindre-tilbake.2026.md", md);
}

/// Med renter: 500 kr tilbake og 12 kr i renter, som er skattefrie.
#[test]
fn den_mindre_tilbakebetalingen_kan_ha_renter() {
    let forskudd: Ett = ("forskuddsskatt 2. termin", "skatt_forskudd", &[]);
    let bank = MINDRE_TILBAKE.replace("tilbakebetaling,500", "tilbakebetaling,512");
    let vv = foer(&bank, &aarsslutt(&[("belop", "48612")], &[forskudd, ("Skatteetaten tilbakebetaling", "skatt_tilbake_hoyere", &[("fastsatt", "5500"), ("renter", "12")])]));
    let md = md(&vv);
    let kontroll = uten_avvik(md);
    assert!(kontroll.spor.iter().any(|p| p.hendelse == Hendelse::RenteSkattTilbake { belop: 1_200 }), "{md}");
    assert!(rad(md, "Skattepliktig inntekt før fradrag").contains("| 4 100 |"), "{md}");
}

/// Tallene skal stemme: det som kommer tilbake uten rentene, er det selskapet hadde til gode
/// minus det skatten ble fastsatt høyere. Spiser økningen hele beløpet, fører ikke Ekorn det.
#[test]
fn den_mindre_tilbakebetalingen_skal_stemme_med_den_fastsatte_skatten() {
    let forskudd: Ett = ("forskuddsskatt 2. termin", "skatt_forskudd", &[]);
    for fastsatt in ["5400", "5000", "4000", "6000", ""] {
        let vv = foer(MINDRE_TILBAKE, &aarsslutt(&[("belop", "48600")], &[forskudd, ("Skatteetaten tilbakebetaling", "skatt_tilbake_hoyere", &[("fastsatt", fastsatt)])]));
        let s = vv.neste.as_ref().unwrap_or_else(|| panic!("{fastsatt} ble godtatt"));
        assert!(s.feil.as_ref().is_some_and(|f| f.contains("1 000 kr")), "{fastsatt} {:?}", s.feil);
        assert!(vv.regnskap_md.is_none());
    }
}

/// Uten skatt til gode finnes ikke svaret.
#[test]
fn uten_skatt_til_gode_finnes_ikke_svaret_for_en_mindre_tilbakebetaling() {
    let vv = foer(TILBAKE, &aarsslutt(&[("belop", "50110")], &[]));
    let s = vv.neste.as_ref().expect("spørsmålet om innbetalingen");
    assert!(s.valg.iter().all(|v| v.id != "skatt_tilbake_hoyere"), "{:?}", s.valg.iter().map(|v| &v.id).collect::<Vec<_>>());
}

/// Selskapet har 1 000 kr til gode etter forskuddsskatten, og skatten ble fastsatt 1 500 kr
/// høyere enn avsatt. Det selskapet hadde til gode, dekker de første 1 000, og 500 kr betales.
const RESTSKATT_MED_TIL_GODE: &str = "dato,beskrivelse,belop\n2026-02-15,Skatteetaten forskuddsskatt 1. termin,-3000\n2026-03-31,Gebyr nettbank,-900\n2026-04-15,Skatteetaten forskuddsskatt 2. termin,-3000\n2026-06-30,Kreditrenter,5000\n2026-10-20,Skatteetaten restskatt,-500\n";

#[test]
fn restskatt_kan_betales_mens_selskapet_har_skatt_til_gode() {
    let forskudd: Ett = ("forskuddsskatt 2. termin", "skatt_forskudd", &[]);
    let vv = foer(RESTSKATT_MED_TIL_GODE, &aarsslutt(&[("belop", "47600")], &[forskudd, ("Skatteetaten restskatt", "skatt_hoyere", &[("fastsatt", "6500")])]));
    let md = md(&vv);
    let kontroll = uten_avvik(md);
    let har = |h: Hendelse| kontroll.spor.iter().any(|p| p.hendelse == h);
    assert!(har(Hendelse::SkattFastsattMotTilGode { belop: 100_000 }) && har(Hendelse::SkattFastsattHoyere { belop: 50_000 }), "{md}");
    assert!(rad(md, RAD).contains("| 1 500 |") && rad(md, "Skattekostnad").contains("| 2 402 |"), "{md}");
    assert!(rad(md, "Betalbar skatt").contains("| 902 | 5 000 |"), "{md}");
    fixtur("regnskap.skatt-fastsatt-restskatt-til-gode.2026.md", md);
}

/// Betalingen skal være det som manglet minus det selskapet hadde til gode, pluss rentene.
#[test]
fn restskatten_skal_stemme_naar_selskapet_har_skatt_til_gode() {
    let forskudd: Ett = ("forskuddsskatt 2. termin", "skatt_forskudd", &[]);
    for fastsatt in ["6000", "6400", "5500", ""] {
        let vv = foer(RESTSKATT_MED_TIL_GODE, &aarsslutt(&[("belop", "47600")], &[forskudd, ("Skatteetaten restskatt", "skatt_hoyere", &[("fastsatt", fastsatt)])]));
        let s = vv.neste.as_ref().unwrap_or_else(|| panic!("{fastsatt} ble godtatt"));
        assert!(s.feil.is_some(), "{fastsatt}");
        assert!(vv.regnskap_md.is_none());
    }
    let bank = RESTSKATT_MED_TIL_GODE.replace("restskatt,-500", "restskatt,-520");
    let vv = foer(&bank, &aarsslutt(&[("belop", "47580")], &[forskudd, ("Skatteetaten restskatt", "skatt_hoyere", &[("fastsatt", "6500"), ("renter", "20")])]));
    let kontroll = uten_avvik(md(&vv));
    assert!(kontroll.spor.iter().any(|p| p.hendelse == Hendelse::RenteAvSkatt { belop: 2_000 }));
}

/// Etter den mindre tilbakebetalingen betaler selskapet en termin til ved en feil, og får den
/// tilbake. Kontrollen skal følge samme rekkefølge som veiviseren.
#[test]
fn en_betaling_etter_den_mindre_tilbakebetalingen_gaar_gjennom_kontrollen() {
    let bank = MINDRE_TILBAKE.to_string() + "2026-11-01,Skatteetaten forskuddsskatt ekstra,-700\n2026-11-20,Skatteetaten andre tilbakebetaling,700\n";
    let vv = foer(&bank, &aarsslutt(&[("belop", "48600")], &[
        ("forskuddsskatt 2. termin", "skatt_forskudd", &[]),
        ("Skatteetaten andre tilbakebetaling", "skatt_tilbake", &[]),
        ("Skatteetaten tilbakebetaling", "skatt_tilbake_hoyere", &[("fastsatt", "5500")]),
        ("forskuddsskatt ekstra", "skatt_forskudd", &[]),
    ]));
    let md = md(&vv);
    uten_avvik(md);
    assert!(rad(md, RAD).contains("| 500 |") && rad(md, "Skattekostnad").contains("| 1 402 |"), "{md}");
}

/// Skattemeldingen har det som manglet på 8323, også når det gikk mot skatt til gode.
#[test]
fn skattemeldingen_har_for_lite_avsatt_paa_8323_naar_det_gikk_mot_skatt_til_gode() {
    use innsending_felles::post;
    let forskudd: Ett = ("forskuddsskatt 2. termin", "skatt_forskudd", &[]);
    let vv = foer(MINDRE_TILBAKE, &aarsslutt(&[("belop", "48600")], &[forskudd, ("Skatteetaten tilbakebetaling", "skatt_tilbake_hoyere", &[("fastsatt", "5500")])]));
    let yaml = d::config(md(&vv), SELSKAP, &ConfigInn { formuesverdi_aksjer: Some(20_000), ..Default::default() }).unwrap();
    let b = kontroller("for lite avsatt mot skatt til gode", &yaml);
    let ns = &b.naeringsspesifikasjon;
    assert_eq!((post(ns, "8300"), post(ns, "8323"), post(ns, "8324")), (Some(902), Some(500), None));
}

/// En ny endring av skatten i samme år, etter at den alt er ført som fastsatt høyere, føres
/// ikke mot skatt til gode: svaret tilbys ikke, og året stopper ikke i en intern feil.
#[test]
fn en_ny_endring_i_samme_aar_foeres_ikke_mot_skatt_til_gode() {
    let forskudd: Ett = ("forskuddsskatt 2. termin", "skatt_forskudd", &[]);
    // Restskatt mot skatt til gode først, så en ny forskuddsskatt og en mindre tilbakebetaling.
    let bank = RESTSKATT_MED_TIL_GODE.to_string() + "2026-11-01,Skatteetaten forskuddsskatt ekstra,-700\n2026-11-20,Skatteetaten andre tilbakebetaling,500\n";
    let vv = foer(&bank, &aarsslutt(&[("belop", "47400")], &[forskudd, ("Skatteetaten restskatt", "skatt_hoyere", &[("fastsatt", "6500")]), ("forskuddsskatt ekstra", "skatt_forskudd", &[])]));
    let s = vv.neste.as_ref().expect("spørsmålet om den andre tilbakebetalingen");
    assert!(s.tittel.contains("andre tilbakebetaling") || s.tekst.contains("andre tilbakebetaling"), "{} {}", s.tittel, s.tekst);
    assert!(s.valg.iter().all(|v| v.id != "skatt_tilbake_hoyere"), "{:?}", s.valg.iter().map(|v| &v.id).collect::<Vec<_>>());
    // Fastsatt høyere uten skatt til gode først, så forskuddsskatt og en mindre tilbakebetaling.
    let bank = "dato,beskrivelse,belop\n2026-01-20,Skatteetaten restskatt,-5500\n2026-02-15,Skatteetaten forskuddsskatt 2. termin,-1000\n2026-03-31,Gebyr nettbank,-900\n2026-06-30,Kreditrenter,5000\n2026-10-20,Skatteetaten tilbakebetaling,800\n";
    let vv = foer(bank, &aarsslutt(&[("belop", "48400")], &[("Skatteetaten restskatt", "skatt_hoyere", &[("fastsatt", "5500")]), forskudd]));
    let s = vv.neste.as_ref().expect("spørsmålet om tilbakebetalingen");
    assert!(s.valg.iter().all(|v| v.id != "skatt_tilbake_hoyere"), "{:?}", s.valg.iter().map(|v| &v.id).collect::<Vec<_>>());
}

/// Dekker det selskapet har til gode hele økningen, er betalingen ikke restskatt: meldingen
/// sier det, også når rentene får regnestykket til å gå opp.
#[test]
fn restskatt_som_er_dekket_av_skatt_til_gode_faar_en_tydelig_melding() {
    let forskudd: Ett = ("forskuddsskatt 2. termin", "skatt_forskudd", &[]);
    for (betaling, saldo, fastsatt, renter) in [("-20", "48080", "6000", "20"), ("-500", "47600", "5500", "1000"), ("-500", "47600", "5500", "")] {
        let bank = RESTSKATT_MED_TIL_GODE.replace("restskatt,-500", &format!("restskatt,{betaling}"));
        let vv = foer(&bank, &aarsslutt(&[("belop", saldo)], &[forskudd, ("Skatteetaten restskatt", "skatt_hoyere", &[("fastsatt", fastsatt), ("renter", renter)])]));
        let feil = vv.neste.as_ref().and_then(|s| s.feil.clone()).unwrap_or_else(|| panic!("{fastsatt} ble godtatt"));
        assert!(feil.contains("1 000 kr til gode") && !feil.contains("-"), "{feil}");
    }
}

/// Ingen betaling til eller fra Skatteetaten i året.
const UTEN_SKATT: &str = "dato,beskrivelse,belop\n2026-03-31,Gebyr nettbank,-900\n2026-06-30,Kreditrenter,5000\n";

/// Avsatt 5 000 kr, fastsatt til 63 kr: det som var for mye avsatt, går ut, og de 63 kreves ikke
/// inn fordi kravet er under 100 kr. Alt går mot årets skattekostnad.
#[test]
fn skatt_fastsatt_til_under_100_kr_kreves_ikke_inn() {
    let vv = foer(UTEN_SKATT, &aarsslutt(&[("belop", "54100")], &[("skatteoppgjoer", "lavere", &[("fastsatt", "63")])]));
    let md = md(&vv);
    let kontroll = uten_avvik(md);
    let hendelser: Vec<Hendelse> = kontroll.spor.iter().map(|p| p.hendelse.clone()).filter(|h| matches!(h, Hendelse::SkattFastsattLavere { .. } | Hendelse::SkattIkkeKrevd { .. })).collect();
    assert_eq!(hendelser, [Hendelse::SkattFastsattLavere { belop: 493_700 }, Hendelse::SkattIkkeKrevd { belop: 6_300 }], "{md}");
    assert!(rad(md, RAD).contains("| -4 937 |") && rad(md, "Avsatt skatt for 2025 som ikke kreves inn").contains("| -63 |"), "{md}");
    assert!(rad(md, "Skattekostnad").contains("| -4 098 |") && rad(md, "Betalbar skatt").contains("| 902 | 5 000 |"), "{md}");
    assert!(md.contains("Skattekostnaden for 2026 er -4 098 kr: årets skatt er 902 kr. Skatten for 2025 ble fastsatt 4 937 kr lavere enn avsatt, og de siste 63 kr kreves ikke inn."), "{md}");
    // Begge er for mye avsatt skatt for fjoråret. Årets betalbare skatt står for seg.
    let yaml = d::config(md, SELSKAP, &ConfigInn { formuesverdi_aksjer: Some(20_000), ..Default::default() }).unwrap();
    let b = kontroller("skatt fastsatt til under 100 kr", &yaml);
    assert_eq!((innsending_felles::post(&b.naeringsspesifikasjon, "8300"), innsending_felles::post(&b.naeringsspesifikasjon, "8324")), (Some(902), Some(5_000)));
    assert!(vv.bilag.iter().any(|b| b.paakrevd && b.dokument.contains("Skatteoppgjøret")));
    fixtur("regnskap.skatt-fastsatt-under-100.2026.md", md);
}

/// Uten en betaling gjelder svaret bare en skatt over 0 og under 100 kr. Fastsatt til 0 er
/// fortsatt utenfor.
#[test]
fn uten_betaling_skal_skatten_vaere_under_100_kr() {
    for fastsatt in ["100", "0", "4000", ""] {
        let vv = foer(UTEN_SKATT, &aarsslutt(&[("belop", "54100")], &[("skatteoppgjoer", "lavere", &[("fastsatt", fastsatt)])]));
        assert!(vv.neste.as_ref().is_some_and(|s| s.feil.as_ref().is_some_and(|f| f.contains("under 100 kr"))), "{fastsatt}");
        assert!(vv.regnskap_md.is_none());
    }
}

/// Forskuddsskatt på 4 950 kr av de 5 000 som var avsatt.
const NESTEN: &str = "dato,beskrivelse,belop\n2026-02-15,Skatteetaten forskuddsskatt 1. termin,-2475\n2026-03-31,Gebyr nettbank,-900\n2026-04-15,Skatteetaten forskuddsskatt 2. termin,-2475\n2026-06-30,Kreditrenter,5000\n";

/// Skatten ble fastsatt som avsatt, og 50 kr er igjen etter forskuddsskatten: en restskatt under
/// 100 kr kreves ikke inn, selv om hele skatten er langt over.
#[test]
fn restskatt_under_100_kr_kreves_ikke_inn() {
    use innsending_felles::post;
    let vv = foer(NESTEN, &aarsslutt(&[("belop", "49150")], &[("skatteoppgjoer", "under_100", &[])]));
    let md = md(&vv);
    let kontroll = uten_avvik(md);
    assert!(kontroll.spor.iter().any(|p| p.hendelse == Hendelse::SkattIkkeKrevd { belop: 5_000 }), "{md}");
    assert!(rad(md, "Avsatt skatt for 2025 som ikke kreves inn").contains("| -50 |") && rad(md, "Skattekostnad").contains("| 852 |"), "{md}");
    assert!(!md.contains("fastsatt 50 kr"), "{md}");
    assert!(md.contains("betalbar skatt for året og for lite eller for mye avsatt skatt for året før"), "{md}");
    // Årets skatt står for seg i næringsspesifikasjonen, og de 50 som for mye avsatt.
    let yaml = d::config(md, SELSKAP, &ConfigInn { formuesverdi_aksjer: Some(20_000), ..Default::default() }).unwrap();
    let b = kontroller("restskatt under 100 kr", &yaml);
    assert_eq!((post(&b.naeringsspesifikasjon, "8300"), post(&b.naeringsspesifikasjon, "8324")), (Some(902), Some(50)));
    fixtur("regnskap.restskatt-under-100.2026.md", md);
}

/// Skatten er fastsatt lavere enn avsatt, og mindre enn 100 kr fra det som er betalt. Er noe
/// igjen å betale, kreves det ikke inn, og er noe betalt for mye, kommer det ikke tilbake.
#[test]
fn fastsatt_naer_det_som_er_betalt_er_gjort_opp() {
    for (fastsatt, lavere, kreves_ikke) in [("4950", 5_000, 0), ("4990", 1_000, 4_000), ("4851", 5_000, 0)] {
        let vv = foer(NESTEN, &aarsslutt(&[("belop", "49150")], &[("skatteoppgjoer", "lavere", &[("fastsatt", fastsatt)])]));
        let md = md(&vv);
        let kontroll = uten_avvik(md);
        let sum = |f: fn(&Hendelse) -> i64| kontroll.spor.iter().map(|p| f(&p.hendelse)).sum::<i64>();
        assert_eq!(sum(|h| if let Hendelse::SkattFastsattLavere { belop } = h { *belop } else { 0 }), lavere, "{fastsatt}");
        assert_eq!(sum(|h| if let Hendelse::SkattIkkeKrevd { belop } = h { *belop } else { 0 }), kreves_ikke, "{fastsatt}");
        assert!(rad(md, "Skattekostnad").contains("| 852 |"), "{md}");
    }
    for fastsatt in ["4850", "5000", "5010"] {
        let vv = foer(NESTEN, &aarsslutt(&[("belop", "49150")], &[("skatteoppgjoer", "lavere", &[("fastsatt", fastsatt)])]));
        assert!(vv.neste.as_ref().is_some_and(|s| s.feil.is_some()), "{fastsatt}");
    }
    // Fastsatt som avsatt: da er det svaret for beløp under 100 kr som gjelder.
    let vv = foer(NESTEN, &aarsslutt(&[("belop", "49150")], &[("skatteoppgjoer", "lavere", &[("fastsatt", "5000")])]));
    assert!(vv.neste.as_ref().is_some_and(|s| s.feil.as_ref().is_some_and(|f| f.contains("velg «Ingenting å betale"))));
    // Er 100 kr eller mer igjen, kreves det inn.
    let bank = NESTEN.replace("-2475", "-2450");
    let vv = foer(&bank, &aarsslutt(&[("belop", "49200")], &[]));
    let s = vv.neste.as_ref().expect("spørsmålet om skatteoppgjøret");
    assert!(s.id == "skatteoppgjoer" && s.valg.iter().all(|v| v.id != "under_100"));
}

/// Forskuddsskatten var 50 kr mer enn det som var avsatt. Skatteetaten betaler ikke tilbake under
/// 100 kr, så de 50 er skattekostnad.
#[test]
fn skatt_til_gode_under_100_kr_kommer_ikke_tilbake() {
    use innsending_felles::post;
    let bank = "dato,beskrivelse,belop\n2026-02-15,Skatteetaten forskuddsskatt 1. termin,-2525\n2026-03-31,Gebyr nettbank,-900\n2026-04-15,Skatteetaten forskuddsskatt 2. termin,-2525\n2026-06-30,Kreditrenter,5000\n";
    let vv = foer(bank, &aarsslutt(&[("belop", "49050")], &[("forskuddsskatt 2. termin", "skatt_forskudd", &[]), ("skatt_til_gode", "under_100", &[])]));
    let md = md(&vv);
    let kontroll = uten_avvik(md);
    assert!(kontroll.spor.iter().any(|p| p.hendelse == Hendelse::SkattFastsattMotTilGode { belop: 5_000 } && p.dato == "2026-12-31"), "{md}");
    assert!(rad(md, RAD).contains("| 50 |") && rad(md, "Skattekostnad").contains("| 952 |"), "{md}");
    // Skatten ble ikke fastsatt høyere: ingen tekst påstår det.
    assert!(!md.contains("fastsatt 50 kr høyere") && md.contains("skatten for 2025 ble 50 kr mer enn avsatt"), "{md}");
    assert!(vv.bilag.iter().any(|b| b.paakrevd && b.dokument.contains("Skatteoppgjøret")));
    let yaml = d::config(md, SELSKAP, &ConfigInn { formuesverdi_aksjer: Some(20_000), ..Default::default() }).unwrap();
    let b = kontroller("skatt til gode under 100 kr", &yaml);
    assert_eq!((post(&b.naeringsspesifikasjon, "8300"), post(&b.naeringsspesifikasjon, "8323")), (Some(902), Some(50)));
    fixtur("regnskap.skatt-til-gode-under-100.2026.md", md);
}

/// Økningen dekkes av det selskapet hadde til gode, så ingenting kommer tilbake. Er det igjen
/// under 100 kr, kommer det heller ikke tilbake.
#[test]
fn skatten_kan_vaere_fastsatt_saa_hoeyt_at_ingenting_kommer_tilbake() {
    let bank = "dato,beskrivelse,belop\n2026-02-15,Skatteetaten forskuddsskatt 1. termin,-3000\n2026-03-31,Gebyr nettbank,-900\n2026-04-15,Skatteetaten forskuddsskatt 2. termin,-3000\n2026-06-30,Kreditrenter,5000\n";
    let forskudd: Ett = ("forskuddsskatt 2. termin", "skatt_forskudd", &[]);
    for fastsatt in ["6000", "5901", "6099"] {
        let vv = foer(bank, &aarsslutt(&[("belop", "48100")], &[forskudd, ("skatt_til_gode", "hoyere", &[("fastsatt", fastsatt)])]));
        let md = md(&vv);
        uten_avvik(md);
        assert!(rad(md, RAD).contains("| 1 000 |") && rad(md, "Skattekostnad").contains("| 1 902 |"), "{md}");
    }
    // 100 kr eller mer skulle kommet tilbake eller vært betalt.
    for fastsatt in ["5900", "5000", "6100", ""] {
        let vv = foer(bank, &aarsslutt(&[("belop", "48100")], &[forskudd, ("skatt_til_gode", "hoyere", &[("fastsatt", fastsatt)])]));
        assert!(vv.neste.as_ref().is_some_and(|s| s.feil.is_some()), "{fastsatt}");
        assert!(vv.regnskap_md.is_none());
    }
    // 1 000 kr er ikke under 100 kr, og penger som kom tilbake, skal stå i fila.
    let vv = foer(bank, &aarsslutt(&[("belop", "48100")], &[forskudd]));
    let s = vv.neste.as_ref().expect("spørsmålet om skatt til gode");
    assert_eq!(s.valg.iter().map(|v| (v.id.as_str(), v.utenfor)).collect::<Vec<_>>(), [("kommet", false), ("hoyere", false), ("annet", true)]);
    let vv = foer(bank, &aarsslutt(&[("belop", "48100")], &[forskudd, ("skatt_til_gode", "kommet", &[])]));
    assert!(vv.neste.as_ref().is_some_and(|s| s.feil.as_ref().is_some_and(|f| f.contains("fila fra banken"))));
}
