//! Det en ny bruker møter: hva `ekorn` sier uten argumenter, hjelpen, og at ingenting
//! ugjenkallelig skjer uten et spørsmål.

use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

const SELSKAP: &str = include_str!("../../../selskap.example.yaml");
const BANK: &str = include_str!("../../../bankeksport.example.csv");

fn kjor(rot: &Path, args: &[&str], inn: &str) -> (i32, String) {
    let mut barn = Command::new(env!("CARGO_BIN_EXE_ekorn")).env("EKORN_PROEVE_TASTATUR", "1").arg("--mappe").arg(rot).args(args).env("EKORN_LAGER", rot.join(".konfig")).env("EKORN_UTSEENDE", std::env::temp_dir().join(format!("ekorn-hjelp-{}", std::process::id()))).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    // Avslutter programmet før det leser, er det ikke en feil i testen.
    let _ = barn.stdin.take().unwrap().write_all(inn.as_bytes());
    let ut = barn.wait_with_output().unwrap();
    (ut.status.code().unwrap(), String::from_utf8_lossy(&ut.stdout).into_owned() + &String::from_utf8_lossy(&ut.stderr))
}

#[test]
fn en_tom_mappe_faar_en_start_her() {
    let t = tempfile::tempdir().unwrap();
    let (kode, ut) = kjor(t.path(), &[], "");
    assert_eq!(kode, 0, "{ut}");
    assert!(ut.contains("Start her") && ut.contains("selskap.yaml") && ut.contains("ekorn foer"), "{ut}");
    // Med selskapet på plass, men ingen år: neste steg er bankeksporten.
    fs::write(t.path().join("selskap.yaml"), SELSKAP).unwrap();
    let (_, ut) = kjor(t.path(), &[], "");
    assert!(ut.contains("--bank"), "{ut}");
    assert!(!ut.contains("Start her: lag selskap.yaml"), "{ut}");
}

#[test]
fn hjelpen_forklarer_kommandoene_i_rekkefoelge() {
    let t = tempfile::tempdir().unwrap();
    for arg in ["hjelp", "--help", "-h", "help"] {
        let (kode, ut) = kjor(t.path(), &[arg], "");
        assert_eq!(kode, 0, "{arg}: {ut}");
        let (foer, laas) = (ut.find("ekorn foer").unwrap(), ut.find("ekorn laas").unwrap());
        assert!(foer < laas, "{ut}");
        for del in ["--angre", "--skriv", "--bank", "ekorn gjennomgang", "ekorn logg", "kan ikke angres"] {
            assert!(ut.contains(del), "mangler {del}: {ut}");
        }
    }
}

#[test]
fn en_ukjent_kommando_sier_det_og_foreslaar_den_naermeste() {
    let t = tempfile::tempdir().unwrap();
    let (kode, ut) = kjor(t.path(), &["fore", "2025"], "");
    assert_eq!(kode, 2);
    assert!(ut.contains("Ukjent kommando «fore»") && ut.contains("ekorn foer"), "{ut}");
    let (_, ut) = kjor(t.path(), &["las"], "");
    assert!(ut.contains("ekorn laas"), "{ut}");
}

#[test]
fn aa_laase_krever_en_bekreftelse() {
    let t = tempfile::tempdir().unwrap();
    fs::create_dir(t.path().join("2025")).unwrap();
    fs::write(t.path().join("selskap.yaml"), SELSKAP).unwrap();
    fs::write(t.path().join("2025/bankeksport.csv"), BANK).unwrap();
    assert_eq!(kjor(t.path(), &["foer", "2025"], "1\n2\n100\n\n\n\n\n\n\n\n1\n1\n2\n01.06.2025\n1\n01.06.2025\n1\n1\n1\n1\n67413\n1\n1\nj\n").0, 0);
    // Uten svar, eller med noe annet enn årstallet, låses ingenting.
    for inn in ["", "j\n", "2024\n"] {
        let (kode, ut) = kjor(t.path(), &["laas", "2025"], inn);
        assert_eq!(kode, 2, "{ut}");
        assert!(ut.contains("kan ikke angres") && ut.contains("Skriv 2025 for å låse"), "{ut}");
        assert!(ut.contains("protokoll.md finnes ikke"), "advarselen skal komme før spørsmålet: {ut}");
        assert!(!t.path().join("2025/laast.json").exists());
    }
    let (kode, ut) = kjor(t.path(), &["laas", "2025"], "2025\n");
    assert_eq!(kode, 0, "{ut}");
    assert!(t.path().join("2025/laast.json").exists());
}

