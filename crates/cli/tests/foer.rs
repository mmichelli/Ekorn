//! `ekorn foer <år>`: veiviseren på kommandolinja. Ett spørsmål om gangen, svar med et
//! tall, svarene lagres underveis, og regnskapet skrives først når alt er besvart.

use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

const SELSKAP: &str = include_str!("../../../selskap.example.yaml");
const BANK: &str = include_str!("../../../bankeksport.example.csv");

fn mappe() -> tempfile::TempDir {
    let t = tempfile::tempdir().unwrap();
    fs::create_dir(t.path().join("2025")).unwrap();
    fs::write(t.path().join("selskap.yaml"), SELSKAP).unwrap();
    fs::write(t.path().join("2025/bankeksport.csv"), BANK).unwrap();
    t
}

/// Kjører `ekorn` med `inn` på standard inn.
fn kjor(rot: &Path, args: &[&str], inn: &str) -> (i32, String) {
    let mut barn = Command::new(env!("CARGO_BIN_EXE_ekorn")).env("EKORN_PROEVE_TASTATUR", "1").arg("--mappe").arg(rot).args(args).env("EKORN_LAGER", rot.join(".konfig")).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    // Avslutter programmet før det leser, er det ikke en feil i testen.
    let _ = barn.stdin.take().unwrap().write_all(inn.as_bytes());
    let ut = barn.wait_with_output().unwrap();
    (ut.status.code().unwrap(), String::from_utf8_lossy(&ut.stdout).into_owned() + &String::from_utf8_lossy(&ut.stderr))
}

/// Hele eksempelåret: ikke underskudd, fjoråret hadde 100 i kostnader, utbetalingen er
/// utbytte vedtatt i året, saldoen stemmer, ingen ubetalte regninger, ikke utbytte, skriv.
/// Fremført underskudd, fjorårets tall, «stemmer» (underskudd i fjor uten fremføring),
/// innskuddet er lån, utbyttet (dato, ordinært, fjoråret godkjent), ingen andre kontoer,
/// lånet er langsiktig, saldoen, ingen ubetalte, ikke noe utbytte, og skriv.
const SVAR: &str = "1\n2\n100\n\n\n\n\n\n\n\n1\n1\n2\n01.06.2025\n1\n01.06.2025\n1\n1\n1\n1\n67413\n1\n1\nj\n";

/// Id-en spørsmålet om linje `nr` i eksempelfila har.
fn lid(nr: usize) -> String {
    ekorn_core::veiviser::los_id(&ekorn_core::veiviser::les_bankeksport(BANK, 2025).unwrap(), &format!("linje-{nr}"))
}

#[test]
fn et_helt_aar_fra_bankeksport_til_kontrollert_regnskap() {
    let t = mappe();
    let (kode, ut) = kjor(t.path(), &["foer", "2025"], SVAR);
    assert_eq!(kode, 0, "{ut}");
    assert!(ut.contains("Regnskapet er skrevet til 2025/regnskap.md."), "{ut}");
    assert!(ut.contains("OK: Alle 8 posteringene for 2025 er kontrollert"), "{ut}");
    let md = fs::read_to_string(t.path().join("2025/regnskap.md")).unwrap();
    assert!(md.contains("| **Årsresultat** | 12 350 | -100 |"), "{md}");
    assert!(t.path().join("2025/spesifikasjoner.md").exists() && t.path().join("2025/saf-t.xml").exists());
    // Det som ble avgjort etter regel vises med regelen, og spørsmålene med valg.
    assert!(ut.contains("Gebyr kontohold") && ut.contains("Gebyr fra banken er en driftskostnad."), "{ut}");
    assert!(ut.contains("15.06.2025 gikk det ut 10 000 kr"), "{ut}");
    assert!(ut.contains("  1) Nedbetaling av lånet selskapet har fra deg"), "{ut}");
    assert!(ut.contains("Årsresultat") && ut.contains("12 350 kr"), "{ut}");
    // `ekorn sjekk` er enig etterpå.
    assert_eq!(kjor(t.path(), &["sjekk", "2025"], "").0, 0);
}

