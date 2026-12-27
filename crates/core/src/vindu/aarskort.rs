//! Årskortet: året som én liste, hvert steg på sin rad, med hva som er gjort, hva som er
//! neste og knappen som gjør det. Hvilken knapp som er neste, og hva som står på hver rad,
//! avgjøres her, så hvert vindu viser året likt.

use std::path::Path;

use chrono::NaiveDate;

use crate::kjerne::{self, Aar};
use crate::utseende::Utseende;
use crate::{regnskapsforer, sikre, tr};

use super::innsending::{self, har_filer, sendt_paa_ordentlig};
use super::t;
use super::tekst::uten_kommandoer;

/// Knappen for neste steg på årskortet, som en id fra [`crate::utseende::KNAPPER`], eller
/// `merknader` når regnskapsføreren har åpne merknader. Tom når året er låst.
pub fn neste_knapp(rot: &Path, a: &Aar) -> &'static str {
    match a.steg.iter().position(|s| !s.ferdig) {
        _ if a.laast => "",
        Some(0..=2) => "veiviser",
        // Åpne merknader stopper filene til myndighetene: se dem først.
        _ if !regnskapsforer::aapne(rot, a.aar).unwrap_or_default().is_empty() => "merknader",
        Some(3) if !kjerne::registeroppgave_foer_protokoll(rot, a.aar, crate::i_dag()) => "protokoll",
        // Aksjonærregisteroppgaven har frist før generalforsamlingen, og venter ikke på protokollen.
        Some(3) if har_filer(rot, a.aar) => "send",
        // Er tallgrunnlaget utdatert, må det lages på nytt før filene.
        Some(3 | 4) if !rot.join(a.aar.to_string()).join("config.yaml").exists() || kjerne::config_avvik(rot, a.aar).is_some() => "tallgrunnlag",
        // Filene er laget og stemmer: da er det bilagene som mangler.
        Some(4) if har_filer(rot, a.aar) && kjerne::innsending_avvik(rot, a.aar).is_none() => "bilag",
        Some(3 | 4) => "filer",
        _ if kjerne::formuesverdi_mangler(rot, a.aar) && kjerne::sendt_status(rot, a.aar, kjerne::Sendes::Aksjonaerregister) == crate::sending::tilstand::Sendestatus::Sendt => "tallgrunnlag",
        // Filene er laget: send dem, så lås året når det er sendt på ordentlig.
        _ if har_filer(rot, a.aar) && !sendt_paa_ordentlig(rot, a.aar) => "send",
        _ => "laas",
    }
}

/// Hvordan en rad står.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tegn {
    /// Dette er neste steg: ●
    Naa,
    /// Gjort: ✓
    Gjort,
    /// Ikke gjort ennå: ○
    Venter,
}

impl Tegn {
    pub fn navn(self) -> &'static str {
        match self {
            Tegn::Naa => "naa",
            Tegn::Gjort => "gjort",
            Tegn::Venter => "venter",
        }
    }

    pub fn merke(self) -> &'static str {
        match self {
            Tegn::Naa => "●",
            Tegn::Gjort => "✓",
            Tegn::Venter => "○",
        }
    }
}

/// En knapp på en rad.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Knapp {
    /// En id fra [`crate::utseende::KNAPPER`].
    pub id: &'static str,
    pub navn: String,
    pub hjelp: String,
    /// Den ene knappen som er neste steg.
    pub framhevet: bool,
}

/// En rad på årskortet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rad {
    /// Hva raden er: `foer`, `bilag`, `regnskapsforer`, `generalforsamling`, `klar`, `send`,
    /// `laas`, eller for et låst år `laast` og `kopi`.
    pub id: &'static str,
    pub tittel: String,
    pub tegn: Tegn,
    /// Hjelpeteksten til tegnet: «Neste steg», «Gjort» eller «Ikke gjort».
    pub tegn_hjelp: String,
    /// Hva neste steg er, uten kommandoene fra terminalen. Bare på raden som er neste.
    pub neste: Option<String>,
    /// Det som står under: hva som mangler, fristen, hvor hvert dokument står.
    pub under: Option<String>,
    /// Om det som står under er dempet (på raden som er neste eller er gjort), eller stille.
    pub under_dempet: bool,
    /// Åpne merknader fra regnskapsføreren: knappen «Vis merknadene», framhevet.
    pub merknader: Option<String>,
    pub knapper: Vec<Knapp>,
}

