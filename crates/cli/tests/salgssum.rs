//! Et år der selskapet selger aksjer uten at salgssummen er betalt 31.12: gjennom kommandoene,
//! fra bankfila til filene til myndighetene. Tallene er syntetiske.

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

fn svar(rot: &Path, aar: &str, alle: &[&[&str]]) {
    for s in alle {
        let mut a = vec!["foer", aar, "--svar"];
        a.extend(*s);
        let (kode, ut) = kjor(rot, &a);
        assert_eq!(kode, 0, "{s:?}: {ut}");
    }
    let aar: i32 = aar.parse().unwrap();
    ekorn_core::kjerne::bekreft_svar(rot, aar, &ekorn_core::kjerne::svaravtrykk(rot, aar).unwrap()).unwrap();
}

/// Aksjene i Fjordheim (kostpris 50 000 kr) selges i 2025 for 80 000 kr, som betales i 2026.
/// Gevinsten er inntekt i 2025, og salgssummen står som kortsiktig fordring i det som sendes
/// inn. Året pengene kommer, er prøvd i crates/core/tests/salgssum.rs.
#[test]
fn et_aar_med_salgssum_til_gode_fra_bankfila_til_innsendingen() {
    let t = tempfile::tempdir().unwrap();
    let rot = t.path();
    for (navn, innhold) in [("selskap.yaml", SELSKAP), ("b.csv", "dato,beskrivelse,belop\n2025-03-31,Gebyr nettbank,-900\n")] {
        fs::write(rot.join(navn), innhold).unwrap();
    }
    let (kode, ut) = kjor(rot, &["foer", "2025", "--bank", "b.csv", "--neste"]);
    assert_eq!(kode, 0, "{ut}");
    svar(
        rot,
        "2025",
        &[
            &["fremfoert", "ingen"],
            &["fjor", "ingen"],
            &["kontoer", "nei"],
            &["utenfor_ekorn", "salg_ubetalt", "solgt=0", "kostpris=50000", "salgssum=80000"],
            &["salgssum", "ok"],
            &["saldo", "oppgi", "belop=49100"],
            &["ubetalte", "ingen"],
            &["utbytte", "ingen"],
        ],
    );
    let (kode, ut) = kjor(rot, &["foer", "2025", "--skriv"]);
    assert_eq!(kode, 0, "{ut}");
    let (kode, ut) = kjor(rot, &["sjekk", "2025"]);
    assert_eq!(kode, 0, "{ut}");
    // Salgsavtalen er påkrevd bilag: salget står ikke i banken.
    let (_, ut) = kjor(rot, &["bilag", "2025"]);
    assert!(ut.contains("Salgsavtale eller sluttseddel for aksjene"), "{ut}");
    // Salgssummen står på sin egen konto i hovedboken og i SAF-T.
    let spes = fs::read_to_string(rot.join("2025/spesifikasjoner.md")).unwrap();
    assert!(spes.contains("1575 Salgssum til gode"), "{spes}");
    let saft = fs::read_to_string(rot.join("2025/saf-t.xml")).unwrap();
    assert!(saft.contains("<AccountID>1575</AccountID>"), "{saft}");

    let (kode, ut) = kjor(rot, &["config", "2025", "--formuesverdi", "0"]);
    assert_eq!(kode, 0, "{ut}");
    let config = fs::read_to_string(rot.join("2025/config.yaml")).unwrap();
    assert!(config.contains("    kortsiktige_fordringer: 80000\n") && config.contains("  gevinst_ved_realisasjon_av_aksjer: 30000\n"), "{config}");
    // Aksjene er solgt: aksjenoten har ingen eierposter 31.12.
    assert!(!config.contains("Fjordheim"), "{config}");
    let (kode, ut) = kjor(rot, &["innsending", "2025", "--partsnummer", "123456"]);
    assert_eq!(kode, 0, "{ut}");
    let ns = fs::read_to_string(rot.join("2025/innsending/skattemelding_2025_999999999_naeringsspesifikasjon.xml")).unwrap();
    let i = ns.find("1570").unwrap_or_else(|| panic!("mangler 1570: {ns}"));
    assert!(ns[i..].chars().take(200).collect::<String>().contains("80000"), "{ns}");
    let under = fs::read_to_string(rot.join("2025/innsending/aarsregnskap_2025_999999999_underskjema.xml")).unwrap();
    assert!(under.contains(r#"<beskrivelse orid="29028">Kortsiktige fordringer</beskrivelse><aarets orid="282">80000</aarets>"#), "{under}");
    // Formuen: banken (49 100) og salgssummen til gode (80 000). Gevinsten er skattefri.
    let sm = fs::read_to_string(rot.join("2025/innsending/skattemelding_2025_999999999_skattemelding.xml")).unwrap();
    assert!(sm.contains("129100"), "{sm}");

}
