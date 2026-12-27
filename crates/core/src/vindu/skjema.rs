//! Selskapet i et skjema: feltene, hvordan de leses, summen av åpningsbalansen, søket i
//! Brønnøysundregistrene, årsregnskapet derfra og lagringen. Kjernen (`crate::skjema`)
//! sjekker feltene og skriver `selskap.yaml` fra malen.
//!
//! Det som må til for å lagre, er selskapet og aksjonærene. En åpningsbalanse som ikke går
//! opp, står ved åpningsbalansen og stopper ikke lagringen: ingen år føres før den går opp,
//! og skjemaet kan åpnes igjen til den gjør det.

use std::path::Path;

use crate::brreg;
use crate::regnskap::kr;
use crate::skjema::{self, Aksjonaer, Eierpost, Skjema};
use crate::{mapper, tr};

/// Et felt i skjemaet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Felt {
    /// Navnet i `Skjema`, og i feilene fra [`les`].
    pub id: &'static str,
    pub ledetekst: String,
    /// `tekst`, `tall`, `epost` eller `hemmelig` (fødselsnummeret: vises ikke mens det skrives).
    pub slag: &'static str,
}

/// En gruppe felt med overskrift og forklaring. Gruppen `aksjonaerer` har ingen felt selv:
/// aksjonærene er en liste, hver med [`aksjonaerfelt`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gruppe {
    pub id: &'static str,
    pub tittel: String,
    pub beskrivelse: String,
    pub felt: Vec<Felt>,
}

fn felt(id: &'static str, ledetekst: String, slag: &'static str) -> Felt {
    Felt { id, ledetekst, slag }
}

/// Gruppene i skjemaet, i rekkefølge: selskapet, aksjonærene og åpningsbalansen.
pub fn grupper() -> Vec<Gruppe> {
    vec![
        Gruppe {
            id: "selskap",
            tittel: tr!("Selskapet"),
            beskrivelse: tr!("Slik det står i Brønnøysundregistrene (brreg.no)."),
            felt: vec![
                felt("navn", tr!("Navn, for eksempel Fjellbekk Invest AS"), "tekst"),
                felt("org_nummer", tr!("Organisasjonsnummer (9 siffer)"), "tall"),
                felt("stiftelsesdato", tr!("Stiftelsesdato (DD.MM.ÅÅÅÅ)"), "tekst"),
                felt("aksjekapital", tr!("Aksjekapital i kroner"), "tall"),
                felt("antall_aksjer", tr!("Antall aksjer i selskapet"), "tall"),
                felt("adresse", tr!("Forretningsadresse"), "tekst"),
                felt("leder", tr!("Daglig leder og styreleder"), "tekst"),
                felt("epost", tr!("E-post"), "epost"),
            ],
        },
        Gruppe {
            id: "aksjonaerer",
            tittel: tr!("Aksjonærer"),
            beskrivelse: tr!("De som eier aksjene i selskapet per 31.12. Aksjene deres skal gå opp i antallet over. Fødselsnumrene lagres bare på denne maskinen, og brukes i aksjonærregisteroppgaven. Aksjene føres som ordinære aksjer."),
            felt: Vec::new(),
        },
        Gruppe {
            id: "balanse",
            tittel: tr!("Åpningsbalansen"),
            beskrivelse: tr!("Tallene fra balansen i siste innsendte årsregnskap, altså per 31.12 året før det første året du fører i Ekorn. Årsregnskapet er offentlig hos Brønnøysundregistrene, så tallene kan hentes derfra, eller du kan spørre regnskapsføreren som sendte det inn. Ble selskapet stiftet i det første året, står bare aksjekapitalen her, som bankinnskudd. Tomt er 0. Har du ikke tallene nå, kan du lagre likevel og fylle dem inn senere."),
            felt: vec![
                felt("bankinnskudd", tr!("Bankinnskudd"), "tall"),
                felt("utsatt_skattefordel", tr!("Utsatt skattefordel (tomt hvis ingen)"), "tall"),
                felt("overkursfond", tr!("Overkurs, skutt inn utover aksjekapitalen (tomt hvis ingen)"), "tall"),
                felt("innbetalt_overkurs", tr!("Overkurs aksjonærene har betalt inn i alt (post 6 i aksjonærregisteroppgaven for i fjor)"), "tall"),
                felt("annen_egenkapital", tr!("Annen egenkapital (minus ved underskudd)"), "tall"),
                felt("laan_fra_aksjonaer", tr!("Lån fra aksjonærene til selskapet, til sammen"), "tall"),
                felt("andre_langsiktige_laan", tr!("Lån fra et annet selskap, med renter lagt til"), "tall"),
                felt("laangiver", tr!("Selskapet som har lånt selskapet pengene (tomt hvis ingen)"), "tekst"),
                felt("laangiver_org_nummer", tr!("Organisasjonsnummeret til långiveren"), "tekst"),
                felt("gjeld_til_kredittinstitusjoner", tr!("Lån i banken (gjeld til kredittinstitusjoner)"), "tall"),
                felt("paaloepte_renter", tr!("Påløpte, ikke forfalte renter på lånet i banken"), "tall"),
                felt("avsatt_utbytte", tr!("Avsatt utbytte, ikke utbetalt"), "tall"),
                felt("betalbar_skatt", tr!("Betalbar skatt for året før"), "tall"),
                felt("leverandoergjeld", tr!("Ubetalte regninger fra året før"), "tall"),
            ],
        },
    ]
}

