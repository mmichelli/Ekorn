//! Et helt år med konto hos megler gjennom kommandoene: fra bankfila og fila fra megleren
//! til filene til myndighetene. Selskapet og tallene er syntetiske.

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
  bankinnskudd: 100000
  annen_egenkapital: 70000
"#;

const BANK: &str = "dato,beskrivelse,belop\n2025-02-01,Til Nordnet,-50000\n2025-03-31,Gebyr nettbank,-300\n2025-11-02,Fra Nordnet,5000\n";
const MEGLER: &str = "dato;type;verdipapir;isin;antall;belop
2025-02-02;innskudd;;;;50000
2025-02-03;kjop;Equinor;NO0010096985;100;30029
2025-05-20;utbytte;Equinor;NO0010096985;;400
2025-06-30;gebyr;;;;99
2025-09-01;salg;Equinor;NO0010096985;40;13000
2025-11-01;uttak;;;;5000
";

fn kjor(rot: &Path, args: &[&str]) -> (i32, String) {
    let ut = Command::new(env!("CARGO_BIN_EXE_ekorn")).arg("--mappe").arg(rot).args(args).env("EKORN_LAGER", rot.join(".konfig")).env("EKORN_SPRAK", "nb").output().unwrap();
    (ut.status.code().unwrap(), String::from_utf8_lossy(&ut.stdout).into_owned() + &String::from_utf8_lossy(&ut.stderr))
}

/// 100 Equinor kjøpes, 40 selges med gevinst, og de 60 som står igjen er verdt 15 000 kr,
/// 3 017,40 kr under kostpris.
#[test]
fn et_aar_med_megler_fra_filene_til_innsendingen() {
    let t = tempfile::tempdir().unwrap();
    let rot = t.path();
    for (navn, innhold) in [("selskap.yaml", SELSKAP), ("b.csv", BANK), ("m.csv", MEGLER)] {
        fs::write(rot.join(navn), innhold).unwrap();
    }
    let (kode, ut) = kjor(rot, &["foer", "2025", "--bank", "b.csv", "--megler", "m.csv", "--neste"]);
    assert_eq!(kode, 0, "{ut}");
    let svar: [&[&str]; 10] = [
        &["fremfoert", "ingen"],
        &["fjor", "ingen"],
        &["kontoer", "nei"],
        &["utenfor_ekorn", "nei"],
        &["megler_papirer", "ja"],
        &["megler_saldo", "oppgi", "belop=28272"],
        &["markedsverdi", "oppgi", "NO0010096985=15000"],
        &["saldo", "oppgi", "belop=54700"],
        &["ubetalte", "ingen"],
        &["utbytte", "ingen"],
    ];
    for s in svar {
        let mut a = vec!["foer", "2025", "--svar"];
        a.extend(s);
        let (kode, ut) = kjor(rot, &a);
        assert_eq!(kode, 0, "{s:?}: {ut}");
    }
    // Svar uten tastatur er forslag: eieren bekrefter dem før regnskapet skrives.
    ekorn_core::kjerne::bekreft_svar(rot, 2025, &ekorn_core::kjerne::svaravtrykk(rot, 2025).unwrap()).unwrap();
    let (kode, ut) = kjor(rot, &["foer", "2025", "--skriv"]);
    assert_eq!(kode, 0, "{ut}");

    let (kode, ut) = kjor(rot, &["config", "2025"]);
    assert_eq!(kode, 0, "{ut}");
    assert!(ut.contains("bare børsnoterte aksjer") && ut.contains("15 000"), "{ut}");
    let config = fs::read_to_string(rot.join("2025/config.yaml")).unwrap();
    for linje in ["  nedskrivning_av_finansielle_eiendeler: 3017.40\n", "      markedsbaserte_aksjer: 15000\n", "      innskudd_hos_megler: 28272\n", "  formuesverdi_aksjer: 0\n", "  markedsverdi_boersnoterte_aksjer: 15000\n"] {
        assert!(config.contains(linje), "mangler {linje:?} i\n{config}");
    }

    let (kode, ut) = kjor(rot, &["innsending", "2025", "--partsnummer", "123456"]);
    assert_eq!(kode, 0, "{ut}");
    let filer: Vec<String> = fs::read_dir(rot.join("2025/innsending")).unwrap().map(|f| f.unwrap().file_name().to_string_lossy().into_owned()).collect();
    let les = |navn: &str| fs::read_to_string(rot.join("2025/innsending").join(navn)).unwrap_or_else(|_| panic!("mangler {navn} i {filer:?}"));
    let under = les("aarsregnskap_2025_999999999_underskjema.xml");
    assert!(under.contains("<markedsbaserteAksjer>") && under.contains("Innskudd hos megler") && under.contains("Nedskrivning av finansielle eiendeler"), "{under}");
    let ns = les("skattemelding_2025_999999999_naeringsspesifikasjon.xml");
    assert!(ns.contains("<id>1810</id>") && ns.contains("<id>8115</id>") && ns.contains("regnskapsmessigNedskrivningPaaFinansielleInstrumenter"), "{ns}");
}

