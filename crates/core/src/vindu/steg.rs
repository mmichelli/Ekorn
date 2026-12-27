//! Hvert steg et vindu kan ta, med svaret slik eieren ser det: `Ok` med det som ble gjort,
//! eller `Err` med avvikene eller grunnen til at ingenting ble gjort. Vinduet viser svaret
//! og fører det i loggen (`logg::foer_svar`).

use std::path::Path;

use crate::kjerne::{self, Svarutfall};
use crate::veiviser::Spoersmaal;
use crate::{laas, regnskapsforer, sikre, tr};

use super::tekst::svar_av;

/// Henter fila fra banken inn i året.
pub fn bank(rot: &Path, aar: i32, fil: &Path) -> Result<String, String> {
    let navn = fil.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    kjerne::veiviser_hent_bank(rot, aar, fil).map(|n| if n == 1 { tr!("1 linje er hentet fra {fil}.", fil = navn, aar) } else { tr!("{n} linjer er hentet fra {fil}.", n, fil = navn, aar) })
}

/// Henter fila fra megleren inn i året.
pub fn megler(rot: &Path, aar: i32, fil: &Path) -> Result<String, String> {
    let navn = fil.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    kjerne::veiviser_hent_megler(rot, aar, fil).map(|n| if n == 1 { tr!("1 linje er hentet fra {fil}.", fil = navn, aar) } else { tr!("{n} linjer er hentet fra {fil}.", n, fil = navn, aar) })
}

/// Hvordan et svar i veiviseren gikk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Svar {
    /// Lagret, med kvitteringen.
    Lagret(String),
    /// Ikke lagret: et felt er feil, eller svaret kan ikke brukes. Skjemaet står som det var,
    /// og teksten vises ved spørsmålet.
    IkkeLagret(String),
}

/// Svarer på spørsmålet `s` med valget og feltene eieren fylte ut. Hvert felt kontrolleres
/// før noe lagres, så en skrivefeil vises ved feltet. `Err`: svaret kunne ikke lagres.
pub fn svar(rot: &Path, aar: i32, s: &Spoersmaal, valg: &str, verdier: &[(String, String)]) -> Result<Svar, String> {
    let Some(v) = s.valg.iter().find(|x| x.id == valg) else { return Err(tr!("«{valg}» er ikke et av valgene på «{sporsmal}». Ingenting er lagret.", valg, sporsmal = s.tittel)) };
    if let Some(grunn) = &v.sperret {
        return Ok(Svar::IkkeLagret(tr!("Kan ikke velges: {grunn}", grunn)));
    }
    let verdi = |id: &str| verdier.iter().find(|(k, _)| k == id).map(|(_, v)| v.trim().to_string()).unwrap_or_default();
    for f in &v.felt {
        if let Err(e) = crate::veiviser::kontroller_felt(f, &verdi(&f.id)) {
            return Ok(Svar::IkkeLagret(format!("{}: {e}", f.ledetekst)));
        }
    }
    let utfylt: Vec<(String, String)> = v.felt.iter().map(|f| (f.id.clone(), verdi(&f.id))).filter(|(_, v)| !v.is_empty()).collect();
    let felt: Vec<(&str, &str)> = utfylt.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    match kjerne::veiviser_svar(rot, aar, s, valg, &felt)? {
        Svarutfall::Lagret(_) => {
            let med = if utfylt.is_empty() { String::new() } else { format!(" ({})", utfylt.iter().map(|(k, v)| format!("{k}: {v}")).collect::<Vec<_>>().join(", ")) };
            Ok(Svar::Lagret(tr!("Lagret: «{sporsmal}» er besvart med «{valgt}»{med}.", sporsmal = s.tittel, valgt = v.tekst, med)))
        }
        // Et svar som ikke kan brukes lagres ikke, og skjemaet står som det var.
        Svarutfall::Avvist(grunn) => Ok(Svar::IkkeLagret(tr!("Svaret er ikke lagret. {grunn}", grunn))),
    }
}

