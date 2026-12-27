//! Selskapsskjemaet: opplysningene i `selskap.yaml`, fylt inn i vinduet i stedet for i et
//! tekstprogram. Skjemaet fyller malen fra `ekorn start`, så forklaringene står igjen i fila,
//! og sjekker org.nr., fødselsnummer, dato og åpningsbalanse før noe skrives.
//!
//! Skjemaet brukes når `selskap.yaml` ikke finnes, fortsatt har eksempeldataene, eller er
//! skrevet av skjemaet med en åpningsbalanse som ikke går opp ennå: da åpnes det igjen med
//! det som står, så eieren kan gjøre den ferdig. Ellers skrives en fil med selskapets egne
//! opplysninger aldri over herfra: den rettes i fila.

use std::path::Path;

use chrono::NaiveDate;

use crate::kjerne::{self, Kontroll, EKSEMPEL_ORGNR};
use crate::regnskap::kr;
use crate::sprak::{self, Sprak};
use crate::tr;

/// Det eieren fyller inn. Beløp i hele kroner.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Skjema {
    pub navn: String,
    pub org_nummer: String,
    /// Daglig leder og styreleder: i et holdingselskap med én eier er det samme person.
    pub leder: String,
    pub adresse: String,
    pub epost: String,
    /// DD.MM.ÅÅÅÅ eller ÅÅÅÅ-MM-DD.
    pub stiftelsesdato: String,
    pub aksjekapital: i64,
    /// Antall aksjer i selskapet i alt. Aksjonærenes aksjer skal gå opp i dette.
    pub antall_aksjer: i64,
    pub aksjonaerer: Vec<Aksjonaer>,
    pub bankinnskudd: i64,
    /// Utsatt skattefordel av underskudd til fremføring, slik den står i balansen.
    pub utsatt_skattefordel: i64,
    /// Overkurs: det aksjonærene har skutt inn utover aksjekapitalen, slik det står i balansen.
    pub overkursfond: i64,
    /// Overkursen aksjonærene har betalt inn i alt, til aksjonærregisteroppgaven. 0 når eieren
    /// ikke har fylt den inn: da spør `ekorn config`.
    pub innbetalt_overkurs: i64,
    pub annen_egenkapital: i64,
    pub laan_fra_aksjonaer: i64,
    /// Lån fra et annet selskap, med renter som er lagt til lånet.
    pub andre_langsiktige_laan: i64,
    /// Selskapet som har lånt selskapet pengene. Skjemaet har én långiver.
    pub laangiver: String,
    pub laangiver_org_nummer: String,
    /// Lån i banken (gjeld til kredittinstitusjoner), og rentene på det som var påløpt og
    /// ikke forfalt.
    pub gjeld_til_kredittinstitusjoner: i64,
    pub paaloepte_renter: i64,
    pub avsatt_utbytte: i64,
    pub betalbar_skatt: i64,
    pub leverandoergjeld: i64,
    pub eierposter: Vec<Eierpost>,
    /// Det selskapet hadde hos megler ved inngangen, i øre: innskuddet og de børsnoterte
    /// aksjene til bokført verdi. Skjemaet har ikke felt for det. Eieren skriver det i
    /// `selskap.yaml`, og det leses derfra når åpningsbalansen summeres ([`fyll_fra_fil`]).
    pub hos_megler: i64,
    /// Utbytte selskapet hadde til gode ved inngangen, i øre (`utbytte_til_gode` i
    /// `selskap.yaml`). Skjemaet har ikke felt for det, og det leses fra fila som `hos_megler`.
    pub til_gode: i64,
    /// Salgssum selskapet hadde til gode ved inngangen for aksjer det har solgt, i øre
    /// (`salgssum_til_gode` i `selskap.yaml`). Leses fra fila som `hos_megler`.
    pub salgssum: i64,
    /// Lån selskapet hadde gitt andre selskaper ved inngangen, i øre (de tre linjene for lån
    /// i `selskap.yaml`). Skjemaet har ikke felt for dem, og de leses fra fila som `hos_megler`.
    pub utlaan: i64,
}

/// En aksjonær per 31.12: en person, med fødselsnummer. Aksjene er ordinære aksjer.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Aksjonaer {
    pub navn: String,
    pub fodselsnummer: String,
    pub antall_aksjer: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Eierpost {
    pub selskap: String,
    pub org_nummer: String,
    /// Som skrevet, for eksempel «25» eller «33,3».
    pub eierandel_prosent: String,
    pub kostpris: i64,
    /// Det aksjene var skrevet ned med i balansen før det første året i Ekorn, i kroner.
    pub nedskrevet: i64,
    /// Kjøpt i et år Ekorn fører: da er posten ikke med i åpningsbalansen.
    pub kjopt_aar: Option<i32>,
    /// Året hele posten ble solgt. Den blir stående, for åpningsbalansen bygger på den.
    pub solgt_aar: Option<i32>,
}

/// Første linje i en `selskap.yaml` skjemaet har skrevet, på bokmål og engelsk.
const SKJEMAHODE: [&str; 2] = ["# Stamdata for selskapet (selskap.yaml), fylt inn fra skjemaet i Ekorn.", "# The company's master data (selskap.yaml), filled in from the form in Ekorn."];

fn aarstall(y: &yaml_rust2::Yaml) -> Option<i32> {
    y.as_i64().and_then(|a| i32::try_from(a).ok())
}

fn fra_skjemaet(tekst: &str) -> bool {
    tekst.lines().next().is_some_and(|l| SKJEMAHODE.contains(&l))
}

