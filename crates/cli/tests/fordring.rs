//! Et år der et selskap vi eier aksjer i, har vedtatt et utbytte som ikke er betalt 31.12:
//! gjennom kommandoene, fra bankfila til filene til myndighetene. Tallene er syntetiske.

use std::fs;
use std::path::Path;
use std::process::Command;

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

fn kjor(rot: &Path, args: &[&str]) -> (i32, String) {
    let ut = Command::new(env!("CARGO_BIN_EXE_ekorn")).arg("--mappe").arg(rot).args(args).env("EKORN_LAGER", rot.join(".konfig")).env("EKORN_SPRAK", "nb").output().unwrap();
    (ut.status.code().unwrap(), String::from_utf8_lossy(&ut.stdout).into_owned() + &String::from_utf8_lossy(&ut.stderr))
}

/// Fjordheim vedtok 20 000 kr i utbytte til selskapet i 2025, betalt i 2026. Utbyttet er
/// inntekt i 2025, og står som kortsiktig fordring i det som sendes inn.
#[test]
fn et_aar_med_utbytte_til_gode_fra_bankfila_til_innsendingen() {
    let t = tempfile::tempdir().unwrap();
    let rot = t.path();
    for (navn, innhold) in [("selskap.yaml", SELSKAP), ("b.csv", "dato,beskrivelse,belop\n2025-03-31,Gebyr nettbank,-900\n")] {
        fs::write(rot.join(navn), innhold).unwrap();
    }
    let (kode, ut) = kjor(rot, &["foer", "2025", "--bank", "b.csv", "--neste"]);
    assert_eq!(kode, 0, "{ut}");
    let svar: [&[&str]; 8] = [
        &["fremfoert", "ingen"],
        &["fjor", "ingen"],
        &["kontoer", "nei"],
        &["utenfor_ekorn", "utbytte_til_gode", "post0=20000"],
        &["verdifall", "ja"],
        &["saldo", "oppgi", "belop=49100"],
        &["ubetalte", "ingen"],
        &["utbytte", "ingen"],
    ];
    for s in svar {
        let mut a = vec!["foer", "2025", "--svar"];
        a.extend(s);
        let (kode, ut) = kjor(rot, &a);
        assert_eq!(kode, 0, "{s:?}: {ut}");
    }
    ekorn_core::kjerne::bekreft_svar(rot, 2025, &ekorn_core::kjerne::svaravtrykk(rot, 2025).unwrap()).unwrap();
    let (kode, ut) = kjor(rot, &["foer", "2025", "--skriv"]);
    assert_eq!(kode, 0, "{ut}");
    let (kode, ut) = kjor(rot, &["sjekk", "2025"]);
    assert_eq!(kode, 0, "{ut}");
    // Protokollen fra selskapet som delte ut, er påkrevd bilag.
    let (_, ut) = kjor(rot, &["bilag", "2025"]);
    assert!(ut.contains("Protokollen fra generalforsamlingen i Fjordheim Teknologi AS"), "{ut}");
    let spes = fs::read_to_string(rot.join("2025/spesifikasjoner.md")).unwrap();
    assert!(spes.contains("1570"), "{spes}");

    let (kode, ut) = kjor(rot, &["config", "2025", "--formuesverdi", "50000"]);
    assert_eq!(kode, 0, "{ut}");
    let config = fs::read_to_string(rot.join("2025/config.yaml")).unwrap();
    assert!(config.contains("    kortsiktige_fordringer: 20000\n") && config.contains("  utbytte_fra_andre_aksjer: 20000\n"), "{config}");
    let (kode, ut) = kjor(rot, &["innsending", "2025", "--partsnummer", "123456"]);
    assert_eq!(kode, 0, "{ut}");
    let ns = fs::read_to_string(rot.join("2025/innsending/skattemelding_2025_999999999_naeringsspesifikasjon.xml")).unwrap();
    let i = ns.find("1570").unwrap_or_else(|| panic!("mangler 1570: {ns}"));
    assert!(ns[i..].chars().take(200).collect::<String>().contains("20000"), "{ns}");
    let under = fs::read_to_string(rot.join("2025/innsending/aarsregnskap_2025_999999999_underskjema.xml")).unwrap();
    assert!(under.contains(r#"<beskrivelse orid="29028">Kortsiktige fordringer</beskrivelse><aarets orid="282">20000</aarets>"#), "{under}");
    // Formuen: verdien av aksjene (50 000), banken (49 100) og utbyttet til gode (20 000).
    let sm = fs::read_to_string(rot.join("2025/innsending/skattemelding_2025_999999999_skattemelding.xml")).unwrap();
    assert!(sm.contains("119100"), "{sm}");
}
