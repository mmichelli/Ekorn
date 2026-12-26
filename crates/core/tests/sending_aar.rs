//! Innsending av et ført år, mot opptak av svar. Ingen test går ut på nettet.

use std::fs;
use std::path::Path;

use ekorn_core::kjerne::{self, Sendes, Svarutfall};
use ekorn_core::sending::{maskinporten, Foresporsel, Miljo, Svar, Transport};

mod felles;

const SELSKAP: &str = include_str!("../../../selskap.example.yaml");
const BANK: &str = include_str!("../../../bankeksport.example.csv");
const FNR: &str = "24847799354";

struct Opptak(Vec<(u16, &'static str)>, Vec<Foresporsel>);

impl Transport for Opptak {
    fn send(&mut self, f: &Foresporsel) -> Result<Svar, String> {
        self.1.push(f.clone());
        if self.0.is_empty() {
            panic!("uventet kall: {} {}", f.metode, f.url);
        }
        let (status, kropp) = self.0.remove(0);
        Ok(Svar { status, kropp: kropp.as_bytes().to_vec() })
    }
}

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

fn klart_aar() -> tempfile::TempDir {
    let t = tempfile::tempdir().unwrap();
    let rot = t.path();
    fs::create_dir(rot.join("2025")).unwrap();
    fs::write(rot.join("selskap.yaml"), SELSKAP).unwrap();
    fs::write(rot.join("2025/bankeksport.csv"), BANK).unwrap();
    svar(rot, "ingen", &[]);
    svar(rot, "tall", &[("andre_driftskostnader", "100")]);
    svar(rot, "stemmer", &[]);
    svar(rot, "laan_inn", &[]);
    svar(rot, "vedtatt", &[("vedtaksdato", "2025-06-01"), ("slag", "ordinaert"), ("fjor_godkjent", "2025-06-01")]);
    svar(rot, "nei", &[]);
    svar(rot, "ja", &[]);
    svar(rot, "langsiktig", &[]);
    svar(rot, "oppgi", &[("belop", "67413")]);
    svar(rot, "ingen", &[]);
    svar(rot, "ingen", &[]);
    assert!(kjerne::veiviser_skriv(rot, 2025, false, "2026-02-01").unwrap().avvik.is_empty());
    kjerne::skriv_protokoll(rot, 2025, "20.05.2026").unwrap();
    kjerne::skriv_config(rot, 2025, Some(5_000_000), None).unwrap();
    kjerne::skriv_innsending(rot, 2025, None, None, "2026-12-18").unwrap();
    t
}

fn klient() -> maskinporten::Klientdata {
    maskinporten::Klientdata { klient_id: "k".into(), kid: "kid".into(), privat_pem: maskinporten::ny_noekkel(2048).unwrap().privat_pem }
}

const TOKEN: (u16, &str) = (200, r#"{"access_token":"hemmelig-token-xyz"}"#);

#[test]
fn aksjonaerregisteroppgaven_sendes_til_testmiljoeet_og_kvitteres() {
    let t = klart_aar();
    let rot = t.path();
    let mut o = Opptak(vec![TOKEN, (200, r#"{"hovedskjemaid":"h1"}"#), (200, ""), (200, r#"{"forsendelseId":"f-1","dialogId":"d-1"}"#)], Vec::new());
    let k = kjerne::send(rot, 2025, Sendes::Aksjonaerregister, "send", &sett(rot, Sendes::Aksjonaerregister, Miljo::Test), &klient(), Miljo::Test, &mut o).unwrap();
    assert!(k.avvik.is_empty(), "{:?}", k.avvik);
    let tekst = k.linjer.join("\n");
    assert!(tekst.contains("f-1") && tekst.contains("TESTMILJØ") && tekst.contains("ikke levert til Skatteetaten på ordentlig"), "{tekst}");
    assert!(tekst.contains("Maskinporten: innlogging") && tekst.contains("underskjema 1 av 1"), "journalen skal vises: {tekst}");
    assert!(!tekst.contains(FNR) && !tekst.contains("hemmelig-token"), "{tekst}");
    // Det som ble sendt er filene i innsending/, uendret.
    let hoved = fs::read(rot.join("2025/innsending/aksjonaerregister_2025_123456789_hovedskjema.xml")).unwrap();
    assert_eq!(o.1[1].kropp, hoved);
    assert!(o.1[1].url.starts_with("https://api-test.sits.no/"));
    let kvittering = fs::read_to_string(rot.join("2025/innsending/kvittering_aksjonaerregister.json")).unwrap();
    assert!(kvittering.contains("f-1") && kvittering.contains("\"miljo\": \"test\"") && !kvittering.contains(FNR), "{kvittering}");
    // Kvitteringen gjør ikke filene utdaterte.
    assert!(kjerne::kontroller_aar(rot, 2025, "2026-12-18").unwrap().avvik.is_empty());
}

#[test]
fn produksjon_gaar_bare_gjennom_porten_og_ingenting_sendes() {
    let t = klart_aar();
    let mut o = Opptak(Vec::new(), Vec::new());
    // Eksempelselskapet kan ikke sendes på ordentlig, uansett hva som skrives.
    let e = kjerne::send(t.path(), 2025, Sendes::Aksjonaerregister, "123456789", &sett(t.path(), Sendes::Aksjonaerregister, Miljo::Prod), &klient(), Miljo::Prod, &mut o).expect_err("skal nektes");
    assert!(e.contains("produksjon") && e.contains("Ingenting er sendt"), "{e}");
    assert!(o.1.is_empty());
}

#[test]
fn utdaterte_filer_og_laast_aar_sendes_ikke() {
    let t = klart_aar();
    let rot = t.path();
    kjerne::skriv_protokoll(rot, 2025, "21.05.2026").unwrap();
    let mut o = Opptak(Vec::new(), Vec::new());
    let e = kjerne::send(rot, 2025, Sendes::Aksjonaerregister, "send", &sett(rot, Sendes::Aksjonaerregister, Miljo::Test), &klient(), Miljo::Test, &mut o).expect_err("utdatert");
    assert!(e.contains("ekorn innsending 2025"), "{e}");
    fs::remove_dir_all(rot.join("2025/innsending")).unwrap();
    let e = kjerne::send(rot, 2025, Sendes::Aksjonaerregister, "send", &sett(rot, Sendes::Aksjonaerregister, Miljo::Test), &klient(), Miljo::Test, &mut o).expect_err("ingen filer");
    assert!(e.contains("ekorn innsending 2025"), "{e}");
    assert!(o.1.is_empty());
}

#[test]
fn feil_fra_skatteetaten_blir_et_avvik_med_journal_og_ingen_kvittering() {
    let t = klart_aar();
    let rot = t.path();
    let mut o = Opptak(vec![TOKEN, (200, r#"{"hovedskjemaid":"h1"}"#), (400, r#"{"kode":"AKSJ-012","melding":"x"}"#)], Vec::new());
    let k = kjerne::send(rot, 2025, Sendes::Aksjonaerregister, "send", &sett(rot, Sendes::Aksjonaerregister, Miljo::Test), &klient(), Miljo::Test, &mut o).unwrap();
    assert_eq!(k.avvik.len(), 1);
    assert!(k.avvik[0].contains("AKSJ-012") && k.avvik[0].contains("ikke bekreftet"), "{:?}", k.avvik);
    assert!(k.linjer.iter().any(|l| l.contains("HTTP 400")), "{:?}", k.linjer);
    assert!(!rot.join("2025/innsending/kvittering_aksjonaerregister.json").exists());
}

/// Eksempelselskapet eier 25 % av et annet selskap. Årsregnskapet trenger da en note om
/// aksjene som vedlegg, og den lager ikke Ekorn ennå.
#[test]
fn aarsregnskap_med_andre_aksjer_sender_aksjenoten_som_vedlegg() {
    let t = klart_aar();
    let rot = t.path();
    let note = rot.join("2025/innsending/aarsregnskap_2025_123456789_aksjenote.pdf");
    assert!(note.exists(), "skriv_innsending lager aksjenoten");
    // Mangler noten, sendes ingenting.
    let flyttet = rot.join("note.pdf");
    fs::rename(&note, &flyttet).unwrap();
    let mut o = Opptak(Vec::new(), Vec::new());
    let e = kjerne::send(rot, 2025, Sendes::Aarsregnskap, "send", &sett(rot, Sendes::Aarsregnskap, Miljo::Test), &klient(), Miljo::Test, &mut o).expect_err("skal nektes");
    assert!(e.contains("aksjenote"), "{e}");
    assert!(o.1.is_empty());
    fs::rename(&flyttet, &note).unwrap();
    let instans = r#"{"id":"50012345/abcd-1","data":[{"id":"d-hoved","dataType":"Hovedskjema"},{"id":"d-under","dataType":"Underskjema"}]}"#;
    let skannet = r#"{"id":"50012345/abcd-1","data":[{"id":"d-v","dataType":"Vedlegg","fileScanResult":"Clean"}]}"#;
    let mut o = Opptak(vec![TOKEN, (200, "\"altinn-token\""), (201, instans), (200, "{}"), (200, "{}"), (201, r#"{"id":"d-v"}"#), (200, skannet), (200, "{}")], Vec::new());
    let k = kjerne::send(rot, 2025, Sendes::Aarsregnskap, "send", &sett(rot, Sendes::Aarsregnskap, Miljo::Test), &klient(), Miljo::Test, &mut o).unwrap();
    assert!(k.avvik.is_empty(), "{:?}", k.avvik);
    assert_eq!(o.1[5].kropp, fs::read(&note).unwrap());
    assert!(o.1[5].url.ends_with("/data?dataType=Vedlegg"), "{}", o.1[5].url);
    assert!(k.linjer.join("\n").contains("venter på signering"), "{:?}", k.linjer);
}

/// På engelsk sendes de samme filene, og kvitteringen har de samme nøklene og verdiene.
#[test]
fn paa_engelsk_sendes_de_samme_filene_og_kvitteringen_har_de_samme_noeklene() {
    use ekorn_core::sprak::{self, Sprak};
    let t = klart_aar();
    let rot = t.path();
    let mut o = Opptak(vec![TOKEN, (200, r#"{"hovedskjemaid":"h1"}"#), (200, ""), (200, r#"{"forsendelseId":"f-1","dialogId":"d-1"}"#)], Vec::new());
    let k = sprak::med(Sprak::En, || kjerne::send(rot, 2025, Sendes::Aksjonaerregister, "send", &sett(rot, Sendes::Aksjonaerregister, Miljo::Test), &klient(), Miljo::Test, &mut o).unwrap());
    assert!(k.avvik.is_empty(), "{:?}", k.avvik);
    let hoved = fs::read(rot.join("2025/innsending/aksjonaerregister_2025_123456789_hovedskjema.xml")).unwrap();
    let under = fs::read(rot.join("2025/innsending/aksjonaerregister_2025_123456789_underskjema_1.xml")).unwrap();
    assert_eq!((&o.1[1].kropp, &o.1[2].kropp), (&hoved, &under));
    let tekst = k.linjer.join("\n");
    assert!(tekst.contains("Maskinporten: login (") && tekst.contains("Skatteetaten: submitting sub-form 1 of 1 (") && tekst.contains("bytes sent): HTTP 200"), "{tekst}");
    assert!(!tekst.contains(FNR) && !tekst.contains("hemmelig-token"), "{tekst}");
    let kvittering: serde_json::Value = serde_json::from_str(&fs::read_to_string(rot.join("2025/innsending/kvittering_aksjonaerregister.json")).unwrap()).unwrap();
    let mut noekler: Vec<&str> = kvittering.as_object().unwrap().keys().map(String::as_str).collect();
    noekler.sort();
    assert_eq!(noekler, ["aar", "filer", "grunnlag", "hva", "miljo", "svar", "tid"]);
    assert_eq!((kvittering["hva"].as_str(), kvittering["miljo"].as_str(), kvittering["aar"].as_i64()), (Some("aksjonaerregister"), Some("test"), Some(2025)));
    assert!(!kvittering.to_string().contains(FNR));
}

#[test]
fn det_som_er_endret_etter_at_eieren_saa_det_sendes_ikke() {
    let t = klart_aar();
    let rot = t.path();
    let foer = sett(rot, Sendes::Aksjonaerregister, Miljo::Test);
    // En ny formuesverdi og nye filer gir gyldige filer, men ikke de eieren så.
    kjerne::skriv_protokoll(rot, 2025, "21.05.2026").unwrap();
    kjerne::skriv_innsending(rot, 2025, None, None, "2026-12-18").unwrap();
    let aarsregnskap = sett(rot, Sendes::Aarsregnskap, Miljo::Test);
    kjerne::skriv_innsending(rot, 2025, None, None, "2026-12-18").unwrap();
    let mut o = Opptak(Vec::new(), Vec::new());
    for (hva, avtrykk) in [(Sendes::Aarsregnskap, aarsregnskap.as_str()), (Sendes::Aksjonaerregister, ""), (Sendes::Skattemelding, foer.as_str())] {
        let e = kjerne::send(rot, 2025, hva, "send", avtrykk, &klient(), Miljo::Test, &mut o).unwrap_err();
        assert!(e.contains("endret etter at du så det") && e.contains("Ingenting er sendt"), "{e}");
    }
    assert!(o.1.is_empty());
    // Avtrykket for ett dokument og ett miljø gjelder ikke et annet.
    assert_ne!(sett(rot, Sendes::Aksjonaerregister, Miljo::Test), sett(rot, Sendes::Skattemelding, Miljo::Test));
}

/// Regnskapsføreren sender inn året, og eieren fører det i Ekorn for å sammenligne.
#[test]
fn et_aar_som_bare_sammenlignes_kan_ikke_sendes() {
    let t = klart_aar();
    let rot = t.path();
    let alle = [Sendes::Aksjonaerregister, Sendes::Aarsregnskap, Sendes::Skattemelding];
    let avtrykk = sett(rot, Sendes::Aksjonaerregister, Miljo::Test);
    assert!(!avtrykk.is_empty());

    for verdi in ["[2025]", "2025", "[2024, 2025]"] {
        fs::write(rot.join("selskap.yaml"), format!("{SELSKAP}\nbare_sammenligning: {verdi}\n")).unwrap();
        for hva in alle {
            for miljo in [Miljo::Test, Miljo::Prod] {
                let e = kjerne::kan_sendes(rot, 2025, hva, miljo).unwrap_err();
                assert!(e.contains("bare_sammenligning") && e.contains("Ingenting er sendt"), "{verdi}: {e}");
            }
        }
        // Heller ikke når eieren alt hadde sett på det som sendes, før året ble merket.
        let mut o = Opptak(Vec::new(), Vec::new());
        assert!(kjerne::send(rot, 2025, Sendes::Aksjonaerregister, "send", &avtrykk, &klient(), Miljo::Test, &mut o).is_err());
        assert!(o.1.is_empty(), "ingen kall");
        // Merket gjør ikke tallgrunnlaget utdatert.
        assert_eq!(kjerne::config_avvik(rot, 2025), None);
    }

    // Neste steg ber ikke eieren sende, når året ellers er klart.
    for r in kjerne::bilag(rot, 2025).unwrap().iter().filter(|r| r.krav.paakrevd && r.filer.is_empty()) {
        let fil = rot.join(format!("bilag_{}.pdf", r.nr));
        fs::write(&fil, format!("%PDF-1.4 syntetisk bilag {}", r.nr)).unwrap();
        kjerne::legg_ved_bilag(rot, 2025, &r.nr.to_string(), &fil).unwrap();
    }
    kjerne::skriv_innsending(rot, 2025, None, Some(12345), "2026-12-18").unwrap();
    let neste = kjerne::status(rot, 2025).neste.unwrap();
    assert!(neste.starts_with("Sammenlign tallene") && !neste.contains("ekorn send"), "{neste}");

    // Et annet år, eller ingen, sperrer ikke.
    for verdi in ["[2026]", "[]", ""] {
        fs::write(rot.join("selskap.yaml"), format!("{SELSKAP}\nbare_sammenligning: {verdi}\n")).unwrap();
        assert!(kjerne::kan_sendes(rot, 2025, Sendes::Skattemelding, Miljo::Test).is_ok(), "{verdi}");
    }
    // Et merke Ekorn ikke forstår, stopper i stedet for å bli oversett.
    for verdi in ["ja", "[i fjor]", "true"] {
        fs::write(rot.join("selskap.yaml"), format!("{SELSKAP}\nbare_sammenligning: {verdi}\n")).unwrap();
        let e = kjerne::kan_sendes(rot, 2025, Sendes::Skattemelding, Miljo::Test).unwrap_err();
        assert!(e.contains("bare_sammenligning"), "{verdi}: {e}");
    }
}

/// Skjemaet i vinduet skriver selskap.yaml på nytt, og skal ikke fjerne merket.
#[test]
fn skjemaet_beholder_merket_for_sammenligning() {
    let mal = format!("{SELSKAP}\nbare_sammenligning: [2025]\n");
    let s = ekorn_core::skjema::Skjema::default();
    assert!(ekorn_core::skjema::yaml(&mal, &s).contains("\nbare_sammenligning: [2025]\n"));
}