/// Aksjer i et svensk selskap: utbyttet på 1 000 kr er trukket for 150 kr i kildeskatt. Den
/// står i skattekostnaden, og kontrollen av skattemeldingen regner den ikke som norsk skatt.
#[test]
fn et_aar_med_kildeskatt_fra_filene_til_innsendingen() {
    let t = tempfile::tempdir().unwrap();
    let rot = t.path();
    let bank = "dato,beskrivelse,belop\n2025-02-01,Til megler,-50000\n2025-03-31,Gebyr nettbank,-300\n";
    let megler = "dato;type;verdipapir;isin;antall;belop\n2025-02-02;innskudd;;;;50000\n2025-02-03;kjop;Volvo B;SE0000115446;100;25000\n2025-04-10;utbytte;Volvo B;SE0000115446;;1000\n2025-04-10;kildeskatt;Volvo B;SE0000115446;;150\n";
    for (navn, innhold) in [("selskap.yaml", SELSKAP), ("b.csv", bank), ("m.csv", megler)] {
        fs::write(rot.join(navn), innhold).unwrap();
    }
    let (kode, ut) = kjor(rot, &["foer", "2025", "--bank", "b.csv", "--megler", "m.csv", "--neste"]);
    assert_eq!(kode, 0, "{ut}");
    let svar: [&[&str]; 10] = [
        &["fremfoert", "ingen"],
        &["fjor", "ingen"],
        &["kontoer", "nei"],
        &["utenfor_ekorn", "nei"],
        &["megler_papirer", "fond", "SE0000115446=aksje"],
        &["megler_saldo", "oppgi", "belop=25850"],
        &["markedsverdi", "oppgi", "SE0000115446=26000"],
        &["saldo", "oppgi", "belop=49700"],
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

    let (kode, ut) = kjor(rot, &["config", "2025"]);
    assert_eq!(kode, 0, "{ut}");
    let (kode, ut) = kjor(rot, &["innsending", "2025", "--partsnummer", "123456"]);
    assert_eq!(kode, 0, "{ut}");
    assert!(ut.contains("150 kr i kildeskatt trukket i utlandet") && !ut.contains("Merk: ført skattekostnad"), "{ut}");
    let under = fs::read_to_string(rot.join("2025/innsending/aarsregnskap_2025_999999999_underskjema.xml")).unwrap();
    assert!(under.contains("Skattekostnad på ordinært resultat"), "{under}");
    let ns = fs::read_to_string(rot.join("2025/innsending/skattemelding_2025_999999999_naeringsspesifikasjon.xml")).unwrap();
    assert!(ns.contains("positivSkattekostnad"), "{ns}");
}
