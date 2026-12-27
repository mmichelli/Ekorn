//! Hvor står hvert regnskapsår, og hva er neste steg og neste frist?

use std::path::Path;

use chrono::{Datelike, NaiveDate};

use crate::{laas, saft, sikre, spes, spor, tr, trygt};

pub struct Steg {
    pub navn: &'static str,
    pub ferdig: bool,
}

pub struct Aar {
    pub aar: i32,
    pub steg: Vec<Steg>,
    pub neste: Option<String>,
    pub foert: bool,
    pub laast: bool,
    pub sikret: bool,
}

/// (navn, fila som viser at steget er gjort, hva du gjør for å komme dit)
const STEG: [(&str, &str, &str); 5] = [
    (crate::n_!("Bankeksport"), "bankeksport.csv", crate::n_!("Last ned årets transaksjoner fra nettbanken og legg inn bankfila (ekorn foer {aar} --bank <fil>).")),
    (crate::n_!("Ført"), "regnskap.md", crate::n_!("Før regnskapet for {aar} (ekorn foer {aar}).")),
    (crate::n_!("Kontrollert"), "spesifikasjoner.md", crate::n_!("Kontroller regnskapet (ekorn sjekk {aar}).")),
    (crate::n_!("Protokoll"), "protokoll.md", crate::n_!("Lag protokollen for generalforsamlingen (ekorn protokoll {aar}).")),
    (crate::n_!("Klar til innsending"), "config.yaml", crate::n_!("Lag tallgrunnlaget og så filene til myndighetene (ekorn config {aar}, deretter ekorn innsending {aar}).")),
];

/// En tekst fra en fast tabell, på språket som brukes nå, for felt som er `&'static str`.
/// Hver oversettelse lages én gang og beholdes, så minnet ikke vokser.
fn statisk(nb: &'static str) -> &'static str {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    if crate::sprak::naa() == crate::sprak::Sprak::Nb {
        return nb;
    }
    static KART: OnceLock<Mutex<HashMap<&'static str, &'static str>>> = OnceLock::new();
    let mut kart = KART.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner());
    kart.entry(nb).or_insert_with(|| Box::leak(crate::sprak::tr(nb).into_boxed_str()))
}

fn steg_hint(i: usize, aar: i32) -> String {
    crate::sprak::fyll_inn(&crate::sprak::tr(STEG[i].2), &[("aar", &aar)])
}

pub fn status(rot: &Path, aar: i32) -> Aar {
    let mappe = rot.join(aar.to_string());
    let laast = laas::er_laast(rot, aar);
    // Sikret: en kryptert kopi med `ekorn sikre`, eller hele kopier på lagringsstedene.
    let sikret = sikre::er_sikret(rot, aar) || (laast && crate::lager::Oppsett::fra_miljo().is_ok_and(|o| crate::lager::er_sikret(rot, &o, aar, crate::i_dag())));
    let mut steg: Vec<Steg> = STEG
        .iter()
        .map(|(navn, fil, _)| Steg { navn: statisk(navn), ferdig: mappe.join(fil).exists() || (laast && *fil == "bankeksport.csv") })
        .collect();
    // Et regnskap som ikke lenger følger av grunnlaget er verken ført eller kontrollert.
    let ute_av_takt = if laast { None } else { trygt::les(rot, mappe.join("regnskap.md")).ok().and_then(|md| veiviser_avvik(rot, aar, &md)) };
    // Det som bygger på regnskapet er ikke gjort før regnskapet er skrevet på nytt.
    if ute_av_takt.is_some() {
        for s in &mut steg[2..] {
            s.ferdig = false;
        }
    }
    let (protokoll_ut, config_ut) = if laast || ute_av_takt.is_some() { (None, None) } else { (protokoll_avvik(rot, aar), config_avvik(rot, aar).or_else(|| innsending_avvik(rot, aar))) };
    steg[3].ferdig &= protokoll_ut.is_none();
    steg[4].ferdig &= config_ut.is_none();
    // Året er ikke klart til innsending så lenge et påkrevd bilag mangler.
    let mangler_bilag = if laast || !steg[4].ferdig { 0 } else { bilag(rot, aar).map(|r| r.iter().filter(|r| r.krav.paakrevd && r.filer.is_empty()).count()).unwrap_or(0) };
    if mangler_bilag > 0 {
        steg[4].ferdig = false;
    }
    let mut utdatert = protokoll_ut.into_iter().chain(config_ut);
    let lenke = if laast { None } else { trygt::lenkefeil(rot, aar) };
    let foer_stiftet = if laast { None } else { foer_stiftelse(rot, aar) };
    let neste = if laast {
        (!sikret).then(|| tr!("Sikre en kryptert kopi i en mappe utenfor denne maskinen (ekorn sikre {aar} --til <mappe>).", aar))
    } else if lenke.is_some() {
        lenke
    } else if foer_stiftet.is_some() {
        foer_stiftet
    } else if let Some(m) = aapning_uferdig(rot, aar).filter(|_| !mappe.join("regnskap.md").exists()) {
        Some(m)
    } else if let Some(grunn) = ute_av_takt {
        Some(tr!("Regnskapet stemmer ikke lenger med grunnlaget. {grunn}", grunn))
    } else if let Some(grunn) = utdatert.next() {
        Some(grunn)
    } else if let Some(m) = crate::regnskapsforer::neste(rot, aar) {
        Some(m)
    } else {
        let har_filer = || laas::filer_i_aar(&mappe).unwrap_or_default().iter().any(|f| f.starts_with("innsending/"));
        Some(match steg.iter().position(|s| !s.ferdig) {
            // Bare bilagene mangler. Filene kan lages uten dem, så det kommer først.
            Some(4) if mangler_bilag > 0 && har_filer() => tr!("{mangler}. Legg dem ved før du sender inn: de kan ikke legges ved etter at året er låst (ekorn bilag {aar}).", mangler = bilag_mangler(mangler_bilag), aar),
            Some(4) if mangler_bilag > 0 => tr!("Lag filene til myndighetene (ekorn innsending {aar}).", aar),
            // Midt i veiviseren: si hvor langt den er kommet, eller at den er stoppet.
            Some(1) => match veiviser_naa(rot, aar) {
                Ok(vv) if vv.trenger_megler => venter_paa_megler(aar),
                Ok(vv) if vv.utenfor.is_some() => tr!("Veiviseren har stoppet: {aar} kan ikke føres i Ekorn slik det står. Veiviseren viser hvorfor (ekorn foer {aar}). Må en regnskapsfører føre året, lager gjennomgangen det de trenger (ekorn gjennomgang {aar}).", aar),
                Ok(vv) if vv.ferdige.iter().any(|f| !f.automatisk) => match &vv.neste {
                    Some(s) => tr!("Fortsett veiviseren: {ferdige} av {i_alt} steg er ferdige, og neste er «{neste}» (ekorn foer {aar}).", aar, ferdige = vv.ferdige.len(), i_alt = vv.steg_i_alt.max(vv.ferdige.len() + 1), neste = s.tittel),
                    None => tr!("Alle spørsmål er besvart. Skriv regnskapet (ekorn foer {aar} --skriv).", aar),
                },
                Err(_) if hos_megler_uten_fil(rot, aar).is_some() => venter_paa_megler(aar),
                _ => steg_hint(1, aar),
            },
            Some(3) if registeroppgave_foer_protokoll(rot, aar, crate::i_dag()) => {
                let hva = if !mappe.join("config.yaml").exists() {
                    tr!("Lag tallgrunnlaget (ekorn config {aar}).", aar)
                } else if crate::sending::tilstand::grunnlag(&mappe, Sendes::Aksjonaerregister.navn()).is_empty() {
                    tr!("Lag filene til myndighetene (ekorn innsending {aar}).", aar)
                } else {
                    neste_innsending(rot, aar)
                };
                tr!("{hva} Aksjonærregisteroppgaven har frist 31. januar, og trenger verken protokollen eller formuesverdien av aksjene. Protokollen lager du når generalforsamlingen er holdt.", hva)
            }
            Some(i) => steg_hint(i, aar),
            None if !har_filer() => tr!("Lag filene til myndighetene (ekorn innsending {aar}).", aar),
            None => neste_innsending(rot, aar),
        })
    };
    steg.push(Steg { navn: statisk(crate::n_!("Låst")), ferdig: laast });
    steg.push(Steg { navn: statisk(crate::n_!("Sikret")), ferdig: sikret });
    Aar { aar, steg, neste, foert: mappe.join("regnskap.md").exists(), laast, sikret }
}

pub struct Frist {
    pub dato: NaiveDate,
    pub dager: i64,
    pub navn: &'static str,
    pub for_aar: i32,
}

/// Årshjulet for et passivt holdingselskap med kalenderår som regnskapsår.
const AARSHJUL: [(u32, u32, &str); 5] = [
    (1, 2, crate::n_!("Start årsoppgjøret (påminnelse, ingen frist)")),
    (1, 31, crate::n_!("Aksjonærregisteroppgaven (RF-1086)")),
    (5, 31, crate::n_!("Skattemeldingen for AS")),
    (6, 30, crate::n_!("Ordinær generalforsamling")),
    (7, 31, crate::n_!("Årsregnskapet til Regnskapsregisteret")),
];

/// Tidspunktet nå i UTC, slik iCalendar skriver det.
pub fn tidsstempel_utc() -> String {
    chrono::Utc::now().format("%Y%m%dT%H%M%SZ").to_string()
}

/// Hva som gjøres ved hver frist, og hvem som er mottaker eller hjemmel.
const AARSHJUL_HVA: [(&str, &str); 5] = [
    (crate::n_!("Last ned fjorårets transaksjoner fra nettbanken og før året i Ekorn (ekorn foer <år> --bank <fil>)."), crate::n_!("Anbefalt start, ingen lovfrist")),
    (crate::n_!("Lag tallgrunnlaget og filene (ekorn config, ekorn innsending), og send aksjonærregisteroppgaven."), "Skatteetaten"),
    (crate::n_!("Send skattemeldingen med næringsspesifikasjon. Regnskapet må være ført og kontrollert først."), "Skatteetaten"),
    (crate::n_!("Hold generalforsamling, godkjenn årsregnskapet og vedta eventuelt utbytte. Lag protokollen i Ekorn med datoen møtet faktisk ble holdt (ekorn protokoll <år>)."), crate::n_!("Aksjeloven § 5-5: innen seks måneder etter regnskapsårets slutt")),
    (crate::n_!("Send årsregnskapet. Etter fristen løper det forsinkelsesgebyr."), crate::n_!("Brønnøysundregistrene, regnskapsloven § 8-2")),
];

/// Hvor mange år kalenderfila dekker.
pub const AAR_I_KALENDEREN: usize = 10;

/// En kalenderfil (iCalendar) med fristene for `AAR_I_KALENDEREN` år fra `start_aar`.
/// Hver frist står med sin egen dato, flyttet fra helg og helligdag der loven sier det,
/// så fila gjentar ikke en dato hvert år. Id-en er fast for selskapet og fristen: importeres
/// fila på nytt, oppdaterer kalenderen fristene i stedet for å legge dem til to ganger.
/// Id-en bygger på organisasjonsnummeret når det er der, så et nytt navn ikke gir fristene
/// to ganger, og to selskaper med samme navn ikke skriver over hverandre.
/// Varsel 21, 7 og 1 dag før.
pub fn frister_ics(start_aar: i32, selskap: &str, org_nummer: &str, stempel: &str) -> String {
    let t = |s: &str| s.replace('\\', "\\\\").replace(';', "\\;").replace(',', "\\,").replace('\n', "\\n");
    // RFC 5545: linjer over 75 oktetter brettes med CRLF og et mellomrom.
    let brett = |linje: String| {
        let mut deler = Vec::new();
        let mut rest = linje.as_str();
        let mut grense = 75;
        while rest.len() > grense {
            let mut kutt = grense;
            while !rest.is_char_boundary(kutt) {
                kutt -= 1;
            }
            deler.push(rest[..kutt].to_string());
            rest = &rest[kutt..];
            grense = 74;
        }
        deler.push(rest.to_string());
        deler.join("\r\n ")
    };
    // Fast del av id-en for selskapet: bare a-z og 0-9, så den er lik på alle maskiner.
    let nokkel: String = selskap
        .to_lowercase()
        .replace('æ', "ae")
        .replace('ø', "o")
        .replace('å', "a")
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|d| !d.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    let nokkel = if org_nummer.len() == 9 && org_nummer.chars().all(|c| c.is_ascii_digit()) {
        org_nummer.to_string()
    } else if nokkel.is_empty() {
        "selskap".to_string()
    } else {
        nokkel
    };
    let mut linjer = vec!["BEGIN:VCALENDAR".to_string(), "VERSION:2.0".into(), "PRODID:-//Ekorn//Frister//NO".into(), "CALSCALE:GREGORIAN".into(), "METHOD:PUBLISH".into(), format!("X-WR-CALNAME:{}", t(&if selskap.is_empty() { tr!("Ekorn: frister") } else { tr!("Ekorn: frister {selskap}", selskap) }))];
    for aar in start_aar..start_aar + AAR_I_KALENDEREN as i32 {
        for ((mnd, dag, navn_nb), (hva, hvem)) in AARSHJUL.iter().zip(AARSHJUL_HVA) {
            let dato = fristdato(aar, *mnd, *dag);
            let regnskapsaar = aar - 1;
            let (navn, hva, hvem) = (crate::sprak::tr(navn_nb), crate::sprak::tr(hva), crate::sprak::tr(hvem));
            let navn_aar = tr!("{navn} for {aar}", navn, aar = regnskapsaar);
            let tittel = if selskap.is_empty() { navn_aar.clone() } else { format!("{selskap}: {navn_aar}") };
            let mut beskrivelse = tr!("{hva} Gjelder regnskapsåret før. ({hvem})", hva, hvem);
            if let Some(f) = flyttet_fra(dato, navn_nb) {
                beskrivelse = format!("{beskrivelse} {}", tr!("Fristen er {flyttet}, fordi den dagen ikke er en virkedag.", flyttet = f));
            }
            linjer.extend([
                "BEGIN:VEVENT".to_string(),
                format!("UID:ekorn-{nokkel}-{aar}{mnd:02}{dag:02}@ekorn"),
                format!("DTSTAMP:{stempel}"),
                format!("DTSTART;VALUE=DATE:{}", dato.format("%Y%m%d")),
                format!("DTEND;VALUE=DATE:{}", (dato + chrono::Days::new(1)).format("%Y%m%d")),
                format!("SUMMARY:{}", t(&tittel)),
                format!("DESCRIPTION:{}", t(&beskrivelse)),
                "TRANSP:TRANSPARENT".into(),
            ]);
            for dager in [21, 7, 1] {
                linjer.extend(["BEGIN:VALARM".to_string(), "ACTION:DISPLAY".into(), format!("DESCRIPTION:{}", t(&navn_aar)), format!("TRIGGER:-P{dager}D"), "END:VALARM".into()]);
            }
            linjer.push("END:VEVENT".into());
        }
    }
    linjer.push("END:VCALENDAR".into());
    linjer.into_iter().map(brett).collect::<Vec<_>>().join("\r\n") + "\r\n"
}

/// Første påskedag (gregoriansk, Meeus/Jones/Butcher).
pub fn forste_paaskedag(aar: i32) -> NaiveDate {
    let (a, b, c) = (aar % 19, aar / 100, aar % 100);
    let (d, e) = (b / 4, b % 4);
    let f = (b + 8) / 25;
    let g = (b - f + 1) / 3;
    let h = (19 * a + b - d - g + 15) % 30;
    let (i, k) = (c / 4, c % 4);
    let l = (32 + 2 * e + 2 * i - h - k) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let mnd = (h + l - 7 * m + 114) / 31;
    let dag = (h + l - 7 * m + 114) % 31 + 1;
    NaiveDate::from_ymd_opt(aar, mnd as u32, dag as u32).unwrap()
}

/// Ikke lørdag, søndag eller helligdag etter helligdagsloven § 2.
pub fn er_virkedag(dato: NaiveDate) -> bool {
    use chrono::Weekday;
    if matches!(dato.weekday(), Weekday::Sat | Weekday::Sun) {
        return false;
    }
    let p = forste_paaskedag(dato.year());
    let fra_paaske = (dato - p).num_days();
    let fast = matches!((dato.month(), dato.day()), (1, 1) | (12, 25) | (12, 26));
    // Skjærtorsdag, langfredag, annen påskedag, Kristi himmelfartsdag, annen pinsedag.
    !(fast || matches!(fra_paaske, -3 | -2 | 1 | 39 | 50))
}

/// En frist etter skatteforvaltningsloven som ender på en lørdag eller helligdag, forlenges
/// til nærmeste virkedag (sktfvl. § 5-5, jf. domstolloven § 149). Gjelder
/// aksjonærregisteroppgaven og skattemeldingen. Generalforsamlingen (aksjeloven) og
/// årsregnskapet (gebyret løper fra 1. august) står på datoen: den tidlige er den trygge.
fn fristdato(aar: i32, mnd: u32, dag: u32) -> NaiveDate {
    let mut dato = NaiveDate::from_ymd_opt(aar, mnd, dag).unwrap();
    if matches!((mnd, dag), (1, 31) | (5, 31)) {
        while !er_virkedag(dato) {
            dato = dato.succ_opt().unwrap();
        }
    }
    dato
}

/// Skriver kalenderfila med fristene til `fil` og gir tilbake linjene som forklarer hvordan
/// den legges inn. Fila skrives ikke over hvis den finnes og ikke er en kalenderfil.
pub fn skriv_kalender(rot: &Path, fil: &Path, i_dag: NaiveDate) -> Result<Vec<String>, String> {
    let vis = fil.display().to_string();
    let fil = &trygt::oppgitt(fil);
    if fil.exists() && !trygt::les(rot, fil).is_ok_and(|t| t.starts_with("BEGIN:VCALENDAR")) {
        return Err(tr!("{fil} finnes fra før og er ikke en kalenderfil. Velg et annet filnavn. Ingenting er endret.", fil = vis));
    }
    let navn = selskapsnavn(rot).unwrap_or_default();
    let fantes = fil.exists();
    // Er årets siste frist passert, begynner kalenderen neste år.
    let siste = AARSHJUL.iter().map(|(m, d, _)| fristdato(i_dag.year(), *m, *d)).max().unwrap_or(i_dag);
    let fra = if siste < i_dag { i_dag.year() + 1 } else { i_dag.year() };
    let til = fra + AAR_I_KALENDEREN as i32 - 1;
    trygt::skriv(rot, fil, frister_ics(fra, &navn, &org_nummer(rot).unwrap_or_default(), &tidsstempel_utc())).map_err(|e| tr!("Kunne ikke skrive {fil}: {e}", fil = vis, e))?;
    let mut linjer = vec![if navn.is_empty() {
        tr!("Skrev {fil}, med fristene fra {fra} til {til} og varsel 21, 7 og 1 dag før.", fil = vis, fra, til)
    } else {
        tr!("Skrev {fil} for {selskap}, med fristene fra {fra} til {til} og varsel 21, 7 og 1 dag før.", fil = vis, selskap = navn, fra, til)
    }];
    if fantes {
        linjer.push(tr!("Erstattet den forrige fila med samme navn."));
    }
    linjer.extend([

        tr!("Slik legger du dem inn:"),
        tr!("  Kalender på Mac, Outlook eller Kalender i Linux: åpne fila, så spør kalenderen hvor den skal legge fristene."),
        tr!("  Google Kalender: Innstillinger, Importer og eksporter, Importer, og velg fila (calendar.google.com/calendar/r/settings/export)."),
        tr!("  iPhone: legg fila i Google Kalender eller iCloud først, eller send den til deg selv og trykk på den."),
        tr!("Lag fila på nytt om noen år, eller når et nytt selskap er med. Hver frist har en fast id, så kalenderen oppdaterer fristene i stedet for å legge dem inn to ganger."),
    ]);
    Ok(linjer)
}

/// «flyttet fra lørdag 31.01.2026» når fristen er forlenget fordi den falt på en
/// lørdag, søndag eller helligdag.
pub fn flyttet_fra(frist: NaiveDate, navn: &str) -> Option<String> {
    let (mnd, dag, _) = AARSHJUL.iter().find(|(_, _, n)| *n == navn)?;
    let opprinnelig = NaiveDate::from_ymd_opt(frist.year(), *mnd, *dag)?;
    (opprinnelig != frist).then(|| {
        let dag = match opprinnelig.weekday() {
            chrono::Weekday::Sat => tr!("lørdag"),
            chrono::Weekday::Sun => tr!("søndag"),
            _ => tr!("helligdagen"),
        };
        tr!("flyttet fra {dag} {dato}", dag, dato = opprinnelig.format("%d.%m.%Y"))
    })
}

/// Forklaringen som står under fristene.
pub fn fristregel() -> String {
    tr!("En frist til Skatteetaten som faller på en lørdag, søndag eller helligdag, flyttes til neste virkedag (skatteforvaltningsloven § 5-5). Fristen til Regnskapsregisteret flyttes ikke: gebyret løper fra 1. august. Har du fått utsettelse, gjelder den.")
}

pub fn frister(i_dag: NaiveDate) -> Vec<Frist> {
    let mut ut: Vec<Frist> = AARSHJUL
        .iter()
        .map(|(mnd, dag, navn)| {
            let mut dato = fristdato(i_dag.year(), *mnd, *dag);
            if dato < i_dag {
                dato = fristdato(i_dag.year() + 1, *mnd, *dag);
            }
            Frist { dato, dager: (dato - i_dag).num_days(), navn: statisk(navn), for_aar: dato.year() - 1 }
        })
        .collect();
    ut.sort_by_key(|f| f.dato);
    ut
}

/// Selskapsnavnet fra `selskap.yaml`, uten å lese resten (fila har fødselsnummer).
pub fn selskapsnavn(rot: &Path) -> Option<String> {
    let tekst = trygt::les(rot, "selskap.yaml").ok()?;
    tekst.lines().find_map(|l| {
        let l = l.trim();
        let v = l.strip_prefix("navn:")?.split('#').next()?.trim().trim_matches(['"', '\'']).to_string();
        (!v.is_empty()).then_some(v)
    })
}

/// Selskapets organisasjonsnummer fra `selskap.yaml`: det første `org_nummer`, som står
/// under `selskap:` før eierpostene.
pub fn org_nummer(rot: &Path) -> Option<String> {
    let tekst = trygt::les(rot, "selskap.yaml").ok()?;
    tekst.lines().find_map(|l| {
        let v = l.trim().strip_prefix("org_nummer:")?.split('#').next()?.trim().trim_matches(['"', '\'']).to_string();
        (!v.is_empty()).then_some(v)
    })
}

/// Resultatet av å kontrollere et regnskapsår.
#[derive(Debug)]
pub struct Kontroll {
    /// Det som ble gjort, og merknader.
    pub linjer: Vec<String>,
    /// Tomt hvis året stemmer.
    pub avvik: Vec<String>,
    /// Filene som ble skrevet.
    pub filer: Vec<std::path::PathBuf>,
}

/// Regnskapet for året mot bokføringsmodellen, slik det er når året er låst eller åpent.
pub(crate) fn sjekk_aar(rot: &Path, aar: i32, regnskap: &str, selskap: Option<&spor::Selskap>) -> Result<spor::Sjekk, String> {
    let s = spor::sjekk(regnskap, selskap)?;
    Ok(if laas::er_laast(rot, aar) { s.som_laast() } else { s })
}

/// Avvikene ut over bokføringsmodellen: et endret låst år, og for et åpent år grunnlaget,
/// bilagene, protokollen, tallgrunnlaget og filene til myndighetene.
fn tilleggsavvik(rot: &Path, aar: i32, regnskap: &str) -> Vec<String> {
    let mut avvik: Vec<String> = laas::kontroller(rot, false).0.into_iter().map(|f| tr!("Et låst år er endret: {f}", f)).collect();
    if !laas::er_laast(rot, aar) {
        avvik.extend(trygt::lenkefeil(rot, aar));
        avvik.extend(veiviser_avvik(rot, aar, regnskap));
        match bilag(rot, aar) {
            Ok(rader) => avvik.extend(rader.into_iter().filter_map(|r| r.feil)),
            // Kan lista ikke leses, vet ikke Ekorn hva som mangler.
            Err(e) => avvik.push(e),
        }
        avvik.extend(protokoll_avvik(rot, aar));
        let config = config_avvik(rot, aar);
        if config.is_none() {
            avvik.extend(innsending_avvik(rot, aar));
        }
        avvik.extend(config);
    }
    avvik
}

/// Kjører `<år>/regnskap.md` gjennom bokføringsmodellen. Stemmer alt, skrives
/// `<år>/spesifikasjoner.md` og `<år>/saf-t.xml`. Et låst år får aldri nye filer.
/// `Err` betyr at kontrollen ikke kunne kjøres.
pub fn kontroller_aar(rot: &Path, aar: i32, i_dag: &str) -> Result<Kontroll, String> {
    glem_bilagssummer();
    let mappe = rot.join(aar.to_string());
    let regnskap = trygt::les(rot, mappe.join("regnskap.md")).map_err(|e| trygt::lesefeil(&e, || tr!("Fant ikke {aar}/regnskap.md. Før regnskapet først.", aar)))?;
    let selskap = match trygt::les(rot, "selskap.yaml") {
        Ok(t) => Some(spor::Selskap::les(&t)?),
        Err(_) => None,
    };
    let s = sjekk_aar(rot, aar, &regnskap, selskap.as_ref())?;
    if s.aar != aar {
        return Err(tr!("{aar}/regnskap.md gjelder {annet}, ikke {aar}. Ingenting er kontrollert.", aar, annet = s.aar));
    }
    let mut linjer: Vec<String> = s.merknader.iter().map(|m| tr!("Merk: {m}", m)).collect();
    let mut avvik = s.avvik.clone();
    let mut filer = Vec::new();
    avvik.extend(tilleggsavvik(rot, aar, &regnskap));
    if laas::er_laast(rot, aar) {
        linjer.push(tr!("{aar} er låst: spesifikasjoner og SAF-T skrives ikke på nytt.", aar));
    } else if avvik.is_empty() {
        let mut skriv = |navn: &str, innhold: String| {
            filer.push(mappe.join(navn));
            trygt::skriv(rot, mappe.join(navn), innhold).map_err(|e| format!("{aar}/{navn}: {e}"))
        };
        skriv("spesifikasjoner.md", spes::bygg(&s)?)?;
        linjer.push(tr!("Spesifikasjoner: skrevet til {aar}/spesifikasjoner.md.", aar));
        match &selskap {
            None => linjer.push(tr!("SAF-T: ikke skrevet, fordi selskap.yaml mangler. Lag den med ekorn start.")),
            Some(sel) => {
                let versjon = saft::versjon_for(aar);
                skriv("saf-t.xml", saft::bygg(&s, sel, versjon, i_dag)?)?;
                linjer.push(tr!("SAF-T {versjon}: skrevet til {aar}/saf-t.xml.", versjon, aar));
            }
        }
    }
    if avvik.is_empty() {
        linjer.push(if s.spor.len() == 1 { tr!("OK: Posteringen for {aar} er kontrollert, og tallene i regnskap.md stemmer.", aar) } else { tr!("OK: Alle {n} posteringene for {aar} er kontrollert, og tallene i regnskap.md stemmer.", n = s.spor.len(), aar) });
    }
    Ok(Kontroll { linjer, avvik, filer })
}