/// Tar tilbake svaret på spørsmålet `id`, eller det siste når `id` er `None`.
pub fn angre(rot: &Path, aar: i32, id: Option<&str>) -> Result<String, String> {
    // Spørsmålets tittel, ikke id-en, i beskjeden: id-en sier ingenting til eieren.
    let titler: Vec<(String, String)> = kjerne::veiviser_naa(rot, aar).map(|vv| vv.ferdige.into_iter().map(|f| (f.id, f.tittel)).collect()).unwrap_or_default();
    kjerne::veiviser_angre(rot, aar, id).map(|angret| match angret {
        Some(id) => {
            let hva = titler.iter().find(|(i, _)| *i == id).map_or(id, |(_, t)| t.clone());
            tr!("Angret: svaret på «{hva}» er tatt tilbake. Spørsmålet stilles på nytt.", hva)
        }
        None => tr!("Det er ingen svar å angre. Ingenting er endret."),
    })
}

/// Skriver regnskapet fra svarene og kontrollerer det. `erstatt`: et regnskap som ikke er
/// ført med veiviseren, skrives over.
pub fn skriv(rot: &Path, aar: i32, erstatt: bool, i_dag: &str) -> Result<String, String> {
    kjerne::veiviser_skriv(rot, aar, erstatt, i_dag).and_then(svar_av)
}

/// Det eieren må skrive selv, i en dialog, før et steg som ikke kan angres, eller som
/// bygger på det en assistent har foreslått. Knappen virker først når feltet har `skrives`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bekreft {
    pub tittel: String,
    pub tekst: String,
    /// Ledeteksten i feltet: «Skriv «bekreft»».
    pub felt: String,
    pub skrives: String,
    pub knapp: String,
    /// Avtrykket av det dialogen viser, når det kan endres mens den står åpen. Det gis tilbake
    /// med bekreftelsen, og er noe endret siden, gjøres ingenting.
    pub avtrykk: String,
}

impl Bekreft {
    pub fn ny(tittel: String, tekst: String, skrives: String, knapp: String) -> Bekreft {
        Bekreft { felt: tr!("Skriv «{skrives}»", skrives = skrives.clone()), tittel, tekst, skrives, knapp, avtrykk: String::new() }
    }

    /// Om eieren skrev det som skal skrives. Mellomrom og store bokstaver teller ikke.
    pub fn godtar(&self, skrevet: &str) -> bool {
        let rent = |t: &str| t.chars().filter(|c| !c.is_whitespace()).flat_map(char::to_lowercase).collect::<String>();
        !self.skrives.trim().is_empty() && rent(skrevet) == rent(&self.skrives)
    }
}

/// Dialogen før regnskapet skrives, når en assistent har svart på noe: hvert svar, og at
/// eieren gjør dem til sine. `None` når alle svarene er eierens egne.
pub fn bekreft_svarene(rot: &Path, aar: i32) -> Option<Bekreft> {
    let g = kjerne::veiviser_grunnlag(rot, aar).ok()?;
    let vv = crate::veiviser::kjor(&g).ok().filter(|vv| !vv.assistent.is_empty())?;
    let mut svar: Vec<String> = vv.ferdige.iter().filter(|f| !f.automatisk && vv.assistent.contains(&f.id)).map(|f| format!("•  {}: {}", f.tittel, f.utfall)).collect();
    // Et svar veiviseren ikke bruker nå, bekreftes også, og skal derfor også vises.
    svar.extend(g.svar.0.iter().filter(|s| s.assistent && !vv.ferdige.iter().any(|f| f.id == s.id)).map(|s| format!("•  {}: {}", if s.gjelder.is_empty() { &s.id } else { &s.gjelder }, s.valg)));
    let tekst = format!(
        "{}\n\n{}\n\n{}",
        tr!("Assistenten har svart på {n} av spørsmålene. Svarene er forslag til du har sett over dem:", n = vv.assistent.len()),
        svar.join("\n"),
        tr!("Stemmer de, er de dine svar når du bekrefter, og regnskapet skrives fra dem. Stemmer ett ikke, avbryt og ta det tilbake i lista over det som er gjort.")
    );
    Some(Bekreft { avtrykk: kjerne::avtrykk_av(&g, &vv), ..Bekreft::ny(tr!("Bekreft assistentens svar for {aar}", aar), tekst, tr!("bekreft"), tr!("Bekreft og skriv regnskapet")) })
}

