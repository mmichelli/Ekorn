//! Veiviseren som skjerm: hva den viser nå (fila fra banken, et spørsmål, at året er
//! utenfor, eller tallene før regnskapet skrives), med teksten ferdig. Svarene lagres i
//! kjernen ([`super::steg::svar`], [`super::steg::angre`], [`super::steg::skriv`]).

use std::path::Path;

use crate::kjerne;
use crate::laas;
use crate::regnskap::kr;
use crate::tr;
use crate::utseende::Utseende;
use crate::veiviser::{Feltslag, Veiviser};

use super::tekst::{uten_kommandoer, uten_kommandoer_linjer};
use super::{t, tf};

/// Et felt under et valg.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Felt {
    pub id: String,
    /// Ledeteksten med enheten: «Beløp (kroner)».
    pub ledetekst: String,
    /// `belop`, `tekst`, `dato` eller `valg`.
    pub slag: &'static str,
    pub valgfritt: bool,
    /// For `valg`: (id, tekst). Svaret er id-en.
    pub alternativer: Vec<(String, String)>,
}

/// Et valg på spørsmålet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Valg {
    pub id: String,
    pub tekst: String,
    pub forklaring: String,
    /// Velges dette, stopper veiviseren: advarselen står alltid.
    pub utenfor: Option<String>,
    /// Kan ikke velges, og hvorfor.
    pub sperret: Option<String>,
    /// Vises når valget er valgt.
    pub felt: Vec<Felt>,
}

/// Knappen som tar tilbake et svar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Angre {
    /// Svaret som tas tilbake (`veiviser_angre` med denne id-en).
    pub id: Option<String>,
    pub knapp: String,
    pub hjelp: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spoersmaal {
    pub id: String,
    pub tittel: String,
    pub tekst: String,
    pub hjelp: Vec<String>,
    /// «Lov: …», når spørsmålet bygger på en paragraf.
    pub lov: Option<String>,
    /// Kjernens feil på et svar som er gitt fra før.
    pub feil: Option<String>,
    pub valg: Vec<Valg>,
    pub svar: String,
    pub svar_hjelp: String,
    pub lagres: String,
    /// «Angre forrige svar»: tar tilbake svaret rett før dette spørsmålet.
    pub angre: Option<Angre>,
}

/// Knappen som skriver regnskapet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skriv {
    pub knapp: String,
    pub hjelp: String,
    /// Det ligger et regnskap der som ikke er ført med veiviseren: det erstattes, og
    /// knappen er en advarsel. Send `erstatt: true` til `veiviser_skriv`.
    pub erstatt: bool,
    pub advarsel: Option<String>,
    /// En assistent har svart på noe: eieren bekrefter svarene i denne dialogen først, og
    /// det eieren skrev sendes som `bekreftelse` til `veiviser_skriv`.
    pub bekreft: Option<Box<super::steg::Bekreft>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ferdig {
    /// Regnskapet er skrevet og stemmer med svarene.
    pub skrevet: bool,
    pub tittel: String,
    pub tekst: String,
    /// (navn, beløpet i kroner som tekst)
    pub noekkeltall: Vec<(String, String)>,
    /// «Merk særlig» og flaggene.
    pub merk: Option<(String, Vec<String>)>,
    pub merknader: Option<(String, Vec<String>)>,
    /// Når regnskapet ikke er skrevet ennå (eller ikke stemmer med svarene).
    pub skriv: Option<Skriv>,
    /// Når det er skrevet: det som gjenstår, nummerert.
    pub gjenstaar: Option<(String, Vec<String>)>,
    /// Når det er skrevet: knappen til bilagene, framhevet.
    pub til_bilag: Option<(String, String)>,
    pub angre: Angre,
}

/// Det skjermen viser nå.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Innhold {
    Laast { tittel: String, tekst: String },
    /// Fila fra banken mangler: velg den (`veiviser_hent_bank` med stien).
    Bank { tittel: String, tekst: String, lokalt: String, knapp: String, dialog: String, filter: String },
    /// Fila fra megleren mangler, og året føres ikke uten den: velg den (`steg::megler` med
    /// stien). `ta_tilbake` når det er et svar som ber om den.
    Megler { tittel: String, tekst: String, lokalt: String, knapp: String, dialog: String, filter: String, ta_tilbake: Option<Angre> },
    KanIkkeStarte { tittel: String, feil: String },
    /// Et svar har ført året utenfor det Ekorn fører.
    Utenfor {
        tittel: String,
        grunn: String,
        /// Veien videre: det Ekorn har kommet fram til, til regnskapsføreren. (knapp, hjelp)
        gjennomgang: (String, String),
        ta_tilbake: Option<Angre>,
    },
    Spoersmaal(Spoersmaal),
    Ferdig(Ferdig),
}

