//! Språket i terminalen: `ekorn sprak` viser og lagrer valget, og med engelsk valgt
//! snakker hjelpen, statusen og veiviseren engelsk.

use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

const SELSKAP: &str = include_str!("../../../selskap.example.yaml");
const BANK: &str = include_str!("../../../bankeksport.example.csv");

/// Kjører ekorn med innstillingene i `uts` og språket fra `sprak` (None: ikke satt), på en
/// maskin satt til bokmål.
fn kjor(rot: &Path, uts: &Path, sprak: Option<&str>, args: &[&str], inn: &str) -> (i32, String) {
    let mut k = Command::new(env!("CARGO_BIN_EXE_ekorn"));
    k.arg("--mappe").arg(rot).args(args).env("EKORN_UTSEENDE", uts).env("LANG", "nb_NO.UTF-8").env_remove("LC_ALL").env_remove("LC_MESSAGES").env_remove("EKORN_SPRAK");
    if let Some(s) = sprak {
        k.env("EKORN_SPRAK", s);
    }
    let mut barn = k.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    let _ = barn.stdin.take().unwrap().write_all(inn.as_bytes());
    let ut = barn.wait_with_output().unwrap();
    (ut.status.code().unwrap(), String::from_utf8_lossy(&ut.stdout).into_owned() + &String::from_utf8_lossy(&ut.stderr))
}

fn norske_bokstaver(tekst: &str) -> Vec<&str> {
    tekst.lines().filter(|l| l.contains(['æ', 'ø', 'å', 'Æ', 'Ø', 'Å'])).collect()
}

#[test]
fn sprak_viser_valget_og_lagrer_det_i_look_json() {
    let (rot, uts) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let look = uts.path().join("look.json");
    let (kode, ut) = kjor(rot.path(), uts.path(), None, &["sprak"], "");
    assert_eq!(kode, 0, "{ut}");
    assert!(ut.contains("Ekorn snakker bokmål: følger maskinens språk.") && ut.contains("ekorn sprak en"), "{ut}");
    assert!(!look.exists(), "å se på språket skriver ingenting");

    // Et nytt valg lagres, og svaret kommer på det nye språket.
    let (kode, ut) = kjor(rot.path(), uts.path(), None, &["sprak", "en"], "");
    assert_eq!(kode, 0, "{ut}");
    assert!(ut.contains("Ekorn now speaks English.") && ut.contains("look.json"), "{ut}");
    let json: serde_json::Value = serde_json::from_str(&fs::read_to_string(&look).unwrap()).unwrap();
    assert_eq!(json["language"], "en");
    let (_, ut) = kjor(rot.path(), uts.path(), None, &["sprak"], "");
    assert!(ut.contains("Ekorn speaks English: chosen in the settings (en in"), "{ut}");
    let (kode, ut) = kjor(rot.path(), uts.path(), None, &["sprak", "en"], "");
    assert_eq!(kode, 0, "{ut}");
    assert!(ut.contains("The language is already English. Nothing was changed."), "{ut}");
    let (kode, ut) = kjor(rot.path(), uts.path(), None, &["sprak", "klingon"], "");
    assert_eq!(kode, 2, "{ut}");
    assert!(ut.contains("\"klingon\" is not a language") && ut.contains("Nothing was changed."), "{ut}");
    assert_eq!(serde_json::from_str::<serde_json::Value>(&fs::read_to_string(&look).unwrap()).unwrap()["language"], "en");

    // EKORN_SPRAK går foran innstillingen, og det sies fra om.
    let (_, ut) = kjor(rot.path(), uts.path(), Some("nb"), &["sprak"], "");
    assert!(ut.contains("Ekorn snakker bokmål: valgt med EKORN_SPRAK=nb."), "{ut}");

    // Tilbake til maskinens språk: valget forsvinner fra fila.
    let (kode, ut) = kjor(rot.path(), uts.path(), None, &["sprak", "system"], "");
    assert_eq!(kode, 0, "{ut}");
    assert!(ut.contains("Ekorn følger nå maskinens språk.") && ut.contains("Ekorn snakker nå bokmål."), "{ut}");
    assert!(serde_json::from_str::<serde_json::Value>(&fs::read_to_string(&look).unwrap()).unwrap().get("language").is_none());

    // En fil som ikke kan leses, skrives ikke over.
    fs::write(&look, "ikke json").unwrap();
    let (kode, ut) = kjor(rot.path(), uts.path(), None, &["sprak", "en"], "");
    assert_eq!(kode, 2, "{ut}");
    assert!(ut.contains("kan ikke leses") && ut.contains("Ingenting er endret."), "{ut}");
    assert_eq!(fs::read_to_string(&look).unwrap(), "ikke json");
}