/// Om `selskap.yaml` fortsatt har eksempelets navn eller org.nr.
pub fn har_eksempeldata(rot: &Path) -> bool {
    crate::trygt::les(rot, "selskap.yaml").ok().and_then(|t| crate::spor::Selskap::les(&t).ok()).is_some_and(|s| s.navn == "Eksempel Holding AS" || s.org_nummer == EKSEMPEL_ORGNR)
}

/// Om fila er skrevet av skjemaet og åpningsbalansen ikke er ferdig: da åpnes skjemaet igjen.
fn aapning_aapen(rot: &Path) -> bool {
    crate::trygt::les(rot, "selskap.yaml").is_ok_and(|t| fra_skjemaet(&t)) && kjerne::aapning_ulik(rot, kjerne::aapningsaar(rot)).is_some()
}

/// Om skjemaet kan skrive `selskap.yaml`: fila finnes ikke, har fortsatt eksempelets navn
/// eller org.nr., eller er skrevet av skjemaet med en åpningsbalanse som ikke går opp ennå.
pub fn kan_fylles(rot: &Path) -> bool {
    !rot.join("selskap.yaml").exists() || har_eksempeldata(rot) || aapning_aapen(rot)
}

/// Det som står i en `selskap.yaml` skjemaet har skrevet, til å åpne skjemaet igjen.
/// Fødselsnumrene leses ikke inn: de står igjen i fila (se [`fyll_fra_fil`]).
pub fn les_fil(rot: &Path) -> Option<Skjema> {
    let tekst = crate::trygt::les(rot, "selskap.yaml").ok()?;
    if !fra_skjemaet(&tekst) {
        return None;
    }
    let dok = crate::yaml::last(&tekst).ok()?.into_iter().next()?;
    let t = |y: &yaml_rust2::Yaml| match y {
        yaml_rust2::Yaml::String(s) | yaml_rust2::Yaml::Real(s) => s.trim().to_string(),
        yaml_rust2::Yaml::Integer(i) => i.to_string(),
        _ => String::new(),
    };
    let tall = |y: &yaml_rust2::Yaml| y.as_i64().or_else(|| t(y).parse::<f64>().ok().map(|f| f.round() as i64)).unwrap_or(0);
    let (sel, aap) = (&dok["selskap"], &dok["aapningsbalanse"]);
    let aksjonaerer: Vec<Aksjonaer> = dok["aksjonaerer"].as_vec().map(|v| v.iter().map(|a| Aksjonaer { navn: t(&a["navn"]), fodselsnummer: String::new(), antall_aksjer: tall(&a["antall_aksjer"]) }).collect()).unwrap_or_default();
    Some(Skjema {
        navn: t(&sel["navn"]),
        org_nummer: t(&sel["org_nummer"]),
        leder: Some(t(&sel["daglig_leder"])).filter(|l| !l.is_empty()).unwrap_or_else(|| t(&sel["styreleder"])),
        adresse: t(&sel["forretningsadresse"]),
        epost: t(&sel["kontakt_epost"]),
        stiftelsesdato: dato(&t(&sel["stiftelsesdato"])).map(|d| d.format("%d.%m.%Y").to_string()).unwrap_or_default(),
        aksjekapital: tall(&sel["aksjekapital"]),
        antall_aksjer: aksjonaerer.iter().map(|a| a.antall_aksjer).sum(),
        aksjonaerer,
        bankinnskudd: tall(&aap["bankinnskudd"]),
        utsatt_skattefordel: tall(&aap["utsatt_skattefordel"]),
        overkursfond: tall(&aap["overkursfond"]),
        innbetalt_overkurs: tall(&sel["innbetalt_overkurs"]),
        annen_egenkapital: tall(&aap["annen_egenkapital"]),
        laan_fra_aksjonaer: tall(&aap["laan_fra_aksjonaer"]),
        andre_langsiktige_laan: tall(&aap["andre_langsiktige_laan"]),
        laangiver: t(&dok["laangivere"][0]["selskap"]),
        laangiver_org_nummer: t(&dok["laangivere"][0]["org_nummer"]),
        gjeld_til_kredittinstitusjoner: tall(&aap["gjeld_til_kredittinstitusjoner"]),
        paaloepte_renter: tall(&aap["paaloepte_renter"]),
        avsatt_utbytte: tall(&aap["avsatt_utbytte"]),
        betalbar_skatt: tall(&aap["betalbar_skatt"]),
        leverandoergjeld: tall(&aap["leverandoergjeld"]),
        eierposter: dok["eierposter"]
            .as_vec()
            .map(|v| v.iter().map(|p| Eierpost { selskap: t(&p["selskap"]), org_nummer: t(&p["org_nummer"]), eierandel_prosent: t(&p["eierandel_prosent"]), kostpris: tall(&p["kostpris"]), nedskrevet: tall(&p["nedskrevet"]), kjopt_aar: aarstall(&p["kjopt_aar"]), solgt_aar: aarstall(&p["solgt_aar"]) }).collect())
            .unwrap_or_default(),
        hos_megler: hos_megler(&tekst),
        til_gode: til_gode(&tekst),
        salgssum: salgssum(&tekst),
        utlaan: utlaan(&tekst),
    })
}

/// Utbyttet selskapet hadde til gode 01.01 i `selskap.yaml`, i øre.
fn til_gode(tekst: &str) -> i64 {
    crate::spor::Selskap::les(tekst).map_or(0, |s| s.aapning.fordring)
}