/// Feltene for én aksjonær. Feilene har id-ene `aksjonaer.<nr>.<felt>`, med nr fra 0.
pub fn aksjonaerfelt() -> Vec<Felt> {
    vec![felt("navn", tr!("Navn"), "tekst"), felt("fodselsnummer", tr!("Fødselsnummer (11 siffer)"), "hemmelig"), felt("antall_aksjer", tr!("Antall aksjer"), "tall")]
}

/// Ledeteksten til fødselsnummeret når det er lagret fra før: det vises ikke igjen.
pub fn fnr_lagret() -> String {
    tr!("Fødselsnummer (lagret: la feltet stå tomt for å beholde det)")
}

/// Feltene for én eierpost. Feilene har id-ene med `eierpost.` foran.
pub fn postfelt() -> Vec<Felt> {
    vec![
        felt("selskap", tr!("Selskapet aksjene er i"), "tekst"),
        felt("org_nummer", tr!("Organisasjonsnummeret til selskapet"), "tall"),
        felt("eierandel_prosent", tr!("Eierandel i prosent"), "tekst"),
        felt("kostpris", tr!("Kostpris i kroner"), "tall"),
        felt("nedskrevet", tr!("Skrevet ned i balansen før det første året i Ekorn, i kroner (tomt hvis aksjene sto til kostpris)"), "tall"),
        felt("kjopt_aar", tr!("Kjøpsår (tomt hvis kjøpt før det første året i Ekorn)"), "tall"),
        felt("solgt_aar", tr!("Salgsår (tomt så lenge selskapet eier aksjene)"), "tall"),
    ]
}

/// Resten av teksten i skjemaet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tekster {
    pub tittel: String,
    pub finn_tittel: String,
    pub finn_beskrivelse: String,
    pub sokefelt: String,
    pub sok: String,
    pub velg: String,
    pub ny_aksjonaer: String,
    pub fjern: String,
    pub hent_regnskap: String,
    pub hent_regnskap_hjelp: String,
    pub poster_tittel: String,
    pub poster_beskrivelse: String,
    pub ny_post: String,
    pub lagre: String,
    pub avbryt: String,
    pub bare_malen: String,
    /// Spørsmålet når skjemaet lukkes med noe som ikke er lagret.
    pub forkast_tittel: String,
    pub forkast: String,
    pub fortsett: String,
}

pub fn tekster() -> Tekster {
    Tekster {
        tittel: tr!("Fyll inn selskapet"),
        finn_tittel: tr!("Finn selskapet"),
        finn_beskrivelse: tr!("Søk i Brønnøysundregistrene, så fylles navn, nummer, adresse, stiftelsesdato, aksjekapital og leder inn for deg. Søket sender bare det du skriver i søkefeltet. Ingenting annet forlater maskinen."),
        sokefelt: tr!("Navn eller organisasjonsnummer"),
        sok: tr!("Søk"),
        velg: tr!("Velg"),
        ny_aksjonaer: tr!("Legg til en aksjonær …"),
        fjern: tr!("Fjern"),
        hent_regnskap: tr!("Hent fra siste innsendte årsregnskap"),
        hent_regnskap_hjelp: tr!("Henter balansen fra Regnskapsregisteret i Brønnøysund. Bare organisasjonsnummeret sendes."),
        poster_tittel: tr!("Aksjer selskapet eier"),
        poster_beskrivelse: tr!("Aksjer i andre selskaper, til det de kostet. Kjøpt før det første året du fører i Ekorn? La kjøpsåret stå tomt: da hører aksjene med i åpningsbalansen over. Kjøpt senere? Skriv kjøpsåret, så kommer kjøpet fra fila fra banken."),
        ny_post: tr!("Legg til aksjer …"),
        lagre: tr!("Lagre selskapet"),
        avbryt: tr!("Avbryt"),
        bare_malen: tr!("Heller fylle inn fila selv? Lag bare malen"),
        forkast_tittel: tr!("Forkast det du har skrevet?"),
        forkast: tr!("Forkast"),
        fortsett: tr!("Fortsett å skrive"),
    }
}

