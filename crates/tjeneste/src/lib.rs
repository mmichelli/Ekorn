//! Ekorn som hjelpeprogram for appene på Mac og Windows.
//!
//! Appen starter `ekorn-tjeneste` og snakker med det over standard inn og ut, ett
//! JSON-objekt per linje. Ingenting lytter på en nettverksport. Hvert svar, og hver
//! hendelse fra en jobb som går i bakgrunnen, har hele tilstanden med seg, så appen bare
//! tegner det den får. Kontrakten står i `docs/tjeneste.md`.
//!
//! ```text
//! -> {"id":1,"cmd":"open","path":"/Users/kari/Regnskap"}
//! <- {"id":1,"ok":true,"result":null,"state":{…}}
//! <- {"event":"ferdig","jobb":"send","ok":true,"result":…,"state":{…}}   (uten å bli spurt)
//! ```
//!
//! Det som vises, bygges i `ekorn_core::vindu`, likt for alle vinduene. Her er bare
//! protokollen, det appen husker mellom to tegninger, og jobbene som går i egne tråder.

#![recursion_limit = "256"]

mod handlinger;
mod tilstand;

use std::collections::BTreeMap;
use std::io::{BufRead, Write};
use std::path::PathBuf;
use std::sync::{mpsc, Arc, Mutex};

use ekorn_core::sending::Transport;
use ekorn_core::utseende::{self, Utseende};
use ekorn_core::vindu::innsending::{Hva, Lokalt};
use serde::Deserialize;
use serde_json::{json, Map, Value};

/// Lager transporten et kall til myndighetene eller Maskinporten går gjennom.
pub type Lag = Arc<dyn Fn() -> Box<dyn Transport + Send> + Send + Sync>;

/// Transporten som går ut på nettet. Bygget med `falsk-transport` svarer en falsk
/// transport i stedet, så sidene kan prøves og avbildes uten at noe sendes.
pub fn nett() -> Lag {
    #[cfg(feature = "falsk-transport")]
    return Arc::new(|| Box::new(ekorn_core::sending::falsk::Falsk { pause_ms: 350, ..Default::default() }));
    #[cfg(not(feature = "falsk-transport"))]
    Arc::new(|| Box::new(ekorn_core::sending::nett::Nett::default()))
}

/// Én forespørsel. Feltene som ikke gjelder kommandoen, sendes ikke.
#[derive(Deserialize, Default, Clone)]
#[serde(default)]
pub(crate) struct Req {
    pub id: u64,
    pub cmd: String,
    pub path: String,
    pub aar: Option<i32>,
    pub skjerm: String,
    pub knapp: String,
    pub hva: String,
    pub dokument: String,
    pub valg: String,
    pub felt: BTreeMap<String, String>,
    pub aksjonaerer: Vec<BTreeMap<String, String>>,
    pub poster: Vec<BTreeMap<String, String>>,
    pub svar: Option<String>,
    pub erstatt: bool,
    pub dato: String,
    pub verdi: Option<String>,
    pub nr: String,
    pub bekreftelse: String,
    /// Avtrykket fra dialogen eieren bekreftet.
    pub avtrykk: String,
    pub ligger_der: Option<bool>,
    pub miljo: String,
    pub klient_id: String,
    pub kid: String,
    pub endring: Map<String, Value>,
    pub tekst: String,
    pub org_nummer: String,
    pub navn: String,
    pub land: String,
    pub adresse: String,
}

/// Det en jobb gjør i appens tråd når den er ferdig: svaret til hendelsen.
pub(crate) type Etter = Box<dyn FnOnce(&mut App) -> Result<Value, String> + Send>;

pub(crate) enum Msg {
    Linje(String),
    Slutt,
    /// En linje fra en jobb mens den går (bare sendingen sier noe underveis).
    Underveis(String),
    Ferdig(&'static str, Etter),
}

/// Det siden «Send inn» husker mellom hver gang den tegnes.
#[derive(Default)]
pub(crate) struct Sendes {
    pub lokalt: Lokalt,
    /// Det som skjer, linje for linje: (tekst, er det en feil).
    pub logg: Vec<(String, bool)>,
    pub innboks: Option<String>,
    /// Svaret på det som ble gjort med oppsettet for Maskinporten.
    pub oppsett_svar: Option<(String, bool)>,
}

/// Det «Lagring» husker.
#[derive(Default)]
pub(crate) struct Lagring {
    pub melding: Option<(String, bool)>,
    /// Det et åpent lagringssted sa om seg selv, når eieren har spurt.
    pub om: Option<ekorn_core::vindu::lager::Om>,
}

pub(crate) struct App {
    pub rot: Option<PathBuf>,
    pub u: Utseende,
    pub tx: mpsc::Sender<Msg>,
    pub transport: Lag,
    pub skjerm: &'static str,
    pub aar: i32,
    /// Siste svar per år, på årskortet: (steget i loggen, tekst, er det en feil).
    pub meldinger: BTreeMap<i32, (String, String, bool)>,
    pub startmelding: Option<(String, bool)>,
    pub laasmelding: Option<(String, bool)>,
    /// Det siste som skjedde på skjermen som er åpen, vist øverst.
    pub kvittering: Option<(String, bool)>,
    /// Jobben som går i bakgrunnen nå. Én om gangen.
    pub jobb: Option<&'static str>,
    pub sendes: Sendes,
    pub lagring: Lagring,
    /// Mappa en kryptert kopi av et låst år skal i, når eieren har valgt den.
    pub sikremappe: Option<PathBuf>,
}

impl App {
    fn ny(tx: mpsc::Sender<Msg>, transport: Lag) -> App {
        let mut app = App {
            rot: None,
            u: Utseende::default(),
            tx,
            transport,
            skjerm: "oversikt",
            aar: 0,
            meldinger: BTreeMap::new(),
            startmelding: None,
            laasmelding: None,
            kvittering: None,
            jobb: None,
            sendes: Sendes::default(),
            lagring: Lagring::default(),
            sikremappe: None,
        };
        app.les_utseende();
        app
    }