#[test]
fn svarene_lagres_underveis_og_oekten_kan_fortsette() {
    let t = mappe();
    // Svarer på de tre første spørsmålene og avslutter.
    let (kode, ut) = kjor(t.path(), &["foer", "2025"], "1\n1\n1\nq\n");
    assert_eq!(kode, 0, "{ut}");
    assert!(ut.contains("Svarene er lagret"), "{ut}");
    assert!(!t.path().join("2025/regnskap.md").exists());
    let svar = fs::read_to_string(t.path().join("2025/svar.yaml")).unwrap();
    assert!(svar.contains("id: \"fremfoert\"") && svar.contains("id: \"fjor\""), "{svar}");
    // Neste gang fortsetter den på første ubesvarte spørsmål.
    let (_, ut) = kjor(t.path(), &["foer", "2025"], "q\n");
    assert!(ut.contains("15.06.2025 gikk det ut 10 000 kr"), "{ut}");
    assert!(!ut.contains("Hadde selskapet underskudd til fremføring"), "{ut}");
    // Slutten på inndata er det samme som å avslutte: ingenting skrives.
    let (kode, _) = kjor(t.path(), &["foer", "2025"], "");
    assert_eq!(kode, 0);
    assert!(!t.path().join("2025/regnskap.md").exists());
}

#[test]
fn angre_tar_tilbake_forrige_svar() {
    let t = mappe();
    let (_, ut) = kjor(t.path(), &["foer", "2025"], "1\n1\n1\n1\na\nq\n");
    // Etter «a» stilles spørsmålet om utbetalingen på nytt.
    assert_eq!(ut.matches("15.06.2025 gikk det ut 10 000 kr").count(), 2, "{ut}");
    let svar = fs::read_to_string(t.path().join("2025/svar.yaml")).unwrap();
    assert!(!svar.contains(&lid(4)), "{svar}");
}

#[test]
fn ugyldig_svar_spoer_paa_nytt_uten_aa_lagre_noe() {
    let t = mappe();
    let (_, ut) = kjor(t.path(), &["foer", "2025"], "9\nhei\nq\n");
    assert!(ut.contains("«9» er ikke et av valgene.") && ut.contains("«hei» er ikke et av valgene."), "{ut}");
    assert!(!t.path().join("2025/svar.yaml").exists());
}

#[test]
fn et_sperret_valg_kan_ikke_velges_og_sier_hvorfor() {
    let t = mappe();
    fs::write(t.path().join("2025/bankeksport.csv"), BANK.replace("-10000", "-16000")).unwrap();
    let (_, ut) = kjor(t.path(), &["foer", "2025"], "1\n1\n1\n2\nq\n");
    assert!(ut.contains("Kan ikke velges:") && ut.contains("bare 15 000 kr"), "{ut}");
    assert!(ut.contains("Valg 2 kan ikke brukes"), "{ut}");
    assert!(!fs::read_to_string(t.path().join("2025/svar.yaml")).unwrap().contains(&lid(4)));
}

#[test]
fn et_svar_utenfor_modellen_stopper_og_forklarer() {
    let t = mappe();
    let (kode, ut) = kjor(t.path(), &["foer", "2025"], "1\n1\n1\n4\n");
    assert_eq!(kode, 1, "{ut}");
    assert!(ut.contains("utenfor det Ekorn fører") && ut.contains("regnskapsfører") && ut.contains("ingenting er gått tapt"), "{ut}");
    assert!(ut.contains(&format!("ekorn foer 2025 --angre {}", lid(4))), "{ut}");
    assert!(!t.path().join("2025/regnskap.md").exists());
    // Angre fra kommandolinja åpner spørsmålet igjen.
    assert_eq!(kjor(t.path(), &["foer", "2025", "--angre", "linje-4"], "").0, 0);
    let (_, ut) = kjor(t.path(), &["foer", "2025"], "q\n");
    assert!(ut.contains("15.06.2025 gikk det ut 10 000 kr"), "{ut}");
}

#[test]
fn feil_saldo_stopper_foer_noe_skrives() {
    let t = mappe();
    let (_, ut) = kjor(t.path(), &["foer", "2025"], "1\n1\n1\n2\n01.06.2025\n1\n01.06.2025\nnei\n1\n1\n1\n67000\nq\n");
    let flat = ut.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(flat.contains("67 000 kr stemmer ikke") && !flat.contains("413"), "{ut}");
    assert!(!t.path().join("2025/regnskap.md").exists());
}

#[test]
fn nei_til_aa_skrive_lar_svarene_staa() {
    let t = mappe();
    let (kode, ut) = kjor(t.path(), &["foer", "2025"], &SVAR.replace("j\n", "n\n"));
    assert_eq!(kode, 0, "{ut}");
    assert!(!t.path().join("2025/regnskap.md").exists());
    assert!(ut.contains("ekorn foer 2025 --skriv"), "{ut}");
    let (kode, ut) = kjor(t.path(), &["foer", "2025", "--skriv"], "");
    assert_eq!(kode, 0, "{ut}");
    assert!(t.path().join("2025/regnskap.md").exists());
}

