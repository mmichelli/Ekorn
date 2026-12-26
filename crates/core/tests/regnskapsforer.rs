//! Pakken til regnskapsføreren, og merknadene som kommer tilbake.

use std::fs;
use std::path::Path;

use ekorn_core::kjerne::{self, Sendes, Svarutfall};
use ekorn_core::regnskapsforer::{self, Gjelder, Maal, Status};
use ekorn_core::sending::{maskinporten, Foresporsel, Miljo, Svar, Transport};
use ekorn_core::sprak::{self, Sprak};

mod felles;

const SELSKAP: &str = include_str!("../../../selskap.example.yaml");
const BANK: &str = include_str!("../../../bankeksport.example.csv");
const FNR: &str = "24847799354";

/// Avtrykket eieren fikk da det ble vist hva som sendes.
fn sett(rot: &Path, hva: Sendes, miljo: Miljo) -> String {
    kjerne::kan_sendes(rot, 2025, hva, miljo).map(|f| f.avtrykk).unwrap_or_default()
}

fn svar(rot: &Path, valg: &str, felt: &[(&str, &str)]) {
    let s = kjerne::veiviser_naa(rot, 2025).unwrap().neste.expect("et spørsmål venter");
    if let Svarutfall::Avvist(f) = felles::forbi_sjekklista(rot, 2025, kjerne::veiviser_svar(rot, 2025, &s, valg, felt).unwrap()) {
        panic!("avvist: {f}");
    }
}

/// Et ført år med protokoll, tallgrunnlag, filene til myndighetene og ett bilag.
fn klart_aar() -> tempfile::TempDir {
    let t = tempfile::tempdir().unwrap();
    let rot = t.path().join("regnskap");
    fs::create_dir_all(rot.join("2025")).unwrap();
    fs::write(rot.join("selskap.yaml"), SELSKAP).unwrap();
    fs::write(rot.join("2025/bankeksport.csv"), BANK).unwrap();
    svar(&rot, "ingen", &[]);
    svar(&rot, "tall", &[("andre_driftskostnader", "100")]);
    svar(&rot, "stemmer", &[]);
    svar(&rot, "laan_inn", &[]);
    svar(&rot, "vedtatt", &[("vedtaksdato", "2025-06-01"), ("slag", "ordinaert"), ("fjor_godkjent", "2025-06-01")]);
    svar(&rot, "nei", &[]);
    svar(&rot, "ja", &[]);
    svar(&rot, "langsiktig", &[]);
    svar(&rot, "oppgi", &[("belop", "67413")]);
    svar(&rot, "ingen", &[]);
    svar(&rot, "ingen", &[]);
    assert!(kjerne::veiviser_skriv(&rot, 2025, false, "2026-02-01").unwrap().avvik.is_empty());
    kjerne::skriv_protokoll(&rot, 2025, "20.05.2026").unwrap();
    kjerne::skriv_config(&rot, 2025, Some(5_000_000), None).unwrap();
    kjerne::skriv_innsending(&rot, 2025, None, None, "2026-12-18").unwrap();
    let pdf = t.path().join("laaneavtale.pdf");
    fs::write(&pdf, b"%PDF-1.4 laaneavtale").unwrap();
    let nr = kjerne::bilag(&rot, 2025).unwrap().iter().find(|r| r.krav.gjelder.contains("Innskudd fra eier")).unwrap().nr.to_string();
    kjerne::legg_ved_bilag(&rot, 2025, &nr, &pdf).unwrap();
    t
}

fn rot(t: &tempfile::TempDir) -> std::path::PathBuf {
    t.path().join("regnskap")
}

fn les_mappe(m: &Path) -> Vec<(String, Vec<u8>)> {
    let mut ut = Vec::new();
    fn gaa(base: &Path, m: &Path, ut: &mut Vec<(String, Vec<u8>)>) {
        for e in fs::read_dir(m).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                gaa(base, &p, ut);
            } else {
                ut.push((p.strip_prefix(base).unwrap().to_string_lossy().into_owned(), fs::read(&p).unwrap()));
            }
        }
    }
    gaa(m, m, &mut ut);
    ut.sort();
    ut
}

fn sha(b: &[u8]) -> String {
    ekorn_core::sending::tilstand::sha256_av(b)
}