/// Overskriften over aksjonær nummer `nr` (fra 1).
pub fn aksjonaer_tittel(nr: usize) -> String {
    tr!("Aksjonær {nr}", nr)
}

/// Overskriften over eierpost nummer `nr` (fra 1).
pub fn post_tittel(nr: usize) -> String {
    tr!("Aksjer {nr}", nr)
}

/// Når selskap.yaml allerede har selskapets egne opplysninger: da åpnes ikke skjemaet.
pub fn allerede_fylt() -> String {
    tr!("selskap.yaml har allerede selskapets egne opplysninger. Rett dem i fila.")
}

/// Et tall i kroner, med mellomrom og «kr» tillatt. Tomt er 0.
pub fn kroner(tekst: &str) -> Option<i64> {
    let t: String = tekst.chars().filter(|c| !c.is_whitespace() && *c != '\u{a0}').collect();
    let t = t.trim_end_matches("kr").trim_end_matches(",-");
    if t.is_empty() {
        return Some(0);
    }
    t.replace('−', "-").parse().ok()
}

/// Et felt slik det leses: id → tekst, og det som mangler er tomt.
pub type Leser<'a> = &'a dyn Fn(&str) -> String;

/// Skjemaet slik feltene står, og feltene der teksten ikke er et tall. En eierpost der alle
/// feltene er tomme, er ikke med. Kjernens egne krav sjekkes av [`feil`].
pub fn les(verdi: Leser, aksjonaerer: &[Leser], poster: &[Leser]) -> (Skjema, Vec<(String, String)>) {
    let mut feil: Vec<(String, String)> = Vec::new();
    let mut tall = |tekst: String, id: String| {
        kroner(&tekst).unwrap_or_else(|| {
            feil.push((id, tr!("«{tekst}» er ikke et tall. Skriv beløpet i hele kroner, for eksempel 30 000.", tekst)));
            0
        })
    };
    let mut s = Skjema {
        navn: verdi("navn"),
        org_nummer: verdi("org_nummer").replace(' ', ""),
        leder: verdi("leder"),
        adresse: verdi("adresse"),
        epost: verdi("epost").trim().into(),
        stiftelsesdato: verdi("stiftelsesdato"),
        aksjekapital: tall(verdi("aksjekapital"), "aksjekapital".into()),
        antall_aksjer: tall(verdi("antall_aksjer"), "antall_aksjer".into()),
        aksjonaerer: Vec::new(),
        bankinnskudd: tall(verdi("bankinnskudd"), "bankinnskudd".into()),
        utsatt_skattefordel: tall(verdi("utsatt_skattefordel"), "utsatt_skattefordel".into()),
        overkursfond: tall(verdi("overkursfond"), "overkursfond".into()),
        innbetalt_overkurs: tall(verdi("innbetalt_overkurs"), "innbetalt_overkurs".into()),
        annen_egenkapital: tall(verdi("annen_egenkapital"), "annen_egenkapital".into()),
        laan_fra_aksjonaer: tall(verdi("laan_fra_aksjonaer"), "laan_fra_aksjonaer".into()),
        andre_langsiktige_laan: tall(verdi("andre_langsiktige_laan"), "andre_langsiktige_laan".into()),
        laangiver: verdi("laangiver").trim().into(),
        laangiver_org_nummer: verdi("laangiver_org_nummer").replace(' ', ""),
        gjeld_til_kredittinstitusjoner: tall(verdi("gjeld_til_kredittinstitusjoner"), "gjeld_til_kredittinstitusjoner".into()),
        paaloepte_renter: tall(verdi("paaloepte_renter"), "paaloepte_renter".into()),
        avsatt_utbytte: tall(verdi("avsatt_utbytte"), "avsatt_utbytte".into()),
        betalbar_skatt: tall(verdi("betalbar_skatt"), "betalbar_skatt".into()),
        leverandoergjeld: tall(verdi("leverandoergjeld"), "leverandoergjeld".into()),
        eierposter: Vec::new(),
        // Leses fra fila, ikke fra feltene: `skjema::fyll_fra_fil`.
        hos_megler: 0,
        til_gode: 0,
        salgssum: 0,
        utlaan: 0,
    };
    for (i, a) in aksjonaerer.iter().enumerate() {
        let antall_aksjer = tall(a("antall_aksjer"), format!("aksjonaer.{i}.antall_aksjer"));
        s.aksjonaerer.push(Aksjonaer { navn: a("navn"), fodselsnummer: a("fodselsnummer").replace(' ', ""), antall_aksjer });
    }
    let mut postfeil = Vec::new();
    for p in poster {
        if postfelt().iter().all(|f| p(f.id).trim().is_empty()) {
            continue;
        }
        let mut aarstall = |id: &str, melding: String| {
            let aar = p(id).trim().parse().ok();
            if aar.is_none() && !p(id).trim().is_empty() {
                postfeil.push((format!("eierpost.{id}"), melding));
            }
            aar
        };
        let kjopt_aar = aarstall("kjopt_aar", tr!("Kjøpsåret skal være et årstall, for eksempel 2025, eller tomt."));
        let solgt_aar = aarstall("solgt_aar", tr!("Salgsåret skal være et årstall, for eksempel 2025, eller tomt."));
        let kostpris = tall(p("kostpris"), "eierpost.kostpris".into());
        let nedskrevet = tall(p("nedskrevet"), "eierpost.nedskrevet".into());
        s.eierposter.push(Eierpost { selskap: p("selskap"), org_nummer: p("org_nummer").replace(' ', ""), eierandel_prosent: p("eierandel_prosent"), kostpris, nedskrevet, kjopt_aar, solgt_aar });
    }
    feil.extend(postfeil);
    (s, feil)
}