/// Lånene selskapet hadde gitt andre selskaper 01.01 i `selskap.yaml`, i øre.
fn salgssum(tekst: &str) -> i64 {
    crate::spor::Selskap::les(tekst).map_or(0, |s| s.aapning.salgssum)
}

fn utlaan(tekst: &str) -> i64 {
    crate::spor::Selskap::les(tekst).map_or(0, |s| s.aapning.utlaan_datter + s.aapning.utlaan_tilknyttet + s.aapning.utlaan_andre)
}

/// Innskuddet hos megler og de børsnoterte aksjene til bokført verdi i `selskap.yaml`, i øre.
fn hos_megler(tekst: &str) -> i64 {
    crate::spor::Selskap::les(tekst).map_or(0, |s| s.aapning.megler + s.aapning.marked - s.aapning.marked_ned)
}

/// Det skjemaet ikke har felt for, hentet fra en fil skjemaet har skrevet før: fødselsnummeret
/// til en aksjonær som er lagret fra før og står tomt i skjemaet (aksjonæren med samme navn),
/// og det eieren har skrevet inn om kontoen hos megleren.
pub fn fyll_fra_fil(rot: &Path, s: &mut Skjema) {
    let Ok(tekst) = crate::trygt::les(rot, "selskap.yaml") else { return };
    if !fra_skjemaet(&tekst) {
        return;
    }
    s.hos_megler = hos_megler(&tekst);
    s.til_gode = til_gode(&tekst);
    s.salgssum = salgssum(&tekst);
    s.utlaan = utlaan(&tekst);
    let Some(dok) = crate::yaml::last(&tekst).ok().and_then(|d| d.into_iter().next()) else { return };
    let lagret: Vec<(String, String)> = dok["aksjonaerer"].as_vec().map(|v| v.iter().filter_map(|a| Some((a["navn"].as_str()?.trim().to_string(), a["fodselsnummer"].as_str()?.trim().to_string()))).collect()).unwrap_or_default();
    for a in s.aksjonaerer.iter_mut().filter(|a| a.fodselsnummer.trim().is_empty()) {
        if let Some((_, fnr)) = lagret.iter().find(|(n, _)| n == a.navn.trim()) {
            a.fodselsnummer = fnr.clone();
        }
    }
}

/// Om aksjonæren med dette navnet har et fødselsnummer lagret i fila fra før.
pub fn har_lagret_fnr(rot: &Path, navn: &str) -> bool {
    let mut s = Skjema { aksjonaerer: vec![Aksjonaer { navn: navn.into(), ..Aksjonaer::default() }], ..Skjema::default() };
    fyll_fra_fil(rot, &mut s);
    !s.aksjonaerer[0].fodselsnummer.is_empty()
}

fn dato(tekst: &str) -> Option<NaiveDate> {
    let t = tekst.trim();
    NaiveDate::parse_from_str(t, "%d.%m.%Y").or_else(|_| NaiveDate::parse_from_str(t, "%Y-%m-%d")).ok()
}

/// Eierandelen i prosent, med komma eller punktum.
fn prosent(tekst: &str) -> Option<f64> {
    tekst.trim().trim_end_matches('%').trim().replace(',', ".").parse::<f64>().ok().filter(|p| *p > 0.0 && *p <= 100.0)
}

/// Nummeret uten mellomrom: «915 429 882» er det samme som «915429882».
fn uten_mellomrom(t: &str) -> String {
    t.chars().filter(|c| !c.is_whitespace()).collect()
}

/// Hva som er galt med et nummer på `lengde` siffer før kontrollsifferet sjekkes: tomt, andre
/// tegn enn siffer, eller feil antall. Nummeret selv står aldri i meldingen.
enum Lengde {
    Tomt,
    IkkeSiffer,
    Feil(usize),
}

fn lengde(nummer: &str, lengde: usize) -> Option<Lengde> {
    if nummer.is_empty() {
        return Some(Lengde::Tomt);
    }
    if nummer.chars().any(|c| !c.is_ascii_digit()) {
        return Some(Lengde::IkkeSiffer);
    }
    let n = nummer.chars().count();
    (n != lengde).then_some(Lengde::Feil(n))
}