/// Skriver regnskapet når eieren har bekreftet assistentens svar med det [`bekreft_svarene`]
/// ber om (`skrevet`), og svarene er de eieren så (`sett`, avtrykket fra dialogen). Uten svar fra assistenten er det det samme som [`skriv`].
pub fn bekreft_og_skriv(rot: &Path, aar: i32, erstatt: bool, skrevet: &str, sett: &str, i_dag: &str) -> Result<String, String> {
    if let Some(b) = bekreft_svarene(rot, aar) {
        if !b.godtar(skrevet) {
            return Err(tr!("Skriv «{ord}» for å bekrefte assistentens svar. Ingenting er skrevet.", ord = b.skrives));
        }
        let n = kjerne::bekreft_svar(rot, aar, sett)?;
        let _ = crate::logg::foer_svar(rot, "bekreft", Some(aar), &Ok(tr!("Eieren bekreftet {n} svar fra assistenten.", n)));
    }
    skriv(rot, aar, erstatt, i_dag)
}

/// Kjører årets regnskap gjennom bokføringsmodellen og skriver spesifikasjoner og SAF-T.
pub fn kontroller(rot: &Path, aar: i32, i_dag: &str) -> Result<String, String> {
    kjerne::kontroller_aar(rot, aar, i_dag).and_then(svar_av)
}

pub fn protokoll(rot: &Path, aar: i32, moetedato: &str) -> Result<String, String> {
    if moetedato.trim().is_empty() {
        return Err(tr!("Ingen møtedato er skrevet inn. Protokollen er ikke laget."));
    }
    kjerne::skriv_protokoll(rot, aar, moetedato.trim()).and_then(svar_av)
}

/// Om det eieren har skrevet, er en møtedato. Knappen i dialogen virker først da.
pub fn er_moetedato(tekst: &str) -> bool {
    crate::dokumenter::les_dato(tekst.trim()).is_some()
}

/// Om det eieren har skrevet, er en formuesverdi, eller «vet ikke».
pub fn er_formuesverdi(tekst: &str) -> bool {
    kjerne::vet_ikke(tekst) || crate::regnskap::til_ore(tekst.trim()).is_some_and(|v| v >= 0)
}

/// Tallgrunnlaget: uten aksjer per 31.12 er formuesverdien 0, og ingenting må spørres om.
pub enum Tallgrunnlag {
    /// Spør eieren om formuesverdien av disse aksjepostene.
    Spoer(Vec<String>),
    Ferdig(Result<String, String>),
}

/// `formuesverdi` er det eieren skrev, i kroner; `None` når det ikke er spurt ennå.
pub fn tallgrunnlag(rot: &Path, aar: i32, formuesverdi: Option<&str>) -> Tallgrunnlag {
    let poster = match kjerne::aksjeposter_i_aar(rot, aar) {
        Ok(p) => p,
        Err(e) => return Tallgrunnlag::Ferdig(Err(e)),
    };
    if poster.is_empty() {
        return Tallgrunnlag::Ferdig(kjerne::skriv_config(rot, aar, None, None).and_then(svar_av));
    }
    let Some(verdi) = formuesverdi else { return Tallgrunnlag::Spoer(poster) };
    let verdi = verdi.trim();
    if kjerne::vet_ikke(verdi) {
        return Tallgrunnlag::Ferdig(kjerne::skriv_config_uten_formuesverdi(rot, aar, None).and_then(svar_av));
    }
    Tallgrunnlag::Ferdig(match crate::regnskap::til_ore(verdi).filter(|v| *v >= 0) {
        None => Err(tr!("«{verdi}» er ikke et beløp. Skriv formuesverdien i kroner, for eksempel 50000, eller «vet ikke». Ingenting er laget.", verdi)),
        Some(ore) => kjerne::skriv_config(rot, aar, Some(ore), None).and_then(svar_av),
    })
}

/// Filene til myndighetene. Ingenting sendes.
pub fn innsending(rot: &Path, aar: i32, i_dag: &str) -> Result<String, String> {
    kjerne::skriv_innsending(rot, aar, None, None, i_dag).and_then(svar_av)
}

/// Spørsmålet før låsing: advarselen og det som mangler, og avtrykket av det som låses, som
/// skal med til [`laas`]. `Err`: året kan ikke låses.
pub fn laas_spoersmaal(rot: &Path, aar: i32, i_dag: &str) -> Result<(String, String), String> {
    // Samme kontroll som i terminalen: et år med avvik låses ikke, og det som mangler vises først.
    let mangler = kjerne::foer_laas(rot, aar, i_dag)?;
    // Advarselen er Ekorns egen, og kan ikke byttes ut i look.json.
    let mut tekst = tr!("Lås først når året er sendt inn og bekreftet. En lås kan ikke angres, og Ekorn kan ikke føre en rettelse av et låst år ennå.");
    if !mangler.is_empty() {
        tekst += &format!("\n\n{}\n{}", tr!("Merk:"), mangler.iter().map(|m| format!("•  {}", super::tekst::punkt(m))).collect::<Vec<_>>().join("\n"));
    }
    Ok((super::tekst::uten_fnr(&tekst), laas::avtrykk(rot, aar)?))
}