/// Alle feilene som stopper lagringen: tallene som ikke er tall, og kjernens krav. Tom når
/// skjemaet kan lagres. Et fødselsnummer som står tomt for en aksjonær som er lagret fra før,
/// er det som står i fila.
pub fn feil(rot: &Path, verdi: Leser, aksjonaerer: &[Leser], poster: &[Leser]) -> (Skjema, Vec<(String, String)>) {
    let (mut s, mut feil) = les(verdi, aksjonaerer, poster);
    skjema::fyll_fra_fil(rot, &mut s);
    feil.extend(skjema::feil(&s));
    (s, feil)
}

/// Gruppen en feil står ved: `selskap`, `aksjonaerer`, `aksjonaer.<nr>`, `balanse` eller
/// `eierposter`.
pub fn gruppe(id: &str) -> String {
    if let Some(rest) = id.strip_prefix("aksjonaer.") {
        return format!("aksjonaer.{}", rest.split('.').next().unwrap_or_default());
    }
    if id.starts_with("eierpost.") {
        return "eierposter".into();
    }
    match id {
        "aksjonaerer" => "aksjonaerer".into(),
        _ if grupper().iter().any(|g| g.id == "balanse" && g.felt.iter().any(|f| f.id == id)) => "balanse".into(),
        _ => "selskap".into(),
    }
}

/// Meldingene som står ved gruppen, hver én gang.
pub fn ved_gruppen(feil: &[(String, String)], gruppe_id: &str) -> Vec<String> {
    let mut ut: Vec<String> = Vec::new();
    for (id, m) in feil {
        if gruppe(id) == gruppe_id && !ut.contains(m) {
            ut.push(m.clone());
        }
    }
    ut
}

/// Linja over skjemaet når noe stopper lagringen. Hva som er feil, står ved feltene.
pub fn feilmelding(feil: &[(String, String)]) -> Option<String> {
    (!feil.is_empty()).then(|| tr!("Ingenting er lagret ennå. Rett feltene som er merket."))
}

/// Summen av åpningsbalansen, mens det skrives: (teksten, om den går opp). Går den ikke opp,
/// står det kort, ved feltene.
pub fn balanse(s: &Skjema) -> (String, bool) {
    let (eiendeler, ek_gjeld) = skjema::aapning_sider(s);
    let (mut tekst, gaar_opp) = match skjema::aapning_avvik(s) {
        None => (tr!("Eiendeler {e} = egenkapital og gjeld {g}. Balansen går opp.", e = kr(eiendeler), g = kr(ek_gjeld)), true),
        Some(m) => (m, false),
    };
    // Det som står hos megler, har ikke et felt i skjemaet: si at det er regnet med.
    if s.hos_megler != 0 {
        tekst = format!("{tekst} {}", tr!("Eiendelene har med {belop} hos megler, slik det står i selskap.yaml.", belop = kr(s.hos_megler)));
    }
    if s.til_gode != 0 {
        tekst = format!("{tekst} {}", tr!("Eiendelene har med {belop} i utbytte til gode, slik det står i selskap.yaml.", belop = kr(s.til_gode)));
    }
    if s.salgssum != 0 {
        tekst = format!("{tekst} {}", tr!("Eiendelene har med {belop} i salgssum til gode for solgte aksjer, slik det står i selskap.yaml.", belop = kr(s.salgssum)));
    }
    if s.utlaan != 0 {
        tekst = format!("{tekst} {}", tr!("Eiendelene har med {belop} i lån til andre selskaper, slik det står i selskap.yaml.", belop = kr(s.utlaan)));
    }
    (tekst, gaar_opp)
}