/// Feltene som må rettes før noe kan lagres, med det som er feil. Tom når skjemaet kan
/// skrives. En åpningsbalanse som ikke går opp, er ikke med her: den stopper ikke lagringen
/// (se [`aapning_avvik`]). Aksjonærene har id-ene `aksjonaer.<nr>.<felt>`, fra 0.
/// Fødselsnummeret står aldri i en melding.
pub fn feil(s: &Skjema) -> Vec<(String, String)> {
    let mut ut: Vec<(String, String)> = Vec::new();
    let mut legg = |id: &str, m: String| ut.push((id.to_string(), m));
    if s.navn.trim().is_empty() {
        legg("navn", tr!("Skriv selskapets navn, slik det står i Brønnøysundregistrene."));
    }
    let org = uten_mellomrom(&s.org_nummer);
    if let Some(l) = lengde(&org, 9) {
        legg("org_nummer", match l {
            Lengde::Tomt => tr!("Skriv organisasjonsnummeret, 9 siffer. Det står i Enhetsregisteret, på brreg.no."),
            Lengde::IkkeSiffer => tr!("Organisasjonsnummeret har bare siffer, 9 i alt."),
            Lengde::Feil(n) => tr!("Organisasjonsnummeret har 9 siffer, men du har skrevet {n} siffer.", n),
        });
    } else if !kjerne::orgnr_ok(&org) {
        legg("org_nummer", tr!("Organisasjonsnummeret har 9 siffer, men kontrollsifferet stemmer ikke. Se etter en skrivefeil, eller slå opp selskapet på brreg.no."));
    }
    if s.leder.trim().is_empty() {
        legg("leder", tr!("Skriv navnet på daglig leder og styreleder."));
    }
    if s.adresse.trim().is_empty() {
        legg("adresse", tr!("Skriv forretningsadressen, slik den står i Enhetsregisteret."));
    }
    if !s.epost.contains('@') {
        legg("epost", tr!("Skriv en e-postadresse. Skatteetaten sender tilbakemelding på aksjonærregisteroppgaven dit."));
    }
    if dato(&s.stiftelsesdato).is_none() {
        legg("stiftelsesdato", tr!("Skriv stiftelsesdatoen som DD.MM.ÅÅÅÅ, for eksempel 14.03.2025. Den står i Enhetsregisteret."));
    }
    if s.aksjekapital < 30_000 {
        legg("aksjekapital", tr!("Aksjekapitalen i et aksjeselskap er minst 30 000 kr (aksjeloven § 3-1). Tallet står i stiftelsesdokumentene."));
    }
    if s.antall_aksjer <= 0 {
        legg("antall_aksjer", tr!("Skriv hvor mange aksjer selskapet har i alt, for eksempel 300. Tallet står i Enhetsregisteret og i stiftelsesdokumentene."));
    }
    if s.aksjonaerer.is_empty() {
        legg("aksjonaerer", tr!("Legg til den eller de som eier aksjene i selskapet."));
    }
    for (i, a) in s.aksjonaerer.iter().enumerate() {
        let id = |felt: &str| format!("aksjonaer.{i}.{felt}");
        if a.navn.trim().is_empty() {
            legg(&id("navn"), tr!("Skriv navnet på aksjonæren."));
        }
        let fnr = uten_mellomrom(&a.fodselsnummer);
        if let Some(l) = lengde(&fnr, 11) {
            legg(&id("fodselsnummer"), match l {
                Lengde::Tomt => tr!("Skriv aksjonærens fødselsnummer, 11 siffer."),
                Lengde::IkkeSiffer => tr!("Fødselsnummeret har bare siffer, 11 i alt."),
                Lengde::Feil(n) => tr!("Fødselsnummeret har 11 siffer, men du har skrevet {n} siffer.", n),
            });
        } else if !crate::innsending::aksjonaerregister::fnr_modulus11_ok(&fnr) {
            legg(&id("fodselsnummer"), tr!("Fødselsnummeret har 11 siffer, men kontrollsifrene stemmer ikke. Se etter en skrivefeil."));
        } else if let Some(j) = s.aksjonaerer[..i].iter().position(|b| uten_mellomrom(&b.fodselsnummer) == fnr) {
            let foerste = s.aksjonaerer[j].navn.trim();
            let navn = if foerste.is_empty() { tr!("aksjonær {nr}", nr = j + 1) } else { foerste.to_string() };
            legg(&id("fodselsnummer"), tr!("Dette er samme fødselsnummer som hos {navn}. Hver aksjonær står én gang, med alle aksjene sine.", navn));
        }
        if a.antall_aksjer <= 0 {
            legg(&id("antall_aksjer"), tr!("Skriv hvor mange aksjer aksjonæren eier, for eksempel 150."));
        }
    }
    let til_sammen: i64 = s.aksjonaerer.iter().map(|a| a.antall_aksjer).sum();
    if s.antall_aksjer > 0 && s.aksjonaerer.iter().all(|a| a.antall_aksjer > 0) && !s.aksjonaerer.is_empty() && til_sammen != s.antall_aksjer {
        legg("antall_aksjer", tr!("Aksjonærene eier {til_sammen} aksjer til sammen, men selskapet har {antall}. Aksjene skal gå opp i selskapets antall.", til_sammen, antall = s.antall_aksjer));
    }
    if s.andre_langsiktige_laan > 0 || !s.laangiver.trim().is_empty() {
        if s.laangiver.trim().is_empty() {
            legg("laangiver", tr!("Skriv navnet på selskapet som har lånt selskapet pengene."));
        }
        if !kjerne::orgnr_ok(&uten_mellomrom(&s.laangiver_org_nummer)) {
            legg("laangiver_org_nummer", tr!("Skriv organisasjonsnummeret til långiveren: 9 siffer med riktig kontrollsiffer. Det står på låneavtalen og i Enhetsregisteret."));
        }
    }
    for (id, belop) in [("overkursfond", s.overkursfond), ("innbetalt_overkurs", s.innbetalt_overkurs)] {
        if belop < 0 {
            legg(id, tr!("Overkursen kan ikke være mindre enn 0. Et underskudd står i annen egenkapital, med minus foran."));
        }
    }
    if s.andre_langsiktige_laan < 0 {
        legg("andre_langsiktige_laan", tr!("Lånet kan ikke være mindre enn 0."));
    }
    if s.utsatt_skattefordel < 0 {
        legg("utsatt_skattefordel", tr!("Utsatt skattefordel kan ikke være mindre enn 0. Står det utsatt skatt under gjelden i balansen, er det utenfor det Ekorn kan føre."));
    }
    if s.gjeld_til_kredittinstitusjoner < 0 {
        legg("gjeld_til_kredittinstitusjoner", tr!("Lånet kan ikke være mindre enn 0."));
    }
    if s.paaloepte_renter < 0 || (s.paaloepte_renter > 0 && s.gjeld_til_kredittinstitusjoner <= 0) {
        legg("paaloepte_renter", tr!("Påløpte renter er renter på lånet i banken som ikke var forfalt 31.12. Uten lån i banken er feltet tomt, og beløpet er aldri mindre enn 0."));
    }
    for p in &s.eierposter {
        if p.selskap.trim().is_empty() {
            legg("eierpost.selskap", tr!("Skriv navnet på selskapet aksjene er i."));
        }
        if !kjerne::orgnr_ok(&uten_mellomrom(&p.org_nummer)) {
            legg("eierpost.org_nummer", tr!("Organisasjonsnummeret til {selskap} stemmer ikke: 9 siffer med riktig kontrollsiffer.", selskap = p.selskap.trim()));
        }
        if prosent(&p.eierandel_prosent).is_none() {
            legg("eierpost.eierandel_prosent", tr!("Skriv eierandelen i {selskap} i prosent, et tall over 0 og høyst 100.", selskap = p.selskap.trim()));
        }
        if p.kostpris <= 0 {
            legg("eierpost.kostpris", tr!("Skriv hva aksjene i {selskap} kostet.", selskap = p.selskap.trim()));
        }
        if p.nedskrevet < 0 || p.nedskrevet > p.kostpris {
            legg("eierpost.nedskrevet", tr!("Aksjene i {selskap} kan ikke være skrevet ned med mer enn de kostet.", selskap = p.selskap.trim()));
        } else if p.nedskrevet != 0 && p.kjopt_aar.is_some() {
            legg("eierpost.nedskrevet", tr!("Aksjene i {selskap} har et kjøpsår, så de er ikke med i åpningsbalansen. La «Skrevet ned» stå tomt: en nedskrivning etter kjøpet kommer når du svarer på spørsmålet om verdien ved slutten av året.", selskap = p.selskap.trim()));
        }
        if p.kjopt_aar.zip(p.solgt_aar).is_some_and(|(kjopt, solgt)| solgt < kjopt) {
            legg("eierpost.solgt_aar", tr!("Aksjene i {selskap} kan ikke være solgt før de ble kjøpt.", selskap = p.selskap.trim()));
        }
    }
    ut
}