/// Skriver filene til myndighetene fra `<år>/config.yaml` til `<år>/innsending/` (eller
/// `til`). Ingenting sendes. Hvert dokument kontrolleres for seg: feil i ett stopper bare
/// det, og gamle filer for et dokument fjernes alltid, så en utdatert fil ikke blir liggende.
/// Aksjonærregisterfilene inneholder fødselsnummer og er unntatt fra git i `.gitignore`.
///
/// Skattemeldingen kontrolleres alltid, men filene skrives bare når `partsnummer` er
/// oppgitt: det er Skatteetatens nummer for selskapet, og står i den forhåndsutfylte
/// skattemeldingen.
pub fn skriv_innsending(rot: &Path, aar: i32, til: Option<&Path>, partsnummer: Option<u64>, i_dag: &str) -> Result<Kontroll, String> {
    use crate::innsending::{config, skattemelding};
    if let Some(grunn) = trygt::lenkefeil(rot, aar) {
        return Err(tr!("{grunn}\nIngen filer er skrevet.", grunn));
    }
    // Det regnskapsføreren venter svar på kommer først: ellers ber Ekorn om et tallgrunnlag
    // som ikke kan brukes før merknadene er avklart.
    if !laas::er_laast(rot, aar) {
        if let Some(grunn) = crate::regnskapsforer::sperre(rot, aar) {
            return Err(tr!("{grunn}\nIngen filer er skrevet.", grunn));
        }
    }
    let yaml = trygt::les(rot, rot.join(aar.to_string()).join("config.yaml")).map_err(|e| trygt::lesefeil(&e, || tr!("Fant ikke {aar}/config.yaml, tallgrunnlaget for innsendingen. Lag det fra det ferdige regnskapet (ekorn config {aar}). Ingen filer er skrevet.", aar)))?;
    if !laas::er_laast(rot, aar) {
        if let Some(grunn) = trygt::les(rot, rot.join(aar.to_string()).join("regnskap.md")).ok().and_then(|md| veiviser_avvik(rot, aar, &md)) {
            return Err(tr!("Regnskapet stemmer ikke lenger med grunnlaget, så ingen filer er skrevet. {grunn}", grunn));
        }
    }
    if let Some(d) = trygt::les(rot, rot.join(aar.to_string()).join("protokoll.md")).ok().and_then(|p| crate::dokumenter::moetedato_i(&p)).and_then(|d| NaiveDate::parse_from_str(&d, "%Y-%m-%d").ok()) {
        let vist = d.format("%d.%m.%Y");
        if d.year() <= aar {
            return Err(tr!("{aar}/protokoll.md har møtedato {vist}, men generalforsamlingen som fastsetter årsregnskapet for {aar} holdes etter at året er slutt. Rett datoen i protokollen. Ingen filer er skrevet.", aar, vist));
        }
        if NaiveDate::parse_from_str(i_dag, "%Y-%m-%d").is_ok_and(|i| d > i) {
            return Err(tr!("{aar}/protokoll.md har møtedato {vist}, som er fram i tid. Årsregnskapet sendes inn etter at generalforsamlingen har fastsatt det. Rett datoen i protokollen. Ingen filer er skrevet.", aar, vist));
        }
    }
    let i_config = config::les_regnskapsaar(&yaml).map_err(|e| tr!("{aar}/config.yaml kan ikke leses: {e}. Lag den på nytt (ekorn config {aar}). Ingen filer er skrevet.", aar, e))?;
    if i_config != aar {
        return Err(tr!("{aar}/config.yaml gjelder {i_config}, ikke {aar}. Lag den på nytt (ekorn config {aar}). Ingen filer er skrevet.", aar, i_config));
    }
    if !laas::er_laast(rot, aar) {
        if let Some(grunn) = config_avvik(rot, aar).or_else(|| crate::regnskapsforer::sperre(rot, aar)) {
            return Err(tr!("{grunn}\nIngen filer er skrevet.", grunn));
        }
    }
    // Et svar om regnskapsføreren Ekorn ikke forstår, stopper før noe skrives.
    crate::regnskapsforer::bistand(rot)?;
    if til.is_none() && laas::er_laast(rot, aar) {
        return Err(tr!("{aar} er låst, så Ekorn skriver ingen nye filer i årsmappa. Skal du ha filene, oppgi en annen mappe med --til <mappe>.", aar));
    }
    let (mappe, vist) = match til {
        Some(m) => (trygt::oppgitt(m), m.display().to_string()),
        None => (rot.join(aar.to_string()).join("innsending"), format!("{aar}/innsending")),
    };
    trygt::lag_mappe(rot, &mappe).map_err(|e| format!("{vist}: {e}"))?;
    let (mut linjer, mut avvik, mut skrevet) = (Vec::new(), Vec::new(), Vec::new());

    let mut merknader = Vec::new();
    let uten_formuesverdi = formuesverdi_mangler(rot, aar);
    let skatt = if uten_formuesverdi { Ok(()) } else { skattemelding::bygg(&yaml, partsnummer.unwrap_or(0), None, false).map(|b| {
        let kr = |v: f64| crate::regnskap::kr((v.round_ties_even() as i64) * 100);
        // Endringen i utsatt skattefordel står i skattekostnaden uten å være en del av årets skatt.
        let (foert, utsatt) = config::les_aarsregnskap(&yaml).map(|r| (r.resultat.skattekostnad, r.resultat.endring_utsatt_skattefordel)).unwrap_or((0.0, 0.0));
        let beregnet = b.beregning.beregnet_skatt;
        // Fjorårets skatt under 100 kr som ikke kreves inn, er trukket fra skattekostnaden i
        // regnskapet, men er ikke en del av årets skatt (skattebetalingsforskriften § 10-4-1).
        // Kildeskatt trukket i utlandet på utbytte står også i skattekostnaden, og er heller
        // ikke en del av årets norske skatt (skatteloven § 16-20 første ledd).
        let regnskapet = trygt::les(rot, rot.join(aar.to_string()).join("regnskap.md")).ok().and_then(|md| spor::les_regnskap(&md).ok());
        let ikke_krevd = regnskapet.as_ref().and_then(spor::skatt_ikke_krevd).unwrap_or(0);
        // Fjorårets skatt fastsatt annerledes enn avsatt står også i skattekostnaden uten å
        // være en del av årets skatt.
        let fastsatt = regnskapet.as_ref().and_then(spor::skatt_fastsatt).unwrap_or(0);
        let kildeskatt = regnskapet.as_ref().and_then(spor::kildeskatt).unwrap_or(0);
        let foert_aarets = foert - utsatt + (ikke_krevd - kildeskatt - fastsatt) as f64 / 100.0;
        let (beregnet, foert, foert_aarets) = (kr(beregnet), kr(foert), kr(foert_aarets));
        if kildeskatt != 0 && ikke_krevd == 0 {
            merknader.push(tr!("Skattemelding: kontrollert. Beregnet skatt {beregnet}, ført skattekostnad {foert}: årets skatt og {kildeskatt} i kildeskatt trukket i utlandet.", beregnet, foert, kildeskatt = crate::regnskap::kr(kildeskatt)));
        } else if kildeskatt != 0 {
            merknader.push(tr!("Skattemelding: kontrollert. Beregnet skatt {beregnet}, ført skattekostnad {foert}: årets skatt og {kildeskatt} i kildeskatt trukket i utlandet, minus {ikke_krevd} i skatt for fjoråret som ikke kreves inn.", beregnet, foert, kildeskatt = crate::regnskap::kr(kildeskatt), ikke_krevd = crate::regnskap::kr(ikke_krevd)));
        } else if ikke_krevd != 0 {
            merknader.push(tr!("Skattemelding: kontrollert. Beregnet skatt {beregnet}, ført skattekostnad {foert}: årets skatt minus {ikke_krevd} i skatt for fjoråret som ikke kreves inn.", beregnet, foert, ikke_krevd = crate::regnskap::kr(ikke_krevd)));
        } else {
            merknader.push(tr!("Skattemelding: kontrollert. Beregnet skatt {beregnet}, ført skattekostnad {foert}.", beregnet, foert));
        }
        if fastsatt > 0 {
            merknader.push(tr!("Av skattekostnaden er {fastsatt} skatt for fjoråret utover det som var avsatt. Den er ikke en del av årets skatt.", fastsatt = crate::regnskap::kr(fastsatt)));
        } else if fastsatt < 0 {
            merknader.push(tr!("Skattekostnaden er trukket ned med {fastsatt}, fordi skatten for fjoråret ble mindre enn avsatt. Det er ikke en del av årets skatt.", fastsatt = crate::regnskap::kr(-fastsatt)));
        }
        if utsatt > 0.0 {
            merknader.push(tr!("Av skattekostnaden er {utsatt} nedgang i utsatt skattefordel, som ikke skal betales.", utsatt = kr(utsatt)));
        } else if utsatt < 0.0 {
            merknader.push(tr!("Skattekostnaden er trukket ned med {utsatt} i økt utsatt skattefordel, som ikke er penger tilbake.", utsatt = kr(-utsatt)));
        }
        if foert_aarets != beregnet {
            merknader.push(tr!("Merk: ført skattekostnad er {foert}, mens beregningen gir {beregnet}. Kontroller tallet med regnskapsfører. Beregningen dekker ikke utsatt skatt.", foert, beregnet));
        }
    }) };

    let mut dokument = |navn: &str, prefiks: &str, resultat: Result<Vec<(String, String)>, Vec<String>>| -> Result<(), String> {
        for fil in std::fs::read_dir(&mappe).map_err(|e| format!("{vist}: {e}"))?.flatten() {
            let n = fil.file_name().to_string_lossy().into_owned();
            if n.starts_with(prefiks) && n.ends_with(".xml") {
                std::fs::remove_file(fil.path()).map_err(|e| format!("{vist}/{n}: {e}"))?;
            }
        }
        match resultat {
            Ok(filer) if filer.is_empty() => {}
            Ok(filer) => {
                for (filnavn, innhold) in &filer {
                    // Aksjonærregisteroppgaven har fødselsnummer: filene er bare eierens.
                    trygt::skriv_privat(rot, mappe.join(filnavn), innhold.as_bytes()).map_err(|e| format!("{vist}/{filnavn}: {e}"))?;
                    skrevet.push(mappe.join(filnavn));
                }
                linjer.push(if filer.len() == 1 { tr!("{navn}: 1 fil skrevet til {vist}.", navn, vist) } else { tr!("{navn}: {n} filer skrevet til {vist}.", navn, n = filer.len(), vist) });
            }
            Err(feil) => {
                linjer.push(if feil.len() == 1 { tr!("{navn}: 1 feil, ingen filer skrevet:", navn) } else { tr!("{navn}: {n} feil, ingen filer skrevet:", navn, n = feil.len()) });
                linjer.extend(feil.iter().map(|f| format!("  - {f}")));
                avvik.extend(feil);
            }
        }
        Ok(())
    };

    // Årsregnskapet fastsettes av generalforsamlingen, så datoen er møtedatoen i protokollen.
    let fastsatt = trygt::les(rot, rot.join(aar.to_string()).join("protokoll.md")).ok().and_then(|p| crate::dokumenter::moetedato_i(&p));
    if fastsatt.is_none() {
        merknader.push(tr!("Merk: {aar}/protokoll.md finnes ikke eller mangler møtedato, så fastsettelsesdatoen i årsregnskapet er satt til i dag ({i_dag}). Lag protokollen først (ekorn protokoll {aar}), og lag filene på nytt, så datoen blir riktig.", aar, i_dag));
    }
    let fastsatt = fastsatt.unwrap_or_else(|| i_dag.to_string());
    let bygg = |hva: Sendes| bygg_dokument(rot, aar, hva, &yaml, &fastsatt, partsnummer.unwrap_or(0), &mut crate::innsending::aarsregnskap::ny_rad_id);
    dokument(&tr!("Årsregnskap"), "aarsregnskap_", bygg(Sendes::Aarsregnskap))?;
    dokument(&tr!("Aksjonærregisteroppgave"), "aksjonaerregister_", bygg(Sendes::Aksjonaerregister))?;
    dokument(&tr!("Skattemelding"), "skattemelding_", skatt.and_then(|()| if partsnummer.is_some() && !uten_formuesverdi { bygg(Sendes::Skattemelding) } else { Ok(Vec::new()) }))?;
    if til.is_none() && !skrevet.is_empty() {
        if let Some(g) = innsendingsgrunnlag(rot, aar) {
            trygt::skriv(rot, mappe.join(INNSENDINGSGRUNNLAG), g).map_err(|e| format!("{vist}/{INNSENDINGSGRUNNLAG}: {e}"))?;
        }
    }
    linjer.extend(merknader);
    if uten_formuesverdi {
        linjer.push(tr!("Skattemeldingen er ikke laget: formuesverdien av aksjene mangler. Oppgi den når du har den (ekorn config {aar}), og lag filene på nytt.", aar));
    } else if partsnummer.is_none() && avvik.is_empty() {
        linjer.push(tr!("Skattemeldingen er kontrollert, og du trenger ikke gjøre mer her. Når du sender den (ekorn send {aar} skattemelding), henter Ekorn partsnummeret, Skatteetatens nummer for selskapet, selv.", aar));
    }
    if !avvik.is_empty() {
        linjer.push(tr!("Er feilen i selskap.yaml eller regnskapet, rett den der. Lag så tallgrunnlaget på nytt (ekorn config {aar}) og filene igjen (ekorn innsending {aar}). config.yaml oppdateres ikke av seg selv.", aar));
    }
    linjer.extend(trygt::les(rot, "selskap.yaml").ok().and_then(|t| spor::Selskap::les(&t).ok()).and_then(|s| eksempeldata(&s)));
    linjer.push(tr!("Ingenting er sendt. Send inn fra Ekorn (ekorn send {aar} <dokument>, docs/maskinporten.md). Årsregnskapet kan også leveres i Altinn. Skattemeldingen og aksjonærregisteroppgaven kan bare sendes fra et regnskapsprogram, som Ekorn.", aar));
    Ok(Kontroll { linjer, avvik, filer: skrevet })
}

/// Fila med svarene i veiviseren.
pub const SVARFIL: &str = "svar.yaml";
/// Fila med bevegelsene på kontoen hos megleren, i årsmappa. Finnes bare når selskapet har en slik konto.
pub const MEGLERFIL: &str = "megler.csv";
pub const VEIVISERMERKE: &str = "Ført med Ekorns veiviser";

/// Leser det veiviseren trenger for året: `selskap.yaml`, `<år>/bankeksport.csv`,
/// fjorårets `regnskap.md` når det finnes, og svarene som er gitt så langt.
pub fn veiviser_grunnlag(rot: &Path, aar: i32) -> Result<crate::veiviser::Grunnlag, String> {
    if laas::er_laast(rot, aar) {
        return Err(tr!("{aar} er låst og kan ikke føres på nytt. Er noe feil: det som er levert, rettes hos dem som fikk det, og regnskapet i det åpne året. Ekorn kan ikke føre en slik rettelse ennå: spør en regnskapsfører.", aar));
    }
    veiviser_les(rot, aar)
}

/// Som [`veiviser_grunnlag`], men også for et låst år: bare lesing.
/// Feil i aksjonærlista som ellers først ville stoppet innsendingen. Fødselsnummeret selv
/// skrives aldri ut: meldingen navngir aksjonæren.
fn selskapsfeil(yaml: &str, aksjekapital: i64) -> Vec<String> {
    let Some(rot) = crate::yaml::last(yaml).ok().and_then(|d| d.into_iter().next()) else { return Vec::new() };
    let tekst = |y: &yaml_rust2::Yaml| match y {
        yaml_rust2::Yaml::String(s) | yaml_rust2::Yaml::Real(s) => s.trim().to_string(),
        yaml_rust2::Yaml::Integer(i) => i.to_string(),
        _ => String::new(),
    };
    let mut feil = Vec::new();
    let mut innbetalt: i128 = 0;
    let mut alle_har_tall = true;
    let mut sett: Vec<(String, String)> = Vec::new();
    for (n, a) in rot["aksjonaerer"].as_vec().map(Vec::as_slice).unwrap_or_default().iter().enumerate() {
        let navn = Some(tekst(&a["navn"])).filter(|t| !t.is_empty()).unwrap_or_else(|| tr!("aksjonær {nr}", nr = n + 1));
        let fnr = tekst(&a["fodselsnummer"]);
        if tekst(&a["org_nummer"]).is_empty() && !crate::innsending::aksjonaerregister::fnr_modulus11_ok(&fnr) {
            feil.push(tr!("{navn}: fødselsnummeret er ikke gyldig. Det har 11 siffer, og kontrollsifrene må stemme. Se etter en skrivefeil.", navn));
        } else if !fnr.is_empty() {
            let fnr: String = fnr.chars().filter(|c| !c.is_whitespace()).collect();
            match sett.iter().find(|(f, _)| *f == fnr) {
                Some((_, foerste)) => feil.push(tr!("{navn} har samme fødselsnummer som {foerste}. Hver aksjonær står én gang, med alle aksjene sine.", navn, foerste)),
                None => sett.push((fnr, navn.clone())),
            }
        }
        match (crate::regnskap::til_ore(&tekst(&a["antall_aksjer"])), crate::regnskap::til_ore(&tekst(&a["innbetalt_kapital_per_aksje"]))) {
            (Some(antall), Some(per)) => innbetalt += i128::from(antall / 100) * i128::from(per),
            _ => alle_har_tall = false,
        }
    }
    if alle_har_tall && innbetalt < i128::from(aksjekapital) {
        let (innbetalt, aksjekapital) = (crate::regnskap::kr(i64::try_from(innbetalt).unwrap_or(i64::MIN)), crate::regnskap::kr(aksjekapital));
        feil.push(tr!("Aksjene summerer ikke til aksjekapitalen: antall_aksjer × innbetalt_kapital_per_aksje gir {innbetalt} for alle aksjonærene, men aksjekapitalen er {aksjekapital}. Rett antall_aksjer eller innbetalt_kapital_per_aksje.", innbetalt, aksjekapital));
    }
    feil
}

/// Leser `selskap.yaml` og stopper på det som må fylles ut eller rettes før et år kan føres.
/// Oversikten bruker den samme kontrollen, så feilen vises før veiviseren startes.
pub fn selskap_klart(rot: &Path) -> Result<spor::Selskap, String> {
    let selskap = trygt::les(rot, "selskap.yaml").map_err(|e| {
        trygt::lesefeil(&e, || {
            if rot.join("selskap.example.yaml").exists() {
                tr!("Fant ikke selskap.yaml. Kopier selskap.example.yaml til selskap.yaml og fyll inn selskapets opplysninger først.")
            } else {
                tr!("Fant ikke selskap.yaml i denne mappa. Lag den med ekorn start.")
            }
        })
    })?;
    let raa = selskap;
    let selskap = spor::Selskap::les(&raa)?;
    // En tom eller halvferdig selskap.yaml stoppes her, ikke etter at året er ført.
    let mut mangler = Vec::new();
    if selskap.navn.trim().is_empty() {
        mangler.push("selskap.navn".to_string());
    }
    let mut feil = Vec::new();
    if selskap.org_nummer.len() != 9 || !selskap.org_nummer.bytes().all(|b| b.is_ascii_digit()) {
        mangler.push(tr!("selskap.org_nummer (9 siffer)"));
    } else if selskap.org_nummer != EKSEMPEL_ORGNR && !orgnr_ok(&selskap.org_nummer) {
        feil.push(tr!("selskap.org_nummer {orgnr} er ikke et gyldig organisasjonsnummer: kontrollsifferet stemmer ikke. Se etter en skrivefeil, eller slå opp selskapet på brreg.no.", orgnr = selskap.org_nummer));
    }
    if selskap.eiere.is_empty() {
        mangler.push(tr!("aksjonaerer (minst én)"));
    }
    feil.extend(selskapsfeil(&raa, selskap.aksjekapital));
    if mangler.is_empty() && !feil.is_empty() {
        return Err(tr!("selskap.yaml må rettes før året føres:\n  - {feil}", feil = feil.join("\n  - ")));
    }
    if !mangler.is_empty() {
        return Err(tr!("selskap.yaml er ikke fylt ut. Dette mangler: {mangler}. Malen fra ekorn start forklarer hvert felt.", mangler = mangler.join(", ")));
    }
    Ok(selskap)
}

/// Alt veiviseren bygger på for året: selskapet, bankeksporten, fila fra megleren når den
/// finnes, svarene og fjoråret.
pub fn veiviser_les(rot: &Path, aar: i32) -> Result<crate::veiviser::Grunnlag, String> {
    use crate::veiviser::{les_bankeksport, Grunnlag, Svarliste};
    let selskap = selskap_klart(rot)?;
    if let Some(stiftet) = selskap.stiftelsesaar.filter(|s| aar < *s) {
        return Err(stiftet_senere(stiftet, aar));
    }
    let mappe = rot.join(aar.to_string());
    let bank = trygt::les(rot, mappe.join("bankeksport.csv")).map_err(|e| trygt::lesefeil(&e, || {
        // Ligger det en CSV-fil i mappa, er det trolig den brukeren har lastet ned.
        let mut funnet: Vec<String> = [rot.to_path_buf(), mappe.clone()]
            .iter()
            .filter_map(|m| std::fs::read_dir(m).ok())
            .flatten()
            .flatten()
            .filter_map(|f| f.file_name().into_string().ok())
            .filter(|n| n.to_lowercase().ends_with(".csv") && n != "bankeksport.csv" && n != "bankeksport.example.csv")
            .collect();
        funnet.sort();
        let hint = match funnet.first() {
            Some(n) => format!(" {}", tr!("Her ligger fila «{n}». Er det årets transaksjoner fra banken, legger denne kommandoen den på plass:\n  ekorn foer {aar} --bank \"{n}\"", n, aar)),
            None => String::new(),
        };
        tr!("Fant ikke {aar}/bankeksport.csv. Last ned årets transaksjoner fra nettbanken, som CSV med kolonnene dato, beskrivelse og belop eller i bankens eget oppsett, og legg dem inn med ekorn foer {aar} --bank <fil>.{hint}", aar, hint)
    }))?;
    let bank = les_bankeksport(&bank, aar)?;
    let fjor_md = trygt::les_om_finnes(rot, format!("{}/regnskap.md", aar - 1))?;
    let svar = match trygt::les_om_finnes(rot, format!("{aar}/{SVARFIL}"))? {
        Some(t) => Svarliste::fra_yaml(&t).map_err(|e| tr!("{aar}/{fil} kan ikke leses: {e}", aar, fil = SVARFIL, e))?,
        None => Svarliste::default(),
    };
    let megler = trygt::les_om_finnes(rot, format!("{aar}/{MEGLERFIL}"))?.map(|t| crate::megler::les_megler(&t, aar)).transpose()?;
    Ok(Grunnlag { aar, selskap, bank, fjor_md, svar, megler })
}

/// Lagrer svarene i `<år>/svar.yaml`.
pub fn veiviser_lagre(rot: &Path, aar: i32, svar: &crate::veiviser::Svarliste) -> Result<(), String> {
    if laas::er_laast(rot, aar) {
        return Err(tr!("{aar} er låst, og svarene endres ikke.", aar));
    }
    trygt::skriv(rot, rot.join(aar.to_string()).join(SVARFIL), svar.til_yaml(aar)).map_err(|e| tr!("Kunne ikke skrive {fil}: {e}", fil = format!("{aar}/{SVARFIL}"), e))
}

/// Har eieren svart på noe i veiviseren for året? En svarfil som ikke kan leses, teller som svar.
fn har_svar(rot: &Path, aar: i32) -> bool {
    match trygt::les_om_finnes(rot, format!("{aar}/{SVARFIL}")) {
        Ok(Some(t)) => crate::veiviser::Svarliste::fra_yaml(&t).map_or(true, |s| !s.0.is_empty()),
        Ok(None) => false,
        Err(_) => true,
    }
}

/// Det eieren skal vite før et år som er ført for hånd låses eller sendes: ingen svar er
/// sammenlignet med regnskapet.
fn foert_for_haand(rot: &Path, aar: i32) -> Option<String> {
    let md = trygt::les(rot, rot.join(aar.to_string()).join("regnskap.md")).ok()?;
    (!md.contains(VEIVISERMERKE)).then(|| tr!("Merk: regnskapet for {aar} er ført for hånd, så det er ikke sammenlignet med svar fra deg. Har du ført året med veiviseren, er fila byttet ut: avbryt, og før året på nytt (ekorn foer {aar}).", aar))
}

/// For et regnskap ført med veiviseren: hvorfor `regnskap.md` ikke lenger er det
/// bankeksporten, svarene og fjorårets regnskap gir. `None` når det stemmer, eller når
/// regnskapet er ført for hånd: uten merket fra veiviseren, og uten svar i `svar.yaml`.
/// Finnes svarene, men ikke merket, er fila byttet ut eller endret, og det sies.
pub fn veiviser_avvik(rot: &Path, aar: i32, md: &str) -> Option<String> {
    if !md.contains(VEIVISERMERKE) {
        return har_svar(rot, aar).then(|| tr!("{aar} har svar fra veiviseren ({aar}/svar.yaml), men {aar}/regnskap.md er ikke skrevet av den. Fila er endret eller byttet ut, så Ekorn kan ikke si at regnskapet følger av svarene dine. Skriv regnskapet på nytt fra svarene (ekorn foer {aar} --skriv --overskriv). Fører du året for hånd, flytt {aar}/svar.yaml ut av mappa.", aar));
    }
    let filer = if rot.join(aar.to_string()).join(MEGLERFIL).exists() { tr!("bankfila, fila fra megleren, svarene") } else { tr!("bankfila, svarene") };
    let hva = tr!("Regnskapet for {aar} er ikke lenger det veiviseren gir: {filer} eller regnskapet for {fjor} er endret etter at regnskapet ble skrevet, regnskapet er rettet for hånd, eller Ekorn er oppdatert og fører noe annerledes nå.", aar, filer, fjor = aar - 1);
    let gjoer = tr!("Åpne veiviseren (ekorn foer {aar}) for å se hva som er endret, og skriv regnskapet på nytt.", aar);
    // Er bare svarene endret etter at regnskapet ble skrevet (typisk et svar som er angret),
    // sies det rett ut, uten de andre mulige grunnene.
    let endret = |sti: std::path::PathBuf| std::fs::metadata(sti).and_then(|m| m.modified()).ok();
    let mappe = rot.join(aar.to_string());
    let skrevet = endret(mappe.join("regnskap.md"));
    let etter = |sti: std::path::PathBuf| endret(sti).zip(skrevet).is_some_and(|(e, s)| e > s);
    let bare_svarene = etter(mappe.join(SVARFIL)) && !etter(mappe.join("bankeksport.csv")) && !etter(mappe.join(MEGLERFIL)) && !etter(rot.join((aar - 1).to_string()).join("regnskap.md")) && !etter(rot.join("selskap.yaml"));
    let grunnlag = veiviser_les(rot, aar);
    // Svaret som stopper året, med tittelen: fra veiviseren, eller banklinja i svar.yaml.
    let stopper = |vv: &crate::veiviser::Veiviser| {
        let id = vv.utenfor_svar.as_deref()?;
        let tittel = vv.ferdige.iter().find(|f| f.id == id).map(|f| f.tittel.clone()).or_else(|| grunnlag.as_ref().ok()?.svar.0.iter().find(|s| s.id == id).and_then(|s| crate::regnskapsforer::linje_fra_gjelder(&s.gjelder)))?;
        Some((id.to_string(), tittel))
    };
    match grunnlag.as_ref().map_err(Clone::clone).and_then(crate::veiviser::kjor) {
        Ok(vv) if vv.regnskap_md.as_deref() == Some(md) => None,
        // Et svar stopper året: da kan ikke veiviseren fortsette, og det må sies.
        Ok(vv) if vv.neste.is_none() && vv.utenfor.is_some() => Some(match stopper(&vv) {
            Some((id, tittel)) => tr!("Veiviseren stopper ved svaret på «{tittel}»: med det svaret er året utenfor det Ekorn fører, så regnskapet skrives ikke på nytt. Ta tilbake svaret og svar på nytt (ekorn foer {aar} --angre {id}), eller la en regnskapsfører føre året.", tittel, aar, id),
            None => tr!("Veiviseren stopper: året er utenfor det Ekorn fører, så regnskapet skrives ikke på nytt. Ta tilbake svaret som stopper det (ekorn foer {aar}), eller la en regnskapsfører føre året.", aar),
        }),
        Ok(_) if bare_svarene => Some(tr!("Svarene i veiviseren er endret etter at regnskapet ble skrevet. Fortsett veiviseren for å skrive regnskapet på nytt (ekorn foer {aar}).", aar)),
        Ok(vv) => Some(match (&vv.neste, &vv.utenfor) {
            (Some(s), _) => tr!("{hva} Veiviseren venter nå på svar på «{tittel}». {gjoer}", hva, tittel = s.tittel, gjoer),
            (None, Some(_)) => tr!("{hva} Veiviseren stopper nå fordi året er utenfor det Ekorn fører. {gjoer}", hva, gjoer),
            _ => format!("{hva} {gjoer}"),
        }),
        Err(e) => Some(tr!("{aar}/regnskap.md kan ikke kontrolleres mot grunnlaget: {e}", aar, e)),
    }
}

