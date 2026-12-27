//! `ekorn innsending <år>`: skriver filene til myndighetene fra `<år>/config.yaml`,
//! uten å sende noe. Hvert dokument kontrolleres for seg.

use std::fs;
use std::path::Path;
use std::process::Command;

const GOLDEN: &str = include_str!("../../../tests/fixtures/config.golden.yaml");
const TO_EIERE: &str = include_str!("../../../tests/fixtures/innsending/aksjonaerregister/v-to-eiere.yaml");
const HOVED: &str = include_str!("../../../tests/fixtures/innsending/aksjonaerregister/golden.hovedskjema.xml");
const UNDER: &str = include_str!("../../../tests/fixtures/innsending/aksjonaerregister/golden.underskjema_1.xml");

fn mappe(config: Option<&str>) -> tempfile::TempDir {
    let t = tempfile::tempdir().unwrap();
    fs::create_dir(t.path().join("2025")).unwrap();
    if let Some(c) = config {
        fs::write(t.path().join("2025/config.yaml"), c).unwrap();
    }
    t
}

fn kjor(rot: &Path, ekstra: &[&str]) -> (i32, String) {
    let mut args = vec!["--mappe", rot.to_str().unwrap(), "innsending", "2025"];
    args.extend(ekstra);
    let ut = Command::new(env!("CARGO_BIN_EXE_ekorn")).args(args).output().unwrap();
    (ut.status.code().unwrap(), String::from_utf8_lossy(&ut.stdout).into_owned() + &String::from_utf8_lossy(&ut.stderr))
}

fn filer(mappe: &Path) -> Vec<String> {
    let mut navn: Vec<String> = fs::read_dir(mappe).map(|d| d.map(|f| f.unwrap().file_name().into_string().unwrap()).collect()).unwrap_or_default();
    navn.sort();
    navn
}

#[test]
fn skriver_alle_filene_og_sender_ingenting() {
    let t = mappe(Some(GOLDEN));
    let (kode, ut) = kjor(t.path(), &[]);
    assert_eq!(kode, 0, "{ut}");
    let ut_mappe = t.path().join("2025/innsending");
    assert_eq!(filer(&ut_mappe), ["aarsregnskap_2025_123456789_aksjenote.pdf", "aarsregnskap_2025_123456789_hovedskjema.xml", "aarsregnskap_2025_123456789_underskjema.xml", "aksjonaerregister_2025_123456789_hovedskjema.xml", "aksjonaerregister_2025_123456789_underskjema_1.xml", "grunnlag.txt"]);
    assert_eq!(fs::read_to_string(ut_mappe.join("aksjonaerregister_2025_123456789_hovedskjema.xml")).unwrap(), HOVED);
    assert_eq!(fs::read_to_string(ut_mappe.join("aksjonaerregister_2025_123456789_underskjema_1.xml")).unwrap(), UNDER);
    assert!(ut.contains("Årsregnskap: 3 filer skrevet til 2025/innsending."), "{ut}");
    assert!(ut.contains("Aksjonærregisteroppgave: 2 filer skrevet til 2025/innsending."), "{ut}");
    assert!(ut.contains("Ingenting er sendt."), "{ut}");
    assert!(!ut.contains("24847799354"), "fødselsnummer skal ikke skrives til skjermen: {ut}");
}

#[test]
fn feil_i_ett_dokument_stopper_bare_det() {
    let t = mappe(Some(&GOLDEN.replace("24847799354", "24847799355")));
    let (kode, ut) = kjor(t.path(), &[]);
    assert_eq!(kode, 1, "{ut}");
    assert_eq!(filer(&t.path().join("2025/innsending")), ["aarsregnskap_2025_123456789_aksjenote.pdf", "aarsregnskap_2025_123456789_hovedskjema.xml", "aarsregnskap_2025_123456789_underskjema.xml", "grunnlag.txt"]);
    assert!(ut.contains("Aksjonærregisteroppgave: 1 feil, ingen filer skrevet:"), "{ut}");
    assert!(ut.contains("  - Fødselsnummeret for Kari Nordmann har ugyldige kontrollsifre."), "{ut}");
    assert!(!ut.contains("24847799355"), "{ut}");
}

