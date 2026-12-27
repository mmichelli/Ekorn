//! Rust mot tla/Innsending.tla: tilfeldige forløp av innsendinger mot en falsk myndighet
//! som vet hva som faktisk kom fram. Hvert kall kan gå bra, bli avvist, eller gi et uklart
//! svar (og da kanskje ha kommet fram likevel). Etter hvert steg sjekkes invariantene
//! fra modellen på det Ekorn har skrevet ned:
//!
//! - KvitteringErSann: en kvittering finnes bare for det som kom fram
//! - IngenStilleLevering: kom noe fram uten kvittering, er statusen «usikker»
//! - en tidligere kvittering forsvinner ikke fordi et nytt forsøk feiler
//! - SendtErGjeldende: «sendt» betyr at det som sist kom fram, er det som står i mappa nå
//! - LaastErLaast: et låst år får ingen nye eller endrede filer
//! - EnOmGangen: ingen lås for sending blir liggende igjen etter et forsøk
//!
//! Ingen test går ut på nettet.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::rc::Rc;

use base64::Engine;
use ekorn_core::kjerne::{self, Sendes, Sendestatus, Svarutfall};
use ekorn_core::sending::{maskinporten, tilstand, Foresporsel, Miljo, Svar, Transport};

mod felles;

const SELSKAP: &str = include_str!("../../../selskap.example.yaml");
const BANK: &str = include_str!("../../../bankeksport.example.csv");

const DOK: [Sendes; 2] = [Sendes::Aksjonaerregister, Sendes::Skattemelding];