/// Org.nr. i malen fra `ekorn start`. Det er ikke et gyldig nummer, men godtas så
/// eksempelet kan prøves: det gir en advarsel om eksempeldata.
pub const EKSEMPEL_ORGNR: &str = "123456789";

/// Kontrollsifferet i et organisasjonsnummer (modulus 11, vektene 3 2 7 6 5 4 3 2).
pub fn orgnr_ok(orgnr: &str) -> bool {
    let s: Vec<u32> = orgnr.chars().filter_map(|c| c.to_digit(10)).collect();
    if s.len() != 9 || orgnr.chars().count() != 9 {
        return false;
    }
    let rest = s.iter().zip([3, 2, 7, 6, 5, 4, 3, 2]).map(|(a, v)| a * v).sum::<u32>() % 11;
    let kontroll = if rest == 0 { 0 } else { 11 - rest };
    kontroll != 10 && kontroll == s[8]
}

fn stiftet_senere(stiftet: i32, aar: i32) -> String {
    tr!("Selskapet ble stiftet i {stiftet} (stiftelsesaar i selskap.yaml), så det finnes ikke noe regnskapsår {aar}. Ingenting er endret.", stiftet, aar)
}

/// Året åpningsbalansen i `selskap.yaml` gjelder for: det første året i mappa, ellers det
/// første året som skal føres.
pub fn aapningsaar(rot: &Path) -> i32 {
    laas::aarsmapper(rot).first().copied().unwrap_or_else(|| forste_aar_aa_foere(rot, crate::i_dag()))
}

/// Eiendeler og egenkapital og gjeld (i øre) når åpningsbalansen i `selskap.yaml` skal brukes
/// for `aar` og ikke går opp. `None` når den går opp, når fjorårets regnskap gir den, når året
/// er låst, eller når selskap.yaml ikke kan leses.
pub fn aapning_ulik(rot: &Path, aar: i32) -> Option<(i64, i64)> {
    aapning_med_selskap(rot, aar).map(|(sider, _)| sider)
}

fn aapning_med_selskap(rot: &Path, aar: i32) -> Option<((i64, i64), spor::Selskap)> {
    if laas::er_laast(rot, aar) || rot.join((aar - 1).to_string()).join("regnskap.md").exists() {
        return None;
    }
    let s = spor::Selskap::les(&trygt::les(rot, "selskap.yaml").ok()?).ok()?;
    if s.stiftelsesaar.is_some_and(|st| aar < st) {
        return None;
    }
    let a = s.aapning_for(aar);
    let (eiendeler, ek_gjeld) = (a.eiendeler(), a.egenkapital_og_gjeld());
    (eiendeler != ek_gjeld).then_some(((eiendeler, ek_gjeld), s))
}

/// Når åpningsbalansen i `selskap.yaml` ikke er ferdig for `aar`: hva som står, og hva som må
/// til. Oversikten, `ekorn` og veiviseren sier det samme, og året føres ikke før den går opp.
pub fn aapning_uferdig(rot: &Path, aar: i32) -> Option<String> {
    let ((eiendeler, ek_gjeld), selskap) = aapning_med_selskap(rot, aar)?;
    let hva = tr!("Åpningsbalansen er ikke ferdig: eiendeler {e}, egenkapital og gjeld {g}. {aar} føres ikke før den går opp. Fyll den inn med «Fyll inn åpningsbalansen» på oversikten, eller i aapningsbalanse i selskap.yaml.", e = crate::regnskap::kr(eiendeler), g = crate::regnskap::kr(ek_gjeld), aar);
    let hint = crate::veiviser::aapning_hint(&selskap, &selskap.aapning_for(aar), ek_gjeld - eiendeler, aar - 1);
    Some([Some(hva), Some(selskap.ukjente_felt().unwrap_or(hint))].into_iter().flatten().collect::<Vec<_>>().join(" "))
}

/// Sier fra når året er før selskapet ble stiftet.
pub fn foer_stiftelse(rot: &Path, aar: i32) -> Option<String> {
    let tekst = trygt::les(rot, "selskap.yaml").ok()?;
    let stiftet = spor::Selskap::les(&tekst).ok()?.stiftelsesaar?;
    (aar < stiftet).then(|| stiftet_senere(stiftet, aar))
}

/// Om `selskap.yaml` fortsatt er eksempelet som følger med, og ikke eierens eget selskap.
pub fn er_eksempelet(selskap: &spor::Selskap) -> bool {
    selskap.navn == "Eksempel Holding AS" || selskap.org_nummer == EKSEMPEL_ORGNR
}

/// Advarsel når `selskap.yaml` har eksempeldata fra malen.
pub fn eksempeldata(selskap: &spor::Selskap) -> Option<String> {
    // Bare det som faktisk står igjen fra malen nevnes: er navnet byttet, nevnes det ikke.
    let mut eksempel = Vec::new();
    if selskap.navn == "Eksempel Holding AS" {
        eksempel.push(tr!("navnet (Eksempel Holding AS)"));
    }
    if selskap.org_nummer == EKSEMPEL_ORGNR {
        eksempel.push(tr!("org.nr. ({orgnr})", orgnr = EKSEMPEL_ORGNR));
    }
    if !eksempel.is_empty() {
        return Some(tr!("Merk: selskap.yaml har fortsatt eksempeldataene i {felt}. Fyll inn ditt eget selskap og åpningsbalansen før du fører året på ordentlig.", felt = eksempel.join(&format!(" {} ", tr!("og")))));
    }
    // Navn og org.nr. er byttet, men resten kan stå igjen fra malen.
    let mut rester = Vec::new();
    if selskap.kontaktperson == "Kari Nordmann" {
        rester.push(tr!("daglig_leder og styreleder (Kari Nordmann)"));
    }
    if selskap.forretningsadresse.contains("Eksempelgata") {
        rester.push("forretningsadresse (Eksempelgata 1)".to_string());
    }
    if selskap.eiere.iter().any(|(navn, _)| navn == "Kari Nordmann") {
        rester.push("aksjonaerer (Kari Nordmann)".to_string());
    }
    if selskap.kontakt_epost == "kari@example.no" {
        rester.push("kontakt_epost (kari@example.no)".to_string());
    }
    if !selskap.eiere_med_testnummer.is_empty() {
        rester.push(tr!("fodselsnummer (et testnummer, for {navn})", navn = selskap.eiere_med_testnummer.join(", ")));
    }
    if selskap.eierposter.iter().any(|p| p.selskap == "Fjordheim Teknologi AS" && p.org_nummer == "987654321") {
        rester.push("eierposter (Fjordheim Teknologi AS)".to_string());
    }
    (!rester.is_empty()).then(|| tr!("Merk: selskap.yaml har fortsatt eksempeldata i {felt}. De kommer med i protokollen og i filene til myndighetene. Bytt dem ut med selskapets egne hvis de ikke stemmer.", felt = rester.join(", ")))
}

/// Det som ble hentet inn fra banken.
#[derive(Debug)]
pub struct Hentet {
    pub antall: usize,
    /// Det som ble utelatt eller kontrollert underveis.
    pub merknader: Vec<String>,
}

/// Teksten i en fil eieren har lastet ned, og stien slik den vises. UTF-16 og Windows-1252 leses også.
fn les_nedlastet(rot: &Path, fil: &Path) -> Result<(String, String), String> {
    // En sti som finnes der kommandoen kjøres brukes som den er. Ellers leses den fra regnskapsmappa.
    let fil = if fil.is_absolute() || fil.exists() { fil.to_path_buf() } else { rot.join(fil) };
    let vist = fil.display().to_string();
    let raa = trygt::les_byte(rot, trygt::oppgitt(&fil)).map_err(|e| trygt::lesefeil(&e, || if e.kind() == std::io::ErrorKind::NotFound { tr!("Fant ikke fila {fil}. Ingenting er lagt inn.", fil = vist) } else { tr!("Kunne ikke lese {fil}. Ingenting er lagt inn.", fil = vist) }))?;
    // UTF-16 med merke først, så UTF-8. Norske banker eksporterer ofte i Windows-1252: det
    // leses som Latin-1 når det ikke er UTF-8.
    let utf16 = |stor: bool| String::from_utf16_lossy(&raa[2..].as_chunks::<2>().0.iter().map(|b| if stor { u16::from_be_bytes([b[0], b[1]]) } else { u16::from_le_bytes([b[0], b[1]]) }).collect::<Vec<u16>>());
    let tekst = if raa.starts_with(&[0xff, 0xfe]) {
        utf16(false)
    } else if raa.starts_with(&[0xfe, 0xff]) {
        utf16(true)
    } else {
        String::from_utf8(raa.clone()).unwrap_or_else(|_| raa.iter().map(|b| *b as char).collect())
    };
    Ok((tekst, vist))
}

/// Neste steg når året står til fila fra megleren er lagt inn.
fn venter_paa_megler(aar: i32) -> String {
    tr!("Veiviseren venter på fila med bevegelsene hos megleren i {aar} (ekorn foer {aar} --megler <fil>).", aar)
}

/// Det selskapet hadde hos megler ved inngangen til året, når fila fra megleren mangler og
/// året derfor ikke kan føres ennå. `None` ellers, og når grunnlaget ikke kan leses.
pub fn hos_megler_uten_fil(rot: &Path, aar: i32) -> Option<i64> {
    veiviser_les(rot, aar).ok().and_then(|g| crate::veiviser::hos_megler_uten_fil(&g))
}

/// Legger fila med bevegelsene hos megleren på plass som `<år>/megler.csv`. Gir antall linjer.
/// Fila leses først: kan den ikke leses som årets fil fra megleren, legges ingenting inn. En
/// fil som finnes fra før overskrives aldri.
pub fn veiviser_hent_megler(rot: &Path, aar: i32, fil: &Path) -> Result<usize, String> {
    if laas::er_laast(rot, aar) {
        return Err(tr!("{aar} er låst, og får ingen ny fil fra megleren.", aar));
    }
    if let Some(grunn) = foer_stiftelse(rot, aar) {
        return Err(grunn);
    }
    let maal = rot.join(aar.to_string()).join(MEGLERFIL);
    if maal.exists() {
        return Err(tr!("{aar}/megler.csv finnes fra før, og Ekorn skriver ikke over den. Skal den byttes, slett eller flytt den først.", aar));
    }
    let (tekst, vist) = les_nedlastet(rot, fil)?;
    let linjer = crate::megler::les_megler(&tekst, aar).map_err(|e| tr!("{fil} kan ikke brukes som fila fra megleren for {aar}. {e} Oppsettet står i docs/megler.md. Fila fra megleren er ikke lagt inn.", fil = vist, aar, e))?;
    trygt::lag_mappe(rot, aar.to_string()).map_err(|e| tr!("Kunne ikke lage mappa {fil}: {e}", fil = aar, e))?;
    trygt::skriv(rot, &maal, tekst).map_err(|e| tr!("Kunne ikke skrive {fil}: {e}", fil = format!("{aar}/megler.csv"), e))?;
    Ok(linjer.len())
}

/// Legger en fil fra banken på plass som `<år>/bankeksport.csv`. Gir antall linjer.
pub fn veiviser_hent_bank(rot: &Path, aar: i32, fil: &Path) -> Result<usize, String> {
    veiviser_hent_bankfil(rot, aar, fil).map(|h| h.antall)
}

/// Legger en fil fra banken på plass som `<år>/bankeksport.csv`: en CSV-fil, eller en
/// kontoutskrift i camt.053. Fila leses først: kan den ikke leses som årets bankeksport,
/// legges ingenting inn. En bankeksport som finnes fra før overskrives aldri.
pub fn veiviser_hent_bankfil(rot: &Path, aar: i32, fil: &Path) -> Result<Hentet, String> {
    if laas::er_laast(rot, aar) {
        return Err(tr!("{aar} er låst, og får ingen ny bankeksport.", aar));
    }
    if let Some(grunn) = foer_stiftelse(rot, aar) {
        return Err(grunn);
    }
    let maal = rot.join(aar.to_string()).join("bankeksport.csv");
    if maal.exists() {
        return Err(tr!("{aar}/bankeksport.csv finnes fra før, og Ekorn skriver ikke over den. Skal den byttes, slett eller flytt den først.", aar));
    }
    let (tekst, vist) = les_nedlastet(rot, fil)?;
    // En kontoutskrift i camt.053 gjøres om til Ekorns egen bankeksport. Fila fra banken står urørt.
    // Det samme gjelder SAF-T fra et regnskapssystem, og bankenes egne CSV-oppsett.
    let (tekst, merknader) = if crate::veiviser::er_xml(&tekst) {
        if crate::bankformater::er_saft(&tekst) { crate::bankformater::saft_til_csv(&tekst, aar) } else { crate::veiviser::camt053_til_csv(&tekst, aar) }.map_err(|e| tr!("{fil} kan ikke brukes som bankeksport for {aar}. {e}", fil = vist, aar, e))?
    } else if crate::veiviser::les_bankeksport(&tekst, aar).is_ok_and(|l| l.windows(2).all(|p| p[0].dato <= p[1].dato)) {
        // Ekorns eget oppsett, eldste først: fila legges inn som den er.
        (tekst, Vec::new())
    } else {
        match crate::bankformater::csv_fra_bank(&tekst, aar).map_err(|e| tr!("{fil} kan ikke brukes som bankeksport for {aar}. {e}", fil = vist, aar, e))? {
            Some(lest) => lest,
            None => (tekst, Vec::new()),
        }
    };
    let linjer = crate::veiviser::les_bankeksport(&tekst, aar).map_err(|e| tr!("{fil} kan ikke brukes som bankeksport for {aar}. {e}", fil = vist, aar, e))?;
    if linjer.is_empty() {
        return Err(tr!("{fil} har ingen transaksjoner for {aar}. Ingenting er lagt inn.", fil = vist, aar));
    }
    trygt::lag_mappe(rot, aar.to_string()).map_err(|e| tr!("Kunne ikke lage mappa {fil}: {e}", fil = aar, e))?;
    trygt::skriv(rot, &maal, tekst).map_err(|e| tr!("Kunne ikke skrive {fil}: {e}", fil = format!("{aar}/bankeksport.csv"), e))?;
    Ok(Hentet { antall: linjer.len(), merknader })
}

/// Fristene for regnskapsåret `aar`: (dato, hva). Navnet er bokmål, slik det står i
/// tabellen (det brukes også til å finne en frist): vis det med `sprak::tr`.
pub fn frister_for(aar: i32) -> Vec<(NaiveDate, &'static str)> {
    AARSHJUL.iter().skip(1).map(|(mnd, dag, navn)| (fristdato(aar + 1, *mnd, *dag), *navn)).collect()
}

/// Sier fra når alle fristene for et år som ikke er låst har gått ut.
pub fn forfalt(rot: &Path, aar: i32, i_dag: NaiveDate) -> Option<String> {
    let frister = frister_for(aar);
    let siste = frister.last()?;
    (!laas::er_laast(rot, aar) && siste.0 < i_dag).then(|| {
        let frister = frister.iter().map(|(d, n)| format!("{} {}", d.format("%d.%m.%Y"), crate::sprak::tr(n))).collect::<Vec<_>>().join(", ");
        tr!("Fristene for {aar} har gått ut ({frister}). Er alt sendt inn, lås året (ekorn laas {aar}). Er det ikke sendt inn, gjør det så snart som mulig: for sent levert årsregnskap gir forsinkelsesgebyr.", aar, frister)
    })
}

/// Om aksjonærregisteroppgaven skal sendes før protokollen lages: den har frist 31. januar, og
/// generalforsamlingen holdes gjerne først på våren.
pub fn registeroppgave_foer_protokoll(rot: &Path, aar: i32, i_dag: NaiveDate) -> bool {
    let bare_sammenlignes = trygt::les(rot, "selskap.yaml").ok().and_then(|t| spor::Selskap::les(&t).ok()).is_some_and(|s| s.bare_sammenligning.contains(&aar));
    !bare_sammenlignes && i_dag.year() == aar + 1 && i_dag <= generalforsamlingsfrist(aar) && !rot.join(aar.to_string()).join("protokoll.md").exists() && sendt_status(rot, aar, Sendes::Aksjonaerregister) == Sendestatus::IkkeSendt
}

/// Neste steg når alle filene er laget: det første dokumentet som ikke er sendt, i
/// rekkefølgen fristene kommer.
fn neste_innsending(rot: &Path, aar: i32) -> String {
    use crate::sending::tilstand::Sendestatus;
    if trygt::les(rot, "selskap.yaml").ok().and_then(|t| spor::Selskap::les(&t).ok()).is_some_and(|s| s.bare_sammenligning.contains(&aar)) {
        return tr!("Sammenlign tallene i {aar}/innsending/ med det regnskapsføreren sender inn. Året er merket som et du bare sammenligner, så Ekorn sender ingenting. Lås det (ekorn laas {aar}) når tallene er like og regnskapsføreren har fått kvitteringene.", aar);
    }
    for hva in [Sendes::Aksjonaerregister, Sendes::Skattemelding, Sendes::Aarsregnskap] {
        let (dokument, navn) = (hva.vist(), hva.navn());
        match sendt_status(rot, aar, hva) {
            Sendestatus::Sendt => continue,
            Sendestatus::Sender => return tr!("{dokument} sendes nå. Vent til Ekorn sier hvordan det gikk.", dokument),
            Sendestatus::Usikker => return tr!("Ekorn vet ikke om {dokument} kom fram: svaret på siste steg ble borte. Se i Altinn-innboksen, og si fra hva du fant (ekorn send {aar} {navn} --funnet eller --ikke-funnet).", dokument, aar, navn),
            Sendestatus::SendtMenEndret => return tr!("{dokument} er sendt, men filene er endret etter at det ble sendt. Se hva som er endret før du gjør noe mer (ekorn kontroller).", dokument),
            Sendestatus::IkkeSendt if hva == Sendes::Aksjonaerregister => return tr!("Send {dokument} (ekorn send {aar} {navn}). Ekorn viser hva som sendes, og spør før noe går. Den kan ikke leveres i Altinn: siden juni 2026 sendes den bare fra et regnskapsprogram, som Ekorn.", dokument, aar, navn),
            Sendestatus::IkkeSendt if hva == Sendes::Skattemelding && formuesverdi_mangler(rot, aar) => return tr!("Oppgi formuesverdien av aksjene (ekorn config {aar}). Den mangler i tallgrunnlaget, og skattemeldingen kan ikke lages uten.", aar),
            Sendestatus::IkkeSendt if hva == Sendes::Skattemelding => return tr!("Send {dokument} (ekorn send {aar} {navn}). Ekorn viser hva som sendes, og spør før noe går. Et aksjeselskap kan bare levere skattemeldingen fra et regnskaps- eller årsoppgjørsprogram. Er den levert av andre, for eksempel regnskapsføreren, lås året når alt er bekreftet (ekorn laas {aar}).", dokument, aar, navn),
            Sendestatus::IkkeSendt => return tr!("Send {dokument} (ekorn send {aar} {navn}). Ekorn viser hva som sendes, og spør før noe går. Leverer du selv i Altinn, lås året når alt er bekreftet (ekorn laas {aar}).", dokument, aar, navn),
        }
    }
    tr!("Alt er sendt fra Ekorn, men to ting blir ikke levert før du har vært i Altinn med BankID: trykk «Send inn» på skattemeldingen, og signer årsregnskapet. Lås året når du har kvittering på begge (ekorn laas {aar}).", aar)
}