/// Lagrer selskapet: skriver selskap.yaml fra malen og husker mappa.
pub fn lagre(rot: &Path, s: &Skjema) -> Result<String, String> {
    ny_mappe(rot)?;
    let r = skjema::skriv(rot, s).map(|k| k.linjer.join("\n"));
    if r.is_ok() {
        mapper::husk(rot);
    }
    r
}

/// Mappa til selskapet lages først når noe skal ligge i den.
pub(super) fn ny_mappe(rot: &Path) -> Result<(), String> {
    std::fs::create_dir_all(rot).map_err(|e| format!("{}: {e}", rot.display()))
}

/// Det som er lagret fra før, når skjemaet åpnes igjen for å gjøre åpningsbalansen ferdig.
/// Fødselsnumrene er ikke med.
pub fn lagret(rot: &Path) -> Option<Skjema> {
    skjema::kan_fylles(rot).then(|| skjema::les_fil(rot)).flatten()
}

/// Feltene i gruppene slik de står i skjemaet: (id, tekst). 0 er tomt.
pub fn feltverdier(s: &Skjema) -> Vec<(&'static str, String)> {
    let tall = |n: i64| if n == 0 { String::new() } else { n.to_string() };
    vec![
        ("navn", s.navn.clone()),
        ("org_nummer", s.org_nummer.clone()),
        ("stiftelsesdato", s.stiftelsesdato.clone()),
        ("aksjekapital", tall(s.aksjekapital)),
        ("antall_aksjer", tall(s.antall_aksjer)),
        ("adresse", s.adresse.clone()),
        ("leder", s.leder.clone()),
        ("epost", s.epost.clone()),
        ("bankinnskudd", tall(s.bankinnskudd)),
        ("utsatt_skattefordel", tall(s.utsatt_skattefordel)),
        ("overkursfond", tall(s.overkursfond)),
        ("innbetalt_overkurs", tall(s.innbetalt_overkurs)),
        ("annen_egenkapital", tall(s.annen_egenkapital)),
        ("laan_fra_aksjonaer", tall(s.laan_fra_aksjonaer)),
        ("andre_langsiktige_laan", tall(s.andre_langsiktige_laan)),
        ("laangiver", s.laangiver.clone()),
        ("laangiver_org_nummer", s.laangiver_org_nummer.clone()),
        ("gjeld_til_kredittinstitusjoner", tall(s.gjeld_til_kredittinstitusjoner)),
        ("paaloepte_renter", tall(s.paaloepte_renter)),
        ("avsatt_utbytte", tall(s.avsatt_utbytte)),
        ("betalbar_skatt", tall(s.betalbar_skatt)),
        ("leverandoergjeld", tall(s.leverandoergjeld)),
    ]
}

/// Feltene for en aksjonær: (id, tekst). Fødselsnummeret er alltid tomt.
pub fn aksjonaer_verdier(a: &Aksjonaer) -> Vec<(&'static str, String)> {
    vec![("navn", a.navn.clone()), ("fodselsnummer", String::new()), ("antall_aksjer", a.antall_aksjer.to_string())]
}

/// Feltene for en eierpost: (id, tekst).
pub fn post_verdier(p: &Eierpost) -> Vec<(&'static str, String)> {
    let aar = |a: Option<i32>| a.map(|a| a.to_string()).unwrap_or_default();
    vec![("selskap", p.selskap.clone()), ("org_nummer", p.org_nummer.clone()), ("eierandel_prosent", p.eierandel_prosent.clone()), ("kostpris", p.kostpris.to_string()), ("nedskrevet", if p.nedskrevet == 0 { String::new() } else { p.nedskrevet.to_string() }), ("kjopt_aar", aar(p.kjopt_aar)), ("solgt_aar", aar(p.solgt_aar))]
}

/// Et treff i søket, slik det vises.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Treff {
    pub org_nummer: String,
    pub navn: String,
    pub under: String,
}

/// Linja mens det søkes.
pub fn soeker() -> String {
    tr!("Søker i Brønnøysundregistrene …")
}

/// Linja mens ett selskap hentes.
pub fn henter(navn: &str) -> String {
    tr!("Henter {navn} …", navn)
}

/// Når søket stoppet uten svar.
pub fn stoppet() -> String {
    tr!("Søket stoppet uventet. Prøv igjen.")
}

