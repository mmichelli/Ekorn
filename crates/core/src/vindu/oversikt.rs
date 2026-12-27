//! Oversikten og sidefeltet: fristene, de låste årene, mappa og tilbudene øverst på siden.
//! Alt et vindu trenger for å tegne dem, med teksten ferdig.

use std::path::{Path, PathBuf};

use chrono::NaiveDate;

use crate::utseende::Utseende;
use crate::{kjerne, laas, mapper, sprak, tr};

use super::{t, tf};

/// En frist i sidefeltet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frist {
    /// Dagene igjen, eller dagene siden fristen gikk ut.
    pub dager: i64,
    /// Enheten under tallet: «dag» eller «dager». Tom for frister som har gått ut.
    pub enhet: String,
    /// Hjelpeteksten på tallet.
    pub hjelp: String,
    pub navn: String,
    pub under: String,
    /// Tre uker eller mindre igjen: tallet vises som en advarsel. (Frister som har gått ut,
    /// vises alltid som en feil.)
    pub snart: bool,
}

/// Frister som har gått ut for et år som ikke er låst: sammenfoldet bak `tittel`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Forfalte {
    pub tittel: String,
    pub frister: Vec<Frist>,
    pub hva_naa: String,
}

/// Sidefeltet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sidefelt {
    pub forfalte: Option<Forfalte>,
    pub frister_tittel: String,
    pub frister: Vec<Frist>,
    pub kalender: String,
    pub kalender_hjelp: String,
    pub laaste_tittel: String,
    pub kontroller_laaste: String,
    /// «Mappe: ~/…», eller `None` når eieren har skjult den.
    pub mappe: Option<String>,
    pub bytt_selskap: String,
    pub bytt_selskap_hjelp: String,
    /// «Rett opplysningene …», når selskapet er lagret: (knapp, hjelp, fila den åpner).
    pub rett_selskap: Option<(String, String, PathBuf)>,
}

pub fn sidefelt(rot: &Path, u: &Utseende, i_dag: NaiveDate) -> Sidefelt {
    let forfalte = kjerne::forfalte(rot, i_dag);
    let forfalte = (!forfalte.is_empty()).then(|| {
        let antall: usize = forfalte.iter().map(|f| f.frister.len()).sum();
        let aar = forfalte.iter().map(|f| f.aar.to_string()).collect::<Vec<_>>().join(", ");
        Forfalte {
            tittel: if antall == 1 { tr!("1 frist for {aar} har gått ut", aar) } else { tr!("{n} frister for {aar} har gått ut", n = antall, aar) },
            frister: forfalte
                .iter()
                .flat_map(|f| {
                    f.frister.iter().map(move |(dato, navn, dager)| Frist {
                        dager: *dager,
                        enhet: String::new(),
                        hjelp: tr!("Gikk ut for {dager} dager siden", dager),
                        navn: sprak::tr(navn),
                        under: tr!("For {dager} dager siden ({dato}), for {aar}", dager, dato = dato.format("%d.%m.%Y"), aar = f.aar),
                        snart: false,
                    })
                })
                .collect(),
            hva_naa: tr!("Er det sendt inn et annet sted, er alt i orden. Hvis ikke: lever så snart du kan."),
        }
    });
    let frister = kjerne::frister(i_dag)
        .into_iter()
        .map(|f| {
            let (dager, aar) = (f.dager.to_string(), f.for_aar.to_string());
            let mut under = tf(u, "side.frist", &[("dato", &f.dato.format("%d.%m.%Y").to_string()), ("aar", &aar), ("dager", &dager)]);
            if let Some(fl) = kjerne::flyttet_fra(f.dato, f.navn) {
                under = format!("{under} · {fl}");
            }
            Frist { dager: f.dager, enhet: if f.dager == 1 { tr!("dag") } else { tr!("dager") }, hjelp: tf(u, "side.dager_igjen", &[("dager", &dager)]), navn: f.navn.to_string(), under, snart: f.dager <= 21 }
        })
        .collect();
    Sidefelt {
        forfalte,
        frister_tittel: t(u, "side.frister"),
        frister,
        kalender: tr!("Legg til i kalenderen"),
        kalender_hjelp: tr!("Lager en kalenderfil med fristene for de neste ti årene, med varsel før hver frist."),
        laaste_tittel: t(u, "side.laaste"),
        kontroller_laaste: t(u, "side.kontroller_laaste"),
        mappe: (!u.skjult("mappe")).then(|| tf(u, "side.mappe", &[("sti", &super::tekst::kort_sti(rot))])),
        bytt_selskap: tr!("Åpne et annet selskap …"),
        bytt_selskap_hjelp: tr!("Ctrl+O. Hvert selskap har sin egen mappe."),
        rett_selskap: Some(rot.join("selskap.yaml")).filter(|f| f.is_file() && !crate::skjema::kan_fylles(rot)).map(|f| {
            (tr!("Rett opplysningene om selskapet …"), tr!("Åpner selskap.yaml, fila der navn, eiere, åpningsbalanse og aksjer står. Lagre den, så leser Ekorn den på nytt."), f)
        }),
    }
}

