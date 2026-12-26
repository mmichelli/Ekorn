//! Protokollen og tallgrunnlaget for innsendingen (`config.yaml`), laget fra det ferdige
//! regnskapet uten språkmodell. Det som ikke står i regnskapet, spørres brukeren om:
//! møtedatoen, formuesverdien av aksjene og datoen for et utbyttevedtak.

use std::fs;

use ekorn_core::dokumenter::{self as d, ConfigInn};
use ekorn_core::kjerne;

mod felles;

const SELSKAP: &str = include_str!("../../../selskap.example.yaml");
const MD: &str = include_str!("../../../tests/fixtures/regnskap/regnskap.2025.md");
const GOLDEN: &str = include_str!("../../../tests/fixtures/config.golden.yaml");

/// `dato` er dagen eksempelårets utbytte på 10 000 kr ble vedtatt.
fn inn(formue: i64, dato: Option<&str>) -> ConfigInn {
    let vedtak = dato.map(|d| d::Utbytte { dato: d.into(), belop: 1_000_000 }).into_iter().collect();
    ConfigInn { formuesverdi_aksjer: Some(formue), vedtak, oppgitt: None }
}

/// Filene `ekorn innsending` lager fra en config, som (navn, innhold).
fn innsending(config: &str) -> Vec<(String, String)> {
    let t = tempfile::tempdir().unwrap();
    fs::create_dir(t.path().join("2025")).unwrap();
    fs::write(t.path().join("2025/config.yaml"), config).unwrap();
    let k = kjerne::skriv_innsending(t.path(), 2025, None, Some(123456), "2026-02-01").unwrap();
    assert!(k.avvik.is_empty(), "{:?}", k.avvik);
    // Rad-id-ene i årsregnskapet er tilfeldige for hver kjøring.
    let uten_id = |xml: String| xml.split("altinnRowId=\"").enumerate().map(|(i, del)| if i == 0 { del.to_string() } else { del.split_once('"').map(|(_, rest)| rest.to_string()).unwrap_or_default() }).collect::<Vec<_>>().join("altinnRowId=");
    let mut filer: Vec<(String, String)> = k.filer.iter().map(|f| (f.file_name().unwrap().to_string_lossy().into_owned(), uten_id(fs::read_to_string(f).unwrap()))).collect();
    filer.sort();
    assert!(filer.len() >= 3, "{:?}", filer.iter().map(|f| &f.0).collect::<Vec<_>>());
    filer
}

/// Fasiten med utbyttet ført som ett vedtak, i stedet for det som ble utbetalt og én dato.
fn med_vedtak(golden: &str) -> String {
    golden.replace("    utbytte_utbetalt: 10000\n", "").replace("utbytte_vedtaksdato: 2025-05-20", "utbytte_uten_avsetning: 10000\nutbytte_vedtak:\n  - vedtaksdato: 2025-05-20\n    belop: 10000\n    per_aksjonaer: [10000]")
}

#[test]
fn eksempelaaret_gir_samme_filer_til_myndighetene_som_fasiten() {
    // Fasiten har et annet syntetisk fødselsnummer enn eksempelfila.
    let selskap = SELSKAP.replace("01010112345", "24847799354");
    let config = d::config(MD, &selskap, &inn(0, Some("2025-05-20"))).unwrap();
    // Fasiten har 0 i fjorårets kostnader, regnskapet har 100: ellers skal alt være likt.
    let (foer, fjor) = GOLDEN.split_once("foregaaende_aar:").unwrap();
    let golden = format!("{foer}foregaaende_aar:{}", fjor.replacen("andre_driftskostnader: 0", "andre_driftskostnader: 100", 1));
    // Aksjonærregisteroppgaven er den samme som fra en config med én vedtaksdato (før Ekorn 2.0).
    let register = |config: &str| innsending(config).into_iter().filter(|(navn, _)| navn.contains("aksjonaerregister")).collect::<Vec<_>>();
    assert!(register(&config).len() >= 2);
    assert_eq!(register(&config), register(&golden));
    // Resten er likt når fasiten også fører vedtaket for seg. Da er utbyttet med i skattemeldingen.
    assert_eq!(innsending(&config), innsending(&med_vedtak(&golden)));
    // Fila sier selv hva som må ses over, og at den ikke skal i git.
    assert!(config.contains("fødselsnummer") && config.contains("formuesverdi_aksjer: 0"), "{config}");
}

