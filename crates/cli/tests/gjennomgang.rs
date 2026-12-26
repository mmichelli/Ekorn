//! `ekorn gjennomgang <år>`: én samlet oversikt for den som skal se over regnskapet,
//! regnskapsfører eller en språkmodell. Den skiller det som er maskinelt kontrollert fra
//! det som bygger på brukerens svar, og skriver ingenting til årsmappa.

use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

const SELSKAP: &str = include_str!("../../../selskap.example.yaml");
const BANK: &str = include_str!("../../../bankeksport.example.csv");
const SVAR: &str = "1\n2\n100\n\n\n\n\n\n\n\n1\n1\n2\n01.06.2025\n1\n01.06.2025\n1\n1\n1\n1\n67413\n1\n1\nj\n";

fn kjor(rot: &Path, args: &[&str], inn: &str) -> (i32, String) {
    let mut barn = Command::new(env!("CARGO_BIN_EXE_ekorn")).env("EKORN_PROEVE_TASTATUR", "1").arg("--mappe").arg(rot).args(args).env("EKORN_LAGER", rot.join(".konfig")).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    // Avslutter programmet før det leser, er det ikke en feil i testen.
    let _ = barn.stdin.take().unwrap().write_all(inn.as_bytes());
    let ut = barn.wait_with_output().unwrap();
    (ut.status.code().unwrap(), String::from_utf8_lossy(&ut.stdout).into_owned() + &String::from_utf8_lossy(&ut.stderr))
}

fn foert() -> tempfile::TempDir {
    let t = tempfile::tempdir().unwrap();
    fs::create_dir(t.path().join("2025")).unwrap();
    fs::write(t.path().join("selskap.yaml"), SELSKAP).unwrap();
    fs::write(t.path().join("2025/bankeksport.csv"), BANK).unwrap();
    assert_eq!(kjor(t.path(), &["foer", "2025"], SVAR).0, 0);
    t
}

fn filer(mappe: &Path) -> Vec<String> {
    let mut navn: Vec<String> = fs::read_dir(mappe).unwrap().map(|f| f.unwrap().file_name().into_string().unwrap()).collect();
    navn.sort();
    navn
}

#[test]
fn oversikten_har_alt_en_som_ser_over_trenger() {
    let t = foert();
    let foer = filer(&t.path().join("2025"));
    let (kode, ut) = kjor(t.path(), &["gjennomgang", "2025"], "");
    assert_eq!(kode, 0, "{ut}");
    for del in [
        "# Gjennomgang 2025, Eksempel Holding AS",
        "## Til deg som ser over",
        "## Det som bygger på eierens svar",
        "## Det reglene avgjorde",
        "## Åpningsbalansen",
        "## Årets tall",
        "## Skatteberegningen",
        "## Kontroller Ekorn har kjørt",
        "## Det Ekorn ikke kan kontrollere",
        "## Logg",
    ] {
        assert!(ut.contains(del), "mangler «{del}»:\n{ut}");
    }
    // Skjønnet: spørsmålet, det som ble svart, og det som ble valgt bort.
    assert!(ut.contains("15.06.2025 gikk det ut 10 000 kr med teksten «Utbytte til aksjonaer»"), "{ut}");
    assert!(ut.contains("Svar: Utbytte vedtatt i år, med vedtak datert senest 15.06.2025"), "{ut}");
    assert!(ut.contains("Ikke valgt: Nedbetaling av lånet selskapet har fra deg"), "{ut}");
    assert!(ut.contains("asl 8-1"), "{ut}");
    // Reglene: hver automatisk føring med regelen.
    assert!(ut.contains("| 2025-01-15 | Gebyr kontohold | -50 | Andre driftskostnader | Gebyr fra banken er en driftskostnad. |"), "{ut}");
    // Tallene og kontrollene.
    assert!(ut.contains("| Årsresultat | 12 350 kr |") && ut.contains("| Skattepliktig inntekt før fremført underskudd | 288 kr |"), "{ut}");
    assert!(ut.contains("regnskap.md er identisk med det bankeksporten og svarene gir"), "{ut}");
    assert!(ut.contains("Ingen avvik"), "{ut}");
    assert!(!ut.contains("01010112345"), "fødselsnummer skal ikke i oversikten");
    // Ingenting er skrevet til årsmappa.
    assert_eq!(filer(&t.path().join("2025")), foer);
}

#[test]
fn et_regnskap_som_er_endret_for_haand_etterpaa_flagges() {
    let t = foert();
    let sti = t.path().join("2025/regnskap.md");
    fs::write(&sti, fs::read_to_string(&sti).unwrap().replace("| Andre driftskostnader | 125 |", "| Andre driftskostnader | 225 |")).unwrap();
    let (kode, ut) = kjor(t.path(), &["gjennomgang", "2025"], "");
    assert_eq!(kode, 1, "{ut}");
    assert!(ut.contains("regnskap.md er endret etter at veiviseren skrev den"), "{ut}");
    assert!(ut.contains("Andre driftskostnader: regnskap.md har 225 kr, modellen gir 125 kr."), "{ut}");
}

#[test]
fn virker_for_et_laast_aar_og_kan_skrives_til_fil() {
    let t = foert();
    assert_eq!(kjor(t.path(), &["laas", "2025", "--ja"], "").0, 0);
    let ut_fil = t.path().join("gjennomgang-2025.md");
    let (kode, ut) = kjor(t.path(), &["gjennomgang", "2025", "--til", ut_fil.to_str().unwrap()], "");
    assert_eq!(kode, 0, "{ut}");
    let innhold = fs::read_to_string(&ut_fil).unwrap();
    assert!(innhold.contains("2025 er låst") && innhold.contains("## Det som bygger på eierens svar"), "{innhold}");
    // Låsen er urørt.
    assert_eq!(kjor(t.path(), &["kontroller"], "").0, 0);
}