/// Navnet på en knapp på kortet.
pub fn knappenavn(id: &str, a: &Aar, u: &Utseende) -> String {
    if id == "veiviser" && !a.foert { t(u, "kort.veiviser.ny") } else { t(u, &format!("kort.{id}")) }
}

/// Om sikringen står på kortet: et låst år uten kryptert kopi. `true` når nøkkelen finnes,
/// så kopien kan lages med en gang; ellers lages nøkkelen først.
pub fn sikring(a: &Aar) -> Option<bool> {
    (a.laast && !a.sikret).then(|| sikre::nokkelsti().is_ok_and(|n| n.exists()))
}

/// Merket øverst til høyre på kortet: teksten, og om det er `success` eller `dim`.
pub fn merke(a: &Aar, u: &Utseende) -> (String, &'static str) {
    match (a.laast, a.sikret) {
        (true, true) => (t(u, "oversikt.laast_sikret"), "success"),
        (true, false) => (t(u, "oversikt.laast"), "success"),
        _ => (t(u, "oversikt.aapent"), "dim"),
    }
}

/// Radene på kortet. Tasten for neste steg gjelder bare ett år ([`aar_med_neste`]): der
/// viser vinduet tasten på den framhevede knappen.
pub fn rader(rot: &Path, a: &Aar, u: &Utseende, i_dag: NaiveDate) -> Vec<Rad> {
    let aar = a.aar;
    let neste_knapp = neste_knapp(rot, a);
    let gjort = |n: usize| a.steg.get(n).is_some_and(|s| s.ferdig);
    let mangler = if a.foert && !a.laast { kjerne::bilag(rot, aar).unwrap_or_default().iter().filter(|r| r.krav.paakrevd && r.filer.is_empty()).count() } else { 0 };
    let har_filer = har_filer(rot, aar);
    let vises = |id: &str| !u.skjult(id);
    // (id, tittel, knappene, gjort (None: verken gjort eller ugjort), det som står under)
    let mut rader: Vec<(&'static str, String, Vec<&'static str>, Option<bool>, Option<String>)> = Vec::new();
    if a.laast {
        rader.push(("laast", tr!("Året er sendt inn og låst"), vec![], Some(true), None));
        rader.push(("kopi", tr!("Kryptert kopi"), vec![], Some(a.sikret), (!a.sikret).then(|| tr!("Ta en kopi som ligger et annet sted enn maskinen."))));
    } else {
        let mut foer = vec!["veiviser"];
        if a.foert && vises("kontroller") {
            foer.push("kontroller");
        }
        rader.push(("foer", tr!("Før regnskapet"), foer, Some(gjort(0) && gjort(1) && gjort(2)), None));
        rader.push(("bilag", tr!("Bilag"), if a.foert { vec!["bilag"] } else { vec![] }, Some(a.foert && mangler == 0), (mangler > 0).then(|| format!("{}.", kjerne::bilag_mangler(mangler)))));
        if vises("gjennomgang") {
            rader.push(("regnskapsforer", tr!("Regnskapsfører"), if a.foert { vec!["gjennomgang"] } else { vec![] }, None, Some(tr!("La en regnskapsfører se over året. Valgfritt, men lurt det første året."))));
        }
        rader.push(("generalforsamling", tr!("Generalforsamling"), if a.foert { vec!["protokoll"] } else { vec![] }, Some(gjort(3)), None));
        rader.push(("klar", tr!("Gjør klart til innsending"), if a.foert { vec!["tallgrunnlag", "filer"] } else { vec![] }, Some(gjort(4) && har_filer), None));
        let forfalt = kjerne::forfalte(rot, i_dag).into_iter().find(|f| f.aar == aar).map(|f| f.frister.len());
        let frist = match forfalt {
            Some(1) => Some(tr!("1 frist har gått ut. Se fristene i sidefeltet.")),
            Some(n) => Some(tr!("{n} frister har gått ut. Se fristene i sidefeltet.", n)),
            None => {
                // Innsendingene: ikke påminnelsen 2. januar, og ikke generalforsamlingen i juni.
                let innsending = |f: &kjerne::Frist| f.for_aar == aar && !["02.01", "30.06"].contains(&f.dato.format("%d.%m").to_string().as_str());
                kjerne::frister(i_dag).into_iter().find(innsending).map(|f| tr!("Neste frist: {dato}, {navn}.", dato = f.dato.format("%d.%m.%Y"), navn = f.navn))
            }
        };
        // Hvert dokument med sin status, når noe er sendt eller prøvd: da er «ikke sendt» også nyttig.
        let statuser: Vec<(innsending::Hva, innsending::Status)> = innsending::ALLE.iter().map(|h| (*h, innsending::status(rot, aar, *h, &innsending::Lokalt::default()))).collect();
        let noe_sendt = har_filer && statuser.iter().any(|(_, s)| *s != innsending::Status::IkkeSendt);
        let under: Vec<String> = noe_sendt.then(|| statuser.iter().map(|(h, s)| innsending::kort_status(*h, s))).into_iter().flatten().chain(frist).collect();
        rader.push(("send", tr!("Send inn"), if har_filer { vec!["send"] } else { vec![] }, Some(sendt_paa_ordentlig(rot, aar)), (!under.is_empty()).then(|| under.join("\n"))));
        rader.push(("laas", tr!("Lås året"), if a.foert { vec!["laas"] } else { vec![] }, Some(false), None));
    }
    // Åpne merknader fra regnskapsføreren er neste steg på den raden.
    let naa = |id: &str, knapper: &[&str]| knapper.contains(&neste_knapp) || neste_knapp == "merknader" && id == "regnskapsforer";
    // Det som kommer etter neste steg, kan ikke gjøres ennå: de radene har ingen knapp.
    let neste_rad = rader.iter().position(|(id, _, knapper, ..)| !a.laast && naa(id, knapper));
    rader
        .into_iter()
        .enumerate()
        .map(|(nr, (id, tittel, knapper, ferdig, under))| {
            let er_neste = neste_rad == Some(nr);
            let senere = neste_rad.is_some_and(|n| nr > n);
            let tegn = match (er_neste, ferdig) {
                (true, _) => Tegn::Naa,
                (_, Some(true)) => Tegn::Gjort,
                _ => Tegn::Venter,
            };
            let tegn_hjelp = t(u, match tegn {
                Tegn::Naa => "oversikt.neste_her",
                Tegn::Gjort => "oversikt.gjort",
                Tegn::Venter => "oversikt.ikke_gjort",
            });
            let vist: Vec<Knapp> = knapper
                .iter()
                // Av to knapper på en rad vises bare den som er neste, til begge er gjort.
                // Har andre levert for selskapet, låses året uten at Ekorn har sendt: låsen sier hva som mangler.
                .filter(|k| !(er_neste && knapper.contains(&neste_knapp) && **k != neste_knapp || senere && **k != "gjennomgang" && **k != "send" && !(**k == "laas" && neste_knapp == "send" && gjort(3))))
                .map(|k| Knapp { id: k, navn: knappenavn(k, a, u), hjelp: t(u, &format!("kort.{k}.hjelp")), framhevet: *k == neste_knapp })
                .collect();
            let neste = a.neste.as_deref().filter(|_| er_neste).map(uten_kommandoer);
            // Det neste steg alt sier, står ikke en gang til under.
            let under = under.filter(|u| !neste.as_ref().is_some_and(|n| n.contains(u.as_str())));
            Rad {
                id,
                tittel,
                tegn,
                tegn_hjelp,
                neste,
                under_dempet: er_neste || ferdig == Some(true),
                under,
                merknader: (er_neste && neste_knapp == "merknader").then(|| tr!("Vis merknadene")),
                knapper: vist,
            }
        })
        .collect()
}

/// Raden svaret på et steg hører til: den med knappen eieren trykket på. `hva` er navnet på
/// steget i loggen. `None` når raden ikke er på kortet: da står svaret under lista.
pub fn meldingsrad(hva: &str, rader: &[Rad]) -> Option<&'static str> {
    let ider: &[&str] = match hva {
        "sjekk" => &["foer"],
        "gjennomgang" | "regnskapsforer" => &["regnskapsforer"],
        "protokoll" => &["generalforsamling"],
        "config" | "innsending" => &["klar"],
        "send" => &["send"],
        // Et låst år har ikke lenger raden med låseknappen.
        "laas" => &["laas", "laast"],
        "sikre" | "ny-nokkel" => &["kopi"],
        _ => &[],
    };
    rader.iter().map(|r| r.id).find(|id| ider.contains(id))
}

/// Året med et neste steg, nyeste først: det tasten for neste steg gjelder.
pub fn aar_med_neste(rot: &Path, aar: &[Aar]) -> Option<i32> {
    aar.iter().find(|a| !neste_knapp(rot, a).is_empty()).map(|a| a.aar)
}