#[test]
fn pakken_har_det_regnskapsfoereren_trenger_uten_foedselsnummer_og_uten_selskap_yaml() {
    let t = klart_aar();
    let rot = rot(&t);
    let til = t.path().join("pakke");
    let k = regnskapsforer::skriv_pakke(&rot, 2025, Maal::Mappe(&til), "2026-12-19", false).unwrap();
    let tekst = k.linjer.join("\n");
    assert!(tekst.contains("fødselsnummer er ikke med") && tekst.contains("--med-fodselsnummer"), "{tekst}");
    let filer = les_mappe(&til);
    let navn: Vec<&str> = filer.iter().map(|(n, _)| n.as_str()).collect();
    for f in ["README.md", "gjennomgang.md", "regnskap.md", "spesifikasjoner.md", "saf-t.xml", "saldobalanse.csv", "hovedbok.csv", "protokoll.md", "bilagsoversikt.md", "innsendingsstatus.md", "uttalelse-fra-styret.md", "regnskapsforer.yaml", "grunnlag.sha256", "sjekksummer.sha256", "svar.yaml"] {
        assert!(navn.contains(&f), "{f} mangler: {navn:?}");
    }
    assert!(navn.iter().any(|n| n.starts_with("innsending/aarsregnskap_") && n.ends_with("_hovedskjema.xml")), "{navn:?}");
    let nr = kjerne::bilag(&rot, 2025).unwrap().iter().find(|r| r.krav.gjelder.contains("Innskudd fra eier")).unwrap().nr;
    let prefiks = format!("bilag/{nr:02} ");
    assert!(navn.iter().any(|n| n.starts_with(&prefiks)), "bilaget har nummeret fra ekorn bilag: {navn:?}");
    assert!(!navn.iter().any(|n| n.contains("selskap.yaml") || n.contains("config.yaml") || n.contains("underskjema_") || n.ends_with(".pem")), "{navn:?}");
    assert!(!navn.iter().any(|n| n.starts_with("med-fodselsnummer")), "{navn:?}");
    for (n, innhold) in &filer {
        assert!(!String::from_utf8_lossy(innhold).contains(FNR), "{n} har fødselsnummer");
    }
    let readme = String::from_utf8_lossy(&filer.iter().find(|(n, _)| n == "README.md").unwrap().1).into_owned();
    assert!(readme.contains("Ikke med") && readme.contains("config.yaml") && readme.contains("Det Ekorn ikke har kontrollert") && readme.contains("gjennomgatt:"), "{readme}");
    // Sjekksummene stemmer med filene, og versjonen er sjekksummen av grunnlaget.
    let summer = String::from_utf8_lossy(&filer.iter().find(|(n, _)| n == "sjekksummer.sha256").unwrap().1).into_owned();
    let mut sjekket = 0;
    for l in summer.lines().filter(|l| !l.starts_with('#')) {
        let (s, f) = l.split_once("  ").unwrap();
        let innhold = &filer.iter().find(|(n, _)| n == f).unwrap_or_else(|| panic!("{f} står i sjekksummene men ikke i pakken")).1;
        assert_eq!(s, sha(innhold), "{f}");
        sjekket += 1;
    }
    assert_eq!(sjekket, filer.len() - 2, "alle filer utenom sjekksummene og merket");
    let grunnlag = &filer.iter().find(|(n, _)| n == "grunnlag.sha256").unwrap().1;
    let versjon = sha(grunnlag);
    assert!(readme.contains(&versjon));
    assert_eq!(regnskapsforer::versjon(&rot, 2025).unwrap(), versjon);
    for l in String::from_utf8_lossy(grunnlag).lines().filter(|l| !l.starts_with('#')) {
        let (s, f) = l.split_once("  ").unwrap();
        assert_eq!(s, sha(&fs::read(rot.join("2025").join(f)).unwrap()), "{f}");
    }
    // Bilagsoversikten viser fila med sjekksum, og hvilket bilag i hovedboken den hører til.
    let oversikt = String::from_utf8_lossy(&filer.iter().find(|(n, _)| n == "bilagsoversikt.md").unwrap().1).into_owned();
    let bilagsfil = filer.iter().find(|(n, _)| n.starts_with(&prefiks)).unwrap();
    assert!(oversikt.contains(&sha(&bilagsfil.1)), "{oversikt}");
    let rad = oversikt.lines().find(|l| l.contains("laaneavtale.pdf")).unwrap();
    let nr = rad.split('|').nth(1).unwrap().trim().to_string();
    assert!(!rad.ends_with("| – |"), "bilaget er knyttet til et bilag i hovedboken: {rad}");
    let hb = String::from_utf8_lossy(&filer.iter().find(|(n, _)| n == "hovedbok.csv").unwrap().1).into_owned();
    assert!(hb.lines().any(|l| l.ends_with(&format!(";{nr}"))), "hovedboken viser til bilag {nr}: {hb}");
    // Den skrives over neste gang, men ikke en mappe som ikke er en pakke.
    regnskapsforer::skriv_pakke(&rot, 2025, Maal::Mappe(&til), "2026-12-19", false).unwrap();
    let annen = t.path().join("annet");
    fs::create_dir(&annen).unwrap();
    fs::write(annen.join("viktig.txt"), "x").unwrap();
    let e = regnskapsforer::skriv_pakke(&rot, 2025, Maal::Mappe(&annen), "2026-12-19", false).unwrap_err();
    assert!(e.contains("ikke en pakke fra Ekorn") && annen.join("viktig.txt").exists(), "{e}");
    let e = regnskapsforer::skriv_pakke(&rot, 2025, Maal::Mappe(&rot.join("2025/pakke")), "2026-12-19", false).unwrap_err();
    assert!(e.contains("årsmappe"), "{e}");
}

#[test]
fn foedselsnummer_er_bare_med_naar_eieren_ber_om_det_i_en_egen_mappe() {
    let t = klart_aar();
    let rot = rot(&t);
    let til = t.path().join("pakke");
    regnskapsforer::skriv_pakke(&rot, 2025, Maal::Mappe(&til), "2026-12-19", true).unwrap();
    let filer = les_mappe(&til);
    for (n, innhold) in &filer {
        if String::from_utf8_lossy(innhold).contains(FNR) {
            assert!(n.starts_with("med-fodselsnummer/"), "{n}");
        }
    }
    assert!(filer.iter().any(|(n, _)| n == "med-fodselsnummer/config.yaml"));
    assert!(filer.iter().any(|(n, _)| n.starts_with("med-fodselsnummer/innsending/aksjonaerregister_") && n.contains("underskjema")));
    assert!(String::from_utf8_lossy(&filer.iter().find(|(n, _)| n == "med-fodselsnummer/README.md").unwrap().1).contains("fødselsnummer"));
    assert!(!filer.iter().any(|(n, _)| n.contains("selskap.yaml")));
    // Versjonen er den samme med og uten: grunnlaget har ikke filene med fødselsnummer.
    let g = |f: &[(String, Vec<u8>)]| sha(&f.iter().find(|(n, _)| n == "grunnlag.sha256").unwrap().1);
    let uten = t.path().join("uten");
    regnskapsforer::skriv_pakke(&rot, 2025, Maal::Mappe(&uten), "2026-12-19", false).unwrap();
    assert_eq!(g(&filer), g(&les_mappe(&uten)));
}