#[test]
fn hjelpen_paa_engelsk_har_kolonnene_paa_plass() {
    let (rot, uts) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let (kode, ut) = kjor(rot.path(), uts.path(), Some("en"), &["hjelp"], "");
    assert_eq!(kode, 0, "{ut}");
    let flat = ut.split_whitespace().collect::<Vec<_>>().join(" ");
    for del in ["A year goes like this", "ekorn guide <year>", "ekorn lock <year>", "a lock cannot be undone", "ekorn language [nb|en|system]", "--angre <id>", "not an accountant"] {
        assert!(flat.contains(del), "mangler {del}: {ut}");
    }
    assert!(norske_bokstaver(&ut).is_empty(), "{:?}", norske_bokstaver(&ut));
    // Hver forklaring begynner i samme kolonne, på begge språk.
    for sprak in ["en", "nb"] {
        let (_, ut) = kjor(rot.path(), uts.path(), Some(sprak), &["hjelp"], "");
        // Kolonnen der forklaringen begynner: etter kommandoen og minst to mellomrom.
        let kolonne = |l: &str| {
            let inn = l.len() - l.trim_start().len();
            let i = inn + l[inn..].find("  ")?;
            Some(l[..i].chars().count() + l[i..].len() - l[i..].trim_start().len())
        };
        let kolonner: Vec<usize> = ut.lines().filter(|l| l.trim_start().starts_with("ekorn ") || l.trim_start().starts_with("--")).filter_map(kolonne).collect();
        assert!(kolonner.len() > 20, "{sprak}: {ut}");
        assert!(kolonner.windows(2).all(|w| w[0] == w[1]), "{sprak}: {kolonner:?}\n{ut}");
    }
}

#[test]
fn status_og_veiviseren_paa_engelsk() {
    let (rot, uts) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let (_, ut) = kjor(rot.path(), uts.path(), Some("en"), &[], "");
    assert!(ut.contains("Start here:") && ut.contains("ekorn guide <year> --bank") && ut.contains("Deadlines:"), "{ut}");
    let (kode, ut) = kjor(rot.path(), uts.path(), Some("en"), &["fore"], "");
    assert_eq!(kode, 2);
    assert!(ut.contains("Unknown command \"fore\". Did you mean ekorn guide?"), "{ut}");

    fs::write(rot.path().join("selskap.yaml"), SELSKAP).unwrap();
    fs::write(rot.path().join("bank.csv"), BANK).unwrap();
    let (kode, ut) = kjor(rot.path(), uts.path(), Some("en"), &["foer", "2025", "--bank", "bank.csv"], "q\n");
    assert_eq!(kode, 0, "{ut}");
    for del in ["lines have been saved in 2025/bankeksport.csv. The file from the bank is untouched.", "The guide has 16 steps:", "(marked ✓)", "Step ", "Answer with a number from 1 to", "(u = undo the last answer, q = quit):", "No answers given yet. Run ekorn guide 2025"] {
        assert!(ut.contains(del), "mangler {del}: {ut}");
    }
    // Det terminalen selv skriver, har ingen norske bokstaver på engelsk.
    let faste = ["lines have been saved", "Step ", "Answer with", "No answers given"];
    for l in ut.lines().filter(|l| faste.iter().any(|f| l.contains(f))) {
        let uten_navn = l.split(':').next().unwrap_or(l);
        assert!(!uten_navn.contains(['æ', 'ø', 'å']), "{l}");
    }
    // Svaret på et spørsmål som data: nøklene er de samme, bare teksten følger språket.
    let (_, ut) = kjor(rot.path(), uts.path(), Some("en"), &["foer", "2025", "--svar", "finnes-ikke", "x"], "");
    let j: serde_json::Value = serde_json::from_str(&ut[ut.find('{').unwrap()..]).unwrap();
    assert!(j["avvist"].as_str().unwrap().starts_with("The answer is for \"finnes-ikke\"."), "{ut}");
    assert!(j.get("neste").is_some() && j.get("slik_svarer_du").is_some(), "{ut}");
}

