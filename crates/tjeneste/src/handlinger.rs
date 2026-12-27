//! Kommandoene. Hver gjør det samme som knappen i GTK-appen, med kjernens egne steg
//! (`ekorn_core::vindu`). Et låst år endres aldri, og ingenting går ut av maskinen uten at
//! en kommando ber om det: søket i Brønnøysundregistrene, Maskinporten, sendingen og
//! lagringsstedene, som alle er jobber i egne tråder.

use std::path::{Path, PathBuf};

use ekorn_core::lager::Oppsett as Lageroppsett;
use ekorn_core::sending::{oppsett as mp, Miljo};
use ekorn_core::utseende::{self, Utseende};
use ekorn_core::vindu::innsending::{self as inn, Klar, Oppsett};
use ekorn_core::vindu::lager as vl;
use ekorn_core::vindu::{oversikt, sider, skjema as vs, steg};
use ekorn_core::{i_dag, kjerne, laas, logg, tr};
use serde_json::{json, Value};

use crate::{hva, App, Etter, Msg, Req};

/// Skjermene. Alle utenom `oversikt` og `lagring` gjelder ett år.
pub(crate) const SKJERMER: [&str; 7] = ["oversikt", "veiviser", "bilag", "gjennomgang", "logg", "send", "lagring"];

fn tekst(r: Result<String, String>) -> Result<Value, String> {
    r.map(Value::String)
}

/// Dialogen der eieren skriver det `b.skrives` sier, før `cmd` gjøres med `args` og det
/// eieren skrev som `bekreftelse`. Appen viser den, og fyller aldri inn noe selv. Kan det
/// dialogen viser endres mens den står åpen, har `args` også avtrykket av det.
fn bekreftdialog(u: &Utseende, hva: &str, b: &steg::Bekreft, cmd: &str, mut args: Value) -> Value {
    if !b.avtrykk.is_empty() {
        args["avtrykk"] = json!(b.avtrykk);
    }
    json!({"hva": hva, "tittel": b.tittel, "tekst": b.tekst, "felt": b.felt, "skrives": b.skrives, "knapp": b.knapp, "avbryt": ekorn_core::vindu::t(u, "felles.avbryt"),
           "ekte": true, "cmd": cmd, "args": args, "svarfelt": "bekreftelse"})
}

/// Det som ikke kan angres, eller som gir andre noe (låsen, produksjon, nøklene og nye steder
/// for kopiene), gjøres bare med eierens egen bekreftelse fra en dialog i appen: uten den
/// kommer dialogen tilbake, og ingenting er gjort. En linje på standard inn alene er ikke nok.
fn krev(u: &Utseende, r: &Req, hva: &str, b: &steg::Bekreft, cmd: &str, args: Value) -> Option<Value> {
    (!b.godtar(&r.bekreftelse)).then(|| json!({"dialog": bekreftdialog(u, hva, b, cmd, args)}))
}

fn laasbekreftelse(u: &Utseende, rot: &Path, aar: i32) -> Result<steg::Bekreft, String> {
    let a = aar.to_string();
    let (tekst, avtrykk) = steg::laas_spoersmaal(rot, aar, &i_dag().to_string())?;
    Ok(steg::Bekreft { avtrykk, ..steg::Bekreft::ny(ekorn_core::vindu::tf(u, "laas.tittel", &[("aar", &a)]), tekst, a.clone(), ekorn_core::vindu::tf(u, "laas.knapp", &[("aar", &a)])) })
}

fn produksjonsbekreftelse() -> steg::Bekreft {
    let (tittel, tekst, knapp) = inn::til_produksjon_spoersmaal();
    steg::Bekreft::ny(tittel, tekst, tr!("produksjon"), knapp)
}

fn noekkelbekreftelse(tittel: String, tekst: String, knapp: String) -> steg::Bekreft {
    steg::Bekreft::ny(tittel, tekst, tr!("nøkkel"), knapp)
}

/// Før et nytt sted får kopiene av regnskapet: hvor, og at eieren har valgt det selv.
fn stedbekreftelse(hvor: &str) -> steg::Bekreft {
    steg::Bekreft::ny(tr!("Legge til et sted for kopiene?"), tr!("De krypterte kopiene av regnskapet sendes også hit: {hvor}. Legg det bare til hvis du selv har valgt stedet.", hvor), tr!("legg til"), tr!("Legg til"))
}

/// Før en liste fra et lagringssted tas i bruk på en ny maskin: selskapet, datoen og årene.
fn listebekreftelse([tittel, tekst, knapp]: [String; 3]) -> steg::Bekreft {
    steg::Bekreft::ny(tittel, tekst, tr!("bruk"), knapp)
}

fn mangler(felt: &str) -> String {
    format!("Missing field {felt:?}.")
}

fn sti(r: &Req) -> Result<PathBuf, String> {
    if r.path.trim().is_empty() {
        return Err(mangler("path"));
    }
    Ok(PathBuf::from(&r.path))
}

/// Det skjemaet sendte: feltene, aksjonærene og eierpostene, lest og sjekket mot det som er
/// lagret i mappa.
fn skjema_av(rot: &Path, r: &Req) -> (ekorn_core::skjema::Skjema, Vec<(String, String)>) {
    let verdi = |id: &str| r.felt.get(id).cloned().unwrap_or_default();
    let (aksjonaerer, poster) = (lesere(&r.aksjonaerer), lesere(&r.poster));
    let aksjonaerer: Vec<vs::Leser> = aksjonaerer.iter().map(|p| p.as_ref()).collect();
    let poster: Vec<vs::Leser> = poster.iter().map(|p| p.as_ref()).collect();
    vs::feil(rot, &verdi, &aksjonaerer, &poster)
}

/// En leser per rad i en liste fra skjemaet.
fn lesere(l: &[std::collections::BTreeMap<String, String>]) -> Vec<Box<dyn Fn(&str) -> String + '_>> {
    l.iter().map(|p| Box::new(move |id: &str| p.get(id).cloned().unwrap_or_default()) as Box<dyn Fn(&str) -> String>).collect()
}

fn feilene(feil: &[(String, String)]) -> Value {
    json!(feil.iter().map(|(id, tekst)| json!({"id": id, "tekst": tekst, "gruppe": vs::gruppe(id)})).collect::<Vec<_>>())
}

