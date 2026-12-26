//! Et svar en assistent har gitt (gjennom ekorn-mcp, eller `ekorn foer --svar` uten
//! tastatur) er et forslag. Det står merket i `svar.yaml`, vises for seg, og året skrives
//! ikke, får ikke protokoll eller tallgrunnlag, låses ikke og sendes ikke før eieren har
//! bekreftet det. Assistenten kan ha lest tekst den ikke burde stole på.

use std::fs;
use std::path::Path;

use ekorn_core::kjerne::{self, Svarutfall};

mod felles;

const SELSKAP: &str = include_str!("../../../selskap.example.yaml");
const BANK: &str = include_str!("../../../bankeksport.example.csv");

const SVAR: [(&str, &[(&str, &str)]); 11] = [
    ("ingen", &[]),
    ("tall", &[("andre_driftskostnader", "100")]),
    ("stemmer", &[]),
    ("laan_inn", &[]),
    ("vedtatt", &[("vedtaksdato", "2025-06-01"), ("slag", "ordinaert"), ("fjor_godkjent", "2025-06-01")]),
    ("nei", &[]),
    ("ja", &[]),
    ("langsiktig", &[]),
    ("oppgi", &[("belop", "67413")]),
    ("ingen", &[]),
    ("ingen", &[]),
];

fn svar(rot: &Path, valg: &str, felt: &[(&str, &str)], assistent: bool) {
    let s = kjerne::veiviser_naa(rot, 2025).unwrap().neste.expect("et spørsmål venter");
    let utfall = if assistent { kjerne::veiviser_svar_fra_assistent(rot, 2025, &s, valg, felt) } else { kjerne::veiviser_svar(rot, 2025, &s, valg, felt) };
    if let Svarutfall::Avvist(f) = felles::forbi_sjekklista(rot, 2025, utfall.unwrap()) {
        panic!("avvist: {f}");
    }
}

fn mappe() -> tempfile::TempDir {
    let t = tempfile::tempdir().unwrap();
    fs::create_dir(t.path().join("2025")).unwrap();
    fs::write(t.path().join("selskap.yaml"), SELSKAP).unwrap();
    fs::write(t.path().join("2025/bankeksport.csv"), BANK).unwrap();
    t
}