#[test]
fn den_som_ikke_leser_norsk_finner_veien_til_engelsk() {
    let (rot, uts) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    // Maskinen er på bokmål, og språket er ikke valgt: én linje på engelsk.
    for args in [&[][..], &["hjelp"][..], &["help"][..], &["start"][..]] {
        let (kode, ut) = kjor(rot.path(), uts.path(), None, args, "");
        assert_eq!(kode, 0, "{args:?}: {ut}");
        assert!(ut.contains("In English: ekorn sprak en"), "{args:?}: {ut}");
    }
    // Uten noe valgt sier ekorn sprak det samme på engelsk.
    let (_, ut) = kjor(rot.path(), uts.path(), None, &["language"], "");
    assert!(ut.contains("Ekorn snakker bokmål: følger maskinens språk.") && ut.contains("Switch to English with: ekorn sprak en"), "{ut}");
    // Er bokmål valgt, er linja borte.
    let (_, ut) = kjor(rot.path(), uts.path(), Some("nb"), &["hjelp"], "");
    assert!(!ut.contains("In English"), "{ut}");
    let (_, ut) = kjor(rot.path(), uts.path(), None, &["language", "en"], "");
    assert!(ut.contains("Ekorn now speaks English.") && !ut.contains("system"), "{ut}");
    let (_, ut) = kjor(rot.path(), uts.path(), None, &["help"], "");
    assert!(!ut.contains("In English") && ut.contains("A year goes like this"), "{ut}");
    let (_, ut) = kjor(rot.path(), uts.path(), None, &["sprak", "nb"], "");
    assert!(ut.contains("Ekorn snakker nå bokmål.") && !ut.contains("nb til"), "{ut}");
    let (_, ut) = kjor(rot.path(), uts.path(), Some("en"), &["fore"], "");
    assert!(ut.contains("ekorn help shows all the commands."), "{ut}");
}

#[test]
fn start_paa_engelsk_skriver_malene_paa_engelsk() {
    let (rot, uts) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let (kode, ut) = kjor(rot.path(), uts.path(), Some("en"), &["start"], "");
    assert_eq!(kode, 0, "{ut}");
    let selskap = fs::read_to_string(rot.path().join("selskap.yaml")).unwrap();
    assert_eq!(selskap, include_str!("../../../selskap.example.en.yaml"));
    let ignorer = fs::read_to_string(rot.path().join(".gitignore")).unwrap();
    assert!(ignorer.contains("national identity numbers") && ignorer.contains("selskap.yaml"), "{ignorer}");
    assert!(norske_bokstaver(&ignorer.replace("fødselsnummer", "")).is_empty(), "{ignorer}");
}

#[test]
fn et_ukjent_valg_paa_engelsk_bruker_det_engelske_navnet() {
    let t = tempfile::tempdir().unwrap();
    let uts = tempfile::tempdir().unwrap();
    let (kode, ut) = kjor(t.path(), uts.path(), Some("en"), &["guide", "--bnak"], "");
    assert_ne!(kode, 0);
    assert!(ut.contains("ekorn guide") && !ut.contains("ekorn foer"), "{ut}");
}

#[test]
fn en_feilskrevet_kommando_faar_forslag_paa_begge_spraak() {
    let t = tempfile::tempdir().unwrap();
    let uts = tempfile::tempdir().unwrap();
    let (kode, ut) = kjor(t.path(), uts.path(), Some("en"), &["giude"], "");
    assert_eq!(kode, 2);
    assert!(ut.contains("Did you mean ekorn guide?") && ut.contains("ekorn help shows"), "{ut}");
    let (_, ut) = kjor(t.path(), uts.path(), Some("en"), &["foeer"], "");
    assert!(ut.contains("Did you mean ekorn guide?"), "{ut}");
    let (_, ut) = kjor(t.path(), uts.path(), Some("nb"), &["reciepts"], "");
    assert!(ut.contains("Mente du ekorn bilag?"), "{ut}");
}