#[test]
fn et_haandfoert_regnskap_overskrives_ikke_uten_videre() {
    let t = mappe();
    fs::write(t.path().join("2025/regnskap.md"), "# Regnskap 2025, Mitt eget\n").unwrap();
    let (kode, ut) = kjor(t.path(), &["foer", "2025"], SVAR);
    assert_eq!(kode, 2, "{ut}");
    assert!(ut.contains("--overskriv"), "{ut}");
    assert_eq!(fs::read_to_string(t.path().join("2025/regnskap.md")).unwrap(), "# Regnskap 2025, Mitt eget\n");
    assert_eq!(kjor(t.path(), &["foer", "2025", "--skriv", "--overskriv"], "").0, 0);
}

#[test]
fn mangler_noe_sier_den_hva_og_hvordan() {
    let t = tempfile::tempdir().unwrap();
    fs::write(t.path().join("selskap.example.yaml"), SELSKAP).unwrap();
    let (kode, ut) = kjor(t.path(), &["foer", "2025"], "");
    assert_eq!(kode, 2);
    assert!(ut.contains("Kopier selskap.example.yaml til selskap.yaml"), "{ut}");
    fs::write(t.path().join("selskap.yaml"), SELSKAP).unwrap();
    let (kode, ut) = kjor(t.path(), &["foer", "2025"], "");
    assert_eq!(kode, 2);
    assert!(ut.contains("Fant ikke 2025/bankeksport.csv") && ut.contains("dato, beskrivelse og belop"), "{ut}");
}

#[test]
fn et_laast_aar_kan_ikke_foeres_paa_nytt() {
    let t = mappe();
    assert_eq!(kjor(t.path(), &["foer", "2025"], SVAR).0, 0);
    assert_eq!(kjor(t.path(), &["laas", "2025", "--ja"], "").0, 0);
    let (kode, ut) = kjor(t.path(), &["foer", "2025"], "");
    assert_eq!(kode, 2);
    assert!(ut.contains("2025 er låst"), "{ut}");
}

#[test]
fn foeringen_staar_i_loggen_uten_fodselsnummer() {
    let t = mappe();
    kjor(t.path(), &["foer", "2025"], SVAR);
    let (_, ut) = kjor(t.path(), &["logg"], "");
    assert!(ut.contains("foer 2025  OK") && ut.contains("fil: 2025/regnskap.md"), "{ut}");
    let alt = ut + &fs::read_to_string(t.path().join("2025/regnskap.md")).unwrap() + &fs::read_to_string(t.path().join("2025/svar.yaml")).unwrap();
    assert!(!alt.contains("01010112345"), "fødselsnummer skal ikke i logg, regnskap eller svar");
}

// --- Uten tastatur: slik en språkmodell (eller et skript) leder brukeren gjennom ---

fn json(ut: &str) -> serde_json::Value {
    serde_json::from_str(ut).unwrap_or_else(|e| panic!("ikke JSON ({e}): {ut}"))
}

#[test]
fn neste_viser_spoersmaalet_som_data_uten_aa_lese_tastaturet() {
    let t = mappe();
    let (kode, ut) = kjor(t.path(), &["foer", "2025", "--neste"], "");
    assert_eq!(kode, 0, "{ut}");
    let j = json(&ut);
    assert_eq!(j["aar"], 2025);
    assert_eq!(j["tilstand"], "venter_paa_svar");
    assert_eq!(j["neste"]["id"], "fremfoert");
    assert_eq!(j["neste"]["valg"][0]["id"], "ingen");
    assert!(j["neste"]["valg"][1]["felt"][0]["id"].is_string(), "{ut}");
    assert!(j["slik_svarer_du"].as_str().unwrap().contains("ekorn foer 2025 --svar fremfoert"), "{ut}");
    // Ingenting er lagret av å se.
    assert!(!t.path().join("2025/svar.yaml").exists());
}

#[test]
fn svar_tar_ett_svar_og_viser_det_neste() {
    let t = mappe();
    let (kode, ut) = kjor(t.path(), &["foer", "2025", "--svar", "fremfoert", "ingen"], "");
    assert_eq!(kode, 0, "{ut}");
    assert_eq!(json(&ut)["neste"]["id"], "fjor");
    let (kode, ut) = kjor(t.path(), &["foer", "2025", "--svar", "fjor", "tall", "andre_driftskostnader=100"], "");
    assert_eq!(kode, 0, "{ut}");
    let j = json(&ut);
    assert_eq!(j["neste"]["id"], "fremfoert_kontroll");
    let (kode, ut) = kjor(t.path(), &["foer", "2025", "--svar", "fremfoert_kontroll", "stemmer"], "");
    assert_eq!(kode, 0, "{ut}");
    let j = json(&ut);
    // Det reglene avgjorde følger med, med regelen.
    assert!(j["ferdige"].as_array().unwrap().iter().any(|f| f["automatisk"] == true && f["grunn"].as_str().unwrap().contains("Gebyr fra banken")), "{ut}");
}

