//! Arbeidskopien: det som ikke er låst ennå, i lagringsstedene.
//!
//! Kopien av et låst år er den som oppbevares. Denne er for at en maskin som dør i juni, ikke
//! tar med seg arbeidet: `selskap.yaml`, loggen og årene som ikke er låst. Den har
//! fødselsnumrene, og krypteres derfor bare til eieren selv, ikke til regnskapsføreren.
//!
//! Appen kontakter ingen av seg selv. Kopien lages derfor først når eieren ber om det, og holdes
//! oppdatert til eieren slår den av (`slaa_av`).
//!
//! De tre siste dagene det ble endret noe, står i hvert lagringssted. Ingenting slettes: den
//! eldste skrives over.
//!
//! Bilagene er det meste av kopien og endres sjelden, så de ligger i en egen pakke som bare sendes
//! når et bilag er lagt til, endret eller tatt ut. Den nye pakken legges ved siden av den forrige,
//! og først når den er framme, kommer kopien som viser til den. Begge er signert, og kopien har
//! sjekksummen av hvert bilag, så et bilag fra en eldre pakke ikke kan ta plassen til et nytt.

use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use chrono::{NaiveDateTime, TimeDelta, Timelike};
use ed25519_dalek::Signer;
use serde_json::{json, Value};

use super::{aapne, hex, konto, legg_ut, s3, Aapnet, Konfig, Oppsett};
use crate::laas::{self, er_laast};
use crate::{mottakere, privat, signering, sikre, spor, tr, trygt};

/// Så mange kopier står i hvert lagringssted.
const PLASSER: u64 = 3;
const FORMAT: &str = "%Y-%m-%dT%H:%M:%S";
/// Fila øverst i kopien som sier når den ble laget.
const INNHOLD: &str = "arbeidskopi.json";

fn filnavn(plass: u64) -> String {
    format!("arbeid-{plass}.tar.gz.age")
}

/// Pakkene med bilag: den som gjelder, og den forrige.
fn bilagsnavn(plass: u64) -> String {
    format!("arbeid-bilag-{plass}.tar.gz.age")
}

/// Den andre av de to plassene for bilagene.
fn annen_bilagsplass(plass: u64) -> u64 {
    if plass == 1 { 2 } else { 1 }
}

/// Bilagene med sjekksummene sine: navnet (`2026/bilag/01 faktura.pdf`) og sha256.
type Bilagsliste = BTreeMap<String, String>;

/// Det maskinen husker om den siste kopien. Ligger ved siden av nøklene, ikke i
/// regnskapsmappa: den skal ikke bli en endring i git hver gang.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Husket {
    /// Har eieren bedt om at kopien holdes oppdatert?
    paa: bool,
    /// Da innholdet sist ble kopiert.
    tid: Option<NaiveDateTime>,
    /// Da det sist ble prøvd.
    proevd: Option<NaiveDateTime>,
    avtrykk: String,
    plass: u64,
    steder: Vec<String>,
    feil: Vec<String>,
    /// Plassen den siste pakken med bilag har, avtrykket av bilagene i den, og stedene som har den.
    bilag_plass: u64,
    bilag_avtrykk: String,
    bilag_steder: Vec<String>,
}

impl Husket {
    fn fil(rot: &Path, oppsett: &Oppsett) -> PathBuf {
        oppsett.mappe.join(format!("arbeidskopi-{}.json", konto(rot).trim_start_matches("ekorn/")))
    }

