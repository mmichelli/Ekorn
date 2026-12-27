//! En hel økt med hjelpeprogrammet, slik en app på Mac eller Windows ville hatt den: en
//! tom mappe, selskapet, veiviseren, protokollen, filene, Maskinporten og sendingen til
//! testmiljøet. Sendingen går gjennom den falske transporten: ingenting forlater maskinen.
//! Alt ligger i en midlertidig mappe, også look.json, nøklene og lagringen.

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::sync::Arc;

use ekorn_core::sending::falsk::Falsk;
use serde_json::{json, Value};

const SELSKAP: &str = include_str!("../../../selskap.example.yaml");
const BANK: &str = include_str!("../../../bankeksport.example.csv");
const FNR: &str = "24847799354";

struct Okt {
    inn: std::io::PipeWriter,
    ut: BufReader<std::io::PipeReader>,
    id: u64,
    /// Hendelsene som kom mens det ble ventet på et svar.
    hendelser: Vec<Value>,
}

impl Okt {
    fn ny() -> Okt {
        let (inn_les, inn) = std::io::pipe().unwrap();
        let (ut, ut_skriv) = std::io::pipe().unwrap();
        let transport: ekorn_tjeneste::Lag = Arc::new(|| Box::new(Falsk::default()));
        std::thread::spawn(move || ekorn_tjeneste::kjoer(BufReader::new(inn_les), ut_skriv, transport));
        Okt { inn, ut: BufReader::new(ut), id: 0, hendelser: Vec::new() }
    }

    fn linje(&mut self) -> Value {
        let mut l = String::new();
        assert!(self.ut.read_line(&mut l).unwrap() > 0, "hjelpeprogrammet sluttet");
        serde_json::from_str(&l).unwrap_or_else(|e| panic!("ikke JSON ({e}): {l}"))
    }

    /// Sender en kommando og venter på svaret med samme id.
    fn kall(&mut self, mut v: Value) -> Value {
        self.id += 1;
        v["id"] = json!(self.id);
        writeln!(self.inn, "{v}").unwrap();
        loop {
            let svar = self.linje();
            if svar["id"] == json!(self.id) {
                assert!(svar["state"].is_object(), "hvert svar har tilstanden: {svar}");
                return svar;
            }
            self.hendelser.push(svar);
        }
    }

    /// Kommandoen dialogen `d` ber om, med det eieren skrev i feltet.
    fn svar(d: &Value, skrevet: &str) -> Value {
        let mut v = d["args"].clone();
        v["cmd"] = d["cmd"].clone();
        v[d["svarfelt"].as_str().unwrap()] = json!(skrevet);
        v
    }

    fn ok(&mut self, v: Value) -> Value {
        let svar = self.kall(v.clone());
        assert_eq!(svar["ok"], true, "{v} ga {}", svar["error"]);
        svar
    }

    fn feil(&mut self, v: Value) -> String {
        let svar = self.kall(v.clone());
        assert_eq!(svar["ok"], false, "{v} skulle ikke gå: {svar}");
        svar["error"].as_str().unwrap().to_string()
    }

    /// Venter på at jobben er ferdig, og gir hendelsen.
    fn vent(&mut self, jobb: &str) -> Value {
        if let Some(i) = self.hendelser.iter().position(|h| h["event"] == "ferdig" && h["jobb"] == jobb) {
            return self.hendelser.remove(i);
        }
        loop {
            let h = self.linje();
            if h["event"] == "ferdig" && h["jobb"] == jobb {
                return h;
            }
            self.hendelser.push(h);
        }
    }
}

fn spoersmaal(svar: &Value) -> Value {
    let innhold = &svar["state"]["side"]["innhold"];
    assert_eq!(innhold["slag"], "spoersmaal", "{innhold}");
    innhold.clone()
}