#[test]
fn svar_tar_ogsaa_tallet_for_valget_som_veiviseren_viser() {
    let t = mappe();
    // Veiviseren ber om «et tall fra 1 til …». Det samme tallet virker med --svar.
    let (kode, ut) = kjor(t.path(), &["foer", "2025", "--svar", "fremfoert", "1"], "");
    assert_eq!(kode, 0, "{ut}");
    assert_eq!(json(&ut)["neste"]["id"], "fjor");
    // Et ukjent valg avvises, og svaret sier hvilke valg som finnes.
    let (kode, ut) = kjor(t.path(), &["foer", "2025", "--svar", "fjor", "9"], "");
    assert_eq!(kode, 1, "{ut}");
    let avvist = json(&ut)["avvist"].as_str().unwrap().to_string();
    assert!(avvist.contains("tall") && avvist.contains("1 ") , "{avvist}");
}

#[test]
fn svar_paa_feil_spoersmaal_eller_med_feil_verdi_avvises_med_grunn() {
    let t = mappe();
    let (kode, ut) = kjor(t.path(), &["foer", "2025", "--svar", "saldo", "oppgi", "belop=1"], "");
    assert_eq!(kode, 1, "{ut}");
    let j = json(&ut);
    assert_eq!(j["tilstand"], "venter_paa_svar");
    assert!(j["avvist"].as_str().unwrap().contains("fremfoert"), "{ut}");
    assert!(!t.path().join("2025/svar.yaml").exists());
    for s in [vec!["fremfoert", "ingen"], vec!["fjor", "tall", "andre_driftskostnader=100"], vec!["fremfoert_kontroll", "stemmer"], vec!["linje-3", "laan_inn"], vec!["linje-4", "vedtatt", "vedtaksdato=2025-06-01", "slag=ordinaert", "fjor_godkjent=2025-06-01"], vec!["kontoer", "nei"], vec!["utenfor_ekorn", "nei"], vec!["verdifall", "ja"], vec!["laan", "langsiktig"]] {
        let mut a = vec!["foer", "2025", "--svar"];
        a.extend(s);
        assert_eq!(kjor(t.path(), &a, "").0, 0);
    }
    let (kode, ut) = kjor(t.path(), &["foer", "2025", "--svar", "saldo", "oppgi", "belop=1"], "");
    assert_eq!(kode, 1, "{ut}");
    assert!(json(&ut)["avvist"].as_str().unwrap().contains("stemmer ikke"), "{ut}");
    let (kode, ut) = kjor(t.path(), &["foer", "2025", "--svar", "saldo", "oppgi", "belop"], "");
    assert_eq!(kode, 1, "{ut}");
    assert!(json(&ut)["avvist"].as_str().unwrap().contains("felt=verdi"), "{ut}");
}