    fn les(rot: &Path, oppsett: &Oppsett) -> Husket {
        let v: Value = fs::read_to_string(Self::fil(rot, oppsett)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        let liste = |k: &str| v[k].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default();
        Husket { paa: v["paa"].as_bool().unwrap_or(false), tid: tid(&v["tid"]), proevd: tid(&v["proevd"]), avtrykk: v["avtrykk"].as_str().unwrap_or_default().into(), plass: v["plass"].as_u64().unwrap_or(0), steder: liste("steder"), feil: liste("feil"), bilag_plass: v["bilag_plass"].as_u64().unwrap_or(0), bilag_avtrykk: v["bilag_avtrykk"].as_str().unwrap_or_default().into(), bilag_steder: liste("bilag_steder") }
    }

    fn skriv(&self, rot: &Path, oppsett: &Oppsett) -> Result<(), String> {
        let t = |t: Option<NaiveDateTime>| t.map(|t| t.format(FORMAT).to_string());
        let v = json!({"paa": self.paa, "tid": t(self.tid), "proevd": t(self.proevd), "avtrykk": self.avtrykk, "plass": self.plass, "steder": self.steder, "feil": self.feil, "bilag_plass": self.bilag_plass, "bilag_avtrykk": self.bilag_avtrykk, "bilag_steder": self.bilag_steder});
        privat::skriv(&Self::fil(rot, oppsett), format!("{v}\n").as_bytes(), false)
    }
}

fn tid(v: &Value) -> Option<NaiveDateTime> {
    NaiveDateTime::parse_from_str(v.as_str()?, FORMAT).ok()
}

/// Årene som ikke er låst.
fn aapne_aar(rot: &Path) -> Vec<i32> {
    laas::aarsmapper(rot).into_iter().filter(|a| !er_laast(rot, *a)).collect()
}

/// Er dette et bilag, `<år>/bilag/<fil>`?
fn er_bilag(navn: &str) -> bool {
    navn.split('/').nth(1) == Some("bilag")
}

fn les_fil(rot: &Path, navn: &str) -> Result<Vec<u8>, String> {
    trygt::les_byte(rot, rot.join(navn)).map_err(|e| tr!("Kunne ikke lese {fil}: {e}", fil = navn, e))
}

/// Filene som kopieres, lest én gang: det som sjekkes, er det som pakkes. Bilagene er bare
/// sjekksummene: de leses inn når de skal sendes.
fn filer(rot: &Path) -> Result<(Vec<(String, Vec<u8>)>, Bilagsliste), String> {
    let mut navn: Vec<String> = ["selskap.yaml", mottakere::FIL, mottakere::SIGNATUR].iter().filter(|f| rot.join(f).is_file()).map(|f| f.to_string()).collect();
    let mapper = ["logg".to_string(), super::SIKRING.to_string()].into_iter().chain(aapne_aar(rot).into_iter().map(|a| a.to_string()));
    for m in mapper.filter(|m| rot.join(m).is_dir()) {
        navn.extend(laas::filer_i_aar(&rot.join(&m))?.into_iter().map(|f| format!("{m}/{f}")));
    }
    let (bilag, andre): (Vec<String>, Vec<String>) = navn.into_iter().partition(|n| er_bilag(n));
    let andre = andre.into_iter().map(|n| les_fil(rot, &n).map(|b| (n, b))).collect::<Result<_, _>>()?;
    let bilag = bilag.into_iter().map(|n| trygt::uten_lenker(rot, &rot.join(&n)).map_err(|e| tr!("Kunne ikke lese {fil}: {e}", fil = n, e)).and_then(|sti| laas::sha256(&sti)).map(|sum| (n, sum))).collect::<Result<_, _>>()?;
    Ok((andre, bilag))
}

/// Bilagene, lest inn for å sendes. Er et av dem endret siden sjekksummen ble tatt, lages ingen kopi nå.
fn les_bilag(rot: &Path, liste: &Bilagsliste) -> Result<Vec<(String, Vec<u8>)>, String> {
    liste.iter().map(|(n, sum)| les_fil(rot, n).and_then(|b| if s3::sha256_hex(&b) == *sum { Ok((n.clone(), b)) } else { Err(tr!("{fil} ble endret mens Ekorn laget kopien. Prøv igjen.", fil = n)) })).collect()
}

fn bilagsavtrykk(liste: &Bilagsliste) -> String {
    s3::sha256_hex(liste.iter().map(|(n, sum)| format!("{sum}  {n}\n")).collect::<String>().as_bytes())
}

/// Er innholdet det samme? Loggen vokser uten at regnskapet er endret, og teller ikke.
fn avtrykk(filer: &[(String, Vec<u8>)], bilag: &str) -> String {
    let linjer: String = filer.iter().filter(|(n, _)| !n.starts_with("logg/")).map(|(n, b)| format!("{}  {n}\n", s3::sha256_hex(b))).collect();
    s3::sha256_hex(format!("{linjer}{bilag}\n").as_bytes())
}

fn pakk(filer: &[(String, Vec<u8>)]) -> Result<Vec<u8>, String> {
    let mut tar = tar::Builder::new(flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default()));
    for (navn, data) in filer {
        let mut hode = tar::Header::new_gnu();
        hode.set_size(data.len() as u64);
        hode.set_mode(0o600);
        tar.append_data(&mut hode, navn, data.as_slice()).map_err(|e| format!("{navn}: {e}"))?;
    }
    tar.into_inner().and_then(|gz| gz.finish()).map_err(|e| e.to_string())
}