#[test]
fn status_sier_fra_om_frister_som_har_gaatt_ut() {
    let t = tempfile::tempdir().unwrap();
    fs::create_dir(t.path().join("2023")).unwrap();
    fs::write(t.path().join("selskap.yaml"), SELSKAP).unwrap();
    fs::write(t.path().join("2023/bankeksport.csv"), "dato,beskrivelse,belop\n2023-01-15,Gebyr,-50\n").unwrap();
    let (_, ut) = kjor(t.path(), &[], "");
    assert!(ut.contains("Fristene for 2023 har gått ut") && ut.contains("31.07.2024"), "{ut}");
    // Fristene står før årene, så de ikke overses.
    assert!(ut.find("Fristene for 2023 har gått ut").unwrap() < ut.find("2023  ✓").or(ut.find("2023  ○")).unwrap(), "{ut}");
}

#[test]
fn innsending_uten_config_sier_hvordan_den_lages() {
    let t = tempfile::tempdir().unwrap();
    fs::create_dir(t.path().join("2025")).unwrap();
    let (kode, ut) = kjor(t.path(), &["innsending", "2025"], "");
    assert_eq!(kode, 2, "{ut}");
    assert!(ut.contains("Fant ikke 2025/config.yaml") && ut.contains("ekorn config 2025"), "{ut}");
}

#[test]
fn hele_veien_fra_bankfil_til_laast_aar_i_terminalen() {
    let t = tempfile::tempdir().unwrap();
    let rot = t.path();
    fs::write(rot.join("selskap.yaml"), SELSKAP.replace("01010112345", "24847799354")).unwrap();
    fs::write(rot.join("bank.csv"), BANK).unwrap();
    let (kode, ut) = kjor(rot, &["foer", "2025", "--bank", "bank.csv"], "1\n2\n100\n\n\n\n\n\n\n\n1\n1\n2\n01.06.2025\n1\n01.06.2025\n1\n1\n1\n1\n67413\n1\n1\nj\n");
    assert_eq!(kode, 0, "{ut}");
    // Protokollen spør om møtedatoen, og tar ikke en dato som ikke kan stemme.
    let (kode, ut) = kjor(rot, &["protokoll", "2025"], "i morgen\n31.12.2025\n20.05.2026\n");
    assert_eq!(kode, 0, "{ut}");
    assert!(ut.contains("Hvilken dato ble generalforsamlingen holdt") && ut.contains("er ikke en dato") && ut.contains("etter at året er slutt"), "{ut}");
    assert!(fs::read_to_string(rot.join("2025/protokoll.md")).unwrap().contains("**Dato for generalforsamling:** 20.05.2026"));
    // Config spør om formuesverdien, med forklaring.
    // «Vet ikke» gir et tallgrunnlag uten formuesverdien, og sier hvordan tallet oppgis senere.
    let (kode, ut) = kjor(rot, &["config", "2025"], "vet ikke\n");
    assert_eq!(kode, 0, "{ut}");
    assert!(ut.contains("Fjordheim Teknologi AS") && ut.contains("Skattemeldingen kan ikke lages før") && ut.contains("ekorn config 2025"), "{ut}");
    assert!(fs::read_to_string(rot.join("2025/config.yaml")).unwrap().contains("formuesverdi_aksjer: mangler"));
    let (kode, ut) = kjor(rot, &["config", "2025"], "femti\n50 000\n");
    assert_eq!(kode, 0, "{ut}");
    assert!(ut.contains("Formuesverdien av aksjene") && ut.contains("RF-1088") && ut.contains("er ikke et beløp"), "{ut}");
    let c = fs::read_to_string(rot.join("2025/config.yaml")).unwrap();
    assert!(c.contains("formuesverdi_aksjer: 50000") && c.contains("vedtaksdato: 2025-06-01"), "{c}");
    let (kode, ut) = kjor(rot, &["innsending", "2025"], "");
    assert_eq!(kode, 0, "{ut}");
    let (_, ut) = kjor(rot, &[], "");
    // Klar til innsending er ikke ferdig før de påkrevde bilagene er lagt ved.
    assert!(ut.contains("✓ Protokoll") && !ut.contains("✓ Klar til innsending") && ut.contains("påkrevde bilag mangler"), "{ut}");
    assert_eq!(kjor(rot, &["laas", "2025"], "2025\n").0, 0);
    // Alt står i loggen, og fødselsnummeret står bare i config.yaml og aksjonærregisterfilene.
    let (_, logg) = kjor(rot, &["logg"], "");
    for k in ["foer 2025", "protokoll 2025", "config 2025", "innsending 2025", "laas 2025"] {
        assert!(logg.contains(k), "mangler {k}: {logg}");
    }
    for fil in ["2025/regnskap.md", "2025/protokoll.md", "2025/svar.yaml", "logg/ekorn.jsonl", "2025/saf-t.xml"] {
        assert!(!fs::read_to_string(rot.join(fil)).unwrap().contains("24847799354"), "{fil}");
    }
}