/// Eiendelene og egenkapital og gjeld i åpningsbalansen, i øre. Eiendelene er bankinnskuddet,
/// utsatt skattefordel,
/// eierpostene som ikke er kjøpt i et år Ekorn fører, til det de sto til i balansen (kostprisen
/// minus det de var skrevet ned med), og det som står hos megler, som utbytte til gode og som
/// lån til andre selskaper i fila.
pub fn aapning_sider(s: &Skjema) -> (i64, i64) {
    let eiendeler = s.bankinnskudd + s.utsatt_skattefordel + s.eierposter.iter().filter(|p| p.kjopt_aar.is_none()).map(|p| p.kostpris - p.nedskrevet).sum::<i64>();
    let ek_gjeld = s.aksjekapital + s.overkursfond + s.annen_egenkapital + s.laan_fra_aksjonaer + s.andre_langsiktige_laan + s.gjeld_til_kredittinstitusjoner + s.paaloepte_renter + s.avsatt_utbytte + s.betalbar_skatt + s.leverandoergjeld;
    (eiendeler * 100 + s.hos_megler + s.til_gode + s.salgssum + s.utlaan, ek_gjeld * 100)
}

/// Kort, til å stå ved åpningsbalansen, når den ikke går opp. Den stopper ikke lagringen,
/// men ingen år føres før den går opp.
pub fn aapning_avvik(s: &Skjema) -> Option<String> {
    let (eiendeler, ek_gjeld) = aapning_sider(s);
    (eiendeler != ek_gjeld).then(|| tr!("Går ikke opp ennå: eiendeler {e}, egenkapital og gjeld {g}.", e = kr(eiendeler), g = kr(ek_gjeld)))
}

/// Setter verdien til `nokkel` i linjene, og beholder kommentaren bak den. `kommentar`
/// erstatter kommentaren når den er gitt. Gir om nøkkelen ble funnet.
fn sett_i(linjer: &mut [String], nokkel: &str, verdi: &str, kommentar: Option<&str>) -> bool {
    for l in linjer {
        let rest = l.trim_start();
        let rest = rest.strip_prefix("- ").unwrap_or(rest);
        if let Some(etter) = rest.strip_prefix(&format!("{nokkel}:")) {
            let foer = l[..l.len() - etter.len()].to_string();
            // `etter` er « verdi      # kommentar»: verdien, fyll, så to mellomrom og kommentaren.
            let (gammel, kom) = match etter.find("  #") {
                Some(i) => (&etter[..i], etter[i..].to_string()),
                None => (etter, String::new()),
            };
            let kom = kommentar.map_or(kom, |k| format!("  # {k}"));
            let ny = format!(" {verdi}");
            *l = if kom.is_empty() { format!("{foer}{ny}") } else { format!("{foer}{ny:<w$}{kom}", w = gammel.len()) };
            return true;
        }
    }
    false
}

/// Setter verdien til `nokkel` i seksjonen, og beholder kommentaren bak den.
fn sett(linjer: &mut [String], seksjon: &str, nokkel: &str, verdi: &str, kommentar: Option<&str>) {
    // Linja kan ha en kommentar etter nøkkelen, som i den engelske malen.
    let Some(start) = linjer.iter().position(|l| l.split('#').next().unwrap_or_default().trim_end() == format!("{seksjon}:")) else { return };
    let slutt = linjer.iter().enumerate().skip(start + 1).find(|(_, l)| !l.is_empty() && !l.starts_with(' ') && !l.starts_with('#')).map_or(linjer.len(), |(i, _)| i);
    sett_i(&mut linjer[start + 1..slutt], nokkel, verdi, kommentar);
}