#[test]
fn zip_fila_har_de_samme_filene() {
    let t = klart_aar();
    let rot = rot(&t);
    let zip = t.path().join("pakke.zip");
    regnskapsforer::skriv_pakke(&rot, 2025, Maal::Zip(&zip), "2026-12-19", false).unwrap();
    let b = fs::read(&zip).unwrap();
    assert!(b.starts_with(b"PK\x03\x04"));
    let tekst = String::from_utf8_lossy(&b);
    assert!(tekst.contains("regnskapsforer-2025/README.md") && tekst.contains("regnskapsforer-2025/saldobalanse.csv"));
    assert!(!tekst.contains("selskap.yaml") && !tekst.contains(FNR));
    // Kan skrives over, men ikke en annen fil.
    regnskapsforer::skriv_pakke(&rot, 2025, Maal::Zip(&zip), "2026-12-19", false).unwrap();
    let annen = t.path().join("annen.zip");
    fs::write(&annen, "ikke en pakke").unwrap();
    assert!(regnskapsforer::skriv_pakke(&rot, 2025, Maal::Zip(&annen), "2026-12-19", false).unwrap_err().contains("ikke en pakke fra Ekorn"));
    // unzip kan lese den, når det finnes på maskinen.
    if let Ok(ut) = std::process::Command::new("unzip").arg("-t").arg(&zip).output() {
        assert!(ut.status.success(), "{}", String::from_utf8_lossy(&ut.stdout));
    }
}

#[test]
fn saldobalansen_er_csv_som_excel_aapner() {
    let t = klart_aar();
    let rot = rot(&t);
    let til = t.path().join("pakke");
    regnskapsforer::skriv_pakke(&rot, 2025, Maal::Mappe(&til), "2026-12-19", false).unwrap();
    let b = fs::read(til.join("saldobalanse.csv")).unwrap();
    assert!(b.starts_with(&[0xEF, 0xBB, 0xBF]), "UTF-8 med BOM");
    let tekst = String::from_utf8(b[3..].to_vec()).unwrap();
    let mut linjer = tekst.split("\r\n");
    assert_eq!(linjer.next().unwrap(), "konto;navn;inngående;bevegelse;utgående");
    let bank = linjer.clone().find(|l| l.starts_with("1920;")).unwrap();
    let f: Vec<&str> = bank.split(';').collect();
    assert_eq!(f[1], "Bankinnskudd");
    assert_eq!(f[2], "45000,00");
    assert_eq!(f[4], "67413,00");
    assert_eq!(f[3], "22413,00");
    // Saldobalansen går i null.
    let sum: i64 = linjer.filter(|l| !l.is_empty()).map(|l| l.split(';').nth(4).unwrap().replace(',', "").parse::<i64>().unwrap()).sum();
    assert_eq!(sum, 0, "{tekst}");
    let hb = String::from_utf8(fs::read(til.join("hovedbok.csv")).unwrap()[3..].to_vec()).unwrap();
    assert!(hb.starts_with("bilag;dato;konto;kontonavn;tekst;debet;kredit;referanse;dokumentasjon (ekorn bilag)\r\n"), "{hb}");
}

fn merknader(rot: &Path, yaml: &str) {
    fs::write(rot.join("2025/regnskapsforer.yaml"), yaml).unwrap();
}

/// Gjelder-teksten for det første svaret på en banklinje, slik malen viser den.
fn foerste_linjesvar(rot: &Path) -> (String, String) {
    let i = regnskapsforer::Innhold::les(rot, 2025);
    let (id, _, klartekst, ..) = i.svar.iter().find(|(id, ..)| id.starts_with("linje-")).unwrap().clone();
    (id, klartekst)
}

#[test]
fn merknader_leses_paa_innholdet_og_viser_hva_eieren_kan_gjoere() {
    let t = klart_aar();
    let rot = rot(&t);
    let (id, klartekst) = foerste_linjesvar(&rot);
    merknader(&rot, &format!("merknader:\n  - gjelder: \"{klartekst}\"\n    status: endre\n    kommentar: \"Dette er et innskudd av kapital\"\n    forslag: \"tilleggsinnbetaling\"\n  - bilag: 1\n    status: ok\n  - fil: protokoll.md\n    status: spørsmål\n    kommentar: Var alle aksjonærene til stede?\n  - gjelder: generelt\n    status: mangler_dokument\n    kommentar: Send bankens årsoppgave.\n  - gjelder: \"noe som ikke finnes\"\n    status: sporsmal\n"));
    let a = regnskapsforer::aapne(&rot, 2025).unwrap();
    assert_eq!(a.len(), 4);
    assert!(matches!(&a[0].gjelder, Gjelder::Svar { id: i, .. } if *i == id), "{:?}", a[0]);
    assert_eq!(a[0].status, Status::Endre);
    assert_eq!(a[1].gjelder, Gjelder::Fil("protokoll.md".into()));
    assert_eq!(a[2].gjelder, Gjelder::Generelt);
    assert!(matches!(a[3].gjelder, Gjelder::Ukjent(_)));
    let ut = regnskapsforer::utfyllende(&a[0], 2025).join("\n");
    assert!(ut.contains(&format!("ekorn foer 2025 --angre {id}")) && ut.contains("tilleggsinnbetaling") && ut.contains("innskudd av kapital"), "{ut}");
    // Også med dato, tekst og beløp skrevet på en annen måte.
    let svarfil = fs::read_to_string(rot.join("2025/svar.yaml")).unwrap();
    let gjelder = svarfil.lines().find(|l| l.contains("gjelder:") && l.contains("2025-")).unwrap().split_once("gjelder: ").unwrap().1.trim_matches('"').to_string();
    merknader(&rot, &format!("merknader:\n  - gjelder: \"{gjelder}\"\n    status: endre\n"));
    assert!(matches!(regnskapsforer::aapne(&rot, 2025).unwrap()[0].gjelder, Gjelder::Svar { .. }));
    // En linje reglene førte, kan også få en merknad.
    let i = regnskapsforer::Innhold::les(&rot, 2025);
    let (linje, _) = i.linjer.iter().find(|(k, _)| k.contains("Utbytte fra Fjordheim")).expect("utbyttet er ført etter regel").clone();
    merknader(&rot, &format!("merknader:\n  - gjelder: \"{linje}\"\n    status: spørsmål\n    kommentar: Er dette utbytte for 2024?\n"));
    let a = regnskapsforer::aapne(&rot, 2025).unwrap();
    assert_eq!(a[0].gjelder, Gjelder::Linje(linje.clone()));
    let k = regnskapsforer::kort(&a[0]);
    assert!(k.contains("ført etter regel") && k.ends_with("Er dette utbytte for 2024?"), "{k}");
    // Et spørsmål besvares hos regnskapsføreren, og runden tilbake er forklart.
    let u = regnskapsforer::utfyllende(&a[0], 2025).join("\n");
    assert!(u.contains("Svar regnskapsføreren") && u.contains("ekorn regnskapsforer 2025 --til") && u.contains("--legg-inn"), "{u}");
    // Status viser de åpne merknadene, og neste steg sier fra.
    merknader(&rot, "merknader:\n  - gjelder: generelt\n    status: mangler_dokument\n    kommentar: Send bankens årsoppgave.\n");
    let s = regnskapsforer::statuslinjer(&rot, 2025).join("\n");
    assert!(s.contains("1 åpen merknad") && s.contains("bankens årsoppgave"), "{s}");
    assert!(kjerne::status(&rot, 2025).neste.unwrap().contains("ekorn regnskapsforer 2025 --merknader"));
}