/// Det signaturen dekker: kopien, og selskapet den gjelder.
fn melding(konto: &str, kryptert: &[u8]) -> Vec<u8> {
    format!("ekorn-arbeidskopi 1\n{konto}\n{}\n", s3::sha256_hex(kryptert)).into_bytes()
}

/// Lager arbeidskopien og legger den i lagringsstedene. Er ingenting endret, får bare stedene
/// som mangler den, kopien; med `alle` får alle den på nytt. Ingen linjer betyr at ingenting
/// ble gjort.
pub fn lag_med(rot: &Path, oppsett: &Oppsett, lagre: &[Aapnet], naa: NaiveDateTime, alle: bool) -> Result<Vec<String>, String> {
    oppsett.sjekk(rot)?;
    if !super::har_orgnr(rot) {
        return Err(tr!("selskap.yaml mangler organisasjonsnummeret, og kopien legges under det. Fyll det inn først. Ingenting er kopiert."));
    }
    if lagre.is_empty() {
        return Err(tr!("Ingen lagringssteder er satt opp, så ingenting er kopiert. Legg til minst tre (ekorn lager legg-til mappe <sti> --land NO)."));
    }
    let eier = mottakere::eier(oppsett).ok_or_else(|| tr!("Krypteringsnøkkelen {fil} finnes ikke på denne maskinen, så ingenting er kopiert. Lag den (ekorn ny-nokkel), eller legg den tilbake fra gjenopprettingsarket.", fil = oppsett.nokkel.display()))?;
    let (mut filer, bilag) = filer(rot)?;
    let foer = Husket::les(rot, oppsett);
    let nytt_bilag = bilagsavtrykk(&bilag);
    let nytt = avtrykk(&filer, &nytt_bilag);
    let samme = foer.avtrykk == nytt && foer.plass > 0;
    let til: Vec<&Aapnet> = lagre.iter().filter(|l| alle || !samme || !foer.steder.contains(&l.plass.navn)).collect();
    if til.is_empty() {
        return Ok(Vec::new());
    }
    let samme_dag = foer.tid.is_some_and(|t| t.date() == naa.date());
    let k = konto(rot);
    let (plass, brukt_bilagsplass) = match foer.plass {
        0 => ledig_plass(oppsett, lagre, &k),
        p if samme || samme_dag => (p, foer.bilag_plass),
        p => (p % PLASSER + 1, foer.bilag_plass),
    };
    let samme_bilag = !alle && foer.bilag_plass > 0 && foer.bilag_avtrykk == nytt_bilag;
    let bilag_plass = if samme_bilag { foer.bilag_plass } else { annen_bilagsplass(brukt_bilagsplass) };
    let mut bilag_steder = if samme_bilag { foer.bilag_steder.clone() } else { Vec::new() };
    let signer = signering::nokkel_eller_ny(rot, oppsett)?;
    let signatur = |kryptert: &[u8]| hex(&signer.sign(&melding(&k, kryptert)).to_bytes()) + "\n";
    let alle_har_bilagene = bilag.is_empty() || til.iter().all(|l| bilag_steder.contains(&l.plass.navn));
    let bilagspakke = if alle_har_bilagene { None } else { Some(sikre::krypter(&pakk(&les_bilag(rot, &bilag)?)?, std::slice::from_ref(&eier))?) };

    let innhold = json!({"versjon": 1, "tid": naa.format(FORMAT).to_string(), "selskap": k, "aar": aapne_aar(rot), "bilag_plass": bilag_plass, "bilag": bilag}).to_string();
    filer.insert(0, (INNHOLD.to_string(), innhold.into_bytes()));
    let kryptert = sikre::krypter(&pakk(&filer)?, &[eier])?;
    let navn = format!("{k}/{}", filnavn(plass));
    let legg_signert = |l: &Aapnet, navn: &str, kryptert: &[u8]| -> Result<(), String> {
        let (_, svikt) = legg_ut([l], navn, kryptert, &s3::sha256_hex(kryptert));
        svikt.into_iter().next().map_or(Ok(()), |(_, e)| Err(e))?;
        l.lager.legg(&format!("{navn}.sig"), signatur(kryptert).as_bytes())
    };
    let (mut gode, mut feil) = (if samme && !alle { foer.steder.clone() } else { Vec::new() }, Vec::new());
    for l in til {
        let sted = &l.plass.navn;
        // Bilagene først: en kopi skal ikke vise til en pakke som ikke er der.
        if let Some(pakke) = bilagspakke.as_ref().filter(|_| !bilag_steder.contains(sted)) {
            if let Err(e) = legg_signert(l, &format!("{k}/{}", bilagsnavn(bilag_plass)), pakke) {
                feil.push((sted.clone(), e));
                continue;
            }
            bilag_steder.push(sted.clone());
        }
        match legg_signert(l, &navn, &kryptert) {
            Ok(()) => gode.push(sted.clone()),
            Err(e) => feil.push((sted.clone(), e)),
        }
    }
    let nyeste = if samme && !alle { foer.tid } else { Some(naa) };
    // Kom kopien ingen steder, står den forrige som den siste.
    let husk = if gode.is_empty() {
        Husket { proevd: Some(naa), feil: feil.iter().map(|(n, _)| n.clone()).collect(), ..foer }
    } else {
        Husket { paa: foer.paa, tid: nyeste, proevd: Some(naa), avtrykk: nytt, plass, steder: gode.clone(), feil: feil.iter().map(|(n, _)| n.clone()).collect(), bilag_plass, bilag_avtrykk: nytt_bilag, bilag_steder }
    };
    husk.skriv(rot, oppsett)?;
    let mut linjer = Vec::new();
    if !gode.is_empty() {
        linjer.push(tr!("Arbeidskopien ligger i {steder}. Den har selskap.yaml, loggen og årene som ikke er låst, og bare du kan lese den.", steder = gode.join(", ")));
    }
    linjer.extend(feil.iter().map(|(navn, e)| tr!("{navn}: fikk ikke lagt kopien der: {e}", navn, e)));
    Ok(linjer)
}