#[test]
fn hele_aaret_kan_foeres_uten_tastatur_og_skrives_til_slutt() {
    let t = mappe();
    for s in [vec!["fremfoert", "ingen"], vec!["fjor", "tall", "andre_driftskostnader=100"], vec!["fremfoert_kontroll", "stemmer"], vec!["linje-3", "laan_inn"], vec!["linje-4", "vedtatt", "vedtaksdato=2025-06-01", "slag=ordinaert", "fjor_godkjent=2025-06-01"], vec!["kontoer", "nei"], vec!["utenfor_ekorn", "nei"], vec!["verdifall", "ja"], vec!["laan", "langsiktig"], vec!["saldo", "oppgi", "belop=67413"], vec!["ubetalte", "ingen"], vec!["utbytte", "ingen"]] {
        let mut a = vec!["foer", "2025", "--svar"];
        a.extend(s);
        let (kode, ut) = kjor(t.path(), &a, "");
        assert_eq!(kode, 0, "{ut}");
    }
    let (_, ut) = kjor(t.path(), &["foer", "2025", "--neste"], "");
    let j = json(&ut);
    assert_eq!(j["tilstand"], "klar_til_aa_skrives");
    assert!(j["neste"].is_null());
    assert!(j["noekkeltall"].as_array().unwrap().iter().any(|n| n["navn"] == "Årsresultat" && n["kroner"] == 12350), "{ut}");
    assert!(j["slik_svarer_du"].as_str().unwrap().contains("--skriv"), "{ut}");
    // Regnskapet skrives ikke før noen ber om det.
    assert!(!t.path().join("2025/regnskap.md").exists());
    // Svar uten tastatur er forslag (et skript eller en assistent), og bekreftes ved
    // tastaturet før regnskapet skrives. Uten tastatur skrives ingenting.
    assert_eq!(fs::read_to_string(t.path().join("2025/svar.yaml")).unwrap().matches("kilde: \"assistent\"").count(), 12);
    let (kode, ut) = kjor(t.path(), &["foer", "2025", "--skriv"], "bekreft\n");
    assert!(kode != 0 && ut.contains("gitt av assistenten") && ut.contains("tastaturet"), "{ut}");
    assert!(!t.path().join("2025/regnskap.md").exists());
    // Eieren har bekreftet dem (i appen, eller ved tastaturet).
    assert_eq!(ekorn_core::kjerne::bekreft_svar(t.path(), 2025, &ekorn_core::kjerne::svaravtrykk(t.path(), 2025).unwrap()).unwrap(), 12);
    assert_eq!(kjor(t.path(), &["foer", "2025", "--skriv"], "").0, 0);
    assert!(t.path().join("2025/regnskap.md").exists());
    // Loggen viser hvert svar.
    let logg = fs::read_to_string(t.path().join("logg/ekorn.jsonl")).unwrap();
    assert!(logg.contains("Svar på linje-4: vedtatt"), "{logg}");
}

#[test]
fn et_svar_utenfor_modellen_sier_fra_i_tilstanden() {
    let t = mappe();
    for s in [vec!["fremfoert", "ingen"], vec!["fjor", "ingen"], vec!["linje-3", "laan_inn"], vec!["linje-4", "laan_til_eier"]] {
        let mut a = vec!["foer", "2025", "--svar"];
        a.extend(s);
        kjor(t.path(), &a, "");
    }
    let j = json(&kjor(t.path(), &["foer", "2025", "--neste"], "").1);
    assert_eq!(j["tilstand"], "utenfor_modellen");
    assert!(j["utenfor"].is_string());
    assert!(j["slik_svarer_du"].as_str().unwrap().contains(&format!("--angre {}", lid(4))));
}

// --- Funn fra brukertesting ----------------------------------------------------------

#[test]
fn en_skrivefeil_i_et_felt_spoerres_om_igjen_med_en_gang() {
    let t = mappe();
    let (kode, ut) = kjor(t.path(), &["foer", "2025"], "1\n2\nhundre\n100,-\n\n\n\n\n\n\n\nq\n");
    assert_eq!(kode, 0, "{ut}");
    let flat = ut.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(flat.contains("«hundre» er ikke et beløp. Skriv det i kroner, for eksempel 1250 eller 1 250,50."), "{ut}");
    let svar = fs::read_to_string(t.path().join("2025/svar.yaml")).unwrap();
    assert!(svar.contains("100,-") && !svar.contains("hundre"), "{svar}");
}

#[test]
fn ja_og_nei_godtas_der_valgene_er_ja_og_nei() {
    let t = mappe();
    let (_, ut) = kjor(t.path(), &["foer", "2025"], "nei\nq\n");
    assert!(ut.contains("(eller ja/nei)"), "{ut}");
    assert!(fs::read_to_string(t.path().join("2025/svar.yaml")).unwrap().contains("valg: \"ingen\""), "{ut}");
}

#[test]
fn angre_bruker_spoersmaalets_navn_og_virker_ogsaa_helt_til_slutt() {
    let t = mappe();
    let (_, ut) = kjor(t.path(), &["foer", "2025"], "1\na\nq\n");
    assert!(ut.contains("Svaret på «Underskudd fra tidligere år» er tatt tilbake."), "{ut}");
    assert!(!ut.contains("Svaret på fremfoert"), "{ut}");
    // Ved «skrive?»: tull spør igjen, a angrer utbyttesvaret.
    let t = mappe();
    let (kode, ut) = kjor(t.path(), &["foer", "2025"], &SVAR.replace("j\n", "x\na\nq\n"));
    assert_eq!(kode, 0, "{ut}");
    assert!(ut.contains("Svar j, n eller a."), "{ut}");
    assert!(ut.contains("Svaret på «Utbytte for året» er tatt tilbake."), "{ut}");
    assert!(!t.path().join("2025/regnskap.md").exists());
    assert!(!fs::read_to_string(t.path().join("2025/svar.yaml")).unwrap().contains("id: \"utbytte\""));
}