#[test]
fn det_som_ikke_staar_i_regnskapet_maa_oppgis() {
    let e = d::config(MD, SELSKAP, &ConfigInn { formuesverdi_aksjer: None, ..inn(0, Some("2025-05-20")) }).unwrap_err();
    assert!(e.contains("formuesverdi"), "{e}");
    let e = d::config(MD, SELSKAP, &inn(0, None)).unwrap_err();
    assert!(e.contains("10 000 kr") && e.contains("vedtok"), "{e}");
    let e = d::config(MD, SELSKAP, &inn(0, Some("2024-12-01"))).unwrap_err();
    assert!(e.contains("2025"), "{e}");
    let e = d::config(MD, &SELSKAP.replace("kontakt_epost", "kontakt_epost_x"), &inn(0, Some("2025-05-20"))).unwrap_err();
    assert!(e.contains("kontakt_epost"), "{e}");
    // Ingen feilmelding gjengir fødselsnummeret.
    let e = d::config(MD, &SELSKAP.replace("antall_aksjer: 1000", "antall_aksjer: 0"), &inn(0, Some("2025-05-20"))).unwrap_err();
    assert!(e.contains("antall_aksjer") && !e.contains("01010112345"), "{e}");
}

#[test]
fn et_regnskap_med_avvik_gir_ingen_config() {
    let md = MD.replace("| Andre driftskostnader | 125 |", "| Andre driftskostnader | 225 |");
    let e = d::config(&md, SELSKAP, &inn(0, Some("2025-05-20"))).unwrap_err();
    assert!(e.contains("avvik") && e.contains("ekorn sjekk"), "{e}");
}

#[test]
fn utbytte_fordeles_etter_aksjer_og_summerer_alltid_til_beloepet() {
    let to = SELSKAP.replace(
        "    antall_aksjer: 1000\n",
        "    antall_aksjer: 600\n",
    ) + "";
    let to = to.replace("aksjonaerer:\n", "aksjonaerer:\n  - navn: \"Ola Nordmann\"\n    fodselsnummer: \"02020212345\"\n    antall_aksjer: 400\n    aksjeklasse: \"ordinære\"\n    innbetalt_kapital_per_aksje: 30\n");
    let config = d::config(MD, &to, &inn(0, Some("2025-05-20"))).unwrap();
    assert!(config.contains("belop: 10000\n    per_aksjonaer: [4000, 6000]"), "{config}");
    let skjev = to.replace("antall_aksjer: 400", "antall_aksjer: 333").replace("antall_aksjer: 600", "antall_aksjer: 667");
    assert!(d::config(MD, &skjev, &inn(0, Some("2025-05-20"))).unwrap().contains("per_aksjonaer: [3330, 6670]"));
    // 7 aksjer av 9 går ikke opp i hele øre: øret som er igjen, går til den med størst rest.
    let skjev = to.replace("antall_aksjer: 400", "antall_aksjer: 2").replace("antall_aksjer: 600", "antall_aksjer: 7");
    assert!(d::config(MD, &skjev, &inn(0, Some("2025-05-20"))).unwrap().contains("per_aksjonaer: [2222.22, 7777.78]"));
}

fn vedtak(dato: &str, slag: Option<&str>, godkjent: Option<&str>) -> Vec<d::Vedtak> {
    vec![d::Vedtak { belop: 1_000_000, dato: dato.into(), slag: slag.map(str::to_string), fjor_godkjent: godkjent.map(str::to_string) }]
}