/// Et tilbud øverst på oversikten: teksten og knappen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tilbud {
    /// `lag_selskap` (ingen selskap.yaml), `fyll_inn` (eksempelselskapet står, eller
    /// åpningsbalansen er ikke ferdig) eller
    /// `begynn` (ingen år ennå).
    pub id: &'static str,
    pub tekst: String,
    pub knapp: String,
    /// Den ene framhevede knappen på siden.
    pub framhevet: bool,
    /// For `begynn`: året veiviseren begynner på.
    pub aar: Option<i32>,
}

/// Oversikten over årskortene.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Oversikt {
    pub tittel: String,
    /// Hva Ekorn er, før selskapet er fylt inn. Tom når tittelen er navnet på selskapet.
    pub undertittel: String,
    /// Et låst år er endret: hver fil som ikke stemmer.
    pub laast_endret: Option<(String, Vec<String>)>,
    pub tilbud: Vec<Tilbud>,
    pub aar_tittel: String,
    pub bunntekst: String,
}

pub fn oversikt(rot: &Path, u: &Utseende, i_dag: NaiveDate) -> Oversikt {
    let (funn, _) = laas::kontroller(rot, false);
    if let Ok(o) = crate::lager::Oppsett::fra_miljo() {
        laas::husk_signerte(rot, &o);
    }
    let mangler_selskap = !rot.join("selskap.yaml").exists();
    let eksempel = !mangler_selskap && crate::skjema::har_eksempeldata(rot);
    // Selskapet er lagret, men åpningsbalansen går ikke opp ennå.
    let uferdig = if mangler_selskap || eksempel { None } else { kjerne::aapning_ulik(rot, kjerne::aapningsaar(rot)) };
    let aar = laas::aarsmapper(rot);
    let har_neste = aar.iter().any(|a| !super::aarskort::neste_knapp(rot, &kjerne::status(rot, *a)).is_empty());
    let mut tilbud = Vec::new();
    if mangler_selskap {
        tilbud.push(Tilbud { id: "lag_selskap", tekst: t(u, "oversikt.start"), knapp: t(u, "oversikt.lag_selskap"), framhevet: true, aar: None });
    } else if eksempel {
        // Har et år et neste steg, er det den ene framhevede knappen på siden.
        tilbud.push(Tilbud { id: "fyll_inn", tekst: tr!("Dette er eksempelselskapet. Fyll inn ditt eget, så gjelder alt under for det."), knapp: tr!("Fyll inn selskapet"), framhevet: !har_neste, aar: None });
    } else if let Some((e, g)) = uferdig.filter(|_| crate::skjema::kan_fylles(rot)) {
        let (e, g) = (crate::regnskap::kr(e), crate::regnskap::kr(g));
        tilbud.push(Tilbud { id: "fyll_inn", tekst: tr!("Åpningsbalansen er ikke ferdig: eiendeler {e}, egenkapital og gjeld {g}. Fyll den inn før det første året føres. Tallene står i balansen i fjorårets årsregnskap.", e, g), knapp: tr!("Fyll inn åpningsbalansen"), framhevet: true, aar: None });
    }
    if aar.is_empty() && !mangler_selskap {
        let foerst = kjerne::forste_aar_aa_foere(rot, i_dag);
        // Står eksempelselskapet fortsatt, er «Fyll inn selskapet» den framhevede knappen.
        tilbud.push(Tilbud { id: "begynn", tekst: tf(u, "oversikt.ingen_aar", &[("aar", &foerst.to_string())]), knapp: tr!("Begynn på {aar}", aar = foerst), framhevet: !eksempel && uferdig.is_none(), aar: Some(foerst) });
    }
    Oversikt {
        tittel: kjerne::selskapsnavn(rot).unwrap_or_else(|| "Ekorn".into()),
        undertittel: if mangler_selskap { t(u, "oversikt.undertittel") } else { String::new() },
        laast_endret: (!funn.is_empty()).then(|| (tr!("Et låst år er endret"), funn)),
        tilbud,
        aar_tittel: t(u, "oversikt.aar"),
        bunntekst: tr!("Alt ligger på denne maskinen, og ingenting sendes uten at du ber om det. Ekorn er et hjelpeverktøy, ikke en regnskapsfører."),
    }
}

