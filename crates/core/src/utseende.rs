//! Hvordan appen ser ut, i én liten fil som eieren, eller eierens AI-assistent, kan
//! endre: størrelsen på teksten, hvor åpent og bredt den er satt, skrift og farge, og
//! hva som vises. Appen følger fila mens den kjører. Samme fil og samme felt som i
//! søsterappen Elg (`look.json`), med noen felt som er Ekorns egne.
//!
//! Hver verdi har et område der appen fortsatt kan leses, og en fil som ber om noe
//! annet endrer ingenting: utseendet blir aldri stående halvt endret, og aldri uleselig.
//!
//! Fila når bare det appen tegner. Den kan aldri endre bokføringen. Advarsler, avvik og
//! tekstene som føres i loggen har ingen id i [`TEKSTER`], og stegene et år må gjennom
//! står ikke i [`SKJULBARE`]: de kan derfor verken byttes ut eller skjules.
//! `docs/ui-innstillinger.md` forklarer hvert felt.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::{json, Map, Value};

pub const FIL: &str = "look.json";
/// Miljøvariabelen som peker på en annen mappe enn `~/.local/share/ekorn` (tester og skjermbilder).
pub const MILJO: &str = "EKORN_UTSEENDE";

/// Mappa fila ligger i: `EKORN_UTSEENDE`, ellers `$XDG_DATA_HOME/ekorn`, ellers `~/.local/share/ekorn`.
pub fn mappe() -> PathBuf {
    let satt = |navn: &str| std::env::var_os(navn).map(PathBuf::from).filter(|p| !p.as_os_str().is_empty());
    // Uten HOME (Windows) ligger den under brukerens egen mappe, som de andre filene til Ekorn.
    satt(MILJO).unwrap_or_else(|| satt("XDG_DATA_HOME").unwrap_or_else(|| satt("HOME").or_else(|| satt("USERPROFILE")).unwrap_or_default().join(".local").join("share")).join("ekorn"))
}

#[derive(Debug, Clone, PartialEq)]
pub struct Utseende {
    /// Størrelsen på teksten som leses, i punkter på skjermen.
    pub text: f64,
    /// Linjeavstanden, som et multiplum av størrelsen.
    pub line: f64,
    /// Hvor mye større hver overskrift er enn den under.
    pub scale: f64,
    /// Hvor bred teksten er satt, i punkter.
    pub column: f64,
    /// Skriften, ved navnet den har på maskinen. Tom for systemets egen.
    pub font: String,
    /// Fargen på knapper, lenker og merker, som #rrggbb. Tom for Ekorns egen.
    pub accent: String,
    /// Om knappene viser tastene sine ved siden av navnet.
    pub keys: bool,
    /// Om appen gir tips.
    pub tips: bool,
    /// `system`, `light` eller `dark`.
    pub theme: String,
    /// `ekorn` eller `computer`.
    pub colours: String,
    /// `compact`, `normal` eller `airy`.
    pub density: String,
    /// Vinduets bredde og høyde når det åpnes.
    pub width: f64,
    pub height: f64,
    /// Om fristene står framme i sidefeltet når vinduet åpnes.
    pub sidebar: bool,
    /// Om lista over det som er gjort står utbrettet i veiviseren.
    pub done_open: bool,
    /// Knappene på årskortet, i rekkefølge.
    pub buttons: Vec<String>,
    /// Knappene i linja nederst i oversikten, i rekkefølge.
    pub bar: Vec<String>,
    /// Det som er skjult.
    pub hide: Vec<String>,
    /// Egne taster: handling → tast, `-` for ingen tast.
    pub shortcuts: BTreeMap<String, String>,
    /// Egen ordlyd: tekst-id → tekst.
    pub words: BTreeMap<String, String>,
    /// `system` (maskinens), `nb` eller `en`.
    pub language: String,
}

/// Knappene på årskortet, i den rekkefølgen et år går.
pub const KNAPPER: [&str; 9] = ["veiviser", "bilag", "gjennomgang", "protokoll", "tallgrunnlag", "filer", "send", "kontroller", "laas"];
/// Det som kan skjules. Stegene året må gjennom står ikke her, og kan ikke skjules.
pub const SKJULBARE: [&str; 3] = ["gjennomgang", "kontroller", "mappe"];
/// Knappene i linja nederst i oversikten. Knappen for neste steg står alltid sist.
pub const LINJE: [&str; 4] = ["logg", "innstillinger", "oppdater", "kommandoer"];
const LINJE_VANLIG: [&str; 3] = ["logg", "innstillinger", "oppdater"];

impl Default for Utseende {
    fn default() -> Self {
        let liste = |l: &[&str]| l.iter().map(|s| s.to_string()).collect();
        Utseende {
            text: 17.0,
            line: 1.5,
            scale: 1.2,
            column: 640.0,
            font: String::new(),
            accent: String::new(),
            keys: true,
            tips: true,
            theme: "system".into(),
            colours: "ekorn".into(),
            density: "normal".into(),
            width: 1100.0,
            height: 760.0,
            sidebar: true,
            done_open: false,
            buttons: liste(&KNAPPER),
            bar: liste(&LINJE_VANLIG),
            hide: Vec::new(),
            shortcuts: BTreeMap::new(),
            words: BTreeMap::new(),
            language: "system".into(),
        }
    }
}

/// Hva slags verdi et felt har.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Slag {
    /// Et tall, med minste og største verdi.
    Tall(f64, f64),
    /// `true` eller `false`.
    Bryter,
    /// En tekst.
    Tekst,
    /// Én av disse.
    Valg(&'static [&'static str]),
    /// En liste med noen av disse.
    Liste(&'static [&'static str]),
    /// Et objekt: navn → tekst.
    Ord,
}

/// Det som kan settes: navnet, hva det er, og hva slags verdi. De åtte første er de
/// samme som i Elg, med de samme områdene.
pub const FELT: &[(&str, &str, Slag)] = &[
    ("text", crate::n_!("Størrelsen på teksten du leser, i punkter"), Slag::Tall(13.0, 26.0)),
    ("line", crate::n_!("Linjeavstanden, som et multiplum av tekststørrelsen"), Slag::Tall(1.2, 2.0)),
    ("scale", crate::n_!("Hvor mye større hver overskrift er enn den under"), Slag::Tall(1.1, 1.5)),
    ("column", crate::n_!("Bredden teksten er satt i, i punkter"), Slag::Tall(420.0, 1100.0)),
    ("font", crate::n_!("Skriften, ved navnet den har på maskinen; tom for systemets egen"), Slag::Tekst),
    ("accent", crate::n_!("Fargen på knapper, lenker og merker, som #rrggbb; tom for Ekorns egen"), Slag::Tekst),
    ("keys", crate::n_!("Om knappene viser tastene sine ved siden av navnet"), Slag::Bryter),
    ("tips", crate::n_!("Om Ekorn gir tips"), Slag::Bryter),
    ("theme", crate::n_!("Lyst eller mørkt: system følger maskinen"), Slag::Valg(&["system", "light", "dark"])),
    ("colours", crate::n_!("Ekorns egne farger, eller maskinens"), Slag::Valg(&["ekorn", "computer"])),
    ("density", crate::n_!("Hvor mye luft det er mellom delene"), Slag::Valg(&["compact", "normal", "airy"])),
    ("width", crate::n_!("Vinduets bredde når det åpnes, i punkter"), Slag::Tall(720.0, 4000.0)),
    ("height", crate::n_!("Vinduets høyde når det åpnes, i punkter"), Slag::Tall(520.0, 3000.0)),
    ("sidebar", crate::n_!("Om fristene står framme i sidefeltet når vinduet åpnes"), Slag::Bryter),
    ("done_open", crate::n_!("Om lista over det som er gjort står utbrettet i veiviseren"), Slag::Bryter),
    ("buttons", crate::n_!("Brukes ikke lenger: årskortet viser stegene i årets egen rekkefølge"), Slag::Liste(&KNAPPER)),
    ("bar", crate::n_!("Knappene i linja nederst i oversikten, i rekkefølge; innstillinger er alltid med"), Slag::Liste(&LINJE)),
    ("hide", crate::n_!("Det som skjules; stegene året må gjennom, advarsler og avvik kan ikke skjules"), Slag::Liste(&SKJULBARE)),
    ("shortcuts", crate::n_!("Egne taster: handling og tast, som {\"logg\": \"ctrl+l\"}; \"-\" for ingen tast, tom for Ekorns egen"), Slag::Ord),
    ("language", crate::n_!("Språket appen snakker: system følger maskinen, nb er bokmål, en er engelsk. Det som går til myndighetene og regnskapsføreren er alltid på bokmål"), Slag::Valg(&["system", "nb", "en"])),
    ("words", crate::n_!("Egen ordlyd på knapper, overskrifter og hjelpetekster: tekst-id og tekst; tom for Ekorns egen"), Slag::Ord),
];