#[test]
fn et_svar_fra_assistenten_er_et_forslag_til_eieren_har_bekreftet_det() {
    let t = mappe();
    let rot = t.path();
    // De tre første svarer eieren selv, resten foreslår assistenten.
    for (n, (valg, felt)) in SVAR.iter().enumerate() {
        svar(rot, valg, felt, n >= 3);
    }
    let yaml = fs::read_to_string(rot.join("2025/svar.yaml")).unwrap();
    assert_eq!(yaml.matches("kilde: \"assistent\"").count(), 8, "{yaml}");
    let ubekreftede = kjerne::ubekreftede(rot, 2025);
    assert_eq!(ubekreftede.len(), 8);
    let vv = kjerne::veiviser_naa(rot, 2025).unwrap();
    assert_eq!(vv.assistent.len(), 8);
    assert!(vv.ferdige.iter().filter(|f| !f.automatisk).take(3).all(|f| !vv.assistent.contains(&f.id)), "eierens egne svar er eierens");

    // Ikke skrevet før eieren har bekreftet.
    let feil = kjerne::veiviser_skriv(rot, 2025, false, "2026-02-01").unwrap_err();
    assert!(feil.contains("gitt av assistenten") && feil.contains("bekreft"), "{feil}");
    assert!(!rot.join("2025/regnskap.md").exists());

    // Svarer eieren selv på et av dem, er det eierens.
    let id = ubekreftede.last().unwrap().id.clone();
    kjerne::veiviser_angre(rot, 2025, Some(&id)).unwrap();
    svar(rot, "ingen", &[], false);
    assert_eq!(kjerne::ubekreftede(rot, 2025).len(), 7);

    // Eieren bekrefter resten: da er de eierens, og året skrives.
    assert_eq!(kjerne::bekreft_svar(rot, 2025, &kjerne::svaravtrykk(rot, 2025).unwrap()).unwrap(), 7);
    assert!(kjerne::ubekreftede(rot, 2025).is_empty());
    assert!(!fs::read_to_string(rot.join("2025/svar.yaml")).unwrap().contains("kilde"));
    assert!(kjerne::veiviser_skriv(rot, 2025, false, "2026-02-01").unwrap().avvik.is_empty());

    // Et nytt forslag etter at regnskapet er skrevet stopper protokollen, tallgrunnlaget,
    // låsen og sendingen, også når regnskapet er det samme.
    let siste = kjerne::veiviser_naa(rot, 2025).unwrap().ferdige.iter().rev().find(|f| !f.automatisk).unwrap().id.clone();
    kjerne::veiviser_angre(rot, 2025, Some(&siste)).unwrap();
    svar(rot, "ingen", &[], true);
    // Gjennomgangen viser hvilke som er forslag.
    let g = ekorn_core::gjennomgang::bygg(rot, 2025, "2026-02-01").unwrap();
    assert!(g.tekst.contains("Foreslått av assistenten, ikke bekreftet av eieren"), "{}", g.tekst);
    for feil in [
        kjerne::skriv_protokoll(rot, 2025, "01.02.2026").map(|_| ()).unwrap_err(),
        kjerne::skriv_config(rot, 2025, Some(0), None).map(|_| ()).unwrap_err(),
        ekorn_core::laas::laas(rot, 2025, "2026-07-01").map(|_| ()).unwrap_err(),
        kjerne::kan_sendes(rot, 2025, kjerne::Sendes::Aksjonaerregister, ekorn_core::sending::Miljo::Test).map(|_| ()).unwrap_err(),
    ] {
        assert!(feil.contains("gitt av assistenten"), "{feil}");
    }
    assert!(!rot.join("2025/laast.json").exists() && !rot.join("2025/config.yaml").exists());
    kjerne::bekreft_svar(rot, 2025, &kjerne::svaravtrykk(rot, 2025).unwrap()).unwrap();
    kjerne::veiviser_skriv(rot, 2025, false, "2026-02-01").unwrap();
    kjerne::skriv_config(rot, 2025, Some(0), None).unwrap();
}

/// Eieren har sett svarene i en dialog. Det assistenten endrer mens den står åpen, er ikke det
/// eieren bekrefter.
#[test]
fn svar_som_er_endret_etter_at_eieren_saa_dem_bekreftes_ikke() {
    use ekorn_core::vindu::steg;
    let t = mappe();
    let rot = t.path();
    for (valg, felt) in SVAR.iter() {
        svar(rot, valg, felt, true);
    }
    let sett = steg::bekreft_svarene(rot, 2025).unwrap();
    // Assistenten tar tilbake et svar og svarer noe annet.
    let siste = kjerne::ubekreftede(rot, 2025).last().unwrap().id.clone();
    kjerne::veiviser_angre(rot, 2025, Some(&siste)).unwrap();
    svar(rot, "belop", &[("belop", "10")], true);
    for avtrykk in [sett.avtrykk.as_str(), ""] {
        let feil = steg::bekreft_og_skriv(rot, 2025, false, "bekreft", avtrykk, "2026-02-01").unwrap_err();
        assert!(feil.contains("endret etter at du så dem"), "{feil}");
    }
    assert!(!kjerne::ubekreftede(rot, 2025).is_empty() && !rot.join("2025/regnskap.md").exists());
    let naa = steg::bekreft_svarene(rot, 2025).unwrap();
    assert_ne!(naa.avtrykk, sett.avtrykk);
    steg::bekreft_og_skriv(rot, 2025, false, "bekreft", &naa.avtrykk, "2026-02-01").unwrap();
    assert!(rot.join("2025/regnskap.md").exists());

    // Det samme gjelder låsen: en fil som er endret mens spørsmålet står, låses ikke.
    let (_, sett) = steg::laas_spoersmaal(rot, 2025, "2026-07-01").unwrap();
    fs::write(rot.join("2025/notat.md"), "lagt til").unwrap();
    let feil = steg::laas(rot, 2025, &sett, "2026-07-01").unwrap_err();
    assert!(feil.contains("endret etter at du ble spurt") && !rot.join("2025/laast.json").exists(), "{feil}");
}