#[test]
fn protokollen_for_eksempelaaret() {
    let p = d::protokoll(MD, SELSKAP, "2026-05-20", &vedtak("2025-06-01", Some("ordinaert"), Some("2025-06-01"))).unwrap();
    for del in [
        "# Protokoll fra ordinær generalforsamling, Eksempel Holding AS",
        "**Org.nr.:** 123456789",
        "**Dato for generalforsamling:** 20.05.2026",
        "- Kari Nordmann, 1000 aksjer",
        "**årsresultat på 12 350 kr**",
        "Det ble i løpet av regnskapsåret utdelt utbytte på 10 000 kr, vedtatt 01.06.2025 som ordinært utbytte for 2024, på generalforsamlingen som godkjente årsregnskapet for 2024.",
        "Bilaget for utdelingen er protokollen fra generalforsamlingen som vedtok den, ikke denne protokollen.",
        "årets overskudd på 12 350 kr overføres til annen egenkapital. Det avsettes ikke utbytte.",
        // Én aksjeeier: forenklet generalforsamling, signert av styreleder (aksjeloven §§ 5-7 og 5-7 a).
        "forenklet generalforsamling uten møte etter aksjeloven § 5-7, 20.05.2026",
        "Kravene i aksjeloven §§ 5-8 til 5-16, blant annet om innkalling og møte, gjelder derfor ikke.",
        "Kari Nordmann, styreleder",
        "Protokollen sendes til aksjeeieren (aksjeloven § 5-7 a).",
        // Revisjon: valgt bort etter § 7-6, og det eieren skal kontrollere mot registrene.
        "Selskapet har valgt bort revisjon (aksjeloven § 7-6)",
        "Kontroller mot det som er registrert i Enhetsregisteret og Foretaksregisteret (brreg.no)",
        "aksjekapital (30 000 kr)",
        "Ekorn har ikke hentet noe derfra.",
    ] {
        assert!(p.contains(del), "mangler «{del}»:\n{p}");
    }
    assert!(!p.contains("01010112345"), "fødselsnummer skal aldri i protokollen");
    assert!(!p.contains("møteleder") && !p.contains("fritatt for revisjonsplikt"), "{p}");
}

#[test]
fn protokollen_sier_bare_det_eieren_har_svart_om_utbyttet() {
    // Tilleggsutbytte: vedtatt senere, på grunnlag av fjorårets regnskap.
    let p = d::protokoll(MD, SELSKAP, "2026-05-20", &vedtak("2025-06-01", Some("tillegg"), Some("2025-05-15"))).unwrap();
    assert!(p.contains("vedtatt 01.06.2025 som tilleggsutbytte på grunnlag av årsregnskapet for 2024, godkjent 15.05.2025."), "{p}");
    // Et svar fra før Ekorn spurte: bare datoen, ingen påstand om grunnlaget.
    let p = d::protokoll(MD, SELSKAP, "2026-05-20", &vedtak("2025-06-01", None, None)).unwrap();
    assert!(p.contains("utdelt utbytte på 10 000 kr, vedtatt 01.06.2025. Utdelingen"), "{p}");
    assert!(!p.contains("på grunnlag av") && !p.contains("ordinært"), "{p}");
}

#[test]
fn protokollen_med_flere_aksjonaerer_har_moeteleder_og_en_til_som_signerer() {
    let to = SELSKAP.replace("    antall_aksjer: 1000\n", "    antall_aksjer: 600\n").replace("aksjonaerer:\n", "aksjonaerer:\n  - navn: \"Ola Nordmann\"\n    fodselsnummer: \"02020212345\"\n    antall_aksjer: 400\n    aksjeklasse: \"ordinære\"\n    innbetalt_kapital_per_aksje: 30\n");
    let p = d::protokoll(MD, &to, "2026-05-20", &vedtak("2025-06-01", Some("ordinaert"), Some("2025-06-01"))).unwrap();
    for del in ["Generalforsamlingen ble åpnet av styrets leder, Kari Nordmann.", "Kari Nordmann ble valgt til møteleder. ___________________________ ble valgt til å signere protokollen sammen med møteleder.", "Kari Nordmann, møteleder", "Valgt til å signere sammen med møteleder", "Møtet ble hevet."] {
        assert!(p.contains(del), "mangler «{del}»:\n{p}");
    }
    assert!(!p.contains("§ 5-7,"), "{p}");
}