/// Et regnskapsår med frister som har gått ut.
pub struct Forfalt {
    pub aar: i32,
    /// Fristene som har gått ut: dato, navn (bokmål, vis med `sprak::tr`) og dager siden.
    pub frister: Vec<(NaiveDate, &'static str, i64)>,
    /// Om året er påbegynt i Ekorn (har en mappe).
    pub paabegynt: bool,
}

/// Årene som ikke er låst og har frister som har gått ut, eldste først. Med årsmapper:
/// fra det første påbegynte året til siste avsluttede. Uten: bare siste avsluttede år.
/// Aldri år før selskapet ble stiftet, og ingenting uten `selskap.yaml`.
/// Året som føres først når mappa ikke har noen år ennå: fjoråret, eller stiftelsesåret
/// hvis selskapet er stiftet i år.
pub fn forste_aar_aa_foere(rot: &Path, i_dag: NaiveDate) -> i32 {
    let stiftet = trygt::les(rot, "selskap.yaml").ok().and_then(|t| spor::Selskap::les(&t).ok()).and_then(|s| s.stiftelsesaar);
    (i_dag.year() - 1).max(stiftet.unwrap_or(i32::MIN))
}

pub fn forfalte(rot: &Path, i_dag: NaiveDate) -> Vec<Forfalt> {
    // Uten selskap.yaml er dette ikke en regnskapsmappe ennå.
    let Ok(tekst) = trygt::les(rot, "selskap.yaml") else { return Vec::new() };
    let stiftet = spor::Selskap::les(&tekst).ok().and_then(|s| s.stiftelsesaar);
    let mapper = laas::aarsmapper(rot);
    let siste_avsluttet = i_dag.year() - 1;
    let fra = mapper.first().copied().unwrap_or(siste_avsluttet).max(stiftet.unwrap_or(i32::MIN));
    (fra..=siste_avsluttet.max(mapper.last().copied().unwrap_or(i32::MIN)))
        .filter(|a| !laas::er_laast(rot, *a))
        .filter_map(|aar| {
            let frister: Vec<_> = frister_for(aar).into_iter().filter(|(d, _)| *d < i_dag).map(|(d, n)| (d, n, (i_dag - d).num_days())).collect();
            (!frister.is_empty()).then(|| Forfalt { aar, frister, paabegynt: mapper.contains(&aar) })
        })
        .collect()
}

/// Det eieren ser om et år med frister som har gått ut: én linje per frist, og hva som
/// gjøres først. Ingen lås foreslås: den er for et år som er sendt inn.
pub fn forfalt_linjer(f: &Forfalt) -> Vec<String> {
    let (aar, n) = (f.aar, f.frister.len());
    let mut ut = vec![if n == frister_for(aar).len() { tr!("Fristene for {aar} har gått ut:", aar) } else if n == 1 { tr!("1 frist for {aar} har gått ut:", aar) } else { tr!("{n} frister for {aar} har gått ut:", n, aar) }];
    for (dato, navn, dager) in &f.frister {
        let dato = dato.format("%d.%m.%Y");
        let navn = crate::sprak::tr(navn);
        ut.push(if *dager == 1 { tr!("  {dato}  for 1 dag siden  {navn}", dato, navn) } else { tr!("  {dato}  for {dager} dager siden  {navn}", dato, dager, navn) });
    }
    ut.push(if f.paabegynt {
        tr!("Er det sendt inn et annet sted, er alt i orden. Hvis ikke: lever så snart du kan. Gebyret for et årsregnskap som kommer for sent løper til det er levert. Neste steg for {aar} står under.", aar)
    } else {
        tr!("Er {aar} sendt inn et annet sted, er alt i orden. Hvis ikke: lever så snart du kan, og begynn med å føre året (ekorn foer {aar} --bank <fila fra banken>). Gebyret for et årsregnskap som kommer for sent løper til det er levert.", aar)
    });
    ut.push(tr!("Har du fått et brev om gebyr eller tvangsmulkt: lever først, og søk om å slippe etterpå. Hva brevet betyr og hva du gjør i dag: ekorn brev"));
    ut
}

/// Svaret på «jeg har fått et brev om gebyr eller tvangsmulkt»: hva det er, hva som gjøres
/// i dag for årene i mappa som ikke er levert, og hva som kommer etterpå. Uten `hva`:
/// brevene Ekorn kjenner. Bygger på regnskapsloven § 8-3 og skatteforvaltningsloven § 14-1.
pub fn brev(rot: &Path, hva: Option<&str>, i_dag: NaiveDate) -> Result<Vec<String>, String> {
    let valg = || {
        vec![
            tr!("To slags brev kommer når noe ikke er levert i tide:"),
            tr!("  ekorn brev gebyr        forsinkelsesgebyr fra Regnskapsregisteret (årsregnskapet)"),
            tr!("  ekorn brev tvangsmulkt  tvangsmulkt fra Skatteetaten (skattemeldingen, aksjonærregisteroppgaven)"),
            tr!("Står det «forsinkelsesgebyr» i brevet, er det det første. Står det «tvangsmulkt», det andre."),
        ]
    };
    let Some(hva) = hva else { return Ok(valg()) };
    let gebyr = match hva.to_lowercase().as_str() {
        "gebyr" | "forsinkelsesgebyr" | "brreg" | "regnskapsregisteret" | "fee" | "late-fee" => true,
        "tvangsmulkt" | "mulkt" | "skatteetaten" | "fine" => false,
        annet => {
            let naermest = ["gebyr", "tvangsmulkt"].into_iter().find(|k| annet.len() > 2 && (k.starts_with(&annet[..3]) || annet.starts_with(&k[..3])));
            return Err(match naermest {
                Some(k) => tr!("«{hva}» er ikke et av brevene Ekorn kjenner. Mente du ekorn brev {k}?", hva, k),
                None => tr!("«{hva}» er ikke et av brevene Ekorn kjenner. Skriv ekorn brev gebyr eller ekorn brev tvangsmulkt.", hva),
            });
        }
    };
    let dokumenter: &[Sendes] = if gebyr { &[Sendes::Aarsregnskap] } else { &[Sendes::Skattemelding, Sendes::Aksjonaerregister] };
    let mut ut = if gebyr {
        vec![
            tr!("Brev om forsinkelsesgebyr fra Regnskapsregisteret"),
            String::new(),
            tr!("Hva det er: årsregnskapet er ikke levert. Gebyret løper fra 1. august året etter regnskapsåret til årsregnskapet er levert, men ikke i mer enn 26 uker (regnskapsloven § 8-3 første ledd)."),
        ]
    } else {
        vec![
            tr!("Brev om tvangsmulkt fra Skatteetaten"),
            String::new(),
            tr!("Hva det er: skattemeldingen eller aksjonærregisteroppgaven er ikke levert. Mulkten løper hver dag til opplysningene er levert, men samlet ikke over 50 ganger rettsgebyret (skatteforvaltningsloven § 14-1). Brevet sier hvilket dokument det gjelder."),
        ]
    };
    ut.push(String::new());
    ut.push(if gebyr { tr!("I dag: send årsregnskapet. Da stopper gebyret.") } else { tr!("I dag: lever det som mangler. Da stopper mulkten.") });
    let aarene = forfalte(rot, i_dag);
    if aarene.is_empty() {
        ut.push(tr!("Ekorn finner ikke noe år i denne mappa som ikke er levert. Gjelder brevet et annet år eller et annet selskap, se i den mappa (ekorn --mappe <mappe>)."));
    }
    for f in &aarene {
        let aar = f.aar;
        let mut mangler = false;
        for hva in dokumenter {
            let dokument = hva.vist();
            if sendt_status(rot, aar, *hva) == Sendestatus::Sendt && *hva == Sendes::Aarsregnskap {
                ut.push(tr!("  {aar}: {dokument} er lastet opp fra Ekorn. Det er ikke levert før det er signert i Altinn: har du ikke signert det med BankID, gjør det nå. Er det signert og gebyret løper likevel, sier brevet hva som mangler.", aar, dokument));
            } else if sendt_status(rot, aar, *hva) == Sendestatus::Sendt && *hva == Sendes::Skattemelding {
                ut.push(tr!("  {aar}: {dokument} er lastet opp fra Ekorn. Den er ikke levert før du har trykket «Send inn» i Altinn: har du ikke gjort det, logg inn med BankID og gjør det nå. Er det gjort og mulkten løper likevel, sier brevet hva som mangler.", aar, dokument));
            } else if sendt_status(rot, aar, *hva) == Sendestatus::Sendt {
                ut.push(tr!("  {aar}: {dokument} er sendt fra Ekorn. Løper gebyret eller mulkten likevel, kan noe mangle i det som er sendt: brevet sier hva.", aar, dokument));
            } else {
                mangler = true;
                ut.push(tr!("  {aar}: {dokument} er ikke sendt fra Ekorn.", aar, dokument));
            }
        }
        if mangler {
            let neste = if f.paabegynt { status(rot, aar).neste } else { None };
            let neste = neste.unwrap_or_else(|| tr!("Før året (ekorn foer {aar} --bank <fila fra banken>).", aar));
            ut.push(tr!("  Neste steg for {aar}: {neste}", aar, neste));
        }
    }
    if !aarene.is_empty() {
        ut.push(tr!("Når året er ført og filene er laget, sender du fra Ekorn: ekorn send <år> <dokument>, eller «Send inn» i vinduet. Ekorn viser hva som sendes, og spør før noe går."));
        ut.push(tr!("Er alt levert på annen måte, for eksempel av regnskapsføreren, lås året når du har kvitteringen (ekorn laas <år>). En lås kan ikke angres, så lås først når du har kvitteringen."));
    }
    ut.push(String::new());
    if gebyr {
        ut.push(tr!("Betal gebyret innen tre uker etter at du fikk kravet. Betaler ikke selskapet, kan styremedlemmene måtte betale det selv (§ 8-3 andre ledd). Er du styret, gjelder det deg, så betal i tide."));
        ut.push(tr!("Etterpå kan du søke Regnskapsregisteret om å slippe hele eller deler av gebyret, når forsinkelsen skyldtes noe utenfor din kontroll, eller det ellers er rimelig (§ 8-3 tredje ledd). Hvordan du søker, står i brevet."));
    } else {
        ut.push(tr!("Betal mulkten slik brevet sier. Etterpå kan Skatteetaten redusere eller frafalle den av særlige grunner som forelå da den ble ilagt (§ 14-1 tredje ledd). Hvordan du ber om det, står i brevet."));
    }
    ut.push(tr!("Når betalingen kommer i fila fra banken, fører veiviseren den som en kostnad og merker den som en betaling til det offentlige. Spør regnskapsføreren om den gir fradrag."));
    ut.push(tr!("Loven: ekorn lov {lov}. Mer på ekorn.michelli.no/fristen-naermer-seg/", lov = if gebyr { "rskl 8-3" } else { "sktfvl 14-1" }));
    Ok(ut)
}

/// Det Ekorn ikke vet er levert, ett punkt per dokument. Et låst år kan ikke sendes, så dette
/// sies før låsen. `Err`: et dokument det er usikkert om kom fram, må avklares først.
fn ikke_levert(rot: &Path, aar: i32) -> Result<Vec<String>, String> {
    let mut ut = Vec::new();
    for hva in [Sendes::Aksjonaerregister, Sendes::Skattemelding, Sendes::Aarsregnskap] {
        let (dokument, navn) = (hva.vist(), hva.navn());
        match sendt_status(rot, aar, hva) {
            Sendestatus::Usikker | Sendestatus::Sender => return Err(tr!("Ekorn vet ikke om {dokument} kom fram. Se i Altinn-innboksen, og si fra hva du fant (ekorn send {aar} {navn} --funnet eller --ikke-funnet). {aar} er ikke låst.", dokument, aar, navn)),
            Sendestatus::IkkeSendt => ut.push(tr!("{dokument} er ikke sendt fra Ekorn. Lås bare hvis du har kvittering på at andre har levert: et låst år kan ikke sendes.", dokument)),
            Sendestatus::SendtMenEndret => ut.push(tr!("{dokument} er sendt, men filene her er endret etterpå. Låsen tar vare på filene slik de er nå, ikke slik de ble sendt.", dokument)),
            Sendestatus::Sendt if hva == Sendes::Skattemelding => ut.push(tr!("Skattemeldingen er lastet opp. Har du trykket «Send inn» i Altinn? Den er ikke levert før det.")),
            Sendestatus::Sendt if hva == Sendes::Aarsregnskap => ut.push(tr!("Årsregnskapet er lastet opp. Har du signert det i Altinn med BankID? Det er ikke levert før det.")),
            Sendestatus::Sendt => {}
        }
    }
    Ok(ut)
}

/// Det som bør være på plass før et år låses. Vises før brukeren bekrefter.
pub fn foer_laas(rot: &Path, aar: i32, i_dag: &str) -> Result<Vec<String>, String> {
    if laas::er_laast(rot, aar) {
        return Err(tr!("{aar} er allerede låst. En lås skrives ikke på nytt. Er noe feil: det som er levert, rettes hos dem som fikk det, og regnskapet i det åpne året. Ekorn kan ikke føre en slik rettelse ennå: spør en regnskapsfører.", aar));
    }
    if let Some(grunn) = crate::regnskapsforer::sperre(rot, aar) {
        return Err(tr!("{grunn} Året er ikke låst.", grunn));
    }
    let k = kontroller_aar(rot, aar, i_dag)?;
    if !k.avvik.is_empty() {
        return Err(tr!("{aar} har avvik og kan ikke låses. Rett dette først:\n  - {avvik}", aar, avvik = k.avvik.join("\n  - ")));
    }
    let mappe = rot.join(aar.to_string());
    let mut ut: Vec<String> = foert_for_haand(rot, aar).into_iter().collect();
    ut.extend(["protokoll.md", "config.yaml"].iter().filter(|n| !mappe.join(n).exists()).map(|n| tr!("{aar}/{n} finnes ikke og blir ikke med i låsen.", aar, n)));
    let innsending = laas::filer_i_aar(&mappe)?.into_iter().filter(|f| f.starts_with("innsending/")).collect::<Vec<_>>();
    if innsending.is_empty() {
        ut.push(tr!("Filene til myndighetene er ikke laget for {aar} (ekorn innsending {aar}).", aar));
    } else if !innsending.iter().any(|f| f.contains("skattemelding")) {
        ut.push(tr!("Filene til skattemeldingen er ikke laget for {aar}: Ekorn lager dem når du sender den (ekorn send {aar} skattemelding). Er skattemeldingen levert på annen måte, er det i orden.", aar));
    }
    ut.extend(ikke_levert(rot, aar)?);
    ut.extend(trygt::les(rot, "selskap.yaml").ok().and_then(|t| spor::Selskap::les(&t).ok()).and_then(|s| eksempeldata(&s)));
    let uten: Vec<String> = bilag(rot, aar).unwrap_or_default().into_iter().filter(|r| r.krav.paakrevd && r.filer.is_empty()).map(|r| format!("{} ({})", r.krav.dokument, crate::veiviser::vis_gjelder(&r.krav.gjelder))).collect();
    if !uten.is_empty() {
        ut.push(tr!("{mangler}, og kan ikke legges ved etter at året er låst (ekorn bilag {aar}):\n      - {liste}", mangler = bilag_mangler(uten.len()), aar, liste = uten.join("\n      - ")));
    }
    Ok(ut)
}

// --- Bilag ---------------------------------------------------------------------------

pub const BILAGSLISTE: &str = "bilag.yaml";

/// «1 påkrevd bilag mangler» eller «3 påkrevde bilag mangler».
pub fn bilag_mangler(antall: usize) -> String {
    if antall == 1 { tr!("1 påkrevd bilag mangler") } else { tr!("{antall} påkrevde bilag mangler", antall) }
}

/// Et bilagskrav med filene som er lagt ved.
#[derive(Debug, Clone)]
pub struct Bilagsrad {
    /// Nummeret eieren bruker (`ekorn bilag <år> <nr> <fil>`).
    pub nr: usize,
    pub krav: crate::veiviser::Bilagskrav,
    /// Filnavn i `<år>/bilag/`.
    pub filer: Vec<String>,
    /// Satt når en fil i lista er borte eller endret.
    pub feil: Option<String>,
}

fn les_bilagsliste(rot: &Path, aar: i32) -> Result<Vec<(String, String, String, String)>, String> {
    let Some(tekst) = trygt::les_om_finnes(rot, format!("{aar}/{BILAGSLISTE}"))? else { return Ok(Vec::new()) };
    let dok = crate::yaml::last(&tekst).map_err(|e| tr!("{aar}/{fil} kan ikke leses: {e}", aar, fil = BILAGSLISTE, e))?;
    let Some(rot_y) = dok.first() else { return Ok(Vec::new()) };
    let t = |y: &yaml_rust2::Yaml| y.as_str().unwrap_or_default().to_string();
    let liste: Vec<_> = rot_y["bilag"].as_vec().map(Vec::as_slice).unwrap_or_default().iter().map(|b| (t(&b["id"]), t(&b["gjelder"]), t(&b["fil"]), t(&b["sha256"]))).collect();
    // Lista kan komme fra andre (git, en delt mappe): et navn som peker ut av bilag/ godtas aldri.
    if let Some((_, _, fil, _)) = liste.iter().find(|(_, _, fil, _)| !er_rent_filnavn(fil)) {
        return Err(tr!("{aar}/{liste} har et bilag med navnet «{fil}», som ikke er et filnavn i {aar}/bilag/. Ingenting er endret. Rett lista, eller hent den fra git.", aar, liste = BILAGSLISTE, fil = fil.escape_debug()));
    }
    Ok(liste)
}

/// Et filnavn uten mappe: ingen skilletegn, ingen «..», ingen stasjonsbokstav og ingen kontrolltegn.
fn er_rent_filnavn(fil: &str) -> bool {
    // `file_name` er `None` for "", "." og "..".
    !fil.contains(['/', '\\', ':']) && !fil.chars().any(char::is_control) && Path::new(fil).file_name().is_some_and(|n| n == fil)
}

/// En vanlig fil, uten å følge lenker: en lenke er aldri et bilag eller en del av grunnlaget.
pub(crate) fn er_vanlig_fil(sti: &Path) -> bool {
    std::fs::symlink_metadata(sti).is_ok_and(|m| m.is_file())
}

/// Sjekksummen av et bilag i `<år>/bilag/`. En lenke der leses ikke.
pub(crate) fn bilagssum(mappe: &Path, fil: &str) -> Option<String> {
    let sti = mappe.join(fil);
    if er_vanlig_fil(&sti) { laas::sha256(&sti).ok() } else { None }
}

/// Det som viser at en fil er den samme som sist: størrelsen, når den ble endret, og på Linux og
/// Mac også når filsystemet sist rørte den, som ingen kan stille tilbake med vilje.
type Filmerke = (u64, std::time::SystemTime, (i64, i64, u64));

/// Sjekksummene av bilagene som er lest, så hvert klikk i appen ikke leser alle på nytt.
static BILAGSSUMMER: std::sync::Mutex<std::collections::BTreeMap<std::path::PathBuf, (Filmerke, String)>> = std::sync::Mutex::new(std::collections::BTreeMap::new());

fn filmerke(sti: &Path) -> Option<Filmerke> {
    let m = std::fs::symlink_metadata(sti).ok().filter(|m| m.is_file())?;
    #[cfg(unix)]
    let system = {
        use std::os::unix::fs::MetadataExt;
        (m.ctime(), m.ctime_nsec(), m.ino())
    };
    #[cfg(not(unix))]
    let system = (0, 0, 0);
    Some((m.len(), m.modified().ok()?, system))
}

/// Som [`bilagssum`], men en fil som ikke er rørt siden sist, leses ikke på nytt. Bare for det som
/// vises: kontrollen, låsen og innsendingen begynner med [`glem_bilagssummer`].
fn bilagssum_husket(mappe: &Path, fil: &str) -> Option<String> {
    let sti = mappe.join(fil);
    let foer = filmerke(&sti)?;
    if let Some((merke, sum)) = BILAGSSUMMER.lock().unwrap_or_else(|e| e.into_inner()).get(&sti) {
        if *merke == foer {
            return Some(sum.clone());
        }
    }
    let sum = bilagssum(mappe, fil)?;
    // En fil som nettopp er endret, kan endres igjen uten at klokka i filsystemet viser det.
    let i_ro = foer.1.elapsed().is_ok_and(|t| t > std::time::Duration::from_secs(3));
    if i_ro && filmerke(&sti) == Some(foer) {
        BILAGSSUMMER.lock().unwrap_or_else(|e| e.into_inner()).insert(sti, (foer, sum.clone()));
    }
    Some(sum)
}

/// Neste kontroll leser hvert bilag på nytt.
fn glem_bilagssummer() {
    BILAGSSUMMER.lock().unwrap_or_else(|e| e.into_inner()).clear();
}

/// Hvorfor et bilag i lista ikke stemmer: fila er borte, eller sjekksummen er en annen.
fn bilagsfeil(mappe: &Path, aar: i32, fil: &str, sum: &str) -> Option<String> {
    match bilagssum_husket(mappe, fil) {
        None if std::fs::symlink_metadata(mappe.join(fil)).is_ok() => Some(tr!("{aar}/bilag/{fil} er ikke en vanlig fil (en lenke eller en mappe)", aar, fil)),
        None => Some(tr!("{aar}/bilag/{fil} finnes ikke lenger", aar, fil)),
        Some(naa) if naa != sum => Some(tr!("{aar}/bilag/{fil} er endret etter at det ble lagt ved", aar, fil)),
        Some(_) => None,
    }
}

/// Hele lista i `<år>/bilag.yaml` mot filene i `<år>/bilag/`: (antall bilag i lista, de som
/// ikke stemmer). Også for et år som ikke er ført med veiviseren.
pub fn bilag_avvik(rot: &Path, aar: i32) -> Result<(usize, Vec<String>), String> {
    glem_bilagssummer();
    let liste = les_bilagsliste(rot, aar)?;
    let mappe = rot.join(aar.to_string()).join("bilag");
    Ok((liste.len(), liste.iter().filter_map(|(_, _, fil, sum)| bilagsfeil(&mappe, aar, fil, sum)).collect()))
}

/// Hva året trenger av bilag, og hva som er lagt ved. Følger veiviseren, så lista er
/// tom for et år som ikke er ført med den.
pub fn bilag(rot: &Path, aar: i32) -> Result<Vec<Bilagsrad>, String> {
    let liste = les_bilagsliste(rot, aar)?;
    let mappe = rot.join(aar.to_string()).join("bilag");
    // Leses også for et låst år: lista skal kunne vises etter låsing.
    let krav = veiviser_les(rot, aar).and_then(|g| crate::veiviser::kjor(&g)).map(|vv| vv.bilag).unwrap_or_default();
    Ok(krav
        .into_iter()
        .enumerate()
        .map(|(i, krav)| {
            // Et bilag lagt ved før id-ene ble avtrykk, står under «linje-N»: det gjelder når innholdet er det samme.
            let gammel = |id: &str| krav.id.starts_with("linje-") && id.strip_prefix("linje-").is_some_and(|n| n.parse::<usize>().is_ok());
            let mine: Vec<_> = liste.iter().filter(|(id, gjelder, _, _)| (*id == krav.id || gammel(id)) && *gjelder == krav.gjelder).collect();
            let feil: Vec<String> = mine.iter().filter_map(|(_, _, fil, sum)| bilagsfeil(&mappe, aar, fil, sum)).collect();
            Bilagsrad {
                nr: i + 1,
                // Bare filer som faktisk ligger der, uendret, teller som lagt ved.
                filer: mine.iter().filter(|(_, _, fil, sum)| bilagssum_husket(&mappe, fil).is_some_and(|naa| naa == *sum)).map(|(_, _, fil, _)| fil.clone()).collect(),
                feil: (!feil.is_empty()).then(|| tr!("Et bilag stemmer ikke med lista i {aar}/{fil}: {feil}. Dokumentasjonen skal ikke endres (bokføringsloven § 10). Legg tilbake originalen, eller ta bilaget ut av lista og legg det ved på nytt (ekorn bilag {aar} --fjern <navnet i lista>).", aar, fil = BILAGSLISTE, feil = feil.join(", "))),
                krav,
            }
        })
        .collect())
}

/// Tar et bilag ut igjen før året er låst: kopien i `<år>/bilag/` slettes og linja går ut
/// av lista. Originalen ble aldri rørt. Brukes når feil fil er lagt ved.
pub fn fjern_bilag(rot: &Path, aar: i32, filnavn: &str) -> Result<Kontroll, String> {
    if laas::er_laast(rot, aar) {
        return Err(tr!("{aar} er låst, og bilagene endres ikke. Ingenting er tatt ut.", aar));
    }
    let liste = les_bilagsliste(rot, aar)?;
    // Eieren kjenner fila under navnet de la den ved med, uten nummeret Ekorn satte foran.
    let uten_nr = |fil: &str| fil.split_once(' ').filter(|(nr, _)| nr.bytes().all(|b| b.is_ascii_digit())).map(|(_, r)| r.to_string());
    let treff: Vec<String> = liste.iter().map(|(_, _, fil, _)| fil.clone()).filter(|fil| fil == filnavn || uten_nr(fil).as_deref() == Some(filnavn)).collect();
    if treff.len() > 1 {
        return Err(tr!("Flere bilag heter «{filnavn}»: {treff}. Oppgi navnet med nummeret foran, i anførselstegn. Ingenting er tatt ut.", filnavn, treff = treff.iter().map(|t| format!("«{t}»")).collect::<Vec<_>>().join(", ")));
    }
    let filnavn = treff.first().map(String::as_str).unwrap_or(filnavn);
    if !liste.iter().any(|(_, _, fil, _)| fil == filnavn) {
        return Err(tr!("«{filnavn}» står ikke i lista over bilag for {aar}. Ingenting er tatt ut. Navnene vises med: ekorn bilag {aar}", filnavn, aar));
    }
    let igjen: Vec<_> = liste.into_iter().filter(|(_, _, fil, _)| fil != filnavn).collect();
    let sti = rot.join(aar.to_string()).join("bilag").join(filnavn);
    // Er `bilag/` en lenke, ligger fila et annet sted, og Ekorn sletter den ikke.
    trygt::uten_lenker(rot, &rot.join(aar.to_string()).join("bilag")).map_err(|e| tr!("{e} Ingenting er tatt ut.", e))?;
    let finnes = std::fs::symlink_metadata(&sti).ok();
    if finnes.as_ref().is_some_and(|m| !m.is_file()) {
        return Err(tr!("{fil} er ikke en vanlig fil (en lenke eller en mappe), og Ekorn sletter den ikke. Ingenting er tatt ut.", fil = format!("{aar}/bilag/{filnavn}")));
    }
    if finnes.is_some() {
        std::fs::remove_file(&sti).map_err(|e| tr!("Kunne ikke slette {fil}: {e}", fil = format!("{aar}/bilag/{filnavn}"), e))?;
    }
    let listesti = rot.join(aar.to_string()).join(BILAGSLISTE);
    trygt::skriv(rot, &listesti, bilagsliste_yaml(aar, &igjen)).map_err(|e| tr!("Kunne ikke skrive {fil}: {e}", fil = format!("{aar}/{BILAGSLISTE}"), e))?;
    Ok(Kontroll { linjer: vec![tr!("Tatt ut: {aar}/bilag/{filnavn}. Kopien er slettet. Originalen du la ved ligger der den lå.", aar, filnavn)], avvik: Vec::new(), filer: vec![listesti] })
}

fn bilagsliste_yaml(aar: i32, liste: &[(String, String, String, String)]) -> String {
    let sitat = |s: &str| serde_json::to_string(s).unwrap_or_default();
    let mut ut = format!("# Bilagene for {aar}. Ekorn skriver denne fila. Selve bilagene ligger i {aar}/bilag/, som ikke\n# versjoneres i git. Sjekksummen viser at et bilag ikke er endret etter at det ble lagt ved.\nbilag:\n");
    for (id, gjelder, fil, sha) in liste {
        ut += &format!("  - id: {}\n    gjelder: {}\n    fil: {}\n    sha256: {}\n", sitat(id), sitat(gjelder), sitat(fil), sitat(sha));
    }
    if liste.is_empty() {
        ut = ut.replace("bilag:\n", "bilag: []\n");
    }
    ut
}

/// Kopierer `fil` inn i `<år>/bilag/` og fører den i `<år>/bilag.yaml`. Originalen røres
/// ikke, og et bilag som ligger der fra før overskrives aldri.
pub fn legg_ved_bilag(rot: &Path, aar: i32, nr: &str, fil: &Path) -> Result<Kontroll, String> {
    if laas::er_laast(rot, aar) {
        return Err(tr!("{aar} er låst, og får ikke nye bilag.", aar));
    }
    let rader = bilag(rot, aar)?;
    let Some(rad) = rader.iter().find(|r| r.nr.to_string() == nr.trim() || r.krav.id == nr.trim()) else {
        return Err(tr!("«{nr}» er ikke et av bilagene for {aar}. Se lista med numrene: ekorn bilag {aar}", nr, aar));
    };
    let vist = fil.display().to_string();
    if fil.is_dir() {
        return Err(tr!("{fil} er en mappe. Oppgi fila som er bilaget.", fil = vist));
    }
    // Kontrollene gjelder fila en lenke peker på, ikke navnet på lenka.
    let ekte = fil.canonicalize().map_err(|_| tr!("Fant ikke fila {fil}. Ingenting er lagt ved.", fil = vist))?;
    // Filer som holder fødselsnummer eller nøkler er aldri bilag.
    let er_egen = |f: &Path| {
        let navn = f.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
        ["selskap.yaml", "config.yaml", ".env", laas::LAASFIL, BILAGSLISTE, "lager-signering.txt"].contains(&navn.as_str()) || navn.ends_with(".pem") || navn.ends_with(".key") || navn.starts_with("aksjonaerregister_") || navn.contains("nokkel")
    };
    let hemmelige = [Some(crate::sending::oppsett::mappe()), crate::lager::Oppsett::fra_miljo().ok().map(|o| o.mappe), crate::privat::konfigmappe().ok(), crate::sikre::nokkelsti().ok()];
    if er_egen(fil) || er_egen(&ekte) || hemmelige.iter().flatten().filter_map(|m| m.canonicalize().ok()).any(|m| ekte.starts_with(m)) {
        return Err(tr!("{fil} er en av Ekorns egne filer eller en nøkkel, og kan inneholde fødselsnummer. Den legges ikke ved som bilag.", fil = vist));
    }
    let filnavn = ekte.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
    if filnavn.ends_with(".jsonl") || rot.join("logg").canonicalize().is_ok_and(|l| ekte.starts_with(l)) {
        return Err(tr!("{fil} er Ekorns logg, ikke et bilag. Ingenting er lagt ved.", fil = vist));
    }
    let innhold = std::fs::read(&ekte).map_err(|_| tr!("Fant ikke fila {fil}. Ingenting er lagt ved.", fil = vist))?;
    if innhold.is_empty() {
        return Err(tr!("{fil} er tom, og kan ikke være et bilag. Ingenting er lagt ved.", fil = vist));
    }
    let sum = crate::sending::tilstand::sha256_av(&innhold);
    let mappe = rot.join(aar.to_string()).join("bilag");
    trygt::lag_mappe(rot, &mappe).map_err(|e| tr!("Kunne ikke lage mappa {fil}: {e}", fil = format!("{aar}/bilag"), e))?;
    let mut liste = les_bilagsliste(rot, aar)?;
    let tekst = String::from_utf8_lossy(&innhold);
    if foedselsnumre(rot).iter().any(|f| tekst.contains(f.as_str())) {
        return Err(tr!("{fil} inneholder et fødselsnummer fra selskap.yaml, og legges ikke ved som bilag. Bilagene følger med til regnskapsfører og i sikkerhetskopien.", fil = vist));
    }
    // En oppføring der kopien er borte, erstattes av den nye.
    let finnes = |navn: &str| std::fs::symlink_metadata(mappe.join(navn)).is_ok();
    liste.retain(|(_, _, f, _)| finnes(f));
    if let Some((_, _, navn, _)) = liste.iter().find(|(id, gjelder, fil, s)| *id == rad.krav.id && *gjelder == rad.krav.gjelder && *s == sum && finnes(fil)) {
        return Ok(Kontroll { linjer: vec![tr!("Dette bilaget er lagt ved fra før: {aar}/bilag/{navn}. Ingenting er endret.", aar, navn)], avvik: Vec::new(), filer: Vec::new() });
    }
    // Navnet: nummeret først, så originalnavnet uten tegn som ikke hører hjemme i et filnavn.
    let original: String = fil.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "bilag".into()).chars().map(|c| if c.is_control() || "/\\:\"'|<>?*".contains(c) { '_' } else { c }).collect();
    let mut navn = format!("{:02} {original}", rad.nr);
    let mut n = 2;
    while finnes(&navn) {
        let (stamme, ende) = original.rsplit_once('.').map(|(a, b)| (a.to_string(), format!(".{b}"))).unwrap_or((original.clone(), String::new()));
        navn = format!("{:02} {stamme} ({n}){ende}", rad.nr);
        n += 1;
    }
    let ogsaa = liste.iter().find(|(id, _, _, s)| *id != rad.krav.id && *s == sum).map(|(_, gjelder, _, _)| tr!("Merk: nøyaktig samme fil er også lagt ved «{gjelder}». Er det riktig at ett dokument dekker begge?", gjelder));
    crate::privat::skriv_ny(&mappe.join(&navn), &innhold, false).map_err(|e| tr!("Kunne ikke skrive {fil}: {e}", fil = format!("{aar}/bilag/{navn}"), e))?;
    liste.push((rad.krav.id.clone(), rad.krav.gjelder.clone(), navn.clone(), sum));
    let listesti = rot.join(aar.to_string()).join(BILAGSLISTE);
    trygt::skriv(rot, &listesti, bilagsliste_yaml(aar, &liste)).map_err(|e| tr!("Kunne ikke skrive {fil}: {e}", fil = format!("{aar}/{BILAGSLISTE}"), e))?;
    let original = fil.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    Ok(Kontroll { linjer: std::iter::once(tr!("Lagt ved: {original} → {aar}/bilag/{navn} ({dokument}). Originalen ligger der den lå.", original, aar, navn, dokument = rad.krav.dokument)).chain(ogsaa).collect(), avvik: Vec::new(), filer: vec![mappe.join(&navn), listesti] })
}

/// Fødselsnumrene i `selskap.yaml`. Brukes bare til å holde dem ute av det Ekorn skriver.
fn foedselsnumre(rot: &Path) -> Vec<String> {
    let Some(y) = trygt::les(rot, "selskap.yaml").ok().and_then(|t| crate::yaml::last(&t).ok()).and_then(|d| d.into_iter().next()) else { return Vec::new() };
    y["aksjonaerer"]
        .as_vec()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .filter_map(|a| match &a["fodselsnummer"] {
            yaml_rust2::Yaml::String(s) => Some(s.trim().to_string()),
            yaml_rust2::Yaml::Integer(i) => Some(i.to_string()),
            _ => None,
        })
        .filter(|f| f.len() >= 9)
        .collect()
}

/// Skriver gjennomgangen til en fil. En fil som finnes fra før skrives bare over når den
/// selv er en gjennomgang: `--til` skal aldri kunne ødelegge regnskapet eller en lås.
pub fn skriv_gjennomgang(rot: &Path, aar: i32, til: &Path, i_dag: &str) -> Result<crate::gjennomgang::Gjennomgang, String> {
    let g = crate::gjennomgang::bygg(rot, aar, i_dag)?;
    if til.is_dir() {
        return Err(tr!("{fil} er en mappe. Oppgi et filnavn, for eksempel gjennomgang-{aar}.md.", fil = til.display(), aar));
    }
    let sti = trygt::oppgitt(til);
    if til.exists() && !trygt::les(rot, &sti).is_ok_and(|t| t.starts_with("# Gjennomgang ")) {
        return Err(tr!("{fil} finnes fra før og er ikke en gjennomgang. Ekorn skriver ikke over den: velg et annet filnavn.", fil = til.display()));
    }
    trygt::skriv(rot, &sti, &g.tekst).map_err(|e| tr!("Kunne ikke skrive {fil}: {e}", fil = til.display(), e))?;
    Ok(g)
}

/// Utbyttene vedtatt i løpet av året slik eieren svarte i veiviseren, sortert etter dato. Tom når
/// året ikke er ført med veiviseren.
fn vedtak_i_aaret(rot: &Path, aar: i32) -> Vec<crate::dokumenter::Vedtak> {
    utbyttesvar(rot, aar).0
}

