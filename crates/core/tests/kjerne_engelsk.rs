//! Kjernen på engelsk: status, frister, kontroll, bilag, lov og logg følger språket, mens
//! gjennomgangen til regnskapsføreren og kvitteringsfilene forblir bokmål.

use std::fs;
use std::path::Path;

use ekorn_core::kjerne::{self, Svarutfall};
use ekorn_core::sprak::{self, Sprak};
use ekorn_core::{gjennomgang, logg, lov};

mod felles;

const SELSKAP: &str = include_str!("../../../selskap.example.yaml");
const BANK: &str = include_str!("../../../bankeksport.example.csv");

fn svar(rot: &Path, valg: &str, felt: &[(&str, &str)]) {
    let s = kjerne::veiviser_naa(rot, 2025).unwrap().neste.expect("et spørsmål venter");
    match felles::forbi_sjekklista(rot, 2025, kjerne::veiviser_svar(rot, 2025, &s, valg, felt).unwrap()) {
        Svarutfall::Lagret(_) => {}
        Svarutfall::Avvist(f) => panic!("avvist: {f}"),
    }
}

/// Et år ført med veiviseren, fra eksempelfilene.
fn foert() -> tempfile::TempDir {
    let t = tempfile::tempdir().unwrap();
    let rot = t.path();
    fs::create_dir(rot.join("2025")).unwrap();
    fs::write(rot.join("selskap.yaml"), SELSKAP).unwrap();
    fs::write(rot.join("2025/bankeksport.csv"), BANK.to_string() + "2025-11-03,Faktura 1042 Regnskapshjelp AS,-2500\n").unwrap();
    svar(rot, "ingen", &[]);
    svar(rot, "tall", &[("andre_driftskostnader", "100")]);
    svar(rot, "stemmer", &[]);
    svar(rot, "laan_inn", &[]);
    svar(rot, "vedtatt", &[("vedtaksdato", "2025-06-01"), ("slag", "ordinaert"), ("fjor_godkjent", "2025-06-01")]);
    svar(rot, "kostnad", &[]);
    svar(rot, "nei", &[]);
    svar(rot, "ja", &[]);
    svar(rot, "langsiktig", &[]);
    svar(rot, "oppgi", &[("belop", "64913")]);
    svar(rot, "legg_til", &[("leverandoer", "Revisor AS"), ("fakturadato", "2025-12-15"), ("belop", "6250")]);
    svar(rot, "ferdig", &[]);
    svar(rot, "ingen", &[]);
    assert!(kjerne::veiviser_skriv(rot, 2025, false, "2026-02-01").unwrap().avvik.is_empty());
    t
}

fn uten_norske_bokstaver(tekst: &str) {
    assert!(!tekst.contains(['æ', 'ø', 'å', 'Æ', 'Ø', 'Å']), "norske bokstaver i engelsk tekst: {tekst}");
}

#[test]
fn status_og_neste_steg_paa_engelsk() {
    let t = tempfile::tempdir().unwrap();
    let rot = t.path();
    fs::create_dir(rot.join("2025")).unwrap();
    let s = sprak::med(Sprak::En, || kjerne::status(rot, 2025));
    let neste = s.neste.unwrap();
    assert!(neste.starts_with("Download the year's transactions") && neste.contains("(ekorn guide 2025 --bank <file>)"), "{neste}");
    uten_norske_bokstaver(&neste);
    let navn: Vec<&str> = s.steg.iter().map(|x| x.navn).collect();
    assert_eq!(navn, ["Bank export", "Bookkeeping", "Check", "Minutes", "Submission files", "Locked", "Backup"]);
    // Samme kall på bokmål gir bokmål: språket er bare valgt i tråden over.
    let s = sprak::med(Sprak::Nb, || kjerne::status(rot, 2025));
    assert!(s.neste.unwrap().starts_with("Last ned årets transaksjoner"));
    assert_eq!(s.steg[0].navn, "Bankeksport");
}

#[test]
fn frister_og_kalender_paa_engelsk() {
    let i_dag = chrono::NaiveDate::from_ymd_opt(2026, 3, 1).unwrap();
    let frister = sprak::med(Sprak::En, || kjerne::frister(i_dag));
    let navn: Vec<&str> = frister.iter().map(|f| f.navn).collect();
    assert!(navn.contains(&"Company tax return (for the AS)") && navn.contains(&"Annual general meeting"), "{navn:?}");
    navn.iter().for_each(|n| uten_norske_bokstaver(n));
    // Navnet i tabellen er bokmål, så det kan brukes til å finne en frist på alle språk.
    assert!(sprak::med(Sprak::En, || kjerne::frister_for(2025)).iter().any(|(_, n)| n.contains("Skattemeldingen")));
    let ics = sprak::med(Sprak::En, || kjerne::frister_ics(2027, "Test Holding AS", "", "20261218T120000Z"));
    assert!(ics.contains("SUMMARY:Test Holding AS: Annual general meeting") && ics.contains("Applies to the previous financial year."), "{ics}");
    let forfalt = sprak::med(Sprak::En, || kjerne::forfalt(Path::new("/finnes-ikke"), 2020, i_dag)).unwrap();
    assert!(forfalt.starts_with("The deadlines for 2020 have passed") && forfalt.contains("(ekorn lock 2020)"), "{forfalt}");
    uten_norske_bokstaver(&forfalt);
    assert_eq!(sprak::med(Sprak::En, || kjerne::bilag_mangler(3)), "3 required supporting documents are missing");
}