/// Miljøet er felles for testene i denne fila: de som setter det, går etter hverandre.
static MILJOE: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn sandkasse(rot: &Path) {
    let t = rot.parent().unwrap();
    for (navn, sti) in [("EKORN_UTSEENDE", "utseende"), ("EKORN_OPPSETT", "maskinporten"), ("EKORN_LAGER", "lager"), ("HOME", "hjem"), ("USERPROFILE", "hjem")] {
        fs::create_dir_all(t.join(sti)).unwrap();
        std::env::set_var(navn, t.join(sti));
    }
    std::env::set_var("EKORN_NOKKEL", t.join("nokkel").join("ekorn-nokkel.txt"));
    std::env::set_var("EKORN_SPRAK", "nb");
    std::env::remove_var("EKORN_MAPPE");
}

#[test]
fn en_hel_oekt_fra_tom_mappe_til_sendt_i_testmiljoeet() {
    let t = tempfile::tempdir().unwrap();
    let rot = t.path().join("Regnskap");
    fs::create_dir(&rot).unwrap();
    let _miljoe = MILJOE.lock().unwrap_or_else(|e| e.into_inner());
    sandkasse(&rot);
    let mut o = Okt::ny();

    // Ingen mappe ennå: tilstanden sier det, og et år kan ikke røres.
    let s = o.ok(json!({"cmd": "state"}));
    assert!(s["state"]["mappe"].is_null());
    assert!(!s["state"]["velkommen"]["velg"].as_str().unwrap().is_empty(), "uten mappe sier tilstanden hva appen viser");
    assert!(o.feil(json!({"cmd": "kontroller", "aar": 2025})).contains("open"));
    o.feil(json!({"cmd": "open", "path": t.path().join("finnes-ikke")}));

    // Feil i protokollen: et svar med id 0.
    writeln!(o.inn, "{{ikke json").unwrap();
    let galt = o.linje();
    assert_eq!((galt["id"].clone(), galt["ok"].clone()), (json!(0), json!(false)));
    assert!(galt["error"].as_str().unwrap().starts_with("Bad request"));

    let s = o.ok(json!({"cmd": "open", "path": rot}));
    let tilbud = &s["state"]["oversikt"]["tilbud"];
    assert_eq!(tilbud[0]["id"], "lag_selskap", "{tilbud}");
    // Før selskapet er fylt inn, sier siden hva Ekorn er. Etterpå er navnet på selskapet nok.
    assert_ne!(s["state"]["oversikt"]["undertittel"], "");
    // Fargene står ferdige, lyse og mørke, for et vindu som ikke har paletten selv.
    assert_eq!(s["state"]["farger"]["lys"]["aksent"], "#2F63B0");
    assert_eq!(s["state"]["farger"]["mork"]["grunn"], "#12161E");
    assert!(o.feil(json!({"cmd": "fins_ikke"})).contains("Unknown command"));

    // Skjemaet: feltene fra kjernen, og en skrivefeil ved feltet.
    let d = o.ok(json!({"cmd": "dialog", "hva": "skjema"}));
    assert_eq!(d["result"]["grupper"][0]["felt"][0]["id"], "navn");
    assert_eq!(d["result"]["grupper"][1]["id"], "aksjonaerer");
    assert_eq!(d["result"]["aksjonaerfelt"][1]["slag"], "hemmelig");
    assert!(d["result"]["lagret"].is_null());
    let sjekk = o.ok(json!({"cmd": "skjema_sjekk", "felt": {"aksjekapital": "tretti", "bankinnskudd": "100"}, "aksjonaerer": [{"navn": "Kari", "antall_aksjer": "mange"}]}));
    let feil = sjekk["result"]["feil"].as_array().unwrap();
    assert!(feil.iter().any(|f| f["id"] == "aksjekapital" && f["gruppe"] == "selskap"), "{}", sjekk["result"]);
    assert!(feil.iter().any(|f| f["id"] == "aksjonaer.0.antall_aksjer" && f["gruppe"] == "aksjonaer.0"), "{}", sjekk["result"]);
    // Linja over skjemaet er én linje, og balansen som ikke går opp står for seg.
    assert!(!sjekk["result"]["melding"].as_str().unwrap().contains('\n'));
    assert_eq!(sjekk["result"]["balanse"]["gaar_opp"], false);
    // Årsregnskapet hentes med organisasjonsnummeret, og uten det sendes ingenting.
    o.feil(json!({"cmd": "skjema_regnskap"}));
    // Et fødselsnummer søkes aldri på.
    o.feil(json!({"cmd": "skjema_sok", "tekst": FNR}));

    // Eksempelselskapet og 2025.
    fs::write(rot.join("selskap.yaml"), SELSKAP).unwrap();
    fs::create_dir(rot.join("2025")).unwrap();
    let bank = t.path().join("bank.csv");
    fs::write(&bank, BANK).unwrap();

    let s = o.ok(json!({"cmd": "vis", "skjerm": "veiviser", "aar": 2025}));
    assert_eq!(s["state"]["side"]["innhold"]["slag"], "bank");
    o.ok(json!({"cmd": "veiviser_bank", "aar": 2025, "path": bank}));

    // Et valg som ikke finnes, lagres ikke.
    let s = o.ok(json!({"cmd": "state"}));
    let q = spoersmaal(&s);
    o.feil(json!({"cmd": "veiviser_svar", "aar": 2025, "svar": q["id"], "valg": "finnes-ikke"}));

    let svar: [(&str, Value); 12] = [
        ("ingen", json!({})),
        ("tall", json!({"andre_driftskostnader": "100"})),
        ("stemmer", json!({})),
        ("laan_inn", json!({})),
        ("vedtatt", json!({"vedtaksdato": "2025-06-01", "slag": "ordinaert", "fjor_godkjent": "2025-06-01"})),
        ("nei", json!({})),
        ("nei", json!({})),
        ("ja", json!({})),
        ("langsiktig", json!({})),
        ("oppgi", json!({"belop": "67413"})),
        ("ingen", json!({})),
        ("ingen", json!({})),
    ];
    for (valg, felt) in svar {
        let q = spoersmaal(&o.ok(json!({"cmd": "state"})));
        assert!(q["valg"].as_array().unwrap().iter().any(|v| v["id"] == valg), "{valg} på {}", q["id"]);
        let s = o.ok(json!({"cmd": "veiviser_svar", "aar": 2025, "svar": q["id"], "valg": valg, "felt": felt}));
        assert_eq!(s["state"]["side"]["kvittering"]["feil"], false);
    }
    let s = o.ok(json!({"cmd": "state"}));
    assert_eq!(s["state"]["side"]["innhold"]["slag"], "ferdig");
    let s = o.ok(json!({"cmd": "veiviser_skriv", "aar": 2025}));
    assert_eq!(s["state"]["side"]["innhold"]["skrevet"], true, "{}", s["state"]["side"]["kvittering"]);
    assert!(rot.join("2025/regnskap.md").exists());

    // Pakken til regnskapsføreren lages i bakgrunnen, og svaret står på årskortet når den er ferdig.
    let til = t.path().join("pakke");
    fs::create_dir(&til).unwrap();
    let s = o.ok(json!({"cmd": "regnskapsforer_pakke", "aar": 2025, "path": til}));
    assert_eq!(s["state"]["jobb"], "regnskapsforer_pakke");
    let h = o.vent("regnskapsforer_pakke");
    assert_eq!((h["ok"].clone(), h["state"]["jobb"].clone()), (json!(true), Value::Null), "{h}");
    assert!(til.join("regnskapsforer-2025/bilag.md").exists() || til.join("regnskapsforer-2025").read_dir().unwrap().count() > 3);

    // Protokollen og tallgrunnlaget spør først: dialogen kommer tilbake, og ingenting er gjort.
    let k = o.ok(json!({"cmd": "knapp", "knapp": "protokoll", "aar": 2025}));
    assert_eq!(k["result"]["dialog"]["cmd"], "protokoll");
    assert!(!rot.join("2025/protokoll.md").exists());
    o.ok(json!({"cmd": "protokoll", "aar": 2025, "dato": "20.05.2026"}));
    let k = o.ok(json!({"cmd": "tallgrunnlag", "aar": 2025}));
    assert_eq!(k["result"]["dialog"]["svarfelt"], "verdi");
    o.ok(json!({"cmd": "tallgrunnlag", "aar": 2025, "verdi": "50000"}));
    let s = o.ok(json!({"cmd": "filer", "aar": 2025}));
    assert_eq!(s["state"]["oversikt"]["undertittel"], "");
    let kort = &s["state"]["oversikt"]["aar"][0];
    assert_eq!(kort["aar"], 2025);
    // Svaret står på raden med knappen, og ikke en gang til på kortet.
    let klar = kort["rader"].as_array().unwrap().iter().find(|r| r["id"] == "klar").unwrap();
    assert_eq!(klar["melding"]["feil"], false, "{kort}");
    assert_eq!(kort["melding"], Value::Null);

    // «Send inn»: uten Maskinporten kan ingenting sendes.
    let s = o.ok(json!({"cmd": "vis", "skjerm": "send", "aar": 2025}));
    assert_eq!(s["state"]["side"]["oppsett_foerst"], true);
    o.feil(json!({"cmd": "send", "aar": 2025, "hva": "aksjonaerregister", "bekreftelse": "send"}));
    // Nøkkelen lages bare når eieren har skrevet det dialogen ber om.
    let d = o.ok(json!({"cmd": "send_lag_noekkel"}));
    assert_eq!((d["result"]["dialog"]["cmd"].clone(), d["result"]["dialog"]["skrives"].clone()), (json!("send_lag_noekkel"), json!("nøkkel")), "{}", d["result"]);
    assert_eq!(o.ok(json!({"cmd": "state"}))["state"]["side"]["maskinporten"]["klar"], false);
    o.ok(json!({"cmd": "send_lag_noekkel", "bekreftelse": "Nøkkel"}));
    o.ok(json!({"cmd": "send_lagre_klient", "klient_id": "k", "kid": "kid"}));
    let s = o.ok(json!({"cmd": "state"}));
    assert_eq!(s["state"]["side"]["maskinporten"]["klar"], true);
    assert_eq!(s["state"]["side"]["miljo"]["id"], "test");

    o.ok(json!({"cmd": "send_proev"}));
    let h = o.vent("send_proev");
    assert_eq!(h["ok"], true, "{h}");

    // Produksjon spør først, og «ja» alene er ikke nok: eieren skriver det dialogen ber om.
    let m = o.ok(json!({"cmd": "send_miljo", "miljo": "produksjon"}));
    assert_eq!(m["result"]["dialog"]["hva"], "til_produksjon");
    assert_eq!((m["result"]["dialog"]["skrives"].clone(), m["result"]["dialog"]["args"]["miljo"].clone()), (json!("produksjon"), json!("produksjon")));
    let m = o.ok(json!({"cmd": "send_miljo", "miljo": "produksjon", "ja": true}));
    assert_eq!(m["result"]["dialog"]["hva"], "til_produksjon");
    assert_eq!(o.ok(json!({"cmd": "state"}))["state"]["side"]["miljo"]["id"], "test");

    // Bare med bekreftelsen eieren skrev.
    let d = o.ok(json!({"cmd": "dialog", "hva": "send", "aar": 2025, "dokument": "aksjonaerregister"}));
    assert_eq!((d["result"]["skrives"].clone(), d["result"]["ekte"].clone()), (json!("send"), json!(false)), "{}", d["result"]);
    for galt in ["", "ja", "123456789"] {
        o.feil(json!({"cmd": "send", "aar": 2025, "hva": "aksjonaerregister", "bekreftelse": galt}));
    }
    assert!(!rot.join("2025/innsending/kvittering_aksjonaerregister.json").exists(), "ingenting er sendt");
    // Uten avtrykket fra dialogen, eller med et gammelt, sendes ingenting.
    assert!(o.feil(json!({"cmd": "send", "aar": 2025, "hva": "aksjonaerregister", "bekreftelse": "send"})).contains("endret etter at du så det"));
    o.ok(Okt::svar(&d["result"], "send"));
    let h = o.vent("send");
    assert_eq!(h["ok"], true, "{h}");
    assert!(o.hendelser.iter().any(|h| h["event"] == "linje"), "hvert kall meldes mens det skjer");
    let rad = &h["state"]["side"]["rader"][0];
    assert_eq!((rad["hva"].clone(), rad["status"].clone()), (json!("aksjonaerregister"), json!("sendt")), "{rad}");

    // Språket følger look.json, som i GTK-appen (EKORN_SPRAK går foran).
    std::env::remove_var("EKORN_SPRAK");
    let s = o.ok(json!({"cmd": "innstillinger", "endring": {"language": "en"}}));
    assert_eq!(s["state"]["sprak"], "en");
    assert_eq!(s["state"]["side"]["tittel"], "Submit 2025", "{}", s["state"]["side"]["tittel"]);
    let s = o.ok(json!({"cmd": "innstillinger", "endring": {"language": "nb"}}));
    assert_eq!(s["state"]["sprak"], "nb");
    o.feil(json!({"cmd": "innstillinger", "endring": {"theme": "lilla"}}));
    let d = o.ok(json!({"cmd": "dialog", "hva": "innstillinger"}));
    assert_eq!(d["result"]["lukk"], "Lukk");

    // Låsen: bare med årstallet eieren skrev i dialogen.
    let d = o.ok(json!({"cmd": "knapp", "knapp": "laas", "aar": 2025}));
    assert_eq!((d["result"]["dialog"]["skrives"].clone(), d["result"]["dialog"]["svarfelt"].clone(), d["result"]["dialog"]["args"]["aar"].clone()), (json!("2025"), json!("bekreftelse"), json!(2025)), "{}", d["result"]);
    for galt in [json!({"cmd": "laas", "aar": 2025}), json!({"cmd": "laas", "aar": 2025, "bekreftelse": "ja"}), json!({"cmd": "laas", "aar": 2025, "bekreftelse": "2024"})] {
        assert_eq!(o.ok(galt)["result"]["dialog"]["cmd"], "laas");
    }
    assert!(!rot.join("2025/laast.json").exists(), "ikke låst uten bekreftelsen");
    // Noe er lagt til i året mens dialogen sto åpen: da er det ikke det eieren svarte på.
    fs::write(rot.join("2025/notat.md"), "x").unwrap();
    assert!(o.feil(Okt::svar(&d["result"]["dialog"], "2025")).contains("endret etter at du ble spurt"));
    fs::remove_file(rot.join("2025/notat.md")).unwrap();
    // Et låst år endres aldri.
    o.ok(Okt::svar(&d["result"]["dialog"], "2025"));
    assert!(rot.join("2025/laast.json").exists());
    let laas = fs::read(rot.join("2025/laast.json")).unwrap();
    for galt in [
        json!({"cmd": "veiviser_angre", "aar": 2025}),
        json!({"cmd": "laas", "aar": 2025, "bekreftelse": "2025"}),
        json!({"cmd": "protokoll", "aar": 2025, "dato": "21.05.2026"}),
        json!({"cmd": "send", "aar": 2025, "hva": "aarsregnskap", "bekreftelse": "send"}),
    ] {
        assert!(o.feil(galt).contains("låst"));
    }
    assert_eq!(fs::read(rot.join("2025/laast.json")).unwrap(), laas, "låsen skrives aldri på nytt");

    // Ingen nøkler eller fødselsnummer i tilstanden.
    for v in [o.ok(json!({"cmd": "state"})), o.ok(json!({"cmd": "vis", "skjerm": "gjennomgang", "aar": 2025})), o.ok(json!({"cmd": "vis", "skjerm": "lagring"}))] {
        let tekst = v.to_string();
        assert!(!tekst.contains(FNR), "fødselsnummeret står i tilstanden");
        assert!(!tekst.contains("PRIVATE KEY") && !tekst.contains("AGE-SECRET-KEY"), "en nøkkel står i tilstanden");
    }
}