/// Som [`vedtak_i_aaret`], og det som ble vedtatt i året av utbyttet som sto avsatt 01.01, når
/// veiviseren har spurt om det.
fn utbyttesvar(rot: &Path, aar: i32) -> (Vec<crate::dokumenter::Vedtak>, Option<Vec<crate::dokumenter::Utbytte>>) {
    let Ok(vv) = veiviser_les(rot, aar).and_then(|g| crate::veiviser::kjor(&g)) else { return Default::default() };
    let mut vedtak = vv.vedtak;
    vedtak.sort_by(|a, b| a.dato.cmp(&b.dato));
    (vedtak, vv.avsatt_vedtatt)
}

/// Tallet på en post under «Utbytte» i regnskap.md for et år, når året er ført.
fn utbyttepost(rot: &Path, aar: i32, post: &str) -> Option<i64> {
    let md = trygt::les(rot, rot.join(aar.to_string()).join("regnskap.md")).ok()?;
    crate::regnskap::tall(&spor::les_regnskap(&md).ok()?.utbytte, 1, post)
}

const AVSATT_FOR_AARET: &str = "avsatt for året";

/// Dagen generalforsamlingen vedtok styrets forslag for et år, fra protokollen for det året.
fn moetedato(rot: &Path, aar: i32) -> Option<String> {
    trygt::les(rot, rot.join(aar.to_string()).join("protokoll.md")).ok().and_then(|p| crate::dokumenter::moetedato_i(&p))
}

/// Datoen eieren selv oppga for et utbytte, fra tallgrunnlaget for året.
fn oppgitt_i_config(y: &yaml_rust2::Yaml) -> Option<crate::dokumenter::OppgittDato> {
    use crate::dokumenter::OppgittDato;
    let dato = |felt: &str| y[felt].as_str().and_then(crate::veiviser::iso_dato);
    dato(OppgittDato::AVSATT).map(OppgittDato::Avsatt).or_else(|| dato(OppgittDato::I_AARET).map(OppgittDato::IAaret))
}

/// Tallgrunnlaget slik det ligger for et år.
fn config_for(rot: &Path, aar: i32) -> Option<yaml_rust2::Yaml> {
    let tekst = trygt::les(rot, rot.join(aar.to_string()).join("config.yaml")).ok()?;
    crate::yaml::last(&tekst).ok()?.into_iter().next()
}

/// Når styrets forslag for `aar` ble vedtatt: datoen eieren oppga da året etter ble gjort ferdig,
/// ellers protokollen. En oppgitt dato etter det året var bare dagen møtet var planlagt, så er
/// protokollen kommet, gjelder den.
fn forslag_vedtatt(rot: &Path, aar: i32) -> Option<String> {
    use crate::dokumenter::OppgittDato;
    let oppgitt = config_for(rot, aar + 1).and_then(|y| oppgitt_i_config(&y)).and_then(|o| if let OppgittDato::Avsatt(d) = o { Some(d) } else { None });
    let holdt = oppgitt.clone().filter(|d| *d < format!("{}", aar + 2));
    holdt.or_else(|| moetedato(rot, aar)).or(oppgitt)
}

/// Året og datoen styrets forslag for `aar` alt står med i et tallgrunnlag før `til`. Utbytter
/// vedtatt i løpet av et år, og forslag for andre år, regnes ikke med.
fn alt_oppgitt(rot: &Path, aar: i32, belop: i64, til: i32) -> Option<(i32, String)> {
    (aar + 1..til).find_map(|y| {
        let config = config_for(rot, y)?;
        let andre: Vec<String> = vedtak_i_aaret(rot, y).into_iter().map(|v| v.dato).chain((0..til).rev().take_while(|z| utbyttepost(rot, *z, AVSATT_FOR_AARET).is_some()).filter(|z| *z != aar).filter_map(|z| moetedato(rot, z))).collect();
        let vedtak = config["utbytte_vedtak"].as_vec()?.iter().filter(|v| yaml_belop(&v["belop"]) == Some(belop)).filter_map(|v| v["vedtaksdato"].as_str());
        vedtak.map(str::to_string).find(|d| !andre.contains(d)).map(|d| (y, d))
    })
}

fn yaml_belop(y: &yaml_rust2::Yaml) -> Option<i64> {
    match y {
        yaml_rust2::Yaml::Integer(i) => i.checked_mul(100),
        yaml_rust2::Yaml::Real(s) | yaml_rust2::Yaml::String(s) => crate::regnskap::til_ore(s),
        _ => None,
    }
}

/// Datoen eieren oppga forrige gang. Datoen for et utbytte vedtatt i et år ført for hånd gjelder
/// bare så lenge beløpet er det samme: ellers kan det være kommet et vedtak til.
fn husket_dato(gammel: &yaml_rust2::Yaml, r: &spor::Regnskap) -> Option<crate::dokumenter::OppgittDato> {
    let vedtatt = crate::regnskap::tall(&r.utbytte, 1, "utbytte vedtatt og utbetalt i året").unwrap_or(0) + spor::vedtatt_ubetalt(r).unwrap_or(0);
    oppgitt_i_config(gammel).filter(|o| matches!(o, crate::dokumenter::OppgittDato::Avsatt(_)) || yaml_belop(&gammel["utbytte_uten_avsetning"]) == Some(vedtatt))
}

/// Utbyttene som hører til årets aksjonærregisteroppgave, og det eieren bør vite om dem.
#[derive(Default)]
struct Aarsutbytte {
    vedtak: Vec<crate::dokumenter::Utbytte>,
    linjer: Vec<String>,
    /// Datoen eieren oppga, når den er brukt.
    oppgitt: Option<crate::dokumenter::OppgittDato>,
    /// Alt som sto avsatt 01.01, ble vedtatt i året, så hele utbyttet er kjent.
    hele: bool,
}

/// Utbyttene generalforsamlingen vedtok i `aar`, betalt eller ikke: styrets forslag for et tidligere
/// år når møtet var i `aar`, og det som ble vedtatt i løpet av året. Aksjonærregisteroppgaven skal
/// ha et utbytte det året det ble vedtatt. `oppgitt` er datoen eieren selv oppgir for det som sto
/// avsatt 01.01, og går foran protokollen. Er året ført for hånd med utbytte vedtatt i året, er
/// det datoen for det utbyttet, og protokollen gir den andre. `tidligere` er datoen eieren oppga
/// forrige gang, og brukes når det ikke oppgis en ny.
fn aarets_utbytter(rot: &Path, aar: i32, r: &spor::Regnskap, oppgitt: Option<&str>, tidligere: Option<&crate::dokumenter::OppgittDato>) -> Result<Aarsutbytte, String> {
    use crate::dokumenter::{OppgittDato, Utbytte};
    use crate::veiviser::dato_no;
    let kr = crate::regnskap::kr;
    let post = |navn: &str| crate::regnskap::tall(&r.utbytte, 1, navn).unwrap_or(0);
    let i_aar = |dato: &str| dato.starts_with(&format!("{aar}-"));
    let oppgitt = oppgitt.map(|d| crate::veiviser::iso_dato(d).ok_or_else(|| tr!("«{dato}» er ikke en dato. Skriv den som DD.MM.ÅÅÅÅ.", dato = d))).transpose()?;
    let motsagt = |svart: String| tr!("I veiviseren svarte du at utbyttet ble vedtatt {svart}, og det er den datoen som er ført. Er den feil, rett svaret i veiviseren (ekorn foer {aar} --angre), ikke her. Ingenting er skrevet.", svart, aar);
    let annet_aar = |belop: i64, dato: &str| tr!("Utbyttet på {belop} som sto avsatt 01.01.{aar}, ble vedtatt {dato}. Det hører til aksjonærregisteroppgaven for {vedtaksaar}, ikke denne. Se etter at det står i oppgaven for {vedtaksaar}.", belop = kr(belop), aar, dato = dato_no(dato), vedtaksaar = &dato[..4]);
    let mut ut = Aarsutbytte::default();

    // Det som sto avsatt 01.01. Styrets forslag for fjoråret står for seg i fjorårets regnskap.
    // Uten det regnskapet, det første året i Ekorn, har veiviseren spurt når det ble vedtatt.
    let (avsatt, fjor) = (post("utestående avsatt utbytte 01.01"), aar - 1);
    let fjor_foert = utbyttepost(rot, fjor, AVSATT_FOR_AARET);
    let forslag = fjor_foert.unwrap_or(avsatt);
    let i_aaret = post("utbytte vedtatt og utbetalt i året") + spor::vedtatt_ubetalt(r).unwrap_or(0);
    let (svart, avsatt_svart) = utbyttesvar(rot, aar);
    let avsatt_svart = avsatt_svart.filter(|_| fjor_foert.is_none());
    let for_haand = i_aaret > 0 && svart.is_empty();
    // Bare en dato eieren oppgir nå, kan motsi svarene. En husket dato som ikke passer lenger, faller bort.
    let ny_dato = oppgitt.clone();
    let oppgitt = oppgitt.or_else(|| tidligere.filter(|t| for_haand == matches!(t, OppgittDato::IAaret(_))).map(|t| t.dato().to_string()));
    let for_avsatt = oppgitt.clone().filter(|_| !for_haand);
    if forslag > avsatt {
        return Err(tr!("Regnskapet for {aar} har {avsatt} i avsatt utbytte 01.01, men {fjor} ble avsluttet med {forslag} i styrets forslag. Ett av årene er endret etter at det andre ble ført: før {aar} på nytt fra regnskapet for {fjor}. Ingenting er skrevet.", aar, avsatt = kr(avsatt), fjor, forslag = kr(forslag)));
    }
    let hvor = if for_avsatt.is_some() { tr!("datoen du oppga") } else { format!("{fjor}/protokoll.md") };
    if let Some(vedtatt) = avsatt_svart {
        if ny_dato.as_ref().filter(|_| !for_haand).is_some_and(|d| !vedtatt.iter().any(|u| u.dato == *d)) {
            return Err(motsagt(vedtatt.first().map_or_else(|| tr!("før {aar}", aar), |u| dato_no(&u.dato))));
        }
        ut.vedtak = vedtatt;
    } else if forslag > 0 {
        let fra_protokollen = moetedato(rot, fjor);
        if for_haand && fra_protokollen.is_none() {
            return Err(tr!("Utbyttet på {belop} som sto avsatt 01.01.{aar} og utbyttet vedtatt i løpet av {aar} trenger hver sin dato, og {fjor}/protokoll.md finnes ikke eller mangler møtedato. Legg protokollen der, eller før året med veiviseren (ekorn foer {aar}).", belop = kr(forslag), aar, fjor));
        }
        if let Some((oppgitt, protokoll)) = for_avsatt.as_ref().zip(fra_protokollen.as_ref()).filter(|(a, b)| a != b) {
            ut.linjer.push(tr!("Merk: {fjor}/protokoll.md sier at møtet ble holdt {protokoll}, men du har oppgitt {oppgitt}, og det er den datoen som er brukt. Er protokollen riktig, kjør: ekorn config {aar} --vedtaksdato {protokoll}", fjor, protokoll = dato_no(protokoll), oppgitt = dato_no(oppgitt), aar));
        }
        ut.oppgitt = for_avsatt.clone().map(OppgittDato::Avsatt);
        let dato = for_avsatt.clone().or(fra_protokollen).ok_or_else(|| tr!("Utbyttet på {belop} som sto avsatt 01.01.{aar} ble vedtatt på en generalforsamling, og datoen skal i aksjonærregisteroppgaven, også når utbyttet ikke er betalt. {fjor}/protokoll.md finnes ikke eller mangler møtedato. Lag protokollen for {fjor}, eller oppgi datoen: ekorn config {aar} --vedtaksdato <DD.MM.ÅÅÅÅ>. Er møtet ikke holdt ennå, oppgi dagen det skal holdes: da hører utbyttet til oppgaven for det året.", belop = kr(forslag), aar, fjor))?;
        // Et forslag for et år Ekorn har ført, kan ikke være vedtatt før året var slutt.
        if fjor_foert.is_some() && dato < format!("{aar}") {
            return Err(tr!("Vedtaksdatoen {dato} ligger ikke i {aar}. Aksjonærregisteroppgaven for {aar} har med utbytte vedtatt i {aar}: se etter om feil protokoll er brukt. Er datoen riktig, avklar med regnskapsfører.", dato = dato_no(&dato), aar));
        }
        if !i_aar(&dato) {
            ut.linjer.push(annet_aar(forslag, &dato));
        }
        ut.vedtak.push(Utbytte { dato, belop: forslag });
    }
    // Et eldre forslag hører hit når generalforsamlingen først ble holdt nå, og til et senere år når
    // den ble holdt da. I begge tilfeller er ikke noe av det betalt før året, så hele står avsatt.
    let mut eldre = avsatt - ut.vedtak.iter().map(|u| u.belop).sum::<i64>();
    let mut kan_vaere_forslag = eldre - utbyttepost(rot, fjor, spor::VEDTATT_UBETALT_RAD).unwrap_or(0);
    for y in (0..fjor).rev() {
        let Some(belop) = utbyttepost(rot, y, AVSATT_FOR_AARET) else { break };
        if belop == 0 || belop > kan_vaere_forslag {
            continue;
        }
        let Some(dato) = forslag_vedtatt(rot, y) else {
            ut.linjer.push(tr!("Merk: Ekorn vet ikke når styrets forslag for {y} på {belop} ble vedtatt, fordi {y}/protokoll.md mangler. Ble det vedtatt i {aar}, skal det i denne oppgaven: lag protokollen med datoen (ekorn protokoll {y} --dato <DD.MM.ÅÅÅÅ>), og kjør ekorn config {aar} på nytt.", y, belop = kr(belop), aar));
            continue;
        };
        if dato < format!("{aar}") {
            continue;
        }
        if let Some((foer, oppgitt)) = alt_oppgitt(rot, y, belop, aar) {
            return Err(tr!("Styrets forslag for {y} på {belop} står alt i {foer}/config.yaml som vedtatt {oppgitt}, men nå er datoen {dato}. Et utbytte skal bare i oppgaven for ett år. Er {dato} riktig, lag {foer} på nytt (ekorn config {foer}). Er {oppgitt} riktig, rett datoen i {y}/protokoll.md. Ingenting er skrevet.", y, belop = kr(belop), foer, oppgitt = dato_no(&oppgitt), dato = dato_no(&dato)));
        }
        if !i_aar(&dato) {
            ut.linjer.push(annet_aar(belop, &dato));
        }
        ut.vedtak.push(Utbytte { dato, belop });
        eldre -= belop;
        kan_vaere_forslag -= belop;
    }
    // Resten er eldre, og ble vedtatt før året. Eldre utgaver av Ekorn tok det først med når det ble betalt.
    if eldre > 0 {
        ut.linjer.push(tr!("{belop} av utbyttet som sto avsatt 01.01.{aar}, ble vedtatt før {aar}. Det hører til aksjonærregisteroppgaven for året det ble vedtatt, ikke denne. Se etter at det står i den.", belop = kr(eldre), aar));
    }
    betalt_foer_vedtaket(aar, r, "avsatt utbytte", avsatt, &ut.vedtak, &hvor)?;
    ut.vedtak.retain(|u| i_aar(&u.dato));
    ut.hele = ut.vedtak.iter().map(|u| u.belop).sum::<i64>() == avsatt;

    // Vedtatt i løpet av året, uten at det sto avsatt.
    let nye = if for_haand {
        let dato = oppgitt.clone().ok_or_else(|| tr!("Det er delt ut utbytte vedtatt i løpet av {aar}, og Ekorn finner ikke datoen for vedtaket i svarene. Oppgi den: ekorn config {aar} --vedtaksdato <DD.MM.ÅÅÅÅ>", aar))?;
        ut.oppgitt = Some(OppgittDato::IAaret(dato.clone()));
        let linjer: Vec<&Vec<String>> = r.logg.iter().filter(|l| l.get(3).is_some_and(|k| k.to_lowercase().contains("utbytte vedtatt i året"))).collect();
        let ulike = |i: usize| linjer.iter().filter_map(|l| l.get(i)).collect::<std::collections::BTreeSet<_>>().len();
        let ubetalt = spor::vedtatt_ubetalt(r).unwrap_or(0) > 0;
        if ulike(3) > 1 {
            return Err(tr!("Transaksjonsloggen for {aar} har flere utbytter vedtatt i året, og hvert skal i aksjonærregisteroppgaven med sin egen dato. Én dato er ikke nok: før året med veiviseren (ekorn foer {aar}), som spør om hvert av dem. Ingenting er skrevet.", aar));
        }
        if ulike(0) + usize::from(ubetalt) > 1 {
            ut.linjer.push(tr!("Merk: alt utbytte vedtatt i {aar}, {belop}, er ført som ett vedtak datert {dato}. Ble det vedtatt på flere møter, er oppgaven feil: før året med veiviseren (ekorn foer {aar}), som spør om hvert av dem.", aar, belop = kr(i_aaret), dato = dato_no(&dato)));
        }
        let nye = vec![Utbytte { dato, belop: i_aaret }];
        betalt_foer_vedtaket(aar, r, "utbytte vedtatt i året", i_aaret, &nye, &tr!("datoen du oppga"))?;
        nye
    } else {
        svart.into_iter().map(|v| Utbytte { dato: v.dato, belop: v.belop }).collect()
    };
    // En dato som ikke er brukt til noe, er en misforståelse eieren må få vite om.
    if let Some(dato) = ny_dato.filter(|d| ut.oppgitt.is_none() && !ut.vedtak.iter().chain(&nye).any(|u| u.dato == *d)) {
        return Err(match nye.first() {
            Some(v) => motsagt(dato_no(&v.dato)),
            None => tr!("Datoen {dato} gjelder ikke noe utbytte Ekorn spør om i {aar}, og er ikke brukt. Gjelder den styrets forslag for et tidligere år, lag protokollen for det året med datoen: ekorn protokoll <år> --dato {dato}. Ingenting er skrevet.", dato = dato_no(&dato), aar),
        });
    }
    // Samme møte for det avsatte og et nytt utbytte: oftest er det samme utbyttet ført to ganger.
    if let Some(u) = nye.iter().find(|n| ut.vedtak.iter().any(|u| u.dato == n.dato)) {
        return Err(tr!("Utbyttet som sto avsatt 01.01.{aar} og et utbytte på {belop} vedtatt i året har samme dato, {dato}. Er det samme utbyttet, er det ført to ganger: rett svaret (ekorn foer {aar} --angre). Er datoen feil, rett den. Var det to utbytter på samme møte, avklar med regnskapsfører. Ingenting er skrevet.", aar, belop = kr(u.belop), dato = dato_no(&u.dato)));
    }
    ut.vedtak.extend(nye);

    // Oppgaven skiller utdelingene på tidspunktet, så det som ble vedtatt samme dag er én utdeling.
    ut.vedtak.sort_by(|a, b| a.dato.cmp(&b.dato));
    ut.vedtak.dedup_by(|b, a| {
        let samme = a.dato == b.dato;
        if samme {
            a.belop += b.belop;
        }
        samme
    });
    ut.linjer.extend(ut.vedtak.iter().map(|u| tr!("I aksjonærregisteroppgaven: utbytte på {belop}, vedtatt {dato}.", belop = kr(u.belop), dato = dato_no(&u.dato))));
    Ok(ut)
}

/// Stopper når det er betalt mer utbytte ført som `konto` enn det som var vedtatt den dagen: datoen
/// i oppgaven ville ligget etter utbetalingen. `forslag` er det av `avsatt` med kjent vedtaksdato.
/// Resten ble vedtatt før året.
fn betalt_foer_vedtaket(aar: i32, r: &spor::Regnskap, konto: &str, avsatt: i64, forslag: &[crate::dokumenter::Utbytte], hvor: &str) -> Result<(), String> {
    use crate::veiviser::{dato_no, iso_dato};
    let mut betalt = 0;
    let mut betalinger: Vec<(String, i64)> = r.logg.iter().filter(|l| l.get(3).is_some_and(|k| k.to_lowercase().contains(konto))).filter_map(|l| Some((iso_dato(l.first()?)?, crate::regnskap::til_ore(l.get(2)?)?.abs()))).collect();
    betalinger.sort();
    for (utbetalt, belop) in betalinger {
        betalt += belop;
        let senere: Vec<_> = forslag.iter().filter(|u| u.dato > utbetalt).collect();
        let vedtatt = avsatt - senere.iter().map(|u| u.belop).sum::<i64>();
        if let Some(vedtak) = senere.iter().map(|u| u.dato.as_str()).min().filter(|_| betalt > vedtatt) {
            return Err(tr!("Utbyttet ble betalt ut {utbetalt}, men generalforsamlingen vedtok det {vedtak} ifølge {hvor}. Et utbytte må være vedtatt før det betales ut (aksjeloven § 8-2). Ble møtet holdt tidligere, oppgi datoen det ble holdt: ekorn config {aar} --vedtaksdato <DD.MM.ÅÅÅÅ>. Ble pengene betalt før vedtaket, er utbetalingen noe annet enn utbytte: avklar med regnskapsfører. Ingenting er skrevet.", utbetalt = dato_no(&utbetalt), vedtak = dato_no(vedtak), hvor, aar));
        }
    }
    Ok(())
}

/// Sier fra når en eier har fått mer utbytte på kontoen enn aksjene gir. Oppgaven fordeler hvert
/// utbytte likt per aksje, så en annen fordeling må avklares. Bare linjer som navngir én eier teller.
fn ulik_fordeling(r: &spor::Regnskap, selskap: &spor::Selskap) -> Vec<String> {
    let kr = crate::regnskap::kr;
    // Har selskapet fått nye aksjer i året, avhenger fordelingen av når utbyttet ble vedtatt.
    if !matches!(selskap.kapitalendring_i(r.aar), Ok(None)) {
        return Vec::new();
    }
    let aksjer = &selskap.aksjer_ved(&format!("{}-01-01", r.aar));
    let i_alt: i128 = aksjer.iter().map(|n| i128::from(*n)).sum();
    if aksjer.len() < 2 || aksjer.len() != selskap.eiere.len() || i_alt <= 0 {
        return Vec::new();
    }
    let post = |navn: &str| crate::regnskap::tall(&r.utbytte, 1, navn).unwrap_or(0);
    let kan_betales = post("utestående avsatt utbytte 01.01") + post("utbytte vedtatt og utbetalt i året");
    let navn_i = |tekst: &str| {
        let tekst = tekst.to_lowercase();
        let treff: Vec<usize> = selskap.eiere.iter().enumerate().filter(|(_, (n, _))| !n.trim().is_empty() && tekst.contains(&n.trim().to_lowercase())).map(|(i, _)| i).collect();
        <[usize; 1]>::try_from(treff).ok().map(|[i]| i)
    };
    let mut betalt = vec![0i64; aksjer.len()];
    for l in r.logg.iter().filter(|l| l.get(3).is_some_and(|k| { let k = k.to_lowercase(); k.contains("avsatt utbytte") || k.contains("utbytte vedtatt i året") })) {
        if let (Some(i), Some(belop)) = (l.get(1).and_then(|t| navn_i(t)), l.get(2).and_then(|b| crate::regnskap::til_ore(b))) {
            betalt[i] += belop.abs();
        }
    }
    betalt
        .into_iter()
        .enumerate()
        .map(|(i, betalt)| (i, betalt, (i128::from(kan_betales) * i128::from(aksjer[i]) / i_alt) as i64))
        .filter(|(_, betalt, del)| *betalt > del + 100)
        .map(|(i, betalt, del)| tr!("Merk: banken viser {betalt} i utbytte til {navn}, mens aksjene til {navn} gir rett til {del}. Alle aksjer har lik rett til utbytte (aksjeloven § 4-1), og oppgaven fordeler utbyttet slik. Fikk en eier pengene for flere, er alt i orden. Skulle utbyttet være ulikt fordelt, spør en regnskapsfører før du sender.", betalt = kr(betalt), navn = selskap.eiere[i].0, del = kr(del)))
        .collect()
}

fn les_ferdig_aar(rot: &Path, aar: i32) -> Result<(String, String), String> {
    if laas::er_laast(rot, aar) {
        return Err(tr!("{aar} er låst, og får ikke nye filer.", aar));
    }
    let md = trygt::les(rot, rot.join(aar.to_string()).join("regnskap.md")).map_err(|e| trygt::lesefeil(&e, || tr!("Fant ikke {aar}/regnskap.md. Før året først (ekorn foer {aar}).", aar)))?;
    if let Some(grunn) = veiviser_avvik(rot, aar, &md).or_else(|| ubekreftet_feil(rot, aar)) {
        return Err(grunn);
    }
    let selskap = trygt::les(rot, "selskap.yaml").map_err(|e| trygt::lesefeil(&e, || tr!("Fant ikke selskap.yaml i denne mappa. Lag den med ekorn start.")))?;
    Ok((md, selskap))
}

/// Sier fra når en urørt protokoll fra Ekorn ikke lenger er den Ekorn ville laget: regnskapet
/// eller `selskap.yaml` er endret etterpå. En protokoll eieren har rettet er eierens.
pub fn protokoll_avvik(rot: &Path, aar: i32) -> Option<String> {
    let mappe = rot.join(aar.to_string());
    let gammel = trygt::les(rot, mappe.join("protokoll.md")).ok()?;
    if crate::dokumenter::protokoll_uroert(&gammel) != Some(true) {
        return None;
    }
    let md = trygt::les(rot, mappe.join("regnskap.md")).ok()?;
    let selskap = trygt::les(rot, "selskap.yaml").ok()?;
    let dato = crate::dokumenter::moetedato_i(&gammel)?;
    let vedtak = vedtak_i_aaret(rot, aar);
    let ny = crate::dokumenter::protokoll(&md, &selskap, &dato, &vedtak).ok()?;
    let dato = chrono::NaiveDate::parse_from_str(&dato, "%Y-%m-%d").map(|d| d.format("%d.%m.%Y").to_string()).unwrap_or(dato.clone());
    (!crate::dokumenter::samme_protokoll(&ny, &gammel)).then(|| tr!("{aar}/protokoll.md er laget før regnskapet eller selskap.yaml ble endret, og stemmer ikke lenger. Lag den på nytt: ekorn protokoll {aar} --dato {dato}", aar, dato))
}

pub const INNSENDINGSGRUNNLAG: &str = "grunnlag.txt";

fn innsendingsgrunnlag(rot: &Path, aar: i32) -> Option<String> {
    let mappe = rot.join(aar.to_string());
    let config = laas::sha256(&mappe.join("config.yaml")).ok()?;
    let moete = trygt::les(rot, mappe.join("protokoll.md")).ok().and_then(|p| crate::dokumenter::moetedato_i(&p)).unwrap_or_else(|| "ikke oppgitt".into());
    let bistand = match crate::regnskapsforer::bistand(rot) {
        Ok(Some(crate::regnskapsforer::Bistand::Utarbeidet)) => "\nregnskapsfører: utarbeidet",
        Ok(Some(crate::regnskapsforer::Bistand::Bistand)) => "\nregnskapsfører: bistand",
        _ => "",
    };
    Some(format!("# Ekorn skriver denne fila. Den viser hva filene i denne mappa er laget fra.\nconfig.yaml sha256: {config}\ngeneralforsamling: {moete}{bistand}\n"))
}