/// Ett steg som er gjort: det reglene avgjorde, eller det eieren svarte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Steg {
    pub id: String,
    pub tittel: String,
    pub utfall: String,
    pub grunn: String,
    pub flagg: Option<String>,
    /// Et svar med et flagg kan tas tilbake herfra, ikke bare det siste.
    pub ta_tilbake: Option<Angre>,
    /// Svaret er gitt av en assistent, og eieren har ikke bekreftet det.
    pub assistent: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Side {
    pub tittel: String,
    /// «Veiviseren · 3 av 12 steg».
    pub undertittel: String,
    /// (gjort, alt): framdriften.
    pub framdrift: Option<(usize, usize)>,
    pub innhold: Innhold,
    /// «Det som er gjort så langt (3 steg)», om den er foldet ut, og stegene.
    pub ferdige: Option<(String, bool, Vec<Steg>)>,
}

fn ledetekst(f: &crate::veiviser::Felt, u: &Utseende) -> String {
    match (&f.slag, f.valgfritt) {
        (Feltslag::Belop, true) => tf(u, "veiviser.felt.belop_valgfritt", &[("ledetekst", &f.ledetekst)]),
        (Feltslag::Belop, false) => tf(u, "veiviser.felt.belop", &[("ledetekst", &f.ledetekst)]),
        (Feltslag::Dato, _) => tf(u, "veiviser.felt.dato", &[("ledetekst", &f.ledetekst)]),
        (_, true) => tf(u, "veiviser.felt.valgfritt", &[("ledetekst", &f.ledetekst)]),
        _ => f.ledetekst.clone(),
    }
}

fn spoersmaal(vv: &Veiviser, s: &crate::veiviser::Spoersmaal, u: &Utseende) -> Spoersmaal {
    let valg = s
        .valg
        .iter()
        .map(|v| Valg {
            id: v.id.clone(),
            tekst: v.tekst.clone(),
            forklaring: v.forklaring.clone(),
            // Advarslene på et valg er Ekorns egne, og står alltid. En konto hos megler stopper
            // ikke året for godt når fila derfra ikke er lagt ved ennå.
            utenfor: v.utenfor.then(|| {
                if v.id == "megler" && vv.meglersteg == 0 {
                    tr!("Velger du dette, ber Ekorn om fila med bevegelsene hos megleren før veiviseren går videre.")
                } else {
                    tr!("Velger du dette, stopper veiviseren: det er utenfor det Ekorn kan føre, og en regnskapsfører må føre året.")
                }
            }),
            sperret: v.sperret.as_ref().map(|grunn| tr!("Kan ikke velges: {grunn}", grunn)),
            felt: v
                .felt
                .iter()
                .map(|f| Felt {
                    id: f.id.clone(),
                    ledetekst: ledetekst(f, u),
                    slag: match f.slag {
                        Feltslag::Belop => "belop",
                        Feltslag::Tekst => "tekst",
                        Feltslag::Dato => "dato",
                        Feltslag::Valg(_) => "valg",
                    },
                    valgfritt: f.valgfritt,
                    alternativer: if let Feltslag::Valg(a) = &f.slag { a.clone() } else { Vec::new() },
                })
                .collect(),
        })
        .collect();
    // «Angre forrige svar» tar tilbake svaret rett før spørsmålet som vises, så det er det
    // spørsmålet som kommer igjen. Svar lenger ute i fila blir stående.
    let angre = vv.ferdige.iter().rev().find(|f| !f.automatisk).map(|forrige| Angre { id: Some(forrige.id.clone()), knapp: t(u, "veiviser.angre"), hjelp: tr!("Tar tilbake svaret på «{tittel}», så det spørsmålet stilles på nytt.", tittel = forrige.tittel) });
    Spoersmaal {
        id: s.id.clone(),
        tittel: s.tittel.clone(),
        tekst: s.tekst.clone(),
        hjelp: s.hjelp.clone(),
        lov: (!s.lov.is_empty()).then(|| tf(u, "veiviser.lov", &[("lov", &s.lov.join(", "))])),
        feil: s.feil.clone(),
        valg,
        svar: t(u, "veiviser.svar"),
        svar_hjelp: t(u, "veiviser.svar.hjelp"),
        lagres: t(u, "veiviser.lagres"),
        angre,
    }
}

