//! `ekorn regnskapsforer <år>`: pakken til regnskapsføreren, og merknadene som kommer tilbake.

use std::fs;
use std::path::Path;
use std::process::Command;

use ekorn_core::kjerne::{self, Svarutfall};

const SELSKAP: &str = include_str!("../../../selskap.example.yaml");
const BANK: &str = include_str!("../../../bankeksport.example.csv");

fn klart_aar() -> tempfile::TempDir {
    let t = tempfile::tempdir().unwrap();
    let rot = t.path();
    fs::create_dir(rot.join("2025")).unwrap();
    fs::write(rot.join("selskap.yaml"), SELSKAP).unwrap();
    fs::write(rot.join("2025/bankeksport.csv"), BANK).unwrap();
    for (valg, felt) in [("ingen", vec![]), ("tall", vec![("andre_driftskostnader", "100")]), ("stemmer", vec![]), ("laan_inn", vec![]), ("vedtatt", vec![("vedtaksdato", "2025-06-01"), ("slag", "ordinaert"), ("fjor_godkjent", "2025-06-01")]), ("nei", vec![]), ("nei", vec![]), ("ja", vec![]), ("langsiktig", vec![]), ("oppgi", vec![("belop", "67413")]), ("ingen", vec![]), ("ingen", vec![])] {
        let s = kjerne::veiviser_naa(rot, 2025).unwrap().neste.unwrap();
        assert!(matches!(kjerne::veiviser_svar(rot, 2025, &s, valg, &felt).unwrap(), Svarutfall::Lagret(_)));
    }
    kjerne::veiviser_skriv(rot, 2025, false, "2026-02-01").unwrap();
    kjerne::skriv_protokoll(rot, 2025, "20.05.2026").unwrap();
    kjerne::skriv_config(rot, 2025, Some(5_000_000), None).unwrap();
    t
}

fn kjor(rot: &Path, sprak: &str, args: &[&str]) -> (i32, String) {
    let mut alle = vec!["--mappe", rot.to_str().unwrap()];
    alle.extend(args);
    let ut = Command::new(env!("CARGO_BIN_EXE_ekorn")).args(alle).env("EKORN_SPRAK", sprak).output().unwrap();
    (ut.status.code().unwrap(), String::from_utf8_lossy(&ut.stdout).into_owned() + &String::from_utf8_lossy(&ut.stderr))
}

#[test]
fn pakken_lages_og_merknadene_stopper_innsendingen_paa_begge_spraak() {
    let t = klart_aar();
    let rot = t.path();
    let (kode, ut) = kjor(rot, "nb", &["regnskapsforer", "2025"]);
    assert_eq!(kode, 0, "{ut}");
    assert!(ut.contains("regnskapsforer-2025") && ut.contains("Versjon:"), "{ut}");
    assert!(rot.join("regnskapsforer-2025/README.md").exists() && !rot.join("regnskapsforer-2025/selskap.yaml").exists());
    let (kode, ut) = kjor(rot, "en", &["accountant", "2025", "--zip", rot.join("rf.zip").to_str().unwrap()]);
    assert_eq!(kode, 0, "{ut}");
    assert!(ut.contains("The package for your accountant has been written to"), "{ut}");

    let (_, ut) = kjor(rot, "nb", &["regnskapsforer", "2025", "--merknader"]);
    assert!(ut.contains("Ingen merknader fra regnskapsføreren"), "{ut}");
    let svar = rot.join("svar.yaml");
    fs::write(&svar, "merknader:\n  - gjelder: generelt\n    status: mangler_dokument\n    kommentar: Send bankens årsoppgave.\n").unwrap();
    let (kode, ut) = kjor(rot, "nb", &["regnskapsforer", "2025", "--legg-inn", svar.to_str().unwrap()]);
    assert_eq!(kode, 0, "{ut}");
    let (kode, ut) = kjor(rot, "nb", &["regnskapsforer", "2025", "--merknader"]);
    assert_eq!(kode, 1, "{ut}");
    assert!(ut.contains("1 åpen merknad") && ut.contains("Mangler dokument: året generelt. Send bankens årsoppgave."), "{ut}");
    let (_, ut) = kjor(rot, "nb", &["status", "2025"]);
    assert!(ut.contains("1 åpen merknad fra regnskapsføreren"), "{ut}");
    let (_, ut) = kjor(rot, "en", &[]);
    assert!(ut.contains("1 open note from your accountant"), "{ut}");
    let (kode, ut) = kjor(rot, "nb", &["innsending", "2025"]);
    assert_ne!(kode, 0, "{ut}");
    assert!(ut.contains("åpen merknad") && ut.contains("Ingen filer er skrevet"), "{ut}");
    let (kode, ut) = kjor(rot, "en", &["innsending", "2025"]);
    assert_ne!(kode, 0);
    assert!(ut.contains("open note") && ut.contains("Send bankens årsoppgave"), "{ut}");
    let (kode, ut) = kjor(rot, "nb", &["regnskapsforer", "2025", "--til", "a", "--zip", "b.zip"]);
    assert_eq!(kode, 2, "{ut}");
}