/// Filene for ett dokument, med navn, slik tallgrunnlaget `yaml` gir dem. Skriver ingenting.
fn bygg_dokument(rot: &Path, aar: i32, hva: Sendes, yaml: &str, fastsatt: &str, partsnummer: u64, rad_id: &mut dyn FnMut() -> String) -> Result<Vec<(String, String)>, Vec<String>> {
    use crate::innsending::{aarsregnskap, aksjonaerregister, config, skattemelding};
    let uleselig = |e: config::KonfigFeil| vec![tr!("config.yaml kan ikke leses: {e}", e)];
    match hva {
        Sendes::Aarsregnskap => {
            let r = config::les_aarsregnskap(yaml).map_err(uleselig)?;
            let feil = aarsregnskap::valider(&r);
            if !feil.is_empty() {
                return Err(feil);
            }
            let bistand = crate::regnskapsforer::bistand_i_aarsregnskap(crate::regnskapsforer::bistand(rot).map_err(|e| vec![e])?);
            Ok(aarsregnskap::med_regnskapsforer(aarsregnskap::bygg_filer(&r, fastsatt, rad_id), bistand))
        }
        Sendes::Aksjonaerregister => aksjonaerregister::bygg_filer(&config::les_aksjonaerregisteroppgave(yaml).map_err(uleselig)?),
        Sendes::Skattemelding => {
            let b = skattemelding::bygg(yaml, partsnummer, None, false)?;
            let base = format!("skattemelding_{aar}_{}", config::les_aarsregnskap(yaml).map_err(uleselig)?.selskap.org_nummer);
            Ok(vec![(format!("{base}_skattemelding.xml"), b.skattemelding), (format!("{base}_naeringsspesifikasjon.xml"), b.naeringsspesifikasjon), (format!("{base}_konvolutt.xml"), b.konvolutt)])
        }
    }
}

/// Hvorfor filene for et dokument i `<år>/innsending/` ikke kan brukes.
enum Filfeil {
    /// Fila finnes ikke.
    Mangler(String),
    /// Fila er ikke det tallgrunnlaget gir. Meldingen til eieren.
    Endret(String),
}

/// Filene for et dokument i `<år>/innsending/`, når hver av dem er nøyaktig det tallgrunnlaget
/// `yaml` gir: de bygges på nytt i minnet og sammenlignes. En fil kan være endret etter at den
/// ble laget, uten at `config.yaml` er det, og eieren har bare sett over tallgrunnlaget.
///
/// Tre verdier står ikke i tallgrunnlaget og leses fra fila: de tilfeldige rad-ID-ene i
/// årsregnskapet, partsnummeret i skattemeldingen (Skatteetatens nummer for selskapet, som
/// eieren oppga), og fastsettelsesdatoen når protokollen ikke har en møtedato.
fn kontrollerte_filer(rot: &Path, aar: i32, hva: Sendes, yaml: &str) -> Result<Vec<(String, String)>, Filfeil> {
    let endret = |fil: &str| Filfeil::Endret(tr!("{aar}/innsending/{fil} er ikke det tallgrunnlaget i {aar}/config.yaml gir: fila er endret eller lagt til etter at Ekorn laget den. Lag filene på nytt: ekorn innsending {aar}", aar, fil));
    let mappe = rot.join(aar.to_string()).join("innsending");
    let paa_disk: std::collections::BTreeMap<String, String> = std::fs::read_dir(&mappe)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with(&format!("{}_", hva.navn())) && (n.ends_with(".xml") || n.ends_with(crate::innsending::aarsregnskap::AKSJENOTE)))
        // En fil som ikke kan leses som tekst, er ikke lik noe Ekorn har laget.
        .map(|n| (n.clone(), trygt::les(rot, mappe.join(&n)).unwrap_or_default()))
        .collect();
    let etter = |slutt: &str, foran: &str| -> Vec<&str> {
        let tekst = paa_disk.iter().find(|(n, _)| n.ends_with(slutt)).map_or("", |(_, t)| t);
        tekst.split(foran).skip(1).filter_map(|t| t.split(['"', '<']).next()).collect()
    };
    let moete = trygt::les(rot, format!("{aar}/protokoll.md")).ok().and_then(|p| crate::dokumenter::moetedato_i(&p));
    let i_fila = etter("_hovedskjema.xml", r#"<fastsettelsedato orid="17105">"#).first().filter(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").is_ok()).map(|d| d.to_string());
    let fastsatt = moete.or(i_fila).unwrap_or_default();
    let partsnummer = etter("_skattemelding.xml", "<partsnummer>").first().and_then(|n| n.parse().ok()).unwrap_or(0);
    let mut rad_ider = etter("_underskjema.xml", "altinnRowId=\"").into_iter().filter_map(|id| uuid::Uuid::parse_str(id).ok());
    let mut rad_id = || rad_ider.next().unwrap_or_default().to_string();
    let filer = bygg_dokument(rot, aar, hva, yaml, &fastsatt, partsnummer, &mut rad_id).map_err(|feil| if paa_disk.is_empty() {
        Filfeil::Mangler(format!("{}_{aar}", hva.navn()))
    } else {
        Filfeil::Endret(tr!("Filene i {aar}/innsending kan ikke lages fra {aar}/config.yaml:\n  - {feil}", aar, feil = feil.join("\n  - ")))
    })?;
    if let Some((navn, _)) = filer.iter().find(|(n, _)| !paa_disk.contains_key(n)) {
        return Err(Filfeil::Mangler(navn.clone()));
    }
    if let Some((navn, _)) = filer.iter().find(|(n, innhold)| paa_disk.get(n) != Some(innhold)) {
        return Err(endret(navn));
    }
    // En aksjenote som ligger igjen fra før selskapet solgte aksjene, sendes ikke.
    if let Some(navn) = paa_disk.keys().find(|n| n.ends_with(".xml") && !filer.iter().any(|(f, _)| f == *n)) {
        return Err(endret(navn));
    }
    Ok(filer)
}

/// Sier fra når filene til myndighetene er laget fra en annen `config.yaml` eller en annen
/// møtedato enn den som gjelder nå, eller når en av dem er endret etterpå.
pub fn innsending_avvik(rot: &Path, aar: i32) -> Option<String> {
    let mappe = rot.join(aar.to_string()).join("innsending");
    if !std::fs::read_dir(&mappe).ok()?.flatten().any(|f| f.file_name().to_string_lossy().ends_with(".xml")) {
        return None;
    }
    let naa = innsendingsgrunnlag(rot, aar)?;
    let da = trygt::les(rot, mappe.join(INNSENDINGSGRUNNLAG)).unwrap_or_default();
    if da == naa {
        let yaml = trygt::les(rot, format!("{aar}/config.yaml")).ok()?;
        return [Sendes::Aarsregnskap, Sendes::Aksjonaerregister, Sendes::Skattemelding].into_iter().find_map(|h| match kontrollerte_filer(rot, aar, h, &yaml) {
            Err(Filfeil::Endret(grunn)) => Some(grunn),
            _ => None,
        });
    }
    Some(tr!("Filene i {aar}/innsending er laget før tallgrunnlaget eller protokollen ble endret, og stemmer ikke lenger. Lag dem på nytt: ekorn innsending {aar}", aar))
}

/// Sier fra når `<år>/config.yaml` ikke lenger er det Ekorn ville laget av regnskapet og
/// `selskap.yaml`: fordi et tall er rettet for hånd, eller fordi grunnlaget er endret
/// etterpå. Merket fra Ekorn øverst i fila skal også være der: uten det er fila ikke den
/// `ekorn config` skrev, enten regnskapet er ført med veiviseren eller for hånd.
pub fn config_avvik(rot: &Path, aar: i32) -> Option<String> {
    let mappe = rot.join(aar.to_string());
    let gammel = trygt::les(rot, mappe.join("config.yaml")).ok()?;
    let md = trygt::les(rot, mappe.join("regnskap.md")).ok()?;
    let selskap = trygt::les(rot, "selskap.yaml").ok()?;
    let tekst = |y: &yaml_rust2::Yaml| match y {
        yaml_rust2::Yaml::String(s) | yaml_rust2::Yaml::Real(s) => Some(s.clone()),
        yaml_rust2::Yaml::Integer(i) => Some(i.to_string()),
        _ => None,
    };
    let uten_kommentarer = |t: &str| t.lines().filter(|l| !l.trim_start().starts_with('#')).collect::<Vec<_>>().join("\n");
    let samme = gammel.contains("laget av Ekorn") && crate::yaml::last(&gammel).ok().and_then(|d| d.into_iter().next()).is_some_and(|y| {
        let formuesverdi_aksjer = tekst(&y["skattemelding"]["formuesverdi_aksjer"]).and_then(|v| crate::regnskap::til_ore(&v));
        let oppgitt = oppgitt_i_config(&y);
        // Vedtakene hentes på nytt fra protokollene og svarene i veiviseren. Er svarene borte, er
        // datoen for et utbytte vedtatt i året bare i tallgrunnlaget selv.
        let med = |dato: Option<&str>| {
            let vedtak = spor::les_regnskap(&md).and_then(|r| aarets_utbytter(rot, aar, &r, dato, oppgitt.as_ref())).map(|u| u.vedtak);
            vedtak.is_ok_and(|vedtak| {
                let inn = crate::dokumenter::ConfigInn { formuesverdi_aksjer, vedtak, oppgitt: oppgitt.clone() };
                let ny = if mangler_i(&y) { crate::dokumenter::config_uten_formuesverdi(&md, &selskap, &inn) } else { crate::dokumenter::config(&md, &selskap, &inn) };
                ny.is_ok_and(|ny| uten_kommentarer(&ny) == uten_kommentarer(&gammel))
            })
        };
        let uten_svar = oppgitt.is_none() && !mappe.join(SVARFIL).exists();
        med(None) || uten_svar && y["utbytte_vedtak"].as_vec().into_iter().flatten().any(|v| med(v["vedtaksdato"].as_str()))
    });
    (!samme).then(|| tr!("{aar}/config.yaml stemmer ikke lenger med regnskapet og selskap.yaml: et tall er rettet for hånd, grunnlaget er endret etter at fila ble laget, eller Ekorn har ikke laget den. Lag den på nytt: ekorn config {aar}", aar))
}

/// Kan protokoll og tallgrunnlag lages for året? Spørres før brukeren bes om noe.
pub fn kan_lage_dokumenter(rot: &Path, aar: i32) -> Result<(), String> {
    les_ferdig_aar(rot, aar).map(|_| ())
}

/// Malene `ekorn start` skriver, med forklaringene på språket Ekorn snakker. Nøklene og
/// verdiene er de samme på begge språk.
pub const MAL_SELSKAP: [(crate::sprak::Sprak, &str); 2] = [(crate::sprak::Sprak::Nb, include_str!("../../../selskap.example.yaml")), (crate::sprak::Sprak::En, include_str!("../../../selskap.example.en.yaml"))];
/// `.gitignore` for regnskapsmappa: bare det brukerens egne filer trenger.
pub const MAL_GITIGNORE: [(crate::sprak::Sprak, &str); 2] = [(crate::sprak::Sprak::Nb, include_str!("../maler/gitignore.nb")), (crate::sprak::Sprak::En, include_str!("../maler/gitignore.en"))];

/// Lager `selskap.yaml` (malen med forklaring til hvert felt) og `.gitignore` i en ny
/// mappe. Filer som finnes fra før røres ikke.
pub fn start(rot: &Path) -> Result<Kontroll, String> {
    let (mut linjer, mut filer) = (Vec::new(), Vec::new());
    let paa_spraaket = |maler: [(crate::sprak::Sprak, &'static str); 2]| maler.iter().find(|(s, _)| *s == crate::sprak::naa()).map_or(maler[0].1, |(_, m)| *m);
    for (navn, innhold, hva) in [("selskap.yaml", paa_spraaket(MAL_SELSKAP), tr!("malen for selskapets opplysninger. Åpne den i et tekstprogram og bytt ut eksempeldataene med ditt eget selskap. Fila forklarer hvert felt")), (".gitignore", paa_spraaket(MAL_GITIGNORE), tr!("holder fødselsnummer, nøkler, bilag og bankeksport utenfor git, hvis du legger mappa i git"))] {
        let sti = rot.join(navn);
        if sti.exists() {
            linjer.push(tr!("{navn} finnes fra før, og er ikke rørt.", navn));
        } else {
            // selskap.yaml får aksjonærenes fødselsnummer: bare eieren kan lese den.
            crate::privat::skriv(&sti, innhold.as_bytes(), true).map_err(|e| tr!("Kunne ikke skrive {fil}: {e}", fil = navn, e))?;
            linjer.push(tr!("Laget {navn}: {hva}.", navn, hva));
            filer.push(sti);
        }
    }
    linjer.push(tr!("Neste: fyll inn selskap.yaml, last ned fjorårets transaksjoner fra nettbanken, og kjør ekorn foer <år> --bank <fil>."));
    Ok(Kontroll { linjer, avvik: Vec::new(), filer })
}

/// Skriver `<år>/protokoll.md` fra det kontrollerte regnskapet. `moetedato` er datoen
/// generalforsamlingen faktisk ble holdt. En protokoll som ikke er laget av Ekorn
/// overskrives aldri.
pub fn skriv_protokoll(rot: &Path, aar: i32, moetedato: &str) -> Result<Kontroll, String> {
    let (md, selskap) = les_ferdig_aar(rot, aar)?;
    let sti = rot.join(aar.to_string()).join("protokoll.md");
    if trygt::les(rot, &sti).is_ok_and(|gammel| !gammel.contains(crate::dokumenter::PROTOKOLLMERKE)) {
        return Err(tr!("{aar}/protokoll.md finnes fra før og er ikke laget av Ekorn. Ekorn skriver ikke over den: flytt eller slett den hvis Ekorn skal lage en ny.", aar));
    }
    if let Some(d) = crate::dokumenter::les_dato(moetedato).filter(|d| *d > crate::i_dag()) {
        return Err(tr!("{dato} er fram i tid. Protokollen skrives etter at generalforsamlingen er holdt, med datoen møtet faktisk ble holdt. Ingenting er skrevet.", dato = d.format("%d.%m.%Y")));
    }
    let erstatter = sti.exists();
    let vedtak = vedtak_i_aaret(rot, aar);
    // En protokoll som er rettet for hånd etter at Ekorn laget den, skrives ikke over.
    if let Ok(gammel) = trygt::les(rot, &sti) {
        let urørt = match crate::dokumenter::protokoll_uroert(&gammel) {
            Some(u) => u,
            // Uten kontrollkode (eldre Ekorn): urørt hvis den er lik det Ekorn ville laget nå.
            None => crate::dokumenter::moetedato_i(&gammel).and_then(|d| crate::dokumenter::protokoll(&md, &selskap, &d, &vedtak).ok()).is_some_and(|ny| crate::dokumenter::samme_protokoll(&ny, &gammel)),
        };
        if !urørt {
            return Err(tr!("{aar}/protokoll.md er rettet for hånd etter at Ekorn laget den, og Ekorn skriver ikke over den. Skal Ekorn lage en ny, flytt eller slett fila først.", aar));
        }
    }
    let tekst = crate::dokumenter::protokoll(&md, &selskap, moetedato, &vedtak)?;
    trygt::skriv(rot, &sti, tekst).map_err(|e| tr!("Kunne ikke skrive {fil}: {e}", fil = format!("{aar}/protokoll.md"), e))?;
    let skrevet = if erstatter { tr!("Protokollen er skrevet til {aar}/protokoll.md, med møtedato {moetedato}. Den erstatter protokollen Ekorn laget tidligere.", aar, moetedato) } else { tr!("Protokollen er skrevet til {aar}/protokoll.md, med møtedato {moetedato}.", aar, moetedato) };
    let mut linjer = vec![skrevet, tr!("Les gjennom, rett det som ikke stemmer med møtet, og signer den.")];
    linjer.extend(crate::dokumenter::les_dato(moetedato).and_then(|d| sen_generalforsamling(aar, d)));
    let skrevet_dato = std::fs::metadata(rot.join(aar.to_string()).join("regnskap.md")).and_then(|m| m.modified()).ok().map(|t| chrono::DateTime::<chrono::Local>::from(t).date_naive());
    if let (Some(moete), Some(skrevet)) = (crate::dokumenter::les_dato(moetedato), skrevet_dato) {
        linjer.extend((moete < skrevet).then(|| tr!("Merk: regnskapet ble skrevet {skrevet}, etter møtedatoen {moete}. Generalforsamlingen godkjenner et ferdig regnskap. Er regnskapet et annet enn det møtet godkjente, må det godkjennes på nytt, med datoen for det nye møtet.", skrevet = skrevet.format("%d.%m.%Y"), moete = moete.format("%d.%m.%Y"))));
    }
    Ok(Kontroll { linjer, avvik: Vec::new(), filer: vec![sti] })
}

/// Fristen for ordinær generalforsamling: seks måneder etter regnskapsårets slutt (aksjeloven § 5-5).
pub fn generalforsamlingsfrist(aar: i32) -> NaiveDate {
    NaiveDate::from_ymd_opt(aar + 1, 6, 30).expect("30. juni finnes")
}

/// En merknad når generalforsamlingen er holdt etter fristen. Den stopper ingenting:
/// møtet er holdt, og protokollen skal ha den faktiske datoen.
pub fn sen_generalforsamling(aar: i32, moetedato: NaiveDate) -> Option<String> {
    let frist = generalforsamlingsfrist(aar);
    (moetedato > frist).then(|| tr!("Merk: generalforsamlingen ble holdt {dato}, etter fristen {frist} (aksjeloven § 5-5). Protokollen er likevel skrevet med den faktiske datoen. Si fra til regnskapsføreren at den ordinære generalforsamlingen ble holdt for sent.", dato = moetedato.format("%d.%m.%Y"), frist = frist.format("%d.%m.%Y")))
}

/// Det regnskapet viser at aksjene kostet, i øre: det de står til i balansen, og det de er
/// skrevet ned med. Aksjer som er skrevet ned til null, eier selskapet fortsatt.
fn kostpris_aksjer(r: &spor::Regnskap) -> i64 {
    let bokfoert: i64 = ["aksjer i datterselskap", "investeringer i tilknyttet selskap", "andre aksjer"].iter().filter_map(|l| crate::regnskap::tall(&r.balanse, 1, l)).sum();
    bokfoert + spor::nedskrivningsrader(r).map_or(0, |rader| rader.iter().map(|rad| rad.ut).sum())
}

/// Skriver `<år>/config.yaml`, tallgrunnlaget for innsendingen. Formuesverdien av aksjene
/// (i øre) må oppgis. Datoen for vedtaket om utbytte som ble utbetalt i året hentes fra
/// svaret i veiviseren eller fra fjorårets protokoll, og må ellers oppgis.
/// Eierpostene selskapet har per 31.12, slik regnskapet viser dem: navnene fra
/// `selskap.yaml`. Tom når balansen ikke har aksjer: da er formuesverdien 0.
pub fn aksjeposter_31_12(md: &str, selskap_yaml: &str) -> Result<Vec<String>, String> {
    let r = spor::les_regnskap(md)?;
    if kostpris_aksjer(&r) == 0 {
        return Ok(Vec::new());
    }
    let navn: Vec<String> = spor::Selskap::les(selskap_yaml)
        .map(|s| {
            let salg = spor::bygg_spor(&r, Some(&s)).map(|p| spor::salg_i(&p)).unwrap_or_default();
            s.eierposter_31_12(r.aar, &salg).into_iter().map(|(p, _)| p.selskap.clone()).filter(|n| !n.is_empty()).collect()
        })
        .unwrap_or_default();
    Ok(if navn.is_empty() { vec![tr!("aksjene selskapet eier")] } else { navn })
}

/// Eierpostene i et ført år (se [`aksjeposter_31_12`]).
pub fn aksjeposter_i_aar(rot: &Path, aar: i32) -> Result<Vec<String>, String> {
    let (md, selskap) = les_ferdig_aar(rot, aar)?;
    aksjeposter_31_12(&md, &selskap)
}

pub fn skriv_config(rot: &Path, aar: i32, formuesverdi: Option<i64>, vedtaksdato: Option<&str>) -> Result<Kontroll, String> {
    skriv_config_med(rot, aar, formuesverdi, vedtaksdato, false)
}

/// Som [`skriv_config`], når eieren sier at formuesverdien ikke er kjent ennå. Alt utenom
/// skattemeldingen kan lages, og aksjonærregisteroppgaven kan sendes innen 31. januar.
pub fn skriv_config_uten_formuesverdi(rot: &Path, aar: i32, vedtaksdato: Option<&str>) -> Result<Kontroll, String> {
    skriv_config_med(rot, aar, None, vedtaksdato, true)
}

/// Om tallgrunnlaget er laget uten formuesverdien, og venter på den.
pub fn formuesverdi_mangler(rot: &Path, aar: i32) -> bool {
    trygt::les(rot, format!("{aar}/config.yaml")).ok().and_then(|t| crate::yaml::last(&t).ok()).and_then(|d| d.into_iter().next()).is_some_and(|y| mangler_i(&y))
}

/// Om det eieren skrev i stedet for et tall, betyr at det ikke er kjent ennå.
pub fn vet_ikke(svar: &str) -> bool {
    ["vet ikke", "ukjent", "?", "don't know", "don’t know", "dont know", "unknown"].contains(&svar.trim().to_lowercase().as_str())
}

fn mangler_i(config: &yaml_rust2::Yaml) -> bool {
    config["skattemelding"]["formuesverdi_aksjer"].as_str() == Some(crate::innsending::config::VENTER_PAA_TALL)
}

fn skriv_config_med(rot: &Path, aar: i32, formuesverdi: Option<i64>, vedtaksdato: Option<&str>, uten_formuesverdi: bool) -> Result<Kontroll, String> {
    use crate::innsending::config;
    let (md, selskap) = les_ferdig_aar(rot, aar)?;
    // Uten aksjer per 31.12 er formuesverdien 0, og ingen trenger å spørres.
    let poster = aksjeposter_31_12(&md, &selskap)?;
    let formuesverdi = match formuesverdi {
        Some(f) => Some(f),
        None if poster.is_empty() => Some(0),
        None if uten_formuesverdi => None,
        None => return Err(tr!("Formuesverdien av aksjene selskapet eier per 31.12.{aar} mangler, og config.yaml er ikke skrevet. Den gjelder {poster}: verdien per aksje står i aksjeoppgaven (RF-1088), som Skatteetaten sender aksjonærene, eller du kan spørre selskapet du eier aksjer i. Finnes tallet ikke ennå, vent med config: bilag, gjennomgang og protokoll kan gjøres først. Oppgi det så med ekorn config {aar} --formuesverdi <kroner>.", aar, poster = poster.join(", "))),
    };
    let r = spor::les_regnskap(&md)?;
    // Noten om aksjer og skattemeldingen bygger på eierpostene og på balansen: de må vise det samme.
    let s = spor::Selskap::les(&selskap)?;
    let salg = spor::bygg_spor(&r, Some(&s)).map(|p| spor::salg_i(&p)).unwrap_or_default();
    let (liste, balanse) = (s.eierposter_31_12(r.aar, &salg).iter().map(|(_, rest)| rest).sum::<i64>(), kostpris_aksjer(&r));
    if liste != balanse {
        return Err(tr!("config.yaml er ikke skrevet. Aksjene under eierposter i selskap.yaml kostet {liste} til sammen, men regnskapet har {balanse} i aksjer per 31.12.{aar}. Er et kjøp av aksjer besvart med noe annet i veiviseren, ta svaret tilbake og velg kjøp av aksjer. Mangler et kjøp eller et salg under eierposter, legg det inn.", liste = crate::regnskap::kr(liste), balanse = crate::regnskap::kr(balanse), aar));
    }
    // En dato eieren oppga før, gjelder til eieren oppgir en annen: vinduet spør ikke om den.
    let gammel = config_for(rot, aar);
    let mut utbytter = aarets_utbytter(rot, aar, &r, vedtaksdato, gammel.as_ref().and_then(|y| husket_dato(y, &r)).as_ref())?;
    // Ekorn 1.7.0 skrev bare én dato, og ikke om det var eieren som oppga den.
    if let Some(d) = gammel.as_ref().and_then(|y| y["utbytte_vedtaksdato"].as_str()).filter(|d| !utbytter.vedtak.is_empty() && !utbytter.vedtak.iter().any(|u| u.dato == *d)) {
        utbytter.linjer.push(tr!("Merk: den forrige {aar}/config.yaml hadde utbytte vedtatt {dato}, og den datoen er ikke med nå. Var den riktig, kjør: ekorn config {aar} --vedtaksdato {dato}", aar, dato = crate::veiviser::dato_no(d)));
    }
    let inn = crate::dokumenter::ConfigInn { formuesverdi_aksjer: formuesverdi, vedtak: utbytter.vedtak, oppgitt: utbytter.oppgitt };
    let tekst = if formuesverdi.is_some() { crate::dokumenter::config(&md, &selskap, &inn)? } else { crate::dokumenter::config_uten_formuesverdi(&md, &selskap, &inn)? };
    // Fila skal kunne leses av innsendingen før den skrives.
    config::les_raa(&tekst).and_then(|rot| if formuesverdi.is_some() { config::les_skattemelding(&rot).map(|_| ()) } else { Ok(()) }).map_err(|e| tr!("Intern feil: config.yaml kan ikke leses tilbake ({e}). Ingenting er skrevet.", e))?;
    let oppgave = config::les_aksjonaerregisteroppgave(&tekst).map_err(|e| tr!("Aksjonærene i selskap.yaml kan ikke brukes i aksjonærregisteroppgaven: {e}. Ingenting er skrevet.", e))?;
    // Det innsendingen ville avvist, avvises her, mens feilen er lett å rette.
    if let Err(feil) = crate::innsending::aksjonaerregister::bygg_filer(&oppgave) {
        return Err(tr!("config.yaml er ikke skrevet, fordi aksjonærregisteroppgaven ikke kan lages av opplysningene i selskap.yaml:\n  - {feil}\nRett selskap.yaml og kjør ekorn config {aar} på nytt.", feil = feil.join("\n  - "), aar));
    }
    let sti = rot.join(aar.to_string()).join("config.yaml");
    let erstatter = sti.exists();
    // Fødselsnummer: bare eieren kan lese fila.
    trygt::skriv_privat(rot, &sti, tekst.as_bytes()).map_err(|e| tr!("Kunne ikke skrive {fil}: {e}", fil = format!("{aar}/config.yaml"), e))?;
    let mut linjer = vec![if erstatter { tr!("Tallgrunnlaget er skrevet til {aar}/config.yaml, og erstatter det som lå der. Fila inneholder fødselsnummer og skal ikke i git.", aar) } else { tr!("Tallgrunnlaget er skrevet til {aar}/config.yaml. Fila inneholder fødselsnummer og skal ikke i git.", aar) }];
    linjer.extend(trygt::les(rot, "selskap.yaml").ok().and_then(|t| spor::Selskap::les(&t).ok()).and_then(|s| eksempeldata(&s)));
    // Børsnoterte aksjer teller i formuen med markedsverdien fra regnskapet, ikke med et tall eieren oppgir her.
    let boers = spor::markedsverdi_boers(&r).ok().filter(|m| *m > 0).map(crate::regnskap::kr);
    match (poster.is_empty(), boers) {
        (true, None) => linjer.push(tr!("Selskapet eier ingen aksjer per 31.12.{aar}, så formuesverdien av aksjer er 0.", aar)),
        (true, Some(belop)) => linjer.push(tr!("Selskapet eier bare børsnoterte aksjer per 31.12.{aar}. De teller i formuen med markedsverdien fra regnskapet ({belop}), så formuesverdien av andre aksjer er 0.", aar, belop)),
        (false, Some(belop)) => linjer.push(tr!("De børsnoterte aksjene teller i formuen med markedsverdien fra regnskapet ({belop}). Formuesverdien du oppgir, gjelder bare de andre aksjene.", belop)),
        (false, None) => {}
    }
    // Aksjer er sjelden verdt under en tidel av kostprisen: da er det gjerne verdien av én aksje.
    let kostpris = kostpris_aksjer(&r);
    if let Some(oppgitt) = formuesverdi.filter(|f| *f > 0 && f.saturating_mul(10) < kostpris) {
        linjer.push(tr!("Merk: du oppga {oppgitt} i formuesverdi, mens aksjene kostet {kostpris}. Er det verdien per aksje? Skattemeldingen skal ha verdien av alle aksjene til sammen: verdien per aksje ganger antallet. Er tallet feil, oppgi det på nytt: ekorn config {aar}", oppgitt = crate::regnskap::kr(oppgitt), kostpris = crate::regnskap::kr(kostpris), aar));
    }
    // 0 er riktig når aksjeoppgaven viser 0, men er også det en skriver når en ikke vet.
    if formuesverdi == Some(0) && !poster.is_empty() && kostpris > 0 {
        linjer.push(tr!("Merk: du oppga 0 kr i formuesverdi, mens aksjene kostet {kostpris}. Det stemmer bare når aksjeoppgaven (RF-1088) fra Skatteetaten viser 0 kr per aksje, for eksempel fordi selskapet har mer gjeld enn eiendeler. Vet du ikke verdien ennå, la den stå åpen i stedet for å skrive 0. Er tallet feil, oppgi det på nytt: ekorn config {aar}", kostpris = crate::regnskap::kr(kostpris), aar));
    }
    if formuesverdi.is_none() {
        linjer.push(tr!("Formuesverdien av aksjene mangler. Aksjonærregisteroppgaven trenger den ikke, og kan lages og sendes nå (fristen er 31. januar). Skattemeldingen kan ikke lages før du har oppgitt den: ekorn config {aar}", aar));
    }
    linjer.extend(utbytter.linjer);
    // Er noe av utbyttet eldre, kan en eier ha fått sin del før, og da sier ikke årets betalinger alt.
    if utbytter.hele {
        linjer.extend(ulik_fordeling(&r, &spor::Selskap::les(&selskap)?));
    }
    linjer.push(tr!("Neste: lag filene til myndighetene (ekorn innsending {aar}).", aar));
    Ok(Kontroll { linjer, avvik: Vec::new(), filer: vec![sti] })
}

/// Utfallet av et svar i veiviseren.
#[derive(Debug)]
// Brukes én gang per svar, så størrelsen betyr ingenting.
#[allow(clippy::large_enum_variant)]
pub enum Svarutfall {
    /// Svaret er lagret. Veiviseren slik den står etterpå.
    Lagret(crate::veiviser::Veiviser),
    /// Svaret kunne ikke brukes, og ingenting er lagret. Grunnen, til brukeren.
    Avvist(String),
}

/// Grunnen til at et svar er avvist, med at ingenting er lagret. Sier grunnen det alt, sies det ikke igjen.
pub fn ingenting_lagret(grunn: &str) -> String {
    let lagret = tr!("Ingenting er lagret.");
    if grunn.contains(&lagret) { grunn.to_string() } else { format!("{grunn} {lagret}") }
}

/// Veiviseren slik den står nå, lest fra disk.
pub fn veiviser_naa(rot: &Path, aar: i32) -> Result<crate::veiviser::Veiviser, String> {
    crate::veiviser::kjor(&veiviser_grunnlag(rot, aar)?)
}

/// Svarer på spørsmålet `s`. Svaret lagres bare når veiviseren kan bruke det: et beløp
/// som ikke er et tall, en saldo som ikke stemmer eller et sperret valg avvises, og
/// `svar.yaml` står da urørt.
pub fn veiviser_svar(rot: &Path, aar: i32, s: &crate::veiviser::Spoersmaal, valg: &str, felt: &[(&str, &str)]) -> Result<Svarutfall, String> {
    svar_fra(rot, aar, s, valg, felt, false)
}

/// Som [`veiviser_svar`], for et svar en assistent har gitt: det lagres som et forslag
/// (`kilde: "assistent"`), og året skrives ikke før eieren har bekreftet det ([`bekreft_svar`]).
pub fn veiviser_svar_fra_assistent(rot: &Path, aar: i32, s: &crate::veiviser::Spoersmaal, valg: &str, felt: &[(&str, &str)]) -> Result<Svarutfall, String> {
    svar_fra(rot, aar, s, valg, felt, true)
}

/// Svarene en assistent har gitt for året, og eieren ikke har bekreftet.
pub fn ubekreftede(rot: &Path, aar: i32) -> Vec<crate::veiviser::Svar> {
    trygt::les(rot, rot.join(aar.to_string()).join(SVARFIL)).ok().and_then(|t| crate::veiviser::Svarliste::fra_yaml(&t).ok()).map(|l| l.0.into_iter().filter(|s| s.assistent).collect()).unwrap_or_default()
}

/// Avtrykket av svarene for året og regnskapet de gir. Det følger med når svarene vises for
/// eieren, og tilbake med bekreftelsen, så det som bekreftes er det eieren så.
pub fn svaravtrykk(rot: &Path, aar: i32) -> Result<String, String> {
    let g = veiviser_grunnlag(rot, aar)?;
    Ok(avtrykk_av(&g, &crate::veiviser::kjor(&g)?))
}

pub(crate) fn avtrykk_av(g: &crate::veiviser::Grunnlag, vv: &crate::veiviser::Veiviser) -> String {
    crate::sending::tilstand::sha256_av(serde_json::json!([g.svar.til_yaml(g.aar), vv.regnskap_md]).to_string().as_bytes())
}

/// Eieren har sett over svarene assistenten ga, og gjør dem til sine. Kalles bare fra et
/// vindu eieren svarer i, eller fra terminalen med eieren ved tastaturet. `sett` er
/// [`svaravtrykk`] fra da svarene ble vist: er noe endret siden, bekreftes ingenting. Gir
/// hvor mange.
pub fn bekreft_svar(rot: &Path, aar: i32, sett: &str) -> Result<usize, String> {
    let mut g = veiviser_grunnlag(rot, aar)?;
    if avtrykk_av(&g, &crate::veiviser::kjor(&g)?) != sett {
        return Err(tr!("Svarene for {aar} er endret etter at du så dem. Ingenting er bekreftet eller skrevet. Se over svarene på nytt, og bekreft dem da.", aar));
    }
    let n = g.svar.0.iter().filter(|s| s.assistent).count();
    if n > 0 {
        g.svar.0.iter_mut().for_each(|s| s.assistent = false);
        veiviser_lagre(rot, aar, &g.svar)?;
    }
    Ok(n)
}

/// Hvorfor året ikke kan skrives, låses, få tallgrunnlag eller sendes ennå: svar fra en
/// assistent som eieren ikke har bekreftet. `None` når det ikke finnes noen.
/// En lenke i mappa stopper det samme: bak den kan det ligge svar Ekorn ikke leser.
pub fn ubekreftet_feil(rot: &Path, aar: i32) -> Option<String> {
    if let Some(grunn) = trygt::lenkefeil(rot, aar) {
        return Some(grunn);
    }
    let ubekreftede = ubekreftede(rot, aar);
    if ubekreftede.is_empty() {
        return None;
    }
    let vv = veiviser_naa(rot, aar).ok();
    let titler: Vec<String> = ubekreftede.iter().map(|s| vv.as_ref().and_then(|vv| vv.ferdige.iter().find(|f| f.id == s.id)).map_or_else(|| s.id.clone(), |f| format!("«{}»", f.tittel))).collect();
    Some(tr!("{n} av svarene for {aar} er gitt av assistenten, og er forslag til du har bekreftet dem: {titler}. Se over og bekreft dem selv: i appen («Bekreft og skriv regnskapet»), eller ved tastaturet med ekorn foer {aar}. Ingenting er gjort.", n = ubekreftede.len(), aar, titler = titler.join(", ")))
}

fn svar_fra(rot: &Path, aar: i32, s: &crate::veiviser::Spoersmaal, valg: &str, felt: &[(&str, &str)], assistent: bool) -> Result<Svarutfall, String> {
    let mut g = veiviser_grunnlag(rot, aar)?;
    // Valget kan gis med id-en eller med tallet veiviseren viser foran det, fra 1.
    let tallet = valg.parse::<usize>().ok().and_then(|n| n.checked_sub(1)).and_then(|n| s.valg.get(n));
    let valg_id = tallet.map(|v| v.id.clone());
    let valg = valg_id.as_deref().unwrap_or(valg);
    match s.valg.iter().find(|v| v.id == valg) {
        None => {
            let finnes = s.valg.iter().enumerate().map(|(i, v)| format!("{} ({})", i + 1, v.id)).collect::<Vec<_>>().join(", ");
            return Ok(Svarutfall::Avvist(tr!("«{valg}» er ikke et av valgene. Svar med tallet eller id-en: {finnes}. Ingenting er lagret.", valg, finnes)));
        }
        Some(v) => {
            if let Some(grunn) = &v.sperret {
                return Ok(Svarutfall::Avvist(grunn.clone()));
            }
            // Et felt valget ikke har, er en skrivefeil: det skal ikke forsvinne i stillhet.
            if let Some((ukjent, _)) = felt.iter().find(|(k, _)| !v.felt.iter().any(|f| f.id == *k)) {
                let kjente: Vec<&str> = v.felt.iter().map(|f| f.id.as_str()).collect();
                return Ok(Svarutfall::Avvist(if kjente.is_empty() { tr!("«{ukjent}» er ikke et felt i dette valget. Valget har ingen felt.", ukjent) } else { tr!("«{ukjent}» er ikke et felt i dette valget. Feltene er: {felt}.", ukjent, felt = kjente.join(", ")) }));
            }
            // Samme kontroll som når feltet skrives i veiviseren, så «1.250» avvises også her,
            // og et felt som må fylles ut, ikke kan mangle.
            for f in &v.felt {
                let verdi = felt.iter().find(|(k, _)| *k == f.id).map(|(_, v)| *v).unwrap_or("");
                if let Err(feil) = crate::veiviser::kontroller_felt(f, verdi) {
                    return Ok(Svarutfall::Avvist(ingenting_lagret(&feil)));
                }
            }
        }
    }
    // Svarene skrives til svar.yaml, loggen og gjennomgangen. Tekst som kan ødelegge fila,
    // forfalske en logglinje eller røpe et fødselsnummer lagres ikke.
    for (navn, verdi) in felt {
        if verdi.contains(['\n', '\r']) {
            return Ok(Svarutfall::Avvist(tr!("«{navn}» har et linjeskift. Skriv svaret på én linje.", navn)));
        }
        if verdi.chars().any(char::is_control) {
            return Ok(Svarutfall::Avvist(tr!("«{navn}» har tegn som ikke er tekst. Skriv svaret med vanlige tegn.", navn)));
        }
        if verdi.chars().count() > 200 {
            return Ok(Svarutfall::Avvist(tr!("«{navn}» er for langt. Hold svaret under 200 tegn.", navn)));
        }
        let sifre: Vec<char> = verdi.chars().collect();
        let har_fnr = sifre.windows(11).enumerate().any(|(i, v)| v.iter().all(char::is_ascii_digit) && (i == 0 || !sifre[i - 1].is_ascii_digit()) && sifre.get(i + 11).is_none_or(|c| !c.is_ascii_digit()) && crate::innsending::aksjonaerregister::fnr_modulus11_ok(&v.iter().collect::<String>()));
        if har_fnr {
            return Ok(Svarutfall::Avvist(tr!("«{navn}» ser ut til å inneholde et fødselsnummer. Det skal ikke stå i svarene, for de havner i loggen og i gjennomgangen. Skriv navnet uten nummeret.", navn)));
        }
    }
    g.svar.legg_til(crate::veiviser::Svar { assistent, ..crate::veiviser::Svar::ny(s, valg, felt) });
    let etter = crate::veiviser::kjor(&g)?;
    if let Some(feil) = etter.neste.as_ref().filter(|n| n.id == s.id).and_then(|n| n.feil.clone()) {
        return Ok(Svarutfall::Avvist(feil));
    }
    veiviser_lagre(rot, aar, &g.svar)?;
    Ok(Svarutfall::Lagret(etter))
}

/// Tar tilbake et svar: med `id` alle svar på det spørsmålet, uten `id` bare det siste
/// svaret som ble gitt. Gir id-en som ble angret, eller `None` når det ikke var noe å angre.
pub fn veiviser_angre(rot: &Path, aar: i32, id: Option<&str>) -> Result<Option<String>, String> {
    let mut g = veiviser_grunnlag(rot, aar)?;
    let angret = match id {
        Some(id) => g.svar.angre_i(&g.bank, id),
        None => g.svar.0.pop().map(|s| s.id),
    };
    if angret.is_some() {
        veiviser_lagre(rot, aar, &g.svar)?;
    }
    Ok(angret)
}

/// Skriver `<år>/regnskap.md` når veiviseren er ferdig, og kjører deretter kontrollen som
/// skriver spesifikasjoner og SAF-T. Et regnskap som ikke er ført med veiviseren
/// overskrives bare når `overskriv` er satt.
pub fn veiviser_skriv(rot: &Path, aar: i32, overskriv: bool, i_dag: &str) -> Result<Kontroll, String> {
    if i_dag.get(..4).and_then(|a| a.parse::<i32>().ok()).is_some_and(|i_aar| aar >= i_aar) {
        return Err(tr!("{aar} er ikke over. Et regnskapsår føres når det er slutt, etter 31.12.{aar}. Ingenting er skrevet.", aar));
    }
    let g = veiviser_grunnlag(rot, aar)?;
    let vv = crate::veiviser::kjor(&g)?;
    if let Some(grunn) = vv.utenfor {
        return Err(grunn);
    }
    if let Some(grunn) = ubekreftet_feil(rot, aar) {
        return Err(grunn);
    }
    let Some(md) = vv.regnskap_md else {
        return Err(match vv.neste {
            Some(s) => tr!("Veiviseren for {aar} er ikke ferdig: «{tittel}» venter på svar. Ingenting er skrevet.", aar, tittel = s.tittel),
            None => tr!("Veiviseren for {aar} er ikke ferdig. Ingenting er skrevet.", aar),
        });
    };
    let sti = rot.join(aar.to_string()).join("regnskap.md");
    if let Ok(gammel) = trygt::les(rot, &sti) {
        if !gammel.contains(VEIVISERMERKE) && !overskriv {
            return Err(tr!("{aar}/regnskap.md finnes fra før og er ikke ført med veiviseren. Ingenting er skrevet. Skal den erstattes, bruk --overskriv.", aar));
        }
    }
    trygt::skriv(rot, &sti, md).map_err(|e| tr!("Kunne ikke skrive {fil}: {e}", fil = format!("{aar}/regnskap.md"), e))?;
    let mut k = kontroller_aar(rot, aar, i_dag)?;
    k.linjer.insert(0, tr!("Regnskapet er skrevet til {aar}/regnskap.md.", aar));
    k.linjer.extend(vv.merknader.iter().map(|m| tr!("Merk: {m}", m)));
    k.filer.insert(0, sti);
    Ok(k)
}

#[cfg(test)]
mod tester {
    use super::*;

    #[test]
    fn frister_ruller_til_neste_aar() {
        let f = frister(NaiveDate::from_ymd_opt(2026, 12, 18).unwrap());
        assert_eq!(f[0].navn, "Start årsoppgjøret (påminnelse, ingen frist)");
        assert_eq!((f[0].dager, f[0].for_aar), (15, 2026));
        // 31.01.2027 er en søndag: fristen er mandag 1. februar, og står da først.
        let f = frister(NaiveDate::from_ymd_opt(2027, 2, 1).unwrap());
        assert_eq!((f[0].navn, f[0].dager), ("Aksjonærregisteroppgaven (RF-1086)", 0));
        let f = frister(NaiveDate::from_ymd_opt(2027, 2, 2).unwrap());
        assert_eq!(f[0].navn, "Skattemeldingen for AS");
        assert_eq!(f.last().unwrap().dato, NaiveDate::from_ymd_opt(2028, 1, 31).unwrap());
    }
}

/// Det Ekorn kan sende selv.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sendes {
    Aksjonaerregister,
    Aarsregnskap,
    /// Skattemeldingen for AS, med næringsspesifikasjonen.
    Skattemelding,
}

impl Sendes {
    /// Navnet i kommandoen og i kvitteringen. Det samme på alle språk.
    pub fn navn(self) -> &'static str {
        match self {
            Sendes::Aksjonaerregister => "aksjonaerregister",
            Sendes::Aarsregnskap => "aarsregnskap",
            Sendes::Skattemelding => "skattemelding",
        }
    }
    /// Fra navnet i kommandoen: `aksjonaerregister`, `aarsregnskap` eller `skattemelding`.
    pub fn fra_navn(navn: &str) -> Option<Sendes> {
        [Sendes::Aksjonaerregister, Sendes::Aarsregnskap, Sendes::Skattemelding].into_iter().find(|s| s.navn() == navn)
    }
    /// Navnet eieren ser.
    pub fn vist(self) -> String {
        match self {
            Sendes::Aksjonaerregister => tr!("Aksjonærregisteroppgaven"),
            Sendes::Aarsregnskap => tr!("Årsregnskapet"),
            Sendes::Skattemelding => tr!("Skattemeldingen"),
        }
    }
    fn mottaker(self) -> &'static str {
        if self == Sendes::Aarsregnskap { "Regnskapsregisteret" } else { "Skatteetaten" }
    }
}