#[test]
fn gamle_filer_blir_ikke_liggende() {
    let t = mappe(Some(TO_EIERE));
    assert_eq!(kjor(t.path(), &[]).0, 0);
    let ut_mappe = t.path().join("2025/innsending");
    assert!(ut_mappe.join("aksjonaerregister_2025_123456789_underskjema_2.xml").exists());
    fs::write(ut_mappe.join("notat.txt"), "mitt").unwrap();
    fs::write(t.path().join("2025/config.yaml"), GOLDEN).unwrap();
    assert_eq!(kjor(t.path(), &[]).0, 0);
    let igjen = filer(&ut_mappe);
    assert!(!igjen.contains(&"aksjonaerregister_2025_123456789_underskjema_2.xml".to_string()), "{igjen:?}");
    assert!(igjen.contains(&"notat.txt".to_string()), "andre filer skal få ligge: {igjen:?}");
    // Blir oppgaven ugyldig, fjernes også de gamle filene: de skal ikke kunne sendes ved en feil.
    fs::write(t.path().join("2025/config.yaml"), GOLDEN.replace("24847799354", "24847799355")).unwrap();
    assert_eq!(kjor(t.path(), &[]).0, 1);
    assert!(!filer(&ut_mappe).iter().any(|f| f.starts_with("aksjonaerregister_")));
}

#[test]
fn uten_config_gir_kode_2() {
    let t = mappe(None);
    let (kode, ut) = kjor(t.path(), &[]);
    assert_eq!(kode, 2, "{ut}");
    assert!(ut.contains("Fant ikke 2025/config.yaml"), "{ut}");
}

#[test]
fn config_for_et_annet_aar_avvises() {
    let t = mappe(Some(&GOLDEN.replace("regnskapsaar: 2025", "regnskapsaar: 2024")));
    let (kode, ut) = kjor(t.path(), &[]);
    assert_eq!(kode, 2, "{ut}");
    assert!(ut.contains("2025/config.yaml gjelder 2024, ikke 2025."), "{ut}");
    assert!(!t.path().join("2025/innsending").exists());
}

#[test]
fn uleselig_del_av_config_stopper_bare_det_dokumentet() {
    let t = mappe(Some(&GOLDEN.replace("antall_aksjer: 1000", "antall_aksjer: mange")));
    let (kode, ut) = kjor(t.path(), &[]);
    assert_eq!(kode, 1, "{ut}");
    assert!(ut.contains("  - config.yaml kan ikke leses: aksjonaerer[1].antall_aksjer må være et heltall (fikk «mange»)."), "{ut}");
    assert!(ut.contains("Årsregnskap: 3 filer skrevet"), "{ut}");
}

#[test]
fn et_laast_aar_faar_ingen_nye_filer() {
    let t = mappe(Some(GOLDEN));
    fs::write(t.path().join("2025/laast.json"), "{}").unwrap();
    let (kode, ut) = kjor(t.path(), &[]);
    assert_eq!(kode, 2, "{ut}");
    assert!(ut.contains("2025 er låst"), "{ut}");
    assert!(ut.contains("--til"), "{ut}");
    assert!(!t.path().join("2025/innsending").exists());
    // Med --til skrives filene et annet sted, og årsmappa røres ikke.
    let ute = tempfile::tempdir().unwrap();
    let (kode, ut) = kjor(t.path(), &["--til", ute.path().to_str().unwrap()]);
    assert_eq!(kode, 0, "{ut}");
    assert_eq!(filer(ute.path()).len(), 5);
    assert_eq!(filer(&t.path().join("2025")), ["config.yaml", "laast.json"]);
}

// --- Skattemeldingen ---------------------------------------------------------------