#[test]
fn protokollen_krever_en_moetedato_etter_aarets_slutt() {
    for dato in ["", "snart", "2025-12-31", "2025-06-01"] {
        let e = d::protokoll(MD, SELSKAP, dato, &vedtak("2025-06-01", None, None)).unwrap_err();
        assert!(e.contains("møtedato") || e.contains("etter"), "{dato}: {e}");
    }
    // Uten datoen for vedtaket i året skrives det ikke noe som ser ut som et vedtak.
    let e = d::protokoll(MD, SELSKAP, "2026-05-20", &[]).unwrap_err();
    assert!(e.contains("10 000 kr"), "{e}");
}

// --- Fra veiviseren til ferdige dokumenter, på disk ----------------------------------

fn svar(rot: &std::path::Path, aar: i32, valg: &str, felt: &[(&str, &str)]) {
    let s = kjerne::veiviser_naa(rot, aar).unwrap().neste.expect("et spørsmål venter");
    match felles::forbi_sjekklista(rot, aar, kjerne::veiviser_svar(rot, aar, &s, valg, felt).unwrap()) {
        kjerne::Svarutfall::Lagret(_) => {}
        kjerne::Svarutfall::Avvist(f) => panic!("{}: {f}", s.id),
    }
}

/// 2025 med en ubetalt regning og 5 000 i avsatt utbytte, så 2026 der det betales ut.
fn to_aar() -> tempfile::TempDir {
    to_aar_med(SELSKAP)
}

fn to_aar_med(selskap: &str) -> tempfile::TempDir {
    let t = tempfile::tempdir().unwrap();
    let rot = t.path();
    fs::create_dir(rot.join("2025")).unwrap();
    // Eksempelfila har et fødselsnummer med ugyldige kontrollsifre, med vilje. Innsendingen
    // avviser det, så her brukes det syntetiske nummeret fra fasiten.
    fs::write(rot.join("selskap.yaml"), selskap.replace("01010112345", "24847799354")).unwrap();
    fs::write(rot.join("2025/bankeksport.csv"), include_str!("../../../bankeksport.example.csv")).unwrap();
    for (valg, felt) in [
        ("ingen", &[][..]),
        ("tall", &[("andre_driftskostnader", "100")]),
        ("stemmer", &[]),
        ("laan_inn", &[]),
        ("vedtatt", &[("vedtaksdato", "2025-06-01"), ("slag", "ordinaert"), ("fjor_godkjent", "2025-06-01")]),
        ("nei", &[]),
        ("ja", &[]),
        ("langsiktig", &[]),
        ("oppgi", &[("belop", "67413")]),
        ("legg_til", &[("leverandoer", "Tall AS"), ("fakturadato", "2025-12-15"), ("belop", "1000")]),
        ("ferdig", &[]),
        ("belop", &[("belop", "5000")]),
    ] {
        svar(rot, 2025, valg, felt);
    }
    assert!(kjerne::veiviser_skriv(rot, 2025, false, "2026-01-10").unwrap().avvik.is_empty());
    t
}

#[test]
fn protokoll_og_config_skrives_fra_veiviserens_aar() {
    let t = to_aar();
    let rot = t.path();
    let k = kjerne::skriv_protokoll(rot, 2025, "2026-05-20").unwrap();
    assert!(k.avvik.is_empty());
    let p = fs::read_to_string(rot.join("2025/protokoll.md")).unwrap();
    assert!(p.contains("vedtok styrets forslag om et utbytte på **5 000 kr**"), "{p}");
    assert!(p.contains("vedtatt 01.06.2025"), "datoen kommer fra svaret i veiviseren: {p}");
    // Config: datoen for vedtaket om det som ble UTBETALT i 2025 er også svaret i veiviseren.
    let e = kjerne::skriv_config(rot, 2025, None, None).unwrap_err();
    assert!(e.contains("formuesverdi"), "{e}");
    let k = kjerne::skriv_config(rot, 2025, Some(5_000_000), None).unwrap();
    assert!(k.avvik.is_empty(), "{:?}", k.avvik);
    let c = fs::read_to_string(rot.join("2025/config.yaml")).unwrap();
    assert!(c.contains("vedtaksdato: 2025-06-01") && c.contains("avsatt_utbytte: 5000") && c.contains("leverandoergjeld: 1000") && c.contains("formuesverdi_aksjer: 50000"), "{c}");
    let k = kjerne::skriv_innsending(rot, 2025, None, None, "2026-12-18").unwrap();
    assert!(k.avvik.is_empty(), "{:?}\n{c}", k.avvik);
    // Status: alle steg fram til innsending er gjort, men de påkrevde bilagene mangler.
    let s = kjerne::status(rot, 2025);
    assert!(s.neste.unwrap().contains("påkrevde bilag mangler"), "status");
}

