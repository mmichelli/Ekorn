//! Hvor står hvert dokument: sendes det nå, er det usikkert om det kom fram, er det sendt,
//! og er filene endret siden? Alt ligger i `<år>/innsending/`. Tilstandene og navnene er de
//! samme som `Vist(d)` i `tla/Innsending.tla`.
//!
//! - `.sender`: én innsending om gangen per år. Lages med `create_new` og fjernes når
//!   forsøket er over, også når det feiler.
//! - `usikker_<dokument>.json`: svaret på siste kall ble borte, så dokumentet kan ha kommet
//!   fram. Står til eieren har sett etter i Altinn-innboksen.
//! - `kvittering_<dokument>.json`: levert (eller lastet opp til signering/bekreftelse), med
//!   sjekksummen av det som ble sendt. Et nytt forsøk som feiler, rører den ikke.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::{tr, trygt};

/// Fila som viser at en innsending pågår.
pub const SENDELAAS: &str = ".sender";
/// En `.sender` eldre enn dette er etter et forsøk som ble avbrutt: hvert kall har høyst
/// 60 sekunder, og en innsending har under ti kall.
pub const FORELDET_ETTER_SEKUNDER: u64 = 15 * 60;

/// Det Ekorn viser for et dokument.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sendestatus {
    /// En innsending av dokumentet pågår nå.
    Sender,
    /// Svaret på siste kall ble borte: det kan ha kommet fram. Se i Altinn-innboksen.
    Usikker,
    IkkeSendt,
    /// Sendt, men filene det ble sendt fra er endret siden.
    SendtMenEndret,
    Sendt,
}

impl Sendestatus {
    /// Navnet i `tla/Innsending.tla`. Det samme på alle språk.
    pub fn navn(self) -> &'static str {
        match self {
            Sendestatus::Sender => "sender",
            Sendestatus::Usikker => "usikker",
            Sendestatus::IkkeSendt => "ikke_sendt",
            Sendestatus::SendtMenEndret => "sendt_men_endret",
            Sendestatus::Sendt => "sendt",
        }
    }
    /// Det eieren ser.
    pub fn vist(self) -> String {
        match self {
            Sendestatus::Sender => tr!("sendes nå"),
            Sendestatus::Usikker => tr!("usikkert om det kom fram: se i Altinn-innboksen"),
            Sendestatus::IkkeSendt => tr!("ikke sendt"),
            Sendestatus::SendtMenEndret => tr!("sendt, men filene er endret siden"),
            Sendestatus::Sendt => tr!("sendt"),
        }
    }
}

pub fn sha256_av(data: &[u8]) -> String {
    Sha256::digest(data).iter().map(|b| format!("{b:02x}")).collect()
}

/// Regnskapsmappa `<rot>/<år>/innsending/` ligger i.
fn rot(innsending: &Path) -> &Path {
    innsending.parent().and_then(Path::parent).unwrap_or(innsending)
}

fn naa() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

pub fn kvittering_fil(innsending: &Path, hva: &str) -> PathBuf {
    innsending.join(format!("kvittering_{hva}.json"))
}

pub fn usikker_fil(innsending: &Path, hva: &str) -> PathBuf {
    innsending.join(format!("usikker_{hva}.json"))
}

/// Det et dokument sendes fra, som (sti i årsmappa, sha256). Skattemeldingen bygges fra
/// `config.yaml`. De andre er filene `<dokument>_*.xml` i `innsending/`.
pub fn grunnlag(aarsmappe: &Path, hva: &str) -> BTreeMap<String, String> {
    let mut ut = BTreeMap::new();
    if hva == "skattemelding" {
        if let Ok(s) = crate::laas::sha256(&aarsmappe.join("config.yaml")) {
            ut.insert("config.yaml".to_string(), s);
        }
        return ut;
    }
    let prefiks = format!("{hva}_");
    if let Ok(les) = std::fs::read_dir(aarsmappe.join("innsending")) {
        for e in les.flatten() {
            let navn = e.file_name().to_string_lossy().into_owned();
            if navn.starts_with(&prefiks) && navn.ends_with(".xml") {
                if let Ok(s) = crate::laas::sha256(&e.path()) {
                    ut.insert(format!("innsending/{navn}"), s);
                }
            }
        }
    }
    ut
}