#[test]
fn flagg_i_stedet_for_spoersmaal() {
    let t = tempfile::tempdir().unwrap();
    let rot = t.path();
    fs::write(rot.join("selskap.yaml"), SELSKAP.replace("01010112345", "24847799354")).unwrap();
    fs::write(rot.join("bank.csv"), BANK).unwrap();
    kjor(rot, &["foer", "2025", "--bank", "bank.csv"], "1\n2\n100\n\n\n\n\n\n\n\n1\n1\n2\n01.06.2025\n1\n01.06.2025\n1\n1\n1\n1\n67413\n1\n1\nj\n");
    assert_eq!(kjor(rot, &["protokoll", "2025", "--dato", "2026-05-20"], "").0, 0);
    assert_eq!(kjor(rot, &["config", "2025", "--formuesverdi", "0"], "").0, 0);
    // Uten svar skrives ingenting.
    fs::remove_file(rot.join("2025/config.yaml")).unwrap();
    let (kode, _) = kjor(rot, &["config", "2025"], "");
    assert_eq!(kode, 2);
    assert!(!rot.join("2025/config.yaml").exists());
}

#[test]
fn bilag_listes_og_legges_ved_fra_terminalen() {
    let t = tempfile::tempdir().unwrap();
    let rot = t.path();
    fs::write(rot.join("selskap.yaml"), SELSKAP).unwrap();
    fs::write(rot.join("bank.csv"), BANK).unwrap();
    let (kode, ut) = kjor(rot, &["foer", "2025", "--bank", "bank.csv"], "1\n2\n100\n\n\n\n\n\n\n\n1\n1\n2\n01.06.2025\n1\n01.06.2025\n1\n1\n1\n1\n67413\n1\n1\nj\n");
    assert_eq!(kode, 0, "{ut}");
    assert!(ut.contains("ekorn bilag 2025"), "veiviseren sier fra om bilagene: {ut}");
    let (kode, ut) = kjor(rot, &["bilag", "2025"], "");
    assert_eq!(kode, 0, "{ut}");
    assert!(ut.contains("Protokoll fra generalforsamlingen") && ut.contains("påkrevd") && ut.contains("mangler") && ut.contains("ekorn bilag 2025 <nr> <fil>") && ut.contains("5 år"), "{ut}");
    fs::write(rot.join("arsoppgave.pdf"), b"pdf").unwrap();
    let nr = ut.lines().find(|l| l.contains("Bankinnskudd 31.12")).map(|l| l.chars().filter(char::is_ascii_digit).take_while(|_| true).collect::<String>()).map(|d| d.chars().take(1).collect::<String>()).unwrap();
    let (kode, ut) = kjor(rot, &["bilag", "2025", &nr, "arsoppgave.pdf"], "");
    assert_eq!(kode, 0, "{ut}");
    assert!(ut.contains("Lagt ved"), "{ut}");
    let (_, ut) = kjor(rot, &["bilag", "2025"], "");
    assert!(ut.contains("✓") && ut.contains("arsoppgave.pdf"), "{ut}");
    let (kode, ut) = kjor(rot, &["bilag", "2025", "77", "arsoppgave.pdf"], "");
    assert_eq!(kode, 2, "{ut}");
    let (_, ut) = kjor(rot, &[], "");
    assert!(ut.contains("bilag mangler"), "{ut}");
    let (_, logg) = kjor(rot, &["logg"], "");
    assert!(logg.contains("bilag 2025"), "{logg}");
}