#[test]
fn angre_tar_bare_den_siste_ubetalte_regningen() {
    let t = mappe();
    let inn = "1\n1\n1\n2\n01.06.2025\n1\n01.06.2025\n1\n1\n1\n1\n67413\n2\nA AS\n01.12.2025\n100\n2\nB AS\n02.12.2025\n200\na\nq\n";
    let (_, ut) = kjor(t.path(), &["foer", "2025"], inn);
    assert!(ut.contains("Lagt til: A AS") && ut.contains("Lagt til: B AS"), "{ut}");
    let svar = fs::read_to_string(t.path().join("2025/svar.yaml")).unwrap();
    assert!(svar.contains("A AS") && !svar.contains("B AS"), "{svar}");
}

#[test]
fn uten_svar_paastaar_den_ikke_at_noe_er_lagret() {
    let t = mappe();
    let (_, ut) = kjor(t.path(), &["foer", "2025"], "");
    assert!(!ut.contains("Svarene er lagret"), "{ut}");
    assert!(ut.contains("Ingen svar er gitt ennå"), "{ut}");
}

#[test]
fn et_ferdig_aar_spoer_ikke_om_aa_skrive_paa_nytt() {
    let t = mappe();
    assert_eq!(kjor(t.path(), &["foer", "2025"], SVAR).0, 0);
    let (kode, ut) = kjor(t.path(), &["foer", "2025"], "");
    assert_eq!(kode, 0, "{ut}");
    assert!(ut.contains("Regnskapet for 2025 er allerede skrevet fra disse svarene. Ingenting er endret."), "{ut}");
    assert!(!ut.contains("Ingenting er skrevet"), "{ut}");
    // Femte runde brukertester: neste steg står der, og hele lista vises ikke på nytt.
    assert!(ut.contains("Neste: "), "{ut}");
    assert!(!ut.contains("Gebyr kontohold"), "{ut}");
}

#[test]
fn et_halvferdig_aar_sier_hvor_du_fortsetter() {
    let t = mappe();
    kjor(t.path(), &["foer", "2025"], "1\nq\n");
    let (_, ut) = kjor(t.path(), &["foer", "2025"], "q\n");
    let (i, liste) = (ut.find("Du fortsetter fra steg 2 av ").expect(&ut), ut.find("  ✓ ").expect(&ut));
    assert!(i < liste, "{ut}");
    // Uten svar fra før er det ingenting å fortsette fra.
    let (_, ut) = kjor(mappe().path(), &["foer", "2025"], "q\n");
    assert!(!ut.contains("Du fortsetter"), "{ut}");
}

#[test]
fn q_avslutter_ved_hver_ledetekst_og_svarene_er_lagret() {
    // I et beløpsfelt: q er ikke et beløp, men å avslutte.
    let t = mappe();
    let (kode, ut) = kjor(t.path(), &["foer", "2025"], "1\n2\nq\n");
    assert_eq!(kode, 0, "{ut}");
    assert!(!ut.contains("er ikke et beløp"), "{ut}");
    assert!(ut.contains("(a = tilbake, tomt = 0, q = avslutt)") && ut.contains("Svarene er lagret"), "{ut}");
    assert!(fs::read_to_string(t.path().join("2025/svar.yaml")).unwrap().contains("fremfoert"));
    // Feltet med bare ett valg (saldoen) og et påkrevd felt (vedtaksdatoen).
    for inn in ["1\n2\n100\n\n\n\n\n\n\n\n2\nq\n", "1\n2\n100\n\n\n\n\n\n\n\n2\n01.06.2025\nq\n"] {
        let t = mappe();
        let (kode, ut) = kjor(t.path(), &["foer", "2025"], inn);
        assert_eq!(kode, 0, "{ut}");
        assert!(ut.contains("(a = tilbake, q = avslutt)") && ut.contains("Svarene er lagret") && !ut.contains("«q»"), "{ut}");
    }
}

#[test]
fn nei_virker_der_nettopp_ett_valg_begynner_med_nei() {
    let t = mappe();
    let (_, ut) = kjor(t.path(), &["foer", "2025"], "1\n2\n100\n\n\n\n\n\n\n\n1\n1\n2\n01.06.2025\n1\n01.06.2025\nnei\n1\n1\n1\n67413\nnei\nq\n");
    assert!(ut.contains("(eller nei)"), "{ut}");
    let svar = fs::read_to_string(t.path().join("2025/svar.yaml")).unwrap();
    assert!(svar.contains("id: \"ubetalte\"\n    gjelder: \"\"\n    valg: \"ingen\""), "{svar}");
}