/// Neste steg: knappen og året, slik tasten for neste steg finner det. `lag_selskap` når
/// selskap.yaml mangler eller åpningsbalansen ikke er ferdig, `veiviser` for det første året når det ikke er noen år, ellers
/// knappen på det nyeste året med et neste steg. `None`: ingenting å gjøre.
pub fn neste(rot: &Path, i_dag: NaiveDate) -> Option<(&'static str, Option<i32>)> {
    // Uten selskap.yaml, eller med en åpningsbalanse som ikke er ferdig: skjemaet.
    if !rot.join("selskap.yaml").exists() || (!crate::skjema::har_eksempeldata(rot) && crate::skjema::kan_fylles(rot)) {
        return Some(("lag_selskap", None));
    }
    let aar = laas::aarsmapper(rot);
    if aar.is_empty() {
        return Some(("veiviser", Some(kjerne::forste_aar_aa_foere(rot, i_dag))));
    }
    aar.into_iter().rev().map(|a| kjerne::status(rot, a)).find_map(|a| Some((super::aarskort::neste_knapp(rot, &a), Some(a.aar))).filter(|(k, _)| !k.is_empty()))
}

/// Lager selskap.yaml fra malen, og husker mappa.
pub fn lag_selskap(rot: &Path) -> Result<String, String> {
    super::skjema::ny_mappe(rot)?;
    let r = kjerne::start(rot).map(|k| k.linjer.join("\n"));
    mapper::husk(rot);
    r
}

/// Spørsmålet om et annet selskap: (tittel, tekst, de andre mappene med navn, knappen for
/// å velge en mappe).
pub fn bytt_selskap(rot: &Path) -> (String, String, Vec<(PathBuf, String)>, String) {
    let andre: Vec<(PathBuf, String)> = mapper::siste()
        .into_iter()
        .filter(|m| m != rot)
        .map(|m| {
            let navn = kjerne::selskapsnavn(&m).unwrap_or_else(|| m.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
            (m, navn)
        })
        .collect();
    let tekst = if andre.is_empty() { tr!("Hvert selskap har sin egen mappe. Velg mappa til det andre selskapet, eller en tom mappe for et nytt.") } else { tr!("Hvert selskap har sin egen mappe. Velg et av selskapene du har brukt, eller en annen mappe.") };
    let naa = kjerne::selskapsnavn(rot).unwrap_or_else(|| super::tekst::kort_sti(rot));
    (tr!("Åpne et annet selskap"), format!("{}\n\n{tekst}", tr!("Nå åpent: {naa}", naa)), andre, tr!("Velg mappe …"))
}

/// Spørsmålet om brevet: (tittel, tekst, [(id, knapp)]).
pub fn brev_spoersmaal() -> (String, String, Vec<(&'static str, String)>) {
    (
        tr!("Hvilket brev har du fått?"),
        tr!("Står det «forsinkelsesgebyr» i brevet, er det fra Regnskapsregisteret. Står det «tvangsmulkt», er det fra Skatteetaten."),
        vec![("gebyr", tr!("Forsinkelsesgebyr")), ("tvangsmulkt", tr!("Tvangsmulkt"))],
    )
}

/// Teksten i dialogen etter at fristene er skrevet: (tittel, lukk, åpne).
pub fn kalender_dialog() -> (String, String, String) {
    (tr!("Fristene er klare for kalenderen"), tr!("Lukk"), tr!("Åpne i kalenderen"))
}