#[test]
fn kontroll_og_neste_steg_etter_foert_aar_paa_engelsk() {
    let t = foert();
    let rot = t.path();
    let k = sprak::med(Sprak::En, || kjerne::kontroller_aar(rot, 2025, "2026-02-01")).unwrap();
    assert!(k.avvik.is_empty(), "{:?}", k.avvik);
    assert!(k.linjer.iter().any(|l| l.starts_with("OK: ") && l.contains("entries for 2025 have been checked")), "{:?}", k.linjer);
    assert!(k.linjer.iter().any(|l| l == "Specifications: written to 2025/spesifikasjoner.md."), "{:?}", k.linjer);
    k.linjer.iter().for_each(|l| uten_norske_bokstaver(l));
    let neste = sprak::med(Sprak::En, || kjerne::status(rot, 2025)).neste.unwrap();
    assert_eq!(neste, "Write the minutes for the general meeting (ekorn minutes 2025).");
}

#[test]
fn gjennomgangen_er_bokmaal_ogsaa_naar_engelsk_er_valgt() {
    let t = foert();
    let rot = t.path();
    let paa_engelsk = sprak::med(Sprak::En, || gjennomgang::bygg(rot, 2025, "2026-02-01")).unwrap();
    let paa_bokmaal = sprak::med(Sprak::Nb, || gjennomgang::bygg(rot, 2025, "2026-02-01")).unwrap();
    assert!(paa_engelsk.tekst.contains("## Til deg som ser over"), "{}", paa_engelsk.tekst);
    assert_eq!(paa_engelsk.tekst, paa_bokmaal.tekst, "dokumentet til regnskapsføreren er det samme på alle språk");
    // Det som skrives til fil, er også bokmål.
    let fil = rot.join("gjennomgang-2025.md");
    sprak::med(Sprak::En, || kjerne::skriv_gjennomgang(rot, 2025, &fil, "2026-02-01")).unwrap();
    assert_eq!(fs::read_to_string(&fil).unwrap(), paa_bokmaal.tekst);
}

#[test]
fn bilag_lov_og_logg_paa_engelsk() {
    let t = foert();
    let rot = t.path();
    let e = sprak::med(Sprak::En, || kjerne::legg_ved_bilag(rot, 2025, "1", rot)).unwrap_err();
    assert!(e.ends_with("is a folder. Give the file that is the supporting document."), "{e}");
    let e = sprak::med(Sprak::En, || kjerne::legg_ved_bilag(rot, 2025, "99", &rot.join("x.pdf"))).unwrap_err();
    assert_eq!(e, "\"99\" is not one of the supporting documents for 2025. See the list with the numbers: ekorn receipts 2025");
    let e = sprak::med(Sprak::En, || lov::finn_lov(rot, "tulleloven")).unwrap_err();
    assert!(e.starts_with("Ekorn does not know the law \"tulleloven\". Choose from: "), "{e}");
    let e = sprak::med(Sprak::En, || lov::vis(rot, "asl", "8-1")).unwrap_err();
    assert!(e.starts_with("Could not find .lovdata") && e.ends_with("Fetch the law texts with: ekorn law --oppdater"), "{e}");
    let tom = tempfile::tempdir().unwrap();
    assert_eq!(sprak::med(Sprak::En, || logg::vis(tom.path(), None, 10)), "The log is empty.\n");
    // Loggen beholder nøklene sine på alle språk; bare visningen følger språket.
    sprak::med(Sprak::En, || logg::foer_svar(tom.path(), "sjekk", Some(2025), &Err("2 discrepancies".into()))).unwrap();
    let raa = fs::read_to_string(tom.path().join(logg::LOGGFIL)).unwrap();
    assert!(raa.contains("\"utfall\":\"avvik\"") && raa.contains("\"kommando\":\"sjekk\""), "{raa}");
    assert!(sprak::med(Sprak::En, || logg::vis(tom.path(), None, 10)).contains("sjekk 2025  DISCREPANCY"));
    assert!(sprak::med(Sprak::Nb, || logg::vis(tom.path(), None, 10)).contains("sjekk 2025  AVVIK"));
}

#[test]
fn bilagene_vises_paa_engelsk_men_lagres_paa_bokmaal() {
    use ekorn_core::veiviser::vis_gjelder;
    let tilfeller = [
        ("Åpningsbalansen 01.01.2025 og resultatet for 2024", "Opening balance at 01.01.2025 and the result for 2024"),
        ("Fremførbart underskudd 01.01.2025 (1 200 kr)", "Tax loss carried forward at 01.01.2025 (1 200 kr)"),
        ("Bankinnskudd 31.12.2025 (67 413 kr)", "Bank balance at 31.12.2025 (67 413 kr)"),
        ("Betalbar skatt for 2024 som ikke kreves inn (55 kr)", "Tax payable for 2024 that won't be collected (55 kr)"),
        ("Ubetalt regning fra Revisor AS, datert 15.12.2025 (2 500 kr)", "Unpaid bill from Revisor AS, dated 15.12.2025 (2 500 kr)"),
        ("03.02.2025 Gebyr (-35 kr)", "03.02.2025 Gebyr (-35 kr)"),
    ];
    for (nb, en) in tilfeller {
        assert_eq!(sprak::med(Sprak::En, || vis_gjelder(nb)), en);
        assert_eq!(sprak::med(Sprak::Nb, || vis_gjelder(nb)), nb);
    }
}