#[test]
fn et_tomt_svar_sier_hva_som_skal_skrives() {
    let t = mappe();
    let (_, ut) = kjor(t.path(), &["foer", "2025"], "\nq\n");
    assert!(ut.contains("Skriv tallet for valget, fra 1 til 2.") && !ut.contains("«» er ikke"), "{ut}");
}

#[test]
fn loggen_viser_hva_som_ble_svart() {
    let t = mappe();
    kjor(t.path(), &["foer", "2025"], SVAR);
    let (_, ut) = kjor(t.path(), &["logg"], "");
    assert!(ut.contains("Svar på «Underskudd fra tidligere år»: Nei, ikke noe underskudd til fremføring"), "{ut}");
    assert!(ut.contains("vedtaksdato=01.06.2025"), "{ut}");
}

#[test]
fn lovhenvisningen_peker_paa_appens_eget_oppslag() {
    let t = mappe();
    let (_, ut) = kjor(t.path(), &["foer", "2025"], "1\n1\n1\nq\n");
    assert!(ut.contains("aksjeloven § 8-1") && ut.contains("ekorn lov asl 8-1"), "{ut}");
    assert!(!ut.contains("python") && !ut.contains(".py"), "{ut}");
}

#[test]
fn bankfila_kan_hentes_inn_derfra_den_ligger() {
    let t = tempfile::tempdir().unwrap();
    fs::write(t.path().join("selskap.yaml"), SELSKAP).unwrap();
    fs::write(t.path().join("Kontoutskrift 2025.csv"), BANK).unwrap();
    let (kode, ut) = kjor(t.path(), &["foer", "2025"], "");
    assert_eq!(kode, 2, "{ut}");
    assert!(ut.contains("ekorn foer 2025 --bank \"Kontoutskrift 2025.csv\""), "{ut}");
    let fil = t.path().join("Kontoutskrift 2025.csv");
    let (kode, ut) = kjor(t.path(), &["foer", "2025", "--bank", fil.to_str().unwrap()], "q\n");
    assert_eq!(kode, 0, "{ut}");
    assert!(ut.contains("7 linjer er lagt i 2025/bankeksport.csv"), "{ut}");
    assert!(t.path().join("2025/bankeksport.csv").exists() && fil.exists());
    // En fil som ikke kan leses legges ikke inn, og en bankeksport som finnes overskrives ikke.
    fs::write(t.path().join("rar.csv"), "a;b\n1;2\n").unwrap();
    let (kode, _) = kjor(t.path(), &["foer", "2026", "--bank", t.path().join("rar.csv").to_str().unwrap()], "");
    assert_eq!(kode, 2);
    assert!(!t.path().join("2026").exists());
    let (kode, ut) = kjor(t.path(), &["foer", "2025", "--bank", fil.to_str().unwrap()], "");
    assert_eq!(kode, 2);
    assert!(ut.contains("finnes fra før"), "{ut}");
}