/// Låser året slik det var da eieren ble spurt (`sett`), og signerer låsen med eierens nøkkel.
/// En lås skrives aldri på nytt.
pub fn laas(rot: &Path, aar: i32, sett: &str, i_dag: &str) -> Result<String, String> {
    laas::laas_bekreftet(rot, aar, i_dag, sett).map(|merknader| {
        let mut linjer = vec![tr!("{aar} er låst. Godt jobbet.", aar)];
        linjer.extend(merknader.iter().map(|m| super::tekst::uten_kommandoer(m)));
        if let Err(e) = crate::lager::Oppsett::fra_miljo().and_then(|o| laas::signer(rot, aar, &o)) {
            linjer.push(tr!("Merk: låsen er ikke signert: {e}", e));
        }
        if laas::git(rot, &["rev-parse", "--git-dir"]).is_some() {
            linjer.push(tr!("Mappa ligger i git: commit, tagg innsendt/{aar} og push, så er låsen varig der også.", aar));
        }
        linjer.join("\n")
    })
}

/// Kontrollen av de låste årene: (teksten, om noe er endret).
pub fn kontroller_laaste(rot: &Path) -> (String, bool) {
    let (funn, merknader) = laas::kontroller(rot, false);
    if let Ok(o) = crate::lager::Oppsett::fra_miljo() {
        laas::husk_signerte(rot, &o);
    }
    let mut linjer: Vec<String> = merknader.iter().map(|m| tr!("Merk: {m}", m)).collect();
    let feil = !funn.is_empty();
    if feil {
        linjer.extend(funn.iter().map(|f| format!("- {f}")));
    } else {
        linjer.push(tr!("OK: ingen låste år er endret."));
    }
    (linjer.join("\n"), feil)
}

/// Skriver gjennomgangen til en fil eieren velger, så den kan sendes til regnskapsfører.
pub fn gjennomgang_til_fil(rot: &Path, aar: i32, sti: &Path, i_dag: &str) -> Result<String, String> {
    kjerne::skriv_gjennomgang(rot, aar, sti, i_dag).and_then(|g| {
        let hode = tr!("Gjennomgangen er skrevet til {sti}. Den inneholder ikke fødselsnummer.", sti = sti.display());
        if g.funn.is_empty() {
            Ok(hode)
        } else {
            Err(format!("{hode}\n{}", funnliste(&g.funn)))
        }
    })
}

/// «3 funn:» og funnene som punkter.
pub fn funnliste(funn: &[String]) -> String {
    format!("{}\n{}", tr!("{n} funn:", n = funn.len()), funn.iter().map(|f| format!("- {f}")).collect::<Vec<_>>().join("\n"))
}

/// Legger en fil ved bilaget med nummeret `nr`.
pub fn legg_ved(rot: &Path, aar: i32, nr: &str, fil: &Path) -> Result<String, String> {
    kjerne::legg_ved_bilag(rot, aar, nr, fil).and_then(svar_av)
}

/// Det som står over forslagene fra en mappe med bilag.
pub fn bilagsfunn_innledning(funn: &[kjerne::Bilagsfunn]) -> String {
    let med_forslag = funn.iter().filter(|f| !f.forslag.is_empty()).count();
    match (med_forslag, funn.len()) {
        (1, 1) => tr!("Fila kan høre til et bilag som mangler. Se over, og legg den ved hvis det stemmer."),
        (0, _) => tr!("Ingen av filene passer til et bilag som mangler. Merknaden under hver fil sier hvorfor."),
        (n, alle) => tr!("{n} av {alle} filer kan høre til et bilag som mangler. Se over, og legg ved det som stemmer.", n, alle),
    }
}

/// Knappen for ett forslag: teksten, og om den er framhevet (et sikkert treff).
pub fn forslagsknapp(f: &kjerne::Bilagsforslag) -> (String, bool) {
    use crate::bilagsforslag::Styrke;
    let gjelder = crate::veiviser::vis_gjelder(&f.gjelder);
    match f.styrke {
        Styrke::Sikkert => (tr!("Legg ved bilag {nr}: {gjelder}", nr = f.nr, gjelder), true),
        Styrke::Mulig => (tr!("Kan passe til bilag {nr}: {gjelder}", nr = f.nr, gjelder), false),
        Styrke::DatoPasserIkke => (tr!("Samme beløp som bilag {nr}, men datoen passer ikke: {gjelder}", nr = f.nr, gjelder), false),
    }
}