/// Setter et felt som kan mangle i seksjonen. Mangler linja, legges den inn rett foran `foer`,
/// og er `verdi` `None`, tas den ut.
fn sett_eller_legg(linjer: &mut Vec<String>, seksjon: &str, nokkel: &str, foer: &str, verdi: Option<i64>) {
    let er = |l: &String, k: &str| l.strip_prefix("  ").is_some_and(|l| l.starts_with(&format!("{k}:")));
    let Some(verdi) = verdi else { return linjer.retain(|l| !er(l, nokkel)) };
    if linjer.iter().any(|l| er(l, nokkel)) {
        return sett(linjer, seksjon, nokkel, &verdi.to_string(), None);
    }
    let start = linjer.iter().position(|l| l.split('#').next().unwrap_or_default().trim_end() == format!("{seksjon}:")).unwrap_or(linjer.len());
    if let Some(i) = linjer[start..].iter().position(|l| er(l, foer)) {
        linjer.insert(start + i, format!("  {nokkel}: {verdi}"));
    }
}

fn sitat(t: &str) -> String {
    format!("\"{}\"", t.trim().replace('\\', "\\\\").replace('"', "\\\""))
}

/// Malen fylt med skjemaet.
/// Der en liste i fila slutter, når overskriften står på linje `start`: etter den siste linja
/// som hører til lista. Eieren kan ha skrevet postene uten innrykk, og skilt dem med en tom
/// linje eller en forklaring, så de avslutter lista bare når det ikke kommer mer av den.
fn liste_slutt(linjer: &[String], start: usize) -> usize {
    let mut slutt = start + 1;
    for (i, l) in linjer.iter().enumerate().skip(start + 1) {
        if l.starts_with(' ') || l.starts_with("- ") {
            slutt = i + 1;
        } else if !(l.is_empty() || l.starts_with('#')) {
            break;
        }
    }
    slutt
}