/// Svar en assistent har gitt (gjennom ekorn-mcp) vises for seg, og regnskapet skrives
/// først når eieren har skrevet det dialogen ber om. Nøkler og nye steder for kopiene krever
/// det samme: en linje på standard inn alene gjør ingenting.
#[test]
fn assistentens_svar_noekler_og_nye_steder_for_kopiene_krever_eierens_bekreftelse() {
    use ekorn_core::kjerne::{self, Svarutfall};
    let t = tempfile::tempdir().unwrap();
    let rot = t.path().join("Regnskap");
    fs::create_dir_all(rot.join("2025")).unwrap();
    let _miljoe = MILJOE.lock().unwrap_or_else(|e| e.into_inner());
    sandkasse(&rot);
    fs::write(rot.join("selskap.yaml"), SELSKAP).unwrap();
    fs::write(rot.join("2025/bankeksport.csv"), BANK).unwrap();
    let svar: [(&str, &[(&str, &str)]); 12] = [("ingen", &[]), ("tall", &[("andre_driftskostnader", "100")]), ("stemmer", &[]), ("laan_inn", &[]), ("vedtatt", &[("vedtaksdato", "2025-06-01"), ("slag", "ordinaert"), ("fjor_godkjent", "2025-06-01")]), ("nei", &[]), ("nei", &[]), ("ja", &[]), ("langsiktig", &[]), ("oppgi", &[("belop", "67413")]), ("ingen", &[]), ("ingen", &[])];
    for (valg, felt) in svar {
        let s = kjerne::veiviser_naa(&rot, 2025).unwrap().neste.unwrap();
        assert!(matches!(kjerne::veiviser_svar_fra_assistent(&rot, 2025, &s, valg, felt).unwrap(), Svarutfall::Lagret(_)));
    }
    let mut o = Okt::ny();
    o.ok(json!({"cmd": "open", "path": rot}));
    let s = o.ok(json!({"cmd": "vis", "skjerm": "veiviser", "aar": 2025}));
    let steg = s["state"]["side"]["ferdige"]["steg"].as_array().unwrap().clone();
    assert!(steg.iter().filter(|s| s["assistent"] == true).count() == 12 && steg.iter().filter(|s| s["assistent"] == true).all(|s| s["flagg"].as_str().unwrap().contains("Foreslått av assistenten")), "{steg:?}");
    assert_eq!(s["state"]["side"]["innhold"]["skriv"]["bekreft"], true);
    let d = o.ok(json!({"cmd": "veiviser_skriv", "aar": 2025}));
    let d = &d["result"]["dialog"];
    assert_eq!((d["skrives"].clone(), d["cmd"].clone(), d["args"]["aar"].clone()), (json!("bekreft"), json!("veiviser_skriv"), json!(2025)), "{d}");
    assert!(d["tekst"].as_str().unwrap().contains("Assistenten har svart på 12"), "{d}");
    o.ok(json!({"cmd": "veiviser_skriv", "aar": 2025, "bekreftelse": "ja"}));
    assert!(!rot.join("2025/regnskap.md").exists(), "ikke skrevet uten bekreftelsen");
    // Assistenten endrer et svar mens dialogen står åpen: svarene er ikke de eieren så.
    let siste = kjerne::ubekreftede(&rot, 2025).last().unwrap().id.clone();
    kjerne::veiviser_angre(&rot, 2025, Some(&siste)).unwrap();
    let s = kjerne::veiviser_naa(&rot, 2025).unwrap().neste.unwrap();
    kjerne::veiviser_svar_fra_assistent(&rot, 2025, &s, "belop", &[("belop", "10")]).unwrap();
    assert!(o.feil(Okt::svar(d, "bekreft")).contains("endret etter at du så dem"));
    assert!(!rot.join("2025/regnskap.md").exists());
    let d = o.ok(json!({"cmd": "veiviser_skriv", "aar": 2025}));
    let s = o.ok(Okt::svar(&d["result"]["dialog"], "Bekreft"));
    assert_eq!(s["state"]["side"]["innhold"]["skrevet"], true, "{}", s["state"]["side"]["kvittering"]);
    assert!(kjerne::ubekreftede(&rot, 2025).is_empty());

    // Nøkkelen til kopiene og et nytt sted for dem: bare med det eieren skrev.
    let d = o.ok(json!({"cmd": "ny_nokkel", "aar": 2025}));
    assert_eq!(d["result"]["dialog"]["cmd"], "ny_nokkel");
    let kopier = t.path().join("kopier");
    fs::create_dir(&kopier).unwrap();
    let d = o.ok(json!({"cmd": "lager_mappe", "path": kopier, "land": "NO"}));
    assert_eq!((d["result"]["dialog"]["cmd"].clone(), d["result"]["dialog"]["skrives"].clone()), (json!("lager_mappe"), json!("legg til")), "{}", d["result"]);
    assert!(d["result"]["dialog"]["tekst"].as_str().unwrap().contains(&kopier.display().to_string()));
    let s = o.ok(json!({"cmd": "vis", "skjerm": "lagring"}));
    assert!(!s.to_string().contains(&kopier.display().to_string().replace('\\', "\\\\")), "ingen mappe er lagt til");
    let d = o.ok(json!({"cmd": "lager_invitasjon", "tekst": "ekorn-invitasjon-noe"}));
    assert_eq!(d["result"]["dialog"]["cmd"], "lager_invitasjon");

    // Lista over hvem som kan lese kopiene: godkjennes bare med det eieren skrev, og dialogen
    // viser nøklene.
    let fremmed = "age1qyqszqgpqyqszqgpqyqszqgpqyqszqgpqyqszqgpqyqszqgpqyqs3290gq";
    fs::write(rot.join("mottakere.txt"), format!("{fremmed}  # eier\n")).unwrap();
    let d = o.ok(json!({"cmd": "lager_godkjenn"}));
    let d = &d["result"]["dialog"];
    assert_eq!((d["cmd"].clone(), d["skrives"].clone()), (json!("lager_godkjenn"), json!("godkjenn")), "{d}");
    assert!(d["tekst"].as_str().unwrap().contains(fremmed), "{d}");
    o.ok(json!({"cmd": "lager_godkjenn", "bekreftelse": "ja"}));
    assert!(!rot.join("mottakere.txt.sig").exists(), "ikke godkjent uten bekreftelsen");
    // Uten avtrykket fra dialogen godkjennes ingenting.
    assert!(o.feil(json!({"cmd": "lager_godkjenn", "bekreftelse": "godkjenn"})).contains("endret etter at du så den"));
    assert!(!rot.join("mottakere.txt.sig").exists(), "ikke godkjent uten avtrykket");
    o.ok(Okt::svar(d, "godkjenn"));
    assert!(rot.join("mottakere.txt.sig").exists());

    // Et sted tas ikke ut av lista med ett trykk.
    let d = o.ok(json!({"cmd": "lager_fjern", "navn": "kopier"}));
    let d = &d["result"]["dialog"];
    assert_eq!((d["cmd"].clone(), d["skrives"].clone(), d["args"]["navn"].clone()), (json!("lager_fjern"), json!("fjern"), json!("kopier")), "{d}");
}

