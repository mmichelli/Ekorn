//! Det et skript, en delt mappe eller en AI-assistent med skall ikke skal få til: å sende inn
//! eller låse et år uten eieren ved tastaturet, og å legge Ekorns nøkler ved som bilag.

use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

const SELSKAP: &str = include_str!("../../../selskap.example.yaml");
const BANK: &str = include_str!("../../../bankeksport.example.csv");

/// Som eieren ville kjørt Ekorn fra et skript: inndata og utdata er ikke en terminal.
fn kjor(rot: &Path, args: &[&str], inn: &str, proeve: bool) -> (i32, String) {
    let mut k = Command::new(env!("CARGO_BIN_EXE_ekorn"));
    k.arg("--mappe").arg(rot).args(args).env("EKORN_OPPSETT", rot.join("oppsett")).env("EKORN_UTSEENDE", rot.join("utseende")).env("EKORN_SPRAK", "nb").env_remove("EKORN_PROEVE_TASTATUR");
    if proeve {
        k.env("EKORN_PROEVE_TASTATUR", "1");
    }
    let mut barn = k.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    let _ = barn.stdin.take().unwrap().write_all(inn.as_bytes());
    let ut = barn.wait_with_output().unwrap();
    (ut.status.code().unwrap(), String::from_utf8_lossy(&ut.stdout).into_owned() + &String::from_utf8_lossy(&ut.stderr))
}

fn foert() -> tempfile::TempDir {
    let t = tempfile::tempdir().unwrap();
    fs::create_dir(t.path().join("2025")).unwrap();
    fs::write(t.path().join("selskap.yaml"), SELSKAP).unwrap();
    fs::write(t.path().join("2025/bankeksport.csv"), BANK).unwrap();
    let (kode, ut) = kjor(t.path(), &["foer", "2025"], "1\n2\n100\n\n\n\n\n\n\n\n1\n1\n2\n01.06.2025\n1\n01.06.2025\n1\n1\n1\n1\n67413\n1\n1\nj\n", true);
    assert_eq!(kode, 0, "{ut}");
    t
}

#[test]
fn aa_laase_fra_en_pipe_avvises_ogsaa_med_riktig_svar() {
    let t = foert();
    let (kode, ut) = kjor(t.path(), &["laas", "2025"], "2025\n", false);
    assert_ne!(kode, 0, "{ut}");
    assert!(ut.contains("ved tastaturet") && ut.contains("Ingenting er endret"), "{ut}");
    assert!(!t.path().join("2025/laast.json").exists());
}

/// Svarene kommer fra en pipe: de er forslag, som med `--svar`, og regnskapet skrives ikke.
#[test]
fn svar_fra_en_pipe_er_forslag_til_eieren_har_bekreftet_dem() {
    let t = tempfile::tempdir().unwrap();
    fs::create_dir(t.path().join("2025")).unwrap();
    fs::write(t.path().join("selskap.yaml"), SELSKAP).unwrap();
    fs::write(t.path().join("2025/bankeksport.csv"), BANK).unwrap();
    let (kode, ut) = kjor(t.path(), &["foer", "2025"], "1\n2\n100\n\n\n\n\n\n\n\n1\n1\n2\n01.06.2025\n1\n01.06.2025\n1\n1\n1\n1\n67413\n1\n1\nj\nbekreft\n", false);
    assert_ne!(kode, 0, "{ut}");
    assert!(ut.contains("standard inn er ikke en terminal"), "{ut}");
    assert!(!t.path().join("2025/regnskap.md").exists());
    let svar = fs::read_to_string(t.path().join("2025/svar.yaml")).unwrap();
    assert_eq!(svar.matches("- id:").count(), svar.matches("kilde: \"assistent\"").count(), "{svar}");
    // `--skriv` fra en pipe bekrefter heller ingenting.
    let (kode, _) = kjor(t.path(), &["foer", "2025", "--skriv"], "bekreft\n", false);
    assert_ne!(kode, 0);
}

#[test]
fn laas_ja_finnes_ikke_utenfor_testene() {
    let t = foert();
    let (kode, ut) = kjor(t.path(), &["laas", "2025", "--ja"], "", false);
    assert_eq!(kode, 2, "{ut}");
    assert!(ut.contains("«--ja» er ikke et valg"), "{ut}");
    assert!(!t.path().join("2025/laast.json").exists());
}

#[test]
fn aa_sende_fra_en_pipe_avvises_foer_noe_annet_skjer() {
    let t = foert();
    let (kode, ut) = kjor(t.path(), &["send", "2025", "aksjonaerregister"], "123456789\nsend\n", false);
    assert_ne!(kode, 0, "{ut}");
    assert!(ut.contains("ved tastaturet") && ut.contains("Ekorn-vinduet"), "{ut}");
    // Ingenting er spurt om eller ført i loggen som et forsøk.
    assert!(!ut.contains("Skriv"), "{ut}");
}

#[cfg(unix)]
#[test]
fn en_fil_i_oppsettmappa_legges_ikke_ved_selv_bak_en_lenke() {
    let t = foert();
    let oppsett = t.path().join("oppsett");
    fs::create_dir_all(&oppsett).unwrap();
    fs::write(oppsett.join("maskinporten.yaml"), "klient_id: abc\n").unwrap();
    std::os::unix::fs::symlink(oppsett.join("maskinporten.yaml"), t.path().join("faktura.pdf")).unwrap();
    let (kode, ut) = kjor(t.path(), &["bilag", "2025", "1", "faktura.pdf"], "", true);
    assert_ne!(kode, 0, "{ut}");
    assert!(ut.contains("nøkkel"), "{ut}");
    assert!(!t.path().join("2025/bilag").exists());
}