#[test]
fn aar_to_henter_vedtaksdatoen_fra_fjoraarets_protokoll() {
    let t = to_aar();
    let rot = t.path();
    kjerne::skriv_protokoll(rot, 2025, "2026-05-20").unwrap();
    fs::create_dir(rot.join("2026")).unwrap();
    fs::write(rot.join("2026/bankeksport.csv"), "dato,beskrivelse,belop\n2026-01-20,Tall AS faktura,-1000\n2026-07-01,Utbytte til Kari Nordmann,-5000\n").unwrap();
    for (valg, felt) in [("leverandor", &[][..]), ("avsetning", &[]), ("nei", &[]), ("ja", &[]), ("langsiktig", &[]), ("oppgi", &[("belop", "61413")]), ("ingen", &[]), ("ingen", &[])] {
        svar(rot, 2026, valg, felt);
    }
    assert!(kjerne::veiviser_skriv(rot, 2026, false, "2027-01-10").unwrap().avvik.is_empty());
    kjerne::skriv_config(rot, 2026, Some(0), None).unwrap();
    let c = fs::read_to_string(rot.join("2026/config.yaml")).unwrap();
    assert!(c.contains("vedtaksdato: 2026-05-20\n    belop: 5000"), "{c}");
    assert!(c.contains("foregaaende_aar:") && c.contains("avsatt_utbytte: 5000"), "{c}");
    let k = kjerne::skriv_innsending(rot, 2026, None, None, "2027-02-01").unwrap();
    assert!(k.avvik.is_empty(), "{:?}\n{c}", k.avvik);
    // Uten fjorårets protokoll må datoen oppgis.
    fs::remove_file(rot.join("2025/protokoll.md")).unwrap();
    fs::remove_file(rot.join("2026/config.yaml")).unwrap();
    let e = kjerne::skriv_config(rot, 2026, Some(0), None).unwrap_err();
    assert!(e.contains("2025/protokoll.md"), "{e}");
    assert!(kjerne::skriv_config(rot, 2026, Some(0), Some("2026-05-20")).is_ok());
}

/// År to etter `to_aar`: regningen betales, og så det som står i `resten` av bankfila.
fn aar_2026(rot: &std::path::Path, resten: &str, svarene: &[(&str, &[(&str, &str)])]) {
    kjerne::skriv_protokoll(rot, 2025, "2026-05-20").unwrap();
    fs::create_dir(rot.join("2026")).unwrap();
    fs::write(rot.join("2026/bankeksport.csv"), format!("dato,beskrivelse,belop\n2026-01-20,Tall AS faktura,-1000\n{resten}")).unwrap();
    svar(rot, 2026, "leverandor", &[]);
    for (valg, felt) in svarene {
        svar(rot, 2026, valg, felt);
    }
    let k = kjerne::veiviser_skriv(rot, 2026, false, "2027-01-10").unwrap();
    assert!(k.avvik.is_empty(), "{:?}", k.avvik);
}

/// Aksjonærregisteroppgaven skal ha utbyttet det året det ble vedtatt, også når det ikke er
/// betalt.
#[test]
fn avsatt_utbytte_som_ikke_er_betalt_i_aaret_er_med_i_tallgrunnlaget() {
    let t = to_aar();
    let rot = t.path();
    aar_2026(rot, "", &[("nei", &[]), ("ja", &[]), ("langsiktig", &[]), ("oppgi", &[("belop", "66413")]), ("ingen", &[]), ("ingen", &[]), ("forfalt", &[])]);
    let k = kjerne::skriv_config(rot, 2026, Some(0), None).unwrap();
    assert!(k.linjer.iter().any(|l| l.contains("5 000 kr") && l.contains("20.05.2026")), "{:?}", k.linjer);
    let c = fs::read_to_string(rot.join("2026/config.yaml")).unwrap();
    assert!(c.contains("utbytte_uten_avsetning: 0\nutbytte_vedtak:\n  - vedtaksdato: 2026-05-20\n    belop: 5000"), "{c}");
}