fn ferdig(rot: &Path, aar: i32, vv: &Veiviser, u: &Utseende) -> Ferdig {
    let aar_tekst = aar.to_string();
    let skrevet = std::fs::read_to_string(rot.join(aar.to_string()).join("regnskap.md")).ok();
    let i_takt = skrevet.as_deref().is_some_and(|md| kjerne::veiviser_avvik(rot, aar, md).is_none());
    // Flagg og merknader er Ekorns egne, og står alltid.
    let mut flagg: Vec<String> = vv.ferdige.iter().filter_map(|f| f.flagg.as_deref()).map(uten_kommandoer).collect();
    // Svar fra en assistent er forslag: det står først, og eieren bekrefter dem før noe skrives.
    let bekreft = super::steg::bekreft_svarene(rot, aar).map(Box::new);
    if bekreft.is_some() {
        flagg.insert(0, tr!("{n} av svarene er gitt av assistenten, og er merket «Foreslått av assistenten». Se over dem: du bekrefter dem før regnskapet skrives.", n = vv.assistent.len()));
    }
    let i_takt = i_takt && bekreft.is_none();
    let skriv = (!i_takt).then(|| {
        let fremmed = skrevet.as_deref().is_some_and(|md| !md.contains("Ført med Ekorns veiviser"));
        if fremmed {
            Skriv { knapp: tr!("Erstatt regnskapet som ligger der"), hjelp: String::new(), erstatt: true, advarsel: Some(tr!("Det ligger allerede et regnskap for {aar} som ikke er ført med veiviseren. Det erstattes hvis du skriver regnskapet nå.", aar)), bekreft: bekreft.clone() }
        } else if let Some(b) = bekreft.clone() {
            Skriv { knapp: b.knapp.clone(), hjelp: tr!("Se over svarene assistenten ga, og gjør dem til dine"), erstatt: false, advarsel: None, bekreft: Some(b) }
        } else {
            Skriv { knapp: t(u, "veiviser.skriv"), hjelp: t(u, "veiviser.skriv.hjelp"), erstatt: false, advarsel: None, bekreft: None }
        }
    });
    let paakrevd = vv.bilag.iter().filter(|b| b.paakrevd).count();
    Ferdig {
        skrevet: i_takt,
        tittel: if i_takt { t(u, "veiviser.skrevet.tittel") } else { t(u, "veiviser.besvart.tittel") },
        tekst: if i_takt { tf(u, "veiviser.skrevet.tekst", &[("aar", &aar_tekst)]) } else { tf(u, "veiviser.besvart.tekst", &[("aar", &aar_tekst)]) },
        noekkeltall: vv.noekkeltall.iter().map(|(navn, verdi)| (navn.clone(), kr(*verdi))).collect(),
        merk: (!flagg.is_empty()).then(|| (tr!("Merk særlig"), flagg)),
        merknader: (!vv.merknader.is_empty()).then(|| (t(u, "veiviser.merknader"), vv.merknader.clone())),
        skriv,
        gjenstaar: i_takt.then(|| {
            let linjer = [
                tf(u, "veiviser.gjenstaar.bilag", &[("paakrevd", &paakrevd.to_string()), ("anbefalt", &(vv.bilag.len() - paakrevd).to_string())]),
                t(u, "veiviser.gjenstaar.gjennomgang"),
                t(u, "veiviser.gjenstaar.protokoll"),
                t(u, "veiviser.gjenstaar.filer"),
                tf(u, "veiviser.gjenstaar.laas", &[("aar", &aar_tekst)]),
            ];
            (t(u, "veiviser.gjenstaar"), linjer.into_iter().enumerate().map(|(i, l)| format!("{}.  {l}", i + 1)).collect())
        }),
        til_bilag: i_takt.then(|| (t(u, "kort.bilag"), t(u, "kort.bilag.hjelp"))),
        angre: Angre { id: None, knapp: t(u, "veiviser.angre"), hjelp: t(u, "veiviser.angre.hjelp") },
    }
}