#[test]
fn start_lager_malen_og_statusen_viser_veien() {
    let t = tempfile::tempdir().unwrap();
    let (_, ut) = kjor(t.path(), &[], "");
    assert!(ut.contains("ekorn start"), "{ut}");
    let (kode, ut) = kjor(t.path(), &["start"], "");
    assert_eq!(kode, 0, "{ut}");
    assert!(t.path().join("selskap.yaml").exists() && ut.contains("Laget selskap.yaml"), "{ut}");
}

#[test]
fn protokoll_for_et_aar_som_ikke_er_foert_spoer_ikke_om_noe() {
    let t = tempfile::tempdir().unwrap();
    fs::write(t.path().join("selskap.yaml"), SELSKAP).unwrap();
    for kommando in ["protokoll", "config"] {
        let (kode, ut) = kjor(t.path(), &[kommando, "2025"], "20.05.2026\n");
        assert_eq!(kode, 2, "{ut}");
        assert!(ut.contains("ekorn foer 2025") && !ut.contains("Hvilken dato") && !ut.contains("Formuesverdien av aksjene"), "{ut}");
    }
}

#[test]
fn et_endret_laast_aar_vises_i_statusen_og_neste_aar_foreslaas() {
    let t = tempfile::tempdir().unwrap();
    let rot = t.path();
    fs::write(rot.join("selskap.yaml"), SELSKAP.replace("01010112345", "24847799354")).unwrap();
    fs::write(rot.join("bank.csv"), BANK.replace("2025-", "2024-")).unwrap();
    let (kode, ut) = kjor(rot, &["foer", "2024", "--bank", "bank.csv"], "1\n2\n100\n\n\n\n\n\n\n\n1\n1\n2\n01.06.2024\n1\n01.06.2024\n1\n1\n1\n1\n67413\n1\n1\nj\n");
    assert_eq!(kode, 0, "{ut}");
    assert_eq!(kjor(rot, &["laas", "2024", "--ja"], "").0, 0);
    let (_, ut) = kjor(rot, &[], "");
    assert!(ut.contains("2025 er over og kan føres") && !ut.contains("ET LÅST ÅR ER ENDRET") && !ut.contains("taggen"), "{ut}");
    // Bilagslista kan fortsatt leses.
    let (_, ut) = kjor(rot, &["bilag", "2024"], "");
    assert!(ut.contains("Bankinnskudd 31.12.2024"), "{ut}");
    fs::write(rot.join("2024/regnskap.md"), fs::read_to_string(rot.join("2024/regnskap.md")).unwrap() + "x").unwrap();
    let (_, ut) = kjor(rot, &[], "");
    assert!(ut.contains("ET LÅST ÅR ER ENDRET") && ut.contains("2024/regnskap.md"), "{ut}");
}