/// Det som sendes, lest og kontrollert én gang: innholdet her er det som går ut.
struct Klargjort {
    org_nummer: String,
    /// (navn, innhold), hovedskjemaet først. Tom for skattemeldingen, som bygges fra `yaml`.
    filer: Vec<(String, String)>,
    /// Tallgrunnlaget.
    yaml: String,
}

impl Klargjort {
    /// Avtrykket av det som sendes, og hvor. Følger med det eieren ser, og tilbake med bekreftelsen.
    fn avtrykk(&self, hva: Sendes, miljo: crate::sending::Miljo) -> String {
        crate::sending::tilstand::sha256_av(serde_json::json!([hva.navn(), miljo.navn(), self.org_nummer, self.filer, self.yaml]).to_string().as_bytes())
    }
}

/// Kontrollen før noe sendes: låsen, at filene er nøyaktig det tallgrunnlaget gir, og at alt
/// som skal med finnes. Sperren for produksjon ligger i [`kan_sendes`].
fn send_klar(rot: &Path, aar: i32, hva: Sendes) -> Result<Klargjort, String> {
    if laas::er_laast(rot, aar) {
        return Err(tr!("{aar} er låst: året er allerede sendt inn og bekreftet. Ingenting er sendt.", aar));
    }
    // Uten selskap.yaml er ingenting merket. Kan den ikke leses, vet ikke Ekorn det, og stopper.
    let selskap = match trygt::les(rot, "selskap.yaml") {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(spor::Selskap::default()),
        Err(e) => Err(tr!("selskap.yaml kan ikke leses: {e}", e)),
        Ok(t) => spor::Selskap::les(&t),
    };
    if selskap.map_err(|grunn| tr!("{grunn} Ingenting er sendt.", grunn))?.bare_sammenligning.contains(&aar) {
        return Err(tr!("{aar} er merket som et år du bare sammenligner, fordi noen andre sender det inn (bare_sammenligning i selskap.yaml). Ingenting er sendt. Skal du sende det selv likevel, avtal det med regnskapsføreren først, og ta {aar} ut av bare_sammenligning.", aar));
    }
    let aarsmappe = rot.join(aar.to_string());
    let lag = tr!("Ingenting er sendt. Lag filene først: ekorn innsending {aar}", aar);
    if let Some(grunn) = crate::regnskapsforer::sperre(rot, aar) {
        return Err(tr!("{grunn} Ingenting er sendt.", grunn));
    }
    if let Some(grunn) = trygt::les(rot, aarsmappe.join("regnskap.md")).ok().and_then(|md| veiviser_avvik(rot, aar, &md)).or_else(|| protokoll_avvik(rot, aar)).or_else(|| config_avvik(rot, aar)).or_else(|| innsending_avvik(rot, aar)) {
        return Err(tr!("{grunn} Ingenting er sendt.", grunn));
    }
    let yaml = trygt::les(rot, aarsmappe.join("config.yaml")).map_err(|e| trygt::lesefeil(&e, || tr!("Tallgrunnlaget for {aar} er ikke laget ennå. Ingenting er sendt. Lag tallgrunnlaget først (ekorn config {aar}), og så filene (ekorn innsending {aar}).", aar)))?;
    let regnskap = crate::innsending::config::les_aarsregnskap(&yaml).map_err(|e| tr!("{aar}/config.yaml kan ikke leses: {e}. Ingenting er sendt.", aar, e))?;
    let org_nummer = regnskap.selskap.org_nummer;
    if hva == Sendes::Skattemelding {
        crate::innsending::skattemelding::bygg(&yaml, 0, None, false).map_err(|feil| tr!("Skattemeldingen kan ikke bygges fra {aar}/config.yaml, så ingenting er sendt:\n  - {feil}", aar, feil = feil.join("\n  - ")))?;
        return Ok(Klargjort { org_nummer, filer: Vec::new(), yaml });
    }
    let filer = kontrollerte_filer(rot, aar, hva, &yaml).map_err(|f| match f {
        Filfeil::Endret(grunn) => tr!("{grunn} Ingenting er sendt.", grunn),
        // Med andre aksjer krever Regnskapsregisteret aksjenoten som vedlegg.
        Filfeil::Mangler(fil) if fil.ends_with(crate::innsending::aarsregnskap::AKSJENOTE) => tr!("Fant ikke {aar}/innsending/{fil}. Selskapet eier andre aksjer, og da sendes aksjenoten med årsregnskapet. {lag}", aar, fil, lag),
        Filfeil::Mangler(fil) => tr!("Fant ikke {aar}/innsending/{fil}. {lag}", aar, fil, lag),
    })?;
    Ok(Klargjort { org_nummer, filer, yaml })
}

/// Det eieren ser før noe sendes, og det som må skrives for å sende.
#[derive(Debug, Clone)]
pub struct Forhaandsvisning {
    pub hva: Sendes,
    pub miljo: crate::sending::Miljo,
    pub org_nummer: String,
    /// Hva som sendes, hvor, og det eieren bør vite. Vises før spørsmålet.
    pub linjer: Vec<String>,
    /// Bare i produksjon: at dette er den ekte innsendingen og ikke kan tas tilbake.
    /// Vises tydelig, med fet skrift i vinduet.
    pub advarsel: Option<String>,
    /// Teksten ved feltet der eieren skriver bekreftelsen.
    pub spoersmaal: String,
    /// Det eieren må skrive: `send` i testmiljøet, selskapets org.nr. i produksjon.
    pub bekreftelse: String,
    /// Avtrykket av det som sendes. Gis tilbake til [`send`] med bekreftelsen.
    pub avtrykk: String,
}

/// Kravene for produksjon ut over [`send_klar`]: året er uten avvik, og alt som er
/// påkrevd finnes (regnskap, protokoll, påkrevde bilag og selskapets egne opplysninger).
/// Aksjonærregisteroppgaven har frist 31. januar, før generalforsamlingen, og bygger ikke på
/// protokollen for året.
fn produksjon_klar(rot: &Path, aar: i32, hva: Sendes) -> Result<(), String> {
    glem_bilagssummer();
    let mappe = rot.join(aar.to_string());
    let mut mangler = Vec::new();
    let selskap = trygt::les(rot, "selskap.yaml").ok().and_then(|t| spor::Selskap::les(&t).ok());
    match &selskap {
        None => mangler.push(tr!("selskap.yaml finnes ikke eller kan ikke leses (ekorn start).")),
        Some(s) if er_eksempelet(s) => mangler.extend(eksempeldata(s)),
        Some(s) if !s.eiere_med_testnummer.is_empty() => {
            mangler.push(tr!("Fødselsnummeret til {navn} i selskap.yaml er et testnummer, og hører ikke til en virkelig person. Bytt det ut, og lag tallgrunnlaget og filene på nytt.", navn = s.eiere_med_testnummer.join(", ")));
        }
        Some(_) => {}
    }
    match trygt::les(rot, mappe.join("regnskap.md")) {
        Err(_) => mangler.push(tr!("{aar}/regnskap.md finnes ikke. Før regnskapet først.", aar)),
        Ok(md) => match sjekk_aar(rot, aar, &md, selskap.as_ref()) {
            Err(e) => mangler.push(e),
            Ok(s) => {
                mangler.extend(s.avvik);
                mangler.extend(tilleggsavvik(rot, aar, &md));
            }
        },
    }
    if hva != Sendes::Aksjonaerregister && trygt::les(rot, mappe.join("protokoll.md")).ok().and_then(|p| crate::dokumenter::moetedato_i(&p)).is_none() {
        mangler.push(tr!("{aar}/protokoll.md finnes ikke, eller har ingen møtedato (ekorn protokoll {aar}).", aar));
    }
    let uten: Vec<String> = bilag(rot, aar).unwrap_or_default().into_iter().filter(|r| r.krav.paakrevd && r.filer.is_empty()).map(|r| format!("{} ({})", r.krav.dokument, crate::veiviser::vis_gjelder(&r.krav.gjelder))).collect();
    if !uten.is_empty() {
        mangler.push(tr!("{mangler} (ekorn bilag {aar}): {liste}", mangler = bilag_mangler(uten.len()), aar, liste = uten.join(", ")));
    }
    if mangler.is_empty() {
        return Ok(());
    }
    Err(tr!("Ingenting er sendt. Før {aar} kan sendes til produksjon, altså til myndighetene på ordentlig, må året være uten avvik og ha alle dokumentene som kreves. Rett dette først:\n  - {liste}", aar, liste = mangler.join("\n  - ")))
}

/// Kan dette sendes nå, og hva skal eieren se og skrive først? Felles for terminalen og
/// vinduet. Kjører ingen kall mot myndighetene og endrer ingenting.
///
/// I testmiljøet gjelder kontrollene i [`send_klar`], og eieren bekrefter med `send`. I
/// produksjon (`miljo: produksjon` i `maskinporten.yaml`) må i tillegg året være uten avvik
/// og ha alle påkrevde dokumenter, og eieren bekrefter med selskapets org.nr. etter en
/// advarsel om at innsendingen er ekte og ikke kan tas tilbake. `Err` sier hvorfor ingenting
/// kan sendes.
pub fn kan_sendes(rot: &Path, aar: i32, hva: Sendes, miljo: crate::sending::Miljo) -> Result<Forhaandsvisning, String> {
    use crate::sending::Miljo;
    let prod = miljo == Miljo::Prod;
    let innsending = rot.join(aar.to_string()).join("innsending");
    if let Some(p) = crate::sending::tilstand::pagaar(&innsending).filter(|p| !p.foreldet()) {
        return Err(tr!("En innsending for {aar} pågår ({hva}, startet {tid}). Bare én innsending om gangen: vent til den er ferdig. Ingenting er sendt eller endret.", aar, hva = p.hva, tid = p.tid));
    }
    if let Some(grunn) = ubekreftet_feil(rot, aar) {
        return Err(grunn);
    }
    // En prøve mot testmiljøet hindrer ikke den ekte innsendingen, men kvitteringen for en ekte
    // skal aldri byttes ut med en prøve: da ville Ekorn glemt at det er sendt.
    if !prod && [Sendestatus::Sendt, Sendestatus::SendtMenEndret, Sendestatus::Usikker].contains(&sendt_status(rot, aar, hva)) {
        return Err(tr!("{dokument} for {aar} er alt sendt på ordentlig. En prøve mot testmiljøet ville byttet ut kvitteringen. Ingenting er sendt.", dokument = hva.vist(), aar));
    }
    let status = if prod { sendt_status(rot, aar, hva) } else { sendestatus(rot, aar, hva) };
    if status == Sendestatus::Usikker {
        return Err(tr!("{dokument} for {aar} kan ha kommet fram ved forrige forsøk. Ekorn sender ikke på nytt før du har sett etter. Ingenting er sendt. Se i Altinn-innboksen, og si fra hva du fant: ekorn send {aar} {hva} --funnet eller --ikke-funnet. Bare det siste forsøket teller, ikke en eldre innsending.", dokument = hva.vist(), aar, hva = hva.navn()));
    }
    if hva == Sendes::Aarsregnskap && status != Sendestatus::IkkeSendt {
        return Err(tr!("Årsregnskapet for {aar} er allerede sendt og ligger til signering i Altinn (kvittering_aarsregnskap.json). Ekorn sender det ikke på nytt, så du ikke får to til signering. Ingenting er sendt. Skal det sendes på nytt, slett det i Altinn og flytt kvitteringen ut av {aar}/innsending.", aar));
    }
    let klar = send_klar(rot, aar, hva)?;
    let (avtrykk, org) = (klar.avtrykk(hva, miljo), klar.org_nummer);
    if prod {
        produksjon_klar(rot, aar, hva)?;
    }
    let mut linjer = vec![match (hva, prod) {
        (Sendes::Aksjonaerregister, false) => tr!("Dette sendes til testmiljøet til Skatteetaten (ikke på ordentlig), fra {aar}/innsending/:", aar),
        (Sendes::Aarsregnskap, false) => tr!("Dette sendes til testmiljøet til Regnskapsregisteret (Altinn) (ikke på ordentlig), fra {aar}/innsending/:", aar),
        (Sendes::Skattemelding, false) => tr!("Dette sendes til testmiljøet til Skatteetaten (ikke på ordentlig): skattemeldingen og næringsspesifikasjonen for {aar}, bygget fra {aar}/config.yaml.", aar),
        (Sendes::Aksjonaerregister, true) => tr!("Dette sendes til Skatteetaten på ordentlig, fra {aar}/innsending/:", aar),
        (Sendes::Aarsregnskap, true) => tr!("Dette sendes til Regnskapsregisteret (Altinn) på ordentlig, fra {aar}/innsending/:", aar),
        (Sendes::Skattemelding, true) => tr!("Dette sendes til Skatteetaten på ordentlig: skattemeldingen og næringsspesifikasjonen for {aar}, bygget fra {aar}/config.yaml.", aar),
    }];
    linjer.extend(klar.filer.iter().map(|(f, _)| format!("  {f}")));
    match hva {
        Sendes::Aksjonaerregister if !prod => linjer.push(tr!("Merk: filene inneholder fødselsnumrene fra selskap.yaml. Testmiljøet skal bare ha syntetiske personer og selskaper (fra Tenor). Avbryt hvis dette er selskapets ekte opplysninger.")),
        Sendes::Aksjonaerregister => {}
        Sendes::Aarsregnskap => linjer.push(tr!("Årsregnskapet er ikke levert før du har signert det i Altinn med BankID.")),
        Sendes::Skattemelding => {
            if let Ok(b) = crate::innsending::skattemelding::bygg(&klar.yaml, 0, None, false) {
                let beregnet = crate::regnskap::kr((b.beregning.beregnet_skatt.round_ties_even() as i64) * 100);
                linjer.push(tr!("Beregnet skatt: {beregnet}.", beregnet));
            }
            linjer.push(tr!("Ekorn henter partsnummeret og dokument-id-en fra den forhåndsutfylte skattemeldingen, og Skatteetaten validerer før noe lastes opp."));
            linjer.push(tr!("Skattemeldingen er ikke levert før du har logget inn i Altinn med BankID og trykket «Send inn»."));
        }
    }
    linjer.extend(foert_for_haand(rot, aar));
    if hva == Sendes::Skattemelding && status != Sendestatus::IkkeSendt {
        linjer.push(tr!("Merk: skattemeldingen du har lastet opp fra før, kan fortsatt vente i Altinn. Slett den der hvis du ikke har trykket «Send inn», så det er den nye du leverer."));
    }
    let (advarsel, spoersmaal, bekreftelse) = if prod {
        (Some(tr!("DETTE ER DEN EKTE INNSENDINGEN TIL MYNDIGHETENE ({mottaker}). Den kan ikke tas tilbake.", mottaker = hva.mottaker())), tr!("Skriv selskapets organisasjonsnummer ({org}) for å sende på ordentlig, eller noe annet for å avbryte:", org), org.clone())
    } else {
        (None, tr!("Skriv send for å sende, eller noe annet for å avbryte:"), "send".to_string())
    };
    Ok(Forhaandsvisning { hva, miljo, org_nummer: org, linjer, advarsel, spoersmaal, bekreftelse, avtrykk })
}