/// Betalt før generalforsamlingen ifølge protokollen: datoen i oppgaven ville ligget etter
/// utbetalingen. Var møtet tidligere enn protokollen sier, kan eieren oppgi datoen.
#[test]
fn utbytte_betalt_foer_generalforsamlingen_stopper_tallgrunnlaget() {
    let t = to_aar();
    let rot = t.path();
    aar_2026(rot, "2026-04-01,Utbytte til Kari Nordmann,-5000\n", &[("avsetning", &[]), ("nei", &[]), ("ja", &[]), ("langsiktig", &[]), ("oppgi", &[("belop", "61413")]), ("ingen", &[]), ("ingen", &[])]);
    let e = kjerne::skriv_config(rot, 2026, Some(0), None).unwrap_err();
    assert!(e.contains("01.04.2026") && e.contains("20.05.2026") && e.contains("§ 8-2") && e.contains("--vedtaksdato"), "{e}");
    let e = kjerne::skriv_config(rot, 2026, Some(0), Some("20.05.2026")).unwrap_err();
    assert!(e.contains("§ 8-2"), "{e}");
    kjerne::skriv_config(rot, 2026, Some(0), Some("15.03.2026")).unwrap();
}

/// To vedtak med ulik dato er to utdelinger, og hver står for seg med sin dato og sitt beløp.
#[test]
fn to_utbyttevedtak_i_ett_aar_staar_hver_for_seg() {
    let t = to_aar();
    let rot = t.path();
    aar_2026(
        rot,
        "2026-07-01,Utbytte til Kari Nordmann,-5000\n2026-11-15,Utbytte til Kari Nordmann,-2000\n",
        &[("avsetning", &[]), ("vedtatt", &[("vedtaksdato", "2026-11-01"), ("slag", "tillegg"), ("fjor_godkjent", "2026-05-20")]), ("nei", &[]), ("ja", &[]), ("langsiktig", &[]), ("oppgi", &[("belop", "59413")]), ("ingen", &[]), ("ingen", &[])],
    );
    for dato in [None, Some("20.05.2026")] {
        kjerne::skriv_config(rot, 2026, Some(0), dato).unwrap();
        let c = fs::read_to_string(rot.join("2026/config.yaml")).unwrap();
        assert!(c.contains("utbytte_uten_avsetning: 2000\nutbytte_vedtak:\n  - vedtaksdato: 2026-05-20\n    belop: 5000") && c.contains("  - vedtaksdato: 2026-11-01\n    belop: 2000"), "{dato:?}: {c}");
    }
    // En oppgitt dato gjelder det som sto avsatt 01.01, og det ble betalt i juli.
    let e = kjerne::skriv_config(rot, 2026, Some(0), Some("01.11.2026")).unwrap_err();
    assert!(e.contains("§ 8-2"), "{e}");
}

/// Overkursfond i balansen: oppgaven skal ha innbetalt overkurs (post 6), og den står ikke i
/// regnskapet. Uten tallet i selskap.yaml stopper Ekorn og spør, i stedet for å sende 0.
#[test]
fn overkurs_i_balansen_krever_innbetalt_overkurs_i_selskap_yaml() {
    let med_overkurs = SELSKAP.replace("laan_fra_aksjonaer: 50000", "laan_fra_aksjonaer: 40000").replace("overkursfond: 0 ", "overkursfond: 10000 ");
    assert_ne!(med_overkurs, SELSKAP);
    let t = to_aar_med(&med_overkurs);
    let e = kjerne::skriv_config(t.path(), 2025, Some(5_000_000), None).unwrap_err();
    assert!(e.contains("innbetalt_overkurs") && e.contains("10 000 kr") && e.contains("Ingenting er skrevet"), "{e}");
    let t = to_aar_med(&med_overkurs.replace("  aksjekapital: 30000", "  innbetalt_overkurs: 10000\n  aksjekapital: 30000"));
    kjerne::skriv_config(t.path(), 2025, Some(5_000_000), None).unwrap();
    let c = fs::read_to_string(t.path().join("2025/config.yaml")).unwrap();
    assert!(c.contains("  innbetalt_overkurs: 10000\n"), "{c}");
    // Uten overkurs i balansen spørres det ikke, og feltet skrives ikke.
    let t = to_aar();
    kjerne::skriv_config(t.path(), 2025, Some(5_000_000), None).unwrap();
    assert!(!fs::read_to_string(t.path().join("2025/config.yaml")).unwrap().contains("innbetalt_overkurs"));
}