    /// Utseendet og språket fra look.json, slik GTK-appen har dem. Leses før hvert svar, så
    /// en endring gjort et annet sted (av terminalen eller en assistent) er med.
    pub fn les_utseende(&mut self) {
        self.u = Utseende::les(&utseende::mappe()).0;
        ekorn_core::sprak::sett(ekorn_core::sprak::for_utseende(&self.u));
    }

    /// Åpner en regnskapsmappe. Det som hørte til forrige mappe, blir ikke med.
    pub fn aapne(&mut self, rot: PathBuf) -> Result<(), String> {
        if self.jobb.is_some() {
            return Err(ekorn_core::tr!("Vent til det som går nå er ferdig, og prøv igjen."));
        }
        if !rot.is_dir() {
            return Err(ekorn_core::tr!("Mappa {mappe} finnes ikke.", mappe = rot.display()));
        }
        ekorn_core::mapper::husk(&rot);
        let tx = self.tx.clone();
        let transport = self.transport.clone();
        *self = App { rot: Some(rot), ..App::ny(tx, transport) };
        Ok(())
    }

    /// Starter en jobb i en egen tråd. Svaret kommer som hendelsen `ferdig`.
    pub fn jobb(&mut self, navn: &'static str, arbeid: impl FnOnce(&mpsc::Sender<Msg>) -> Etter + Send + 'static) -> Result<(), String> {
        if let Some(gaar) = self.jobb {
            return Err(ekorn_core::tr!("Vent til det som går nå er ferdig, og prøv igjen.") + &format!(" ({gaar})"));
        }
        self.jobb = Some(navn);
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let svar = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| arbeid(&tx)));
            let etter: Etter = match svar {
                Ok(e) => e,
                Err(_) => Box::new(|_| Err(ekorn_core::vindu::lager::stoppet())),
            };
            let _ = tx.send(Msg::Ferdig(navn, etter));
        });
        Ok(())
    }
}

fn svar(id: u64, r: Result<Value, String>, app: &App) -> Value {
    match r {
        Ok(v) => json!({"id": id, "ok": true, "result": v, "state": app.state()}),
        Err(e) => json!({"id": id, "ok": false, "error": ekorn_core::vindu::tekst::vist(&e), "state": app.state()}),
    }
}

/// Kjører protokollen til `inn` er slutt. Jobber som går når `inn` slutter, får gjøre seg
/// ferdig først, så en sending aldri avbrytes halvveis av at appen lukker.
pub fn kjoer(inn: impl BufRead + Send + 'static, mut ut: impl Write, transport: Lag) {
    let (tx, rx) = mpsc::channel();
    let t = tx.clone();
    std::thread::spawn(move || {
        for l in inn.lines().map_while(Result::ok) {
            if t.send(Msg::Linje(l)).is_err() {
                return;
            }
        }
        let _ = t.send(Msg::Slutt);
    });
    let mut app = App::ny(tx, transport);
    if let Some(m) = std::env::var_os("EKORN_MAPPE").filter(|m| !m.is_empty()) {
        // Mappa fra miljøet. Finnes den ikke, sier `state.mappe` det, og appen ber om en annen.
        let _ = app.aapne(PathBuf::from(m));
    }
    // Mappa som er åpen, delt med kopien som lages i bakgrunnen.
    let aapen = Arc::new(Mutex::new(app.rot.clone()));
    ekorn_core::lager::arbeidskopi::i_bakgrunnen({
        let aapen = aapen.clone();
        move || aapen.lock().ok().and_then(|r| r.clone())
    });
    let mut send = |v: Value| {
        let _ = writeln!(ut, "{v}");
        let _ = ut.flush();
    };
    let mut slutt = false;
    for msg in rx {
        match msg {
            Msg::Linje(l) if l.trim().is_empty() => {}
            Msg::Linje(l) => match serde_json::from_str::<Req>(&l) {
                Ok(r) => {
                    app.les_utseende();
                    let id = r.id;
                    let res = app.handle(r);
                    if let Ok(mut a) = aapen.lock() {
                        a.clone_from(&app.rot);
                    }
                    send(svar(id, res, &app));
                }
                Err(e) => send(json!({"id": 0, "ok": false, "error": format!("Bad request: {e}")})),
            },
            Msg::Underveis(linje) => {
                app.sendes.logg.push((linje.clone(), false));
                send(json!({"event": "linje", "jobb": app.jobb, "tekst": linje, "state": app.state()}));
            }
            Msg::Ferdig(navn, etter) => {
                app.jobb = None;
                app.les_utseende();
                let r = etter(&mut app);
                let mut v = svar(0, r, &app);
                if let Some(o) = v.as_object_mut() {
                    o.remove("id");
                    o.insert("event".into(), json!("ferdig"));
                    o.insert("jobb".into(), json!(navn));
                }
                send(v);
            }
            Msg::Slutt => slutt = true,
        }
        if slutt && app.jobb.is_none() {
            break;
        }
    }
}

/// `hva` fra en forespørsel: aksjonaerregister, aarsregnskap eller skattemelding.
pub(crate) fn hva(navn: &str) -> Result<Hva, String> {
    Hva::fra_navn(navn).ok_or_else(|| format!("Unknown \"hva\": {navn:?}. One of: aksjonaerregister, aarsregnskap, skattemelding."))
}
