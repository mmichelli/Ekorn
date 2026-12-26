//! Fjerde runde brukertester: en KI-assistent som klient, og det den fant.

use std::fs;
use std::path::Path;

use ekorn_core::kjerne::{self, Svarutfall};

mod felles;

const SELSKAP: &str = include_str!("../../../selskap.example.yaml");
const BANK: &str = include_str!("../../../bankeksport.example.csv");

fn mappe() -> tempfile::TempDir {
    let t = tempfile::tempdir().unwrap();
    fs::create_dir(t.path().join("2025")).unwrap();
    fs::write(t.path().join("selskap.yaml"), SELSKAP).unwrap();
    fs::write(t.path().join("2025/bankeksport.csv"), BANK).unwrap();
    t
}

fn svar(rot: &Path, valg: &str, felt: &[(&str, &str)]) -> Svarutfall {
    let s = kjerne::veiviser_naa(rot, 2025).unwrap().neste.expect("et spørsmål venter");
    felles::forbi_sjekklista(rot, 2025, kjerne::veiviser_svar(rot, 2025, &s, valg, felt).unwrap())
}

fn avvist(u: Svarutfall) -> String {
    match u {
        Svarutfall::Avvist(f) => f,
        Svarutfall::Lagret(_) => panic!("skulle vært avvist"),
    }
}

fn fram_til_ubetalte(rot: &Path) {
    for (valg, felt) in [("ingen", vec![]), ("tall", vec![("andre_driftskostnader", "100")]), ("stemmer", vec![]), ("laan_inn", vec![]), ("vedtatt", vec![("vedtaksdato", "2025-06-01"), ("slag", "ordinaert"), ("fjor_godkjent", "2025-06-01")]), ("nei", vec![]), ("ja", vec![]), ("langsiktig", vec![]), ("oppgi", vec![("belop", "67413")])] {
        if let Svarutfall::Avvist(f) = svar(rot, valg, &felt) {
            panic!("{f}");
        }
    }
    assert_eq!(kjerne::veiviser_naa(rot, 2025).unwrap().neste.unwrap().id, "ubetalte");
}

/// Et linjeskift i et tekstfelt ødela svar.yaml, og ingen kommando kunne rette det.
#[test]
fn tekst_med_linjeskift_styretegn_eller_urimelig_lengde_lagres_ikke() {
    let t = mappe();
    let rot = t.path();
    fram_til_ubetalte(rot);
    let foer = fs::read_to_string(rot.join("2025/svar.yaml")).unwrap();
    for (tekst, ord) in [("Regnskap AS\n  - id: \"saldo\"", "linjeskift"), ("Regnskap\rAS", "linjeskift"), ("Regnskap\u{1b}[2K AS", "tegn"), (&"x".repeat(201), "200")] {
        let f = avvist(svar(rot, "legg_til", &[("leverandoer", tekst), ("fakturadato", "2025-12-20"), ("belop", "1000")]));
        assert!(f.contains(ord), "{tekst:?}: {f}");
        assert_eq!(fs::read_to_string(rot.join("2025/svar.yaml")).unwrap(), foer);
    }
    // Et fødselsnummer hører ikke hjemme i svarene, som havner i logg og gjennomgang.
    let f = avvist(svar(rot, "legg_til", &[("leverandoer", "Kari 24847799354"), ("fakturadato", "2025-12-20"), ("belop", "1000")]));
    assert!(f.contains("fødselsnummer") && !f.contains("24847799354"), "{f}");
    // Vanlig tekst med norske tegn og anførselstegn går fint, og fila kan leses etterpå.
    assert!(matches!(svar(rot, "legg_til", &[("leverandoer", "Bjørn & Sønn \"Regnskap\" AS: nr. 7"), ("fakturadato", "2025-12-20"), ("belop", "1000")]), Svarutfall::Lagret(_)));
    assert!(kjerne::veiviser_naa(rot, 2025).is_ok());
}

/// Assistenten fikk føre 2026 og 2027 mens året ikke var over.
#[test]
fn et_aar_som_ikke_er_over_kan_ikke_skrives() {
    let t = mappe();
    let rot = t.path();
    fram_til_ubetalte(rot);
    while kjerne::veiviser_naa(rot, 2025).unwrap().neste.is_some() {
        assert!(matches!(svar(rot, "ingen", &[]), Svarutfall::Lagret(_)));
    }
    let e = kjerne::veiviser_skriv(rot, 2025, false, "2025-12-19").expect_err("året er ikke over");
    assert!(e.contains("ikke over") && e.contains("31.12.2025"), "{e}");
    assert!(!rot.join("2025/regnskap.md").exists());
    assert!(kjerne::veiviser_skriv(rot, 2025, false, "2026-01-01").is_ok());
}

/// Kontrollen mot bankens saldo var verdiløs: avvisningen oppga tallet som ville gått gjennom.
#[test]
fn feil_saldo_roeper_ikke_tallet_som_ville_gaatt_gjennom() {
    let t = mappe();
    let rot = t.path();
    for (valg, felt) in [("ingen", vec![]), ("tall", vec![("andre_driftskostnader", "100")]), ("stemmer", vec![]), ("laan_inn", vec![]), ("vedtatt", vec![("vedtaksdato", "2025-06-01"), ("slag", "ordinaert"), ("fjor_godkjent", "2025-06-01")]), ("nei", vec![]), ("ja", vec![]), ("langsiktig", vec![])] {
        assert!(matches!(svar(rot, valg, &felt), Svarutfall::Lagret(_)));
    }
    let f = avvist(svar(rot, "oppgi", &[("belop", "67000")]));
    assert!(f.contains("67 000") && f.contains("stemmer ikke"), "{f}");
    assert!(!f.contains("67 413") && !f.contains("413"), "{f}");
}