/// Plassen for den første kopien fra denne maskinen. Ligger det kopier der fra før, for eksempel
/// fra maskinen som ble borte, tas en ledig plass, og ellers den eldste. Gir også plassen til
/// bilagene den nyeste kopien viser til: den skrives ikke over.
fn ledig_plass(oppsett: &Oppsett, lagre: &[Aapnet], konto: &str) -> (u64, u64) {
    let brukt = |plass: u64| -> Option<Option<(NaiveDateTime, u64)>> {
        let navn = format!("{konto}/{}", filnavn(plass));
        let funnet: Vec<Vec<u8>> = lagre.iter().filter_map(|l| l.lager.hent(&navn).ok().flatten()).collect();
        let innhold = funnet.iter().filter_map(|d| sikre::dekrypter_med(&oppsett.nokkel, d).and_then(|t| innhold(&t)).ok());
        (!funnet.is_empty()).then(|| innhold.map(|i| (i.tid, i.bilag_plass)).max())
    };
    let plasser: Vec<_> = (1..=PLASSER).map(|p| (brukt(p), p)).collect();
    let nyeste = plasser.iter().filter_map(|(b, _)| b.flatten()).max();
    // En ledig plass (`None`) kommer først, så en ingen kan lese, og så den eldste.
    (plasser.iter().min().map_or(1, |(_, p)| *p), nyeste.map_or(0, |(_, b)| b))
}