#[test]
fn en_fil_som_ikke_kan_leses_gir_en_klar_melding() {
    let t = klart_aar();
    let rot = rot(&t);
    for (yaml, ventet) in [
        ("merknader:\n  - gjelder: generelt\n    status: kanskje\n", "«kanskje»"),
        ("merknader:\n  - gjelder: generelt\n", "mangler status"),
        ("merknader:\n  - status: ok\n", "sier ikke hva den gjelder"),
        ("merknader: [\n", "kan ikke leses"),
        ("merknader: ja\n", "skal være en liste"),
        ("gjennomgatt:\n  dato: 2027-01-10\n  navn: Kari\n  versjon: abc\n", "64 tegn"),
        ("merknader:\n  - bilag: tre\n    status: ok\n", "bilag «tre»"),
    ] {
        merknader(&rot, yaml);
        let e = regnskapsforer::aapne(&rot, 2025).unwrap_err();
        assert!(e.contains(ventet) && e.contains("2025/regnskapsforer.yaml") && e.contains("Ingenting er endret"), "{yaml}: {e}");
        // En fil Ekorn ikke kan lese stopper også innsendingen: Ekorn vet ikke hva som er åpent.
        assert!(kjerne::skriv_innsending(&rot, 2025, None, None, "2026-12-19").unwrap_err().contains(ventet));
    }
    let e = sprak::med(Sprak::En, || {
        merknader(&rot, "merknader:\n  - gjelder: generelt\n    status: kanskje\n");
        regnskapsforer::aapne(&rot, 2025).unwrap_err()
    });
    assert!(e.contains("Nothing was changed") && e.contains("«kanskje»") || e.contains("\"kanskje\""), "{e}");
}

struct IngenNett;
impl Transport for IngenNett {
    fn send(&mut self, f: &Foresporsel) -> Result<Svar, String> {
        panic!("ingen kall skal gjøres: {}", f.url);
    }
}

#[test]
fn aapne_merknader_stopper_innsending_og_sending_til_de_er_ok() {
    let t = klart_aar();
    let rot = rot(&t);
    merknader(&rot, "merknader:\n  - gjelder: generelt\n    status: spørsmål\n    kommentar: Har selskapet andre bankkontoer?\n  - bilag: 1\n    status: ok\n");
    let e = kjerne::skriv_innsending(&rot, 2025, None, None, "2026-12-19").unwrap_err();
    assert!(e.contains("1 åpen merknad") && e.contains("andre bankkontoer") && e.contains("Ingen filer er skrevet"), "{e}");
    let klient = maskinporten::Klientdata { klient_id: "k".into(), kid: "kid".into(), privat_pem: String::new() };
    for hva in [Sendes::Aksjonaerregister, Sendes::Aarsregnskap, Sendes::Skattemelding] {
        let e = kjerne::kan_sendes(&rot, 2025, hva, Miljo::Test).unwrap_err();
        assert!(e.contains("åpen merknad") && e.contains("Ingenting er sendt"), "{e}");
        let e = kjerne::send(&rot, 2025, hva, "send", &sett(&rot, hva, Miljo::Test), &klient, Miljo::Test, &mut IngenNett).unwrap_err();
        assert!(e.contains("åpen merknad"), "{e}");
    }
    let e = sprak::med(Sprak::En, || kjerne::skriv_innsending(&rot, 2025, None, None, "2026-12-19").unwrap_err());
    assert!(e.contains("1 open note") && e.contains("andre bankkontoer"), "{e}");
    merknader(&rot, "merknader:\n  - gjelder: generelt\n    status: ok\n    kommentar: Avklart.\n");
    assert!(kjerne::skriv_innsending(&rot, 2025, None, None, "2026-12-19").is_ok());
    assert!(kjerne::kan_sendes(&rot, 2025, Sendes::Aksjonaerregister, Miljo::Test).is_ok());
}