/// Det appen kan gjøres med tastaturet: (id, navn, Ekorns egen tast).
pub const HANDLINGER: [(&str, &str, &str); 13] = [
    ("kommandoer", crate::n_!("Vis alle kommandoer"), "ctrl+shift+p"),
    ("neste", crate::n_!("Gå til neste steg"), "ctrl+n"),
    ("oversikt", crate::n_!("Tilbake til alle år"), "escape"),
    ("logg", crate::n_!("Vis loggen"), "ctrl+l"),
    ("innstillinger", crate::n_!("Innstillinger"), "ctrl+,"),
    ("oppdater", crate::n_!("Oppdater"), "f5"),
    ("frister", crate::n_!("Vis eller skjul fristene"), "ctrl+b"),
    ("svar", crate::n_!("Svar på spørsmålet i veiviseren"), "ctrl+enter"),
    ("angre", crate::n_!("Angre forrige svar i veiviseren"), "ctrl+z"),
    ("kalender", crate::n_!("Legg fristene i kalenderen"), ""),
    ("lagring", crate::n_!("Lagring og kopier"), ""),
    ("bytt_selskap", crate::n_!("Åpne et annet selskap"), "ctrl+o"),
    ("brev", crate::n_!("Brev om gebyr eller tvangsmulkt"), ""),
];

/// Erstatter `{navn}` i en tekst.
pub fn fyll(tekst: &str, verdier: &[(&str, &str)]) -> String {
    let mut ut = tekst.to_string();
    for (navn, verdi) in verdier {
        ut = ut.replace(&format!("{{{navn}}}"), verdi);
    }
    ut
}

/// Plassholderne i en tekst, sortert: `{aar}` gir `aar`.
fn plassholdere(tekst: &str) -> Vec<&str> {
    let mut ut: Vec<&str> = tekst.split('{').skip(1).filter_map(|d| d.split_once('}')).map(|(navn, _)| navn).filter(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_lowercase())).collect();
    ut.sort_unstable();
    ut.dedup();
    ut
}

fn tall(n: f64) -> String {
    if n.fract() == 0.0 {
        format!("{n:.0}")
    } else {
        n.to_string()
    }
}

impl Utseende {
    pub fn til_json(&self) -> Value {
        json!({"text": self.text, "line": self.line, "scale": self.scale, "column": self.column, "font": self.font, "accent": self.accent, "keys": self.keys, "tips": self.tips,
            "theme": self.theme, "colours": self.colours, "density": self.density, "width": self.width, "height": self.height, "sidebar": self.sidebar, "done_open": self.done_open,
            "buttons": self.buttons, "bar": self.bar, "hide": self.hide, "shortcuts": self.shortcuts, "language": self.language, "words": self.words})
    }

    /// Dette utseendet med `endringer` gjort, eller hva som er galt med dem, med vanlige
    /// ord. Alle gjøres, eller ingen. I `shortcuts` og `words` endres bare det som nevnes,
    /// og en tom tekst setter Ekorns egen tilbake.
    pub fn med(&self, endringer: &Map<String, Value>) -> Result<Utseende, String> {
        let mut u = self.clone();
        for (navn, verdi) in endringer {
            let Some((_, _, slag)) = FELT.iter().find(|(n, ..)| n == navn) else {
                return Err(crate::tr!("Det finnes ikke noe «{navn}» i utseendet. Det som kan settes: {felt}.", navn, felt = FELT.iter().map(|(n, ..)| *n).collect::<Vec<_>>().join(", ")));
            };
            match *slag {
                Slag::Tall(minst, mest) => {
                    let Some(n) = verdi.as_f64().filter(|n| n.is_finite()) else { return Err(crate::tr!("«{navn}» er et tall fra {minst} til {mest}.", navn, minst = tall(minst), mest = tall(mest))) };
                    if n < minst || n > mest {
                        return Err(crate::tr!("«{navn}» kan være fra {minst} til {mest}; {n} ville blitt vanskelig å lese.", navn, minst = tall(minst), mest = tall(mest), n = tall(n)));
                    }
                    *match navn.as_str() {
                        "text" => &mut u.text,
                        "line" => &mut u.line,
                        "scale" => &mut u.scale,
                        "column" => &mut u.column,
                        "width" => &mut u.width,
                        _ => &mut u.height,
                    } = n;
                }
                Slag::Bryter => {
                    let Some(paa) = verdi.as_bool() else { return Err(crate::tr!("«{navn}» er true eller false.", navn)) };
                    *match navn.as_str() {
                        "keys" => &mut u.keys,
                        "tips" => &mut u.tips,
                        "sidebar" => &mut u.sidebar,
                        _ => &mut u.done_open,
                    } = paa;
                }
                Slag::Tekst if navn == "font" => {
                    let Some(skrift) = verdi.as_str().map(str::trim) else { return Err(crate::tr!("«font» er navnet på en skrift, som \"Inter\"; tom for systemets egen.")) };
                    // Et navn, og ingenting som kan leses som mer stil enn et navn.
                    if skrift.chars().count() > 60 || !skrift.chars().all(|c| c.is_alphanumeric() || " -_.".contains(c)) {
                        return Err(crate::tr!("«font» er det rene navnet på en skrift: bokstaver, tall, mellomrom og bindestrek."));
                    }
                    u.font = skrift.to_string();
                }
                Slag::Tekst => {
                    let Some(farge) = verdi.as_str().map(str::trim) else { return Err(crate::tr!("«accent» er en farge som \"#2F63B0\"; tom for Ekorns egen.")) };
                    if !farge.is_empty() && !er_farge(farge) {
                        return Err(crate::tr!("«accent» er en farge som #rrggbb, for eksempel \"#2F63B0\"; tom for Ekorns egen."));
                    }
                    u.accent = farge.to_lowercase();
                }
                Slag::Valg(mulige) => {
                    let Some(valgt) = verdi.as_str().and_then(|v| mulige.iter().find(|m| **m == v.trim())) else { return Err(crate::tr!("«{navn}» kan være {mulige}.", navn, mulige = mulige.join(", "))) };
                    *match navn.as_str() {
                        "theme" => &mut u.theme,
                        "colours" => &mut u.colours,
                        "language" => &mut u.language,
                        _ => &mut u.density,
                    } = valgt.to_string();
                }
                Slag::Liste(mulige) => {
                    let Some(liste) = verdi.as_array() else { return Err(crate::tr!("«{navn}» er en liste, som [\"{forste}\"]. Mulige: {mulige}.", navn, forste = mulige[0], mulige = mulige.join(", "))) };
                    let mut valgt: Vec<String> = Vec::new();
                    for e in liste {
                        let Some(e) = e.as_str().map(str::trim) else { return Err(crate::tr!("«{navn}» er en liste med navn. Mulige: {mulige}.", navn, mulige = mulige.join(", "))) };
                        if navn == "hide" && !mulige.contains(&e) && KNAPPER.contains(&e) {
                            return Err(crate::tr!("«{e}» er et steg året må gjennom, og kan ikke skjules. Det som kan skjules: {mulige}.", e, mulige = mulige.join(", ")));
                        }
                        if !mulige.contains(&e) {
                            return Err(crate::tr!("«{navn}» kjenner ikke «{e}». Mulige: {mulige}.", navn, e, mulige = mulige.join(", ")));
                        }
                        if !valgt.iter().any(|v| v == e) {
                            valgt.push(e.to_string());
                        }
                    }
                    match navn.as_str() {
                        // Ingen knapp på årskortet kan utelates: de som ikke er nevnt kommer til slutt.
                        "buttons" => {
                            let resten: Vec<String> = KNAPPER.iter().filter(|k| !valgt.iter().any(|v| v == *k)).map(|k| k.to_string()).collect();
                            valgt.extend(resten);
                            u.buttons = valgt;
                        }
                        // Innstillingene skal alltid kunne nås.
                        "bar" => {
                            if !valgt.iter().any(|v| v == "innstillinger") {
                                valgt.push("innstillinger".into());
                            }
                            u.bar = valgt;
                        }
                        _ => u.hide = valgt,
                    }
                }
                Slag::Ord => {
                    let Some(ord) = verdi.as_object() else { return Err(crate::tr!("«{navn}» er navn og tekst i krøllparenteser, som {eksempel}.", navn, eksempel = if navn == "words" { "{\"kort.bilag\": \"Kvitteringer\"}" } else { "{\"logg\": \"ctrl+l\"}" })) };
                    for (id, tekst) in ord {
                        let Some(tekst) = tekst.as_str().map(str::trim) else { return Err(crate::tr!("«{id}» i «{navn}» skal være en tekst; tom for Ekorns egen.", id, navn)) };
                        if navn == "shortcuts" {
                            u.sett_tast(id, tekst)?;
                        } else {
                            u.sett_ord(id, tekst)?;
                        }
                    }
                }
            }
        }
        // To handlinger kan ikke dele én tast.
        for (n, (id, ..)) in HANDLINGER.iter().enumerate() {
            let Some(tast) = u.tast(id) else { continue };
            if let Some((annen, ..)) = HANDLINGER[..n].iter().find(|(annen, ..)| u.tast(annen).as_ref() == Some(&tast)) {
                return Err(crate::tr!("«{tast}» kan ikke være tasten for både «{annen}» og «{id}». Gi den ene en annen tast, eller \"-\" for ingen.", tast = tast.vist(), annen, id));
            }
        }
        Ok(u)
    }

    fn sett_tast(&mut self, handling: &str, tast: &str) -> Result<(), String> {
        if !HANDLINGER.iter().any(|(id, ..)| *id == handling) {
            return Err(crate::tr!("Det finnes ingen handling «{handling}». Mulige: {mulige}.", handling, mulige = HANDLINGER.map(|(id, ..)| id).join(", ")));
        }
        match tast {
            "" => {
                self.shortcuts.remove(handling);
            }
            "-" => {
                self.shortcuts.insert(handling.into(), "-".into());
            }
            t => match Tast::les(t) {
                Some(lest) if lest.skriver() => return Err(crate::tr!("«{t}» skriver i tekstfeltene, og kan ikke være tasten for «{handling}». Bruk den sammen med ctrl eller alt.", t, handling)),
                Some(_) => {
                    self.shortcuts.insert(handling.into(), t.to_lowercase());
                }
                None => return Err(crate::tr!("Det finnes ingen tast «{t}». Skriv for eksempel \"ctrl+l\" eller \"f5\"; \"-\" for ingen tast.", t)),
            },
        }
        Ok(())
    }