pub fn yaml(mal: &str, s: &Skjema) -> String {
    let mut linjer: Vec<String> = mal.lines().map(str::to_string).collect();
    let stiftet = dato(&s.stiftelsesdato);
    let sel = [
        ("navn", sitat(&s.navn)),
        ("org_nummer", sitat(&uten_mellomrom(&s.org_nummer))),
        ("daglig_leder", sitat(&s.leder)),
        ("styreleder", sitat(&s.leder)),
        ("forretningsadresse", sitat(&s.adresse)),
        ("kontakt_epost", sitat(&s.epost)),
        ("stiftelsesaar", stiftet.map(|d| chrono::Datelike::year(&d).to_string()).unwrap_or_default()),
        ("stiftelsesdato", sitat(&stiftet.map(|d| d.format("%Y-%m-%d").to_string()).unwrap_or_default())),
        ("aksjekapital", s.aksjekapital.to_string()),
    ];
    for (k, v) in &sel {
        sett(&mut linjer, "selskap", k, v, None);
    }
    // Innbetalt per aksje: med øre når aksjekapitalen ikke deles likt.
    let per_aksje = if s.antall_aksjer > 0 && s.aksjekapital % s.antall_aksjer == 0 { (s.aksjekapital / s.antall_aksjer).to_string() } else if s.antall_aksjer > 0 { format!("{:.2}", s.aksjekapital as f64 / s.antall_aksjer as f64) } else { "0".into() };
    // Aksjonærene: én blokk per aksjonær, laget av den første i fila, så forklaringene står igjen.
    if let Some(start) = linjer.iter().position(|l| l == "aksjonaerer:") {
        let slutt = liste_slutt(&linjer, start);
        let blokk: Vec<String> = match linjer[start + 1..slutt].iter().position(|l| l.starts_with("  - ")) {
            Some(i) => {
                let fra = start + 1 + i;
                let til = linjer[fra + 1..slutt].iter().position(|l| l.starts_with("  - ")).map_or(slutt, |j| fra + 1 + j);
                linjer[fra..til].to_vec()
            }
            None => ["  - navn:", "    fodselsnummer:", "    antall_aksjer:", "    aksjeklasse: \"ordinære\"", "    innbetalt_kapital_per_aksje:"].map(str::to_string).to_vec(),
        };
        let mut nye = vec!["aksjonaerer:".to_string()];
        for a in &s.aksjonaerer {
            let mut b = blokk.clone();
            sett_i(&mut b, "navn", &sitat(&a.navn), None);
            sett_i(&mut b, "fodselsnummer", &sitat(&uten_mellomrom(&a.fodselsnummer)), Some(if sprak::naa() == Sprak::En { "11 digits" } else { "11 siffer" }));
            sett_i(&mut b, "antall_aksjer", &a.antall_aksjer.to_string(), None);
            sett_i(&mut b, "innbetalt_kapital_per_aksje", &per_aksje, Some(&format!("{} / {} = {per_aksje}", s.aksjekapital, s.antall_aksjer)));
            nye.extend(b);
        }
        linjer.splice(start..slutt, nye);
    }
    sett_eller_legg(&mut linjer, "selskap", "innbetalt_overkurs", "aksjekapital", (s.innbetalt_overkurs != 0).then_some(s.innbetalt_overkurs));
    sett_eller_legg(&mut linjer, "aapningsbalanse", "overkursfond", "annen_egenkapital", Some(s.overkursfond));
    for (k, v) in [("bankinnskudd", s.bankinnskudd), ("annen_egenkapital", s.annen_egenkapital), ("laan_fra_aksjonaer", s.laan_fra_aksjonaer), ("andre_langsiktige_laan", s.andre_langsiktige_laan), ("avsatt_utbytte", s.avsatt_utbytte), ("betalbar_skatt", s.betalbar_skatt), ("leverandoergjeld", s.leverandoergjeld)] {
        sett(&mut linjer, "aapningsbalanse", k, &v.to_string(), None);
    }
    // Utsatt skattefordel står i fila bare når selskapet har en.
    sett_eller_legg(&mut linjer, "aapningsbalanse", "utsatt_skattefordel", "overkursfond", (s.utsatt_skattefordel != 0).then_some(s.utsatt_skattefordel));
    // Lånet i banken står i fila bare når selskapet har et.
    sett_eller_legg(&mut linjer, "aapningsbalanse", "gjeld_til_kredittinstitusjoner", "leverandoergjeld", (s.gjeld_til_kredittinstitusjoner != 0).then_some(s.gjeld_til_kredittinstitusjoner));
    sett_eller_legg(&mut linjer, "aapningsbalanse", "paaloepte_renter", "leverandoergjeld", (s.paaloepte_renter != 0).then_some(s.paaloepte_renter));
    // Långiveren: den første i lista byttes ut, forklaringene (kommentarene) beholdes.
    if let Some(start) = linjer.iter().position(|l| l == "laangivere:" || l.starts_with("laangivere: [")) {
        let slutt = liste_slutt(&linjer, start);
        let gamle: Vec<String> = linjer[start + 1..slutt].iter().filter(|l| !l.trim().is_empty()).cloned().collect();
        let er_kommentar = |l: &&String| l.trim_start().starts_with('#');
        let kommentarer: Vec<String> = gamle.iter().filter(er_kommentar).cloned().collect();
        // Skjemaet har felt for én långiver, den første i lista. De andre har eieren skrevet
        // selv, og de står igjen. Eieren kan ha skrevet lista med et annet innrykk enn skjemaet
        // gjør: en långiver begynner på en linje med «- » i samme innrykk som den første.
        let innrykk = |l: &String| l.len() - l.trim_start().len();
        let listeinnrykk = gamle.iter().filter(|l| !er_kommentar(l)).find(|l| l.trim_start().starts_with("- ")).map(innrykk);
        let er_post = |l: &&String| listeinnrykk == Some(innrykk(l)) && l.trim_start().starts_with("- ");
        let poster: Vec<String> = gamle.iter().filter(|l| !er_kommentar(l)).skip_while(|l| !er_post(l)).cloned().collect();
        let andre: Vec<String> = poster.iter().skip(1).skip_while(|l| !er_post(l)).cloned().collect();
        let gammel_foerste = &poster[..poster.len() - andre.len()];
        let foerste: Vec<String> = if s.laangiver.trim().is_empty() {
            // Et tomt felt tar bort långiveren når den er den eneste. Med flere i fila rører
            // skjemaet ikke lista: da ville en annen långiver rykke opp som den første, og bli
            // tatt bort neste gang skjemaet lagres.
            if andre.is_empty() { Vec::new() } else { gammel_foerste.to_vec() }
        } else {
            let p = " ".repeat(listeinnrykk.unwrap_or(2));
            // Har eieren selv skrevet om långiveren er i samme konsern, står det igjen så
            // lenge långiveren er den samme.
            let gammel = yaml_rust2::YamlLoader::load_from_str(&gammel_foerste.join("\n")).ok().and_then(|d| d.into_iter().next());
            let samme_konsern = gammel.as_ref().map(|g| &g[0]).filter(|g| g["selskap"].as_str().is_some_and(|navn| navn.trim() == s.laangiver.trim())).and_then(|g| g["samme_konsern"].as_bool());
            [format!("{p}- selskap: {}", sitat(s.laangiver.trim())), format!("{p}  org_nummer: {}", sitat(&uten_mellomrom(&s.laangiver_org_nummer)))].into_iter().chain(samme_konsern.map(|k| format!("{p}  samme_konsern: {k}"))).collect()
        };
        let overskrift = if foerste.is_empty() && andre.is_empty() { "laangivere: []" } else { "laangivere:" };
        let ny: Vec<String> = std::iter::once(overskrift.to_string()).chain(foerste).chain(andre).chain(kommentarer).collect();
        linjer.splice(start..slutt, ny);
    }
    // Eierpostene: eksempelets post ut, forklaringene (kommentarene) beholdes.
    if let Some(start) = linjer.iter().position(|l| l == "eierposter:" || l.starts_with("eierposter: [")) {
        let slutt = liste_slutt(&linjer, start);
        let gamle = &linjer[start + 1..slutt];
        let kommentarer: Vec<String> = gamle.iter().filter(|l| l.trim_start().starts_with('#')).cloned().collect();
        // Det skjemaet ikke har felt for, og som eieren selv har skrevet på en post, står igjen
        // så lenge posten er den samme. Lista leses som YAML, så det gjelder uansett hvordan
        // eieren har skrevet den.
        let gammel = yaml_rust2::YamlLoader::load_from_str(&linjer[start..slutt].join("\n")).ok().and_then(|d| d.into_iter().next());
        let beholdt = |selskap: &str| -> Vec<String> {
            let post = gammel.as_ref().and_then(|g| g["eierposter"].as_vec()).and_then(|poster| poster.iter().find(|p| p["selskap"].as_str().is_some_and(|navn| navn.trim() == selskap.trim())));
            post.map(|p| ["datterselskap", "utenlandsk"].iter().filter_map(|nokkel| p[*nokkel].as_bool().map(|v| format!("    {nokkel}: {v}"))).collect()).unwrap_or_default()
        };
        let mut nye = Vec::new();
        for p in &s.eierposter {
            nye.push(format!("  - selskap: {}", sitat(&p.selskap)));
            nye.push(format!("    org_nummer: {}", sitat(&uten_mellomrom(&p.org_nummer))));
            nye.push(format!("    eierandel_prosent: {}", prosent(&p.eierandel_prosent).map_or_else(String::new, |x| if x.fract() == 0.0 { format!("{x:.0}") } else { format!("{x}") })));
            nye.push(format!("    kostpris: {}", p.kostpris));
            if p.nedskrevet != 0 {
                nye.push(format!("    nedskrevet: {}", p.nedskrevet));
            }
            if let Some(a) = p.kjopt_aar {
                nye.push(format!("    kjopt_aar: {a}"));
            }
            if let Some(a) = p.solgt_aar {
                nye.push(format!("    solgt_aar: {a}"));
            }
            nye.extend(beholdt(&p.selskap));
        }
        let hode = if s.eierposter.is_empty() { "eierposter: []".to_string() } else { "eierposter:".to_string() };
        let ny: Vec<String> = std::iter::once(hode).chain(nye).chain(kommentarer).collect();
        linjer.splice(start..slutt, ny);
    }
    // Det som bare gjaldt eksempelet: hodet om å bytte ut eksempeldataene, og forklaringer
    // som viser til eksempelets tall.
    if linjer.first().is_some_and(|l| l.starts_with("# Stamdata for selskapet") || l.starts_with("# The company's master data")) {
        let slutt = linjer.iter().position(|l| l.starts_with("# selskap.yaml")).unwrap_or(0);
        let hode = if sprak::naa() == Sprak::En { SKJEMAHODE[1] } else { SKJEMAHODE[0] };
        linjer.splice(0..slutt, [hode.to_string()]);
    }
    for l in &mut linjer {
        for rest in [" (her: brukt til å finansiere eierposten under).", " (here: used to pay for the shareholding below)."] {
            if l.ends_with(rest) {
                l.truncate(l.len() - rest.len());
                l.push('.');
            }
        }
    }
    // En kommentarlinje som var bare eksempelets forklaring, er nå tom: den går ut.
    linjer.retain(|l| !(l.starts_with(' ') && l.trim() == "#."));
    linjer.retain(|l| !l.trim().starts_with("# synthetic test number"));
    let mut ut = linjer.join("\n");
    ut.push('\n');
    ut
}