fn som_json(g: &BTreeMap<String, String>) -> serde_json::Value {
    serde_json::Value::Object(g.iter().map(|(k, v)| (k.clone(), v.clone().into())).collect())
}

/// Innholdet i `.sender`.
#[derive(Debug, Clone)]
pub struct Pagaar {
    pub hva: String,
    pub tid: String,
    pub alder_sekunder: u64,
    pub miljo: String,
    pub grunnlag: BTreeMap<String, String>,
}

impl Pagaar {
    pub fn foreldet(&self) -> bool {
        self.alder_sekunder >= FORELDET_ETTER_SEKUNDER
    }
}

/// Innsendingen som pågår for året, om noen.
pub fn pagaar(innsending: &Path) -> Option<Pagaar> {
    let tekst = std::fs::read_to_string(innsending.join(SENDELAAS)).ok()?;
    let j: serde_json::Value = serde_json::from_str(&tekst).unwrap_or_default();
    let startet = j["startet"].as_u64().unwrap_or(0);
    let grunnlag = j["grunnlag"].as_object().map(|m| m.iter().filter_map(|(k, v)| v.as_str().map(|v| (k.clone(), v.to_string()))).collect()).unwrap_or_default();
    Some(Pagaar { hva: j["hva"].as_str().unwrap_or("?").to_string(), tid: j["tid"].as_str().unwrap_or("?").to_string(), alder_sekunder: naa().saturating_sub(startet), miljo: j["miljo"].as_str().unwrap_or("test").to_string(), grunnlag })
}

/// Holder `.sender` så lenge den lever, og fjerner den når den slippes.
#[derive(Debug)]
pub struct Sendelaas {
    sti: PathBuf,
}

impl Drop for Sendelaas {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.sti);
    }
}

/// Gjør en `.sender` etter et avbrutt forsøk om til «usikker» for dokumentet den gjaldt, og gir
/// forsøket tilbake. `Ok(None)` når ingenting ble avbrutt, `Err` når en innsending pågår nå.
pub fn merk_avbrutt(innsending: &Path, aar: i32) -> Result<Option<Pagaar>, String> {
    let Some(p) = pagaar(innsending) else { return Ok(None) };
    let fil = format!("{aar}/innsending/{SENDELAAS}");
    if !p.foreldet() {
        return Err(tr!("En innsending for {aar} pågår ({hva}, startet {tid}). Bare én innsending om gangen: vent til den er ferdig. Ingenting er sendt eller endret.", aar, hva = p.hva, tid = p.tid));
    }
    skriv_usikker(innsending, &p.hva, aar, &p.miljo, &p.grunnlag, &tr!("Innsendingen ble avbrutt underveis."))?;
    std::fs::remove_file(innsending.join(SENDELAAS)).map_err(|e| format!("{fil}: {e}"))?;
    Ok(Some(p))
}

/// `Ok` betyr at ingen innsending pågår eller nettopp ble funnet avbrutt.
pub fn ledig(innsending: &Path, aar: i32) -> Result<(), String> {
    let Some(p) = merk_avbrutt(innsending, aar)? else { return Ok(()) };
    Err(tr!("Forrige innsending av {hva} for {aar} (startet {tid}) ble avbrutt underveis, så det er usikkert om den kom fram. Ingenting er sendt nå. Se i Altinn-innboksen, og si fra hva du fant: ekorn send {aar} {hva} --funnet eller --ikke-funnet", hva = p.hva, aar, tid = p.tid))
}