/// Det som er lagret fra før når skjemaet åpnes igjen, uten fødselsnumrene: `fnr_lagret`
/// sier for hver aksjonær om et fødselsnummer står i fila.
fn lagret_json(rot: &Path) -> Value {
    let Some(s) = vs::lagret(rot) else { return Value::Null };
    let kart = |v: Vec<(&'static str, String)>| v.into_iter().map(|(id, t)| (id.to_string(), Value::String(t))).collect::<serde_json::Map<_, _>>();
    json!({
        "felt": kart(vs::feltverdier(&s)),
        "aksjonaerer": s.aksjonaerer.iter().map(|a| kart(vs::aksjonaer_verdier(a))).collect::<Vec<_>>(),
        "fnr_lagret": s.aksjonaerer.iter().map(|a| ekorn_core::skjema::har_lagret_fnr(rot, &a.navn)).collect::<Vec<_>>(),
        "poster": s.eierposter.iter().map(|p| kart(vs::post_verdier(p))).collect::<Vec<_>>(),
    })
}

impl App {
    pub(crate) fn rot(&self) -> Result<PathBuf, String> {
        self.rot.clone().ok_or_else(|| "No folder is open: send \"open\" with \"path\" first.".to_string())
    }

    fn aar(&self, r: &Req) -> Result<i32, String> {
        r.aar.ok_or_else(|| mangler("aar"))
    }

    /// Et år som skal endres: aldri et låst.
    fn aapent(&self, r: &Req) -> Result<(PathBuf, i32), String> {
        let (rot, aar) = (self.rot()?, self.aar(r)?);
        if laas::er_laast(&rot, aar) {
            return Err(tr!("{aar} er låst: året er sendt inn, og endres aldri. En feil rettes med et bilag i det åpne året.", aar));
        }
        Ok((rot, aar))
    }

    /// Svaret på årskortet, og i loggen.
    fn meld(&mut self, hva: &str, aar: i32, r: Result<String, String>) -> Result<Value, String> {
        let rot = self.rot()?;
        let mut r = r;
        if let Err(e) = logg::foer_svar(&rot, hva, Some(aar), &r) {
            let merk = tr!("Merk: {e}", e);
            r = r.map(|t| format!("{t}\n{merk}")).map_err(|t| format!("{t}\n{merk}"));
        }
        self.meldinger.insert(aar, match &r {
            Ok(t) => (hva.into(), t.clone(), false),
            Err(t) => (hva.into(), t.clone(), true),
        });
        tekst(r)
    }

    /// Svaret øverst på skjermen som er åpen, og i loggen.
    fn kvitter(&mut self, hva: &str, aar: Option<i32>, r: Result<String, String>) -> Result<Value, String> {
        let rot = self.rot()?;
        let _ = logg::foer_svar(&rot, hva, aar, &r);
        self.kvittering = Some(match &r {
            Ok(t) => (t.clone(), false),
            Err(t) => (t.clone(), true),
        });
        tekst(r)
    }

    fn vis(&mut self, skjerm: &str, aar: i32) -> Result<Value, String> {
        let Some(s) = SKJERMER.iter().find(|s| **s == skjerm) else { return Err(format!("Unknown screen {skjerm:?}. One of: {}.", SKJERMER.join(", "))) };
        self.skjerm = s;
        self.aar = aar;
        self.kvittering = None;
        Ok(Value::Null)
    }

    /// Det knappen med denne id-en på årskortet gjør. Et steg som trenger et svar fra
    /// eieren først, gir dialogen tilbake (`{"dialog": …}`), og gjør ingenting.
    fn knapp(&mut self, knapp: &str, aar: i32) -> Result<Value, String> {
        let rot = self.rot()?;
        match knapp {
            "veiviser" | "bilag" | "gjennomgang" | "send" => self.vis(knapp, aar),
            "protokoll" | "tallgrunnlag" | "laas" | "merknader" => {
                if knapp == "tallgrunnlag" {
                    // Uten aksjer per 31.12 er formuesverdien 0: ingenting å spørre om.
                    if let steg::Tallgrunnlag::Ferdig(r) = steg::tallgrunnlag(&rot, aar, None) {
                        return self.meld("config", aar, r);
                    }
                }
                if knapp == "laas" {
                    if let Err(e) = steg::laas_spoersmaal(&rot, aar, &i_dag().to_string()) {
                        return self.meld("laas", aar, Err(e));
                    }
                }
                Ok(json!({"dialog": self.dialog(knapp, Some(aar), &Req::default())?}))
            }
            "filer" => self.meld("innsending", aar, steg::innsending(&rot, aar, &i_dag().to_string())),
            "kontroller" => self.meld("sjekk", aar, steg::kontroller(&rot, aar, &i_dag().to_string())),
            _ => Err(format!("Unknown button {knapp:?}.")),
        }
    }

    /// Dialogene: det eieren ser før et steg gjøres. Ingenting endres.
    pub(crate) fn dialog(&self, hva_: &str, aar: Option<i32>, r: &Req) -> Result<Value, String> {
        let u = &self.u;
        let t = |id: &str| ekorn_core::vindu::t(u, id);
        let tf = |id: &str, v: &[(&str, &str)]| ekorn_core::vindu::tf(u, id, v);
        let aar_ = || aar.ok_or_else(|| mangler("aar"));
        Ok(match hva_ {
            "protokoll" => {
                let a = aar_()?;
                let (at, neste) = (a.to_string(), (a + 1).to_string());
                json!({"hva": hva_, "aar": a, "tittel": tf("protokoll.tittel", &[("aar", &at)]), "tekst": tf("protokoll.tekst", &[("aar", &at), ("neste", &neste)]), "felt": t("protokoll.felt"), "knapp": t("protokoll.knapp"), "avbryt": t("felles.avbryt"), "cmd": "protokoll", "svarfelt": "dato"})
            }
            "tallgrunnlag" => {
                let a = aar_()?;
                let at = a.to_string();
                let poster = match steg::tallgrunnlag(&self.rot()?, a, None) {
                    steg::Tallgrunnlag::Spoer(p) => p.join(", "),
                    steg::Tallgrunnlag::Ferdig(_) => String::new(),
                };
                json!({"hva": hva_, "aar": a, "tittel": tf("tallgrunnlag.tittel", &[("aar", &at)]), "tekst": tf("tallgrunnlag.tekst", &[("aar", &at), ("poster", &poster)]), "felt": t("tallgrunnlag.felt"), "knapp": t("tallgrunnlag.knapp"), "avbryt": t("felles.avbryt"), "cmd": "tallgrunnlag", "svarfelt": "verdi"})
            }
            "laas" => {
                let a = aar_()?;
                let mut d = bekreftdialog(u, hva_, &laasbekreftelse(u, &self.rot()?, a)?, "laas", json!({"aar": a}));
                d["aar"] = json!(a);
                d
            }
            "merknader" => {
                let a = aar_()?;
                let (tittel, merknader) = ekorn_core::vindu::regnskapsforer::merknader(&self.rot()?, a);
                json!({"hva": hva_, "aar": a, "tittel": tittel, "lukk": ekorn_core::vindu::lukk(), "merknader": merknader.iter().map(|m| json!({
                    "nr": m.nr, "overskrift": m.overskrift, "tekst": m.tekst,
                    "ta_tilbake": m.ta_tilbake.as_ref().map(|(id, knapp, hjelp)| json!({"svar": id, "knapp": knapp, "hjelp": hjelp})),
                })).collect::<Vec<_>>()})
            }
            "brev" => {
                let (tittel, tekst, valg) = oversikt::brev_spoersmaal();
                json!({"hva": hva_, "tittel": tittel, "tekst": tekst, "valg": valg.iter().map(|(id, navn)| json!({"hva": id, "knapp": navn})).collect::<Vec<_>>(), "avbryt": t("felles.avbryt"), "cmd": "brev"})
            }
            "bytt_selskap" => {
                let (tittel, tekst, andre, velg) = oversikt::bytt_selskap(&self.rot()?);
                json!({"hva": hva_, "tittel": tittel, "tekst": tekst, "mapper": andre.iter().map(|(m, navn)| json!({"path": m, "navn": navn})).collect::<Vec<_>>(), "velg": velg, "velg_dialog": tr!("Mappa til selskapet"), "avbryt": t("felles.avbryt"), "cmd": "open"})
            }
            "send" => {
                let (rot, a, h) = (self.rot()?, aar_()?, hva(&r.dokument)?);
                let miljo = self.miljo();
                let Klar::Ja { org, filer, avtrykk } = inn::klar(&rot, a, h, miljo, u) else { return Err(self.sperret(&rot, a, h)) };
                let b = inn::bekreftelse(a, h, miljo, &org, &filer, u);
                // Det eieren skal skrive: `send` i testmiljøet, organisasjonsnummeret i produksjon.
                json!({"hva": hva_, "aar": a, "dokument": h.navn(), "tittel": b.tittel, "tekst": b.tekst, "felt": b.felt, "knapp": b.knapp, "ekte": b.ekte, "avbryt": t("felles.avbryt"),
                       "miljo": miljo.navn(), "skrives": if miljo == Miljo::Prod { org } else { "send".into() }, "cmd": "send", "args": {"aar": a, "hva": h.navn(), "avtrykk": avtrykk}, "svarfelt": "bekreftelse"})
            }
            "til_produksjon" => bekreftdialog(u, hva_, &produksjonsbekreftelse(), "send_miljo", json!({"miljo": "produksjon"})),
            "skjema" => {
                let rot = self.rot()?;
                if !ekorn_core::skjema::kan_fylles(&rot) {
                    return Err(vs::allerede_fylt());
                }
                let tk = vs::tekster();
                let felt = |f: &vs::Felt| json!({"id": f.id, "ledetekst": f.ledetekst, "slag": f.slag});
                json!({"hva": hva_,
                    "tittel": tk.tittel, "finn_tittel": tk.finn_tittel, "finn_beskrivelse": tk.finn_beskrivelse, "sokefelt": tk.sokefelt, "sok": tk.sok, "velg": tk.velg,
                    "grupper": vs::grupper().iter().map(|g| json!({"id": g.id, "tittel": g.tittel, "beskrivelse": g.beskrivelse, "felt": g.felt.iter().map(felt).collect::<Vec<_>>()})).collect::<Vec<_>>(),
                    "aksjonaerfelt": vs::aksjonaerfelt().iter().map(felt).collect::<Vec<_>>(), "aksjonaer_titler": (1..=20).map(vs::aksjonaer_tittel).collect::<Vec<_>>(),
                    "ny_aksjonaer": tk.ny_aksjonaer, "fjern": tk.fjern, "fnr_lagret_ledetekst": vs::fnr_lagret(),
                    "hent_regnskap": tk.hent_regnskap, "hent_regnskap_hjelp": tk.hent_regnskap_hjelp,
                    "poster_tittel": tk.poster_tittel, "poster_beskrivelse": tk.poster_beskrivelse, "postfelt": vs::postfelt().iter().map(felt).collect::<Vec<_>>(),
                    "post_titler": (1..=20).map(vs::post_tittel).collect::<Vec<_>>(),
                    "ny_post": tk.ny_post, "lagre": tk.lagre, "avbryt": tk.avbryt, "bare_malen": tk.bare_malen,
                    "forkast_tittel": tk.forkast_tittel, "forkast": tk.forkast, "fortsett": tk.fortsett,
                    "lagret": lagret_json(&rot),
                    "balanse": balanse_json(&vs::lagret(&rot).unwrap_or_default())})
            }
            "innstillinger" => innstillinger(u),
            "kalender" => {
                let (tittel, lukk, aapne) = oversikt::kalender_dialog();
                json!({"hva": hva_, "tittel": tittel, "lukk": lukk, "aapne": aapne, "cmd": "kalender"})
            }
            _ => return Err(format!("Unknown dialog {hva_:?}.")),
        })
    }

    /// Miljøet det sendes til nå: testmiljøet til Maskinporten er satt opp for produksjon.
    pub(crate) fn miljo(&self) -> Miljo {
        match inn::oppsett(&mp::mappe()) {
            Oppsett::Klar { miljo, .. } => miljo,
            _ => Miljo::Test,
        }
    }

    fn sperret(&self, rot: &Path, aar: i32, h: inn::Hva) -> String {
        match inn::klar(rot, aar, h, self.miljo(), &self.u) {
            Klar::Sperret(grunn) => ekorn_core::vindu::tekst::uten_kommandoer_linjer(&ekorn_core::vindu::tekst::uten_fnr(&grunn)),
            Klar::Kommer => ekorn_core::vindu::t(&self.u, "send.kommer.tekst"),
            Klar::Ja { .. } => String::new(),
        }
    }

    pub(crate) fn handle(&mut self, r: Req) -> Result<Value, String> {
        let idag = i_dag().to_string();
        match r.cmd.as_str() {
            "state" => Ok(Value::Null),
            "open" => self.aapne(sti(&r)?).map(|_| Value::Null),
            "vis" => {
                let aar = if matches!(r.skjerm.as_str(), "oversikt" | "logg" | "lagring") { r.aar.unwrap_or(0) } else { self.aar(&r)? };
                self.vis(&r.skjerm, aar)
            }
            "knapp" => {
                let aar = self.aar(&r)?;
                self.knapp(&r.knapp, aar)
            }
            "neste" => {
                let rot = self.rot()?;
                match oversikt::neste(&rot, i_dag()) {
                    Some(("lag_selskap", _)) => Ok(json!({"dialog": self.dialog("skjema", None, &r)?})),
                    Some(("veiviser", Some(aar))) if laas::aarsmapper(&rot).is_empty() => self.vis("veiviser", aar),
                    Some((knapp, Some(aar))) => {
                        self.vis("oversikt", aar)?;
                        self.knapp(knapp, aar)
                    }
                    _ => Ok(Value::Null),
                }
            }
            "dialog" => self.dialog(&r.hva, r.aar, &r),
            "lag_selskap" => {
                let rot = self.rot()?;
                let res = oversikt::lag_selskap(&rot);
                let _ = logg::foer_svar(&rot, "start", None, &res);
                self.startmelding = Some(match &res {
                    Ok(t) => (t.clone(), false),
                    Err(t) => (t.clone(), true),
                });
                tekst(res)
            }

            // --- årskortet -------------------------------------------------------------
            "protokoll" => {
                let (rot, aar) = self.aapent(&r)?;
                self.meld("protokoll", aar, steg::protokoll(&rot, aar, &r.dato))
            }
            "tallgrunnlag" => {
                let (rot, aar) = self.aapent(&r)?;
                match steg::tallgrunnlag(&rot, aar, r.verdi.as_deref()) {
                    steg::Tallgrunnlag::Ferdig(res) => self.meld("config", aar, res),
                    steg::Tallgrunnlag::Spoer(_) => Ok(json!({"dialog": self.dialog("tallgrunnlag", Some(aar), &r)?})),
                }
            }
            "filer" => {
                let (rot, aar) = self.aapent(&r)?;
                self.meld("innsending", aar, steg::innsending(&rot, aar, &idag))
            }
            "kontroller" => {
                let (rot, aar) = self.aapent(&r)?;
                self.meld("sjekk", aar, steg::kontroller(&rot, aar, &idag))
            }
            "laas" => {
                // En lås skrives aldri på nytt: kjernen nekter et år som er låst.
                let (rot, aar) = self.aapent(&r)?;
                let b = match laasbekreftelse(&self.u, &rot, aar) {
                    Ok(b) => b,
                    Err(e) => return self.meld("laas", aar, Err(e)),
                };
                if let Some(d) = krev(&self.u, &r, "laas", &b, "laas", json!({"aar": aar})) {
                    return Ok(d);
                }
                self.meld("laas", aar, steg::laas(&rot, aar, &r.avtrykk, &idag))
            }
            "kontroller_laaste" => {
                let (tekst, feil) = steg::kontroller_laaste(&self.rot()?);
                self.laasmelding = Some((tekst.clone(), feil));
                if feil { Err(tekst) } else { Ok(Value::String(tekst)) }
            }
            "ny_nokkel" => {
                let (rot, aar) = (self.rot()?, self.aar(&r)?);
                let b = noekkelbekreftelse(ekorn_core::vindu::t(&self.u, "kort.lag_nokkel"), tr!("Nøkkelen låser opp de krypterte kopiene av regnskapet. Den lages på denne maskinen, og du tar vare på den selv. Lag den bare når du selv har bedt om det."), ekorn_core::vindu::t(&self.u, "kort.lag_nokkel"));
                if let Some(d) = krev(&self.u, &r, "bekreft", &b, "ny_nokkel", json!({"aar": aar})) {
                    return Ok(d);
                }
                self.meld("ny-nokkel", aar, steg::ny_nokkel(&rot, &idag))
            }
            "sikremappe" => {
                self.sikremappe = Some(sti(&r)?);
                Ok(Value::Null)
            }
            "sikre" => {
                let (rot, aar) = (self.rot()?, self.aar(&r)?);
                let Some(mappe) = self.sikremappe.clone() else { return Err(mangler("sikremappe")) };
                self.meld("sikre", aar, Lageroppsett::fra_miljo().and_then(|o| ekorn_core::sikre::sikre(&rot, &o, aar, &mappe, &idag)))
            }
            "regnskapsforer_pakke" => {
                let (rot, aar) = (self.rot()?, self.aar(&r)?);
                let mappe = sti(&r)?;
                self.jobb("regnskapsforer_pakke", move |_| {
                    let res = steg::regnskapsforer_pakke(&rot, aar, &mappe, &idag);
                    Box::new(move |app: &mut App| app.meld("regnskapsforer", aar, res).map(|_| Value::Null)) as Etter
                })?;
                Ok(Value::Null)
            }
            "regnskapsforer_svar" => {
                let (rot, aar) = self.aapent(&r)?;
                self.meld("regnskapsforer", aar, steg::regnskapsforer_svar(&rot, aar, &sti(&r)?))
            }
            "merknad_ta_tilbake" => {
                let (rot, aar) = self.aapent(&r)?;
                let id = r.svar.clone().ok_or_else(|| mangler("svar"))?;
                self.meld("regnskapsforer", aar, steg::merknad_ta_tilbake(&rot, aar, &id))
            }
            "kalender" => {
                let (fil, tekst) = steg::kalender(&self.rot()?, i_dag())?;
                let (tittel, lukk, aapne) = oversikt::kalender_dialog();
                Ok(json!({"fil": fil, "tittel": tittel, "tekst": tekst, "lukk": lukk, "aapne": aapne,
                          "aapnet_ikke": tr!("Fant ingen kalender som kan åpne fila. Den ligger i {fil}: importer den i kalenderen din.", fil = "frister.ics")}))
            }
            "brev" => {
                let (tittel, tekst) = steg::brev(&self.rot()?, &r.hva, i_dag())?;
                Ok(json!({"tittel": tittel, "tekst": tekst, "lukk": ekorn_core::vindu::lukk()}))
            }
            "innstillinger" => {
                let mappe = utseende::mappe();
                // En fil som er gal bygges det ikke på: endringen starter fra Ekorns eget utseende.
                let ny = Utseende::les(&mappe).0.med(&r.endring).map_err(|e| tr!("{e} Ingenting er endret.", e))?;
                ny.lagre(&mappe).map_err(|e| tr!("Utseendet kunne ikke skrives: {e}. Ingenting er endret.", e))?;
                self.les_utseende();
                Ok(Value::Null)
            }
            "look_fil" => {
                let mappe = utseende::mappe();
                let fil = mappe.join(utseende::FIL);
                // Første gang finnes ikke fila: den lages med det som gjelder nå.
                if !fil.exists() {
                    self.u.lagre(&mappe).map_err(|e| tr!("Utseendet kunne ikke skrives: {e}. Ingenting er endret.", e))?;
                }
                Ok(json!({"fil": fil}))
            }

            // --- veiviseren -------------------------------------------------------------
            "veiviser_bank" => {
                let (rot, aar) = self.aapent(&r)?;
                self.kvitter("foer", Some(aar), steg::bank(&rot, aar, &sti(&r)?))
            }
            "veiviser_megler" => {
                let (rot, aar) = self.aapent(&r)?;
                self.kvitter("foer", Some(aar), steg::megler(&rot, aar, &sti(&r)?))
            }
            "veiviser_svar" => {
                let (rot, aar) = self.aapent(&r)?;
                // Spørsmålet slik kjernen har det nå: det er det svaret gjelder.
                let Some(naa) = kjerne::veiviser_naa(&rot, aar)?.neste else { return self.kvitter("foer", Some(aar), Err(steg::intet_spoersmaal())) };
                if r.svar.as_deref().is_some_and(|id| id != naa.id) {
                    return Err(tr!("Spørsmålet er ikke det som venter nå. Ingenting er lagret."));
                }
                let verdier: Vec<(String, String)> = r.felt.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
                match steg::svar(&rot, aar, &naa, &r.valg, &verdier) {
                    Ok(steg::Svar::Lagret(t)) => self.kvitter("foer", Some(aar), Ok(t)),
                    // Et svar som ikke kan brukes lagres ikke, og skjemaet står som det var.
                    Ok(steg::Svar::IkkeLagret(grunn)) => Err(grunn),
                    Err(e) => self.kvitter("foer", Some(aar), Err(e)),
                }
            }
            "veiviser_angre" => {
                let (rot, aar) = self.aapent(&r)?;
                self.kvitter("foer", Some(aar), steg::angre(&rot, aar, r.svar.as_deref()))
            }
            "veiviser_skriv" => {
                let (rot, aar) = self.aapent(&r)?;
                // Svar fra en assistent: eieren ser dem i dialogen, og skriver det den ber om.
                if let Some(b) = steg::bekreft_svarene(&rot, aar) {
                    if let Some(d) = krev(&self.u, &r, "bekreft", &b, "veiviser_skriv", json!({"aar": aar, "erstatt": r.erstatt})) {
                        return Ok(d);
                    }
                }
                self.kvitter("foer", Some(aar), steg::bekreft_og_skriv(&rot, aar, r.erstatt, &r.bekreftelse, &r.avtrykk, &idag))
            }

            // --- bilag og gjennomgang ---------------------------------------------------
            "legg_ved" => {
                let (rot, aar) = self.aapent(&r)?;
                let fil = sti(&r)?;
                if r.nr.trim().is_empty() {
                    return Err(mangler("nr"));
                }
                self.kvitter("bilag", Some(aar), steg::legg_ved(&rot, aar, &r.nr, &fil))
            }
            "finn_bilag" => {
                let (rot, aar) = self.aapent(&r)?;
                let mappe = sti(&r)?;
                self.jobb("finn_bilag", move |_| {
                    let funn = kjerne::foreslaa_bilag(&rot, aar, &mappe);
                    Box::new(move |app: &mut App| match funn {
                        Ok(funn) => {
                            let (innledning, tittel, filer) = sider::bilagsfunn(&funn);
                            Ok(json!({"aar": aar, "tittel": tittel, "innledning": innledning, "filer": filer.iter().map(|f| json!({
                                "path": f.fil, "navn": f.navn, "merknad": f.merknad,
                                "forslag": f.forslag.iter().map(|(nr, knapp, framhevet)| json!({"nr": nr, "knapp": knapp, "framhevet": framhevet})).collect::<Vec<_>>(),
                            })).collect::<Vec<_>>()}))
                        }
                        Err(e) => {
                            app.kvittering = Some((e.clone(), true));
                            Err(e)
                        }
                    }) as Etter
                })?;
                Ok(Value::Null)
            }
            "gjennomgang_lagre" => {
                let (rot, aar) = (self.rot()?, self.aar(&r)?);
                let res = steg::gjennomgang_til_fil(&rot, aar, &sti(&r)?, &idag);
                self.kvittering = Some(match &res {
                    Ok(t) => (t.clone(), false),
                    Err(t) => (t.clone(), true),
                });
                self.meld("gjennomgang", aar, res)
            }

            // --- selskapsskjemaet -------------------------------------------------------
            "skjema_sjekk" => {
                let (s, feil) = skjema_av(&self.rot()?, &r);
                Ok(json!({"feil": feilene(&feil), "melding": vs::feilmelding(&feil), "balanse": balanse_json(&s)}))
            }
            "skjema_lagre" => {
                let rot = self.rot()?;
                let (s, feil) = skjema_av(&rot, &r);
                if let Some(m) = vs::feilmelding(&feil) {
                    return Err(m);
                }
                let res = vs::lagre(&rot, &s);
                let _ = logg::foer_svar(&rot, "skjema", None, &res);
                self.startmelding = Some(match &res {
                    Ok(t) => (t.clone(), false),
                    Err(t) => (t.clone(), true),
                });
                tekst(res)
            }
            "skjema_sok" => {
                // Sjekkes før noe sendes: et fødselsnummer går aldri ut.
                vs::kan_soekes(&r.tekst)?;
                let tekst = r.tekst.clone();
                self.jobb("skjema_sok", move |_| {
                    let res = vs::sok(&tekst);
                    Box::new(move |_: &mut App| {
                        res.map(|(status, treff)| json!({"status": status, "treff": treff.iter().map(|t| json!({"org_nummer": t.org_nummer, "navn": t.navn, "under": t.under})).collect::<Vec<_>>()}))
                    }) as Etter
                })?;
                Ok(json!({"status": vs::soeker()}))
            }
            "skjema_hent" => {
                let org = r.org_nummer.replace(' ', "");
                if org.is_empty() {
                    return Err(mangler("org_nummer"));
                }
                let (mut s, _) = skjema_av(&self.rot()?, &r);
                self.jobb("skjema_hent", move |_| {
                    let enhet = ekorn_core::brreg::hent(&org);
                    Box::new(move |_: &mut App| {
                        let e = enhet?;
                        let (endret, linje, merk) = vs::fyll(&mut s, &e);
                        Ok(json!({"felt": endret.iter().map(|(id, v)| (id.to_string(), Value::String(v.clone()))).collect::<serde_json::Map<_, _>>(), "linje": linje, "merk": merk, "balanse": balanse_json(&s)}))
                    }) as Etter
                })?;
                Ok(json!({"status": vs::henter(&r.navn)}))
            }
            "skjema_regnskap" => {
                // Bare organisasjonsnummeret går ut av maskinen.
                let org = r.org_nummer.replace(' ', "");
                if org.is_empty() {
                    return Err(mangler("org_nummer"));
                }
                let (mut s, _) = skjema_av(&self.rot()?, &r);
                self.jobb("skjema_regnskap", move |_| {
                    let regnskap = vs::hent_regnskap(&org);
                    Box::new(move |_: &mut App| {
                        let f = vs::fyll_regnskap(&mut s, &regnskap?);
                        Ok(json!({"felt": f.endret.iter().map(|(id, v)| (id.to_string(), Value::String(v.clone()))).collect::<serde_json::Map<_, _>>(), "linje": f.linje, "sjekk": f.sjekk, "balanse": balanse_json(&s)}))
                    }) as Etter
                })?;
                Ok(json!({"status": vs::henter_regnskap()}))
            }

            // --- «Send inn» -------------------------------------------------------------
            "send_lag_noekkel" => {
                let b = noekkelbekreftelse(ekorn_core::vindu::t(&self.u, "send.lag_noekkel"), tr!("Nøkkelen lar Ekorn sende inn for selskapet. Den hemmelige delen blir liggende på denne maskinen. Lag den bare når du selv har bedt om det."), ekorn_core::vindu::t(&self.u, "send.lag_noekkel"));
                if let Some(d) = krev(&self.u, &r, "bekreft", &b, "send_lag_noekkel", json!({})) {
                    return Ok(d);
                }
                let res = inn::lag_noekkel(&mp::mappe());
                self.oppsett_svar("maskinporten", res)
            }
            "send_lagre_klient" => {
                let res = inn::lagre_klient(&mp::mappe(), &r.klient_id, &r.kid);
                self.oppsett_svar("maskinporten", res)
            }
            "send_miljo" => {
                let ny = match r.miljo.as_str() {
                    "test" => Miljo::Test,
                    "produksjon" => Miljo::Prod,
                    m => return Err(format!("Unknown \"miljo\" {m:?}. One of: test, produksjon.")),
                };
                // Til produksjon spør appen først (dialogen `til_produksjon`), og eieren skriver
                // det dialogen ber om.
                if ny == Miljo::Prod {
                    if let Some(d) = krev(&self.u, &r, "til_produksjon", &produksjonsbekreftelse(), "send_miljo", json!({"miljo": "produksjon"})) {
                        return Ok(d);
                    }
                }
                if self.jobb.is_some() {
                    return Err(tr!("Vent til det som går nå er ferdig, og prøv igjen."));
                }
                let res = inn::bytt_miljo(&mp::mappe(), ny);
                self.oppsett_svar("maskinporten", res)
            }
            "send_proev" => {
                let (klient, miljo) = mp::les(&mp::mappe()).inspect_err(|e| self.sendes.oppsett_svar = Some((e.clone(), true)))?;
                let rot = self.rot()?;
                let lag = self.transport.clone();
                self.jobb("send_proev", move |_| {
                    let res = inn::proev_innlogging(&klient, miljo, lag().as_mut());
                    Box::new(move |app: &mut App| {
                        let _ = logg::foer_svar(&rot, "maskinporten", None, &res);
                        app.sendes.oppsett_svar = Some(match &res {
                            Ok(t) => (t.clone(), false),
                            Err(t) => (t.clone(), true),
                        });
                        tekst(res)
                    }) as Etter
                })?;
                self.sendes.oppsett_svar = Some((inn::proever_innlogging(miljo), false));
                Ok(Value::Null)
            }
            "send" => self.send_inn(&r),
            "send_avklar" => {
                let (rot, aar) = self.aapent(&r)?;
                let h = hva(&r.hva)?;
                let ligger_der = r.ligger_der.ok_or_else(|| mangler("ligger_der"))?;
                let res = inn::avklar_usikker(&rot, aar, h, ligger_der);
                self.sendes.logg = match &res {
                    Ok(l) => l.iter().map(|l| (l.clone(), false)).collect(),
                    Err(e) => vec![(e.clone(), true)],
                };
                res.map(|l| Value::String(l.join("\n")))
            }

            // --- «Lagring» --------------------------------------------------------------
            c if c.starts_with("lager_") => self.lager(c, &r),

            c => Err(format!("Unknown command {c:?}.")),
        }
    }

    fn oppsett_svar(&mut self, hva: &str, res: Result<String, String>) -> Result<Value, String> {
        if let Some(rot) = &self.rot {
            let _ = logg::foer_svar(rot, hva, None, &res);
        }
        self.sendes.oppsett_svar = Some(match &res {
            Ok(t) => (t.clone(), false),
            Err(t) => (t.clone(), true),
        });
        tekst(res)
    }

    /// Sender én ting, bare med bekreftelsen eieren skrev: `send` i testmiljøet og
    /// organisasjonsnummeret i produksjon. Uten den sendes ingenting, og kjernen sjekker
    /// den en gang til.
    fn send_inn(&mut self, r: &Req) -> Result<Value, String> {
        let (rot, aar) = self.aapent(r)?;
        let h = hva(&r.hva)?;
        let (klient, miljo) = mp::les(&mp::mappe())?;
        let Klar::Ja { org, avtrykk, .. } = inn::klar(&rot, aar, h, miljo, &self.u) else { return Err(self.sperret(&rot, aar, h)) };
        if !inn::bekreftet(miljo, &org, &r.bekreftelse) {
            return Err(if miljo == Miljo::Prod { tr!("Skriv organisasjonsnummeret {org} for å sende. Ingenting er sendt.", org) } else { tr!("Skriv send for å sende. Ingenting er sendt.") });
        }
        if avtrykk != r.avtrykk {
            return Err(kjerne::endret_foer_sending(aar));
        }
        let (bekreftelse, avtrykk, lag, u) = (r.bekreftelse.clone(), avtrykk, self.transport.clone(), self.u.clone());
        let rot2 = rot.clone();
        self.jobb("send", move |tx| {
            let tx = tx.clone();
            let si = move |linje: String| {
                let _ = tx.send(Msg::Underveis(linje));
            };
            let utfall = inn::send(&rot2, aar, h, &bekreftelse, &avtrykk, &klient, miljo, lag().as_mut(), &si, &u);
            Box::new(move |app: &mut App| {
                let s = &mut app.sendes;
                s.lokalt.sender = None;
                // Journalen fra kjernen erstatter linjene som kom underveis: den har stegene med navn.
                s.logg.clear();
                let res = match utfall {
                    Err(e) => {
                        s.logg.push((e.clone(), true));
                        Err(e)
                    }
                    Ok(ut) => {
                        s.logg.extend(ut.linjer.iter().map(|l| (l.clone(), false)));
                        s.logg.extend(ut.avvik.iter().map(|a| (a.clone(), true)));
                        s.innboks = ut.innboks.clone();
                        if ut.usikker {
                            s.logg.push((ekorn_core::vindu::t(&app.u, "send.usikker.tekst"), true));
                        }
                        inn::som_svar(&ut)
                    }
                };
                // Svaret står også på årskortet, og føres i loggen.
                app.meld("send", aar, res)
            }) as Etter
        })?;
        self.sendes.lokalt.sender = Some((aar, h));
        self.sendes.innboks = None;
        self.sendes.logg = vec![(inn::sender_til(h, miljo), false)];
        Ok(Value::Null)
    }

    fn lager(&mut self, cmd: &str, r: &Req) -> Result<Value, String> {
        let rot = self.rot()?;
        let oppsett = Lageroppsett::fra_miljo()?;
        let idag = i_dag().to_string();
        // Svaret står øverst i «Lagring».
        fn vis(app: &mut App, res: Result<String, String>) -> Result<Value, String> {
            app.lagring.melding = Some(match &res {
                Ok(t) => (t.clone(), false),
                Err(t) => (t.clone(), true),
            });
            tekst(res)
        }
        // Et sted som er lagt til, prøves med en gang: (svaret, navnet).
        fn lagt_til(app: &mut App, res: Result<(String, Option<String>), String>) -> Result<Value, String> {
            match res {
                Ok((t, Some(navn))) => {
                    app.lagring.melding = Some((t, false));
                    app.handle(Req { cmd: "lager_proev".into(), navn, ..Req::default() })
                }
                Ok((t, None)) => vis(app, Ok(t)),
                Err(e) => vis(app, Err(e)),
            }
        }
        match cmd {
            "lager_proev" | "lager_sikre" | "lager_arbeidskopi" | "lager_kontroller" | "lager_hent" | "lager_spoer" | "lager_ta_plass" => {
                let (navn, adresse, aar) = (r.navn.clone(), r.adresse.trim().trim_end_matches('/').to_string(), r.aar);
                let (merke, bekreftelse) = (r.tekst.clone(), r.bekreftelse.clone());
                if cmd == "lager_ta_plass" && !adresse.is_empty() {
                    if let Some(d) = krev(&self.u, r, "bekreft", &stedbekreftelse(&adresse), cmd, json!({"adresse": adresse})) {
                        return Ok(d);
                    }
                }
                if cmd == "lager_proev" && navn.is_empty() {
                    return Err(mangler("navn"));
                }
                if cmd == "lager_arbeidskopi" && !matches!(merke.as_str(), "paa" | "av") {
                    return Err(mangler("tekst"));
                }
                if matches!(cmd, "lager_sikre" | "lager_hent") && aar.is_none() {
                    return Err(mangler("aar"));
                }
                if matches!(cmd, "lager_spoer" | "lager_ta_plass") && adresse.is_empty() {
                    return Err(mangler("adresse"));
                }
                let jobb: &'static str = match cmd {
                    "lager_proev" => "lager_proev",
                    "lager_sikre" => "lager_sikre",
                    "lager_arbeidskopi" => "lager_arbeidskopi",
                    "lager_kontroller" => "lager_kontroller",
                    "lager_hent" => "lager_hent",
                    "lager_spoer" => "lager_spoer",
                    _ => "lager_ta_plass",
                };
                self.jobb(jobb, move |_| -> Etter {
                    let a = aar.unwrap_or(0);
                    match jobb {
                        "lager_proev" => {
                            let res = vl::proev(&rot, &oppsett, &navn, &idag);
                            Box::new(move |app: &mut App| vis(app, res))
                        }
                        "lager_sikre" => {
                            let res = vl::sikre(&rot, &oppsett, a, &idag);
                            Box::new(move |app: &mut App| vis(app, res))
                        }
                        "lager_arbeidskopi" => {
                            let res = vl::arbeidskopi(&rot, &oppsett, merke == "paa");
                            Box::new(move |app: &mut App| vis(app, res))
                        }
                        "lager_kontroller" => {
                            let res = match vl::listeforslag(&rot, &oppsett) {
                                None => vl::kontroller(&rot, &oppsett, &idag),
                                Some((f, tekster)) => {
                                    // Det eieren godtok, må være lista som ble vist.
                                    let b = listebekreftelse(tekster);
                                    if merke != f.merke() || !b.godtar(&bekreftelse) {
                                        return Box::new(move |app: &mut App| Ok(json!({"dialog": bekreftdialog(&app.u, "bekreft", &b, "lager_kontroller", json!({"tekst": f.merke()}))})));
                                    }
                                    vl::godta_og_kontroller(&rot, &oppsett, &f, &idag)
                                }
                            };
                            Box::new(move |app: &mut App| vis(app, res))
                        }
                        "lager_hent" => {
                            let res = vl::hent_tilbake(&rot, &oppsett, a);
                            Box::new(move |app: &mut App| match res {
                                Ok((tittel, tekst)) => Ok(json!({"tittel": tittel, "tekst": tekst, "lukk": ekorn_core::vindu::lukk()})),
                                Err(e) => vis(app, Err(e)),
                            })
                        }
                        "lager_spoer" => {
                            let res = vl::spoer_sted(&adresse);
                            Box::new(move |app: &mut App| match res {
                                Ok(om) => {
                                    app.lagring.om = Some(om);
                                    app.lagring.melding = None;
                                    Ok(Value::Null)
                                }
                                Err(e) => vis(app, Err(e)),
                            })
                        }
                        _ => {
                            let res = vl::ta_plass(&rot, &oppsett, &adresse, &idag);
                            Box::new(move |app: &mut App| {
                                app.lagring.om = None;
                                lagt_til(app, res)
                            })
                        }
                    }
                })?;
                Ok(Value::Null)
            }
            "lager_mappe" => {
                let mappe = sti(r)?;
                if let Some(d) = krev(&self.u, r, "bekreft", &stedbekreftelse(&mappe.display().to_string()), cmd, json!({"path": mappe, "land": r.land})) {
                    return Ok(d);
                }
                let res = vl::legg_til_mappe(&rot, &oppsett, &mappe, &r.land, &idag).map(|(t, n)| (t, Some(n)));
                lagt_til(self, res)
            }
            "lager_s3" => {
                let f = |id: &str| r.felt.get(id).cloned().unwrap_or_default();
                let s3 = vl::S3 { navn: f("navn"), adresse: f("adresse"), bucket: f("bucket"), region: f("region"), nokkel_id: f("nokkel_id"), hemmelig: f("hemmelig"), land: r.land.clone() };
                if let Some(d) = krev(&self.u, r, "bekreft", &stedbekreftelse(&format!("{} ({})", s3.adresse, s3.bucket)), cmd, json!({"felt": r.felt, "land": r.land})) {
                    return Ok(d);
                }
                let res = vl::legg_til_s3(&rot, &oppsett, s3, &idag).map(|(t, n)| (t, Some(n)));
                lagt_til(self, res)
            }
            "lager_invitasjon" => {
                // En adresse spør bare hvem stedet er. En invitasjon legger det til med en gang.
                if !r.tekst.trim().starts_with("http") {
                    if let Some(d) = krev(&self.u, r, "bekreft", &stedbekreftelse(&tr!("stedet i invitasjonen")), cmd, json!({"tekst": r.tekst})) {
                        return Ok(d);
                    }
                }
                match vl::invitasjon(&rot, &oppsett, &r.tekst, &idag) {
                    // En adresse er et åpent lagringssted: spør hvem det er, før noe legges til.
                    Ok(vl::Invitasjon::Adresse(a)) => self.handle(Req { cmd: "lager_spoer".into(), adresse: a, ..Req::default() }),
                    Ok(vl::Invitasjon::LagtTil(t, navn)) => lagt_til(self, Ok((t, navn))),
                    Err(e) => vis(self, Err(e)),
                }
            }
            "lager_glem" => {
                self.lagring.om = None;
                Ok(Value::Null)
            }
            "lager_fjern" => {
                if let Some(d) = krev(&self.u, r, "bekreft", &vl::fjernbekreftelse(&r.navn), "lager_fjern", json!({"navn": r.navn})) {
                    return Ok(d);
                }
                let res = vl::fjern(&rot, &oppsett, &r.navn, &idag);
                vis(self, res)
            }
            "lager_godkjenn" => {
                if let Some(d) = krev(&self.u, r, "bekreft", &vl::mottakerbekreftelse(&rot, &oppsett), "lager_godkjenn", json!({})) {
                    return Ok(d);
                }
                let res = vl::godkjenn_mottakere(&rot, &oppsett, &r.avtrykk);
                vis(self, res)
            }
            "lager_ark" => {
                let (fil, t) = vl::gjenopprettingsark(&rot, &oppsett, &idag).inspect_err(|e| self.lagring.melding = Some((e.clone(), true)))?;
                self.lagring.melding = Some((t.clone(), false));
                Ok(json!({"fil": fil, "tekst": t}))
            }
            // Nøkkelen selv, bare når eieren ber om den: til utklippstavla, passordbehandleren
            // eller maskinens nøkkelring. Den står aldri i tilstanden.
            "lager_noekkel" => {
                let Some((innhold, offentlig)) = vl::noekkel(&oppsett) else { return Err(tr!("Nøkkelen lå ikke i nøkkelringen likevel. Ingenting er endret.")) };
                let navn = rot.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                Ok(json!({"innhold": innhold, "offentlig": offentlig, "navn": navn, "kopiert": vl::noekkeltekster().kopiert}))
            }
            "lager_legg_tilbake" => {
                let res = vl::legg_tilbake_noekkel(&rot, &oppsett, &r.tekst);
                vis(self, res)
            }
            c => Err(format!("Unknown command {c:?}.")),
        }
    }
}