#[test]
fn et_ukjent_valg_avvises_med_det_naermeste_og_ingenting_skjer() {
    let t = tempfile::tempdir().unwrap();
    fs::write(t.path().join("selskap.yaml"), SELSKAP).unwrap();
    fs::write(t.path().join("x.csv"), BANK).unwrap();
    let (kode, ut) = kjor(t.path(), &["foer", "2025", "--bnk", "x.csv"], "");
    assert_eq!(kode, 2, "{ut}");
    assert_eq!(ut.trim(), "«--bnk» er ikke et valg for ekorn foer. Mente du --bank? Ingenting er endret.");
    assert!(!t.path().join("2025").exists(), "ingenting er hentet inn");
    for (args, venter) in [
        (&["status", "--foo"][..], "«--foo» er ikke et valg for ekorn status. ekorn status tar ingen valg. Ingenting er endret."),
        (&["--foo"][..], "Ukjent kommando «--foo»."),
        (&["sjekk", "2025", "--strng"][..], "«--strng» er ikke et valg for ekorn sjekk. ekorn sjekk tar ingen valg."),
        (&["kontroller", "--strng"][..], "Mente du --streng?"),
        (&["gjennomgang", "2025", "--tl", "x.md"][..], "Mente du --til?"),
        (&["config", "2025", "--formue", "0"][..], "Mente du --formuesverdi?"),
        (&["protokoll", "2025", "--date", "01.06.2026"][..], "Mente du --dato?"),
        (&["frister", "--isc"][..], "Mente du --ics?"),
        (&["laas", "2025", "--yes"][..], "ekorn laas tar ingen valg."),
        (&["lov", "--search", "utbytte"][..], "Valgene for ekorn lov er --liste, --oppdater, --sok."),
    ] {
        let (kode, ut) = kjor(t.path(), args, "");
        assert_eq!(kode, 2, "{args:?}: {ut}");
        assert!(ut.contains(venter), "{args:?}: {ut}");
    }
    assert!(!t.path().join("2025").exists() && !t.path().join("frister.ics").exists() && !t.path().join("x.md").exists());
}

#[test]
fn bilag_med_et_valg_den_ikke_tar_sier_hvordan_lista_vises() {
    let t = tempfile::tempdir().unwrap();
    let (kode, ut) = kjor(t.path(), &["bilag", "2025", "--vis"], "");
    assert_eq!(kode, 2, "{ut}");
    assert!(ut.contains("«--vis» er ikke et valg for ekorn bilag.") && ut.contains("ekorn bilag 2025") && !ut.contains("nummeret og fila"), "{ut}");
    let (_, ut) = kjor(t.path(), &["bilag", "2025", "--finn"], "");
    assert!(ut.contains("--finn trenger en PDF eller en mappe"), "{ut}");
    let (_, ut) = kjor(t.path(), &["bilag", "2025", "--fjern"], "");
    assert!(ut.contains("--fjern trenger navnet"), "{ut}");
}

#[test]
fn et_aarstall_utenfor_det_ekorn_tar_sier_det() {
    let t = tempfile::tempdir().unwrap();
    let (kode, ut) = kjor(t.path(), &["foer", "1899"], "");
    assert_eq!(kode, 2);
    assert!(ut.contains("1899 er utenfor årene Ekorn tar") && !ut.contains("Oppgi årstallet"), "{ut}");
    let (_, ut) = kjor(t.path(), &["sjekk", "tjuefem"], "");
    assert!(ut.contains("«tjuefem» er ikke et årstall"), "{ut}");
    let (_, ut) = kjor(t.path(), &["sjekk"], "");
    assert!(ut.contains("Oppgi årstallet, for eksempel 2025."), "{ut}");
}

#[test]
fn frister_for_et_aar_viser_det_aarets_frister() {
    let t = tempfile::tempdir().unwrap();
    let (kode, ut) = kjor(t.path(), &["frister", "2025"], "");
    assert_eq!(kode, 0, "{ut}");
    assert!(ut.contains("Fristene for regnskapsåret 2025:"), "{ut}");
    for dato in ["02.02.2026", "01.06.2026", "30.06.2026", "31.07.2026"] {
        assert!(ut.contains(dato), "{dato}: {ut}");
    }
    assert!(!ut.contains("2027"), "{ut}");
    // Fristen er flyttet fra helgen, og det står hvorfor.
    assert!(ut.contains("flyttet fra lørdag 31.01.2026") && ut.contains("flyttet fra søndag 31.05.2026"), "{ut}");
    let (kode, ut) = kjor(t.path(), &["frister", "202x"], "");
    assert_eq!(kode, 2);
    assert!(ut.contains("«202x» er ikke et årstall"), "{ut}");
}