/// Tar `.sender` for året. Feiler når en innsending allerede pågår.
pub fn ta_laas(innsending: &Path, aar: i32, hva: &str, miljo: &str, grunnlag: &BTreeMap<String, String>) -> Result<Sendelaas, String> {
    ledig(innsending, aar)?;
    trygt::lag_mappe(rot(innsending), innsending).map_err(|e| format!("{aar}/innsending: {e}"))?;
    let sti = innsending.join(SENDELAAS);
    let innhold = serde_json::json!({ "hva": hva, "miljo": miljo, "tid": crate::kjerne::tidsstempel_utc(), "startet": naa(), "grunnlag": som_json(grunnlag) }).to_string();
    match std::fs::OpenOptions::new().write(true).create_new(true).open(&sti) {
        Ok(mut f) => {
            let laas = Sendelaas { sti };
            f.write_all(innhold.as_bytes()).map_err(|e| format!("{aar}/innsending/{SENDELAAS}: {e}"))?;
            Ok(laas)
        }
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Err(tr!("En innsending for {aar} pågår ({hva}, startet {tid}). Bare én innsending om gangen: vent til den er ferdig. Ingenting er sendt eller endret.", aar, hva = pagaar(innsending).map(|p| p.hva).unwrap_or_default(), tid = pagaar(innsending).map(|p| p.tid).unwrap_or_default())),
        Err(e) => Err(format!("{aar}/innsending/{SENDELAAS}: {e}")),
    }
}

/// Merker dokumentet som usikkert: siste kall kan ha kommet fram.
pub fn skriv_usikker(innsending: &Path, hva: &str, aar: i32, miljo: &str, grunnlag: &BTreeMap<String, String>, hvorfor: &str) -> Result<(), String> {
    let j = serde_json::json!({ "hva": hva, "aar": aar, "miljo": miljo, "tid": crate::kjerne::tidsstempel_utc(), "hvorfor": hvorfor, "grunnlag": som_json(grunnlag) });
    let fil = usikker_fil(innsending, hva);
    trygt::skriv(rot(innsending), &fil, serde_json::to_string_pretty(&j).unwrap_or_default() + "\n").map_err(|e| tr!("Kunne ikke skrive {fil}: {e}", fil = fil.display(), e))
}

pub fn les_json(fil: &Path) -> Option<serde_json::Value> {
    serde_json::from_str(&std::fs::read_to_string(fil).ok()?).ok()
}

/// Sjekksummene i en kvittering. Eldre kvitteringer har bare `filer`, med navn i `innsending/`.
fn kvitterte(k: &serde_json::Value) -> Option<BTreeMap<String, String>> {
    if let Some(g) = k["grunnlag"].as_object() {
        return Some(g.iter().filter_map(|(n, s)| s.as_str().map(|s| (n.clone(), s.to_string()))).collect());
    }
    k["filer"].as_object().filter(|m| !m.is_empty()).map(|m| m.iter().filter_map(|(n, s)| s.as_str().map(|s| (format!("innsending/{n}"), s.to_string()))).collect())
}

/// Status for ett dokument i året.
pub fn status(aarsmappe: &Path, hva: &str) -> Sendestatus {
    let innsending = aarsmappe.join("innsending");
    if let Some(p) = pagaar(&innsending).filter(|p| p.hva == hva) {
        return if p.foreldet() { Sendestatus::Usikker } else { Sendestatus::Sender };
    }
    if usikker_fil(&innsending, hva).exists() {
        return Sendestatus::Usikker;
    }
    let Some(k) = les_json(&kvittering_fil(&innsending, hva)) else { return Sendestatus::IkkeSendt };
    match kvitterte(&k) {
        Some(da) if da != grunnlag(aarsmappe, hva) => Sendestatus::SendtMenEndret,
        _ => Sendestatus::Sendt,
    }
}

/// Om det som står om dokumentet (kvitteringen, eller merket for et usikkert svar) gjelder en
/// prøve mot testmiljøet.
fn er_proeve(aarsmappe: &Path, hva: &str) -> bool {
    let innsending = aarsmappe.join("innsending");
    let fil = [innsending.join(SENDELAAS), usikker_fil(&innsending, hva), kvittering_fil(&innsending, hva)].into_iter().find(|f| f.exists());
    fil.and_then(|f| les_json(&f)).is_some_and(|j| j["miljo"] == super::Miljo::Test.navn())
}

/// Som [`status`], men en prøve mot testmiljøet er ikke en innsending: den teller som ikke sendt.
pub fn status_paa_ordentlig(aarsmappe: &Path, hva: &str) -> Sendestatus {
    match status(aarsmappe, hva) {
        Sendestatus::Sender => Sendestatus::Sender,
        _ if er_proeve(aarsmappe, hva) => Sendestatus::IkkeSendt,
        s => s,
    }
}

pub fn grunnlag_json(g: &BTreeMap<String, String>) -> serde_json::Value {
    som_json(g)
}