#[test]
fn fila_fra_megleren_hentes_inn_sammen_med_bankfila() {
    let t = tempfile::tempdir().unwrap();
    fs::write(t.path().join("selskap.yaml"), SELSKAP).unwrap();
    fs::write(t.path().join("b.csv"), BANK).unwrap();
    fs::write(t.path().join("m.csv"), "dato;type;verdipapir;isin;antall;belop\n2025-06-30;rente;;;;10\n").unwrap();
    // Uten fila etter flagget lagres ingenting.
    let (kode, ut) = kjor(t.path(), &["foer", "2025", "--megler"], "");
    assert_eq!(kode, 2, "{ut}");
    assert!(ut.contains("--megler trenger fila fra megleren"), "{ut}");
    // En fil som ikke er meglerens, legges ikke inn.
    let (kode, ut) = kjor(t.path(), &["foer", "2025", "--megler", "b.csv"], "");
    assert_eq!(kode, 2, "{ut}");
    assert!(ut.contains("kan ikke brukes som fila fra megleren") && !t.path().join("2025/megler.csv").exists(), "{ut}");
    let (kode, ut) = kjor(t.path(), &["foer", "2025", "--bank", "b.csv", "--megler", "m.csv"], "q\n");
    assert_eq!(kode, 0, "{ut}");
    assert!(ut.contains("7 linjer er lagt i 2025/bankeksport.csv") && ut.contains("1 linje er lagt i 2025/megler.csv"), "{ut}");
    assert!(t.path().join("2025/megler.csv").exists() && t.path().join("m.csv").exists());
    // Veiviseren teller med linjene hos megleren og spørsmålene om kontoen der.
    let flytende = ut.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(flytende.contains("1 fra megleren") && flytende.contains("kontoen hos megleren"), "{ut}");
    let (kode, ut) = kjor(t.path(), &["foer", "2025", "--megler", "m.csv"], "");
    assert_eq!(kode, 2);
    assert!(ut.contains("finnes fra før"), "{ut}");
    // Med --neste er standard ut bare JSON.
    let t2 = tempfile::tempdir().unwrap();
    fs::write(t2.path().join("selskap.yaml"), SELSKAP).unwrap();
    fs::write(t2.path().join("b.csv"), BANK).unwrap();
    fs::write(t2.path().join("m.csv"), "dato;type;verdipapir;isin;antall;belop\n").unwrap();
    let ut = Command::new(env!("CARGO_BIN_EXE_ekorn")).arg("--mappe").arg(t2.path()).args(["foer", "2025", "--bank", "b.csv", "--megler", "m.csv", "--neste"]).output().unwrap();
    let json: serde_json::Value = serde_json::from_slice(&ut.stdout).expect("standard ut er JSON og ikke noe annet");
    assert_eq!(json["tilstand"], "venter_paa_svar");
    assert!(String::from_utf8_lossy(&ut.stderr).contains("0 linjer er lagt i 2025/megler.csv"));
    let (_, hjelp) = kjor(t.path(), &["hjelp", "foer"], "");
    assert!(hjelp.contains("--megler <fil>"), "{hjelp}");
}

#[test]
fn et_aar_som_ikke_er_over_kan_ikke_foeres() {
    let t = mappe();
    let (kode, ut) = kjor(t.path(), &["foer", "2999"], "");
    assert_eq!(kode, 2);
    assert!(ut.contains("2999 er ikke over"), "{ut}");
}

#[test]
fn eksempeldata_i_selskapsfila_gir_en_advarsel() {
    let t = mappe();
    let (_, ut) = kjor(t.path(), &["foer", "2025"], "q\n");
    assert!(ut.contains("selskap.yaml har fortsatt eksempeldataene"), "{ut}");
    fs::write(t.path().join("selskap.yaml"), SELSKAP.replace("123456789", "999999999").replace("Eksempel Holding AS", "Mitt Holding AS")).unwrap();
    let (_, ut) = kjor(t.path(), &["foer", "2025"], "q\n");
    assert!(!ut.contains("eksempeldataene"), "{ut}");
}

#[test]
fn naar_regnskapet_er_skrevet_staar_det_hva_som_gjenstaar() {
    let t = mappe();
    let (_, ut) = kjor(t.path(), &["foer", "2025"], SVAR);
    assert!(ut.contains("Dette gjenstår for 2025:"), "{ut}");
    assert!(ut.contains("02.02.2026") && ut.contains("01.06.2026") && ut.contains("31.07.2026"), "{ut}");
    // Fristene for 2025 har gått ut, og det står der: datoen alene ser ut som en frist som kommer.
    let frist = ekorn_core::kjerne::frister_for(2025).into_iter().find(|(_, n)| n.contains("RF-1086")).unwrap().0;
    let dager = (ekorn_core::i_dag() - frist).num_days();
    assert!(ut.contains(&format!("Aksjonærregisteroppgaven: frist 02.02.2026, gikk ut for {dager} dager siden")), "{ut}");
    assert!(ut.contains("Skattemeldingen: frist 01.06.2026, gikk ut for"), "{ut}");
    assert!(ut.contains("Betalbar skatt for 2025 er 63 kr"), "{ut}");
}

#[test]
fn neste_med_bankfil_gir_ren_json_paa_standard_ut() {
    let t = tempfile::tempdir().unwrap();
    fs::write(t.path().join("selskap.yaml"), SELSKAP).unwrap();
    fs::write(t.path().join("b.csv"), BANK).unwrap();
    let ut = Command::new(env!("CARGO_BIN_EXE_ekorn")).arg("--mappe").arg(t.path()).args(["foer", "2025", "--bank", "b.csv", "--neste"]).output().unwrap();
    let json: serde_json::Value = serde_json::from_slice(&ut.stdout).expect("standard ut er JSON og ikke noe annet");
    assert_eq!(json["tilstand"], "venter_paa_svar");
    assert!(json["bilag"].is_array());
    assert!(String::from_utf8_lossy(&ut.stderr).contains("linjer er lagt i"));
}