    fn sett_ord(&mut self, id: &str, tekst: &str) -> Result<(), String> {
        let Some((_, egen)) = TEKSTER.iter().find(|(kjent, _)| *kjent == id) else {
            return Err(crate::tr!("Det finnes ingen tekst med id «{id}». Advarsler, avvik og det som føres i loggen kan ikke byttes.", id));
        };
        if tekst.is_empty() {
            self.words.remove(id);
        } else if beskyttet(id) {
            return Err(crate::tr!("Teksten for «{id}» kan ikke byttes: det eieren sender, låser, sikrer eller bekrefter med, står alltid med Ekorns egne ord.", id));
        } else if tekst.chars().count() > 400 || tekst.chars().any(char::is_control) {
            return Err(crate::tr!("Teksten for «{id}» er for lang (over 400 tegn) eller har linjeskift.", id));
        } else if plassholdere(tekst) != plassholdere(egen) {
            return Err(crate::tr!("Teksten for «{id}» må ha de samme plassholderne som Ekorns egen: {plassholdere}.", id, plassholdere = plassholdere(egen).iter().map(|p| format!("{{{p}}}")).collect::<Vec<_>>().join(", ")));
        } else {
            self.words.insert(id.into(), tekst.into());
        }
        Ok(())
    }

    /// Utseendet i fila, og hva som er galt med fila om noe er det: da er det utseendet
    /// appen kommer med. Ingen fil er ingen klage.
    pub fn les(mappe: &Path) -> (Utseende, Option<String>) {
        let lest = Utseende::les_fil(mappe);
        let ignorert = (!lest.ignorert.is_empty()).then(|| crate::tr!("Egen ordlyd for {ider} i {fil} er ikke brukt: det eieren sender, låser, sikrer eller bekrefter med, står alltid med Ekorns egne ord.", ider = lest.ignorert.join(", "), fil = FIL));
        (lest.utseende, lest.feil.or(ignorert))
    }

    /// Som [`Utseende::les`], med det som er galt med fila for seg, og tekstene som ikke
    /// kan byttes ([`BESKYTTET`]) for seg: de er bare hoppet over, og resten av fila gjelder.
    pub fn les_fil(mappe: &Path) -> Lest {
        let lest = |utseende, feil, ignorert| Lest { utseende, feil, ignorert };
        let Ok(tekst) = std::fs::read_to_string(mappe.join(FIL)) else { return lest(Utseende::default(), None, Vec::new()) };
        let mut endringer = match serde_json::from_str::<Value>(&tekst) {
            Ok(Value::Object(endringer)) => endringer,
            _ => return lest(Utseende::default(), Some(crate::tr!("{fil} kan ikke leses: den skal være ett JSON-objekt i krøllparenteser. Til den er rettet, er utseendet Ekorns eget.", fil = FIL)), Vec::new()),
        };
        let mut ignorert = Vec::new();
        if let Some(Value::Object(ord)) = endringer.get_mut("words") {
            ignorert = ord.keys().filter(|id| beskyttet(id)).cloned().collect();
            ignorert.sort();
            ord.retain(|id, _| !beskyttet(id) && !BORTE.contains(&id.as_str()));
        }
        match Utseende::default().med(&endringer) {
            Ok(u) => lest(u, None, ignorert),
            Err(hvorfor) => lest(Utseende::default(), Some(crate::tr!("{hvorfor} Til {fil} er rettet, er utseendet Ekorns eget.", hvorfor, fil = FIL)), ignorert),
        }
    }

    /// Skriv utseendet ned: bare det som er annerledes enn appens eget, så bedre
    /// standardverdier i en senere versjon når dem som aldri endret noe. Fila byttes
    /// i ett grep, så appen aldri leser en halvskrevet fil.
    pub fn lagre(&self, mappe: &Path) -> std::io::Result<()> {
        let (mitt, eget) = (self.til_json(), Utseende::default().til_json());
        let endret: Map<String, Value> = mitt.as_object().into_iter().flatten().filter(|(k, v)| eget[k.as_str()] != **v).map(|(k, v)| (k.clone(), v.clone())).collect();
        std::fs::create_dir_all(mappe)?;
        let midlertidig = mappe.join(format!(".{FIL}.{}.tmp", std::process::id()));
        std::fs::write(&midlertidig, serde_json::to_string_pretty(&Value::Object(endret))? + "\n")?;
        std::fs::rename(&midlertidig, mappe.join(FIL))
    }

    /// De tre overskriftsstørrelsene, fra den minste, som multiplum av teksten.
    pub fn overskrifter(&self) -> [f64; 3] {
        [self.scale, self.scale.powi(2), self.scale.powi(3)]
    }

    /// Hvor mye luft det er mellom delene, i forhold til det vanlige.
    pub fn luft(&self) -> f64 {
        match self.density.as_str() {
            "compact" => 0.7,
            "airy" => 1.3,
            _ => 1.0,
        }
    }

    pub fn skjult(&self, id: &str) -> bool {
        self.hide.iter().any(|s| s == id)
    }

    /// Tasten for en handling: den fra fila, ellers Ekorns egen.
    pub fn tast(&self, handling: &str) -> Option<Tast> {
        match self.shortcuts.get(handling).map(String::as_str) {
            Some("-") => None,
            Some(valgt) => Tast::les(valgt),
            None => HANDLINGER.iter().find(|(id, ..)| *id == handling).and_then(|(_, _, tast)| Tast::les(tast)),
        }
    }

    /// Handlingen en tast utfører, om noen.
    pub fn handling(&self, tast: &Tast) -> Option<&'static str> {
        HANDLINGER.iter().map(|(id, ..)| *id).find(|id| self.tast(id).as_ref() == Some(tast))
    }

    /// Teksten med denne id-en: den fra fila, ellers Ekorns egen. En ukjent id gir en
    /// tekst som sier at den mangler, så en skrivefeil i koden synes på skjermen.
    pub fn tekst(&self, id: &str) -> &str {
        match self.words.get(id).filter(|_| !beskyttet(id)) {
            Some(t) => t,
            None => TEKSTER.iter().find(|(i, _)| *i == id).map_or("(mangler tekst)", |(_, t)| t),
        }
    }

    /// Som [`Utseende::tekst`], på språket som brukes nå: egen ordlyd fra fila står som den er.
    pub fn tekst_paa_spraaket(&self, id: &str) -> String {
        match self.words.get(id).filter(|_| !beskyttet(id)) {
            Some(t) => t.clone(),
            None => TEKSTER.iter().find(|(i, _)| *i == id).map_or_else(|| crate::tr!("(mangler tekst)"), |(_, t)| crate::sprak::tr(t)),
        }
    }
}