/// Eieren ber om kopien: den lages nå, og holdes oppdatert fra nå av. Kom den ingen steder,
/// slås den ikke på.
pub fn slaa_paa(rot: &Path, oppsett: &Oppsett, naa: NaiveDateTime) -> Result<Vec<String>, String> {
    let mut linjer = lag_med(rot, oppsett, &aapne(oppsett, &Konfig::les(oppsett)?), naa, true)?;
    let husket = Husket::les(rot, oppsett);
    if husket.tid != Some(naa) {
        return Err(linjer.join("\n"));
    }
    Husket { paa: true, ..husket }.skriv(rot, oppsett)?;
    linjer.push(tr!("Ekorn holder den oppdatert fra nå av, høyst en gang i timen, til du slår det av."));
    Ok(linjer)
}

/// Kopiene som finnes, blir liggende.
pub fn slaa_av(rot: &Path, oppsett: &Oppsett) -> Result<Vec<String>, String> {
    Husket { paa: false, ..Husket::les(rot, oppsett) }.skriv(rot, oppsett)?;
    Ok(vec![tr!("Ekorn holder ikke arbeidskopien oppdatert lenger. Kopiene som finnes, blir liggende.")])
}

/// Klokka på maskinen, i hele sekunder, som den huskes.
pub fn naa() -> NaiveDateTime {
    let t = chrono::Local::now().naive_local();
    t.with_nanosecond(0).unwrap_or(t)
}

/// Holder kopien oppdatert når eieren har bedt om det: når noe er endret, og høyst en gang i
/// timen. `None` når det ikke var noe å gjøre.
pub fn ved_behov(rot: &Path, oppsett: &Oppsett, naa: NaiveDateTime) -> Option<Result<Vec<String>, String>> {
    let husket = Husket::les(rot, oppsett);
    let konfig = Konfig::les(oppsett).ok()?;
    if !husket.paa || konfig.plasser.is_empty() || !super::har_orgnr(rot) || mottakere::eier(oppsett).is_none() || aapne_aar(rot).is_empty() {
        return None;
    }
    // Eksempelselskapet er ikke noens regnskap.
    let selskap = trygt::les(rot, "selskap.yaml").ok().and_then(|t| spor::Selskap::les(&t).ok())?;
    if crate::kjerne::er_eksempelet(&selskap) {
        return None;
    }
    if husket.proevd.is_some_and(|p| naa >= p && naa - p < TimeDelta::hours(1)) {
        return None;
    }
    match lag_med(rot, oppsett, &aapne(oppsett, &konfig), naa, false) {
        Ok(l) if l.is_empty() => None,
        r => Some(r),
    }
}

/// Holder kopien oppdatert i bakgrunnen så lenge appen er åpen. `rot` gir mappa som er åpen nå. Den
/// venter litt først: appen skal være framme, og en app som bare åpnes og lukkes, lar
/// lagringsstedene være i fred.
pub fn i_bakgrunnen(rot: impl Fn() -> Option<PathBuf> + Send + 'static) {
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_secs(300));
        if let (Some(rot), Ok(oppsett)) = (rot(), Oppsett::fra_miljo()) {
            // Svaret står på siden «Lagring» (linje).
            let _ = std::panic::catch_unwind(|| ved_behov(&rot, &oppsett, naa()));
        }
    });
}