#[test]
fn et_laast_aar_faar_verken_ny_protokoll_eller_config() {
    let t = to_aar();
    fs::write(t.path().join("2025/laast.json"), "{}").unwrap();
    assert!(kjerne::skriv_protokoll(t.path(), 2025, "2026-05-20").unwrap_err().contains("låst"));
    assert!(kjerne::skriv_config(t.path(), 2025, Some(0), None).unwrap_err().contains("låst"));
}

#[test]
fn en_protokoll_skrevet_for_haand_overskrives_ikke() {
    let t = to_aar();
    fs::write(t.path().join("2025/protokoll.md"), "# Min egen protokoll\n").unwrap();
    let e = kjerne::skriv_protokoll(t.path(), 2025, "2026-05-20").unwrap_err();
    assert!(e.contains("finnes fra før"), "{e}");
}

/// Eksempelåret med 63 kr i skatt for 2024 som ikke kreves inn i 2025 (som i tests/modell.rs).
fn med_skatt_ikke_krevd() -> String {
    let mut md = MD.to_string();
    for (gammel, ny) in [
        ("| Bankinnskudd | 67 413 | 45 000 |", "| Bankinnskudd | 67 476 | 45 063 |"),
        ("| **Sum eiendeler** | 117 413 | 95 000 |", "| **Sum eiendeler** | 117 476 | 95 063 |"),
        ("| Betalbar skatt | 63 | 0 |", "| Betalbar skatt | 63 | 63 |"),
        ("| **Sum egenkapital og gjeld** | 117 413 | 95 000 |", "| **Sum egenkapital og gjeld** | 117 476 | 95 063 |"),
        ("| Skattekostnad | 63 | 0 |\n| **Årsresultat** | 12 350 | -100 |", "| Skattekostnad | 0 | 0 |\n| **Årsresultat** | 12 413 | -100 |"),
        ("| Annen egenkapital | 17 350 | 15 000 |", "| Annen egenkapital | 17 413 | 15 000 |"),
        ("| Beregnet skatt (22 %) | 63 |\n", "| Beregnet skatt (22 %) | 63 |\n| Avsatt skatt for 2024 som ikke kreves inn (skattebetalingsforskriften § 10-4-1) | -63 |\n"),
    ] {
        assert!(md.contains(gammel), "{gammel}");
        md = md.replace(gammel, ny);
    }
    md
}

#[test]
fn skatt_som_ikke_kreves_inn_gir_lavere_skattekostnad_i_tallgrunnlaget_men_samme_skatt() {
    let md = med_skatt_ikke_krevd();
    let config = d::config(&md, SELSKAP, &inn(0, Some("2025-05-20"))).unwrap();
    assert!(config.contains("skattekostnad: 0\n"), "{config}");
    assert!(config.contains("betalbar_skatt: 63\n"), "{config}");
    let t = tempfile::tempdir().unwrap();
    fs::create_dir(t.path().join("2025")).unwrap();
    fs::write(t.path().join("2025/regnskap.md"), &md).unwrap();
    fs::write(t.path().join("2025/config.yaml"), &config).unwrap();
    let k = kjerne::skriv_innsending(t.path(), 2025, None, Some(123456), "2026-02-01").unwrap();
    assert!(k.avvik.is_empty(), "{:?}", k.avvik);
    // Skatten for året er fortsatt 63 kr: det som ikke kreves inn er fjorårets, og en permanent forskjell.
    assert!(k.linjer.iter().any(|l| l.contains("Beregnet skatt 63 kr, ført skattekostnad 0 kr") && l.contains("minus 63 kr")), "{:?}", k.linjer);
    assert!(!k.linjer.iter().any(|l| l.contains("mens beregningen gir")), "{:?}", k.linjer);
    let naering = fs::read_to_string(t.path().join("2025/innsending/skattemelding_2025_123456789_naeringsspesifikasjon.xml")).unwrap();
    assert!(naering.contains("<skattemessigResultat><beloep><beloep>288.00</beloep></beloep></skattemessigResultat>"), "{naering}");
}