/// `#rrggbb`, og ingenting annet: det skrives rett inn i CSS.
pub fn er_farge(tekst: &str) -> bool {
    tekst.strip_prefix('#').is_some_and(|h| h.len() == 6 && h.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// En tast med det som holdes nede sammen med den.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tast {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub navn: String,
}

const TASTENAVN: [&str; 26] = [
    "enter", "space", "tab", "escape", "backspace", "delete", "up", "down", "left", "right", "home", "end", "pageup", "pagedown", "f1", "f2", "f3", "f4", "f5", "f6", "f7", "f8", "f9", "f10", "f11", "f12",
];

impl Tast {
    /// `ctrl+shift+p`, i hvilken som helst rekkefølge. `None` når det ikke er en tast.
    pub fn les(tekst: &str) -> Option<Tast> {
        let tekst = tekst.trim().to_lowercase();
        // Tegnet «+» er også en tast: «ctrl++».
        let (holdt, navn) = match tekst.strip_suffix("++") {
            Some(holdt) => (holdt, "+"),
            None => tekst.rsplit_once('+').unwrap_or(("", &tekst)),
        };
        let mut tast = Tast::default();
        for h in holdt.split('+').filter(|h| !h.is_empty()) {
            match h.trim() {
                "ctrl" | "control" => tast.ctrl = true,
                "alt" => tast.alt = true,
                "shift" => tast.shift = true,
                _ => return None,
            }
        }
        let navn = navn.trim();
        let navn = if navn == "esc" { "escape" } else { navn };
        if !(TASTENAVN.contains(&navn) || navn.chars().count() == 1 && !navn.chars().all(char::is_whitespace)) {
            return None;
        }
        tast.navn = navn.to_string();
        Some(tast)
    }

    /// En tast som også skriver noe i et tekstfelt kan ikke være en handling: da kunne
    /// den ikke lenger skrives.
    fn skriver(&self) -> bool {
        !self.ctrl && !self.alt && (self.navn.chars().count() == 1 || matches!(self.navn.as_str(), "space" | "enter" | "tab" | "backspace" | "delete" | "left" | "right" | "up" | "down" | "home" | "end"))
    }

    /// Slik tasten står ved siden av en knapp: «Ctrl Shift P».
    pub fn vist(&self) -> String {
        let mut deler: Vec<String> = Vec::new();
        for (paa, navn) in [(self.ctrl, "Ctrl"), (self.alt, "Alt"), (self.shift, "Shift")] {
            if paa {
                deler.push(navn.into());
            }
        }
        deler.push(match self.navn.as_str() {
            "escape" => "Esc".into(),
            "enter" => "Enter".into(),
            n if n.chars().count() == 1 => n.to_uppercase(),
            n => {
                let mut c = n.chars();
                c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
            }
        });
        deler.join(" ")
    }
}

/// Det [`Utseende::les_fil`] fant i fila.
#[derive(Debug, Clone, PartialEq)]
pub struct Lest {
    pub utseende: Utseende,
    /// Hva som er galt med fila: da er utseendet Ekorns eget.
    pub feil: Option<String>,
    /// Tekst-id-ene i `words` som ikke kan byttes, og derfor ikke er brukt.
    pub ignorert: Vec<String>,
}

/// Tekstene på det eieren sender, låser, sikrer, lager nøkler eller bekrefter med (siden
/// «Send inn», låsen, kopiene, protokollen og tallgrunnlaget): id-ene som begynner slik,
/// kan ikke byttes i `words`, av noen. En assistent som har lest tekst den ikke burde
/// stole på, skal ikke kunne kalle «Send» for «Avbryt».
pub const BESKYTTET: &[&str] = &["send.", "laas.", "kort.send", "kort.laas", "kort.sikre", "kort.lag_nokkel", "kort.velg_mappe", "kort.filer", "kort.tallgrunnlag", "kort.protokoll", "protokoll.", "tallgrunnlag.", "veiviser.gjenstaar.laas", "veiviser.gjenstaar.filer"];

/// Om teksten med denne id-en står med Ekorns egne ord uansett ([`BESKYTTET`]).
pub fn beskyttet(id: &str) -> bool {
    BESKYTTET.iter().any(|p| id.starts_with(p))
}

/// Tekster eldre utgaver hadde. Står de i en fil fra før, hoppes de over uten et ord:
/// ellers ville hele utseendet falle tilbake til Ekorns eget.
const BORTE: [&str; 2] = ["oversikt.neste", "oversikt.neste.hjelp"];

/// Alle tekstene som har en id, med Ekorns egen ordlyd. De som ikke er [`beskyttet`]
/// kan byttes. Advarsler, avvik og det som føres i loggen står med vilje ikke her.
pub const TEKSTER: &[(&str, &str)] = &[
    // Oversikten
    ("oversikt.undertittel", "Regnskapet for et passivt holdingselskap, år for år."),
    ("oversikt.aar", "Regnskapsår"),
    ("oversikt.ingen_aar", "Ingen regnskapsår ennå. Veiviseren begynner med fila fra banken for {aar}, og stiller spørsmålene derfra."),
    ("oversikt.start", "Start her: fyll inn selskapet, eieren og åpningsbalansen. Hvert felt har en forklaring."),
    ("oversikt.lag_selskap", "Fyll inn selskapet"),
    ("oversikt.neste_steg", "Neste steg"),
    ("oversikt.status", "Status"),
    ("oversikt.ferdig", "Ferdig. Året er låst og sikret."),
    ("oversikt.aapent", "Åpent"),
    ("oversikt.laast", "Låst"),
    ("oversikt.laast_sikret", "Låst og sikret"),
    ("oversikt.gjort", "Gjort"),
    ("oversikt.ikke_gjort", "Ikke gjort"),
    ("oversikt.neste_her", "Neste steg"),
    ("oversikt.logg", "Logg"),
    ("oversikt.logg.hjelp", "Vis hva som er gjort, kontrollert og skrevet"),
    ("oversikt.innstillinger", "Innstillinger"),
    ("oversikt.innstillinger.hjelp", "Språk, farger, tekststørrelse og hva som vises"),
    ("oversikt.oppdater", "Oppdater"),
    ("oversikt.oppdater.hjelp", "Les mappa på nytt, hvis noe er endret utenfor Ekorn"),
    ("oversikt.kommandoer", "Kommandoer"),
    ("oversikt.kommandoer.hjelp", "Søk i alt som kan gjøres nå"),
    ("oversikt.frister.hjelp", "Vis eller skjul fristene"),
    // Knappene på årskortet
    ("kort.veiviser", "Åpne veiviseren"),
    ("kort.veiviser.ny", "Før året"),
    ("kort.veiviser.hjelp", "Før året fra bankens transaksjoner, ett spørsmål om gangen"),
    ("kort.bilag", "Legg ved bilag"),
    ("kort.bilag.hjelp", "Se hva året trenger av dokumentasjon, og legg det ved"),
    ("kort.gjennomgang", "Vis gjennomgangen"),
    ("kort.gjennomgang.hjelp", "Alt regnskapsføreren trenger for å se over året, samlet på ett sted"),
    ("kort.protokoll", "Lag protokoll"),
    ("kort.protokoll.hjelp", "Lag protokollen for generalforsamlingen"),
    ("kort.tallgrunnlag", "Lag tallgrunnlag"),
    ("kort.tallgrunnlag.hjelp", "Samle tallene til innsendingen"),
    ("kort.filer", "Lag filene til myndighetene"),
    ("kort.filer.hjelp", "Lag filene som sendes inn. Ingenting sendes."),
    ("kort.kontroller", "Kontroller regnskapet"),
    ("kort.kontroller.hjelp", "Kjør kontrollen på nytt, og skriv spesifikasjoner og SAF-T"),
    ("kort.laas", "Lås året"),
    ("kort.laas.hjelp", "Lås når året er sendt inn og bekreftet. Et låst år kan ikke endres."),
    ("kort.lag_nokkel", "Lag nøkkelen til kopiene"),
    ("kort.velg_mappe", "Velg mappe for kopien …"),
    ("kort.sikre", "Lag kryptert kopi"),
    ("kort.sikre.velg", "Mappe for sikkerhetskopier"),
    ("kort.sikre.legges", "Kopien legges i {sti}"),
    // Siden «Send inn»
    ("kort.send", "Send inn"),
    ("kort.send.hjelp", "Send filene til myndighetene fra appen, med Maskinporten"),
    ("send.tittel", "Send inn {aar}"),
    ("send.undertittel", "Ingenting sendes før du velger det. Da sender Ekorn dokumentene slik de er laget, og du ser hvert steg mens det skjer."),
    ("send.maskinporten", "Maskinporten"),
    ("send.maskinporten.klar", "Satt opp"),
    ("send.maskinporten.mangler", "Ikke satt opp"),
    ("send.maskinporten.hva", "Myndighetene slipper bare inn et program som selskapet har gitt en nøkkel. Ordningen heter Maskinporten og drives av Digdir. Dette gjøres én gang."),
    ("send.steg.noekkel", "1. Lag nøkkelen. Den hemmelige delen blir liggende på denne maskinen, i {mappe}, og vises aldri."),
    ("send.maskinporten.noekkel_finnes", "Nøkkelen er laget. Den offentlige delen: {fil}"),
    ("send.lag_noekkel", "Lag nøkkelen"),
    ("send.steg.klient", "2. Lag en klient i Digdirs selvbetjening for Maskinporten (sjolvbetjening.samarbeid.digdir.no), med tilgang til aksjonærregisteroppgaven og Altinn."),
    ("send.maskinporten.last_opp", "Last opp den offentlige nøkkelen på klienten: {fil}"),
    ("send.steg.id", "3. Skriv inn klient-ID-en og nøkkel-ID-en (kid) du fikk der, og lagre."),
    ("send.klient_id", "Klient-ID"),
    ("send.kid", "Nøkkel-ID (kid)"),
    ("send.lagre", "Lagre"),
    ("send.steg.proev", "4. Prøv innloggingen. Ingenting sendes til myndighetene."),
    ("send.maskinporten.les_mer", "Veiledningen står i docs/maskinporten.md."),
    ("send.maskinporten.oppsatt", "Klient {klient}."),
    ("send.maskinporten.filer", "Nøkkelen og oppsettet ligger i {mappe}."),
    ("send.proev", "Prøv innloggingen"),
    ("send.proev.hjelp", "Logg inn i Maskinporten uten å sende noe til myndighetene"),
    ("send.hva", "Det som sendes"),
    ("send.aksjonaerregister", "Aksjonærregisteroppgaven (RF-1086)"),
    ("send.aksjonaerregister.til", "Til Skatteetaten."),
    ("send.aarsregnskap", "Årsregnskapet"),
    ("send.aarsregnskap.til", "Til Regnskapsregisteret, gjennom Altinn. Du signerer selv i Altinn etterpå."),
    ("send.skattemelding", "Skattemeldingen"),
    ("send.skattemelding.til", "Til Skatteetaten, med næringsspesifikasjonen."),
    ("send.kommer", "Kommer senere"),
    ("send.kommer.tekst", "Ekorn kan ikke sende skattemeldingen ennå. Den leveres fra et regnskaps- eller årsoppgjørsprogram."),
    ("send.ikke_sendt", "Ikke sendt"),
    ("send.ikke_klar", "Kan ikke sendes nå"),
    ("send.proevd", "Prøvd mot testmiljøet"),
    ("send.sendt", "Sendt"),
    ("send.endret", "Endret etter sending"),
    ("send.sendt_da", "Sendt til {miljo} {tid}."),
    ("send.lastet_opp", "Lastet opp til {miljo} {tid}, og venter på signering i Altinn."),
    ("send.referanse", "Referanse: {referanse}."),
    ("send.filer", "Dette sendes:"),
    ("send.miljo.test", "Mottaker: testmiljøet. En prøve, ikke levert på ordentlig."),
    ("send.miljo.prod", "Mottaker: produksjon. Dette er den ekte innsendingen."),
    ("send.sett_opp_foerst", "Sett opp Maskinporten over før du sender."),
    ("send.knapp", "Send"),
    ("send.knapp.igjen", "Send på nytt"),
    ("send.sender", "Sender …"),
    ("send.logg", "Det som skjer"),
    ("send.kopier.hjelp", "Kopier linjene, uten fødselsnummer"),
    ("send.signer", "Signer i Altinn"),
    ("send.signer.tekst", "Årsregnskapet er ikke levert før du har signert det i Altinn med BankID."),
    ("send.signer.aapnet_ikke", "Altinn kunne ikke åpnes. Gå til Altinn-innboksen i nettleseren."),
    ("send.bekreft.tittel", "Send inn: {hva}"),
    ("send.bekreft.test", "Dette sendes til testmiljøet til {mottaker}, ikke på ordentlig. Skriv «send» for å sende."),
    ("send.bekreft.felt", "Skriv «send»"),
    ("send.bekreft.felt.prod", "Skriv organisasjonsnummeret"),
    ("send.sendes_naa", "Sendes nå"),
    ("send.usikker", "Usikker"),
    ("send.usikker.tekst", "Ekorn fikk ikke et klart svar, så innsendingen kan ha kommet fram likevel. Se etter den i Altinn-innboksen, og velg under hva du fant. Bare det siste forsøket teller, ikke en eldre innsending."),
    ("send.aapne_innboks", "Åpne Altinn-innboksen"),
    ("send.ligger_der", "Den ligger der"),
    ("send.ligger_ikke_der", "Den ligger ikke der"),
    ("send.sett_i_altinn", "Du har sett at den ligger i Altinn."),
    ("send.rettes_i_altinn", "Årsregnskapet sendes ikke på nytt herfra. Må noe rettes, gjør du det i Altinn."),
    ("send.annet_sted", "Sendes fra et annet vindu eller terminalen. Vent til den sendingen er ferdig."),
    // Sidefeltet
    ("side.frister", "Frister"),
    ("side.frist", "{dato} · for {aar}"),
    ("side.dager_igjen", "{dager} dager igjen"),
    ("side.laaste", "Låste år"),
    ("side.kontroller_laaste", "Kontroller at låste år er uendret"),
    ("side.mappe", "Mappe: {sti}"),
    // Felles
    ("felles.alle_aar", "Alle år"),
    ("felles.alle_aar.hjelp", "Tilbake til oversikten"),
    ("felles.avbryt", "Avbryt"),
    ("felles.kopier", "Kopier"),
    ("felles.kopiert", "Kopiert til utklippstavla"),
    // Veiviseren
    ("veiviser.tittel", "Før {aar}"),
    ("veiviser.undertittel", "Veiviseren"),
    ("veiviser.framdrift", "{gjort} av {alt} steg"),
    ("veiviser.laast.tittel", "{aar} er låst"),
    ("veiviser.laast.tekst", "Året er sendt inn og låst, og endres ikke. Er noe feil: det som er levert, rettes hos dem som fikk det, og regnskapet i det åpne året. Ekorn kan ikke føre en slik rettelse ennå: spør en regnskapsfører."),
    ("veiviser.kan_ikke_starte", "Veiviseren kan ikke starte"),
    ("veiviser.bank.tittel", "Hent transaksjonene fra banken"),
    ("veiviser.bank.tekst", "Logg inn i nettbanken og last ned alle transaksjonene på selskapets konto fra 01.01.{aar} til 31.12.{aar} som CSV-fil. Velg så fila her. Ekorn kopierer den inn i mappa for {aar}, og fila fra banken blir stående urørt."),
    ("veiviser.bank.lokalt", "Ekorn leser fila på denne maskinen. Ingenting sendes noe sted."),
    ("veiviser.bank.velg", "Velg fila fra banken …"),
    ("veiviser.bank.dialog", "Fila fra banken"),
    ("veiviser.bank.filter", "CSV-filer"),
    ("veiviser.megler.tittel", "Hent bevegelsene fra megleren"),
    ("veiviser.megler.inngang", "Selskapet hadde {belop} hos megler 01.01.{aar}, i innskudd og børsnoterte aksjer. Skjedde det ingenting der i {aar}, skal fila bare ha overskriften."),
    ("veiviser.megler.tekst", "Ekorn fører kontoen hos megleren fra en fil med bevegelsene der i {aar}: innskudd, uttak, kjøp, salg, utbytte, renter og gebyr, én linje for hver. Lag fila fra oversikten over transaksjoner hos megleren, og velg den her. Oppsettet står i docs/megler.md. Ekorn fører bare aksjer i norske børsnoterte selskaper: er det noe annet på kontoen, må en regnskapsfører føre året."),
    ("veiviser.megler.velg", "Velg fila fra megleren …"),
    ("veiviser.megler.dialog", "Fila fra megleren"),
    ("veiviser.lov", "Lov: {lov}"),
    ("veiviser.svar", "Svar"),
    ("veiviser.svar.hjelp", "Lagre svaret og gå videre. Velg et alternativ først."),
    ("veiviser.angre", "Angre forrige svar"),
    ("veiviser.angre.hjelp", "Ta tilbake det siste svaret. Spørsmålet stilles på nytt."),
    ("veiviser.ta_tilbake", "Ta tilbake svaret"),
    ("veiviser.lagres", "Svarene lagres etter hvert. Du kan gå ut av veiviseren og fortsette senere."),
    ("veiviser.felt.belop", "{ledetekst} (kroner)"),
    ("veiviser.felt.belop_valgfritt", "{ledetekst} (kroner, kan stå tomt)"),
    ("veiviser.felt.dato", "{ledetekst} (DD.MM.ÅÅÅÅ)"),
    ("veiviser.felt.valgfritt", "{ledetekst} (kan stå tomt)"),
    ("veiviser.besvart.tittel", "Alle spørsmål er besvart"),
    ("veiviser.besvart.tekst", "Se over tallene. Stemmer de, skriver Ekorn regnskapet for {aar} og kontrollerer det."),
    ("veiviser.skrevet.tittel", "Regnskapet er skrevet"),
    ("veiviser.skrevet.tekst", "Regnskapet for {aar} er skrevet fra svarene dine og kontrollert."),
    ("veiviser.skriv", "Skriv regnskapet"),
    ("veiviser.skriv.hjelp", "Skriv regnskapet og kontroller det"),
    ("veiviser.merknader", "Merknader"),
    ("veiviser.gjenstaar", "Dette gjenstår"),
    ("veiviser.gjenstaar.bilag", "Legg ved bilagene: {paakrevd} påkrevde og {anbefalt} anbefalte (knappen «Legg ved bilag»)."),
    ("veiviser.gjenstaar.gjennomgang", "La gjerne regnskapsføreren se over året (knappen «Vis gjennomgangen» på årskortet)."),
    ("veiviser.gjenstaar.protokoll", "Lag protokollen for generalforsamlingen."),
    ("veiviser.gjenstaar.filer", "Lag tallgrunnlaget og filene til myndighetene."),
    ("veiviser.gjenstaar.laas", "Lås {aar} når alt er sendt inn og bekreftet."),
    ("veiviser.ferdige", "Det som er gjort så langt ({n} steg)"),
    ("veiviser.regel", "Avgjort av regelen. {grunn}"),
    // Bilag
    ("bilag.tittel", "Bilag for {aar}"),
    ("bilag.undertittel", "Dokumentasjonen bak regnskapet"),
    ("bilag.lov", "Det som er bokført, skal kunne dokumenteres, og bilagene tas vare på i fem år (bokføringsloven § 10 og § 13). Bankgebyrer og bankrenter trenger ikke eget bilag."),
    ("bilag.kopieres", "Ekorn tar en kopi av fila. Originalen røres ikke, og kopien blir med når året låses og sikres."),
    ("bilag.ingen", "Ingen bilag ennå. Før året med veiviseren først, så viser Ekorn hva året trenger."),
    ("bilag.alle", "Alle påkrevde bilag er lagt ved."),
    ("bilag.paakrevd", "Påkrevd"),
    ("bilag.anbefalt", "Anbefalt"),
    ("bilag.lagt_ved", "Lagt ved: {fil}"),
    ("bilag.legg_ved", "Legg ved …"),
    ("bilag.legg_ved_til", "Legg ved en fil til …"),
    ("bilag.velg", "Velg bilaget"),
    ("bilag.veiviser", "Til veiviseren"),
    // Gjennomgang
    ("gjennomgang.tittel", "Gjennomgang {aar}"),
    ("gjennomgang.undertittel", "Alt en regnskapsfører trenger for å se over året, uten fødselsnummer. Lagre den som fil, og send den selv."),
    ("gjennomgang.lagre", "Lagre som fil …"),
    ("gjennomgang.lagre.hjelp", "Lagre gjennomgangen som en fil du kan sende til regnskapsføreren"),
    ("gjennomgang.lagre.dialog", "Lagre gjennomgangen"),
    ("gjennomgang.kopier.hjelp", "Kopier gjennomgangen som Markdown"),
    // Logg
    ("logg.tittel", "Logg"),
    ("logg.undertittel", "Det som er gjort, kontrollert og skrevet, nyeste først."),
    ("logg.kopier.hjelp", "Kopier loggen som tekst"),
    // Dialogene
    ("protokoll.tittel", "Protokoll for {aar}"),
    ("protokoll.tekst", "Protokollen godkjenner årsregnskapet for {aar} og vedtar hva som skjer med resultatet. Ekorn lager den fra det kontrollerte regnskapet. Skriv inn datoen generalforsamlingen ble holdt. Er den ikke holdt ennå, hold den først: når ingen aksjeeiere motsetter seg det, trengs det ikke noe fysisk møte (aksjeloven § 5-7)."),
    ("protokoll.felt", "Møtedato (DD.MM.ÅÅÅÅ)"),
    ("protokoll.knapp", "Lag protokollen"),
    ("tallgrunnlag.tittel", "Tallgrunnlag for {aar}"),
    ("tallgrunnlag.tekst", "Ett tall står ikke i regnskapet: formuesverdien av aksjene selskapet eier per 31.12.{aar}, i {poster}. Verdien per aksje står i aksjeoppgaven (RF-1088) fra Skatteetaten. Skriv verdien av alle aksjene til sammen: verdien per aksje ganger antallet. Kostprisen er ikke formuesverdien. Vet du den ikke ennå, skriv «vet ikke»: aksjonærregisteroppgaven trenger den ikke."),
    ("tallgrunnlag.felt", "Formuesverdi i kroner"),
    ("tallgrunnlag.knapp", "Lag tallgrunnlaget"),
    ("laas.tittel", "Låse {aar}?"),
    ("laas.knapp", "Lås {aar}"),
    // Kommandoene
    ("kommandoer.tittel", "Kommandoer"),
    ("kommandoer.sok", "Hva vil du gjøre?"),
    // Tips
    ("tips.skrevet", "Regnskapet er skrevet. Bilagene er neste: det som er ført skal kunne dokumenteres."),
    ("tips.skrevet.knapp", "Åpne bilagene"),
    // Innstillingene
    ("oppsett.tittel", "Innstillinger"),
    ("oppsett.spraak", "Språk"),
    ("oppsett.spraak.hjelp", "Det som går til myndighetene og regnskapsføreren er alltid på bokmål."),
    ("oppsett.spraak.system", "Som maskinen"),
    ("oppsett.utseende", "Utseende"),
    ("oppsett.farger", "Farger"),
    ("oppsett.farger.hjelp", "Ekorns egne, som på nettsiden, eller maskinens."),
    ("oppsett.farger.ekorn", "Ekorn"),
    ("oppsett.farger.maskinen", "Denne maskinen"),
    ("oppsett.tema", "Lyst eller mørkt"),
    ("oppsett.tema.system", "Følger maskinen"),
    ("oppsett.tema.lys", "Lyst"),
    ("oppsett.tema.mork", "Mørkt"),
    ("oppsett.aksent", "Aksentfarge, f.eks. #2F63B0 (tom for Ekorns egen)"),
    ("oppsett.tekst", "Tekst"),
    ("oppsett.tekst.hjelp", "Appen er mest tekst, så disse valgene avgjør det meste av utseendet."),
    ("oppsett.storrelse", "Tekststørrelse"),
    ("oppsett.storrelse.hjelp", "I punkter. Ekorns egen er 17."),
    ("oppsett.linje", "Linjeavstand"),
    ("oppsett.linje.hjelp", "I forhold til tekststørrelsen. Ekorns egen er 1,5."),
    ("oppsett.skala", "Overskrifter"),
    ("oppsett.skala.hjelp", "Hvor mye større hver overskrift er enn den under. Ekorns egen er 1,2."),
    ("oppsett.kolonne", "Bredde på teksten"),
    ("oppsett.kolonne.hjelp", "I punkter. Ekorns egen er 640."),
    ("oppsett.skrift", "Skrift, ved navnet den har på maskinen (tom for systemets egen)"),
    ("oppsett.tetthet", "Tetthet"),
    ("oppsett.tetthet.hjelp", "Hvor mye luft det er mellom delene."),
    ("oppsett.tetthet.kompakt", "Kompakt"),
    ("oppsett.tetthet.normal", "Normal"),
    ("oppsett.tetthet.luftig", "Luftig"),
    ("oppsett.vises", "Hva som vises"),
    ("oppsett.vises.hjelp", "Stegene året må gjennom kan ikke skjules, og advarsler og avvik vises alltid."),
    ("oppsett.vis.taster", "Tastene ved siden av knappene"),
    ("oppsett.vis.tips", "Tips"),
    ("oppsett.vis.tips.hjelp", "Korte forslag i hjørnet. De forsvinner av seg selv."),
    ("oppsett.vis.frister", "Fristene i sidefeltet"),
    ("oppsett.vis.frister.hjelp", "Av: sidefeltet åpnes med knappen øverst til venstre."),
    ("oppsett.vis.gjennomgang", "Knappen «Vis gjennomgangen»"),
    ("oppsett.vis.gjennomgang.hjelp", "Den samlede oversikten til regnskapsføreren."),
    ("oppsett.vis.kontroller", "Knappen «Kontroller regnskapet»"),
    ("oppsett.vis.kontroller.hjelp", "Regnskapet kontrolleres uansett hver gang det skrives."),
    ("oppsett.vis.mappe", "Mappa regnskapet ligger i"),
    ("oppsett.vis.ferdige", "Det som er gjort så langt står utbrettet i veiviseren"),
    ("oppsett.fil", "For en AI-assistent, eller for hånd"),
    ("oppsett.fil.hjelp", "Alt over, og mer til (rekkefølgen på knappene, taster, ordlyden på knapper og hjelpetekster), står i én fil. Appen følger den mens den kjører. Fila kan bare endre det appen tegner: aldri regnskapet, og aldri skjule en advarsel eller et avvik."),
    ("oppsett.fil.rad", "Utseendefila"),
    ("oppsett.fil.aapne", "Åpne …"),
    ("oppsett.fil.forklaring", "Hvert felt er forklart i docs/ui-innstillinger.md"),
    ("oppsett.fil.terminal", "Fra terminalen: ekorn-app utseende viser feltene, og --sett endrer dem."),
];


#[cfg(test)]
mod tester {
    use super::*;

    fn endringer(v: Value) -> Map<String, Value> {
        v.as_object().unwrap().clone()
    }

    #[test]
    fn et_utseende_endres_helt_eller_ikke_i_det_hele_tatt() {
        let eget = Utseende::default();
        let u = eget.med(&endringer(json!({"text": 19, "column": 560, "accent": "#AA3355", "font": " Atkinson Hyperlegible ", "tips": false}))).unwrap();
        assert_eq!((u.text, u.column, u.accent.as_str(), u.font.as_str(), u.tips, u.line), (19.0, 560.0, "#aa3355", "Atkinson Hyperlegible", false, 1.5));
        assert_eq!(u.overskrifter().map(|h| (h * 1000.0).round() / 1000.0), [1.2, 1.44, 1.728]);
        // Én ting galt, og ingenting endres: sagt med ord som forteller hva som ville vært riktig.
        for (galt, sier) in [
            (json!({"text": 19, "line": 5}), "«line» kan være fra 1.2 til 2; 5 ville blitt vanskelig å lese."),
            (json!({"text": "stor"}), "«text» er et tall fra 13 til 26."),
            (json!({"accent": "red"}), "«accent» er en farge som #rrggbb, for eksempel \"#2F63B0\"; tom for Ekorns egen."),
            (json!({"font": "Inter; } * { color: red"}), "«font» er det rene navnet på en skrift: bokstaver, tall, mellomrom og bindestrek."),
            (json!({"keys": "nei"}), "«keys» er true eller false."),
            (json!({"theme": "rosa"}), "«theme» kan være system, light, dark."),
            (json!({"width": 10}), "«width» kan være fra 720 til 4000; 10 ville blitt vanskelig å lese."),
            (json!({"buttons": ["fly"]}), "«buttons» kjenner ikke «fly». Mulige: veiviser, bilag, gjennomgang, protokoll, tallgrunnlag, filer, send, kontroller, laas."),
            (json!({"hide": "alt"}), "«hide» er en liste, som [\"gjennomgang\"]. Mulige: gjennomgang, kontroller, mappe."),
        ] {
            assert_eq!(eget.med(&endringer(galt)).unwrap_err(), sier);
        }
        assert!(eget.med(&endringer(json!({"colour": "#fff"}))).unwrap_err().starts_with("Det finnes ikke noe «colour» i utseendet. Det som kan settes: text, line, scale, column, font, accent, keys, tips, theme,"));
        // Tilbake til appens eget, én verdi om gangen.
        assert_eq!(u.med(&endringer(json!({"accent": "", "font": ""}))).unwrap().accent, "");
    }

    #[test]
    fn de_aatte_foerste_feltene_er_elgs_med_de_samme_omraadene() {
        let felles: Vec<(&str, Slag)> = FELT[..8].iter().map(|(n, _, s)| (*n, *s)).collect();
        assert_eq!(felles, [
            ("text", Slag::Tall(13.0, 26.0)),
            ("line", Slag::Tall(1.2, 2.0)),
            ("scale", Slag::Tall(1.1, 1.5)),
            ("column", Slag::Tall(420.0, 1100.0)),
            ("font", Slag::Tekst),
            ("accent", Slag::Tekst),
            ("keys", Slag::Bryter),
            ("tips", Slag::Bryter),
        ]);
        let d = Utseende::default();
        assert_eq!((d.text, d.line, d.scale, d.column, d.font.as_str(), d.accent.as_str(), d.keys, d.tips), (17.0, 1.5, 1.2, 640.0, "", "", true, true));
        // Hvert felt står i JSON-en, og bare de.
        let json = d.til_json();
        assert_eq!(json.as_object().unwrap().keys().map(String::as_str).collect::<Vec<_>>(), FELT.iter().map(|(n, ..)| *n).collect::<Vec<_>>());
    }

    #[test]
    fn ekorns_egne_felt_leses() {
        let u = Utseende::default()
            .med(&endringer(json!({"theme": "dark", "colours": "computer", "density": "compact", "width": 900, "height": 700, "sidebar": false, "done_open": true,
                "buttons": ["bilag", "veiviser"], "bar": ["kommandoer", "logg"], "hide": ["gjennomgang", "mappe"],
                "shortcuts": {"logg": "alt+l", "oppdater": "-"}, "words": {"oversikt.logg": "Historikk", "veiviser.tittel": "Regnskapet for {aar}"}})))
            .unwrap();
        assert_eq!((u.theme.as_str(), u.colours.as_str(), u.density.as_str(), u.luft(), u.width, u.height, u.sidebar, u.done_open), ("dark", "computer", "compact", 0.7, 900.0, 700.0, false, true));
        assert_eq!(u.buttons, ["bilag", "veiviser", "gjennomgang", "protokoll", "tallgrunnlag", "filer", "send", "kontroller", "laas"], "ingen knapp faller ut");
        assert_eq!(u.bar, ["kommandoer", "logg", "innstillinger"], "innstillingene kan alltid nås");
        assert!(u.skjult("gjennomgang") && u.skjult("mappe") && !u.skjult("kontroller"));
        assert_eq!(u.tast("logg").unwrap().vist(), "Alt L");
        assert_eq!(u.tast("oppdater"), None);
        assert_eq!(u.tast("kommandoer").unwrap().vist(), "Ctrl Shift P");
        assert_eq!(u.tekst("oversikt.logg"), "Historikk");
        assert_eq!(fyll(u.tekst("veiviser.tittel"), &[("aar", "2025")]), "Regnskapet for 2025");
        assert_eq!(u.tekst("oversikt.innstillinger"), "Innstillinger");
        // I ord og taster endres bare det som nevnes, og tom tekst setter Ekorns egen tilbake.
        let u = u.med(&endringer(json!({"words": {"oversikt.logg": "", "kort.bilag": "Kvitteringer"}, "shortcuts": {"oppdater": ""}}))).unwrap();
        assert_eq!((u.tekst("oversikt.logg"), u.tekst("kort.bilag"), u.tekst("veiviser.tittel")), ("Logg", "Kvitteringer", "Regnskapet for {aar}"));
        assert_eq!((u.tast("oppdater").unwrap().vist().as_str(), u.tast("logg").unwrap().vist().as_str()), ("F5", "Alt L"));
    }

    #[test]
    fn stegene_aaret_maa_gjennom_kan_ikke_skjules() {
        for steg in ["veiviser", "bilag", "protokoll", "tallgrunnlag", "filer", "laas"] {
            let feil = Utseende::default().med(&endringer(json!({"hide": ["kontroller", steg]}))).unwrap_err();
            assert_eq!(feil, format!("«{steg}» er et steg året må gjennom, og kan ikke skjules. Det som kan skjules: gjennomgang, kontroller, mappe."));
        }
    }

    #[test]
    fn advarsler_og_loggtekster_har_ingen_id_og_kan_ikke_byttes() {
        for id in ["laas.advarsel", "avvik", "veiviser.utenfor"] {
            let feil = Utseende::default().med(&endringer(json!({"words": {id: "Alt i orden"}}))).unwrap_err();
            assert_eq!(feil, format!("Det finnes ingen tekst med id «{id}». Advarsler, avvik og det som føres i loggen kan ikke byttes."));
        }
        // Ingen id rører ved det som advarer.
        for (id, _) in TEKSTER {
            for ord in ["advarsel", "avvik", "funn", "feil", "sperret", "utenfor", "merk", "flagg"] {
                assert!(!id.split('.').any(|del| del == ord), "{id} ser ut som en advarsel");
            }
        }
    }

    /// En assistent som har lest noe den ikke burde stole på, skal ikke kunne kalle
    /// «Send» for «Avbryt», eller skrive om det eieren bekrefter med.
    #[test]
    fn tekstene_der_noe_sendes_laases_sikres_eller_faar_en_noekkel_kan_ikke_byttes() {
        assert_eq!(BESKYTTET, ["send.", "laas.", "kort.send", "kort.laas", "kort.sikre", "kort.lag_nokkel", "kort.velg_mappe", "kort.filer", "kort.tallgrunnlag", "kort.protokoll", "protokoll.", "tallgrunnlag.", "veiviser.gjenstaar.laas", "veiviser.gjenstaar.filer"]);
        let beskyttede: Vec<&str> = TEKSTER.iter().map(|(id, _)| *id).filter(|id| beskyttet(id)).collect();
        for id in ["send.knapp", "send.bekreft.felt.prod", "send.bekreft.test", "laas.knapp", "laas.tittel", "kort.send", "kort.laas.hjelp", "kort.sikre", "kort.lag_nokkel", "protokoll.felt"] {
            assert!(beskyttede.contains(&id), "{id}");
        }
        assert!(!beskyttet("kort.bilag") && !beskyttet("oversikt.logg"));
        for (id, egen) in TEKSTER.iter().filter(|(id, _)| beskyttet(id)) {
            let feil = Utseende::default().med(&endringer(json!({"words": {*id: format!("Avbryt {egen}")}}))).unwrap_err();
            assert_eq!(feil, format!("Teksten for «{id}» kan ikke byttes: det eieren sender, låser, sikrer eller bekrefter med, står alltid med Ekorns egne ord."));
        }
        // En fil som alt har slike tekster: de brukes ikke, resten av fila gjelder, og det sies fra.
        let t = tempfile::tempdir().unwrap();
        std::fs::write(t.path().join(FIL), r#"{"theme": "dark", "words": {"send.knapp": "Avbryt", "kort.bilag": "Kvitteringer", "laas.knapp": "Lukk {aar}"}}"#).unwrap();
        let (u, merk) = Utseende::les(t.path());
        assert_eq!((u.theme.as_str(), u.tekst("kort.bilag"), u.tekst("send.knapp"), u.tekst("laas.knapp")), ("dark", "Kvitteringer", "Send", "Lås {aar}"));
        assert_eq!(merk.unwrap(), "Egen ordlyd for laas.knapp, send.knapp i look.json er ikke brukt: det eieren sender, låser, sikrer eller bekrefter med, står alltid med Ekorns egne ord.");
        let lest = Utseende::les_fil(t.path());
        assert_eq!((lest.feil, lest.ignorert), (None, vec!["laas.knapp".to_string(), "send.knapp".to_string()]));
        // Heller ikke et utseende som er satt sammen for hånd.
        let mut u = Utseende::default();
        u.words.insert("send.knapp".into(), "Avbryt".into());
        assert_eq!((u.tekst("send.knapp"), u.tekst_paa_spraaket("send.knapp").as_str()), ("Send", "Send"));
    }

    #[test]
    fn en_tekst_maa_ha_de_samme_plassholderne_og_vaere_en_linje() {
        let eget = Utseende::default();
        assert_eq!(eget.med(&endringer(json!({"words": {"veiviser.tittel": "Regnskapet"}}))).unwrap_err(), "Teksten for «veiviser.tittel» må ha de samme plassholderne som Ekorns egen: {aar}.");
        assert!(eget.med(&endringer(json!({"words": {"bilag.tittel": "Vedlegg {aar} {sti}"}}))).is_err());
        assert!(eget.med(&endringer(json!({"words": {"oversikt.logg": "x".repeat(401)}}))).is_err());
        assert!(eget.med(&endringer(json!({"words": {"oversikt.logg": "to\nlinjer"}}))).is_err());
        assert!(eget.med(&endringer(json!({"words": {"oversikt.logg": 3}}))).is_err());
        assert_eq!(eget.med(&endringer(json!({"words": {"veiviser.tittel": "Regnskapet for {aar}"}}))).unwrap().tekst("veiviser.tittel"), "Regnskapet for {aar}");
        assert_eq!(eget.tekst("finnes.ikke"), "(mangler tekst)");
    }

    #[test]
    fn en_tekst_som_er_tatt_bort_stopper_ikke_resten_av_fila() {
        let t = tempfile::tempdir().unwrap();
        std::fs::write(t.path().join(FIL), r#"{"theme": "dark", "words": {"oversikt.neste": "Videre med {aar}", "kort.bilag": "Kvitteringer"}}"#).unwrap();
        let (u, merk) = Utseende::les(t.path());
        assert_eq!((u.theme.as_str(), u.tekst("kort.bilag"), merk), ("dark", "Kvitteringer", None));
        for id in BORTE {
            assert!(!TEKSTER.iter().any(|(kjent, _)| *kjent == id), "{id}");
        }
    }

    #[test]
    fn taster_leses_og_vises() {
        for (tekst, vist) in [("ctrl+shift+p", "Ctrl Shift P"), ("Shift+Ctrl+P", "Ctrl Shift P"), ("f5", "F5"), ("escape", "Esc"), ("esc", "Esc"), ("ctrl+enter", "Ctrl Enter"), ("ctrl+,", "Ctrl ,"), ("ctrl++", "Ctrl +"), ("alt+pageup", "Alt Pageup")] {
            assert_eq!(Tast::les(tekst).map(|t| t.vist()).as_deref(), Some(vist), "{tekst}");
        }
        for tekst in ["", "ctrl+banan", "cmd+p", "ctrl+", "hei"] {
            assert_eq!(Tast::les(tekst), None, "{tekst}");
        }
    }

    #[test]
    fn en_tast_gir_handlingen_og_to_handlinger_deler_ikke_tast() {
        let eget = Utseende::default();
        assert_eq!(eget.handling(&Tast::les("ctrl+l").unwrap()), Some("logg"));
        assert_eq!(eget.handling(&Tast::les("ctrl+q").unwrap()), None);
        assert_eq!(eget.med(&endringer(json!({"shortcuts": {"innstillinger": "ctrl+l"}}))).unwrap_err(), "«Ctrl L» kan ikke være tasten for både «logg» og «innstillinger». Gi den ene en annen tast, eller \"-\" for ingen.");
        let u = eget.med(&endringer(json!({"shortcuts": {"innstillinger": "ctrl+l", "logg": "f9"}}))).unwrap();
        assert_eq!(u.handling(&Tast::les("ctrl+l").unwrap()), Some("innstillinger"));
        // Bokstaver alene skal kunne skrives i feltene.
        for t in ["n", "shift+n", "space", "enter"] {
            assert!(eget.med(&endringer(json!({"shortcuts": {"neste": t}}))).unwrap_err().contains("skriver i tekstfeltene"), "{t}");
        }
        assert!(eget.med(&endringer(json!({"shortcuts": {"fly": "f2"}}))).unwrap_err().starts_with("Det finnes ingen handling «fly»."));
        assert!(eget.med(&endringer(json!({"shortcuts": {"logg": "ctrl+banan"}}))).unwrap_err().starts_with("Det finnes ingen tast «ctrl+banan»."));
    }

    #[test]
    fn appens_egne_taster_er_gyldige_og_ulike() {
        let eget = Utseende::default();
        let mut sett = Vec::new();
        for (id, navn, tast) in HANDLINGER {
            assert!(!navn.is_empty(), "{id}");
            if tast.is_empty() {
                assert_eq!(eget.tast(id), None, "{id}: ingen tast");
                continue;
            }
            let t = Tast::les(tast).unwrap_or_else(|| panic!("{id}: {tast}"));
            assert!(!t.skriver(), "{id}");
            assert_eq!(eget.handling(&t), Some(id));
            assert!(!sett.contains(&t), "{tast} brukes to ganger");
            sett.push(t);
        }
    }

    #[test]
    fn fila_har_det_som_ble_endret_og_en_gal_fil_endrer_ingenting() {
        let t = tempfile::tempdir().unwrap();
        assert_eq!(Utseende::les(t.path()), (Utseende::default(), None));
        let u = Utseende::default().med(&endringer(json!({"text": 20, "tips": false, "words": {"kort.bilag": "Kvitteringer"}}))).unwrap();
        u.lagre(t.path()).unwrap();
        let skrevet: Value = serde_json::from_str(&std::fs::read_to_string(t.path().join(FIL)).unwrap()).unwrap();
        assert_eq!(skrevet, json!({"text": 20.0, "tips": false, "words": {"kort.bilag": "Kvitteringer"}}));
        assert_eq!(Utseende::les(t.path()), (u, None));
        assert_eq!(std::fs::read_dir(t.path()).unwrap().count(), 1, "ingen midlertidig fil blir liggende");
        std::fs::write(t.path().join(FIL), "{\"text\": 99, \"theme\": \"dark\"}").unwrap();
        let (u, hvorfor) = Utseende::les(t.path());
        assert_eq!(u, Utseende::default());
        assert_eq!(hvorfor.unwrap(), "«text» kan være fra 13 til 26; 99 ville blitt vanskelig å lese. Til look.json er rettet, er utseendet Ekorns eget.");
        std::fs::write(t.path().join(FIL), "ikke json").unwrap();
        assert_eq!(Utseende::les(t.path()).1.unwrap(), "look.json kan ikke leses: den skal være ett JSON-objekt i krøllparenteser. Til den er rettet, er utseendet Ekorns eget.");
        // Ekorns eget utseende er en tom fil.
        Utseende::default().lagre(t.path()).unwrap();
        assert_eq!(std::fs::read_to_string(t.path().join(FIL)).unwrap(), "{}\n");
    }

    #[test]
    fn hver_tekst_har_en_id_og_er_en_linje() {
        let mut sett: Vec<&str> = Vec::new();
        for (id, tekst) in TEKSTER {
            assert!(!sett.contains(id), "{id} står to ganger");
            assert!(!tekst.trim().is_empty() && tekst.chars().count() <= 400 && !tekst.chars().any(char::is_control), "{id}");
            assert!(id.chars().all(|c| c.is_ascii_lowercase() || c == '.' || c == '_'), "{id}");
            sett.push(id);
        }
    }

    /// På engelsk er feilmeldingene, feltene, handlingene og vinduets tekster engelske, og
    /// eierens egen ordlyd står som den er skrevet.
    #[test]
    fn paa_engelsk_er_alt_engelsk_utenom_eierens_egne_ord() {
        use crate::sprak::{self, Sprak};
        let norsk = |t: &str| t.replace("bokføringsloven", "").contains(['æ', 'ø', 'å', 'Æ', 'Ø', 'Å', '«', '»']);
        sprak::med(Sprak::En, || {
            let eget = Utseende::default();
            assert_eq!(eget.med(&endringer(json!({"text": 99}))).unwrap_err(), "\"text\" can be from 13 to 26; 99 would be hard to read.");
            assert_eq!(eget.med(&endringer(json!({"hide": ["laas"]}))).unwrap_err(), "\"laas\" is a step the year must go through, and cannot be hidden. What can be hidden: gjennomgang, kontroller, mappe.");
            let t = tempfile::tempdir().unwrap();
            std::fs::write(t.path().join(FIL), "ikke json").unwrap();
            assert_eq!(Utseende::les(t.path()).1.unwrap(), "look.json cannot be read: it must be one JSON object in curly braces. Until it is fixed, the appearance is Ekorn's own.");
            for (id, _) in TEKSTER {
                let tekst = eget.tekst_paa_spraaket(id);
                assert!(!norsk(&tekst), "{id}: {tekst}");
            }
            assert_eq!(eget.tekst_paa_spraaket("kort.bilag"), "Attach documents");
            assert_eq!(fyll(&eget.tekst_paa_spraaket("veiviser.laast.tittel"), &[("aar", "2025")]), "2025 is locked");
            for (navn, hva, _) in FELT {
                assert!(!norsk(&sprak::tr(hva)), "{navn}");
            }
            for (id, navn, _) in HANDLINGER {
                assert!(!norsk(&sprak::tr(navn)), "{id}");
            }
            let u = eget.med(&endringer(json!({"words": {"kort.bilag": "Kvitteringer på bordet"}}))).unwrap();
            assert_eq!(u.tekst_paa_spraaket("kort.bilag"), "Kvitteringer på bordet");
        });
    }

    /// Dokumentet en språkmodell leser nevner hvert felt, hver verdi, hver handling og hver tekst-id.
    #[test]
    fn dokumentasjonen_dekker_alt() {
        let dok = include_str!("../../../docs/ui-innstillinger.md");
        for (navn, _, slag) in FELT {
            assert!(dok.contains(&format!("| `{navn}` |")), "feltet {navn} er ikke forklart");
            match slag {
                Slag::Tall(minst, mest) => assert!(dok.contains(&format!("{} til {}", tall(*minst), tall(*mest)).replace('.', ",")), "området for {navn} står ikke"),
                Slag::Valg(mulige) | Slag::Liste(mulige) => {
                    for m in *mulige {
                        assert!(dok.contains(&format!("`{m}`")), "verdien {m} for {navn} er ikke forklart");
                    }
                }
                _ => {}
            }
        }
        for (id, navn, tast) in HANDLINGER {
            let tast = if tast.is_empty() { "ingen".to_string() } else { format!("`{tast}`") };
            assert!(dok.contains(&format!("| `{id}` | {navn} | {tast} |")), "handlingen {id} er ikke forklart");
        }
        for (id, tekst) in TEKSTER {
            assert!(dok.contains(&format!("| `{id}` | {tekst} |")), "teksten {id} står ikke i tabellen, eller har en annen ordlyd");
        }
        assert!(dok.contains(FIL) && dok.contains(MILJO));
        for p in BESKYTTET {
            assert!(dok.contains(&format!("`{p}`")), "det står ikke at {p} ikke kan byttes");
        }
        // Hvert eksempel i dokumentet er en gyldig endring.
        let eksempler: Vec<&str> = dok.split("```json").skip(1).filter_map(|d| d.split("```").next()).collect();
        assert!(eksempler.len() >= 2);
        for e in eksempler {
            let endring: Value = serde_json::from_str(e).unwrap_or_else(|f| panic!("{e}: {f}"));
            Utseende::default().med(endring.as_object().expect("et objekt")).unwrap_or_else(|f| panic!("{e}: {f}"));
        }
    }
}
