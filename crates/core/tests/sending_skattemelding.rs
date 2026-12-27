//! Skattemeldingen, produksjonsporten og tilstanden til hver innsending, mot opptak av svar.
//! Ingen test går ut på nettet. Svarene har formen fra Skatteetatens XSD-er og Wenches tester
//! (tests/test_send_validering_gate.py, test_skjoennsfastsetting.py), med syntetiske tall.

use std::fs;
use std::path::Path;

use base64::Engine;
use ekorn_core::kjerne::{self, Sendes, Sendestatus, Svarutfall};
use ekorn_core::sending::{maskinporten, skattemelding, tilstand, Foresporsel, Miljo, Svar, Transport};

mod felles;

const SELSKAP: &str = include_str!("../../../selskap.example.yaml");
const BANK: &str = include_str!("../../../bankeksport.example.csv");
const FNR: &str = "24847799354";
const ORG: &str = "123456789";
const EKTE_ORG: &str = "312345676";

/// Svar i rekkefølge. `None` er et mistet svar (ingen HTTP-status).
struct Opptak(Vec<Option<(u16, String)>>, Vec<Foresporsel>);

impl Opptak {
    fn ny(svar: Vec<Option<(u16, String)>>) -> Self {
        Opptak(svar, Vec::new())
    }
}

impl Transport for Opptak {
    fn send(&mut self, f: &Foresporsel) -> Result<Svar, String> {
        self.1.push(f.clone());
        assert!(!self.0.is_empty(), "uventet kall: {} {}", f.metode, f.url);
        match self.0.remove(0) {
            Some((status, kropp)) => Ok(Svar { status, kropp: kropp.into_bytes() }),
            None => Err("tidsavbrudd".into()),
        }
    }
}

/// Avtrykket eieren fikk da det ble vist hva som sendes.
fn sett(rot: &Path, hva: Sendes, miljo: Miljo) -> String {
    kjerne::kan_sendes(rot, 2025, hva, miljo).map(|f| f.avtrykk).unwrap_or_default()
}

fn ok(s: &str) -> Option<(u16, String)> {
    Some((200, s.to_string()))
}
fn status(n: u16, s: &str) -> Option<(u16, String)> {
    Some((n, s.to_string()))
}

const TOKEN: &str = r#"{"access_token":"hemmelig-token-xyz"}"#;
const ALTINN_TOKEN: &str = "\"hemmelig-altinn-token\"";

fn forhaandsutfylt(partsnummer: &str, skjoenn: bool) -> String {
    let sm = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><skattemelding xmlns="urn:no:skatteetaten:fastsetting:formueinntekt:skattemelding:upersonlig:ekstern:v5"><partsnummer>{partsnummer}</partsnummer><inntektsaar>2025</inntektsaar>{}</skattemelding>"#,
        if skjoenn { "<gjelderSkjoennsfastsetting>true</gjelderSkjoennsfastsetting>" } else { "" }
    );
    let b64 = base64::engine::general_purpose::STANDARD.encode(sm);
    // Skatteetaten bryter base64-teksten i linjer.
    let brutt: Vec<&str> = b64.as_bytes().chunks(76).map(|c| std::str::from_utf8(c).unwrap()).collect();
    format!(
        r#"<?xml version="1.0" ?><skattemeldingOgNaeringsspesifikasjonforespoerselResponse xmlns="no:skatteetaten:fastsetting:formueinntekt:skattemeldingognaeringsspesifikasjon:forespoersel:response:v2"><dokumenter><skattemeldingdokument><id>SKI:138:41694</id><encoding>utf-8</encoding><content>{}</content><type>skattemeldingUpersonligUtkast</type></skattemeldingdokument></dokumenter></skattemeldingOgNaeringsspesifikasjonforespoerselResponse>"#,
        brutt.join("\n                ")
    )
}

const VALIDERT_OK: &str = r#"<?xml version="1.0" encoding="UTF-8"?><skattemeldingOgNaeringsspesifikasjonResponse xmlns="no:skatteetaten:fastsetting:formueinntekt:skattemeldingognaeringsspesifikasjon:response:v2"><avvikEtterBeregning><avvik><avvikstype>manglerNaeringsopplysninger</avvikstype><sti>naeringsspesifikasjon</sti></avvik></avvikEtterBeregning><veiledningEtterKontroll><veiledning><veiledningstype>N_MANGLER_VERDI_BAK_AKSJENE</veiledningstype><hjelpetekst>Verdi bak aksjene mangler for 24847799354.</hjelpetekst></veiledning></veiledningEtterKontroll><resultatAvValidering>validertOK</resultatAvValidering></skattemeldingOgNaeringsspesifikasjonResponse>"#;

const VALIDERT_MED_FEIL: &str = r#"<?xml version="1.0" encoding="UTF-8"?><skattemeldingOgNaeringsspesifikasjonResponse xmlns="no:skatteetaten:fastsetting:formueinntekt:skattemeldingognaeringsspesifikasjon:response:v2"><avvikVedValidering><avvik><avvikstype>verdiAvvikerFraKodeliste</avvikstype><sti>naeringsspesifikasjon/resultatregnskap/driftskostnad/type</sti><oevrigInformasjon>7770</oevrigInformasjon></avvik></avvikVedValidering><resultatAvValidering>validertMedFeil</resultatAvValidering><aarsakTilValidertMedFeil>avvikISkattemelding</aarsakTilValidertMedFeil></skattemeldingOgNaeringsspesifikasjonResponse>"#;

const INSTANS: &str = r#"{"id":"50001234/9f1c2d3e-0000-4000-8000-000000000001","instanceOwner":{"partyId":"50001234","organisationNumber":"123456789"},"data":[{"id":"aa11bb22-0000-4000-8000-000000000002","dataType":"Skattemeldingsapp_v2"}]}"#;