#[test]
fn et_aar_foert_uten_veiviseren_gjennomgaas_fra_regnskapet() {
    let t = foert();
    fs::remove_file(t.path().join("2025/svar.yaml")).unwrap();
    fs::remove_file(t.path().join("2025/bankeksport.csv")).unwrap();
    let (kode, ut) = kjor(t.path(), &["gjennomgang", "2025"], "");
    assert_eq!(kode, 0, "{ut}");
    assert!(ut.contains("ikke ført med veiviseren") || ut.contains("Svarene fra veiviseren finnes ikke"), "{ut}");
    assert!(ut.contains("## Transaksjonene") && ut.contains("| 2025-06-15 | Utbytte til aksjonaer |"), "{ut}");
    assert!(ut.contains("## Årets tall"), "{ut}");
}

#[test]
fn uten_regnskap_sier_den_hva_som_mangler() {
    let t = tempfile::tempdir().unwrap();
    fs::create_dir(t.path().join("2025")).unwrap();
    let (kode, ut) = kjor(t.path(), &["gjennomgang", "2025"], "");
    assert_eq!(kode, 2);
    assert!(ut.contains("Fant ikke 2025/regnskap.md"), "{ut}");
}

#[test]
fn et_aar_som_er_stoppet_gir_likevel_noe_aa_ta_med_til_regnskapsfoerer() {
    let t = tempfile::tempdir().unwrap();
    fs::create_dir(t.path().join("2025")).unwrap();
    fs::write(t.path().join("selskap.yaml"), SELSKAP).unwrap();
    fs::write(t.path().join("2025/bankeksport.csv"), format!("{BANK}2025-10-03,Innbetaling emisjon kapitalforhøyelse,40000\n")).unwrap();
    for s in [vec!["fremfoert", "ingen"], vec!["fjor", "ingen"], vec!["linje-3", "laan_inn"], vec!["linje-4", "nedbetaling"], vec!["linje-8", "kapitalforhoyelse"]] {
        let mut a = vec!["foer", "2025", "--svar"];
        a.extend(s);
        kjor(t.path(), &a, "");
    }
    let (kode, ut) = kjor(t.path(), &["gjennomgang", "2025"], "");
    assert_eq!(kode, 1, "{ut}");
    assert!(ut.contains("er ikke ferdig ført") && ut.contains("## Hvorfor året ikke er ferdig"), "{ut}");
    assert!(ut.contains("Kapitalforhøyelse eller annet innskudd av egenkapital"), "{ut}");
    // Det som er gjort så langt følger med.
    assert!(ut.contains("Svar: Nedbetaling av lånet selskapet har fra deg") && ut.contains("Gebyr fra banken er en driftskostnad."), "{ut}");
    assert!(ut.contains("## Bankeksporten") && ut.contains("| 2025-10-03 | Innbetaling emisjon kapitalforhøyelse | 40 000 |"), "{ut}");
    assert!(!ut.contains("## Skatteberegningen"), "{ut}");
}

#[test]
fn et_svar_som_strider_mot_teksten_i_banken_staar_oeverst() {
    let t = tempfile::tempdir().unwrap();
    fs::create_dir(t.path().join("2025")).unwrap();
    fs::write(t.path().join("selskap.yaml"), SELSKAP).unwrap();
    fs::write(t.path().join("2025/bankeksport.csv"), "dato,beskrivelse,belop\n2025-10-03,Innbetaling emisjon kapitalforhøyelse,40000\n").unwrap();
    for s in [vec!["fremfoert", "ingen"], vec!["fjor", "ingen"], vec!["linje-1", "laan_inn"], vec!["kontoer", "nei"], vec!["utenfor_ekorn", "nei"], vec!["verdifall", "ja"], vec!["laan", "langsiktig"], vec!["saldo", "oppgi", "belop=85000"], vec!["ubetalte", "ingen"], vec!["utbytte", "ingen"]] {
        let mut a = vec!["foer", "2025", "--svar"];
        a.extend(s);
        assert_eq!(kjor(t.path(), &a, "").0, 0);
    }
    // Svarene kom uten tastatur, og eieren bekrefter dem (som i appen).
    ekorn_core::kjerne::bekreft_svar(t.path(), 2025, &ekorn_core::kjerne::svaravtrykk(t.path(), 2025).unwrap()).unwrap();
    assert_eq!(kjor(t.path(), &["foer", "2025", "--skriv"], "").0, 0);
    let (_, ut) = kjor(t.path(), &["gjennomgang", "2025"], "");
    let merk = ut.find("## Merk særlig").expect("egen seksjon");
    assert!(merk < ut.find("## Det som bygger på eierens svar").unwrap());
    assert!(ut.contains("Teksten i banken tyder på en kapitalforhøyelse eller tilleggsinnbetaling, men eieren svarte «Penger fra eier til selskapet (lån)»"), "{ut}");
}

#[test]
fn bankeksport_endret_etter_skriving_er_et_funn() {
    let t = foert();
    fs::write(t.path().join("2025/bankeksport.csv"), BANK.replace("Gebyr kontohold,-50", "Gebyr kontohold,-150")).unwrap();
    let (kode, ut) = kjor(t.path(), &["gjennomgang", "2025"], "");
    assert_eq!(kode, 1, "{ut}");
    assert!(ut.contains("funn som må avklares") && ut.contains("er ikke lenger det veiviseren gir"), "{ut}");
    assert!(!ut.contains("**Ingen avvik.**"), "{ut}");
}