/// Søker i Enhetsregisteret. Sjekkes før noe sendes: et fødselsnummer går aldri ut.
/// Dette går ut av maskinen, men bare teksten i søkefeltet.
pub fn sok(tekst: &str) -> Result<(String, Vec<Treff>), String> {
    brreg::tolk_sporsmaal(tekst)?;
    let (treff, i_alt) = brreg::sok(tekst)?;
    Ok(treffstatus(treff, i_alt))
}

/// Sjekker søket uten å sende noe: `Err` når teksten ikke kan søkes på (som et fødselsnummer).
pub fn kan_soekes(tekst: &str) -> Result<(), String> {
    brreg::tolk_sporsmaal(tekst).map(|_| ())
}

/// Linja over treffene, og treffene.
pub fn treffstatus(treff: Vec<brreg::Treff>, i_alt: u64) -> (String, Vec<Treff>) {
    // Tusener med mellomrom: 51 246.
    let tall = |n: u64| kr(n as i64 * 100).trim_end_matches(" kr").trim_end_matches(",00").to_string();
    let status = match (treff.len() as u64, i_alt) {
        (0, _) => tr!("Ingen treff. Prøv færre ord, eller organisasjonsnummeret."),
        (1, 1) => tr!("Ett treff. Velg det, så fylles feltene under inn."),
        (n, alle) if n == alle => tr!("{n} treff. Velg selskapet ditt, så fylles feltene under inn.", n),
        (n, alle) => tr!("Viser {n} av {alle} treff. Finner du ikke selskapet, skriv mer av navnet eller organisasjonsnummeret.", n, alle = tall(alle)),
    };
    let treff = treff
        .into_iter()
        .map(|t| Treff {
            under: match &t.merknad {
                Some(m) => format!("{} · {m}", brreg::linje(&t)),
                None => brreg::linje(&t),
            },
            org_nummer: t.org_nummer,
            navn: t.navn,
        })
        .collect();
    (status, treff)
}