/// Når det som sendes ikke lenger er det eieren så.
pub fn endret_foer_sending(aar: i32) -> String {
    tr!("Det som skulle sendes for {aar}, er endret etter at du så det. Ingenting er sendt. Se over det på nytt, og bekreft da.", aar)
}

/// Sender, når `bekreftelse` er det [`kan_sendes`] ber eieren skrive. Kontrollene i
/// `kan_sendes` kjøres på nytt først, og `sett` er avtrykket derfra: er noe endret siden eieren
/// så det, sendes ingenting. `Err` betyr at ingenting er sendt. Feil bekreftelse
/// gir en `Kontroll` som sier at ingenting er sendt, uten kall. Etter første kall er svaret
/// alltid en `Kontroll` med journalen, og en feil står som avvik med hva som er og ikke er
/// levert. Hvert forsøk føres i loggen, uten token, nøkler, fødselsnummer eller innhold.
#[allow(clippy::too_many_arguments)]
pub fn send(rot: &Path, aar: i32, hva: Sendes, bekreftelse: &str, sett: &str, klient: &crate::sending::maskinporten::Klientdata, miljo: crate::sending::Miljo, transport: &mut dyn crate::sending::Transport) -> Result<Kontroll, String> {
    let mut utfall = send_uten_logg(rot, aar, hva, bekreftelse, sett, klient, miljo, transport);
    let forsoek = tr!("Innsending av {hva} ({miljo}).", hva = hva.navn(), miljo = miljo.vist());
    let skrevet = match &utfall {
        Err(e) => crate::logg::foer(rot, "send", Some(aar), &crate::logg::Utfall::Feil(e), &[forsoek], &[]),
        Ok(k) => {
            let linjer: Vec<String> = std::iter::once(forsoek).chain(k.linjer.iter().cloned()).collect();
            let u = if k.avvik.is_empty() { crate::logg::Utfall::Ok } else { crate::logg::Utfall::Avvik(&k.avvik) };
            crate::logg::foer(rot, "send", Some(aar), &u, &linjer, &k.filer)
        }
    };
    if let (Err(m), Ok(k)) = (skrevet, utfall.as_mut()) {
        k.linjer.push(tr!("Merk: {m}", m));
    }
    utfall
}

#[allow(clippy::too_many_arguments)]
fn send_uten_logg(rot: &Path, aar: i32, hva: Sendes, bekreftelse: &str, sett: &str, klient: &crate::sending::maskinporten::Klientdata, miljo: crate::sending::Miljo, transport: &mut dyn crate::sending::Transport) -> Result<Kontroll, String> {
    use crate::sending::{altinn, maskinporten, skattemelding, skd, tilstand, Klient, Miljo};
    let visning = kan_sendes(rot, aar, hva, miljo)?;
    let skrevet = bekreftelse.trim();
    let godtatt = if miljo == Miljo::Prod { skrevet.chars().filter(|c| !c.is_whitespace()).collect::<String>() == visning.bekreftelse } else { skrevet == visning.bekreftelse };
    if !godtatt {
        let mut linjer = Vec::new();
        if miljo == Miljo::Prod && !skrevet.is_empty() {
            linjer.push(tr!("Det du skrev er ikke selskapets organisasjonsnummer ({org}).", org = visning.org_nummer));
        }
        linjer.push(tr!("Avbrutt. Ingenting er sendt."));
        return Ok(Kontroll { linjer, avvik: Vec::new(), filer: Vec::new() });
    }
    let org = visning.org_nummer;
    let aarsmappe = rot.join(aar.to_string());
    let mappe = aarsmappe.join("innsending");
    let grunnlag = tilstand::grunnlag(&aarsmappe, hva.navn());
    // Én innsending om gangen. Låsen slippes når funksjonen er ferdig, også ved feil.
    let _laas = tilstand::ta_laas(&mappe, aar, hva.navn(), miljo.navn(), &grunnlag)?;
    if laas::er_laast(rot, aar) {
        return Err(tr!("{aar} er låst: året er allerede sendt inn og bekreftet. Ingenting er sendt.", aar));
    }
    let klar = send_klar(rot, aar, hva)?;
    if klar.avtrykk(hva, miljo) != sett {
        return Err(endret_foer_sending(aar));
    }
    let Klargjort { filer: sendt_filer, yaml, .. } = klar;

    let mut k = Klient::ny(transport, miljo);
    let mut konvolutt_sha = None;
    // Svaret står på skjermen på språket som brukes, og i kvitteringen i innsending/ på bokmål.
    let begge = |lag: &dyn Fn() -> String| (crate::sprak::med(crate::sprak::Sprak::Nb, lag), lag());
    let utfall = (|| -> Result<Vec<(String, String)>, Vec<String>> {
        match hva {
            Sendes::Aksjonaerregister => {
                let token = maskinporten::hent_token(&mut k, klient, maskinporten::SCOPE_AKSJONAER, None).map_err(|f| vec![f.melding()])?;
                let kv = skd::send_aksjonaerregister(&mut k, &token, aar, &sendt_filer[0].1, &sendt_filer[1..].iter().map(|(_, t)| t.clone()).collect::<Vec<_>>()).map_err(|f| vec![f.melding()])?;
                let mut l = vec![begge(&|| tr!("Skatteetaten kvitterte med forsendelses-id {id}.", id = kv.forsendelse_id))];
                l.extend(kv.dialog_id.map(|d| begge(&|| tr!("Dialog-id i Altinn: {d}.", d))));
                Ok(l)
            }
            Sendes::Aarsregnskap => {
                let token = maskinporten::hent_token(&mut k, klient, maskinporten::SCOPE_ALTINN, None).map_err(|f| vec![f.melding()])?;
                let altinn_token = maskinporten::veksle_til_altinn(&mut k, &token).map_err(|f| vec![f.melding()])?;
                let innboks = altinn::send_aarsregnskap(&mut k, &altinn_token, &org, &sendt_filer[0].1, &sendt_filer[1].1, sendt_filer.get(2).map(|(n, t)| (n.as_str(), t.as_str()))).map_err(|f| vec![f.melding()])?;
                Ok(vec![begge(&|| tr!("Årsregnskapet er lastet opp og venter på signering. Det er ikke levert før du har signert i Altinn: {innboks}", innboks))])
            }
            Sendes::Skattemelding => {
                let o = skattemelding::send_skattemelding(&mut k, klient, aar, &org, &yaml).map_err(|s| s.meldinger(aar))?;
                konvolutt_sha = Some(tilstand::sha256_av(o.konvolutt.as_bytes()));
                let antall = o.validering.linjer(aar).len();
                let mut l: Vec<(String, String)> = (0..antall).map(|i| begge(&|| o.validering.linjer(aar).swap_remove(i))).collect();
                let innboks = o.innboks.clone();
                l.push(begge(&|| tr!("Skattemeldingen er lastet opp og venter på at du bekrefter. Den er ikke levert før du har logget inn i Altinn med BankID og trykket «Send inn»: {innboks}", innboks)));
                Ok(l)
            }
        }
    })();
    let mut linjer: Vec<String> = k.journal.iter().map(|j| j.linje()).collect();
    let mut filer = Vec::new();
    let mut avvik = Vec::new();
    match utfall {
        Err(_) if crate::sending::uklart_siste_kall(&k.journal) => {
            // Siste kall kan ha kommet fram. Ekorn sier aldri «ikke levert» da.
            let steg = k.journal.last().map(|j| j.steg.clone()).unwrap_or_default();
            avvik.push(tr!("Fikk ikke et klart svar på siste steg ({steg}), så Ekorn vet ikke om {mottaker} fikk det. Det kan ha kommet fram. Se i Altinn-innboksen ({innboks}) før du gjør noe mer, og si så fra hva du fant: ekorn send {aar} {hva} --funnet eller --ikke-funnet", steg, mottaker = hva.mottaker(), innboks = miljo.altinn_innboks(), aar, hva = hva.navn()));
            if let Err(e) = tilstand::skriv_usikker(&mappe, hva.navn(), aar, miljo.navn(), &grunnlag, &tr!("Fikk ikke et klart svar på siste steg.")) {
                avvik.push(e);
            }
        }
        Err(meldinger) => avvik.extend(meldinger),
        Ok(resultat) => {
            let (paa_bokmaal, resultat): (Vec<String>, Vec<String>) = resultat.into_iter().unzip();
            let sjekksummer: serde_json::Map<String, serde_json::Value> = sendt_filer.iter().map(|(n, t)| (n.clone(), tilstand::sha256_av(t.as_bytes()).into())).collect();
            let mut kvittering = serde_json::json!({ "hva": hva.navn(), "aar": aar, "miljo": miljo.navn(), "tid": tidsstempel_utc(), "svar": paa_bokmaal, "filer": sjekksummer, "grunnlag": tilstand::grunnlag_json(&grunnlag) });
            if let Some(sha) = &konvolutt_sha {
                kvittering["konvolutt_sha256"] = sha.clone().into();
            }
            let fil = mappe.join(format!("kvittering_{}.json", hva.navn()));
            let tekst = serde_json::to_string_pretty(&kvittering).map_err(|e| e.to_string())?;
            linjer.extend(resultat);
            match trygt::skriv(rot, &fil, tekst + "\n") {
                Ok(()) => {
                    filer.push(fil);
                    let _ = std::fs::remove_file(tilstand::usikker_fil(&mappe, hva.navn()));
                }
                Err(e) => linjer.push(tr!("Merk: kvitteringen kunne ikke lagres ({e}). Skriv av linjene over.", e)),
            }
            linjer.push(if miljo == Miljo::Prod {
                tr!("PRODUKSJON: dette er sendt til {mottaker} på ordentlig.", mottaker = hva.mottaker())
            } else {
                tr!("TESTMILJØ: dette er en prøve mot testmiljøet, og er ikke levert til {mottaker} på ordentlig.", mottaker = hva.mottaker())
            });
        }
    }
    Ok(Kontroll { linjer, avvik, filer })
}

pub use crate::sending::tilstand::Sendestatus;

/// Status for ett dokument i året: `Sender`, `Usikker`, `IkkeSendt`, `SendtMenEndret` eller
/// `Sendt`, som `Vist(d)` i `tla/Innsending.tla`. Leser bare.
pub fn sendestatus(rot: &Path, aar: i32, hva: Sendes) -> Sendestatus {
    crate::sending::tilstand::status(&rot.join(aar.to_string()), hva.navn())
}

/// Som [`sendestatus`], men bare det som er sendt på ordentlig teller. Alt som sier hva eieren
/// skal gjøre nå, bygger på denne.
pub fn sendt_status(rot: &Path, aar: i32, hva: Sendes) -> Sendestatus {
    crate::sending::tilstand::status_paa_ordentlig(&rot.join(aar.to_string()), hva.navn())
}

/// Statusen slik eieren skal lese den. Årsregnskapet lastes bare opp: det er ikke levert før
/// det er signert i Altinn, og det ser ikke Ekorn. Så det heter aldri bare «sendt».
pub fn sendestatus_vist(rot: &Path, aar: i32, hva: Sendes) -> String {
    match (sendestatus(rot, aar, hva), hva) {
        (Sendestatus::Sendt, Sendes::Aarsregnskap) => tr!("lastet opp, venter på signering i Altinn"),
        (Sendestatus::Sendt, Sendes::Skattemelding) => tr!("lastet opp, venter på «Send inn» i Altinn"),
        (Sendestatus::SendtMenEndret, Sendes::Aarsregnskap | Sendes::Skattemelding) => tr!("lastet opp, men filene er endret siden"),
        (s, _) => s.vist(),
    }
}

/// Eieren har sett etter i Altinn-innboksen etter en usikker innsending. `funnet` skriver
/// kvitteringen for det som ble sendt. Ikke funnet fjerner merket, så dokumentet kan sendes
/// på nytt. Føres i loggen.
pub fn avklar_usikker(rot: &Path, aar: i32, hva: Sendes, funnet: bool) -> Result<Kontroll, String> {
    use crate::sending::tilstand;
    let utfall = (|| -> Result<Kontroll, String> {
        if laas::er_laast(rot, aar) {
            return Err(tr!("{aar} er låst, og ingenting skrives i årsmappa. Ingenting er endret.", aar));
        }
        if let Some(grunn) = trygt::lenkefeil(rot, aar) {
            return Err(grunn);
        }
        let mappe = rot.join(aar.to_string()).join("innsending");
        tilstand::merk_avbrutt(&mappe, aar)?;
        let fil = tilstand::usikker_fil(&mappe, hva.navn());
        let Some(usikker) = tilstand::les_json(&fil) else {
            return Err(tr!("{hva} for {aar} er ikke merket som usikker. Ingenting er endret.", hva = hva.navn(), aar));
        };
        let mut filer = Vec::new();
        let linje = if funnet {
            let svar = crate::sprak::med(crate::sprak::Sprak::Nb, || tr!("Eieren fant innsendingen i Altinn-innboksen."));
            let kvittering = serde_json::json!({ "hva": hva.navn(), "aar": aar, "miljo": usikker["miljo"], "tid": usikker["tid"], "avklart": tidsstempel_utc(), "svar": [svar], "grunnlag": usikker["grunnlag"] });
            let ut = tilstand::kvittering_fil(&mappe, hva.navn());
            trygt::skriv(rot, &ut, serde_json::to_string_pretty(&kvittering).map_err(|e| e.to_string())? + "\n").map_err(|e| tr!("Kunne ikke skrive {fil}: {e}", fil = ut.display(), e))?;
            filer.push(ut);
            tr!("Kvitteringen er skrevet til {aar}/innsending/kvittering_{hva}.json, fordi du fant innsendingen i Altinn.", aar, hva = hva.navn())
        } else {
            tr!("Merket er fjernet: {hva} for {aar} regnes som ikke sendt, og kan sendes på nytt (ekorn send {aar} {hva}).", hva = hva.navn(), aar)
        };
        std::fs::remove_file(&fil).map_err(|e| tr!("Kunne ikke slette {fil}: {e}", fil = fil.display(), e))?;
        Ok(Kontroll { linjer: vec![linje], avvik: Vec::new(), filer })
    })();
    let logget = match &utfall {
        Ok(k) => crate::logg::foer(rot, "send", Some(aar), &crate::logg::Utfall::Ok, &k.linjer, &k.filer),
        Err(e) => crate::logg::foer(rot, "send", Some(aar), &crate::logg::Utfall::Feil(e), &[], &[]),
    };
    let mut utfall = utfall;
    if let (Err(m), Ok(k)) = (logget, utfall.as_mut()) {
        k.linjer.push(tr!("Merk: {m}", m));
    }
    utfall
}

/// Prøver innloggingen i Maskinporten, uten å sende noe til myndighetene.
pub fn maskinporten_test(klient: &crate::sending::maskinporten::Klientdata, miljo: crate::sending::Miljo, transport: &mut dyn crate::sending::Transport) -> Kontroll {
    use crate::sending::{maskinporten, Klient};
    let mut k = Klient::ny(transport, miljo);
    let utfall = maskinporten::hent_token(&mut k, klient, maskinporten::SCOPE_AKSJONAER, None);
    let mut linjer: Vec<String> = k.journal.iter().map(|j| j.linje()).collect();
    let mut avvik = Vec::new();
    match utfall {
        Ok(_) => linjer.push(tr!("OK: Maskinporten ({miljo}) godtok nøkkelen og klienten, og ga tilgang til aksjonærregisteroppgaven. Ingenting er sendt til myndighetene.", miljo = miljo.navn())),
        Err(f) => avvik.push(f.melding()),
    }
    Kontroll { linjer, avvik, filer: Vec::new() }
}

/// Et forslag til hvor en fil hører hjemme i bilagslista.
#[derive(Debug, Clone)]
pub struct Bilagsforslag {
    pub nr: usize,
    pub gjelder: String,
    pub styrke: crate::bilagsforslag::Styrke,
}

#[derive(Debug, Clone)]
pub struct Bilagsfunn {
    pub fil: std::path::PathBuf,
    pub forslag: Vec<Bilagsforslag>,
    /// Hvorfor det ikke er noe forslag, eller hva eieren bør se etter.
    pub merknad: Option<String>,
}

/// Leser en PDF, eller hver PDF i en mappe, og foreslår hvilken linje uten bilag den
/// dokumenterer. Legger ikke ved noe: det gjør eieren med `legg_ved_bilag`.
pub fn foreslaa_bilag(rot: &Path, aar: i32, sti: &Path) -> Result<Vec<Bilagsfunn>, String> {
    use crate::bilagsforslag::{belop_i, foreslaa, tekst_fra_pdf, Kandidat, Styrke};
    let er_pdf = |p: &Path| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("pdf") || e.eq_ignore_ascii_case("xml"));
    let mut filer: Vec<std::path::PathBuf> = if sti.is_dir() {
        std::fs::read_dir(sti).map_err(|_| tr!("Kunne ikke lese mappa {fil}.", fil = sti.display()))?.flatten().map(|f| f.path()).filter(|p| p.is_file() && er_pdf(p)).collect()
    } else if sti.is_file() {
        vec![sti.to_path_buf()]
    } else {
        return Err(tr!("Fant ikke {fil}.", fil = sti.display()));
    };
    filer.sort();
    if filer.is_empty() {
        return Err(tr!("Fant ingen PDF-er eller elektroniske fakturaer (EHF) i {fil}.", fil = sti.display()));
    }
    let org = org_nummer(rot);
    let bank = veiviser_les(rot, aar)?.bank;
    let rader = bilag(rot, aar)?;
    let ider = crate::veiviser::linje_ider(&bank);
    let kandidater: Vec<Kandidat> = rader
        .iter()
        .filter(|r| r.filer.is_empty())
        .filter_map(|r| {
            let l = &bank[ider.iter().position(|id| *id == r.krav.id)?];
            Some(Kandidat { nr: r.nr, ore: l.belop.abs(), dato: NaiveDate::parse_from_str(&l.dato, "%Y-%m-%d").ok()?, tekst: l.beskrivelse.clone() })
        })
        .collect();
    let kr = |ore: i64| format!("{},{:02}", ore / 100, ore % 100);
    Ok(filer
        .into_iter()
        .map(|fil| {
            let lest = std::fs::read(&fil).map_err(|_| tr!("Fila kunne ikke leses."));
            if let Some(bytes) = lest.as_ref().ok().filter(|b| crate::ehf::er_ehf(b)) {
                return ehf_funn(fil, bytes, &kandidater, &rader, org.as_deref());
            }
            let tekst = match lest.and_then(|b| tekst_fra_pdf(&b)) {
                Ok(t) => t,
                Err(e) => return Bilagsfunn { fil, forslag: Vec::new(), merknad: Some(e) },
            };
            let forslag: Vec<Bilagsforslag> = foreslaa(&tekst, &kandidater).into_iter().filter_map(|f| rader.iter().find(|r| r.nr == f.nr).map(|r| Bilagsforslag { nr: f.nr, gjelder: r.krav.gjelder.clone(), styrke: f.styrke })).collect();
            let merknad = if forslag.is_empty() {
                let mut funnet: Vec<i64> = belop_i(&tekst);
                funnet.sort_unstable();
                funnet.dedup();
                let vist: Vec<String> = funnet.iter().rev().take(5).map(|b| kr(*b)).collect();
                Some(if vist.is_empty() { tr!("Fant ingen beløp i dokumentet.") } else { tr!("Ingen linje uten bilag har et av beløpene i dokumentet: {belop}.", belop = vist.join(", ")) })
            } else if forslag[0].styrke == Styrke::DatoPasserIkke {
                Some(tr!("Beløpet stemmer, men ingen dato i dokumentet ligger inntil 90 dager før betalingen. Et dokument datert etter betalingen dokumenterer den som regel ikke: se selv."))
            } else if forslag.len() > 1 {
                Some(tr!("Beløp i dokumentet passer til flere linjer. Se på datoen og teksten, og velg selv."))
            } else if forslag[0].styrke != Styrke::Sikkert {
                Some(tr!("Beløpet står i dokumentet, men Ekorn er ikke sikker: det kan være en varelinje, en kreditnota, et dokument uten lesbar dato, eller fra en annen enn den som fikk pengene. Kontroller selv."))
            } else {
                None
            };
            Bilagsfunn { fil, forslag, merknad }
        })
        .collect())
}

/// Forslaget for en elektronisk faktura: beløpet og datoene leses rett ut av den.
fn ehf_funn(fil: std::path::PathBuf, bytes: &[u8], kandidater: &[crate::bilagsforslag::Kandidat], rader: &[Bilagsrad], org: Option<&str>) -> Bilagsfunn {
    use crate::bilagsforslag::Styrke;
    let f = match crate::ehf::les(bytes) {
        Ok(f) => f,
        Err(e) => return Bilagsfunn { fil, forslag: Vec::new(), merknad: Some(e) },
    };
    let forslag: Vec<Bilagsforslag> = crate::ehf::foreslaa(&f, kandidater).into_iter().filter_map(|x| rader.iter().find(|r| r.nr == x.nr).map(|r| Bilagsforslag { nr: x.nr, gjelder: r.krav.gjelder.clone(), styrke: x.styrke })).collect();
    let mut merknad = vec![tr!("Elektronisk faktura: {sammendrag}. Den legges ved som den er, i sitt opprinnelige format.", sammendrag = crate::ehf::sammendrag(&f))];
    if let (Some(kjoper), Some(org)) = (f.kjoper_org.as_deref(), org) {
        if kjoper != org {
            merknad.push(tr!("Fakturaen er til organisasjonsnummer {kjoper}, ikke til selskapet ({org}). Er den sendt til feil selskap?", kjoper, org));
        }
    }
    if f.valuta != "NOK" {
        merknad.push(tr!("Fakturaen er i {valuta}. Ekorn sammenligner beløpet med banklinjene i kroner, så se selv etter.", valuta = f.valuta));
    }
    if forslag.is_empty() {
        merknad.push(tr!("Ingen linje uten bilag har beløpet {belop} kr.", belop = format!("{},{:02}", f.ore / 100, f.ore % 100)));
    } else if forslag[0].styrke == Styrke::DatoPasserIkke {
        merknad.push(tr!("Beløpet stemmer, men betalingen ligger ikke innen 90 dager etter fakturadatoen. Se selv."));
    } else if forslag.len() > 1 {
        merknad.push(tr!("Beløpet passer til flere linjer. Se på datoen og teksten, og velg selv."));
    } else if forslag[0].styrke != Styrke::Sikkert {
        merknad.push(tr!("Beløpet og datoen passer, men selgeren eller KID-en står ikke i bankteksten. Kontroller selv."));
    }
    Bilagsfunn { fil, forslag, merknad: Some(merknad.join(" ")) }
}

/// Henter årets transaksjoner fra Folio og legger dem som `<år>/bankeksport.csv`.
/// Med `vis` skrives ingenting: linjene viser hva som ville blitt lagt inn.
/// En bankeksport som finnes fra før overskrives aldri.
pub fn folio_hent(rot: &Path, aar: i32, konto: Option<&str>, vis: bool, noekkel: &str, transport: &mut dyn crate::sending::Transport) -> Result<Kontroll, String> {
    if laas::er_laast(rot, aar) {
        return Err(tr!("{aar} er låst, og får ingen ny bankeksport.", aar));
    }
    if let Some(grunn) = foer_stiftelse(rot, aar) {
        return Err(grunn);
    }
    let maal = rot.join(aar.to_string()).join("bankeksport.csv");
    if !vis && maal.exists() {
        return Err(tr!("{aar}/bankeksport.csv finnes fra før, og Ekorn skriver ikke over den. Skal den byttes, slett eller flytt den først.", aar));
    }
    let f = crate::folio::hent(transport, noekkel, aar, konto)?;
    crate::veiviser::les_bankeksport(&f.csv, aar).map_err(|e| tr!("Transaksjonene fra Folio kan ikke brukes som bankeksport for {aar}. {e} Ingenting er skrevet.", aar, e))?;
    let mut linjer = f.linjer;
    let mut filer = Vec::new();
    if vis {
        linjer.push(tr!("Ingenting er skrevet. Dette ville blitt lagt inn:"));
        linjer.extend(f.csv.lines().map(|l| format!("  {l}")));
    } else {
        trygt::lag_mappe(rot, aar.to_string()).map_err(|e| tr!("Kunne ikke lage mappa {fil}: {e}", fil = aar, e))?;
        trygt::skriv(rot, &maal, &f.csv).map_err(|e| tr!("Kunne ikke skrive {fil}: {e}", fil = format!("{aar}/bankeksport.csv"), e))?;
        linjer.push(tr!("Lagt i {aar}/bankeksport.csv. Neste steg: før året (ekorn foer {aar}).", aar));
        filer.push(maal);
    }
    // Et avvik mot saldoen skal ikke kunne overses.
    let merke = tr!("AVVIK");
    let avvik: Vec<String> = linjer.iter().filter(|l| l.starts_with("AVVIK") || l.starts_with(&merke)).cloned().collect();
    Ok(Kontroll { linjer, avvik, filer })
}