/// Hvor arbeidet som ikke er låst, er kopiert. `None` når det ikke er noe å si.
pub fn linje(rot: &Path, oppsett: &Oppsett) -> Option<String> {
    let aar = aapne_aar(rot);
    if aar.is_empty() || Konfig::les(oppsett).ok()?.plasser.is_empty() {
        return None;
    }
    let h = Husket::les(rot, oppsett);
    let mut ut = match h.tid {
        Some(t) => tr!("Det som ikke er låst, ble sist kopiert {tid} til {steder}.", tid = t.format("%d.%m.%Y %H:%M"), steder = h.steder.join(", ")),
        None => tr!("{aar} er ikke låst, og finnes bare på denne maskinen. Ekorn kan legge en kryptert kopi i lagringsstedene og holde den oppdatert (ekorn lager arbeidskopi). Den har også fødselsnumrene, og bare du kan lese den.", aar = aar.iter().map(i32::to_string).collect::<Vec<_>>().join(", ")),
    };
    if h.tid.is_some() && !h.paa {
        ut = format!("{ut} {}", tr!("Kopien holdes ikke oppdatert."));
    }
    if !h.feil.is_empty() {
        ut = format!("{ut} {}", tr!("Ekorn fikk ikke lagt kopien i {steder}.", steder = h.feil.join(", ")));
    }
    Some(ut)
}

/// Holdes kopien oppdatert?
pub fn er_paa(rot: &Path, oppsett: &Oppsett) -> bool {
    Husket::les(rot, oppsett).paa
}

/// Det `hent` fant.
#[derive(Debug)]
pub struct Hentet {
    pub sted: String,
    pub tid: NaiveDateTime,
    pub filer: Vec<String>,
    /// Bilag som skulle vært med, men som ingen av stedene har slik de var.
    pub mangler: Vec<String>,
}

/// Henter den nyeste arbeidskopien og pakker den ut i den nye mappa `til`. Bare en kopi
/// signert med eierens nøkkel åpnes.
pub fn hent_med(rot: &Path, oppsett: &Oppsett, lagre: &[Aapnet], til: &Path) -> Result<Hentet, String> {
    if !super::har_orgnr(rot) {
        return Err(tr!("Ekorn finner kopien med organisasjonsnummeret. Lag en mappe med en selskap.yaml som har org_nummer, og kjør kommandoen der. Ingenting er hentet."));
    }
    let nokkel = signering::nokkel(oppsett)?.ok_or_else(|| tr!("Signeringsnøkkelen din finnes ikke på denne maskinen, så Ekorn kan ikke se at kopien er din. Legg den tilbake fra gjenopprettingsarket. Ingenting er hentet."))?.verifying_key();
    let k = konto(rot);
    let (mut best, mut svar): (Option<(Innhold, String, Vec<u8>)>, Vec<String>) = (None, Vec::new());
    for l in lagre {
        let sted = &l.plass.navn;
        for plass in 1..=PLASSER {
            let navn = format!("{k}/{}", filnavn(plass));
            let (data, sig) = match (l.lager.hent(&navn), l.lager.hent(&format!("{navn}.sig"))) {
                (Ok(Some(d)), Ok(s)) => (d, s.unwrap_or_default()),
                (Ok(None), _) => continue,
                (Err(e), _) | (_, Err(e)) => {
                    svar.push(tr!("{navn}: svarte ikke: {e}", navn = sted, e));
                    break;
                }
            };
            if !signering::stemmer(&nokkel, &melding(&k, &data), &String::from_utf8_lossy(&sig)) {
                svar.push(tr!("{navn}: en kopi er ikke signert med din nøkkel, eller er endret, og er ikke åpnet.", navn = sted));
                continue;
            }
            match sikre::dekrypter_med(&oppsett.nokkel, &data).and_then(|t| innhold(&t).map(|i| (i, t))) {
                Ok((i, tar)) if best.as_ref().is_none_or(|(b, _, _)| i.tid > b.tid) => best = Some((i, sted.clone(), tar)),
                Ok(_) => {}
                Err(e) => svar.push(format!("{sted}: {e}")),
            }
        }
    }
    let Some((innhold, sted, tar)) = best else {
        let steder: String = svar.iter().map(|s| format!("\n  - {s}")).collect();
        return Err(tr!("Fant ingen arbeidskopi å hente. Ingenting er endret.{steder}", steder));
    };
    privat::ny_mappe(til)?;
    tar::Archive::new(flate2::read::GzDecoder::new(&tar[..])).unpack(til).map_err(|e| tr!("Kopien kan ikke pakkes ut: {e}", e))?;
    let _ = fs::remove_file(til.join(INNHOLD));
    let mangler = hent_bilag(oppsett, lagre, &nokkel, &k, &innhold, til)?;
    Ok(Hentet { sted, tid: innhold.tid, filer: laas::filer_i_aar(til)?, mangler })
}