/// Lager nøkkelen til de krypterte kopiene.
pub fn ny_nokkel(rot: &Path, i_dag: &str) -> Result<String, String> {
    sikre::klargjor_nokkel(rot, &crate::lager::Oppsett::fra_miljo()?, i_dag).map(|(sti, offentlig, laget)| {
        if !laget {
            return tr!("Nøkkelen din finnes fra før ({sti}), og brukes nå også for denne regnskapsmappa.", sti = sti.display());
        }
        format!("{}\n\n{}", tr!("Nøkkelen er laget: {sti}\nOffentlig del: {offentlig}", sti = sti.display(), offentlig), tr!("VIKTIG: Mister du nøkkelfila, kan ingen sikrede år leses igjen.\nTa vare på den og på lager-signering.txt i samme mappe, som viser at kopiene er dine.\nSkriv ut gjenopprettingsarket under Lagring: det har begge.\nLegg dem aldri i git eller sammen med kopiene."))
    })
}

/// Lager pakken til regnskapsføreren i `<mappe>/regnskapsforer-<år>`, uten filene med
/// fødselsnummer (de tas med i terminalen).
pub fn regnskapsforer_pakke(rot: &Path, aar: i32, mappe: &Path, i_dag: &str) -> Result<String, String> {
    let til = mappe.join(format!("regnskapsforer-{aar}"));
    regnskapsforer::skriv_pakke(rot, aar, regnskapsforer::Maal::Mappe(&til), i_dag, false).map(|k| k.linjer.join("\n"))
}

/// Legger inn fila regnskapsføreren sendte tilbake.
pub fn regnskapsforer_svar(rot: &Path, aar: i32, fil: &Path) -> Result<String, String> {
    regnskapsforer::legg_inn(rot, aar, fil).map(|k| k.linjer.join("\n"))
}

/// Tar tilbake svaret en merknad fra regnskapsføreren gjelder, så spørsmålet stilles på nytt.
pub fn merknad_ta_tilbake(rot: &Path, aar: i32, id: &str) -> Result<String, String> {
    let tittel = regnskapsforer::aapne(rot, aar).unwrap_or_default().into_iter().find_map(|m| match m.gjelder {
        regnskapsforer::Gjelder::Svar { id: i, tittel, .. } if i == id => Some(tittel),
        _ => None,
    });
    let Some(tittel) = tittel else { return Err(tr!("Det er ingen åpen merknad på det svaret. Ingenting er endret.")) };
    kjerne::veiviser_angre(rot, aar, Some(id)).map(|angret| match angret {
        Some(_) => tr!("Angret: svaret på «{hva}» er tatt tilbake. Spørsmålet stilles på nytt.", hva = tittel),
        None => tr!("Det er ingen svar å angre. Ingenting er endret."),
    })
}

/// Fristene til `frister.ics` i regnskapsmappa: fila, og hvordan de legges inn.
pub fn kalender(rot: &Path, i_dag: chrono::NaiveDate) -> Result<(std::path::PathBuf, String), String> {
    let fil = rot.join("frister.ics");
    kjerne::skriv_kalender(rot, &fil, i_dag).map(|linjer| (fil, linjer.iter().map(|l| l.trim_start().to_string()).collect::<Vec<_>>().join("\n\n")))
}

/// Hva et brev om forsinkelsesgebyr (`gebyr`) eller tvangsmulkt (`tvangsmulkt`) betyr, og
/// hva som gjøres i dag: (tittel, tekst).
pub fn brev(rot: &Path, hva: &str, i_dag: chrono::NaiveDate) -> Result<(String, String), String> {
    let linjer = kjerne::brev(rot, Some(hva), i_dag)?;
    let (tittel, resten) = linjer.split_first().map(|(t, r)| (t.clone(), r.to_vec())).unwrap_or_default();
    Ok((tittel, resten.iter().map(|l| l.trim_start()).collect::<Vec<_>>().join("\n").trim().to_string()))
}

/// Når et svar kommer uten at et spørsmål venter.
pub fn intet_spoersmaal() -> String {
    tr!("Det er ikke noe spørsmål som venter på svar. Ingenting er lagret.")
}