fn svar_veiviser(rot: &Path, valg: &str, felt: &[(&str, &str)]) {
    let s = kjerne::veiviser_naa(rot, 2025).unwrap().neste.expect("et spørsmål venter");
    if let Svarutfall::Avvist(f) = felles::forbi_sjekklista(rot, 2025, kjerne::veiviser_svar(rot, 2025, &s, valg, felt).unwrap()) {
        panic!("avvist: {f}");
    }
}

fn aar_med(selskap: &str) -> tempfile::TempDir {
    let t = tempfile::tempdir().unwrap();
    let rot = t.path();
    fs::create_dir(rot.join("2025")).unwrap();
    fs::write(rot.join("selskap.yaml"), selskap).unwrap();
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

fn klart_aar() -> tempfile::TempDir {
    aar_med(SELSKAP)
}

/// Et selskap uten eksempeldataene, som kan sendes i produksjon.
fn ekte_selskap() -> String {
    SELSKAP.replace("Eksempel Holding AS", "Ekornet Holding AS").replace(&format!("\"{ORG}\""), &format!("\"{EKTE_ORG}\"")).replace("Kari Nordmann", "Siri Testesen").replace("Eksempelgata 1", "Testveien 3")
        // Født i 1860: gyldig, men ikke et testnummer og ikke en levende person.
        .replace(FNR, "01016050012")
}

fn klient() -> maskinporten::Klientdata {
    maskinporten::Klientdata { klient_id: "k".into(), kid: "kid".into(), privat_pem: maskinporten::ny_noekkel(2048).unwrap().privat_pem }
}

/// Hele flyten til og med opplastingen, med `siste` som svar på «process/next».
fn flyt(siste: Option<(u16, String)>) -> Vec<Option<(u16, String)>> {
    vec![ok(TOKEN), ok(&forhaandsutfylt("3001212933", false)), ok(VALIDERT_OK), ok(ALTINN_TOKEN), status(201, INSTANS), ok("{}"), status(201, r#"{"id":"cc33"}"#), siste]
}

fn innsending(rot: &Path) -> std::path::PathBuf {
    rot.join("2025/innsending")
}

fn logg(rot: &Path) -> String {
    fs::read_to_string(rot.join("logg/ekorn.jsonl")).unwrap_or_default()
}

fn hode<'a>(f: &'a Foresporsel, navn: &str) -> Option<&'a str> {
    f.hoder.iter().find(|(n, _)| n == navn).map(|(_, v)| v.as_str())
}

// --- Lesing av svarene ----------------------------------------------------------------

#[test]
fn forhaandsutfylt_gir_partsnummer_og_dokument_id_ogsaa_med_linjebrutt_base64() {
    let f = skattemelding::les_forhaandsutfylt(forhaandsutfylt("3001212933", false).as_bytes()).unwrap();
    assert_eq!((f.partsnummer, f.dokument_id.as_deref(), f.skjoennsfastsatt), (3001212933, Some("SKI:138:41694"), false));
    assert!(skattemelding::les_forhaandsutfylt(forhaandsutfylt("3001212933", true).as_bytes()).unwrap().skjoennsfastsatt);
    // Uten innpakning leses svaret som selve skattemeldingen, uten dokument-id (som Wenche).
    let raa = r#"<skattemelding xmlns="urn:x:v4"><partsnummer>42</partsnummer></skattemelding>"#;
    assert_eq!(skattemelding::les_forhaandsutfylt(raa.as_bytes()).unwrap().dokument_id, None);
    assert!(skattemelding::les_forhaandsutfylt(b"<skattemelding/>").is_none());
    assert!(skattemelding::les_forhaandsutfylt(b"ikke xml").is_none());
}

#[test]
fn valideringen_vises_med_koder_og_forklaring_uten_foedselsnummer() {
    let v = skattemelding::les_validering(VALIDERT_MED_FEIL.as_bytes()).unwrap();
    assert!(!v.godkjent());
    let t = v.linjer(2025).join("\n");
    assert!(t.contains("validertMedFeil") && t.contains("avvikISkattemelding") && t.contains("verdiAvvikerFraKodeliste: 7770") && t.contains("kodeliste"), "{t}");
    let v = skattemelding::les_validering(VALIDERT_OK.as_bytes()).unwrap();
    assert!(v.godkjent());
    let t = v.linjer(2025).join("\n");
    assert!(t.contains("validertOK") && t.contains("manglerNaeringsopplysninger") && t.contains("N_MANGLER_VERDI_BAK_AKSJENE"), "{t}");
    assert!(!t.contains(FNR), "{t}");
    assert!(skattemelding::les_validering(b"<html>502 Bad Gateway</html>").is_none());
}

// --- Skattemeldingen i testmiljøet ----------------------------------------------------

#[test]
fn skattemeldingen_hentes_valideres_og_lastes_opp_slik_wenche_gjoer() {
    let t = klart_aar();
    let rot = t.path();
    let v = kjerne::kan_sendes(rot, 2025, Sendes::Skattemelding, Miljo::Test).unwrap();
    assert_eq!(v.bekreftelse, "send");
    assert!(v.advarsel.is_none());
    let vist = v.linjer.join("\n");
    assert!(vist.contains("testmiljøet til Skatteetaten") && vist.contains("BankID") && vist.contains("Beregnet skatt"), "{vist}");

    let mut o = Opptak::ny(flyt(ok("{}")));
    let k = kjerne::send(rot, 2025, Sendes::Skattemelding, "send", &sett(rot, Sendes::Skattemelding, Miljo::Test), &klient(), Miljo::Test, &mut o).unwrap();
    assert!(k.avvik.is_empty(), "{:?}", k.avvik);
    let r = &o.1;
    let urler: Vec<(&str, &str)> = r.iter().map(|f| (f.metode.as_str(), f.url.as_str())).collect();
    let app = "https://skd.apps.tt02.altinn.no/skd/formueinntekt-skattemelding-v2/instances";
    let id = "50001234/9f1c2d3e-0000-4000-8000-000000000001";
    assert_eq!(
        urler,
        vec![
            ("POST", "https://test.maskinporten.no/token"),
            ("GET", "https://api-test.sits.no/api/skattemelding/v2/2025/123456789"),
            ("POST", "https://api-test.sits.no/api/skattemelding/v2/valider/2025/123456789"),
            ("GET", "https://platform.tt02.altinn.no/authentication/api/v1/exchange/maskinporten"),
            ("POST", app),
            ("PUT", &*format!("{app}/{id}/data/aa11bb22-0000-4000-8000-000000000002")),
            ("POST", &*format!("{app}/{id}/data?dataType=skattemeldingOgNaeringsspesifikasjon")),
            ("PUT", &*format!("{app}/{id}/process/next")),
        ]
    );
    // Systembruker-token for selskapet, med begge tilgangene, slik Wenche ber om det.
    let jwt = String::from_utf8_lossy(&r[0].kropp).split("assertion=").nth(1).unwrap().to_string();
    let krav: serde_json::Value = serde_json::from_slice(&base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(jwt.split('.').nth(1).unwrap()).unwrap()).unwrap();
    assert_eq!(krav["scope"], "skatteetaten:formueinntekt/skattemelding altinn:instances.read altinn:instances.write");
    assert_eq!(krav["authorization_details"][0]["systemuser_org"]["ID"], "0192:123456789");
    // Skatteetaten får Maskinporten-tokenet og XML, Altinn sitt eget token.
    assert_eq!(hode(&r[1], "Authorization"), Some("Bearer hemmelig-token-xyz"));
    assert_eq!((hode(&r[2], "Accept"), hode(&r[2], "Content-Type")), (Some("application/xml"), Some("application/xml")));
    assert_eq!(hode(&r[4], "Authorization"), Some("Bearer hemmelig-altinn-token"));
    assert_eq!(String::from_utf8_lossy(&r[5].kropp), r#"{"inntektsaar":2025}"#);
    assert_eq!((hode(&r[6], "Content-Type"), hode(&r[6], "Content-Disposition")), (Some("text/xml"), Some("attachment; filename=skattemelding.xml")));
    // Det som valideres er det som lastes opp: konvolutten med partsnummer og dokument-id.
    assert_eq!(r[2].kropp, r[6].kropp);
    let konvolutt = String::from_utf8(r[6].kropp.clone()).unwrap();
    assert!(konvolutt.contains("<dokumentidentifikator>SKI:138:41694</dokumentidentifikator>") && konvolutt.contains("<innsendingsformaal>egenfastsetting</innsendingsformaal>"), "{konvolutt}");
    let innhold = konvolutt.split("<content>").nth(1).unwrap().split("</content>").next().unwrap();
    assert!(String::from_utf8(base64::engine::general_purpose::STANDARD.decode(innhold).unwrap()).unwrap().contains("3001212933"));

    let tekst = k.linjer.join("\n");
    assert!(tekst.contains("validertOK") && tekst.contains("manglerNaeringsopplysninger") && tekst.contains("«Send inn»") && tekst.contains("https://af.tt02.altinn.no/inbox") && tekst.contains("TESTMILJØ"), "{tekst}");
    assert!(!tekst.contains("hemmelig") && !tekst.contains(FNR), "{tekst}");
    let kv = fs::read_to_string(innsending(rot).join("kvittering_skattemelding.json")).unwrap();
    assert!(kv.contains("\"hva\": \"skattemelding\"") && kv.contains("konvolutt_sha256") && kv.contains("config.yaml") && !kv.contains(FNR) && !kv.contains("hemmelig"), "{kv}");
    assert_eq!(kjerne::sendestatus(rot, 2025, Sendes::Skattemelding), Sendestatus::Sendt);
    assert!(!innsending(rot).join(tilstand::SENDELAAS).exists(), "låsen slippes");
    let l = logg(rot);
    assert!(l.contains("\"kommando\":\"send\"") && l.contains("Innsending av skattemelding") && !l.contains("hemmelig") && !l.contains(FNR), "{l}");
}

#[test]
fn avvist_ved_validering_sender_ingenting_til_altinn() {
    let t = klart_aar();
    let rot = t.path();
    let mut o = Opptak::ny(vec![ok(TOKEN), ok(&forhaandsutfylt("3001212933", false)), ok(VALIDERT_MED_FEIL)]);
    let k = kjerne::send(rot, 2025, Sendes::Skattemelding, "send", &sett(rot, Sendes::Skattemelding, Miljo::Test), &klient(), Miljo::Test, &mut o).unwrap();
    assert_eq!(o.1.len(), 3, "ingen kall mot Altinn");
    let a = k.avvik.join("\n");
    assert!(a.contains("verdiAvvikerFraKodeliste") && a.contains("Ingenting er sendt inn"), "{a}");
    assert!(!a.contains("<?xml") && !a.contains("resultatAvValidering>"), "aldri svarkroppen: {a}");
    assert!(!innsending(rot).join("kvittering_skattemelding.json").exists());
    assert_eq!(kjerne::sendestatus(rot, 2025, Sendes::Skattemelding), Sendestatus::IkkeSendt);
    assert!(logg(rot).contains("\"utfall\":\"avvik\""));
}

#[test]
fn hver_feil_sier_hva_som_er_og_ikke_er_levert() {
    let fh = forhaandsutfylt("3001212933", false);
    type Tilfelle = (Vec<Option<(u16, String)>>, &'static [&'static str]);
    let tilfeller: Vec<Tilfelle> = vec![
        (vec![status(401, r#"{"error":"invalid_grant"}"#)], &["Maskinporten", "Ingenting er sendt"]),
        (vec![ok(TOKEN), status(401, "")], &["HTTP 401", "Ingenting er sendt inn"]),
        (vec![ok(TOKEN), ok(r#"<skattemeldingOgNaeringsspesifikasjonforespoerselResponse xmlns="x"><dokumenter/></skattemeldingOgNaeringsspesifikasjonforespoerselResponse>"#)], &["mangler-partsnummer", "ikke klargjort"]),
        (vec![ok(TOKEN), None], &["fikk ikke svar", "Ingenting er sendt inn"]),
        (vec![ok(TOKEN), ok(&fh), status(503, "")], &["HTTP 503", "Feilen ligger hos mottakeren", "lagrer ingenting"]),
        (vec![ok(TOKEN), ok(&fh), ok("<html/>")], &["ukjent-svar", "Ingenting er sendt inn"]),
        (vec![ok(TOKEN), ok(&fh), ok(VALIDERT_OK), ok(ALTINN_TOKEN), status(403, r#"{"title":"Forbidden"}"#)], &["HTTP 403", "mangler tilgang", "Ingenting er lastet opp"]),
        (vec![ok(TOKEN), ok(&fh), ok(VALIDERT_OK), ok(ALTINN_TOKEN), status(201, r#"{"data":[]}"#)], &["mangler-id", "Ingenting er lastet opp"]),
        (vec![ok(TOKEN), ok(&fh), ok(VALIDERT_OK), ok(ALTINN_TOKEN), status(201, r#"{"id":"1/2","data":[]}"#)], &["Skattemeldingsapp_v2", "ikke levert"]),
        (vec![ok(TOKEN), ok(&fh), ok(VALIDERT_OK), ok(ALTINN_TOKEN), status(201, INSTANS), ok("{}"), status(500, "")], &["HTTP 500", "uferdig", "ikke levert"]),
        // Nettverket faller ut midt i flyten: opplastingen er ikke siste kall, så ingenting er levert.
        (vec![ok(TOKEN), ok(&fh), ok(VALIDERT_OK), ok(ALTINN_TOKEN), status(201, INSTANS), ok("{}"), None], &["fikk ikke svar", "ikke levert"]),
        (flyt(status(409, r#"{"title":"Conflict"}"#)), &["HTTP 409", "ikke klargjort for bekreftelse", "ikke levert"]),
    ];
    for (svar, maa_ha) in tilfeller {
        let t = klart_aar();
        let rot = t.path();
        let antall = svar.len();
        let mut o = Opptak::ny(svar);
        let k = kjerne::send(rot, 2025, Sendes::Skattemelding, "send", &sett(rot, Sendes::Skattemelding, Miljo::Test), &klient(), Miljo::Test, &mut o).unwrap();
        assert_eq!(o.1.len(), antall);
        let a = k.avvik.join("\n");
        for m in maa_ha {
            assert!(a.contains(m), "mangler «{m}» i: {a}");
        }
        assert!(!a.contains("hemmelig") && !a.contains(FNR), "{a}");
        assert!(!innsending(rot).join("kvittering_skattemelding.json").exists(), "{a}");
        assert!(!innsending(rot).join("usikker_skattemelding.json").exists(), "{a}");
        assert_eq!(kjerne::sendestatus(rot, 2025, Sendes::Skattemelding), Sendestatus::IkkeSendt);
    }
}

#[test]
fn skjoennsfastsatt_skattemelding_sendes_ikke_som_klage_herfra() {
    let t = klart_aar();
    let rot = t.path();
    let mut o = Opptak::ny(vec![ok(TOKEN), ok(&forhaandsutfylt("3001212933", true))]);
    let k = kjerne::send(rot, 2025, Sendes::Skattemelding, "send", &sett(rot, Sendes::Skattemelding, Miljo::Test), &klient(), Miljo::Test, &mut o).unwrap();
    assert_eq!(o.1.len(), 2, "ingen validering eller opplasting");
    assert!(k.avvik.join(" ").contains("skjønnsfastsatt") && k.avvik.join(" ").contains("Ingenting er sendt inn"), "{:?}", k.avvik);
}

// --- Punkt 3: mistet svar på siste kall --------------------------------------------------

#[test]
fn mistet_svar_paa_siste_kall_er_usikkert_og_eieren_avklarer() {
    let t = klart_aar();
    let rot = t.path();
    let mut o = Opptak::ny(flyt(None));
    let k = kjerne::send(rot, 2025, Sendes::Skattemelding, "send", &sett(rot, Sendes::Skattemelding, Miljo::Test), &klient(), Miljo::Test, &mut o).unwrap();
    let a = k.avvik.join("\n");
    assert!(a.contains("kan ha kommet fram") && a.contains("https://af.tt02.altinn.no/inbox") && a.contains("--funnet"), "{a}");
    assert!(!a.contains("ikke levert"), "sier aldri «ikke levert» når det kan ha kommet fram: {a}");
    assert!(innsending(rot).join("usikker_skattemelding.json").exists());
    assert!(!innsending(rot).join("kvittering_skattemelding.json").exists());
    assert_eq!(kjerne::sendestatus(rot, 2025, Sendes::Skattemelding), Sendestatus::Usikker);
    // Eieren fant den i Altinn: kvitteringen skrives, med grunnlaget som ble sendt.
    let k = kjerne::avklar_usikker(rot, 2025, Sendes::Skattemelding, true).unwrap();
    assert_eq!(k.filer.len(), 1);
    assert_eq!(kjerne::sendestatus(rot, 2025, Sendes::Skattemelding), Sendestatus::Sendt);
    assert!(kjerne::avklar_usikker(rot, 2025, Sendes::Skattemelding, true).is_err(), "ikke usikker lenger");
}

#[test]
fn mistet_svar_paa_bekreftelsen_av_rf1086_er_usikkert_og_ikke_funnet_fjerner_merket() {
    let t = klart_aar();
    let rot = t.path();
    let mut o = Opptak::ny(vec![ok(TOKEN), ok(r#"{"hovedskjemaid":"h1"}"#), ok(""), None]);
    let k = kjerne::send(rot, 2025, Sendes::Aksjonaerregister, "send", &sett(rot, Sendes::Aksjonaerregister, Miljo::Test), &klient(), Miljo::Test, &mut o).unwrap();
    assert!(k.avvik.join(" ").contains("kan ha kommet fram") && !k.avvik.join(" ").contains("ikke bekreftet og regnes ikke som levert"), "{:?}", k.avvik);
    assert_eq!(kjerne::sendestatus(rot, 2025, Sendes::Aksjonaerregister), Sendestatus::Usikker);
    let k = kjerne::avklar_usikker(rot, 2025, Sendes::Aksjonaerregister, false).unwrap();
    assert!(k.filer.is_empty() && k.linjer[0].contains("kan sendes på nytt"), "{:?}", k.linjer);
    assert_eq!(kjerne::sendestatus(rot, 2025, Sendes::Aksjonaerregister), Sendestatus::IkkeSendt);
    // Mistet svar på et tidligere kall: ingenting er levert, og det står.
    let mut o = Opptak::ny(vec![ok(TOKEN), None]);
    let k = kjerne::send(rot, 2025, Sendes::Aksjonaerregister, "send", &sett(rot, Sendes::Aksjonaerregister, Miljo::Test), &klient(), Miljo::Test, &mut o).unwrap();
    assert!(k.avvik.join(" ").contains("Ingenting er levert"), "{:?}", k.avvik);
    assert_eq!(kjerne::sendestatus(rot, 2025, Sendes::Aksjonaerregister), Sendestatus::IkkeSendt);
}

/// En feil hos mottakeren (HTTP 5xx) eller et svar Ekorn ikke kan lese, sier ikke om det siste
/// kallet ble utført. Et klart nei (HTTP 4xx) gjør det.
#[test]
fn et_uklart_svar_paa_siste_kall_er_ogsaa_usikkert() {
    let rf1086 = |siste| vec![ok(TOKEN), ok(r#"{"hovedskjemaid":"h1"}"#), ok(""), siste];
    let forsoek = |hva: Sendes, svar: Vec<Option<(u16, String)>>| {
        let t = klart_aar();
        let rot = t.path();
        let k = kjerne::send(rot, 2025, hva, "send", &sett(rot, hva, Miljo::Test), &klient(), Miljo::Test, &mut Opptak::ny(svar)).unwrap();
        (k.avvik.join(" "), kjerne::sendestatus(rot, 2025, hva))
    };
    for (hva, svar) in [
        (Sendes::Skattemelding, flyt(status(500, ""))),
        (Sendes::Skattemelding, flyt(status(504, "<html>Gateway Timeout</html>"))),
        (Sendes::Aksjonaerregister, rf1086(status(503, ""))),
        (Sendes::Aksjonaerregister, rf1086(ok("<html>OK</html>"))),
    ] {
        let (avvik, s) = forsoek(hva, svar);
        assert!(avvik.contains("kan ha kommet fram") && avvik.contains("--ikke-funnet") && !avvik.contains("ikke levert") && !avvik.contains("ikke som levert") && !avvik.contains("Send på nytt"), "{avvik}");
        assert_eq!(s, Sendestatus::Usikker, "{avvik}");
    }
    for (hva, svar) in [(Sendes::Skattemelding, flyt(status(403, ""))), (Sendes::Aksjonaerregister, rf1086(status(400, "")))] {
        let (avvik, s) = forsoek(hva, svar);
        assert!(!avvik.contains("kan ha kommet fram"), "{avvik}");
        assert_eq!(s, Sendestatus::IkkeSendt, "{avvik}");
    }
}

/// Uten dette kunne et nytt forsøk som ikke kom fram, få Ekorn til å glemme det første, som
/// kanskje gjorde det (funnet av TLC i tla/Innsending.tla).
#[test]
fn et_usikkert_dokument_sendes_ikke_paa_nytt_foer_eieren_har_sett_etter() {
    let t = klart_aar();
    let rot = t.path();
    for hva in [Sendes::Skattemelding, Sendes::Aksjonaerregister] {
        let foer = sett(rot, hva, Miljo::Test);
        tilstand::skriv_usikker(&innsending(rot), hva.navn(), 2025, "test", &Default::default(), "prøve").unwrap();
        let e = kjerne::kan_sendes(rot, 2025, hva, Miljo::Test).unwrap_err();
        assert!(e.contains("--funnet") && e.contains("Ingenting er sendt") && e.contains(hva.navn()), "{e}");
        let mut o = Opptak::ny(Vec::new());
        assert!(kjerne::send(rot, 2025, hva, "send", &foer, &klient(), Miljo::Test, &mut o).is_err());
        assert!(o.1.is_empty());
        kjerne::avklar_usikker(rot, 2025, hva, false).unwrap();
        assert!(kjerne::kan_sendes(rot, 2025, hva, Miljo::Test).is_ok());
    }
}

#[test]
fn en_skattemelding_til_sier_fra_om_den_som_kan_vente_i_altinn() {
    let t = klart_aar();
    let rot = t.path();
    let linjer = |rot: &Path| kjerne::kan_sendes(rot, 2025, Sendes::Skattemelding, Miljo::Test).unwrap().linjer.join("\n");
    assert!(!linjer(rot).contains("fra før"));
    kjerne::send(rot, 2025, Sendes::Skattemelding, "send", &sett(rot, Sendes::Skattemelding, Miljo::Test), &klient(), Miljo::Test, &mut Opptak::ny(flyt(ok("{}")))).unwrap();
    let l = linjer(rot);
    assert!(l.contains("fra før") && l.contains("Send inn"), "{l}");
}

// --- Punkt 1 og 2: én innsending om gangen, og låsen ---------------------------------------

#[test]
fn en_innsending_om_gangen_og_laas_venter() {
    let t = klart_aar();
    let rot = t.path();
    let naa = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    let laas = innsending(rot).join(tilstand::SENDELAAS);
    fs::write(&laas, format!(r#"{{"hva":"aksjonaerregister","miljo":"test","tid":"2026-12-19T08:00:00Z","startet":{naa},"grunnlag":{{}}}}"#)).unwrap();
    assert_eq!(kjerne::sendestatus(rot, 2025, Sendes::Aksjonaerregister), Sendestatus::Sender);
    let mut o = Opptak::ny(Vec::new());
    let e = kjerne::send(rot, 2025, Sendes::Skattemelding, "send", &sett(rot, Sendes::Skattemelding, Miljo::Test), &klient(), Miljo::Test, &mut o).unwrap_err();
    assert!(e.contains("pågår") && e.contains("aksjonaerregister"), "{e}");
    assert!(kjerne::kan_sendes(rot, 2025, Sendes::Aksjonaerregister, Miljo::Test).is_err());
    assert!(o.1.is_empty());
    let e = ekorn_core::laas::laas(rot, 2025, "2026-12-19").unwrap_err();
    assert!(e.contains("innsending") && e.contains("pågår"), "{e}");
    assert!(!ekorn_core::laas::er_laast(rot, 2025));
    assert!(laas.exists(), "en annens lås fjernes ikke");
    assert!(logg(rot).contains("pågår"), "også et nektet forsøk står i loggen");
}

#[test]
fn en_laas_etter_et_avbrutt_forsoek_blir_usikker() {
    let t = klart_aar();
    let rot = t.path();
    let laas = innsending(rot).join(tilstand::SENDELAAS);
    fs::write(&laas, r#"{"hva":"skattemelding","miljo":"test","tid":"2026-12-18T08:00:00Z","startet":1,"grunnlag":{"config.yaml":"abc"}}"#).unwrap();
    assert_eq!(kjerne::sendestatus(rot, 2025, Sendes::Skattemelding), Sendestatus::Usikker);
    let mut o = Opptak::ny(Vec::new());
    let e = kjerne::send(rot, 2025, Sendes::Skattemelding, "send", &sett(rot, Sendes::Skattemelding, Miljo::Test), &klient(), Miljo::Test, &mut o).unwrap_err();
    assert!(e.contains("--funnet") && o.1.is_empty(), "{e}");
    // Et annet dokument sendes heller ikke uten at eieren får vite om det avbrutte forsøket.
    let e = kjerne::send(rot, 2025, Sendes::Aksjonaerregister, "send", &sett(rot, Sendes::Aksjonaerregister, Miljo::Test), &klient(), Miljo::Test, &mut o).unwrap_err();
    assert!(e.contains("avbrutt") && e.contains("skattemelding") && e.contains("--funnet"), "{e}");
    assert!(o.1.is_empty() && !laas.exists());
    assert_eq!(kjerne::sendestatus(rot, 2025, Sendes::Skattemelding), Sendestatus::Usikker);
}

/// Eieren svarer én gang, også når `.sender` fortsatt ligger etter det avbrutte forsøket.
#[test]
fn et_avbrutt_forsoek_avklares_med_ett_svar() {
    let t = klart_aar();
    let rot = t.path();
    let laas = innsending(rot).join(tilstand::SENDELAAS);
    fs::write(&laas, r#"{"hva":"skattemelding","miljo":"test","tid":"2026-12-18T08:00:00Z","startet":1,"grunnlag":{"config.yaml":"abc"}}"#).unwrap();
    let k = kjerne::avklar_usikker(rot, 2025, Sendes::Skattemelding, true).unwrap();
    assert!(k.filer.len() == 1 && !laas.exists() && !innsending(rot).join("usikker_skattemelding.json").exists());
    assert_eq!(kjerne::sendestatus(rot, 2025, Sendes::Skattemelding), Sendestatus::SendtMenEndret);
}

#[test]
fn et_laast_aar_sendes_ikke_og_faar_ingen_nye_filer() {
    let t = klart_aar();
    let rot = t.path();
    ekorn_core::laas::laas(rot, 2025, "2026-12-19").expect("året kan låses");
    let foer = ekorn_core::laas::filer_i_aar(&rot.join("2025")).unwrap();
    for hva in [Sendes::Skattemelding, Sendes::Aksjonaerregister] {
        let mut o = Opptak::ny(Vec::new());
        let e = kjerne::send(rot, 2025, hva, "send", &sett(rot, hva, Miljo::Test), &klient(), Miljo::Test, &mut o).unwrap_err();
        assert!(e.contains("låst"), "{e}");
        assert!(o.1.is_empty());
    }
    assert!(kjerne::avklar_usikker(rot, 2025, Sendes::Skattemelding, true).is_err());
    assert_eq!(ekorn_core::laas::filer_i_aar(&rot.join("2025")).unwrap(), foer);
    assert!(ekorn_core::laas::kontroller(rot, false).0.is_empty());
}

// --- Punkt 4, 5 og 6: kvitteringene ----------------------------------------------------

#[test]
fn et_nytt_forsoek_som_feiler_roerer_ikke_kvitteringen_og_endrede_filer_vises() {
    let t = klart_aar();
    let rot = t.path();
    let mut o = Opptak::ny(vec![ok(TOKEN), ok(r#"{"hovedskjemaid":"h1"}"#), ok(""), ok(r#"{"forsendelseId":"f-1"}"#)]);
    assert!(kjerne::send(rot, 2025, Sendes::Aksjonaerregister, "send", &sett(rot, Sendes::Aksjonaerregister, Miljo::Test), &klient(), Miljo::Test, &mut o).unwrap().avvik.is_empty());
    let fil = innsending(rot).join("kvittering_aksjonaerregister.json");
    let kvittering = fs::read(&fil).unwrap();
    assert_eq!(kjerne::sendestatus(rot, 2025, Sendes::Aksjonaerregister), Sendestatus::Sendt);
    for svar in [vec![ok(TOKEN), status(400, r#"{"kode":"AKSJ-012"}"#)], vec![ok(TOKEN), ok(r#"{"hovedskjemaid":"h1"}"#), None], vec![ok(TOKEN), ok(r#"{"hovedskjemaid":"h1"}"#), ok(""), None]] {
        let mut o = Opptak::ny(svar);
        let k = kjerne::send(rot, 2025, Sendes::Aksjonaerregister, "send", &sett(rot, Sendes::Aksjonaerregister, Miljo::Test), &klient(), Miljo::Test, &mut o).unwrap();
        assert!(!k.avvik.is_empty());
        assert_eq!(fs::read(&fil).unwrap(), kvittering, "kvitteringen står");
    }
    let _ = kjerne::avklar_usikker(rot, 2025, Sendes::Aksjonaerregister, false);
    assert_eq!(kjerne::sendestatus(rot, 2025, Sendes::Aksjonaerregister), Sendestatus::Sendt);
    // Filene lages på nytt fra et annet grunnlag: kvitteringen gjelder ikke lenger det som ligger der.
    let under = innsending(rot).join("aksjonaerregister_2025_123456789_underskjema_1.xml");
    let mut x = fs::read_to_string(&under).unwrap();
    x.push(' ');
    fs::write(&under, x).unwrap();
    assert_eq!(kjerne::sendestatus(rot, 2025, Sendes::Aksjonaerregister), Sendestatus::SendtMenEndret);
    assert_eq!(Sendestatus::SendtMenEndret.navn(), "sendt_men_endret");
}

#[test]
fn aarsregnskapet_sendes_ikke_paa_nytt_naar_det_kan_ligge_til_signering() {
    for (fil, sier) in [("kvittering_aarsregnskap.json", "to til signering"), ("usikker_aarsregnskap.json", "--ikke-funnet")] {
        let t = klart_aar();
        let rot = t.path();
        fs::write(innsending(rot).join(fil), r#"{"hva":"aarsregnskap","miljo":"test","tid":"2026-12-18T08:00:00Z","grunnlag":{}}"#).unwrap();
        let mut o = Opptak::ny(Vec::new());
        let e = kjerne::send(rot, 2025, Sendes::Aarsregnskap, "send", &sett(rot, Sendes::Aarsregnskap, Miljo::Test), &klient(), Miljo::Test, &mut o).unwrap_err();
        assert!(e.contains(sier) && e.contains("Ingenting er sendt"), "{e}");
        assert!(o.1.is_empty());
    }
}

// --- Punkt 7: produksjon bare gjennom porten -------------------------------------------

fn legg_ved_paakrevde(rot: &Path) {
    let rader = kjerne::bilag(rot, 2025).unwrap();
    for r in rader.iter().filter(|r| r.krav.paakrevd && r.filer.is_empty()) {
        let fil = rot.join(format!("bilag_{}.pdf", r.nr));
        fs::write(&fil, format!("%PDF-1.4 syntetisk bilag {}", r.nr)).unwrap();
        kjerne::legg_ved_bilag(rot, 2025, &r.nr.to_string(), &fil).unwrap();
    }
}

#[test]
fn produksjon_krever_et_aar_uten_avvik_og_selskapets_egne_opplysninger() {
    let t = klart_aar();
    let e = kjerne::kan_sendes(t.path(), 2025, Sendes::Skattemelding, Miljo::Prod).unwrap_err();
    assert!(e.contains("produksjon") && e.contains("eksempeldata") && e.contains("Ingenting er sendt"), "{e}");
    let mut o = Opptak::ny(Vec::new());
    assert!(kjerne::send(t.path(), 2025, Sendes::Aksjonaerregister, ORG, &sett(t.path(), Sendes::Aksjonaerregister, Miljo::Prod), &klient(), Miljo::Prod, &mut o).is_err());
    assert!(o.1.is_empty());
    // Påkrevde bilag som mangler stenger også, selv med ekte selskap. Testmiljøet slipper.
    let t = aar_med(&ekte_selskap());
    let e = kjerne::kan_sendes(t.path(), 2025, Sendes::Skattemelding, Miljo::Prod).unwrap_err();
    assert!(e.contains("påkrevde bilag mangler") && e.contains("ekorn bilag 2025"), "{e}");
    assert!(kjerne::kan_sendes(t.path(), 2025, Sendes::Skattemelding, Miljo::Test).is_ok());
    // Et avvik i året stenger: her et bilag som er endret etter at det ble lagt ved.
    legg_ved_paakrevde(t.path());
    let bilag = fs::read_dir(t.path().join("2025/bilag")).unwrap().flatten().next().unwrap().path();
    fs::write(&bilag, "endret").unwrap();
    let e = kjerne::kan_sendes(t.path(), 2025, Sendes::Skattemelding, Miljo::Prod).unwrap_err();
    assert!(e.contains("produksjon") && !e.contains("påkrevde bilag mangler"), "{e}");
}

#[test]
fn produksjon_bekreftes_med_org_nummeret_etter_en_tydelig_advarsel() {
    let t = aar_med(&ekte_selskap());
    let rot = t.path();
    legg_ved_paakrevde(rot);
    let v = kjerne::kan_sendes(rot, 2025, Sendes::Skattemelding, Miljo::Prod).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(v.bekreftelse, EKTE_ORG);
    assert!(v.advarsel.as_deref().is_some_and(|a| a.contains("EKTE INNSENDINGEN") && a.contains("kan ikke tas tilbake")), "{:?}", v.advarsel);
    assert!(v.spoersmaal.contains(EKTE_ORG) && v.linjer[0].contains("på ordentlig"), "{v:?}");
    // «send» er ikke nok i produksjon.
    let mut o = Opptak::ny(Vec::new());
    let k = kjerne::send(rot, 2025, Sendes::Skattemelding, "send", &sett(rot, Sendes::Skattemelding, Miljo::Prod), &klient(), Miljo::Prod, &mut o).unwrap();
    assert!(o.1.is_empty() && k.linjer.join(" ").contains("ikke selskapets organisasjonsnummer") && k.linjer.join(" ").contains("Ingenting er sendt"), "{:?}", k.linjer);
    // Org.nr. skrevet med mellomrom godtas.
    let mut svar = flyt(ok("{}"));
    svar[1] = ok(&forhaandsutfylt("3001212933", false));
    let mut o = Opptak::ny(svar);
    let k = kjerne::send(rot, 2025, Sendes::Skattemelding, "312 345 676", &sett(rot, Sendes::Skattemelding, Miljo::Prod), &klient(), Miljo::Prod, &mut o).unwrap();
    assert!(k.avvik.is_empty(), "{:?}", k.avvik);
    assert!(o.1[0].url == "https://maskinporten.no/token" && o.1[1].url.starts_with("https://api.skatteetaten.no/api/skattemelding/v2/2025/312345676") && o.1[4].url.starts_with("https://skd.apps.altinn.no/skd/formueinntekt-skattemelding-v2/"), "{}", o.1[4].url);
    assert!(k.linjer.join("\n").contains("PRODUKSJON") && !k.linjer.join("\n").contains("TESTMILJØ"));
    assert!(fs::read_to_string(innsending(rot).join("kvittering_skattemelding.json")).unwrap().contains("\"miljo\": \"produksjon\""));
    let l = logg(rot);
    assert!(l.matches("\"kommando\":\"send\"").count() >= 2 && !l.contains(FNR) && !l.contains("hemmelig"), "{l}");
}

/// På engelsk står det samme, og filene og kvitteringens nøkler er de samme.
#[test]
fn paa_engelsk_er_flyten_den_samme() {
    use ekorn_core::sprak::{self, Sprak};
    let t = klart_aar();
    let rot = t.path();
    let mut o = Opptak::ny(flyt(ok("{}")));
    let k = sprak::med(Sprak::En, || kjerne::send(rot, 2025, Sendes::Skattemelding, "send", &sett(rot, Sendes::Skattemelding, Miljo::Test), &klient(), Miljo::Test, &mut o).unwrap());
    assert!(k.avvik.is_empty(), "{:?}", k.avvik);
    assert!(k.linjer.join("\n").contains("BankID"), "{:?}", k.linjer);
    let kv: serde_json::Value = serde_json::from_str(&fs::read_to_string(innsending(rot).join("kvittering_skattemelding.json")).unwrap()).unwrap();
    assert!(kv["svar"].as_array().unwrap().iter().any(|s| s.as_str().unwrap().contains("«Send inn»")), "kvitteringen er på bokmål: {kv}");
}

#[test]
fn et_mistet_svar_paa_siste_steg_ber_aldri_om_aa_sende_paa_nytt() {
    use ekorn_core::sending::{Foresporsel, Klient, Miljo, Svar, Transport};
    struct Borte;
    impl Transport for Borte {
        fn send(&mut self, _: &Foresporsel) -> Result<Svar, String> { Err("borte".into()) }
    }
    let mut t = Borte;
    let mut k = Klient::ny(&mut t, Miljo::Test);
    for url in ["https://x/a/process/next", "https://x/1/bekreft?antall_underskjema=1"] {
        let f = Foresporsel { metode: "PUT".into(), url: url.into(), hoder: Vec::new(), kropp: Vec::new() };
        let e = k.kall("Altinn", "siste", f, &|_, _| "Send på nytt.".into()).err().unwrap();
        let m = e.melding();
        assert!(m.contains("kan ha kommet fram") && !m.to_lowercase().contains("send på nytt"), "{m}");
    }
    let f = Foresporsel { metode: "POST".into(), url: "https://x/1086H".into(), hoder: Vec::new(), kropp: Vec::new() };
    assert!(k.kall("Skatteetaten", "første", f, &|_, _| "Ingenting er levert.".into()).err().unwrap().melding().contains("Ingenting er levert"));
}