/// Skjermen for året slik den står nå.
pub fn side(rot: &Path, aar: i32, u: &Utseende) -> Side {
    let aar_tekst = aar.to_string();
    let tittel = tf(u, "veiviser.tittel", &[("aar", &aar_tekst)]);
    let undertittel = t(u, "veiviser.undertittel");
    let enkel = |innhold| Side { tittel: tittel.clone(), undertittel: undertittel.clone(), framdrift: None, innhold, ferdige: None };
    if laas::er_laast(rot, aar) {
        return enkel(Innhold::Laast { tittel: tf(u, "veiviser.laast.tittel", &[("aar", &aar_tekst)]), tekst: t(u, "veiviser.laast.tekst") });
    }
    // En åpningsbalanse som ikke går opp, stopper året før fila fra banken legges inn.
    if let Some(feil) = kjerne::aapning_uferdig(rot, aar).filter(|_| !rot.join(aar.to_string()).join("regnskap.md").exists()) {
        return enkel(Innhold::KanIkkeStarte { tittel: t(u, "veiviser.kan_ikke_starte"), feil: uten_kommandoer_linjer(&feil) });
    }
    if !rot.join(aar.to_string()).join("bankeksport.csv").exists() {
        return enkel(Innhold::Bank {
            tittel: t(u, "veiviser.bank.tittel"),
            tekst: tf(u, "veiviser.bank.tekst", &[("aar", &aar_tekst)]),
            lokalt: t(u, "veiviser.bank.lokalt"),
            knapp: t(u, "veiviser.bank.velg"),
            dialog: t(u, "veiviser.bank.dialog"),
            filter: t(u, "veiviser.bank.filter"),
        });
    }
    let ta_tilbake = |svar: &Option<String>| svar.as_ref().map(|id| Angre { id: Some(id.clone()), knapp: t(u, "veiviser.ta_tilbake"), hjelp: t(u, "veiviser.angre.hjelp") });
    let megler = |innledning: Option<String>, ta_tilbake: Option<Angre>| Innhold::Megler {
        tittel: t(u, "veiviser.megler.tittel"),
        tekst: innledning.into_iter().chain([tf(u, "veiviser.megler.tekst", &[("aar", &aar_tekst)])]).collect::<Vec<_>>().join("\n\n"),
        lokalt: t(u, "veiviser.bank.lokalt"),
        knapp: t(u, "veiviser.megler.velg"),
        dialog: t(u, "veiviser.megler.dialog"),
        filter: t(u, "veiviser.bank.filter"),
        ta_tilbake,
    };
    let vv = match kjerne::veiviser_naa(rot, aar) {
        Ok(vv) => vv,
        // Sto det noe hos megler 01.01, er det fila derfra som mangler.
        Err(feil) => {
            return enkel(match kjerne::hos_megler_uten_fil(rot, aar) {
                Some(belop) => megler(Some(tf(u, "veiviser.megler.inngang", &[("belop", &crate::regnskap::kr(belop)), ("aar", &aar_tekst)])), None),
                None => Innhold::KanIkkeStarte { tittel: t(u, "veiviser.kan_ikke_starte"), feil: uten_kommandoer_linjer(&feil) },
            })
        }
    };
    let gjort = vv.ferdige.len();
    let alt = vv.steg_i_alt.max(gjort + usize::from(vv.neste.is_some()));
    let innhold = if vv.trenger_megler {
        megler(None, ta_tilbake(&vv.utenfor_svar))
    } else if let Some(grunn) = &vv.utenfor {
        Innhold::Utenfor {
            tittel: tr!("{aar} kan ikke føres med Ekorn slik det står", aar),
            grunn: uten_kommandoer_linjer(grunn),
            gjennomgang: (t(u, "kort.gjennomgang"), t(u, "kort.gjennomgang.hjelp")),
            ta_tilbake: ta_tilbake(&vv.utenfor_svar),
        }
    } else if let Some(s) = &vv.neste {
        Innhold::Spoersmaal(spoersmaal(&vv, s, u))
    } else {
        Innhold::Ferdig(ferdig(rot, aar, &vv, u))
    };
    let ferdige = (!vv.ferdige.is_empty()).then(|| {
        let steg = vv
            .ferdige
            .iter()
            .map(|f| {
                // Et svar fra en assistent står for seg, med en merknad som ikke kan skjules.
                let assistent = !f.automatisk && vv.assistent.contains(&f.id);
                let flagg = f.flagg.as_deref().map(uten_kommandoer);
                Steg {
                    id: f.id.clone(),
                    tittel: f.tittel.clone(),
                    utfall: f.utfall.clone(),
                    grunn: if f.automatisk { tf(u, "veiviser.regel", &[("grunn", &f.grunn)]) } else if assistent { tr!("Foreslått av assistenten, ikke bekreftet av deg.") } else { f.grunn.clone() },
                    ta_tilbake: ((flagg.is_some() || assistent) && !f.automatisk).then(|| Angre { id: Some(f.id.clone()), knapp: t(u, "veiviser.ta_tilbake"), hjelp: t(u, "veiviser.angre.hjelp") }),
                    flagg: if assistent { Some(flagg.map_or_else(|| tr!("Foreslått av assistenten. Se over svaret før du bekrefter det."), |f| format!("{} {f}", tr!("Foreslått av assistenten. Se over svaret før du bekrefter det.")))) } else { flagg },
                    assistent,
                }
            })
            .collect();
        let aapen = u.done_open || vv.neste.is_none() && vv.utenfor.is_none();
        (tf(u, "veiviser.ferdige", &[("n", &gjort.to_string())]), aapen, steg)
    });
    Side {
        undertittel: format!("{undertittel} · {}", tf(u, "veiviser.framdrift", &[("gjort", &gjort.to_string()), ("alt", &alt.to_string())])),
        tittel,
        framdrift: Some((gjort, alt)),
        innhold,
        ferdige,
    }
}