#[test]
fn gjennomgang_med_versjon_viser_om_grunnlaget_er_endret_etterpaa() {
    let t = klart_aar();
    let rot = rot(&t);
    let til = t.path().join("pakke");
    regnskapsforer::skriv_pakke(&rot, 2025, Maal::Mappe(&til), "2026-12-19", false).unwrap();
    let versjon = regnskapsforer::versjon(&rot, 2025).unwrap();
    let svar = format!("merknader: []\ngjennomgatt:\n  dato: \"2027-01-10\"\n  navn: \"Revisor Rita\"\n  versjon: \"{versjon}\"\n");
    let fil = t.path().join("svar-fra-regnskapsforer.yaml");
    fs::write(&fil, &svar).unwrap();
    let k = regnskapsforer::legg_inn(&rot, 2025, &fil).unwrap();
    assert!(k.linjer.join("\n").contains("uendret"), "{:?}", k.linjer);
    let s = regnskapsforer::statuslinjer(&rot, 2025).join("\n");
    assert!(s.contains("Revisor Rita") && s.contains("uendret"), "{s}");
    // Kvitteringer og lås endrer ikke grunnlaget.
    fs::write(rot.join("2025/innsending/kvittering_aksjonaerregister.json"), "{\"hva\":\"aksjonaerregister\",\"miljo\":\"test\"}").unwrap();
    assert_eq!(regnskapsforer::versjon(&rot, 2025).unwrap(), versjon);
    // Et endret svar gir et nytt grunnlag, og Ekorn sier hvilken fil.
    let (id, _) = foerste_linjesvar(&rot);
    let svarfil = rot.join("2025/svar.yaml");
    fs::write(&svarfil, fs::read_to_string(&svarfil).unwrap() + "\n").unwrap();
    let s = regnskapsforer::statuslinjer(&rot, 2025).join("\n");
    assert!(s.contains("endret etterpå") && s.contains("svar.yaml"), "{s}");
    let s = sprak::med(Sprak::En, || regnskapsforer::statuslinjer(&rot, 2025).join("\n"));
    assert!(s.contains("Revisor Rita") && s.contains("changed since"), "{s}");
    let _ = id;
    // En fil som ikke kan leses legges ikke inn.
    fs::write(&fil, "merknader:\n  - status: ok\n").unwrap();
    assert!(regnskapsforer::legg_inn(&rot, 2025, &fil).is_err());
    assert_eq!(fs::read_to_string(rot.join("2025/regnskapsforer.yaml")).unwrap(), svar);
}

#[test]
fn innsendingsstatus_sier_rett_ut_at_fristene_har_gaatt_ut() {
    let t = klart_aar();
    let rot = rot(&t);
    fs::write(rot.join("2025/innsending/kvittering_aksjonaerregister.json"), "{\"hva\":\"aksjonaerregister\",\"aar\":2025,\"miljo\":\"produksjon\",\"tid\":\"2026-01-20T10:00:00Z\",\"svar\":[\"Skatteetaten kvitterte med forsendelses-id f-42.\"]}").unwrap();
    let til = t.path().join("pakke");
    regnskapsforer::skriv_pakke(&rot, 2025, Maal::Mappe(&til), "2026-12-19", false).unwrap();
    let s = fs::read_to_string(til.join("innsendingsstatus.md")).unwrap();
    assert!(s.contains("f-42") && s.contains("2026-01-20"), "{s}");
    let skatt = s.lines().find(|l| l.contains("Skattemeldingen")).unwrap();
    assert!(skatt.contains("gikk ut for") && skatt.contains("Ingen kvittering"), "{skatt}");
    let rf = s.lines().find(|l| l.contains("RF-1086")).unwrap();
    assert!(!rf.contains("gikk ut"), "sendt i tide: {rf}");
    let u = fs::read_to_string(til.join("uttalelse-fra-styret.md")).unwrap();
    assert!(u.contains("Uttalelse fra styret") && u.contains("Kari Nordmann") && u.contains("67 413 kr"), "{u}");
}

