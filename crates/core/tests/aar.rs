//! Et regnskapsår fra start til sikret kopi, prøvd mot ekte filer i en midlertidig mappe.

use std::fs;
use std::path::{Path, PathBuf};

use ekorn_core::lager::Oppsett;
use ekorn_core::{kjerne, laas, mottakere, sikre};

const REGNSKAP: &str = include_str!("../../../tests/fixtures/regnskap/regnskap.2025.md");

fn selskap() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

fn skriv(rot: &Path, sti: &str, innhold: &str) -> PathBuf {
    let f = rot.join(sti);
    fs::create_dir_all(f.parent().unwrap()).unwrap();
    fs::write(&f, innhold).unwrap();
    f
}

fn foert_aar(rot: &Path, aar: i32) {
    skriv(rot, &format!("{aar}/bankeksport.csv"), "dato,beskrivelse,belop\n");
    skriv(rot, &format!("{aar}/regnskap.md"), REGNSKAP);
}

#[test]
fn neste_steg_foelger_filene() {
    let t = selskap();
    let rot = t.path();
    fs::create_dir(rot.join("2025")).unwrap();
    let neste = |r: &Path| kjerne::status(r, 2025).neste.unwrap();
    assert!(neste(rot).contains("bankfila"));
    skriv(rot, "2025/bankeksport.csv", "");
    assert!(neste(rot).starts_with("Før regnskapet"));
    for f in ["regnskap.md", "spesifikasjoner.md", "protokoll.md", "config.yaml"] {
        skriv(rot, &format!("2025/{f}"), REGNSKAP);
    }
    assert!(neste(rot).starts_with("Lag filene til myndighetene"));
    laas::laas(rot, 2025, "2026-06-01").unwrap();
    let s = kjerne::status(rot, 2025);
    assert!(s.laast && !s.sikret);
    assert!(s.neste.unwrap().starts_with("Sikre"));
}

#[test]
fn et_aar_uten_regnskap_kan_ikke_laases() {
    let t = selskap();
    fs::create_dir(t.path().join("2025")).unwrap();
    assert!(laas::laas(t.path(), 2025, "2026-06-01").unwrap_err().contains("ikke ført ferdig"));
    assert!(!laas::er_laast(t.path(), 2025));
}

#[test]
fn en_laas_skrives_aldri_paa_nytt() {
    let t = selskap();
    foert_aar(t.path(), 2025);
    laas::laas(t.path(), 2025, "2026-06-01").unwrap();
    let foer = fs::read(t.path().join("2025/laast.json")).unwrap();
    assert!(laas::laas(t.path(), 2025, "2026-06-02").unwrap_err().contains("allerede låst"));
    assert_eq!(foer, fs::read(t.path().join("2025/laast.json")).unwrap());
}

#[test]
fn endring_sletting_og_tillegg_oppdages() {
    let t = selskap();
    let rot = t.path();
    foert_aar(rot, 2025);
    skriv(rot, "2025/bilag/faktura.pdf", "pdf");
    laas::laas(rot, 2025, "2026-06-01").unwrap();
    assert!(laas::kontroller(rot, true).0.is_empty());

    let regnskap = rot.join("2025/regnskap.md");
    fs::write(&regnskap, REGNSKAP.replacen('1', "2", 1)).unwrap();
    let funn = laas::kontroller(rot, true).0;
    assert!(funn.iter().any(|f| f.contains("2025/regnskap.md er endret etter låsing 2026-06-01")), "{funn:?}");
    fs::write(&regnskap, REGNSKAP).unwrap();
    assert!(laas::kontroller(rot, true).0.is_empty(), "tilbakeført fil skal gi ren kontroll");

    skriv(rot, "2025/ekstra.md", "ny");
    assert!(laas::kontroller(rot, true).0.iter().any(|f| f.contains("2025/ekstra.md er lagt til")));
    fs::remove_file(rot.join("2025/ekstra.md")).unwrap();

    fs::remove_file(rot.join("2025/bilag/faktura.pdf")).unwrap();
    assert!(laas::kontroller(rot, true).0.iter().any(|f| f.contains("2025/bilag/faktura.pdf er slettet")));
    // Mappa ligger ikke i git, så den er den eneste kopien: da er fila slettet, også uten streng kontroll.
    let (funn, _) = laas::kontroller(rot, false);
    assert!(funn.iter().any(|f| f.contains("faktura.pdf")), "{funn:?}");
    // I git er en fil utenfor git som mangler bare en merknad: den kan ligge på en annen maskin.
    if std::process::Command::new("git").arg("-C").arg(rot).args(["init", "-q"]).status().is_ok_and(|s| s.success()) {
        let (funn, merknader) = laas::kontroller(rot, false);
        assert!(funn.is_empty(), "{funn:?}");
        assert!(merknader.iter().any(|m| m.contains("faktura.pdf")));
    }
}