/// En enkel, fast tallgenerator, så et feilet forløp kan kjøres på nytt med samme frø.
struct Tall(u64);
impl Tall {
    fn neste(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn under(&mut self, n: u64) -> u64 {
        self.neste() % n
    }
}

/// Det som er sant hos myndigheten.
#[derive(Default, Clone, Debug)]
struct Myndighet {
    /// Dokumentene som er endret, og hvor mange ganger.
    endret: BTreeMap<&'static str, u32>,
    /// Hvor mange ganger dokumentet var endret da det sist kom fram.
    framme: BTreeMap<&'static str, u32>,
    /// Kom det siste forsøket fram?
    siste: BTreeMap<&'static str, bool>,
}

impl Myndighet {
    fn kom_fram(&mut self, dok: &'static str) {
        let endret = self.endret.get(dok).copied().unwrap_or(0);
        self.framme.insert(dok, endret);
        self.siste.insert(dok, true);
    }
}

struct Falsk {
    dok: &'static str,
    sann: Rc<RefCell<Myndighet>>,
    tall: Rc<RefCell<Tall>>,
}

/// Avtrykket eieren fikk da det ble vist hva som sendes.
fn avtrykket(rot: &Path, hva: Sendes, miljo: Miljo) -> String {
    kjerne::kan_sendes(rot, 2025, hva, miljo).map(|f| f.avtrykk).unwrap_or_default()
}

fn forhaandsutfylt() -> String {
    let sm = r#"<?xml version="1.0" encoding="UTF-8"?><skattemelding xmlns="urn:no:skatteetaten:fastsetting:formueinntekt:skattemelding:upersonlig:ekstern:v5"><partsnummer>3001212933</partsnummer><inntektsaar>2025</inntektsaar></skattemelding>"#;
    let b64 = base64::engine::general_purpose::STANDARD.encode(sm);
    format!(r#"<?xml version="1.0" ?><skattemeldingOgNaeringsspesifikasjonforespoerselResponse xmlns="no:skatteetaten:fastsetting:formueinntekt:skattemeldingognaeringsspesifikasjon:forespoersel:response:v2"><dokumenter><skattemeldingdokument><id>SKI:138:41694</id><encoding>utf-8</encoding><content>{b64}</content><type>skattemeldingUpersonligUtkast</type></skattemeldingdokument></dokumenter></skattemeldingOgNaeringsspesifikasjonforespoerselResponse>"#)
}

const VALIDERT_OK: &str = r#"<?xml version="1.0" encoding="UTF-8"?><skattemeldingOgNaeringsspesifikasjonResponse xmlns="no:skatteetaten:fastsetting:formueinntekt:skattemeldingognaeringsspesifikasjon:response:v2"><resultatAvValidering>validertOK</resultatAvValidering></skattemeldingOgNaeringsspesifikasjonResponse>"#;
const INSTANS: &str = r#"{"id":"50001234/9f1c2d3e-0000-4000-8000-000000000001","instanceOwner":{"partyId":"50001234","organisationNumber":"123456789"},"data":[{"id":"aa11bb22-0000-4000-8000-000000000002","dataType":"Skattemeldingsapp_v2"}]}"#;

impl Transport for Falsk {
    fn send(&mut self, f: &Foresporsel) -> Result<Svar, String> {
        let u = f.url.as_str();
        // Hva kallet gjør hos myndigheten når det kommer fram, og svaret når alt går bra.
        let (virkning, status, kropp): (Option<&'static str>, u16, String) = if u.ends_with("/token") {
            // Et nytt forsøk begynner.
            self.sann.borrow_mut().siste.insert(self.dok, false);
            (None, 200, r#"{"access_token":"t"}"#.into())
        } else if u.contains("/exchange/maskinporten") {
            (None, 200, "\"a\"".into())
        } else if u.contains("/skattemelding/v2/valider/") {
            (None, 200, VALIDERT_OK.into())
        } else if u.contains("/skattemelding/v2/") {
            (None, 200, forhaandsutfylt())
        } else if u.ends_with("/instances") {
            (None, 201, INSTANS.into())
        } else if u.ends_with("/process/next") {
            (Some("skattemelding"), 200, "{}".into())
        } else if u.contains("/data?dataType=") {
            (None, 201, r#"{"id":"cc33"}"#.into())
        } else if u.contains("/data/") {
            (None, 200, "{}".into())
        } else if u.ends_with("/1086H") {
            (None, 200, r#"{"hovedskjemaid":"h1"}"#.into())
        } else if u.ends_with("/1086U") {
            (None, 200, String::new())
        } else if u.contains("/bekreft") {
            (Some("aksjonaerregister"), 200, r#"{"forsendelseId":"f1"}"#.into())
        } else {
            panic!("uventet kall: {} {}", f.metode, f.url)
        };
        let mut t = self.tall.borrow_mut();
        match t.under(20) {
            0..=14 => {
                if let Some(d) = virkning {
                    self.sann.borrow_mut().kom_fram(d);
                }
                Ok(Svar { status, kropp: kropp.into_bytes() })
            }
            15 => Ok(Svar { status: 400, kropp: br#"{"kode":"FEIL-400"}"#.to_vec() }),
            n => {
                // Svaret er uklart. Kanskje kom kallet fram.
                if t.under(2) == 0 {
                    if let Some(d) = virkning {
                        self.sann.borrow_mut().kom_fram(d);
                    }
                }
                match n {
                    16 => Ok(Svar { status: 500, kropp: br#"{"kode":"FEIL-500"}"#.to_vec() }),
                    17 if virkning == Some("aksjonaerregister") => Ok(Svar { status: 200, kropp: b"<html>".to_vec() }),
                    _ => Err("tidsavbrudd".into()),
                }
            }
        }
    }
}

fn svar_veiviser(rot: &Path, valg: &str, felt: &[(&str, &str)]) {
    let s = kjerne::veiviser_naa(rot, 2025).unwrap().neste.expect("et spørsmål venter");
    if let Svarutfall::Avvist(f) = felles::forbi_sjekklista(rot, 2025, kjerne::veiviser_svar(rot, 2025, &s, valg, felt).unwrap()) {
        panic!("avvist: {f}");
    }
}

/// Et ferdig år med filene til myndighetene, laget én gang og kopiert for hvert forløp.
fn mal() -> tempfile::TempDir {
    let t = tempfile::tempdir().unwrap();
    let rot = t.path();
    fs::create_dir(rot.join("2025")).unwrap();
    fs::write(rot.join("selskap.yaml"), SELSKAP).unwrap();
    fs::write(rot.join("2025/bankeksport.csv"), BANK).unwrap();
    svar_veiviser(rot, "ingen", &[]);
    svar_veiviser(rot, "tall", &[("andre_driftskostnader", "100")]);
    svar_veiviser(rot, "stemmer", &[]);
    svar_veiviser(rot, "laan_inn", &[]);
    svar_veiviser(rot, "vedtatt", &[("vedtaksdato", "2025-06-01"), ("slag", "ordinaert"), ("fjor_godkjent", "2025-06-01")]);
    svar_veiviser(rot, "nei", &[]);
    svar_veiviser(rot, "ja", &[]);
    svar_veiviser(rot, "langsiktig", &[]);
    svar_veiviser(rot, "oppgi", &[("belop", "67413")]);
    svar_veiviser(rot, "ingen", &[]);
    svar_veiviser(rot, "ingen", &[]);
    assert!(kjerne::veiviser_skriv(rot, 2025, false, "2026-02-01").unwrap().avvik.is_empty());
    kjerne::skriv_protokoll(rot, 2025, "20.05.2026").unwrap();
    kjerne::skriv_config(rot, 2025, Some(5_000_000), None).unwrap();
    kjerne::skriv_innsending(rot, 2025, None, None, "2026-12-18").unwrap();
    t
}

fn kopier(fra: &Path, til: &Path) {
    for e in fs::read_dir(fra).unwrap().flatten() {
        let (f, t) = (e.path(), til.join(e.file_name()));
        if f.is_dir() {
            fs::create_dir_all(&t).unwrap();
            kopier(&f, &t);
        } else {
            fs::copy(&f, &t).unwrap();
        }
    }
}

/// Alle filer i årsmappa med innhold, for å se at et låst år ikke endres.
fn innhold(mappe: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut ut = BTreeMap::new();
    let mut stakk = vec![mappe.to_path_buf()];
    while let Some(m) = stakk.pop() {
        for e in fs::read_dir(&m).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                stakk.push(p);
            } else {
                ut.insert(p.strip_prefix(mappe).unwrap().display().to_string(), fs::read(&p).unwrap());
            }
        }
    }
    ut
}

fn kvittering(rot: &Path, d: Sendes) -> Option<Vec<u8>> {
    fs::read(tilstand::kvittering_fil(&rot.join("2025/innsending"), d.navn())).ok()
}

#[test]
fn tilfeldige_forloep_holder_invariantene_fra_modellen() {
    let mal = mal();
    let klient = maskinporten::Klientdata { klient_id: "k".into(), kid: "kid".into(), privat_pem: maskinporten::ny_noekkel(2048).unwrap().privat_pem };
    let (forloep, lengde) = (40u64, 25usize);
    let mut sett: BTreeMap<String, usize> = BTreeMap::new();
    for froe in 1..=forloep {
        let t = tempfile::tempdir().unwrap();
        let rot = t.path();
        kopier(mal.path(), rot);
        let sann = Rc::new(RefCell::new(Myndighet::default()));
        let tall = Rc::new(RefCell::new(Tall(0x9E37_79B9_7F4A_7C15 ^ froe)));
        let mut laast: Option<BTreeMap<String, Vec<u8>>> = None;
        let mut spor: Vec<String> = Vec::new();
        for _ in 0..lengde {
            let hendelse = tall.borrow_mut().under(10);
            let d = DOK[tall.borrow_mut().under(2) as usize];
            let foer = kvittering(rot, d);
            let navn = match hendelse {
                0..=5 => {
                    let mut falsk = Falsk { dok: d.navn(), sann: sann.clone(), tall: tall.clone() };
                    let r = kjerne::send(rot, 2025, d, "send", &avtrykket(rot, d, Miljo::Test), &klient, Miljo::Test, &mut falsk);
                    // Et nytt forsøk som ikke ble levert, rører ikke kvitteringen fra før.
                    if kjerne::sendestatus(rot, 2025, d) != Sendestatus::Sendt {
                        assert_eq!(kvittering(rot, d), foer, "frø {froe}: kvitteringen ble endret av et forsøk som ikke ble levert: {spor:?}");
                    }
                    format!("send {}: {}", d.navn(), if r.is_err() { "avvist" } else { "kjørt" })
                }
                6 => {
                    // Eieren ser etter det siste forsøket i Altinn og sier det som står der.
                    let funnet = *sann.borrow().siste.get(d.navn()).unwrap_or(&false);
                    let r = kjerne::avklar_usikker(rot, 2025, d, funnet);
                    format!("avklar {} ({funnet}): {}", d.navn(), if r.is_err() { "avvist" } else { "ok" })
                }
                7 if laast.is_none() => {
                    // Grunnlaget endres: en fil som sendes, skrives på nytt med annet innhold.
                    let mappe = rot.join("2025/innsending");
                    let fil = fs::read_dir(&mappe).unwrap().flatten().map(|e| e.path()).find(|p| p.file_name().unwrap().to_string_lossy().starts_with(&format!("{}_2025_", d.navn())) && p.extension().is_some_and(|e| e == "xml"));
                    // Skattemeldingen bygges når den sendes; da endres grunnlaget i stedet.
                    let fil = fil.unwrap_or_else(|| rot.join("2025/regnskap.md"));
                    let mut x = fs::read(&fil).unwrap();
                    x.extend_from_slice(b"\n");
                    fs::write(&fil, x).unwrap();
                    *sann.borrow_mut().endret.entry(d.navn()).or_default() += 1;
                    format!("endre {}", d.navn())
                }
                8 if laast.is_none() => {
                    let r = ekorn_core::laas::laas(rot, 2025, "2026-12-19");
                    if r.is_ok() {
                        laast = Some(innhold(&rot.join("2025")));
                    }
                    format!("laas: {}", if r.is_ok() { "låst" } else { "avvist" })
                }
                _ => "ingenting".into(),
            };
            *sett.entry(navn.split(':').next().unwrap().to_string()).or_default() += 1;
            spor.push(navn);

            // Invariantene, for hvert dokument.
            for d in DOK {
                let framme = sann.borrow().framme.get(d.navn()).copied();
                let endret = sann.borrow().endret.get(d.navn()).copied().unwrap_or(0);
                let status = kjerne::sendestatus(rot, 2025, d);
                *sett.entry(format!("status {}", status.navn())).or_default() += 1;
                assert_ne!(status, Sendestatus::Sender, "frø {froe}: låsen for sending ble liggende igjen: {spor:?}");
                if kvittering(rot, d).is_some() {
                    assert!(framme.is_some(), "frø {froe}: kvittering for {} som ikke kom fram: {spor:?}", d.navn());
                }
                if status == Sendestatus::Sendt {
                    assert_eq!(framme, Some(endret), "frø {froe}: {} vises som sendt, men det som kom fram er et annet: {spor:?}", d.navn());
                }
                if framme.is_some() && kvittering(rot, d).is_none() {
                    assert_eq!(status, Sendestatus::Usikker, "frø {froe}: {} kom fram uten kvittering, og Ekorn sier ikke at det er usikkert: {spor:?}", d.navn());
                }
                if status == Sendestatus::Sendt || status == Sendestatus::SendtMenEndret {
                    assert!(kvittering(rot, d).is_some(), "frø {froe}: «{}» uten kvittering: {spor:?}", status.navn());
                }
            }
            if let Some(foer) = &laast {
                assert_eq!(&innhold(&rot.join("2025")), foer, "frø {froe}: det låste året ble endret: {spor:?}");
            }
        }
    }
    // Forløpene skal faktisk ha nådd de interessante tilstandene, ellers sier testen lite.
    for maa in ["status usikker", "status sendt", "status sendt_men_endret", "status ikke_sendt", "laas", "avklar"] {
        assert!(sett.keys().any(|k| k.starts_with(maa)), "nådde aldri «{maa}»: {sett:?}");
    }
}