#[test]
fn skattemeldingen_kontrolleres_og_skatten_vises() {
    let t = mappe(Some(GOLDEN));
    let (kode, ut) = kjor(t.path(), &[]);
    assert_eq!(kode, 0, "{ut}");
    assert!(ut.contains("Skattemelding: kontrollert. Beregnet skatt 63 kr, ført skattekostnad 63 kr."), "{ut}");
    assert!(ut.contains("henter Ekorn partsnummeret, Skatteetatens nummer for selskapet, selv."), "{ut}");
    assert!(!filer(&t.path().join("2025/innsending")).iter().any(|f| f.starts_with("skattemelding_")));
}

#[test]
fn med_partsnummer_skrives_skattemeldingen() {
    // Fasiten er laget uten oppgitt formuesverdi. For Ekorn er 0 et tall, så linja må bort.
    let t = mappe(Some(&GOLDEN.replace("  formuesverdi_aksjer: 0\n", "")));
    let (kode, ut) = kjor(t.path(), &["--partsnummer", "123456"]);
    assert_eq!(kode, 0, "{ut}");
    let m = t.path().join("2025/innsending");
    let skatt: Vec<String> = filer(&m).into_iter().filter(|f| f.starts_with("skattemelding_")).collect();
    assert_eq!(skatt, ["skattemelding_2025_123456789_konvolutt.xml", "skattemelding_2025_123456789_naeringsspesifikasjon.xml", "skattemelding_2025_123456789_skattemelding.xml"]);
    assert_eq!(fs::read_to_string(m.join("skattemelding_2025_123456789_skattemelding.xml")).unwrap(), include_str!("../../../tests/fixtures/innsending/skattemelding/golden.skattemelding.xml"));
    assert_eq!(fs::read_to_string(m.join("skattemelding_2025_123456789_naeringsspesifikasjon.xml")).unwrap(), include_str!("../../../tests/fixtures/innsending/skattemelding/golden.naeringsspesifikasjon.xml"));
    assert!(ut.contains("Skattemelding: 3 filer skrevet til 2025/innsending."), "{ut}");
    // Uten partsnummer neste gang blir ikke de gamle filene liggende.
    assert_eq!(kjor(t.path(), &[]).0, 0);
    assert!(!filer(&m).iter().any(|f| f.starts_with("skattemelding_")));
}

#[test]
fn partsnummeret_maa_vaere_et_tall() {
    let t = mappe(Some(GOLDEN));
    let (kode, ut) = kjor(t.path(), &["--partsnummer", "abc"]);
    assert_eq!(kode, 2, "{ut}");
    assert!(ut.contains("--partsnummer"), "{ut}");
}

#[test]
fn avvik_mellom_foert_og_beregnet_skatt_meldes_uten_aa_stoppe() {
    // 100 kr mer i skattekostnad enn beregningen gir, tatt fra årets resultat så balansen
    // fortsatt går opp.
    let yaml = GOLDEN.replace("skattekostnad: 63", "skattekostnad: 163").replace("betalbar_skatt: 63", "betalbar_skatt: 163").replace("annen_egenkapital: 17350", "annen_egenkapital: 17250");
    assert_ne!(yaml, GOLDEN);
    let t = mappe(Some(&yaml));
    let (kode, ut) = kjor(t.path(), &[]);
    assert_eq!(kode, 0, "{ut}");
    assert!(ut.contains("Merk: ført skattekostnad er 163 kr, mens beregningen gir 63 kr."), "{ut}");
}

#[test]
fn feil_i_skattevalgene_stopper_skattemeldingen() {
    let t = mappe(Some(&GOLDEN.replace("anvend_fritaksmetoden: true", "anvend_fritaksmetoden: kanskje")));
    let (kode, ut) = kjor(t.path(), &["--partsnummer", "123456"]);
    assert_eq!(kode, 1, "{ut}");
    assert!(ut.contains("Skattemelding: 1 feil, ingen filer skrevet:"), "{ut}");
    assert!(ut.contains("skattemelding.anvend_fritaksmetoden må være true eller false (fikk «kanskje»)."), "{ut}");
    assert!(ut.contains("Årsregnskap: 3 filer skrevet"), "{ut}");
}