#[test]
fn tilknyttet_selskap_har_egen_linje_i_aarsregnskapet_og_kode_1332_i_naeringsspesifikasjonen() {
    let selskap = SELSKAP.replace("01010112345", "24847799354");
    let md = MD.replace("| Andre aksjer | 50 000 | 50 000 |", "| Investeringer i tilknyttet selskap | 50 000 | 50 000 |\n| Andre aksjer | 0 | 0 |");
    assert_ne!(md, MD);
    let config = d::config(&md, &selskap, &inn(0, Some("2025-05-20"))).unwrap();
    assert_eq!(config.matches("investeringer_i_tilknyttet_selskap: 50000\n").count(), 2, "begge år: {config}");
    assert!(config.contains("andre_aksjer: 0\n") && !config.contains("naeringsspesifikasjon:"), "{config}");
    let (foer, fjor) = GOLDEN.split_once("foregaaende_aar:").unwrap();
    let golden = format!("{foer}foregaaende_aar:{}", fjor.replacen("andre_driftskostnader: 0", "andre_driftskostnader: 100", 1));
    let (med, uten) = (innsending(&config), innsending(&med_vedtak(&golden)));
    assert_eq!(med.iter().map(|f| &f.0).collect::<Vec<_>>(), uten.iter().map(|f| &f.0).collect::<Vec<_>>());
    for ((navn, a), (_, b)) in med.iter().zip(&uten) {
        if navn.contains("naeringsspesifikasjon") {
            assert!(a.contains("<id>1332</id>") && !a.contains("<id>1350</id>"), "{a}");
            // Bare koden skiller. Egne poster kommer sortert etter kode, så rekkefølgen kan være en annen.
            let deler = |x: &str| {
                let mut d: Vec<String> = x.split('<').map(str::to_string).collect();
                d.sort();
                d
            };
            assert_eq!(deler(&a.replace("1332", "1350")), deler(b));
        } else if navn.contains("aarsregnskap") && navn.contains("underskjema") {
            assert!(a.contains("<investeringTilknyttetSelskap>") && !a.contains("investeringAksjerAndeler"), "{a}");
            assert!(b.contains("investeringAksjerAndeler") && !b.contains("investeringTilknyttetSelskap"), "{b}");
        } else if navn.contains("aksjenote") {
            assert!(a.contains("Investeringer i tilknyttet selskap"), "{a}");
        } else if !navn.contains("konvolutt") {
            assert_eq!(a, b, "{navn}");
        }
    }
}

#[test]
fn formuesverdien_er_0_uten_aksjer_og_spoersmaalet_nevner_eierpostene() {
    let md = include_str!("../../../tests/fixtures/regnskap/regnskap.2025.md");
    let y = SELSKAP;
    assert_eq!(kjerne::aksjeposter_31_12(md, y).unwrap(), ["Fjordheim Teknologi AS"]);
    let uten = md.replace("| Andre aksjer | 50 000 | 50 000 |", "| Andre aksjer | 0 | 50 000 |");
    assert!(kjerne::aksjeposter_31_12(&uten, y).unwrap().is_empty(), "solgt i løpet av året: ingen aksjer 31.12");
}

#[test]
fn config_uten_formuesverdi_skrives_ikke_naar_selskapet_eier_aksjer() {
    let t = to_aar();
    let e = kjerne::skriv_config(t.path(), 2025, None, None).unwrap_err();
    assert!(e.contains("Fjordheim Teknologi AS"), "sier hvilke eierposter tallet gjelder: {e}");
}