pub(crate) fn balanse_json(s: &ekorn_core::skjema::Skjema) -> Value {
    let (tekst, gaar_opp) = vs::balanse(s);
    json!({"tekst": tekst, "gaar_opp": gaar_opp})
}

/// Innstillingene: hvert felt i look.json med navnet, hjelpen, valgene og verdien nå.
fn innstillinger(u: &Utseende) -> Value {
    let t = |id: &str| ekorn_core::vindu::t(u, id);
    let valg = |felt: &str, navn: String, hjelp: String, verdier: &[(&str, String)], naa: &str| {
        json!({"felt": felt, "slag": "valg", "navn": navn, "hjelp": hjelp, "valg": verdier.iter().map(|(v, n)| json!({"verdi": v, "navn": n})).collect::<Vec<_>>(), "verdi": naa})
    };
    let tall = |felt: &str, navn: String, hjelp: String, (minst, mest, steg): (f64, f64, f64), naa: f64| json!({"felt": felt, "slag": "tall", "navn": navn, "hjelp": hjelp, "minst": minst, "mest": mest, "steg": steg, "verdi": naa});
    let tekst = |felt: &str, navn: String, naa: &str| json!({"felt": felt, "slag": "tekst", "navn": navn, "hjelp": "", "verdi": naa});
    let bryter = |felt: &str, navn: String, hjelp: String, paa: bool| json!({"felt": felt, "slag": "bryter", "navn": navn, "hjelp": hjelp, "verdi": paa});
    let skjul = |id: &str, navn: String, hjelp: String| json!({"felt": "hide", "skjul": id, "slag": "bryter", "navn": navn, "hjelp": hjelp, "verdi": !u.skjult(id)});
    use ekorn_core::sprak::Sprak;
    json!({"hva": "innstillinger", "tittel": t("oppsett.tittel"), "grupper": [
        {"tittel": "", "felt": [valg("language", t("oppsett.spraak"), t("oppsett.spraak.hjelp"), &[("system", t("oppsett.spraak.system")), ("nb", Sprak::Nb.navn().into()), ("en", Sprak::En.navn().into())], &u.language)]},
        {"tittel": t("oppsett.utseende"), "felt": [
            valg("colours", t("oppsett.farger"), t("oppsett.farger.hjelp"), &[("ekorn", t("oppsett.farger.ekorn")), ("computer", t("oppsett.farger.maskinen"))], &u.colours),
            valg("theme", t("oppsett.tema"), String::new(), &[("system", t("oppsett.tema.system")), ("light", t("oppsett.tema.lys")), ("dark", t("oppsett.tema.mork"))], &u.theme),
            tekst("accent", t("oppsett.aksent"), &u.accent),
        ]},
        {"tittel": t("oppsett.tekst"), "beskrivelse": t("oppsett.tekst.hjelp"), "felt": [
            tall("text", t("oppsett.storrelse"), t("oppsett.storrelse.hjelp"), (13.0, 26.0, 1.0), u.text),
            tall("line", t("oppsett.linje"), t("oppsett.linje.hjelp"), (1.2, 2.0, 0.05), u.line),
            tall("scale", t("oppsett.skala"), t("oppsett.skala.hjelp"), (1.1, 1.5, 0.05), u.scale),
            tall("column", t("oppsett.kolonne"), t("oppsett.kolonne.hjelp"), (420.0, 1100.0, 20.0), u.column),
            tekst("font", t("oppsett.skrift"), &u.font),
            valg("density", t("oppsett.tetthet"), t("oppsett.tetthet.hjelp"), &[("compact", t("oppsett.tetthet.kompakt")), ("normal", t("oppsett.tetthet.normal")), ("airy", t("oppsett.tetthet.luftig"))], &u.density),
        ]},
        {"tittel": t("oppsett.vises"), "beskrivelse": t("oppsett.vises.hjelp"), "felt": [
            bryter("keys", t("oppsett.vis.taster"), String::new(), u.keys),
            bryter("tips", t("oppsett.vis.tips"), t("oppsett.vis.tips.hjelp"), u.tips),
            bryter("sidebar", t("oppsett.vis.frister"), t("oppsett.vis.frister.hjelp"), u.sidebar),
            skjul("gjennomgang", t("oppsett.vis.gjennomgang"), t("oppsett.vis.gjennomgang.hjelp")),
            skjul("kontroller", t("oppsett.vis.kontroller"), t("oppsett.vis.kontroller.hjelp")),
            skjul("mappe", t("oppsett.vis.mappe"), String::new()),
            bryter("done_open", t("oppsett.vis.ferdige"), String::new(), u.done_open),
        ]},
        {"tittel": t("oppsett.fil"), "beskrivelse": t("oppsett.fil.hjelp"), "fil": {"navn": t("oppsett.fil.rad"), "path": utseende::mappe().join(utseende::FIL), "aapne": t("oppsett.fil.aapne"), "forklaring": t("oppsett.fil.forklaring"), "terminal": t("oppsett.fil.terminal"), "cmd": "look_fil"}, "felt": []},
    ], "hide": u.hide, "lukk": ekorn_core::vindu::lukk()})
}