#[test]
fn programmet_leser_mappa_fra_miljoeet_og_slutter_ved_slutten_av_inn() {
    let t = tempfile::tempdir().unwrap();
    let rot = t.path().join("Regnskap");
    fs::create_dir(&rot).unwrap();
    fs::write(rot.join("selskap.yaml"), SELSKAP).unwrap();
    let mut barn = std::process::Command::new(env!("CARGO_BIN_EXE_ekorn-tjeneste"))
        .env("EKORN_MAPPE", &rot)
        .env("EKORN_UTSEENDE", t.path())
        .env("EKORN_OPPSETT", t.path().join("mp"))
        .env("EKORN_LAGER", t.path().join("lager"))
        .env("EKORN_NOKKEL", t.path().join("nokkel.txt"))
        .env("EKORN_SPRAK", "nb")
        .env("HOME", t.path())
        .env("USERPROFILE", t.path())
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    {
        let mut inn = barn.stdin.take().unwrap();
        writeln!(inn, r#"{{"id":7,"cmd":"state"}}"#).unwrap();
        writeln!(inn).unwrap();
        writeln!(inn, "ikke json").unwrap();
    }
    let ut = BufReader::new(barn.stdout.take().unwrap());
    let linjer: Vec<Value> = ut.lines().map(|l| serde_json::from_str(&l.unwrap()).unwrap()).collect();
    assert!(barn.wait().unwrap().success());
    assert_eq!(linjer.len(), 2, "{linjer:?}");
    assert_eq!(linjer[0]["id"], 7);
    assert_eq!(linjer[0]["state"]["mappe"]["selskap"], "Eksempel Holding AS");
    assert_eq!(linjer[0]["state"]["skjerm"]["navn"], "oversikt");
    assert_eq!(linjer[1]["ok"], false);
}

/// Sto det noe hos megler 01.01, ber veiviseren om fila derfra, og appen sender den inn med
/// `veiviser_megler`.
#[test]
fn veiviseren_ber_om_fila_fra_megleren_og_tar_imot_den() {
    let t = tempfile::tempdir().unwrap();
    let rot = t.path().join("Regnskap");
    fs::create_dir_all(rot.join("2025")).unwrap();
    let _miljoe = MILJOE.lock().unwrap_or_else(|e| e.into_inner());
    sandkasse(&rot);
    let selskap = SELSKAP.replacen("bankinnskudd: 45000 ", "bankinnskudd: 43000\n  innskudd_hos_megler: 2000 ", 1);
    assert!(selskap.contains("innskudd_hos_megler: 2000"));
    fs::write(rot.join("selskap.yaml"), selskap).unwrap();
    fs::write(rot.join("2025/bankeksport.csv"), BANK).unwrap();
    let mut o = Okt::ny();
    o.ok(json!({"cmd": "open", "path": rot}));
    let s = o.ok(json!({"cmd": "vis", "skjerm": "veiviser", "aar": 2025}));
    let innhold = &s["state"]["side"]["innhold"];
    assert_eq!(innhold["slag"], "megler", "{innhold}");
    assert!(innhold["tekst"].as_str().unwrap().contains("2 000 kr hos megler 01.01.2025"), "{innhold}");
    assert!(innhold["ta_tilbake"].is_null() && !innhold["knapp"].as_str().unwrap().is_empty());
    // Bankfila er ikke fila fra megleren: den legges ikke inn, og siden står.
    let feil = o.feil(json!({"cmd": "veiviser_megler", "aar": 2025, "path": rot.join("2025/bankeksport.csv")}));
    assert!(feil.contains("docs/megler.md"), "{feil}");
    assert!(!rot.join("2025/megler.csv").exists());
    let fil = t.path().join("megler.csv");
    fs::write(&fil, "dato;type;verdipapir;isin;antall;belop\n2025-05-02;rente;;;;12\n").unwrap();
    let s = o.ok(json!({"cmd": "veiviser_megler", "aar": 2025, "path": fil}));
    assert!(rot.join("2025/megler.csv").exists());
    spoersmaal(&s);
}