#[test]
fn autorisert_regnskapsfoerer_kan_oppgis_i_aarsregnskapet() {
    let t = klart_aar();
    let rot = rot(&t);
    let hoved = || fs::read_to_string(rot.join("2025/innsending/aarsregnskap_2025_123456789_hovedskjema.xml")).unwrap();
    assert!(hoved().contains(r#"orid="34670">nei<"#) && hoved().contains(r#"orid="34671">nei<"#));
    fs::write(rot.join("selskap.yaml"), format!("{SELSKAP}\nregnskapsforer:\n  navn: \"Regnskap AS\"\n  bistand: bistand\n")).unwrap();
    assert!(kjerne::status(&rot, 2025).neste.unwrap().contains("ekorn innsending"), "filene er utdaterte når bistanden endres");
    kjerne::skriv_innsending(&rot, 2025, None, None, "2026-12-18").unwrap();
    assert!(hoved().contains(r#"orid="34670">nei<"#) && hoved().contains(r#"orid="34671">ja<"#), "{}", hoved());
    fs::write(rot.join("selskap.yaml"), format!("{SELSKAP}\nregnskapsforer:\n  navn: \"Regnskap AS\"\n  bistand: utarbeidet\n")).unwrap();
    kjerne::skriv_innsending(&rot, 2025, None, None, "2026-12-18").unwrap();
    assert!(hoved().contains(r#"orid="34670">ja<"#) && hoved().contains(r#"orid="34671">ja<"#));
    fs::write(rot.join("selskap.yaml"), format!("{SELSKAP}\nregnskapsforer:\n  bistand: litt\n")).unwrap();
    assert!(kjerne::skriv_innsending(&rot, 2025, None, None, "2026-12-18").unwrap_err().contains("«litt»"));
}

// --- Sjette runde: Kari, regnskapsføreren som fikk pakken ------------------------------

/// Åpne merknader stopper innsendingen før Ekorn ber om tallgrunnlaget: det er det
/// regnskapsføreren venter på som er neste steg.
#[test]
fn aapne_merknader_sies_foer_et_manglende_tallgrunnlag() {
    let t = klart_aar();
    let rot = rot(&t);
    fs::remove_file(rot.join("2025/config.yaml")).unwrap();
    merknader(&rot, "merknader:\n  - gjelder: generelt\n    status: spørsmål\n    kommentar: Har selskapet andre bankkontoer?\n");
    let e = kjerne::skriv_innsending(&rot, 2025, None, None, "2026-12-19").unwrap_err();
    assert!(e.contains("1 åpen merknad") && !e.contains("config.yaml"), "{e}");
}

/// En merknad på en linje reglene førte, har ikke noe svar å ta tilbake. Eieren får vite
/// hvor linja kommer fra og hva som kan rettes.
#[test]
fn en_merknad_paa_en_linje_ført_etter_regel_sier_hva_eieren_kan_rette() {
    let t = klart_aar();
    let rot = rot(&t);
    let i = regnskapsforer::Innhold::les(&rot, 2025);
    let (linje, _) = i.linjer.first().expect("en linje ført etter regel").clone();
    merknader(&rot, &format!("merknader:\n  - gjelder: \"{linje}\"\n    status: endre\n    kommentar: Bekreft eierandelen.\n"));
    let a = regnskapsforer::aapne(&rot, 2025).unwrap();
    let ut = regnskapsforer::utfyllende(&a[0], 2025).join("\n");
    assert!(ut.contains("ingen svar å ta tilbake") && ut.contains("selskap.yaml") && ut.contains("bankeksport") && ut.contains("ekorn foer 2025"), "{ut}");
}

/// Kari trodde pakken var en prøvefil: eksempeldataene sto i den uten et ord om det.
#[test]
fn pakke_med_eksempeldata_sier_fra_oeverst_i_readme_og_til_eieren() {
    let t = klart_aar();
    let rot = rot(&t);
    let til = t.path().join("pakke");
    let k = regnskapsforer::skriv_pakke(&rot, 2025, Maal::Mappe(&til), "2026-12-19", false).unwrap();
    assert!(k.linjer.join("\n").contains("eksempeldataene"), "{:?}", k.linjer);
    let readme = fs::read_to_string(til.join("README.md")).unwrap();
    let advarsel = readme.find("eksempeldataene").expect("README sier fra om eksempeldata");
    assert!(advarsel < readme.find("## Innhold").unwrap(), "advarselen står øverst");
    // Advarselen sier det én gang.
    let banner = readme.lines().find(|l| l.contains("eksempeldataene")).unwrap();
    assert_eq!(banner.matches("Merk").count(), 1, "{banner}");
}

/// Berit leste «ingen funn» i README, og fant så «Merk særlig» i gjennomgangen.
#[test]
fn readme_viser_til_det_gjennomgangen_ber_deg_se_saerlig_paa() {
    let t = klart_aar();
    let rot = rot(&t);
    let til = t.path().join("pakke");
    regnskapsforer::skriv_pakke(&rot, 2025, Maal::Mappe(&til), "2026-12-19", false).unwrap();
    let gjennomgang = fs::read_to_string(til.join("gjennomgang.md")).unwrap();
    assert!(gjennomgang.contains("## Merk særlig"), "{gjennomgang}");
    let readme = fs::read_to_string(til.join("README.md")).unwrap();
    assert!(!readme.contains("ingen funn"), "{readme}");
    assert!(readme.contains("Kontrollen fant ingen avvik") && readme.contains("1 ting du bør se særlig på") && readme.contains("«Merk særlig» i `gjennomgang.md`"), "{readme}");
}

/// Utkastet til uttalelse påstår ikke at saldoen stemmer med en årsoppgave ingen har sett.
#[test]
fn uttalelsen_lar_styret_krysse_av_for_aarsoppgaven() {
    let t = klart_aar();
    let rot = rot(&t);
    let til = t.path().join("pakke");
    regnskapsforer::skriv_pakke(&rot, 2025, Maal::Mappe(&til), "2026-12-19", false).unwrap();
    let u = fs::read_to_string(til.join("uttalelse-fra-styret.md")).unwrap();
    assert!(!u.contains("som i bankens årsoppgave"), "{u}");
    assert!(u.contains("☐ ja") && u.contains("☐ nei"), "{u}");
}

/// «Gjennomgått» med åpne merknader er ikke en godkjenning, og skal ikke se ut som en.
#[test]
fn gjennomgaatt_med_aapne_merknader_sier_at_de_er_aapne() {
    let t = klart_aar();
    let rot = rot(&t);
    let versjon = regnskapsforer::versjon(&rot, 2025).unwrap();
    merknader(&rot, &format!("gjennomgatt:\n  dato: 2026-12-19\n  navn: Kari\n  versjon: {versjon}\nmerknader:\n  - gjelder: generelt\n    status: spørsmål\n    kommentar: Andre kontoer?\n"));
    let s = regnskapsforer::statuslinjer(&rot, 2025).join("\n");
    assert!(s.contains("1 merknad er fortsatt åpen") && s.contains("ikke godkjent ennå"), "{s}");
}

/// Per (runde 11): et svar som stopper året, het «linje-f3c20ac3» i merknaden. Nå heter det
/// banklinja, og kommandoen står i parentes, så vinduet kan vise en knapp i stedet.
#[test]
fn en_merknad_paa_svaret_som_stopper_aaret_viser_banklinja_ikke_id_en() {
    let t = klart_aar();
    let rot = rot(&t);
    let (id, klartekst) = foerste_linjesvar(&rot);
    let svarfil = fs::read_to_string(rot.join("2025/svar.yaml")).unwrap();
    let mut linjer: Vec<String> = svarfil.lines().map(str::to_string).collect();
    let i = linjer.iter().position(|l| l.contains(&format!("\"{id}\""))).unwrap();
    let v = (i..linjer.len()).find(|&j| linjer[j].trim_start().starts_with("valg:")).unwrap();
    linjer[v] = "    valg: \"kapitalforhoyelse\"".into();
    fs::write(rot.join("2025/svar.yaml"), linjer.join("\n") + "\n").unwrap();
    merknader(&rot, &format!("merknader:\n  - gjelder: \"{klartekst}\"\n    status: endre\n    kommentar: Dette er et lån\n"));
    let a = regnskapsforer::aapne(&rot, 2025).unwrap();
    let Gjelder::Svar { tittel, .. } = &a[0].gjelder else { panic!("{:?}", a[0]) };
    assert!(!tittel.starts_with("linje-") && tittel.contains("2025"), "{tittel}");
    let ut = regnskapsforer::utfyllende(&a[0], 2025).join("\n");
    assert!(ut.contains(&format!("(ekorn foer 2025 --angre {id})")), "{ut}");
}

/// Per (runde 11): pakken var sendt, men kortet sa ingenting om at svaret ventes.
#[test]
fn en_sendt_pakke_uten_svar_sies_paa_kortet() {
    let t = klart_aar();
    let rot = rot(&t);
    assert!(!regnskapsforer::statuslinjer(&rot, 2025).join("\n").contains("ikke lagt inn"));
    let til = t.path().join("ut");
    regnskapsforer::skriv_pakke(&rot, 2025, Maal::Mappe(&til), "2026-12-19", false).unwrap();
    let s = regnskapsforer::statuslinjer(&rot, 2025).join("\n");
    assert!(s.contains("Pakken til regnskapsføreren") && s.contains("ikke lagt inn ennå"), "{s}");
    // Når svaret er lagt inn, står det ikke lenger.
    std::thread::sleep(std::time::Duration::from_millis(20));
    let svar = til.join("regnskapsforer-2025/regnskapsforer.yaml");
    let svar = if svar.exists() { svar } else { til.join("regnskapsforer.yaml") };
    regnskapsforer::legg_inn(&rot, 2025, &svar).unwrap();
    assert!(!regnskapsforer::statuslinjer(&rot, 2025).join("\n").contains("ikke lagt inn"));
}

/// Per (runde 11): regnskapsføreren måtte vite at gjennomgatt-blokken skulle ha # fjernet,
/// og hente versjonen fra README. Nå står versjonen der, og fila sier hva som gjøres.
#[test]
fn svarfila_har_versjonen_fylt_inn_og_sier_at_blokken_skal_tas_i_bruk() {
    let t = klart_aar();
    let rot = rot(&t);
    let til = t.path().join("ut");
    regnskapsforer::skriv_pakke(&rot, 2025, Maal::Mappe(&til), "2026-12-19", false).unwrap();
    let readme = fs::read_to_string(til.join("README.md")).unwrap();
    let svar = fs::read_to_string(til.join("regnskapsforer.yaml")).unwrap();
    let versjon = svar.lines().find_map(|l| l.strip_prefix("#   versjon: \"")).map(|v| v.trim_end_matches('"').to_string()).expect(&svar);
    assert_eq!(versjon.len(), 64, "{svar}");
    assert!(readme.contains(&versjon));
    assert!(svar.contains("ta bort #"), "{svar}");
    // Tatt i bruk slik fila sier, er året gjennomgått uten flere endringer.
    let ferdig = svar.replace("# gjennomgatt:", "gjennomgatt:").replace("#   dato: \"ÅÅÅÅ-MM-DD\"", "  dato: \"2026-12-20\"").replace("#   navn: \"\"", "  navn: \"Revisor Test\"").replace("#   versjon:", "  versjon:");
    let fil = t.path().join("svar.yaml");
    fs::write(&fil, ferdig).unwrap();
    regnskapsforer::legg_inn(&rot, 2025, &fil).unwrap();
    let s = regnskapsforer::statuslinjer(&rot, 2025).join("\n");
    assert!(s.contains("grunnlaget er uendret siden"), "{s}");
}

/// Per (runde 11): regnskapsføreren foreslo «kapitalforhøyelse», og merknaden sa ikke at
/// det svaret stopper året. Nå sier den det før eieren velger.
#[test]
fn et_forslag_som_stopper_aaret_sies_i_merknaden() {
    let t = klart_aar();
    let rot = rot(&t);
    let (_, klartekst) = foerste_linjesvar(&rot);
    merknader(&rot, &format!("merknader:\n  - gjelder: \"{klartekst}\"\n    status: endre\n    forslag: \"Kapitalforhøyelse eller annet innskudd av egenkapital\"\n"));
    let a = regnskapsforer::aapne(&rot, 2025).unwrap();
    let ut = regnskapsforer::utfyllende(&a[0], 2025).join("\n");
    assert!(ut.contains("Forslaget stopper året"), "{ut}");
    // Et vanlig forslag får ikke advarselen.
    merknader(&rot, &format!("merknader:\n  - gjelder: \"{klartekst}\"\n    status: endre\n    forslag: \"Penger fra eier til selskapet (lån)\"\n"));
    let a = regnskapsforer::aapne(&rot, 2025).unwrap();
    assert!(!regnskapsforer::utfyllende(&a[0], 2025).join("\n").contains("stopper"));
}

/// En PDF med én linje tekst, slik et tekstbehandlingsprogram lagrer den.
fn pdf_med(tekst: &str) -> Vec<u8> {
    let strom = format!("BT /F1 12 Tf 72 720 Td ({tekst}) Tj ET");
    let deler = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".into(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>".into(),
        format!("<< /Length {} >>\nstream\n{strom}\nendstream", strom.len()),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".into(),
    ];
    let (mut ut, mut steder) = (b"%PDF-1.4\n".to_vec(), Vec::new());
    for (i, d) in deler.iter().enumerate() {
        steder.push(ut.len());
        ut.extend(format!("{} 0 obj\n{d}\nendobj\n", i + 1).bytes());
    }
    let start = ut.len();
    ut.extend(b"xref\n0 6\n0000000000 65535 f \n");
    for s in steder {
        ut.extend(format!("{s:010} 00000 n \n").bytes());
    }
    ut.extend(format!("trailer\n<< /Size 6 /Root 1 0 R >>\nstartxref\n{start}\n%%EOF\n").bytes());
    ut
}

/// En .docx: en zip med ett komprimert dokument.
fn docx_med(xml: &str) -> Vec<u8> {
    use std::io::Write;
    let mut d = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
    d.write_all(xml.as_bytes()).unwrap();
    let data = d.finish().unwrap();
    let navn = b"word/document.xml";
    let mut crc = flate2::Crc::new();
    crc.update(xml.as_bytes());
    let felles = |ut: &mut Vec<u8>| {
        ut.extend([20, 0, 0, 0, 8, 0, 0, 0, 0, 0]);
        ut.extend(crc.sum().to_le_bytes());
        ut.extend((data.len() as u32).to_le_bytes());
        ut.extend((xml.len() as u32).to_le_bytes());
        ut.extend((navn.len() as u16).to_le_bytes());
        ut.extend([0, 0]);
    };
    let mut ut = b"PK\x03\x04".to_vec();
    felles(&mut ut);
    ut.extend(navn);
    ut.extend(&data);
    let start = ut.len() as u32;
    ut.extend(b"PK\x01\x02\x14\x00");
    felles(&mut ut);
    ut.extend([0; 10]);
    ut.extend([0; 4]);
    ut.extend(navn);
    let lengde = ut.len() as u32 - start;
    ut.extend(b"PK\x05\x06\0\0\0\0\x01\0\x01\0");
    ut.extend(lengde.to_le_bytes());
    ut.extend(start.to_le_bytes());
    ut.extend([0, 0]);
    ut
}

fn legg_ved(t: &tempfile::TempDir, navn: &str, innhold: &[u8]) {
    let fil = t.path().join(navn);
    fs::write(&fil, innhold).unwrap();
    let nr = kjerne::bilag(&rot(t), 2025).unwrap()[0].nr.to_string();
    kjerne::legg_ved_bilag(&rot(t), 2025, &nr, &fil).unwrap();
}

#[test]
fn bilag_med_foedselsnummer_holdes_utenfor_ogsaa_naar_nummeret_er_pakket_inn() {
    let t = klart_aar();
    let delt = format!("{} {}", &FNR[..6], &FNR[6..]);
    legg_ved(&t, "avtale.pdf", &pdf_med(&format!("Laaneavtale med eier {delt}")));
    legg_ved(&t, "avtale.docx", &docx_med(&format!("<w:p><w:t>{}</w:t><w:t>{}</w:t></w:p>", &FNR[..6], &FNR[6..])));
    legg_ved(&t, "notat.txt", format!("Eier: {delt}").as_bytes());
    legg_ved(&t, "faktura.pdf", &pdf_med("Faktura 1234, konto 1234.56.78903, sum 500,00"));
    let k = regnskapsforer::skriv_pakke(&rot(&t), 2025, Maal::Mappe(&t.path().join("pakke")), "2026-12-19", false).unwrap();
    let filer = les_mappe(&t.path().join("pakke"));
    let har = |ende: &str| filer.iter().any(|(n, _)| n.starts_with("bilag/") && n.ends_with(ende));
    assert!(!har(" avtale.pdf") && !har(" avtale.docx") && !har(" notat.txt"), "{:?}", filer.iter().map(|(n, _)| n).collect::<Vec<_>>());
    assert!(har("faktura.pdf"));
    // Regnskapsføreren ser hvilke bilag som finnes, men ikke er med.
    let les = |navn: &str| String::from_utf8_lossy(&filer.iter().find(|(n, _)| n == navn).unwrap().1).into_owned();
    assert!(les("README.md").contains("avtale.docx"));
    assert_eq!(les("bilagsoversikt.md").matches("ikke med i pakken").count(), 3, "{}", les("bilagsoversikt.md"));
    // Det Ekorn ikke kan lese, må eieren se på selv. Lånavtalen i oppsettet er ikke en ekte PDF.
    let tekst = k.linjer.join("\n");
    assert!(tekst.contains("laaneavtale.pdf") && tekst.contains("kan ikke lese"), "{tekst}");
    assert!(!tekst.contains("faktura.pdf"), "{tekst}");

    regnskapsforer::skriv_pakke(&rot(&t), 2025, Maal::Mappe(&t.path().join("med")), "2026-12-19", true).unwrap();
    assert!(les_mappe(&t.path().join("med")).iter().any(|(n, _)| n.starts_with("med-fodselsnummer/bilag/") && n.ends_with("avtale.docx")));
}

#[test]
fn et_foedselsnummer_som_ikke_staar_i_selskap_yaml_holdes_ogsaa_utenfor() {
    let t = klart_aar();
    // Et oppdiktet nummer med gyldige kontrollsifre, til en som ikke er aksjonær.
    let annet = (0..1000).map(|i| format!("150180{i:03}")).flat_map(|a| (0..100).map(move |k| format!("{a}{k:02}"))).find(|n| ekorn_core::innsending::aksjonaerregister::fnr_modulus11_ok(n)).unwrap();
    legg_ved(&t, "gjeldsbrev.txt", format!("Långiver: {annet}").as_bytes());
    let pakke = regnskapsforer::bygg_pakke(&rot(&t), 2025, "2026-12-19", false).unwrap();
    assert!(!pakke.filer.iter().any(|(n, _)| n.ends_with("gjeldsbrev.txt")));
}