/// Legger bilagene kopien viser til, i `til`, fra pakkene i lagringsstedene. Bare en fil med
/// sjekksummen som står i den signerte kopien, tas med. Gir navnene på dem som ikke ble funnet.
fn hent_bilag(oppsett: &Oppsett, lagre: &[Aapnet], nokkel: &ed25519_dalek::VerifyingKey, konto: &str, innhold: &Innhold, til: &Path) -> Result<Vec<String>, String> {
    let mut mangler = innhold.bilag.clone();
    // Den andre plassen har som regel de fleste av de samme filene.
    for plass in [innhold.bilag_plass, annen_bilagsplass(innhold.bilag_plass)] {
        for l in lagre {
            if mangler.is_empty() {
                return Ok(Vec::new());
            }
            let navn = format!("{konto}/{}", bilagsnavn(plass));
            let (Ok(Some(data)), Ok(Some(sig))) = (l.lager.hent(&navn), l.lager.hent(&format!("{navn}.sig"))) else { continue };
            if !signering::stemmer(nokkel, &melding(konto, &data), &String::from_utf8_lossy(&sig)) {
                continue;
            }
            let Ok(tar) = sikre::dekrypter_med(&oppsett.nokkel, &data) else { continue };
            let mut arkiv = tar::Archive::new(flate2::read::GzDecoder::new(&tar[..]));
            for mut fil in arkiv.entries().into_iter().flatten().map_while(Result::ok) {
                let Some(navn) = fil.path().ok().and_then(|p| p.to_str().map(str::to_string)).filter(|n| mangler.contains_key(n)) else { continue };
                let mut b = Vec::new();
                if fil.read_to_end(&mut b).is_err() || mangler.get(&navn) != Some(&s3::sha256_hex(&b)) {
                    continue;
                }
                let sti = til.join(&navn);
                sti.parent().map_or(Ok(()), fs::create_dir_all).and_then(|()| fs::write(&sti, &b)).map_err(|e| tr!("Kunne ikke skrive {fil}: {e}", fil = navn, e))?;
                mangler.remove(&navn);
            }
        }
    }
    Ok(mangler.into_keys().collect())
}

pub fn hent(rot: &Path, oppsett: &Oppsett, til: &Path) -> Result<Hentet, String> {
    hent_med(rot, oppsett, &aapne(oppsett, &Konfig::les(oppsett)?), til)
}

/// Det kopien sier om seg selv.
struct Innhold {
    tid: NaiveDateTime,
    bilag_plass: u64,
    bilag: Bilagsliste,
}

/// Når kopien ble laget, og bilagene den viser til: den første fila i den sier det.
fn innhold(tar: &[u8]) -> Result<Innhold, String> {
    let ukjent = || tr!("Kopien ser ikke ut som en arbeidskopi fra Ekorn.");
    let mut arkiv = tar::Archive::new(flate2::read::GzDecoder::new(tar));
    let mut foerste = arkiv.entries().ok().and_then(|mut e| e.next()).and_then(Result::ok).filter(|f| f.path().is_ok_and(|p| p.as_os_str() == INNHOLD)).ok_or_else(ukjent)?;
    let mut t = String::new();
    foerste.read_to_string(&mut t).map_err(|_| ukjent())?;
    let v: Value = serde_json::from_str(&t).map_err(|_| ukjent())?;
    let bilag = v["bilag"].as_object().map(|m| m.iter().filter(|(n, _)| er_bilag(n)).filter_map(|(n, sum)| Some((n.clone(), sum.as_str()?.to_string()))).collect()).unwrap_or_default();
    Ok(Innhold { tid: tid(&v["tid"]).ok_or_else(ukjent)?, bilag_plass: v["bilag_plass"].as_u64().unwrap_or(0), bilag })
}
