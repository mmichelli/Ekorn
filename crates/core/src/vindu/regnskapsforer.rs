//! Regnskapsføreren på årskortet: linjene om hva som er gjennomgått og hva som står åpent,
//! knappene for pakken og svaret, og merknadene med det eieren kan gjøre med hver.

use std::path::Path;

use crate::{laas, regnskapsforer, tr};

use super::tekst::uten_kommandoer;

/// Navnet på knappen som lager pakken.
pub(super) fn pakkeknapp() -> String {
    tr!("Lag pakke til regnskapsføreren")
}

/// Det som står om regnskapsføreren på kortet for et ført år.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kort {
    /// (linja, er det en advarsel). Alt er en advarsel, utenom at regnskapsføreren har gått
    /// gjennom året og ingenting er endret siden.
    pub linjer: Vec<(String, bool)>,
    /// «Lag pakke til regnskapsføreren»: (knapp, hjelp, tittel på dialogen der mappa velges).
    pub pakke: (String, String, String),
    /// «Legg inn svaret …»: (knapp, hjelp, navnet på filteret, tittel på dialogen). Ikke for
    /// et låst år.
    pub svar: Option<(String, String, String, String)>,
}

/// `None` når året ikke er ført.
pub fn kort(rot: &Path, aar: i32, foert: bool) -> Option<Kort> {
    if !foert {
        return None;
    }
    let uendret = regnskapsforer::les(rot, aar).ok().flatten().and_then(|t| t.gjennomgatt).is_some_and(|g| regnskapsforer::endret_siden(rot, aar, &g.versjon) == Ok(None));
    let linjer = regnskapsforer::statuslinjer(rot, aar);
    let n = linjer.len();
    Some(Kort {
        linjer: linjer.into_iter().enumerate().map(|(i, l)| (uten_kommandoer(l.trim_start_matches("  - ")), !(uendret && i + 1 == n))).collect(),
        pakke: (
            pakkeknapp(),
            tr!("Lag en pakke til regnskapsføreren i en mappe du velger: regnskapet, SAF-T, saldobalanse, hovedbok, bilag, protokoll, innsendingsstatus og et utkast til uttalelse fra styret. Filer med fødselsnummer er ikke med."),
            tr!("Velg mappa pakken skal i"),
        ),
        svar: (!laas::er_laast(rot, aar)).then(|| {
            (
                tr!("Legg inn svaret fra regnskapsføreren …"),
                tr!("Velg fila regnskapsføreren sendte tilbake (regnskapsforer.yaml). Ekorn sier fra om noe i den ikke kan leses."),
                tr!("Svaret fra regnskapsføreren (regnskapsforer.yaml)"),
                tr!("Fila fra regnskapsføreren"),
            )
        }),
    })
}

/// En åpen merknad.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Merknad {
    pub nr: String,
    /// Første linje, med nummeret foran.
    pub overskrift: String,
    /// Resten, også kommentaren.
    pub tekst: String,
    /// En merknad på et svar: (id-en til svaret, knapp, hjelp). Svaret tas tilbake med
    /// [`super::steg::merknad_ta_tilbake`].
    pub ta_tilbake: Option<(String, String, String)>,
}

/// Merknadene som står åpne: (tittelen på dialogen, merknadene).
pub fn merknader(rot: &Path, aar: i32) -> (String, Vec<Merknad>) {
    let aapne = regnskapsforer::aapne(rot, aar).unwrap_or_default();
    let merknader = aapne
        .iter()
        .map(|m| {
            let mut l = regnskapsforer::utfyllende(m, aar).into_iter().map(|x| uten_kommandoer(&x));
            let overskrift = format!("{}. {}", m.nr, l.next().unwrap_or_default());
            Merknad {
                nr: m.nr.to_string(),
                overskrift,
                tekst: l.collect::<Vec<_>>().join("\n\n"),
                ta_tilbake: match &m.gjelder {
                    regnskapsforer::Gjelder::Svar { id, .. } => Some((id.clone(), tr!("Ta tilbake svaret"), tr!("Spørsmålet stilles på nytt i veiviseren, så du kan svare annerledes."))),
                    _ => None,
                },
            }
        })
        .collect();
    (tr!("Merknader fra regnskapsføreren for {aar}", aar), merknader)
}