/// Hege: ekorn start <mappe> la malen i mappa hun sto i, ikke i den nye.
#[test]
fn start_med_mappe_lager_mappa_og_legger_malen_der() {
    let t = tempfile::tempdir().unwrap();
    let (kode, ut) = kjor(t.path(), &["start", "holding"], "");
    assert_eq!(kode, 0, "{ut}");
    assert!(t.path().join("holding/selskap.yaml").exists(), "{ut}");
    assert!(!t.path().join("selskap.yaml").exists(), "{ut}");
    assert!(ut.contains("cd ") && ut.contains("holding"), "{ut}");
}


#[test]
fn oversikten_sier_hvilket_selskap_og_hvilken_mappe() {
    let t = tempfile::tempdir().unwrap();
    fs::write(t.path().join("selskap.yaml"), SELSKAP.replacen("Eksempel Holding AS", "Blåbær Holding AS", 1)).unwrap();
    let (kode, ut) = kjor(t.path(), &[], "");
    assert_eq!(kode, 0, "{ut}");
    let forste = ut.lines().next().unwrap_or_default();
    assert!(forste.contains("Blåbær Holding AS"), "første linje skal si hvilket selskap: {ut}");
    assert!(forste.contains(&vist(t.path())), "{ut}");
}

#[test]
fn ekorn_mappe_virker_i_terminalen_som_i_vinduet() {
    let t = tempfile::tempdir().unwrap();
    let annet = tempfile::tempdir().unwrap();
    fs::write(t.path().join("selskap.yaml"), SELSKAP.replacen("Eksempel Holding AS", "Tyttebær Holding AS", 1)).unwrap();
    let ut = Command::new(env!("CARGO_BIN_EXE_ekorn")).current_dir(annet.path()).env("EKORN_MAPPE", t.path()).output().unwrap();
    let ut = String::from_utf8_lossy(&ut.stdout);
    assert!(ut.contains("Tyttebær Holding AS"), "{ut}");
    // --mappe går foran.
    let uts = tempfile::tempdir().unwrap();
    let ut = Command::new(env!("CARGO_BIN_EXE_ekorn")).arg("--mappe").arg(annet.path()).env("EKORN_MAPPE", t.path()).env("EKORN_UTSEENDE", uts.path()).output().unwrap();
    assert!(!String::from_utf8_lossy(&ut.stdout).contains("Tyttebær"));
}

#[test]
fn ekorn_mappe_sier_fra_naar_du_staar_i_et_annet_selskap() {
    let t = tempfile::tempdir().unwrap();
    let her = tempfile::tempdir().unwrap();
    let uts = tempfile::tempdir().unwrap();
    fs::write(t.path().join("selskap.yaml"), SELSKAP.replacen("Eksempel Holding AS", "Tyttebær Holding AS", 1)).unwrap();
    fs::write(her.path().join("selskap.yaml"), SELSKAP.replacen("Eksempel Holding AS", "Multe Holding AS", 1)).unwrap();
    let ut = Command::new(env!("CARGO_BIN_EXE_ekorn")).current_dir(her.path()).env("EKORN_MAPPE", t.path()).env("EKORN_UTSEENDE", uts.path()).output().unwrap();
    let ut = String::from_utf8_lossy(&ut.stdout).into_owned() + &String::from_utf8_lossy(&ut.stderr);
    assert!(ut.contains("Tyttebær Holding AS"), "{ut}");
    assert!(ut.contains("EKORN_MAPPE") && ut.contains("Multe Holding AS") && ut.contains("--mappe ."), "{ut}");
    // Står du i samme mappe, eller i en uten selskap, sies ingenting.
    let ut = Command::new(env!("CARGO_BIN_EXE_ekorn")).current_dir(t.path()).env("EKORN_MAPPE", t.path()).env("EKORN_UTSEENDE", uts.path()).output().unwrap();
    assert!(!String::from_utf8_lossy(&ut.stderr).contains("EKORN_MAPPE"));
}