#[test]
fn aar_laases_i_rekkefoelge_og_kjedes() {
    let t = selskap();
    let rot = t.path();
    foert_aar(rot, 2025);
    foert_aar(rot, 2026);
    assert!(laas::laas(rot, 2026, "2027-06-01").unwrap_err().contains("2025 er ikke låst"));
    laas::laas(rot, 2025, "2026-06-01").unwrap();
    // Fjorårets fil brukt som 2026 har ikke 2025s utgående som inngående balanse.
    let funn = laas::kontroller(rot, false).0;
    assert!(funn.iter().any(|f| f.starts_with("2026: inngående")), "{funn:?}");
    assert!(laas::laas(rot, 2026, "2027-06-01").unwrap_err().contains("Et tidligere låst år er endret"));
}

/// Et år ført i Ekorn med fjorårets utgående balanse som inngående: fjorårskolonnen i
/// balansen er utgående i `fjor`.
fn med_fjorkolonne(fjor: &str) -> String {
    let mut i_balansen = false;
    fjor.lines()
        .map(|l| {
            if l.starts_with("## ") {
                i_balansen = l.starts_with("## Balanse");
            }
            let celler: Vec<&str> = l.split('|').collect();
            if i_balansen && celler.len() == 5 && !l.starts_with("|---") && !l.starts_with("| Post") {
                format!("|{}|{}|{}|", celler[1], celler[2], celler[2])
            } else {
                l.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn laasen_fra_foer_linjen_for_tilknyttet_selskap_godtar_at_aksjene_er_flyttet() {
    let t = selskap();
    let rot = t.path();
    foert_aar(rot, 2025);
    laas::laas(rot, 2025, "2026-06-01").unwrap();
    // En lås skrevet før linjen for tilknyttet selskap fantes, har ikke den nøkkelen.
    let sti = rot.join("2025/laast.json");
    let mut l: serde_json::Value = serde_json::from_str(&fs::read_to_string(&sti).unwrap()).unwrap();
    l["utgaaende_balanse"].as_object_mut().unwrap().remove("investeringer_i_tilknyttet_selskap");
    fs::write(&sti, serde_json::to_string_pretty(&l).unwrap()).unwrap();
    let neste = med_fjorkolonne(REGNSKAP);
    skriv(rot, "2026/bankeksport.csv", "dato,beskrivelse,belop\n");
    skriv(rot, "2026/regnskap.md", &neste);
    assert!(laas::kontroller(rot, false).0.is_empty(), "{:?}", laas::kontroller(rot, false).0);
    // 2026 har aksjene på linjen for tilknyttet selskap, også i sammenligningstallene.
    let flyttet = neste.replace("| Andre aksjer | 50 000 | 50 000 |", "| Investeringer i tilknyttet selskap | 50 000 | 50 000 |\n| Andre aksjer | 0 | 0 |");
    assert_ne!(flyttet, neste);
    skriv(rot, "2026/regnskap.md", &flyttet);
    assert!(laas::kontroller(rot, false).0.is_empty(), "{:?}", laas::kontroller(rot, false).0);
    // Men summen må fortsatt stemme.
    skriv(rot, "2026/regnskap.md", &flyttet.replace("| Investeringer i tilknyttet selskap | 50 000 | 50 000 |", "| Investeringer i tilknyttet selskap | 40 000 | 40 000 |"));
    assert!(laas::kontroller(rot, false).0.iter().any(|f| f.starts_with("2026: inngående «andre aksjer»")), "{:?}", laas::kontroller(rot, false).0);
}

#[test]
fn laasen_inneholder_utgaaende_balanse_i_oere() {
    let t = selskap();
    foert_aar(t.path(), 2025);
    laas::laas(t.path(), 2025, "2026-06-01").unwrap();
    let l: serde_json::Value = serde_json::from_str(&fs::read_to_string(t.path().join("2025/laast.json")).unwrap()).unwrap();
    let b = l["utgaaende_balanse"].as_object().unwrap();
    assert_eq!(b.len(), 23);
    assert_eq!(b["utsatt_skattefordel"], 0);
    assert_eq!(b["andre_langsiktige_laan"], 0);
    assert_eq!((&b["gjeld_til_kredittinstitusjoner"], &b["paaloepte_renter"]), (&serde_json::json!(0), &serde_json::json!(0)));
    assert_eq!((&b["markedsbaserte_aksjer"], &b["innskudd_hos_megler"]), (&serde_json::json!(0), &serde_json::json!(0)));
    assert_eq!(b["investeringer_i_tilknyttet_selskap"], 0);
    assert!(b.values().all(|v| v.is_i64()));
    assert!(l["forrige"].is_null());
    assert_eq!(l["filer"]["regnskap.md"]["sha256"].as_str().unwrap().len(), 64);
}

/// Hele sikringen med `ekorn sikre`, med konfigurasjonsmappa og nøkkelen i testens egen mappe.
#[test]
fn sikring_fra_noekkel_til_kontrollert_kopi() {
    let t = selskap();
    let rot = t.path().join("selskap");
    let maal = t.path().join("kopier");
    let nokkel = t.path().join("hemmelig/nokkel.txt");
    let oppsett = Oppsett { mappe: t.path().join("hemmelig"), nokkel: nokkel.clone() };
    foert_aar(&rot, 2025);
    skriv(&rot, "2025/bilag/faktura.pdf", "pdf");

    assert!(sikre::sikre(&rot, &oppsett, 2025, &maal, "2026-06-02").unwrap_err().contains("ikke sendt inn og låst"));
    laas::laas(&rot, 2025, "2026-06-01").unwrap();
    assert!(sikre::sikre(&rot, &oppsett, 2025, &maal, "2026-06-02").unwrap_err().contains("Lag en nøkkel først"));

    let (sti, offentlig) = sikre::ny_nokkel(&rot, &oppsett, "2026-06-02").unwrap();
    assert_eq!(sti, nokkel);
    assert!(offentlig.starts_with("age1"));
    let privat = fs::read_to_string(&nokkel).unwrap();
    let hemmelig = privat.lines().find(|l| l.starts_with("AGE-SECRET-KEY-")).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(fs::metadata(&nokkel).unwrap().permissions().mode() & 0o777, 0o600);
    }
    assert!(sikre::ny_nokkel(&rot, &oppsett, "2026-06-03").unwrap_err().contains("skriver aldri over en nøkkel"));
    assert_eq!(privat, fs::read_to_string(&nokkel).unwrap());
    // Nøkkelen eieren lager, er godkjent av eieren.
    assert!(matches!(mottakere::status(&rot, &oppsett), mottakere::Status::Godkjent(_)));

    let svar = sikre::sikre(&rot, &oppsett, 2025, &maal, "2026-06-02").unwrap();
    assert!(svar.contains("Lest tilbake og kontrollert"), "{svar}");
    let kopi = maal.join("2025.tar.gz.age");
    assert!(sikre::er_sikret(&rot, 2025));
    assert!(kjerne::status(&rot, 2025).neste.is_none());

    // Den private nøkkelen skal ikke stå noe sted i regnskapsmappa eller i kopien.
    let mottakere = fs::read_to_string(rot.join("mottakere.txt")).unwrap();
    let kvittering = fs::read_to_string(rot.join("sikring/2025.json")).unwrap();
    assert!(mottakere.contains(&offentlig));
    assert!(!mottakere.contains(hemmelig) && !kvittering.contains(hemmelig));
    let bytes = fs::read(&kopi).unwrap();
    assert!(!String::from_utf8_lossy(&bytes).contains("Resultatregnskap"), "kopien skal være kryptert");

    assert!(sikre::sikre(&rot, &oppsett, 2025, &maal, "2026-06-03").unwrap_err().contains("skriver ikke over en sikret kopi"));
    assert_eq!(sikre::kontroller(&rot, &oppsett, &kopi).unwrap(), Vec::<String>::new());
    // En kopi til, i en annen mappe: begge står i den signerte kvitteringen.
    sikre::sikre(&rot, &oppsett, 2025, &t.path().join("kopier2"), "2026-06-03").unwrap();
    assert_eq!(sikre::kontroller(&rot, &oppsett, &kopi).unwrap(), Vec::<String>::new());
    assert_eq!(sikre::kontroller(&rot, &oppsett, &t.path().join("kopier2/2025.tar.gz.age")).unwrap(), Vec::<String>::new());

    // Én bit endret i kopien: den skal ikke kunne leses.
    let mut skadet = bytes.clone();
    let midt = skadet.len() / 2;
    skadet[midt] ^= 1;
    let skadet_fil = maal.join("skadet.age");
    fs::write(&skadet_fil, skadet).unwrap();
    assert!(sikre::kontroller(&rot, &oppsett, &skadet_fil).is_err());

    // Feil nøkkel: kopien skal ikke kunne leses.
    let annen = Oppsett { mappe: oppsett.mappe.clone(), nokkel: t.path().join("annen.txt") };
    fs::create_dir_all(t.path().join("annet-selskap")).unwrap();
    sikre::ny_nokkel(&t.path().join("annet-selskap"), &annen, "2026-06-02").unwrap();
    assert!(sikre::kontroller(&rot, &annen, &kopi).is_err());
}

/// age viser ikke hvem som laget en kopi. En kopi noen andre har laget med eierens offentlige
/// nøkkel, står ikke i noen liste eieren har signert, og låses ikke opp.
#[test]
fn les_kopi_laaser_ikke_opp_en_kopi_eieren_ikke_har_signert() {
    let t = selskap();
    let rot = t.path().join("selskap");
    let oppsett = Oppsett { mappe: t.path().join("konfig"), nokkel: t.path().join("konfig/nokkel.txt") };
    foert_aar(&rot, 2025);
    laas::laas(&rot, 2025, "2026-06-01").unwrap();
    let (_, offentlig) = sikre::ny_nokkel(&rot, &oppsett, "2026-06-02").unwrap();
    sikre::sikre(&rot, &oppsett, 2025, &t.path().join("ekte"), "2026-06-02").unwrap();

    // En falsk kopi: et annet regnskap, kryptert til eierens offentlige nøkkel.
    let falsk_rot = t.path().join("falsk");
    foert_aar(&falsk_rot, 2025);
    skriv(&falsk_rot, "2025/protokoll.md", "Utbytte: 10 000 000 kr");
    laas::laas(&falsk_rot, 2025, "2026-06-01").unwrap();
    fs::write(falsk_rot.join("mottakere.txt"), format!("{offentlig}\n")).unwrap();
    let angriper = Oppsett { mappe: t.path().join("angriper"), nokkel: t.path().join("angriper/nokkel.txt") };
    mottakere::godkjenn(&falsk_rot, &angriper, &mottakere::avtrykk(&falsk_rot)).unwrap();
    sikre::sikre(&falsk_rot, &angriper, 2025, &t.path().join("falsk-kopi"), "2026-06-02").unwrap();
    let falsk = t.path().join("falsk-kopi/2025.tar.gz.age");

    let feil = sikre::kontroller(&rot, &oppsett, &falsk).unwrap_err();
    assert!(feil.contains("står ikke i noen liste signert med din nøkkel") && feil.contains("ikke låst opp"), "{feil}");
    // Uten signeringsnøkkelen kan ingenting sjekkes, og ingenting låses opp.
    let uten = Oppsett { mappe: t.path().join("tom"), nokkel: oppsett.nokkel.clone() };
    assert!(sikre::kontroller(&rot, &uten, &t.path().join("ekte/2025.tar.gz.age")).unwrap_err().contains("Signeringsnøkkelen din finnes ikke"));
    // Den ekte kopien godtas.
    assert_eq!(sikre::kontroller(&rot, &oppsett, &t.path().join("ekte/2025.tar.gz.age")).unwrap(), Vec::<String>::new());
}

#[test]
fn kalenderfila_har_ti_aar_med_frister_varsler_og_brettede_linjer() {
    let ics = kjerne::frister_ics(2027, "Blåbær & Sønn Holding AS, avd. 1", "", "20261218T120000Z");
    assert!(ics.starts_with("BEGIN:VCALENDAR\r\nVERSION:2.0\r\n") && ics.ends_with("END:VCALENDAR\r\n"));
    assert_eq!(ics.matches("BEGIN:VEVENT").count(), 5 * kjerne::AAR_I_KALENDEREN);
    assert_eq!(ics.matches("BEGIN:VALARM").count(), 15 * kjerne::AAR_I_KALENDEREN);
    // Hver dato står for seg: en frist som faller på en helg, flyttes ikke likt hvert år.
    assert!(!ics.contains("RRULE"));
    assert!(ics.contains("DTSTART;VALUE=DATE:20270731\r\nDTEND;VALUE=DATE:20270801"));
    assert!(ics.contains("DTSTART;VALUE=DATE:20270201\r\n"), "31.01.2027 er en søndag");
    assert!(!ics.contains("DTSTART;VALUE=DATE:20270131"));
    assert!(ics.contains("DTSTART;VALUE=DATE:20280131\r\n"), "31.01.2028 er en mandag");
    let flatt = ics.replace("\r\n ", "");
    assert!(flatt.contains("flyttet fra søndag 31.01.2027"), "{flatt}");
    assert!(flatt.contains("Aksjonærregisteroppgaven (RF-1086) for 2026"), "{flatt}");
    assert!(ics.contains("Holding AS\\, avd. 1"), "komma skal være beskyttet");
    assert!(ics.split("\r\n").all(|l| l.len() <= 75), "linjer over 75 oktetter skal brettes");
    assert!(!ics.contains("python") && !ics.contains("/bokforing"));
}

#[test]
fn kalenderfila_kan_importeres_paa_nytt_uten_dobbelt_opp() {
    let uid = |ics: &str| ics.split("\r\n").filter(|l| l.starts_with("UID:")).map(str::to_string).collect::<Vec<_>>();
    let a = uid(&kjerne::frister_ics(2027, "Blåbær Holding AS", "999000111", "20261218T120000Z"));
    let b = uid(&kjerne::frister_ics(2027, "Blåbær Holding AS", "999000111", "20270301T080000Z"));
    assert_eq!(a, b, "samme frist, samme id: kalenderen oppdaterer i stedet for å legge til");
    let mut unike = a.clone();
    unike.sort();
    unike.dedup();
    assert_eq!(unike.len(), a.len());
    // Et neste års fil overlapper, og de samme fristene har de samme id-ene.
    let neste = uid(&kjerne::frister_ics(2028, "Blåbær Holding AS", "999000111", "20261218T120000Z"));
    assert!(neste.iter().filter(|u| a.contains(u)).count() >= 5 * (kjerne::AAR_I_KALENDEREN - 1));
    // To selskaper i samme kalender kolliderer ikke, heller ikke med samme navn.
    let annet = uid(&kjerne::frister_ics(2027, "Tyttebær Holding AS", "999000222", "20261218T120000Z"));
    assert!(annet.iter().all(|u| !a.contains(u)));
    let samme_navn = uid(&kjerne::frister_ics(2027, "Blåbær Holding AS", "999000222", "20261218T120000Z"));
    assert!(samme_navn.iter().all(|u| !a.contains(u)), "id-en følger org.nr., ikke navnet");
    // Bytter selskapet navn, er det de samme fristene: id-ene står.
    let nytt_navn = uid(&kjerne::frister_ics(2027, "Blåbær Invest AS", "999000111", "20261218T120000Z"));
    assert_eq!(nytt_navn, a);
    // Uten org.nr. brukes navnet.
    let uten = uid(&kjerne::frister_ics(2027, "Blåbær Holding AS", "", "20261218T120000Z"));
    assert!(uten[0].contains("blabaer-holding-as"), "{uten:?}");
}

#[test]
fn kalenderfila_begynner_ved_neste_frist_som_kommer() {
    let t = tempfile::tempdir().unwrap();
    let fil = t.path().join("frister.ics");
    let d = |s: &str| chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap();
    let linjer = kjerne::skriv_kalender(t.path(), &fil, d("2026-12-19")).unwrap();
    assert!(linjer[0].contains("fra 2027 til 2036"), "{linjer:?}");
    let ics = std::fs::read_to_string(&fil).unwrap();
    assert!(!ics.contains("DTSTART;VALUE=DATE:2026"), "alle fristene i 2026 er passert");
    assert!(ics.contains("X-WR-CALNAME:Ekorn: frister\r\n"), "uten selskap: ingen mellomrom til slutt");
    assert!(!linjer[0].contains("Erstattet"), "{linjer:?}");
    // Andre gang sier den at den forrige fila er erstattet.
    let igjen = kjerne::skriv_kalender(t.path(), &fil, d("2026-03-01")).unwrap();
    assert!(igjen.iter().any(|l| l.contains("Erstattet den forrige")), "{igjen:?}");
    assert!(std::fs::read_to_string(&fil).unwrap().contains("DTSTART;VALUE=DATE:20260601"), "31.05.2026 er en søndag");
    // Med et selskap sier første linje hvilket.
    std::fs::write(t.path().join("selskap.yaml"), "selskap:\n  navn: \"Blåbær Holding AS\"\n  org_nummer: \"999000111\"\n").unwrap();
    let med = kjerne::skriv_kalender(t.path(), &t.path().join("b.ics"), d("2026-12-19")).unwrap();
    assert!(med[0].contains("Blåbær Holding AS"), "{med:?}");
    assert!(std::fs::read_to_string(t.path().join("b.ics")).unwrap().contains("UID:ekorn-999000111-"));
    // En annen fil med samme navn skrives ikke over.
    let annen = t.path().join("notat.ics");
    std::fs::write(&annen, "ikke en kalender").unwrap();
    assert!(kjerne::skriv_kalender(t.path(), &annen, d("2026-03-01")).is_err());
    assert_eq!(std::fs::read_to_string(&annen).unwrap(), "ikke en kalender");
}

#[test]
fn uten_aar_er_det_fjoraaret_som_foeres_foerst_men_ikke_foer_stiftelsen() {
    let t = tempfile::tempdir().unwrap();
    let d = |s: &str| chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap();
    std::fs::write(t.path().join("selskap.yaml"), include_str!("../../../selskap.example.yaml")).unwrap();
    assert_eq!(kjerne::forste_aar_aa_foere(t.path(), d("2026-12-19")), 2025);
    let stiftet = include_str!("../../../selskap.example.yaml").replacen("stiftelsesaar: 2022", "stiftelsesaar: 2026", 1);
    assert!(stiftet.contains("stiftelsesaar: 2026"), "eksempelet skal ha et stiftelsesår");
    std::fs::write(t.path().join("selskap.yaml"), stiftet).unwrap();
    assert_eq!(kjerne::forste_aar_aa_foere(t.path(), d("2026-12-19")), 2026, "et selskap stiftet i år har ikke noe fjorår");
}