/// Fyller skjemaet med det Enhetsregisteret vet: feltene som endres (id, ny verdi), og
/// linja under søket med om noe må ses over.
pub fn fyll(s: &mut Skjema, e: &brreg::Enhet) -> (Vec<(&'static str, String)>, String, bool) {
    let merknader = brreg::fyll(s, e);
    let mut endret = vec![("navn", s.navn.clone()), ("org_nummer", s.org_nummer.clone())];
    if !e.adresse.is_empty() {
        endret.push(("adresse", s.adresse.clone()));
    }
    if e.stiftelsesdato.is_some() {
        endret.push(("stiftelsesdato", s.stiftelsesdato.clone()));
    }
    if e.aksjekapital.is_some() {
        endret.push(("aksjekapital", s.aksjekapital.to_string()));
    }
    if e.antall_aksjer.is_some() {
        endret.push(("antall_aksjer", s.antall_aksjer.to_string()));
    }
    if e.leder.is_some() {
        endret.push(("leder", s.leder.clone()));
    }
    let fylt = tr!("Fylt inn fra Brønnøysundregistrene. Se over feltene, og fyll inn resten selv: e-post, aksjonærene og åpningsbalansen. Åpningsbalansen kan hentes fra det siste årsregnskapet.");
    if merknader.is_empty() {
        (endret, fylt, false)
    } else {
        (endret, format!("{}\n{fylt}", merknader.join(" ")), true)
    }
}

/// Linja mens årsregnskapet hentes.
pub fn henter_regnskap() -> String {
    tr!("Henter årsregnskapet fra Regnskapsregisteret …")
}

/// Henter det siste innsendte årsregnskapet. Bare organisasjonsnummeret går ut av maskinen.
pub fn hent_regnskap(org_nummer: &str) -> Result<brreg::Aarsregnskap, String> {
    brreg::hent_regnskap(&org_nummer.replace(' ', ""))
}

/// Det årsregnskapet fylte inn i åpningsbalansen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FraRegnskap {
    /// Feltene som er endret: (id, ny verdi).
    pub endret: Vec<(&'static str, String)>,
    /// Hvilket årsregnskap tallene er fra, og hvilket år de gjelder som åpningsbalanse.
    pub linje: String,
    /// Det årsregnskapet ikke kan fordele på feltene: sjekkes mot årsregnskapet, eller med
    /// regnskapsføreren.
    pub sjekk: Vec<String>,
}

/// Fyller åpningsbalansen med det som kan settes rett inn fra årsregnskapet: bankinnskuddet,
/// annen egenkapital, og gjelden når det ikke er noen. Det som må fordeles (gjelden på feltene,
/// aksjene på eierpostene) gjettes ikke: det står i `sjekk`.
pub fn fyll_regnskap(s: &mut Skjema, r: &brreg::Aarsregnskap) -> FraRegnskap {
    let k = |v: i64| kr(v * 100);
    let mut endret = Vec::new();
    let mut sjekk = Vec::new();
    if let Some(b) = r.bank {
        s.bankinnskudd = b;
        endret.push(("bankinnskudd", b.to_string()));
    }
    // Aksjekapitalen er innskutt egenkapital uten overkurs. Står den alt, rører den ikke, og
    // resten er overkurs.
    let gammel_overkurs = std::mem::take(&mut s.overkursfond);
    match r.innskutt_ek {
        Some(inn) if s.aksjekapital == 0 => {
            s.aksjekapital = inn;
            endret.push(("aksjekapital", inn.to_string()));
            sjekk.push(tr!("Aksjekapitalen er satt til innskutt egenkapital, {inn}. Har selskapet overkursfond, er aksjekapitalen mindre: se Enhetsregisteret.", inn = k(inn)));
        }
        Some(inn) if inn > s.aksjekapital => {
            s.overkursfond = inn - s.aksjekapital;
            sjekk.push(tr!("Innskutt egenkapital er {inn} og aksjekapitalen er {ak}, så {f} er satt inn som overkurs. Se i balansen at beløpet står på linja for overkurs, og ikke som annen innskutt egenkapital: det siste fører ikke Ekorn.", inn = k(inn), ak = k(s.aksjekapital), f = k(s.overkursfond)));
        }
        Some(inn) if inn < s.aksjekapital => sjekk.push(tr!("Innskutt egenkapital er {inn}, men aksjekapitalen er {ak}. Se etter i årsregnskapet og i Enhetsregisteret hva som er riktig, eller spør regnskapsføreren.", inn = k(inn), ak = k(s.aksjekapital))),
        Some(_) => {}
        None => s.overkursfond = gammel_overkurs,
    }
    if s.overkursfond != gammel_overkurs {
        endret.push(("overkursfond", s.overkursfond.to_string()));
    }
    let annen = r.opptjent_ek.or_else(|| Some(r.sum_ek? - r.innskutt_ek?));
    if let Some(a) = annen {
        s.annen_egenkapital = a;
        endret.push(("annen_egenkapital", a.to_string()));
    }
    let gjeld = r.sum_gjeld.or_else(|| match (r.kortsiktig_gjeld, r.langsiktig_gjeld) {
        (None, None) => None,
        (kort, lang) => Some(kort.unwrap_or(0) + lang.unwrap_or(0)),
    });
    match gjeld {
        Some(0) => {
            for id in ["laan_fra_aksjonaer", "andre_langsiktige_laan", "gjeld_til_kredittinstitusjoner", "paaloepte_renter", "avsatt_utbytte", "betalbar_skatt", "leverandoergjeld"] {
                endret.push((id, "0".to_string()));
            }
            (s.laan_fra_aksjonaer, s.andre_langsiktige_laan, s.gjeld_til_kredittinstitusjoner, s.paaloepte_renter, s.avsatt_utbytte, s.betalbar_skatt, s.leverandoergjeld) = (0, 0, 0, 0, 0, 0, 0);
        }
        Some(g) => sjekk.push(tr!("Gjelden var {g}: kortsiktig {kort} og langsiktig {lang}. Årsregnskapet sier ikke hvor mye som er lån fra aksjonærene, lån fra et annet selskap, lån i banken, avsatt utbytte, betalbar skatt eller ubetalte regninger. Fordel den på feltene etter notene i årsregnskapet, eller spør regnskapsføreren.", g = k(g), kort = k(r.kortsiktig_gjeld.unwrap_or(0)), lang = k(r.langsiktig_gjeld.unwrap_or(0)))),
        None => sjekk.push(tr!("Årsregnskapet har ikke gjelden. Fyll den inn fra årsregnskapet, eller spør regnskapsføreren.")),
    }
    // Aksjene i andre selskaper står som én sum: hvilke selskaper det er, står i notene.
    // Balansen viser kostprisen minus det aksjene er skrevet ned med.
    let poster: i64 = s.eierposter.iter().filter(|p| p.kjopt_aar.is_none()).map(|p| p.kostpris - p.nedskrevet).sum();
    match r.anleggsmidler.unwrap_or(0) {
        0 => {}
        a if s.eierposter.is_empty() => sjekk.push(tr!("Selskapet hadde anleggsmidler for {a}, trolig aksjer i andre selskaper. Legg dem inn under «Aksjer selskapet eier», én post per selskap med kostprisen. Hvilke selskaper det er, står i notene til årsregnskapet.", a = k(a))),
        a if a != poster + s.utsatt_skattefordel => sjekk.push(tr!("Aksjene under «Aksjer selskapet eier» er til sammen {p}, men anleggsmidlene i årsregnskapet var {a}. Se over kostprisene og kjøpsårene. Sto aksjene til mindre enn de kostet, er de skrevet ned: skriv beløpet under «Skrevet ned». Står det utsatt skattefordel i balansen, hører den også til anleggsmidlene: skriv den i feltet for det.", p = k(poster + s.utsatt_skattefordel), a = k(a))),
        _ => {}
    }
    if let Some(i) = r.investeringer.filter(|i| *i != 0) {
        sjekk.push(tr!("Selskapet hadde kortsiktige investeringer for {i}, for eksempel fond eller aksjer som omløpsmidler. Ekorn fører aksjer som anleggsmidler til kostpris: avklar med regnskapsføreren.", i = k(i)));
    }
    let andre = r.sum_eiendeler.unwrap_or(0) - r.bank.unwrap_or(0) - r.anleggsmidler.unwrap_or(0) - r.investeringer.unwrap_or(0);
    if andre > 0 {
        sjekk.push(tr!("Selskapet hadde andre eiendeler for {andre}, for eksempel fordringer. Det er utenfor det Ekorn fører: avklar med regnskapsføreren.", andre = k(andre)));
    }
    let dato = chrono::NaiveDate::parse_from_str(&r.til_dato, "%Y-%m-%d").map(|d| d.format("%d.%m.%Y").to_string()).unwrap_or_else(|_| r.til_dato.clone());
    let mut linje = tr!("Hentet fra årsregnskapet for {aar} i Regnskapsregisteret: balansen per {dato}. Det er åpningsbalansen når {neste} er det første året du fører i Ekorn.", aar = r.aar, dato, neste = r.aar + 1);
    if !r.til_dato.ends_with("-12-31") {
        linje.push(' ');
        linje.push_str(&tr!("Regnskapsåret slutter ikke 31.12. Avklar åpningsbalansen med regnskapsføreren."));
    }
    FraRegnskap { endret, linje, sjekk }
}

#[cfg(test)]
mod tester {
    use super::*;

    #[test]
    fn kroner_tar_mellomrom_og_kr() {
        assert_eq!(kroner("30 000"), Some(30_000));
        assert_eq!(kroner("30\u{a0}000 kr"), Some(30_000));
        assert_eq!(kroner("−500"), Some(-500));
        assert_eq!(kroner(""), Some(0));
        assert_eq!(kroner("tretti"), None);
    }

    #[test]
    fn et_felt_som_ikke_er_et_tall_sies_ved_feltet() {
        let verdi = |id: &str| if id == "aksjekapital" { "tretti".into() } else { String::new() };
        let aksjonaer = |id: &str| if id == "antall_aksjer" { "mange".into() } else { String::new() };
        let post = |id: &str| if id == "kjopt_aar" { "i fjor".into() } else { String::new() };
        let (_, feil) = les(&verdi, &[&aksjonaer], &[&post]);
        let ider: Vec<&str> = feil.iter().map(|(id, _)| id.as_str()).collect();
        assert_eq!(ider, ["aksjekapital", "aksjonaer.0.antall_aksjer", "eierpost.kjopt_aar"]);
        assert_eq!(gruppe(ider[1]), "aksjonaer.0");
        assert_eq!(gruppe("bankinnskudd"), "balanse");
        assert_eq!(gruppe("eierpost.kostpris"), "eierposter");
        assert_eq!(ved_gruppen(&feil, "selskap").len(), 1);
        // Linja over skjemaet er én linje: hva som er feil, står ved feltene.
        let m = feilmelding(&feil).unwrap();
        assert!(!m.contains('\n') && !m.contains("tretti"), "{m}");
    }

    #[test]
    fn en_tom_eierpost_er_ikke_med() {
        let tom = |_: &str| String::new();
        let (s, feil) = les(&tom, &[], &[&tom]);
        assert!(s.eierposter.is_empty() && feil.is_empty());
    }

    #[test]
    fn balansen_gaar_opp_naar_sidene_er_like() {
        let verdi = |id: &str| match id {
            "aksjekapital" | "bankinnskudd" => "30 000".into(),
            _ => String::new(),
        };
        let (s, _) = les(&verdi, &[], &[]);
        assert!(balanse(&s).1);
        let (s, _) = les(&|id: &str| if id == "aksjekapital" { "30 000".into() } else { String::new() }, &[], &[]);
        let (tekst, opp) = balanse(&s);
        assert!(!opp && tekst.contains("0 kr") && tekst.contains("30 000 kr"), "{tekst}");
    }
}