/// Skriver `selskap.yaml` fra skjemaet, og `.gitignore` hvis den mangler.
pub fn skriv(rot: &Path, s: &Skjema) -> Result<Kontroll, String> {
    if !kan_fylles(rot) {
        return Err(tr!("selskap.yaml har allerede selskapets egne opplysninger, og skjemaet skriver ikke over dem. Rett dem i fila. Ingenting er endret."));
    }
    let feil = feil(s);
    if !feil.is_empty() {
        return Err(format!("{}\n{}", tr!("selskap.yaml er ikke skrevet. Rett dette først:"), feil.iter().map(|(_, m)| format!("  - {m}")).collect::<Vec<_>>().join("\n")));
    }
    // En fil skjemaet har skrevet før, fylles på nytt: det eieren har lagt til selv, står igjen.
    let forrige = crate::trygt::les(rot, "selskap.yaml").ok().filter(|t| fra_skjemaet(t));
    let mal = forrige.as_deref().unwrap_or_else(|| kjerne::MAL_SELSKAP.iter().find(|(sp, _)| *sp == sprak::naa()).map_or(kjerne::MAL_SELSKAP[0].1, |(_, m)| *m));
    let tekst = yaml(mal, s);
    // Det som skrives, skal leses likt tilbake.
    let lest = crate::spor::Selskap::les(&tekst).map_err(|e| tr!("selskap.yaml ble ikke riktig ({e}). Ingenting er endret.", e))?;
    if lest.navn != s.navn.trim() || lest.org_nummer != uten_mellomrom(&s.org_nummer) {
        return Err(tr!("selskap.yaml ble ikke riktig. Ingenting er endret."));
    }
    std::fs::create_dir_all(rot).map_err(|e| tr!("Kunne ikke lage mappa {mappe}: {e}", mappe = rot.display(), e))?;
    let sti = rot.join("selskap.yaml");
    // Fødselsnummer: bare eieren kan lese fila.
    crate::trygt::skriv_privat(rot, &sti, tekst.as_bytes()).map_err(|e| tr!("Kunne ikke skrive {fil}: {e}", fil = "selskap.yaml", e))?;
    let mut linjer = vec![tr!("{navn} er lagret i selskap.yaml. Fila forklarer hvert felt.", navn = s.navn.trim())];
    let (eiendeler, ek_gjeld) = aapning_sider(s);
    if eiendeler != ek_gjeld {
        linjer.push(tr!("Åpningsbalansen er ikke ferdig: eiendeler {e}, egenkapital og gjeld {g}. Ingen år føres før den går opp. Åpne skjemaet igjen fra oversikten når du har tallene.", e = kr(eiendeler), g = kr(ek_gjeld)));
    }
    let mut filer = vec![sti];
    if !rot.join(".gitignore").exists() {
        let k = kjerne::start(rot)?;
        linjer.extend(k.linjer.into_iter().filter(|l| l.contains(".gitignore")));
        filer.extend(k.filer);
    }
    Ok(Kontroll { linjer, avvik: Vec::new(), filer })
}