#[test]
fn help_etter_en_kommando_viser_hjelpen() {
    let t = tempfile::tempdir().unwrap();
    for args in [&["foer", "--help"][..], &["bilag", "-h"], &["--help"]] {
        let (kode, ut) = kjor(t.path(), args, "");
        assert_eq!(kode, 0, "{args:?}: {ut}");
        assert!(ut.contains("ekorn foer <år>") && ut.contains("Slik går et år") && !ut.contains("er ikke et valg"), "{args:?}: {ut}");
    }
}

#[test]
fn oversikten_sier_fra_om_selskap_yaml_foer_aaret_foeres() {
    let t = tempfile::tempdir().unwrap();
    // Eksempelet som det er: en merknad, ikke en feil.
    fs::write(t.path().join("selskap.yaml"), SELSKAP).unwrap();
    let (_, ut) = kjor(t.path(), &[], "");
    assert!(ut.contains("eksempeldataene"), "{ut}");
    // Et org.nr. med feil kontrollsiffer sies med en gang.
    fs::write(t.path().join("selskap.yaml"), SELSKAP.replacen("Eksempel Holding AS", "Blåbær Holding AS", 1).replacen("\"123456789\"", "\"987654321\"", 1)).unwrap();
    let (kode, ut) = kjor(t.path(), &[], "");
    assert_eq!(kode, 0, "oversikten virker likevel: {ut}");
    assert!(ut.contains("987654321") && ut.contains("kontrollsifferet"), "{ut}");
}

#[test]
fn i_en_mappe_uten_selskap_vises_selskapene_du_har_brukt() {
    let (uts, a, b, tom) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    fs::write(a.path().join("selskap.yaml"), SELSKAP.replacen("Eksempel Holding AS", "Tyttebær Holding AS", 1)).unwrap();
    fs::write(b.path().join("selskap.yaml"), SELSKAP.replacen("Eksempel Holding AS", "Multe Holding AS", 1)).unwrap();
    let kjor = |rot: &Path| {
        let ut = Command::new(env!("CARGO_BIN_EXE_ekorn")).arg("--mappe").arg(rot).env("EKORN_UTSEENDE", uts.path()).env_remove("EKORN_MAPPE").output().unwrap();
        String::from_utf8_lossy(&ut.stdout).into_owned()
    };
    kjor(a.path());
    kjor(b.path());
    let ut = kjor(tom.path());
    let (multe, tytte) = (ut.find("Multe Holding AS").expect(&ut), ut.find("Tyttebær Holding AS").expect(&ut));
    assert!(multe < tytte, "den sist brukte først:\n{ut}");
    assert!(ut.contains(&format!("ekorn --mappe {}", vist(b.path()))), "{ut}");
    assert!(ut.contains("Start her"), "{ut}");
}

/// Svein ville begynne på året som ikke var over. Beskjeden sa hvorfor ikke, men ikke hva
/// han kunne gjøre i stedet, og at fila fra banken ikke var lagt inn.
#[test]
fn et_aar_som_ikke_er_over_sier_hva_du_gjoer_i_stedet() {
    let t = tempfile::tempdir().unwrap();
    fs::write(t.path().join("selskap.yaml"), SELSKAP).unwrap();
    let i_aar = ekorn_core::i_dag().format("%Y").to_string();
    let bank = t.path().join("bank.csv");
    fs::write(&bank, "dato,beskrivelse,belop\n").unwrap();
    let (kode, ut) = kjor(t.path(), &["foer", &i_aar, "--bank", bank.to_str().unwrap()], "");
    assert_ne!(kode, 0);
    assert!(ut.contains("er ikke over") && ut.contains("fila fra banken") && ut.contains(&format!("ekorn foer {i_aar} --bank")), "{ut}");
    assert!(!t.path().join(&i_aar).exists());
}

/// Mappa slik Ekorn skriver den: den fulle stien, uten `\\?\` som Windows setter foran.
fn vist(p: &Path) -> String {
    let s = p.canonicalize().unwrap().display().to_string();
    s.strip_prefix(r"\\?\").map(str::to_string).unwrap_or(s)
}
