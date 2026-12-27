//! Veiviseren: fra bankeksport til `regnskap.md`, uten språkmodell.
//!
//! Den låste modellen (`modell.rs`) avgjør det den kan etter regel. Der CLAUDE.md sier
//! «flagg og spør», stiller veiviseren ett spørsmål om gangen, med valg i klartekst. Et valg
//! modellen ikke tillater i den tilstanden regnskapet er i, er sperret med begrunnelse. Et
//! valg utenfor modellen stopper året med beskjed om å avklare med regnskapsfører.
//!
//! [`kjor`] er en ren funksjon: samme grunnlag og samme svar gir alltid samme resultat.
//! Skallene (kommandolinja og appen) viser `neste` spørsmål, legger svaret i svarlista og
//! kjører på nytt. Når alt er besvart, er `regnskap_md` ferdig, og er allerede kjørt gjennom
//! samme kontroll som `ekorn sjekk`.
//!
//! Det eieren ser (spørsmål, valg, hjelpetekster, feilmeldinger, merknader) følger språket
//! i `sprak`. Det som skrives i `regnskap.md` (transaksjonsloggen, merknadene der og
//! overskriftene) er alltid bokmål, og blir likt uansett språk.

use std::collections::{BTreeMap, BTreeSet};

use yaml_rust2::Yaml;

use crate::megler::{Meglerlinje, Portefolje};
use crate::modell::{Hendelse, Kategori, Tilstand};
use crate::regnskap::{kr, norm, til_ore, LAAN_KORTSIKTIG_RAD, SELSKAPSLAAN_KORTSIKTIG_RAD};
use crate::spor::{self, Konsernselskap, Laangiver, Laangiverslag, Renteoversikt, Salgslinje, Selskap};
use crate::sprak::{self, Sprak};
use crate::tr;

mod bankfil;
mod bilagskrav;
mod regler;
mod skriv;
mod svar;

pub use bankfil::*;
pub use bilagskrav::Bilagskrav;
pub use svar::*;
use bilagskrav::*;
use regler::*;
use skriv::*;

/// Utbytte er helt fritatt når selskapet eier mer enn dette, i hundredeler av en prosent
/// (skatteloven § 2-38 sjette ledd c, jf. § 10-4).
const KONSERNGRENSE: i64 = 9_000;

/// Spørsmålet om eierandelen 31.12 i eierpost nummer `i`.
fn konsern_id(i: usize) -> String {
    format!("konsern-{i}")
}

/// Spørsmålet om en eierpost som er solgt ned, fortsatt hører hjemme på linjen i balansen.
/// Ikke «linje-N»: det er den gamle id-en til linje N i bankeksporten (`los_id`).
fn balanselinje_id(i: usize) -> String {
    format!("balanselinje-{i}")
}

/// Stegene ved årsslutt: andre kontoer, saldoen, ubetalte regninger og utbytte for året.
/// Spørsmålet om lånet fra eier kommer i tillegg når selskapet har et slikt lån 31.12.
const ARSSLUTT_STEG: usize = 5;

// --- Resultatet ----------------------------------------------------------------------

/// Et steg som er ferdig: en banklinje som er ført, eller et spørsmål som er besvart.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ferdig {
    pub id: String,
    pub tittel: String,
    /// Betegnelsen i transaksjonsloggen, eller svaret i klartekst.
    pub utfall: String,
    /// Regelen som avgjorde det, eller at det er brukerens svar.
    pub grunn: String,
    pub automatisk: bool,
    /// Banklinja steget gjelder, for steg som er en transaksjon.
    pub linje: Option<Banklinje>,
    /// Spørsmålet som ble stilt, med alle valgene, når steget bygger på et svar.
    pub spoersmaal: Option<Spoersmaal>,
    /// Valget som ble tatt.
    pub valgt: Option<String>,
    /// Noe en som ser over bør merke seg: svaret strider mot teksten i banken eller mot
    /// det regelen ville gjort.
    pub flagg: Option<String>,
    /// Den lange forklaringen på hvorfor regelen førte linja slik, når `grunn` er en kortversjon.
    pub forklaring: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct Veiviser {
    pub aar: i32,
    pub ferdige: Vec<Ferdig>,
    pub neste: Option<Spoersmaal>,
    /// Satt når et svar er utenfor den låste modellen. Da føres ikke året.
    pub utenfor: Option<String>,
    /// Svaret som stoppet året, når stoppet skyldes et svar som kan tas tilbake.
    pub utenfor_svar: Option<String>,
    /// Året står fordi fila fra megleren mangler: legges den ved, går veiviseren videre.
    pub trenger_megler: bool,
    /// Antall steg i alt (banklinjer og spørsmål ved årsslutt).
    pub steg_i_alt: usize,
    /// Antall linjer i bankeksporten, ett steg hver.
    pub banklinjer: usize,
    /// Om et av stegene til slutt er spørsmålet om lånet fra eier.
    pub laansteg: bool,
    /// Om et av stegene til slutt er spørsmålet om skatteoppgjøret for fjoråret.
    pub skattesteg: bool,
    /// Om et av stegene til slutt er spørsmålet om lånet fra et annet selskap.
    pub selskapslaansteg: bool,
    /// Spørsmålet om når lånet fra et annet selskap skal betales tilbake.
    pub laanevilkaarsteg: bool,
    /// Om et av stegene til slutt er spørsmålet om rentene i konsernet.
    pub rentebegrensningssteg: bool,
    /// Om et av stegene til slutt er spørsmålet om lånet i banken.
    pub banklaansteg: bool,
    /// Om et av stegene til slutt er spørsmålet om utsatt skattefordel.
    pub skattefordelsteg: bool,
    /// Om et av stegene til slutt er spørsmålet om lån selskapet har gitt andre selskaper.
    pub utlaansteg: bool,
    /// Om et av stegene til slutt er spørsmålet om salgssum selskapet har til gode.
    pub salgssumsteg: bool,
    /// Om et av stegene til slutt er spørsmålet om verdien av aksjene i andre selskaper.
    pub verdifallsteg: bool,
    /// Antall linjer fra megleren som er egne steg. En overføring er steget til banklinja.
    pub meglerlinjer: usize,
    /// Antall steg til slutt om kontoen hos megleren.
    pub meglersteg: usize,
    pub regnskap_md: Option<String>,
    pub noekkeltall: Vec<(String, i64)>,
    pub merknader: Vec<String>,
    /// Det som må eller bør dokumenteres med et bilag, utledet av det som er ført.
    pub bilag: Vec<Bilagskrav>,
    /// Utbyttene generalforsamlingen vedtok i løpet av året, ett element per linje de er ført på.
    pub vedtak: Vec<crate::dokumenter::Vedtak>,
    /// Det første året i Ekorn: det som ble vedtatt i året av utbyttet som sto avsatt 01.01.
    /// `None` når det ikke er spurt om.
    pub avsatt_vedtatt: Option<Vec<crate::dokumenter::Utbytte>>,
    /// Id-ene til svarene en assistent har gitt, og eieren ikke har bekreftet.
    pub assistent: Vec<String>,
}

/// Når selskapet har overkurs: hvorfor den ikke er regnet med i det som kan deles ut.
fn overkurs_ikke_med(overkurs: i64) -> Option<String> {
    (overkurs > 0).then(|| tr!("Overkursen på {overkurs} er ikke med. Aksjonærene har skutt den inn, og får de den tilbake, er det ikke uten videre utbytte for dem (skatteloven § 10-11). Det fører ikke Ekorn: avklar med regnskapsfører.", overkurs = kr(overkurs)))
}

/// Det som er igjen å dele ut i året etter en kapitalforhøyelse: det som var igjen i sist
/// godkjente årsregnskap, skal også dekke den nye aksjekapitalen.
fn etter_forhoyelsen(tilstand: &Tilstand, forhoyet: i64, aar: i32) -> String {
    tr!("Aksjekapitalen er forhøyet med {forhoyet} i {aar}. Et utbytte vedtatt etter det skal også gi dekning for den nye aksjekapitalen (aksjeloven § 8-1 første ledd), og da er det {fri} igjen å dele ut av det selskapet hadde ved forrige årsavslutning.", forhoyet = kr(forhoyet), aar, fri = kr(tilstand.fri_ek_sist))
}

/// Et utbytte vedtatt i året som ikke har dekning i sist godkjente årsregnskap.
/// `forhoyet` er det aksjekapitalen er forhøyet med så langt i året: da er det mindre å dele ut.
fn uten_dekning(tilstand: &Tilstand, belop: i64, aar: i32, forhoyet: i64) -> String {
    if forhoyet > 0 {
        return tr!("{etter} {delt} er alt delt ut i {aar}. {belop} til har ikke dekning. Se etter i protokollen, og avklar med regnskapsfører hvis beløpet er riktig.", etter = etter_forhoyelsen(tilstand, forhoyet, aar), delt = kr(tilstand.res.vedtatt), aar, belop = kr(belop));
    }
    let grunn = tr!("Ved forrige årsavslutning hadde selskapet {fri} å dele ut, og {delt} av det er alt delt ut i {aar}. {belop} til har ikke dekning (aksjeloven § 8-1). Se etter i protokollen, og avklar med regnskapsfører hvis beløpet er riktig.", fri = kr(tilstand.fri_ek_sist), delt = kr(tilstand.res.vedtatt), aar, belop = kr(belop));
    [Some(grunn), overkurs_ikke_med(tilstand.bal.overkurs)].into_iter().flatten().collect::<Vec<_>>().join(" ")
}

/// Hvilket felt i `aapningsbalanse` et avvik trolig gjelder. Gjeld fra i fjor som er lagt inn
/// uten at egenkapitalen er satt ned like mye, er den vanligste feilen.
fn aapning_hint(a: &crate::modell::Aapning, avvik: i64, fjoraar: i32) -> String {
    let forskjell = kr(avvik.abs());
    let gjeld = [("betalbar_skatt", a.skatt), ("avsatt_utbytte", a.avsatt), ("leverandoergjeld", a.lev), ("laan_fra_aksjonaer", a.laan)];
    match gjeld.iter().find(|(_, v)| *v != 0 && *v == avvik) {
        Some((felt, _)) => tr!("Forskjellen er {forskjell}, like mye som {felt}. Gjelden fra i fjor er da trolig lagt inn uten at annen_egenkapital er satt ned like mye: i årsregnskapet for {fjoraar} er resultatet etter skatt og utbytte med i annen_egenkapital. Eller mangler pengene i bankinnskudd?", forskjell, felt = *felt, fjoraar),
        None => tr!("Forskjellen er {forskjell}. Se tallene mot balansen i årsregnskapet for {fjoraar}: bankinnskudd og eierpostene er eiendeler, aksjekapital, overkursfond, annen_egenkapital og gjelden er den andre siden.", forskjell, fjoraar),
    }
}

/// `gjelder` slik den vises, på språket som er valgt. Selve `gjelder` er alltid bokmål (den er
/// en del av nøkkelen i `bilag.yaml`), så bare visningen oversettes. En banklinje vises som den
/// står i fila fra banken.
pub fn vis_gjelder(g: &str) -> String {
    // Teksten mellom bitene i malen, i rekkefølge, når hele teksten passer malen.
    fn passer<'a>(tekst: &'a str, biter: &[&str]) -> Option<Vec<&'a str>> {
        let mut rest = tekst.strip_prefix(biter[0])?;
        let mut ut = Vec::new();
        for bit in &biter[1..] {
            let (foer, etter) = if bit.is_empty() { (rest, "") } else { rest.split_once(bit)? };
            ut.push(foer);
            rest = etter;
        }
        rest.is_empty().then_some(ut)
    }
    if let Some(v) = passer(g, &["Åpningsbalansen 01.01.", " og resultatet for ", ""]) {
        return tr!("Åpningsbalansen 01.01.{aar} og resultatet for {fjoraar}", aar = v[0], fjoraar = v[1]);
    }
    if let Some(v) = passer(g, &["Fremførbart underskudd 01.01.", " (", ")"]) {
        return tr!("Fremførbart underskudd 01.01.{aar} ({belop})", aar = v[0], belop = v[1]);
    }
    if let Some(v) = passer(g, &["Bankinnskudd 31.12.", " (", ")"]) {
        return tr!("Bankinnskudd 31.12.{aar} ({belop})", aar = v[0], belop = v[1]);
    }
    if let Some(v) = passer(g, &["Betalbar skatt for ", " som ikke kreves inn (", ")"]) {
        return tr!("Betalbar skatt for {fjoraar} som ikke kreves inn ({belop})", fjoraar = v[0], belop = v[1]);
    }
    if let Some(v) = passer(g, &["Ubetalt regning fra ", ", datert ", " (", ")"]) {
        return tr!("Ubetalt regning fra {leverandoer}, datert {dato} ({belop})", leverandoer = v[0], dato = v[1], belop = v[2]);
    }
    g.to_string()
}

/// Hjelpen på en betaling til Skatteetaten som er større enn skatten i balansen, når det var
/// avsatt skatt for fjoråret.
fn fastsatt_hoyere_hjelp(fjoraar: i32) -> String {
    tr!("Er betalingen større enn skatten i balansen fordi skatten for {fjoraar} ble fastsatt høyere enn avsatt, velg svaret for det, og skriv skatten slik skatteoppgjøret viser den. Det som manglet, er skattekostnad i år.", fjoraar)
}

fn forskuddsskatt_hjelp() -> String {
    tr!("Forskuddsskatten for et selskap betales i to like terminer, 15. februar og 15. april året etter inntektsåret, og settes lik skatten ved forrige skattefastsetting (skattebetalingsloven §§ 6-5 og 10-20). Ble skatten lavere i år, er forskuddsskatten større enn skatten i balansen. Er dette en slik termin, velg forskuddsskatt: det som er betalt for mye, har selskapet til gode til skatteoppgjøret.")
}

#[derive(Debug, Clone)]
pub struct Grunnlag {
    pub aar: i32,
    pub selskap: Selskap,
    pub bank: Vec<Banklinje>,
    /// Fjorårets `regnskap.md`, når det finnes.
    pub fjor_md: Option<String>,
    pub svar: Svarliste,
    /// Linjene i fila fra megleren (`<år>/megler.csv`), når selskapet har en konto der.
    pub megler: Option<Vec<Meglerlinje>>,
}

// --- Reglene -------------------------------------------------------------------------

pub(crate) fn dato_no(iso: &str) -> String {
    match iso.split('-').collect::<Vec<_>>().as_slice() {
        [aa, mm, dd] => format!("{dd}.{mm}.{aa}"),
        _ => iso.to_string(),
    }
}

/// Et beløp i en tabell i regnskap.md: «12 500», eller «38,47» når det er øre.
fn t(ore: i64) -> String {
    kr(ore).trim_end_matches(" kr").to_string()
}

/// Det regnskap.md viser om salgssum selskapet har til gode for aksjer det har solgt.
#[derive(Default)]
struct Salgsdel {
    /// Aksjer solgt i året uten at noe av salgssummen er betalt: raden slik den står under
    /// «Fordringer» (på bokmål, med slaget eierpost og kostprisen), og salgssummen.
    ubetalt: Option<(String, i64)>,
    /// Det som sto til gode etter salg der en del ble betalt i året.
    delvis: i64,
}

/// Utbytte en eierpost har vedtatt i året og ikke betalt per 31.12.
struct TilGode {
    selskap: String,
    /// Eierandelen i hundredels prosent.
    andel: i64,
    belop: i64,
}

fn aksjeslag() -> Felt {
    Felt {
        id: "slag".into(),
        ledetekst: tr!("Hvilken linje i balansen står aksjene på?"),
        slag: Feltslag::Valg(vec![
            ("datter".into(), tr!("Aksjer i datterselskap (selskapet har kontroll, over 50 % av stemmene)")),
            ("tilknyttet".into(), tr!("Investeringer i tilknyttet selskap (betydelig innflytelse, normalt 20 % av stemmene eller mer, uten kontroll)")),
            ("andre".into(), tr!("Andre aksjer (under 20 % av stemmene)")),
        ]),
        valgfritt: false,
    }
}

/// Linjen i balansen, slik den står midt i en setning.
fn balanselinje(k: Kategori) -> String {
    match k {
        Kategori::Datter => tr!("aksjer i datterselskap"),
        Kategori::Tilknyttet => tr!("investeringer i tilknyttet selskap"),
        Kategori::Andre => tr!("andre aksjer"),
    }
}

/// En eierandel i hundredeler av en prosent, som «25» eller «33,5».
fn prosent(andel: i64) -> String {
    let tekst = format!("{}.{:02}", andel / 100, andel % 100);
    tekst.trim_end_matches('0').trim_end_matches('.').replace('.', ",")
}

/// Forholdet til låntakeren, slik det står i betegnelsene for et lån selskapet har gitt.
fn laantakerslag(k: Kategori) -> String {
    match k {
        Kategori::Datter => tr!("datterselskap"),
        Kategori::Tilknyttet => tr!("tilknyttet selskap"),
        Kategori::Andre => tr!("annet selskap"),
    }
}

/// Linjen i balansen et lån selskapet har gitt, står på.
fn utlaanslinje(k: Kategori) -> String {
    match k {
        Kategori::Datter => tr!("lån til foretak i samme konsern"),
        Kategori::Tilknyttet => tr!("lån til tilknyttet selskap"),
        Kategori::Andre => tr!("andre langsiktige fordringer"),
    }
}

/// Et selskap som har lånt penger av selskapet, med forholdet som avgjør linjen i balansen.
struct Laantaker {
    navn: String,
    org_nummer: String,
    kategori: Kategori,
}

/// Plassen til et forhold i lister med ett tall per forhold til låntakeren.
fn slagnr(k: Kategori) -> usize {
    match k {
        Kategori::Datter => 0,
        Kategori::Tilknyttet => 1,
        Kategori::Andre => 2,
    }
}

const UTLAANSKATEGORIER: [Kategori; 3] = [Kategori::Datter, Kategori::Tilknyttet, Kategori::Andre];

/// Grensene for meldingen om kontrollerte transaksjoner (skatteforvaltningsloven § 8-11):
/// fritaket gjelder bare når transaksjonene med nærstående selskaper i året er under 10 millioner
/// kroner, og mellomværendet ved årets slutt er under 25 millioner kroner
/// (skatteforvaltningsforskriften § 8-11-1 første ledd).
const KONTROLLERTE_TRANSAKSJONER: i64 = 10_000_000 * crate::modell::KRONE;
const KONTROLLERT_MELLOMVAERENDE: i64 = 25_000_000 * crate::modell::KRONE;

/// Det regnskap.md viser om lånet fra et annet selskap, utover det som står i balansen: rentene
/// som er lagt til lånet, og det som er gjort opp mot utbytte eller salgssum selskapet hadde
/// til gode hos långiveren (motregning). Ingen av delene er banklinjer.
#[derive(Default, Clone, Copy)]
struct Selskapslaansdel {
    /// Långiverne er i samme konsern som selskapet.
    konsern: bool,
    renter: i64,
    motregnet_utbytte: i64,
    motregnet_salgssum: i64,
}

impl Selskapslaansdel {
    fn motregnet(&self) -> i64 {
        self.motregnet_utbytte + self.motregnet_salgssum
    }
}

/// Det regnskap.md viser om lånet i banken, utover det som står i balansen.
#[derive(Default)]
struct Banklaansdel {
    /// Lånt i året.
    nytt: i64,
    /// Betalt til banken på lånet i året: avdrag, renter og gebyrer.
    betalt: i64,
    /// Renter og gebyrer banken har belastet lånet i året.
    renter: i64,
    /// Til noten om gjelden (regnskapsloven § 7-40): det som forfaller mer enn fem år etter
    /// 31.12, det som er sikret med pant, og den balanseførte verdien av det som er pantsatt.
    over_fem: i64,
    pant: i64,
    pantsatt: i64,
}

/// Det regnskap.md viser om lånene selskapet har gitt andre selskaper. Tallene står per
/// forhold til låntakeren (`slagnr`).
struct Utlaansdel<'a> {
    laantakere: &'a [Laantaker],
    /// Lånt ut i året.
    gitt: [i64; 3],
    /// Renter lagt til lånet i året, uten å gå over kontoen.
    lagt_til: [i64; 3],
}

impl Utlaansdel<'_> {
    fn navn(&self, k: Kategori) -> String {
        self.laantakere.iter().filter(|l| l.kategori == k).map(|l| l.navn.as_str()).collect::<Vec<_>>().join(", ")
    }
}

/// Låntakerne i selskap.yaml. Lånet står på linjen for forholdet til låntakeren ved utgangen
/// av året: et datterselskap, et tilknyttet selskap eller et annet selskap. Forholdet følger
/// eierposten med samme navn.
fn laantakere(s: &Selskap, aar: i32, aapning: &crate::modell::Aapning) -> Result<Vec<Laantaker>, String> {
    let mut ut = Vec::new();
    for (navn, org_nummer) in &s.laantakere {
        let poster: Vec<&crate::spor::Eierpost> = s.eierposter.iter().filter(|p| norm(&p.selskap) == norm(navn)).collect();
        if poster.iter().any(|p| p.solgt_aar == Some(aar)) {
            return Err(tr!(
                "Aksjene i {selskap} er solgt i {aar}, og selskapet står som låntaker i selskap.yaml. Et lån til et selskap som ikke lenger er et datterselskap eller et tilknyttet selskap, skal flyttes til en annen linje i balansen, og et lån som gjøres opp i salget, står ikke i bankeksporten. Ingen av delene fører Ekorn: en regnskapsfører må føre {aar}. Har selskapet ikke lånt {selskap} penger, tar du det ut av laantakere i selskap.yaml.",
                selskap = navn.clone(),
                aar
            ));
        }
        let eid = poster.iter().find(|p| p.solgt_aar.is_none() && p.kjopt_aar.is_none_or(|k| k <= aar));
        let kategori = match eid {
            Some(p) => p.kategori()?,
            None => Kategori::Andre,
        };
        if kategori != Kategori::Andre && eid.is_some_and(|p| p.kjopt_aar == Some(aar)) && aapning.utlaan_andre > 0 {
            return Err(tr!(
                "Aksjene i {selskap} er kjøpt i {aar}, og selskapet hadde {belop} i lån til andre selskaper 01.01. Sto lånet til {selskap} der, skal det flyttes til en annen linje i balansen nå. Det fører ikke Ekorn: en regnskapsfører må føre {aar}.",
                selskap = navn.clone(),
                aar,
                belop = kr(aapning.utlaan_andre)
            ));
        }
        ut.push(Laantaker { navn: navn.clone(), org_nummer: org_nummer.clone(), kategori });
    }
    for k in UTLAANSKATEGORIER {
        if aapning.utlaan(k) > 0 && !ut.iter().any(|l| l.kategori == k) {
            return Err(tr!(
                "Balansen 01.01.{aar} har {belop} på linjen «{linje}», men ingen av låntakerne i selskap.yaml er et slikt selskap ({slag}). Skriv hvem selskapet har lånt penger til under laantakere i selskap.yaml, med selskap og org_nummer. Linjen følger eierposten med samme navn: over 50 % er datterselskap, 20 % eller mer er tilknyttet selskap. Har eierandelen endret seg siden lånet ble gitt, skal lånet flyttes til en annen linje, og det fører ikke Ekorn.",
                aar,
                belop = kr(aapning.utlaan(k)),
                linje = utlaanslinje(k),
                slag = laantakerslag(k)
            ));
        }
    }
    Ok(ut)
}

/// Én rad under «Nedskrivning av aksjer» i regnskap.md: aksjene i ett selskap, og det de er
/// skrevet ned med fra kostpris.
struct Nedskrivning {
    selskap: String,
    kategori: Kategori,
    /// Nedskrevet 01.01.
    inn: i64,
    /// Skrevet ned i året.
    ned: i64,
    /// Ført tilbake i året.
    tilbake: i64,
    /// Gått ut i året fordi aksjene er solgt.
    salg: i64,
}

impl Nedskrivning {
    fn ved_slutt(&self) -> i64 {
        self.inn + self.ned - self.tilbake - self.salg
    }
}

/// Linjen i balansen eierposter av kategorien står på, slik den heter i regnskap.md.
fn eierpostlinje(k: Kategori) -> &'static str {
    match k {
        Kategori::Datter => "Aksjer i datterselskap",
        Kategori::Tilknyttet => "Investeringer i tilknyttet selskap",
        Kategori::Andre => "Andre aksjer",
    }
}

/// Nedskrivningene på aksjer i andre selskaper gjennom året, etter nummeret i `eierposter`.
#[derive(Default)]
struct Nedskrevet {
    /// Skrevet ned 01.01, fra fjorårets regnskap.
    foer: BTreeMap<usize, i64>,
    /// Gått ut i året fordi aksjene er solgt.
    ut_ved_salg: BTreeMap<usize, i64>,
}

impl Nedskrevet {
    /// Det eierposten er skrevet ned med nå.
    fn naa(&self, i: usize) -> i64 {
        self.foer.get(&i).copied().unwrap_or(0) - self.ut_ved_salg.get(&i).copied().unwrap_or(0)
    }

    /// Nedskrivningen på solgte aksjer er gått ut. Returnerer linjen til «Etter svar i veiviseren».
    fn gaatt_ut(&mut self, i: usize, ut: i64, selskap: &str) -> String {
        *self.ut_ved_salg.entry(i).or_default() += ut;
        format!("Nedskrivningen på aksjene i {selskap} som ble solgt ({}), er ført tilbake ved salget. Gevinsten eller tapet er regnet mot kostprisen.", kr(ut))
    }
}

/// Nedskrivningen som går ut når aksjer selges: samme del av eierpostens nedskrivning som av
/// kostprisen, og hele når resten selges. `nytt` er salget, og `salg` salgene i året før det.
/// `Ok(None)` når aksjene som selges, ikke er skrevet ned. `Err` når linjen har en nedskrivning
/// og Ekorn ikke kan se hvilke aksjer som er solgt.
fn nedskrivning_ut_ved_salg(g: &Grunnlag, b: &crate::modell::Balanse, salg: &[Salgslinje], nytt: &Salgslinje, nedskrevet: &Nedskrevet) -> Result<Option<(usize, i64)>, String> {
    let (_, kategori, kost) = nytt;
    if b.nedskrevet(*kategori) == 0 {
        return Ok(None);
    }
    let alle: Vec<Salgslinje> = salg.iter().cloned().chain([nytt.clone()]).collect();
    let solgte = g.selskap.solgte(g.aar, &alle);
    let Some(i) = solgte.last().copied().flatten() else {
        return Err(tr!("Aksjer på linjen «{linje}» er skrevet ned med {ned}, og Ekorn kan ikke se hvilke aksjer som er solgt: de som er skrevet ned, eller andre. Da vet ikke Ekorn om nedskrivningen skal ut. En regnskapsfører må føre {aar}.", linje = eierpostlinje(*kategori), ned = kr(b.nedskrevet(*kategori)), aar = g.aar));
    };
    let solgt_foer: i64 = solgte.iter().zip(salg).filter(|(post, _)| **post == Some(i)).map(|(_, (_, _, k))| k).sum();
    let igjen = g.selskap.eierposter[i].kostpris - solgt_foer;
    let ned = nedskrevet.naa(i);
    let ut = if *kost >= igjen { ned } else { (i128::from(ned) * i128::from(*kost) / i128::from(igjen)) as i64 };
    Ok((ut > 0).then_some((i, ut)))
}

/// Slaget eierpost, slik betegnelsene i transaksjonsloggen skriver det.
fn eierpostslag(k: Kategori) -> String {
    match k {
        Kategori::Datter => tr!("datterselskap"),
        Kategori::Tilknyttet => tr!("tilknyttet selskap"),
        Kategori::Andre => tr!("andre aksjer"),
    }
}

/// Betegnelsen i transaksjonsloggen, slik `spor::klassifiser` leser den. Loggen i
/// regnskap.md bruker den på bokmål (`sprak::med`); på skjermen følger den språket.
fn betegnelse(h: &Hendelse) -> String {
    use Hendelse::*;
    match *h {
        InnskuddEier { .. } => tr!("Lån fra aksjonær (innskudd)"),
        Kapitalforhoyelse { belop, overkurs } => tr!("Kapitalforhøyelse (aksjekapital {aksjekapital}, overkurs {overkurs})", aksjekapital = t(belop - overkurs).replace(' ', ""), overkurs = t(overkurs).replace(' ', "")),
        OverkursTilbakebetalt { .. } => tr!("Tilbakebetaling av innbetalt overkurs"),
        NedbetalingLaan { .. } => tr!("Lån fra aksjonær (nedbetaling)"),
        UtbetalingAvsetning { .. } => tr!("Avsatt utbytte (utbetaling)"),
        UtbytteVedtatt { .. } => tr!("Utbytte vedtatt i året"),
        UtbytteVedtattUbetalt { .. } => tr!("Utbytte vedtatt i året, ikke betalt"),
        UtbytteTilGode { andel, .. } if andel >= 2000 => tr!("Utbytte til gode fra datterselskap og tilknyttet selskap ({prosent} %)", prosent = prosent(andel)),
        UtbytteTilGode { andel, .. } => tr!("Utbytte til gode fra andre aksjer ({prosent} %)", prosent = prosent(andel)),
        FordringInnbetalt { .. } => tr!("Utbytte selskapet hadde til gode"),
        UtbytteMottatt { andel, .. } if andel >= 2000 => tr!("Utbytte fra datterselskap og tilknyttet selskap ({prosent} %)", prosent = prosent(andel)),
        UtbytteMottatt { andel, .. } => tr!("Utbytte fra andre aksjer ({prosent} %)", prosent = prosent(andel)),
        Renteinntekt { .. } => tr!("Andre finansinntekter"),
        Debetrente { .. } => tr!("Rentekostnader"),
        Driftskostnad { .. } => tr!("Andre driftskostnader"),
        KostnadUtenFradrag { .. } => tr!("Andre driftskostnader uten fradrag"),
        RenteAvSkatt { .. } => tr!("Renter på skatt uten fradrag"),
        SkattForMye { .. } | SkattTilbake { .. } => tr!("Skatt til gode"),
        RenteSkattTilbake { .. } => tr!("Renter på tilbakebetalt skatt"),
        SkattFastsattHoyere { .. } => tr!("Skatt fastsatt høyere enn avsatt"),
        SkattFastsattMotTilGode { .. } => tr!("For lite avsatt skatt, mot skatt til gode"),
        SkattFastsattTilbake { .. } | SkattFastsattLavere { .. } => tr!("Skatt fastsatt lavere enn avsatt"),
        Kjop { kategori: Kategori::Datter, .. } => tr!("Kjøp av eierpost (datterselskap)"),
        Kjop { kategori: Kategori::Tilknyttet, .. } => tr!("Kjøp av eierpost (tilknyttet selskap)"),
        Kjop { kategori: Kategori::Andre, .. } => tr!("Kjøp av eierpost (andre aksjer)"),
        Salg { kost, kategori: Kategori::Datter, .. } => tr!("Salg av eierpost (datterselskap, kostpris {kost})", kost = t(kost).replace(' ', "")),
        Salg { kost, kategori: Kategori::Tilknyttet, .. } => tr!("Salg av eierpost (tilknyttet selskap, kostpris {kost})", kost = t(kost).replace(' ', "")),
        Salg { kost, kategori: Kategori::Andre, .. } => tr!("Salg av eierpost (andre aksjer, kostpris {kost})", kost = t(kost).replace(' ', "")),
        SalgDelvisBetalt { kost, til_gode, kategori, .. } => tr!("Salg av eierpost ({slag}, kostpris {kost}, til gode {til_gode})", slag = eierpostslag(kategori), kost = t(kost).replace(' ', ""), til_gode = t(til_gode).replace(' ', "")),
        SalgPaaKreditt { kost, kategori, .. } => tr!("Salgssum til gode for solgt eierpost ({slag}, kostpris {kost})", slag = eierpostslag(kategori), kost = t(kost).replace(' ', "")),
        SalgssumInnbetalt { .. } => tr!("Salgssum selskapet hadde til gode"),
        SkattBetalt { .. } => tr!("Betalbar skatt"),
        SkattIkkeKrevd { .. } => tr!("Betalbar skatt som ikke kreves inn"),
        LeverandorBetalt { .. } => tr!("Leverandørgjeld"),
        LaanFraSelskap { .. } => tr!("Lån fra selskap (innbetaling)"),
        NedbetalingSelskapslaan { .. } => tr!("Lån fra selskap (nedbetaling)"),
        RenterSelskapslaan { konsern: true, .. } => tr!("Renter på lån fra selskap i samme konsern"),
        RenterSelskapslaan { .. } => tr!("Renter på lån fra selskap"),
        RenterLagtTilLaan { konsern: true, .. } => tr!("Renter lagt til lånet fra selskap i samme konsern"),
        RenterLagtTilLaan { .. } => tr!("Renter lagt til lånet fra selskap"),
        FordringMotregnet { .. } => tr!("Utbytte til gode gjort opp mot lånet fra selskap"),
        SalgssumMotregnet { .. } => tr!("Salgssum til gode gjort opp mot lånet fra selskap"),
        BanklaanOpptatt { .. } => tr!("Lån i banken (nytt lån)"),
        BanklaanBetalt { .. } => tr!("Lån i banken (betaling)"),
        RenterBanklaan { .. } => tr!("Renter og gebyrer på lånet i banken"),
        RenterPaaloept { .. } => tr!("Påløpte renter på lånet i banken"),
        UtsattSkattefordel { .. } => tr!("Endring i utsatt skattefordel"),
        LaanGitt { kategori, .. } => tr!("Lån til {laantaker} (utbetaling)", laantaker = laantakerslag(kategori)),
        UtlaanNedbetalt { kategori, .. } => tr!("Lån til {laantaker} (nedbetaling)", laantaker = laantakerslag(kategori)),
        RenterUtlaan { kategori, .. } => tr!("Renter på lån til {laantaker}", laantaker = laantakerslag(kategori)),
        RenterLagtTilUtlaan { kategori, .. } => tr!("Renter lagt til lånet til {laantaker}", laantaker = laantakerslag(kategori)),
        TilMegler { .. } => tr!("Overføring til konto hos megler"),
        FraMegler { .. } => tr!("Overføring fra konto hos megler"),
        KjopMarked { .. } => tr!("Kjøp av børsnoterte aksjer"),
        SalgMarked { kost, nedskrevet, .. } => tr!("Salg av børsnoterte aksjer (kostpris {kost}, nedskrevet {ned})", kost = t(kost).replace(' ', ""), ned = t(nedskrevet).replace(' ', "")),
        UtbytteMarked { .. } => tr!("Utbytte fra børsnoterte aksjer"),
        KildeskattMarked { .. } => tr!("Kildeskatt på utbytte fra utlandet"),
        RenteMegler { .. } => tr!("Renter på konto hos megler"),
        KostnadMegler { .. } => tr!("Gebyr hos megler"),
        NedskrivningMarked { .. } => tr!("Nedskrivning av børsnoterte aksjer til markedsverdi"),
        ReverseringMarked { .. } => tr!("Reversering av nedskrivning av børsnoterte aksjer"),
        NedskrivningEierpost { kategori, .. } => tr!("Nedskrivning av aksjer til virkelig verdi ({slag})", slag = eierpostslag(kategori)),
        ReverseringEierpost { kategori, .. } => tr!("Nedskrivning av aksjer ført tilbake ({slag})", slag = eierpostslag(kategori)),
        Aarsslutt { .. } => tr!("Årsavslutning"),
    }
}

/// Kontrollerer hva slags utbytte et vedtak i året var, mot datoen årsregnskapet for
/// fjoråret ble godkjent. Et svar fra før Ekorn spurte om dette (uten «slag») godtas: da
/// sier verken loggen eller protokollen noe om det. `forslag_fjor` er styrets forslag for fjoråret:
/// det er det ordinære utbyttet, og står alt avsatt.
fn utbyttevedtak(svar: Option<&Svar>, aar: &str, vedtak: &str, forslag_fjor: i64) -> Result<(), String> {
    let Some(svar) = svar else { return Ok(()) };
    let (slag, godkjent) = (svar.felt.get("slag").map(String::as_str), svar.felt.get("fjor_godkjent"));
    if slag.is_none() && godkjent.is_none() {
        return Ok(());
    }
    let fjoraar = aar.parse::<i32>().unwrap_or(0) - 1;
    let godkjent = godkjent.and_then(|d| iso_dato(d)).ok_or_else(|| tr!("Oppgi datoen generalforsamlingen godkjente årsregnskapet for {fjoraar} (DD.MM.ÅÅÅÅ). Den står i protokollen fra det møtet.", fjoraar))?;
    if !godkjent.starts_with(&format!("{aar}-")) {
        return Err(tr!("Årsregnskapet for {fjoraar} kan bare godkjennes etter at {fjoraar} er slutt, altså i {aar}. {godkjent} er ikke i {aar}.", fjoraar, aar, godkjent = dato_no(&godkjent)));
    }
    if godkjent.as_str() > vedtak {
        return Err(tr!("Årsregnskapet for {fjoraar} ble godkjent {godkjent}, etter vedtaket {vedtak}. Et utbytte i løpet av året bygger på sist godkjente årsregnskap (aksjeloven § 8-1), og det var da regnskapet for året før. Det fører ikke Ekorn: avklar med regnskapsfører.", fjoraar, godkjent = dato_no(&godkjent), vedtak = dato_no(vedtak)));
    }
    match slag {
        Some("ordinaert") if forslag_fjor > 0 => Err(tr!("Det ordinære utbyttet for {fjoraar} er styrets forslag på {forslag}, og det står alt som avsatt utbytte. Ekorn har det med, betalt eller ikke, så det skal ikke føres en gang til. Er det dette utbyttet du mener, velg «Utbetaling av utbyttet som ble avsatt i fjor» på banklinja, eller «Nei» i sjekklista.", fjoraar, forslag = kr(forslag_fjor))),
        Some("ordinaert") if godkjent != vedtak => Err(tr!("Et ordinært utbytte vedtas på den generalforsamlingen som godkjenner årsregnskapet (aksjeloven § 5-5). Du har oppgitt {godkjent} for godkjenningen og {vedtak} for vedtaket. Ble utbyttet vedtatt på en senere generalforsamling, er det et tilleggsutbytte.", godkjent = dato_no(&godkjent), vedtak = dato_no(vedtak))),
        Some("ordinaert" | "tillegg") => Ok(()),
        _ => Err(tr!("Velg om utbyttet var ordinært utbytte for {fjoraar} eller et tilleggsutbytte.", fjoraar)),
    }
}

/// Vedtaket eieren har oppgitt i feltene til et svar.
fn vedtak_fra(svar: &Svar, belop: i64) -> Option<crate::dokumenter::Vedtak> {
    Some(crate::dokumenter::Vedtak { belop, dato: iso_dato(svar.felt.get("vedtaksdato")?)?, slag: svar.felt.get("slag").cloned(), fjor_godkjent: svar.felt.get("fjor_godkjent").and_then(|d| iso_dato(d)) })
}

/// Feltene som sier når et utbytte ble vedtatt, og hva slags utbytte det var.
fn vedtaksfelt(fjoraar: i32) -> Vec<Felt> {
    vec![
        Felt { id: "vedtaksdato".into(), ledetekst: tr!("Datoen generalforsamlingen vedtok utbyttet"), slag: Feltslag::Dato, valgfritt: false },
        Felt {
            id: "slag".into(),
            ledetekst: tr!("Hva slags utbytte var det?"),
            slag: Feltslag::Valg(vec![
                ("ordinaert".into(), tr!("Ordinært utbytte for {fjoraar}, vedtatt da årsregnskapet for {fjoraar} ble godkjent", fjoraar)),
                ("tillegg".into(), tr!("Tilleggsutbytte, vedtatt senere på grunnlag av årsregnskapet for {fjoraar}", fjoraar)),
            ]),
            valgfritt: false,
        },
        Felt { id: "fjor_godkjent".into(), ledetekst: tr!("Datoen generalforsamlingen godkjente årsregnskapet for {fjoraar}", fjoraar), slag: Feltslag::Dato, valgfritt: false },
    ]
}

/// Det som ble vedtatt i året av utbyttet som sto avsatt 01.01, ifølge svaret. `betalt` er
/// utbetalingene mot avsetningen, og `vedtak` utbyttene som er ført som vedtatt i året.
fn avsatt_vedtatt(svar: &Svar, aar: i32, avsatt: i64, betalt: &[(&str, i64)], vedtak: &[crate::dokumenter::Vedtak]) -> Result<Option<crate::dokumenter::Utbytte>, String> {
    let belop = match svar.valg.as_str() {
        "foer" => return Ok(None),
        "noe" => svar.belop("belop").filter(|b| (1..avsatt).contains(b)).ok_or_else(|| tr!("Oppgi hvor mye av {avsatt} som ble vedtatt i {aar}: mer enn 0 og mindre enn hele beløpet.", avsatt = kr(avsatt), aar))?,
        _ => avsatt,
    };
    let dato = svar.felt.get("vedtaksdato").and_then(|d| iso_dato(d)).ok_or_else(|| tr!("Oppgi datoen generalforsamlingen vedtok utbyttet (DD.MM.ÅÅÅÅ). Den står i protokollen."))?;
    if !dato.starts_with(&format!("{aar}-")) {
        return Err(tr!("Vedtaket er datert {vedtak}, som ikke er i {aar}. Her gjelder det bare utbytte vedtatt i {aar}.", vedtak = dato_no(&dato), aar));
    }
    if vedtak.iter().any(|v| v.dato == dato) {
        return Err(tr!("Du har også ført et utbytte vedtatt {dato} som nytt utbytte i {aar}. Er det utbyttet som sto avsatt 01.01, er det ført to ganger: ta tilbake det svaret, og svar at utbetalingen gjelder det avsatte utbyttet. Var det to utbytter på samme møte, avklar med regnskapsfører.", dato = dato_no(&dato), aar));
    }
    // Det som er betalt før møtet, må være dekket av det som ble vedtatt tidligere.
    let mut sum = 0;
    for (dag, b) in betalt.iter().filter(|(dag, _)| *dag < dato.as_str()) {
        sum += b;
        if sum > avsatt - belop {
            return Err(tr!("Vedtaket er datert {vedtak}, etter utbetalingen {utbetalt}. Et utbytte må være vedtatt før det betales ut (aksjeloven § 8-2). Var det ikke vedtatt da, er utbetalingen noe annet: avklar med regnskapsfører.", vedtak = dato_no(&dato), utbetalt = dato_no(dag)));
        }
    }
    Ok(Some(crate::dokumenter::Utbytte { dato, belop }))
}

/// Et utbytte vedtatt i året som ikke var betalt 31.12: vedtaket, og om betalingsdagen er etter
/// 31.12. `Err` er en melding til brukeren.
fn ubetalt_vedtak(svar: &Svar, aar: i32, tilstand: &Tilstand, forslag_fjor: i64, forhoyet: i64) -> Result<(crate::dokumenter::Vedtak, bool), String> {
    let belop = svar.belop("belop").filter(|b| *b > 0).ok_or_else(|| tr!("Oppgi hvor mye av utbyttet som ikke var betalt 31.12, som et beløp i kroner over 0."))?;
    let vedtak = vedtak_fra(svar, belop).ok_or_else(|| tr!("Oppgi datoen generalforsamlingen vedtok utbyttet (DD.MM.ÅÅÅÅ). Den står i protokollen."))?;
    if !vedtak.dato.starts_with(&format!("{aar}-")) {
        return Err(tr!("Vedtaket er datert {vedtak}, som ikke er i {aar}. Her gjelder det bare utbytte vedtatt i {aar}.", vedtak = dato_no(&vedtak.dato), aar));
    }
    utbyttevedtak(Some(svar), &aar.to_string(), &vedtak.dato, forslag_fjor)?;
    let forfall = svar.felt.get("betalingsdag").and_then(|d| iso_dato(d)).ok_or_else(|| tr!("Oppgi dagen utbyttet skulle betales (DD.MM.ÅÅÅÅ). Den står i protokollen."))?;
    if forfall < vedtak.dato {
        return Err(tr!("Betalingsdagen {forfall} er før vedtaket {vedtak}. Se etter i protokollen.", forfall = dato_no(&forfall), vedtak = dato_no(&vedtak.dato)));
    }
    let seneste = chrono::NaiveDate::parse_from_str(&vedtak.dato, "%Y-%m-%d").ok().and_then(|d| d.checked_add_months(chrono::Months::new(6)));
    if seneste.is_some_and(|s| forfall > s.format("%Y-%m-%d").to_string()) {
        return Err(tr!("Betalingsdagen {forfall} er mer enn seks måneder etter vedtaket {vedtak}, og det kan den ikke være (aksjeloven § 8-3). Se etter i protokollen, og avklar med regnskapsfører hvis den sier det.", forfall = dato_no(&forfall), vedtak = dato_no(&vedtak.dato)));
    }
    if tilstand.utfoer(&Hendelse::UtbytteVedtattUbetalt { belop }).is_none() {
        return Err(uten_dekning(tilstand, belop, aar, forhoyet));
    }
    let ikke_forfalt = !forfall.starts_with(&format!("{aar}-"));
    Ok((vedtak, ikke_forfalt))
}

/// Det regnskap.md viser om kontoen hos megleren.
struct Meglerdel<'a> {
    portefolje: &'a Portefolje,
    /// Markedsverdien 31.12 per ISIN, slik eieren oppga den.
    verdier: &'a BTreeMap<String, i64>,
    /// Verdipapirene som er andeler i aksjefond, etter ISIN.
    fond: &'a BTreeSet<String>,
    /// Verdsettingen 31.12: det som er ført tilbake, og det som er skrevet ned.
    reversert: i64,
    nedskrevet: i64,
}

// --- Fjoråret ------------------------------------------------------------------------

/// Linjene i fjorårets resultatregnskap. Navnet vises med `sprak::tr`.
const FJORLINJER_MEGLER: [(&str, &str); 2] = [
    ("nedskrivning_av_finansielle_eiendeler", crate::n_!("Nedskrivning av finansielle eiendeler")),
    ("reversering_av_nedskrivning", crate::n_!("Reversering av nedskrivning av finansielle eiendeler")),
];

/// Renter til et selskap i samme konsern har sin egen linje i resultatet (rskl. § 6-1).
const FJORLINJE_KONSERN: (&str, &str) = (spor::KONSERNRENTE, crate::n_!("Rentekostnad til foretak i samme konsern"));

/// Linjene i fjorårets resultatregnskap som eieren oppgir det første året. Linjene for
/// børsnoterte aksjer er bare med når selskapet har en konto hos megler, og linjen for renter
/// til konsernselskap bare når selskapet skyldte et selskap i samme konsern penger 01.01.
fn fjorlinjer(megler: bool, konsernlaan: bool) -> Vec<(&'static str, &'static str)> {
    FJORLINJER.iter().chain(FJORLINJER_MEGLER.iter().filter(|_| megler)).chain(std::iter::once(&FJORLINJE_KONSERN).filter(|_| konsernlaan)).copied().collect()
}

const FJORLINJER: [(&str, &str); 8] = [
    ("andre_driftskostnader", crate::n_!("Andre driftskostnader")),
    ("utbytte_fra_datterselskap", crate::n_!("Utbytte fra datterselskap og tilknyttet selskap")),
    ("utbytte_fra_andre_aksjer", crate::n_!("Utbytte fra andre aksjer")),
    ("gevinst_ved_realisasjon_av_aksjer", crate::n_!("Gevinst ved realisasjon av aksjer")),
    ("andre_finansinntekter", crate::n_!("Andre finansinntekter (renteinntekter)")),
    ("rentekostnader", crate::n_!("Rentekostnader")),
    ("tap_ved_realisasjon_av_aksjer", crate::n_!("Tap ved realisasjon av aksjer")),
    ("skattekostnad", crate::n_!("Skattekostnad")),
];

/// Det som skjer når året står fordi fila fra megleren mangler.
fn uten_meglerfil(aar: i32) -> String {
    tr!("Dette skjer nå:\n- Svarene dine er lagret, og ingenting er gått tapt.\n- Legg ved fila med bevegelsene hos megleren i {aar}: ekorn foer {aar} --megler <fil>. Da går veiviseren videre.\n- Er det noe annet enn aksjer i norske børsnoterte selskaper på kontoen, må en regnskapsfører føre {aar}. Gi dem det Ekorn har kommet fram til så langt: ekorn gjennomgang {aar}.\n- Var svaret feil, ta det tilbake og svar på nytt.", aar)
}

/// Det selskapet hadde hos megler ved inngangen til året (innskuddet og aksjene til bokført
/// verdi), når fila fra megleren ikke er lagt inn. Da føres ikke året før fila er der.
/// `None` når fila er der, når det ikke sto noe hos megler, og når fjoråret ikke kan leses.
pub fn hos_megler_uten_fil(g: &Grunnlag) -> Option<i64> {
    if g.megler.is_some() {
        return None;
    }
    let (innskudd, kost, nedskrevet) = match g.fjor_md.as_deref() {
        Some(md) => {
            let fjor = spor::les_regnskap(md).ok()?;
            let (partier, nedskrevet) = spor::beholdning(&fjor).ok()?;
            let p = Portefolje::ny(partier, nedskrevet).ok()?;
            (spor::rapportert(&fjor).into_iter().find(|(k, _)| *k == "innskudd_hos_megler").map_or(0, |(_, v)| v), p.kost(), p.nedskrevet())
        }
        None => {
            let a = &g.selskap.aapning;
            (a.megler, a.marked, a.marked_ned)
        }
    };
    (innskudd != 0 || kost != 0).then_some(innskudd + kost - nedskrevet)
}

fn enkelt(id: &str, tittel: String, tekst: String, hjelp: Vec<String>, valg: Vec<Valg>) -> Spoersmaal {
    Spoersmaal { id: id.into(), gjelder: String::new(), tittel, tekst, hjelp, lov: Vec::new(), valg, feil: None }
}

/// Merknadene, både slik eieren ser dem og slik de står i regnskap.md (alltid bokmål).
#[derive(Default)]
struct Merknader {
    vist: Vec<String>,
    md: Vec<String>,
}

impl Merknader {
    fn legg(&mut self, tekst: impl Fn() -> String) {
        self.md.push(sprak::med(Sprak::Nb, &tekst));
        self.vist.push(tekst());
    }
}

// --- Kjøringen -----------------------------------------------------------------------

/// Det eieren må gjøre med `selskap.yaml` etter et salg. En post som er helt solgt, blir stående
/// med salgsåret: åpningsbalansen bygger på den. Teksten er den samme før og etter at
/// salgsåret er skrevet inn, så et år som er ført, ikke må føres på nytt av den grunn.
fn salgsmerknader(g: &Grunnlag, salg: &[Salgslinje], slutt: &Tilstand, merknader: &mut Merknader) {
    let aar = g.aar;
    let eier = g.selskap.eierposter_31_12(aar, salg);
    if !salg.is_empty() {
        for (_, p) in g.selskap.eid_i(aar) {
            let selskap = &p.selskap;
            match eier.iter().find(|(e, _)| std::ptr::eq(*e, p)) {
                None => merknader.legg(|| tr!("Aksjene i {selskap} er solgt. La eierposten stå i selskap.yaml, for åpningsbalansen bygger på den, og skriv solgt_aar: {aar} på den («Salgsår» i skjemaet).", selskap, aar)),
                Some((_, rest)) if *rest < p.kostpris => merknader.legg(|| tr!("En del av aksjene i {selskap} er solgt. Når {aar} er låst, setter du kostprisen i selskap.yaml til {rest} og retter eierandelen. Ikke gjør det før: åpningsbalansen bygger på det som står der nå.", selskap, aar, rest = kr(*rest))),
                Some(_) => {}
            }
        }
    }
    let b = &slutt.bal;
    let (liste, balanse) = (eier.iter().map(|(_, rest)| rest).sum::<i64>(), b.datter + b.tilknyttet + b.andre);
    if liste != balanse {
        merknader.legg(|| {
            // Med salg i året bygger åpningsbalansen fortsatt på den gamle kostprisen.
            let del_solgt = if salg.is_empty() { tr!("Er en del solgt, setter du ned kostprisen.") } else { tr!("Er en del solgt, setter du ned kostprisen når {aar} er låst, ikke før.", aar) };
            tr!("Eierpostene i selskap.yaml har kostpris {liste} per 31.12.{aar}, men i regnskapet er det {balanse}. Er en av dem solgt, skriver du solgt_aar på den. {del_solgt} Er noe kjøpt, legger du det til. Noten om aksjer blir ikke riktig før det stemmer.", del_solgt, liste = kr(liste), balanse = kr(balanse), aar)
        });
    }
}

/// Aksjene i et selskap står på linjen eierandelen gir (regnskapsloven §§ 1-3 og 1-4). Stemmer
/// summen av eierpostene med regnskapet, men ikke linje for linje, har en eierpost krysset en av
/// grensene. Flyttingen mellom linjene fører ikke Ekorn: teksten her stopper året.
fn linjeavvik(g: &Grunnlag, salg: &[Salgslinje], slutt: &Tilstand) -> Option<String> {
    let aar = g.aar;
    let mut liste: BTreeMap<u16, i64> = BTreeMap::new();
    for (p, rest) in g.selskap.eierposter_31_12(aar, salg) {
        *liste.entry(p.kategori().ok()?.konto()).or_default() += rest;
    }
    let b = &slutt.bal;
    let linjer = [(Kategori::Datter, b.datter), (Kategori::Tilknyttet, b.tilknyttet), (Kategori::Andre, b.andre)];
    let i_lista = |k: Kategori| liste.get(&k.konto()).copied().unwrap_or(0);
    if linjer.iter().map(|(k, _)| i_lista(*k)).sum::<i64>() != linjer.iter().map(|(_, v)| v).sum::<i64>() {
        return None;
    }
    let avvik: Vec<String> = linjer.iter().filter(|(k, v)| i_lista(*k) != *v).map(|(k, v)| tr!("«{linje}»: {liste} i selskap.yaml og {balanse} i regnskapet", linje = eierpostlinje(*k), liste = kr(i_lista(*k)), balanse = kr(*v))).collect();
    if avvik.is_empty() {
        return None;
    }
    Some(tr!(
        "Eierpostene i selskap.yaml står ikke på de samme linjene som aksjene gjør i regnskapet 31.12.{aar}. {avvik}. Aksjene i et selskap står på linjen eierandelen gir: «Aksjer i datterselskap» når selskapet har bestemmende innflytelse (flertallet av stemmene), «Investeringer i tilknyttet selskap» fra 20 % av stemmene, ellers «Andre aksjer» (regnskapsloven §§ 1-3 og 1-4). Har en eierpost krysset en av grensene, ved kjøp eller salg, skal aksjene flyttes til en annen linje i balansen. Den flyttingen fører ikke Ekorn.",
        aar,
        avvik = avvik.join(". ")
    ))
}

struct Ubetalt {
    leverandoer: String,
    fakturadato: String,
    belop: i64,
}

/// Kjører veiviseren så langt svarene rekker.
pub fn kjor(g: &Grunnlag) -> Result<Veiviser, String> {
    let aar = g.aar;
    let fjoraar = aar - 1;
    let kapitalendring = g.selskap.kapitalendring_i(aar)?.cloned();
    let assistent = g.svar.0.iter().filter(|s| s.assistent).map(|s| s.id.clone()).collect();
    let mut vv = Veiviser { aar, steg_i_alt: g.bank.len() + ARSSLUTT_STEG, banklinjer: g.bank.len(), assistent, ..Veiviser::default() };
    let fjor = g.fjor_md.as_deref().map(spor::les_regnskap).transpose().map_err(|e| format!("{fjoraar}/regnskap.md: {e}"))?;
    if let Some(f) = fjor.as_ref().filter(|f| f.aar != fjoraar) {
        return Err(tr!("{fjoraar}/regnskap.md gjelder {gjelder}, ikke {fjoraar}. Legg riktig års regnskap i mappa {fjoraar}.", fjoraar, gjelder = f.aar));
    }
    let mut fjortall: BTreeMap<&str, i64> = fjor.as_ref().map(|f| spor::rapportert(f).into_iter().collect()).unwrap_or_default();
    // Et fjorår ført før linjen for tilknyttet selskap fantes, har slike eierposter under
    // andre aksjer. Kostprisen flyttes til linjen sin, også i sammenligningstallene
    // (rskl. § 6-6 første ledd).
    let mut omarbeidet = 0;
    if fjor.is_some() && !fjortall.contains_key("investeringer_i_tilknyttet_selskap") {
        let andre = fjortall.get("andre_aksjer").copied().unwrap_or(0);
        let mut tilknyttet = 0;
        for (_, p) in g.selskap.eid_i(aar).filter(|(_, p)| p.kjopt_aar != Some(aar)) {
            match p.kategori() {
                Ok(Kategori::Tilknyttet) => tilknyttet += p.kostpris,
                Ok(_) => {}
                Err(feil) if andre > 0 => return Err(feil),
                Err(_) => {}
            }
        }
        if tilknyttet > andre {
            return Err(tr!("Eierpostene i selskap.yaml som er tilknyttet selskap (20 % eller mer), har kostpris {tilknyttet}, men andre aksjer i {fjoraar}/regnskap.md er {andre}. Ekorn kan ikke avgjøre hva som skal flyttes til linjen «Investeringer i tilknyttet selskap». Sjekk eierpostene og kostprisene i selskap.yaml, og avklar med regnskapsfører.", tilknyttet = kr(tilknyttet), andre = kr(andre), fjoraar));
        }
        if tilknyttet > 0 {
            fjortall.insert("investeringer_i_tilknyttet_selskap", tilknyttet);
            fjortall.insert("andre_aksjer", andre - tilknyttet);
            omarbeidet = tilknyttet;
        }
    }

    // Åpningsbalansen: fjorårets utgående balanse, ellers selskap.yaml.
    let mut aapning = match &fjor {
        Some(fjoraaret) => {
            let f = |k: &str| fjortall.get(k).copied().unwrap_or(0);
            // Utbytte til gode og salgssum til gode står på samme linje i balansen. Delingen
            // står under «Fordringer» i fjorårets regnskap.
            let salgssum = crate::regnskap::tall(&fjoraaret.fordringer, 1, "salgssum til gode 31.12").unwrap_or(0);
            if salgssum < 0 || salgssum > f("kortsiktige_fordringer") {
                return Err(tr!("«Salgssum til gode 31.12» i {fjoraar}/regnskap.md er {salgssum}, men «Kortsiktige fordringer» der er {linje}. Rett {fjoraar}/regnskap.md før året føres.", fjoraar, salgssum = kr(salgssum), linje = kr(f("kortsiktige_fordringer"))));
            }
            // Linjene for aksjer viser kostprisen minus nedskrivningen. Nedskrivningen står
            // under «Nedskrivning av aksjer» i fjorårets regnskap, og kostprisen er summen.
            let mut ned = crate::modell::Aapning::default();
            for rad in spor::nedskrivningsrader(fjoraaret).map_err(|e| format!("{fjoraar}/regnskap.md: {e}"))? {
                *ned.nedskrevet(rad.kategori) += rad.ut;
            }
            crate::modell::Aapning { ned_datter: ned.ned_datter, ned_tilknyttet: ned.ned_tilknyttet, ned_andre: ned.ned_andre, bank: f("bankinnskudd"), fordring: f("kortsiktige_fordringer") - salgssum, salgssum, datter: f("aksjer_i_datterselskap") + ned.ned_datter, tilknyttet: f("investeringer_i_tilknyttet_selskap") + ned.ned_tilknyttet, andre: f("andre_aksjer") + ned.ned_andre, utlaan_datter: f("laan_til_foretak_i_samme_konsern"), utlaan_tilknyttet: f("laan_til_tilknyttet_selskap"), utlaan_andre: f("andre_langsiktige_fordringer"), skattefordel: f("utsatt_skattefordel"), aksjekapital: f("aksjekapital"), overkurs: f("overkursfond"), annen_ek: f("annen_egenkapital"), laan: f("laan_fra_aksjonaer"), andre_laan: f("andre_langsiktige_laan"), banklaan: f("gjeld_til_kredittinstitusjoner"), paalopt: f("paaloepte_renter"), lev: f("leverandoergjeld"), skatt: f("betalbar_skatt"), avsatt: f("avsatt_utbytte"), fremfoert: f("underskudd_til_fremfoering_neste_aar"), ..Default::default() }
        }
        None => {
            for p in &g.selskap.eierposter {
                p.kategori()?;
            }
            g.selskap.uten_kapitalendring_foer(aar)?;
            g.selskap.aapning_for(aar)
        }
    };
    // Det aksjene i hvert selskap var skrevet ned med 01.01, etter nummeret i eierposter.
    let mut ned_eierposter = Nedskrevet::default();
    if fjor.is_none() {
        // Det første året: nedskrivningen står på eierposten i selskap.yaml.
        for (i, p) in g.selskap.eid_i(aar).filter(|(_, p)| p.kjopt_aar.is_none() && p.nedskrevet != 0) {
            if g.selskap.eid_i(aar).filter(|(_, andre)| norm(&andre.selskap) == norm(&p.selskap)).count() > 1 {
                return Err(tr!("Aksjene i {selskap} står som flere eierposter i selskap.yaml. Da kan ikke Ekorn følge nedskrivningen fra år til år, og fører den ikke. En regnskapsfører må føre {aar}.", selskap = p.selskap, aar));
            }
            ned_eierposter.foer.insert(i, p.nedskrevet);
        }
    }
    if let Some(f) = &fjor {
        for rad in spor::nedskrivningsrader(f).map_err(|e| format!("{fjoraar}/regnskap.md: {e}"))?.into_iter().filter(|rad| rad.ut != 0) {
            let treff: Vec<usize> = g.selskap.eid_i(aar).filter(|(_, p)| p.kjopt_aar != Some(aar) && norm(&p.selskap) == norm(&rad.selskap)).map(|(i, _)| i).collect();
            let [i] = treff[..] else {
                return Err(tr!("Aksjene i {selskap} er skrevet ned med {ned} i {fjoraar}/regnskap.md, men Ekorn finner ikke akkurat én eierpost med det navnet i selskap.yaml. Sjekk navnet på eierposten der.", selskap = rad.selskap, ned = kr(rad.ut), fjoraar));
            };
            let post = &g.selskap.eierposter[i];
            if post.kategori()? != rad.kategori {
                return Err(tr!("Aksjene i {selskap} er skrevet ned i {fjoraar}/regnskap.md, og sto da på en annen linje i balansen enn den eierandelen i selskap.yaml gir nå. Aksjer som bytter linje mens de er skrevet ned, fører ikke Ekorn. Avklar med regnskapsfører.", selskap = rad.selskap, fjoraar));
            }
            let ned = ned_eierposter.foer.entry(i).or_default();
            *ned += rad.ut;
            if *ned > post.kostpris {
                return Err(tr!("Aksjene i {selskap} er skrevet ned med {ned} i {fjoraar}/regnskap.md, men kostprisen i selskap.yaml er {kost}. Rett kostprisen i selskap.yaml, eller {fjoraar}/regnskap.md, før året føres.", selskap = rad.selskap, ned = kr(*ned), kost = kr(post.kostpris), fjoraar));
            }
        }
    }
    // Det selskapet har hos megleren ved inngangen til året: fjorårets beholdning, ellers selskap.yaml.
    let kilde = if fjor.is_some() { format!("{fjoraar}/regnskap.md") } else { "selskap.yaml".to_string() };
    let (partier, nedskrevet) = match &fjor {
        Some(f) => spor::beholdning(f).map_err(|e| format!("{kilde}: {e}"))?,
        None => (g.selskap.boers.clone(), g.selskap.boers_nedskrevet.clone()),
    };
    let mut portefolje = Portefolje::ny(partier, nedskrevet).map_err(|e| format!("{kilde}: {e}"))?;
    if fjor.is_some() {
        aapning.megler = fjortall.get("innskudd_hos_megler").copied().unwrap_or(0);
        (aapning.marked, aapning.marked_ned) = (portefolje.kost(), portefolje.nedskrevet());
        let bokfoert = fjortall.get("markedsbaserte_aksjer").copied().unwrap_or(0);
        if aapning.marked - aapning.marked_ned != bokfoert {
            return Err(tr!("«Markedsbaserte aksjer» i {fjoraar}/regnskap.md er {bokfoert}, men «Partier 31.12» og «Beholdning 31.12» der gir {beholdning}. Rett {fjoraar}/regnskap.md før året føres.", fjoraar, bokfoert = kr(bokfoert), beholdning = kr(aapning.marked - aapning.marked_ned)));
        }
    }
    let (eiendeler, ek_gjeld) = (aapning.eiendeler(), aapning.egenkapital_og_gjeld());
    let avvik = ek_gjeld - eiendeler;
    if eiendeler != ek_gjeld {
        let (eiendeler, ek_gjeld) = (kr(eiendeler), kr(ek_gjeld));
        return Err(if fjor.is_some() {
            tr!("Åpningsbalansen går ikke opp: eiendeler er {eiendeler}, egenkapital og gjeld er {ek_gjeld}. Rett {fjoraar}/regnskap.md før året føres. Er fjoråret låst, er fila endret etter låsingen: ekorn kontroller viser hva, og fila skal da legges tilbake slik den var.", eiendeler, ek_gjeld, fjoraar)
        } else {
            let grunn = tr!("Åpningsbalansen går ikke opp: eiendeler er {eiendeler}, egenkapital og gjeld er {ek_gjeld}. Fyll inn åpningsbalansen («Fyll inn åpningsbalansen» på oversikten, eller aapningsbalanse og eierposter i selskap.yaml) før året føres.", eiendeler, ek_gjeld);
            let hint = g.selskap.ukjente_felt().unwrap_or_else(|| aapning_hint(&aapning, avvik, fjoraar));
            format!("{grunn} {hint}")
        });
    }

    // Kontoen hos megleren. Sto det noe der 01.01, kan ikke året føres uten fila derfra.
    if g.megler.is_none() && (aapning.megler != 0 || aapning.marked != 0) {
        return Err(tr!(
            "Selskapet hadde {belop} hos megler 01.01.{aar}, i innskudd og børsnoterte aksjer. Legg ved fila med bevegelsene hos megleren i {aar}: ekorn foer {aar} --megler <fil>. Skjedde det ingenting der i året, skal fila bare ha overskriften.",
            belop = kr(aapning.megler + aapning.marked - aapning.marked_ned),
            aar
        ));
    }
    // Linjene fra megleren fører Ekorn selv. Alt kontrolleres før det første spørsmålet: en feil
    // i fila rettes der, og skal ikke dukke opp midt i året.
    let meglerlinjer: &[Meglerlinje] = g.megler.as_deref().unwrap_or(&[]);
    let par = crate::megler::par_overfoeringer(&g.bank, meglerlinjer)?;
    let mut meglerhendelser = Vec::new();
    let mut hos_megler = aapning.megler;
    for m in meglerlinjer {
        meglerhendelser.push(portefolje.foer(m)?);
        if !m.inn_hos_megler() && m.belop > hos_megler {
            return Err(tr!(
                "Fila fra megleren, {dato}: «{linje}» er på {belop}, men det står bare {saldo} på kontoen hos megleren. Mangler et innskudd eller et salg i fila, legg det inn. Står linjene på samme dag i feil rekkefølge, rett rekkefølgen. Et lån hos megleren er utenfor det Ekorn fører.",
                dato = dato_no(&m.dato),
                linje = m.beskrivelse(),
                belop = kr(m.belop),
                saldo = kr(hos_megler)
            ));
        }
        hos_megler += if m.inn_hos_megler() { m.belop } else { -m.belop };
    }
    // En overføring er steget til banklinja. De andre linjene fra megleren er egne steg.
    vv.meglerlinjer = par.iter().filter(|p| p.is_none()).count();
    if g.megler.is_some() {
        vv.meglersteg = 1 + usize::from(!portefolje.verdipapirer().is_empty()) + usize::from(!portefolje.eid().is_empty());
    }
    vv.steg_i_alt += vv.meglerlinjer + vv.meglersteg;

    // Et lån fra eier ved årets start gir et spørsmål til slutt om vilkårene.
    if aapning.laan > 0 {
        vv.laansteg = true;
        vv.steg_i_alt += 1;
    }
    // Et lån fra et annet selskap gir et spørsmål til slutt om rentene og saldoen.
    if aapning.andre_laan > 0 || !g.selskap.laangivere.is_empty() {
        vv.selskapslaansteg = true;
        vv.steg_i_alt += 1;
    }
    // Et lån i banken gir et spørsmål til slutt om tallene i årsoppgaven fra banken.
    if aapning.banklaan > 0 || aapning.paalopt > 0 {
        vv.banklaansteg = true;
        vv.steg_i_alt += 1;
    }
    // Utsatt skattefordel i balansen gir et spørsmål til slutt om den skal stå der.
    if aapning.skattefordel > 0 {
        vv.skattefordelsteg = true;
        vv.steg_i_alt += 1;
    }
    // Aksjer i andre selskaper gir et spørsmål til slutt om verdien av dem. Selges alle i året,
    // faller steget bort.
    if g.selskap.eierposter_31_12(aar, &[]).iter().any(|(_, rest)| *rest > 0) {
        vv.verdifallsteg = true;
        vv.steg_i_alt += 1;
    }
    // Et lån selskapet har gitt et annet selskap, gir et spørsmål til slutt om rentene og saldoen.
    let laantakere = laantakere(&g.selskap, aar, &aapning)?;
    if UTLAANSKATEGORIER.iter().any(|k| aapning.utlaan(*k) > 0) {
        vv.utlaansteg = true;
        vv.steg_i_alt += 1;
    }

    // Et svar brukes bare når det er gitt på nøyaktig dette spørsmålet og valget fortsatt finnes.
    let mut merknader = Merknader::default();
    if omarbeidet > 0 {
        merknader.legg(|| tr!("Eierposter med eierandel 20 % eller mer står nå på linjen «Investeringer i tilknyttet selskap» (regnskapsloven § 1-4), ikke under andre aksjer. Kostprisen {belop} er flyttet i åpningsbalansen og i sammenligningstallene for {fjoraar} (regnskapsloven § 6-6 første ledd). Summen av eiendelene er den samme.", belop = kr(omarbeidet), fjoraar));
    }
    // Långiverne: er alle i samme konsern som selskapet, er rentene rentekostnad til foretak i
    // samme konsern (regnskapsloven § 6-1), og gjelden er gjeld til konsernselskap.
    let laangiverforhold = g.selskap.laangiverforhold(aar)?;
    let konsernlaan = !laangiverforhold.is_empty() && laangiverforhold.iter().all(|l| l.slag.i_konsern());
    if !konsernlaan {
        let i_konsern = laangiverforhold.iter().filter(|l| l.slag.i_konsern()).map(|l| l.navn.as_str()).collect::<Vec<_>>().join(", ");
        if !i_konsern.is_empty() {
            merknader.legg(|| tr!("{laangiver} er i samme konsern som selskapet, men ikke alle långiverne er det. Ekorn fører lånene fra flere selskaper samlet, og kan ikke skille gjelden og rentene til {laangiver} fra resten. Alt er derfor ført som gjeld og rentekostnader til andre. Renter til et selskap i samme konsern skal stå på linjen «Rentekostnad til foretak i samme konsern» (regnskapsloven § 6-1), og notene skal si hvor mye av gjelden som gjelder slike selskaper (§ 7-36 femte ledd). Avklar det med regnskapsføreren.", laangiver = i_konsern.clone()));
        }
    }
    for l in laangiverforhold.iter().filter(|l| l.solgt_i_aaret) {
        merknader.legg(|| tr!("Aksjene i {laangiver} er solgt i {aar}, og selskapet har lånt penger av {laangiver}. Fram til salget var {laangiver} et datterselskap. Er det renter på lånet i {aar}, skulle rentene fram til salget stått på linjen «Rentekostnad til foretak i samme konsern» (regnskapsloven § 6-1). Ekorn fører alle rentene i {aar} som andre rentekostnader. Avklar det med regnskapsføreren.", laangiver = l.navn.clone(), aar));
    }
    let gyldig_med = |s: &Spoersmaal, linje: Option<&Banklinje>, merknader: &mut Merknader| -> Option<Svar> {
        // Et svar på en banklinje gjelder den linja, også når beløpet er skrevet i øre, slik
        // Ekorn gjorde før.
        let samme = |gjelder: &str| linje.map_or(gjelder == s.gjelder, |l| samme_linje(l, gjelder));
        // Et svar fra før id-ene ble avtrykk gjelder når både linjenummeret og innholdet er det samme.
        let svar = match g.svar.for_id(&s.id).last() {
            Some(s) => *s,
            None => *g.svar.0.iter().filter(|x| linje.is_some_and(|l| x.id == gammel_id(l)) && samme(&x.gjelder)).collect::<Vec<_>>().last()?,
        };
        if !samme(&svar.gjelder) {
            merknader.legg(|| match linje {
                Some(_) => tr!("Svaret på {id} gjelder ikke lenger: bankeksporten er endret på den linja. Spørsmålet stilles på nytt.", id = s.id),
                None => tr!("Svaret på {id} gjelder ikke lenger: grunnlaget det ble gitt på, er endret. Spørsmålet stilles på nytt.", id = s.id),
            });
            return None;
        }
        match s.valg.iter().find(|v| v.id == svar.valg) {
            Some(v) if v.sperret.is_none() => Some(svar.clone()),
            _ => {
                merknader.legg(|| tr!("Svaret «{valg}» på {id} passer ikke lenger med regnskapet slik det står nå. Spørsmålet stilles på nytt.", valg = svar.valg, id = s.id));
                None
            }
        }
    };
    let gyldig = |s: &Spoersmaal, merknader: &mut Merknader| gyldig_med(s, None, merknader);
    macro_rules! spoer {
        ($s:expr) => {{
            vv.neste = Some($s);
            vv.merknader = merknader.vist;
            return Ok(vv);
        }};
    }
    let svartekst = |s: &Spoersmaal, svar: &Svar| s.valg.iter().find(|v| v.id == svar.valg).map(|v| v.tekst.clone()).unwrap_or_default();
    let ditt_svar = || tr!("Ditt svar.");

    // Uten fjorårets regnskap må to ting oppgis: fremførbart underskudd og fjorårets tall.
    let mut fjor_resultat: BTreeMap<&str, i64> = BTreeMap::new();
    let eldre_selskap = g.selskap.stiftelsesaar.is_none_or(|s| s < aar);
    if fjor.is_none() && eldre_selskap {
        vv.steg_i_alt += 2;
        let mut oppgi = valg("oppgi", &tr!("Ja, selskapet har underskudd til fremføring"), &tr!("Underskuddet trekkes fra når selskapet får skattepliktig inntekt, så det betaler mindre skatt."));
        oppgi.felt.push(belopsfelt("belop", &tr!("Fremførbart underskudd 01.01, fra fjorårets skattemelding")));
        let s = enkelt(
            "fremfoert",
            tr!("Underskudd fra tidligere år"),
            tr!("Hadde selskapet underskudd til fremføring ved inngangen til {aar}?", aar),
            vec![tr!("Tallet står i fjorårets skattemelding. Et feil tall gir feil skatt. Fra neste år finner Ekorn det selv.")],
            vec![valg("ingen", &tr!("Nei, ikke noe underskudd til fremføring"), &tr!("Fremførbart underskudd 01.01 settes til 0.")), oppgi],
        );
        let Some(svar) = gyldig(&s, &mut merknader) else { spoer!(s) };
        aapning.fremfoert = if svar.valg == "oppgi" {
            match svar.belop("belop").filter(|b| *b >= 0) {
                Some(b) => b,
                None => spoer!(Spoersmaal { feil: Some(tr!("Skriv underskuddet som et beløp i kroner, 0 eller mer, for eksempel 12500.")), ..s }),
            }
        } else {
            0
        };
        // Utsatt skattefordel i åpningsbalansen skal komme av dette underskuddet.
        if let Some(feil) = spor::skattefordel_uten_underskudd(&aapning) {
            spoer!(Spoersmaal { feil: Some(feil), ..s })
        }
        vv.ferdige.push(Ferdig { flagg: None, forklaring: None, id: s.id.clone(), tittel: s.tittel.clone(), utfall: tr!("Fremførbart underskudd 01.01: {belop}", belop = kr(aapning.fremfoert)), grunn: ditt_svar(), automatisk: false, linje: None, valgt: Some(svar.valg.clone()), spoersmaal: Some(s.clone()) });

        let mut tall = valg("tall", &tr!("Selskapet hadde inntekter eller kostnader i fjor"), &tr!("Tallene står i fjorårets innsendte årsregnskap, som også finnes i Regnskapsregisteret."));
        let fjorlinjene = fjorlinjer(g.megler.is_some(), konsernlaan && aapning.andre_laan > 0);
        tall.felt = fjorlinjene.iter().map(|(id, navn)| Felt { id: id.to_string(), ledetekst: sprak::tr(navn), slag: Feltslag::Belop, valgfritt: true }).collect();
        let s = enkelt(
            "fjor",
            tr!("Fjorårets resultat"),
            tr!("Årsregnskapet viser tallene for {fjoraar} ved siden av årets. Hva sto i resultatregnskapet for {fjoraar}?", fjoraar),
            vec![
                tr!("Tallene står i resultatregnskapet i årsregnskapet for {fjoraar}, slik det ble sendt inn. Har du det ikke, finnes det i Regnskapsregisteret hos Brønnøysundregistrene.", fjoraar),
                tr!("Balansen per 31.12 i fjor er hentet fra selskap.yaml. Resultatregnskapet finnes ikke i noen fil, så det må oppgis her. Et tomt felt er 0."),
                tr!("Ble selskapet stiftet i {aar}, har det ikke noe fjorår: skriv stiftelsesaar: {aar} i selskap.yaml, så stilles ikke dette spørsmålet.", aar),
            ],
            vec![valg("ingen", &tr!("Selskapet hadde verken inntekter eller kostnader i {fjoraar}", fjoraar), &tr!("Alle linjene settes til 0.")), tall],
        );
        let Some(svar) = gyldig(&s, &mut merknader) else { spoer!(s) };
        if svar.valg == "tall" {
            for &(id, navn) in &fjorlinjene {
                let celle = svar.felt.get(id).map(|c| c.trim()).unwrap_or("");
                match if celle.is_empty() { Some(0) } else { til_ore(celle).filter(|b| *b >= 0) } {
                    Some(b) => fjor_resultat.insert(id, b),
                    None => spoer!(Spoersmaal { feil: Some(tr!("«{navn}»: «{celle}» er ikke et gyldig beløp. Skriv det i kroner, 0 eller mer, for eksempel 12500.", navn = sprak::tr(navn), celle)), ..s }),
                };
            }
        }
        // Et underskudd i fjor og «ingen» fremførbart underskudd kan stemme, men spørres om.
        let r = |k: &str| fjor_resultat.get(k).copied().unwrap_or(0);
        let fjor_aarsresultat = r("utbytte_fra_datterselskap") + r("utbytte_fra_andre_aksjer") + r("gevinst_ved_realisasjon_av_aksjer") + r("andre_finansinntekter") - r("andre_driftskostnader") - r("rentekostnader") - r(spor::KONSERNRENTE) - r("tap_ved_realisasjon_av_aksjer") + r("reversering_av_nedskrivning") - r("nedskrivning_av_finansielle_eiendeler") - r("skattekostnad");
        if fjor_aarsresultat < 0 && aapning.fremfoert == 0 {
            vv.steg_i_alt += 1;
            let mut endre = valg("oppgi", &tr!("Nei, selskapet har underskudd til fremføring"), &tr!("Underskuddet du oppgir her, brukes i stedet for svaret om at det ikke var noe."));
            endre.felt.push(belopsfelt("belop", &tr!("Fremførbart underskudd 01.01, fra fjorårets skattemelding")));
            let s = Spoersmaal {
                lov: vec!["sktl 14-6".into()],
                ..enkelt(
                    "fremfoert_kontroll",
                    tr!("Underskudd i fjor"),
                    tr!("Resultatet for {fjoraar} var {resultat}, og du svarte at selskapet ikke har underskudd til fremføring. Stemmer det?", fjoraar, resultat = kr(fjor_aarsresultat)),
                    vec![tr!("Et underskudd i årsregnskapet gir ofte et underskudd til fremføring i skattemeldingen, men ikke alltid: utbytte og gevinst på aksjer regnes ulikt i regnskapet og i skatten. Fjorårets skattemelding viser tallet.")],
                    vec![valg("stemmer", &tr!("Ja, skattemeldingen for {fjoraar} viser ikke underskudd til fremføring", fjoraar), &tr!("Fremførbart underskudd 01.01 er 0.")), endre],
                )
            };
            let Some(svar) = gyldig(&s, &mut merknader) else { spoer!(s) };
            if svar.valg == "oppgi" {
                match svar.belop("belop").filter(|b| *b > 0) {
                    Some(b) => aapning.fremfoert = b,
                    None => spoer!(Spoersmaal { feil: Some(tr!("Skriv underskuddet som et beløp i kroner over 0, for eksempel 1250.")), ..s }),
                }
            }
            vv.ferdige.push(Ferdig { flagg: None, forklaring: None, id: s.id.clone(), tittel: s.tittel.clone(), utfall: tr!("Fremførbart underskudd 01.01: {belop}", belop = kr(aapning.fremfoert)), grunn: ditt_svar(), automatisk: false, linje: None, valgt: Some(svar.valg.clone()), spoersmaal: Some(s.clone()) });
        }
        // Tallene er skrevet inn for hånd, og skal kunne kontrolleres mot det som ble sendt inn.
        let gjelder_fjor = format!("Åpningsbalansen 01.01.{aar} og resultatet for {fjoraar}");
        vv.bilag.push(Bilagskrav { id: "fjor-aarsregnskap".into(), gjelder: gjelder_fjor, dokument: tr!("Årsregnskapet for {fjoraar}, slik det ble sendt inn", fjoraar), hvorfor: tr!("Åpningsbalansen og fjorårstallene er ikke hentet fra et regnskap Ekorn har ført. Årsregnskapet som ble sendt inn, dokumenterer dem (bokføringsloven §§ 10 og 11)."), paakrevd: true });
        vv.bilag.push(Bilagskrav { id: "fjor-skattemelding".into(), gjelder: format!("Fremførbart underskudd 01.01.{aar} ({})", kr(aapning.fremfoert)), dokument: tr!("Skattemeldingen for {fjoraar}, slik den ble levert", fjoraar), hvorfor: tr!("Fremførbart underskudd står ikke i årsregnskapet, bare i skattemeldingen. Den dokumenterer tallet du har skrevet inn (bokføringsloven § 10)."), paakrevd: true });
        let utfall = if svar.valg == "tall" { fjorlinjene.iter().filter(|(id, _)| fjor_resultat.get(id).copied().unwrap_or(0) != 0).map(|(id, navn)| format!("{} {}", sprak::tr(navn), kr(fjor_resultat[id]))).collect::<Vec<_>>().join(", ") } else { svartekst(&s, &svar) };
        vv.ferdige.push(Ferdig { flagg: None, forklaring: None, id: s.id.clone(), tittel: s.tittel.clone(), utfall, grunn: ditt_svar(), automatisk: false, linje: None, valgt: Some(svar.valg.clone()), spoersmaal: Some(s.clone()) });
    }

    // Banklinjene, i datorekkefølge.
    let forslag_fjor = fjor.as_ref().and_then(|f| crate::regnskap::tall(&f.utbytte, 1, "avsatt for året")).unwrap_or(0);
    let ubetalt_fjor = fjor.as_ref().and_then(crate::spor::vedtatt_ubetalt).unwrap_or(0);
    let regler = Regler { selskap: &g.selskap, forslag_fjor, avsatte: [aapning.avsatt, forslag_fjor, ubetalt_fjor], megler: g.megler.is_some(), laantakere: &laantakere, konsernlaan };
    // Det selskapet har lånt ut, og rentene som er betalt til kontoen, per forhold til låntakeren.
    let (mut utlaan_gitt, mut utlaansrenter) = ([0i64; 3], [0i64; 3]);
    let mut tilstand = Tilstand::ny(&aapning);
    let mut bank: Vec<(&Banklinje, String)> = g.bank.iter().zip(linje_ider(&g.bank)).collect();
    bank.sort_by(|a, b| a.0.dato.cmp(&b.0.dato));
    let mut logg: Vec<(String, String, i64, String)> = Vec::new();
    let mut salg: Vec<Salgslinje> = Vec::new();
    // Det som er ført som aksjeinnskudd ved kapitalforhøyelsen i året.
    let mut aksjeinnskudd = 0i64;
    let mut salgsdel = Salgsdel::default();
    // Er aksjer i et datterselskap solgt i året, spørres det til slutt om eierandelen 31.12 i
    // hvert selskap som ga skattefritt utbytte. Svaret brukes når utbyttet føres.
    // Bare svar på linjer som fortsatt står i banken teller.
    let i_banken = |s: &Svar| bank.iter().any(|(l, id)| *id == s.id || (gammel_id(l) == s.id && samme_linje(l, &s.gjelder)));
    // Et salg der ingenting er betalt, står ikke i banken: svaret ved årets slutt navngir eierposten.
    let solgt_ubetalt = |s: &Svar| s.id == "utenfor_ekorn" && s.valg == "salg_ubetalt" && s.felt.get("solgt").and_then(|i| i.parse::<usize>().ok()).and_then(|i| g.selskap.eierposter.get(i)).is_some_and(|p| p.er_datter() == Ok(true));
    let solgt_datter = g.svar.0.iter().any(|s| s.valg == "salg" && s.felt.get("slag").is_some_and(|k| k == "datter") && i_banken(s)) || g.svar.for_id("utenfor_ekorn").last().is_some_and(|s| solgt_ubetalt(s)) || g.selskap.eierposter.iter().any(|p| p.solgt_aar == Some(aar) && p.er_datter() == Ok(true));
    let ikke_konsern_31_12 = |i: usize| g.svar.for_id(&konsern_id(i)).last().is_some_and(|s| s.valg == "nei" && g.selskap.eierposter.get(i).is_some_and(|p| p.selskap == s.gjelder));
    let mut konsernutbytte: BTreeSet<usize> = BTreeSet::new();
    // Linjene som er ført etter svar, slik de står under «Merknader» i regnskap.md.
    let mut etter_svar: Vec<String> = Vec::new();
    // Et svar på en linje som ikke lenger står i eksporten, brukes ikke, men sies fra om.
    let ider: Vec<&String> = bank.iter().map(|(_, id)| id).collect();
    for svar in g.svar.0.iter().filter(|s| s.id.starts_with("linje-") && !ider.contains(&&s.id)) {
        let gammel = g.bank.iter().any(|l| gammel_id(l) == svar.id && samme_linje(l, &svar.gjelder));
        if !gammel {
            // Et svar med id-en «linje-N» er fra før, med beløpet i øre. Ellers står det i kroner.
            let i_oere = svar.id["linje-".len()..].parse::<usize>().is_ok();
            let hva = svar.gjelder.splitn(3, ' ').collect::<Vec<_>>();
            let belop = |b: &str| if i_oere { b.parse::<i64>().ok() } else { crate::regnskap::til_ore(b) };
            let linja = match hva.as_slice() {
                [dato, b, tekst] => format!("{} «{tekst}» ({})", dato_no(dato), belop(b).map(kr).unwrap_or_default()),
                _ => svar.gjelder.clone(),
            };
            merknader.legg(|| tr!("Et svar i svar.yaml gjelder en linje som ikke lenger står i bankeksporten: {linja}. Svaret er ikke brukt. Er linja endret, svar på den nye.", linja = linja.clone()));
        }
    }
    // Linjene fra banken og fra megleren i datorekkefølge, banken først innen dagen. En
    // overføring føres én gang, på dagen den står hos megleren.
    let overfoert = |l: &Banklinje| par.iter().flatten().any(|i| std::ptr::eq(l, &g.bank[*i]));
    let mut rekke: Vec<(&str, Steg)> = bank.iter().filter(|(l, _)| !overfoert(l)).map(|(l, id)| (l.dato.as_str(), Steg::Bank(l, id))).collect();
    rekke.extend(meglerlinjer.iter().enumerate().map(|(n, m)| (m.dato.as_str(), Steg::Megler(n))));
    rekke.sort_by(|a, b| a.0.cmp(b.0)); // stabil: beholder rekkefølgen innen dagen
    for (_, steg) in rekke {
        let (l, id) = match steg {
            Steg::Bank(l, id) => (l, id),
            Steg::Megler(n) => {
                let (m, h) = (&meglerlinjer[n], &meglerhendelser[n]);
                let Some((neste, _)) = tilstand.utfoer(h) else {
                    return Err(tr!("Intern feil: linje {nr} i fila fra megleren kan ikke føres ({hendelse}). Ingenting er skrevet.", nr = m.nr, hendelse = h.navn()));
                };
                tilstand = neste;
                let banklinje = par[n].map(|i| &g.bank[i]);
                let beskrivelse = banklinje.map_or_else(|| m.beskrivelse(), |l| l.beskrivelse.clone());
                let belop = m.fortegn() * m.belop;
                logg.push((m.dato.clone(), beskrivelse.clone(), belop, sprak::med(Sprak::Nb, || betegnelse(h))));
                let grunn = match banklinje {
                    Some(l) => tr!("Samme beløp står i banken {dato} og i fila fra megleren: pengene er flyttet mellom selskapets egne kontoer.", dato = dato_no(&l.dato)),
                    None => tr!("Linje {nr} i fila fra megleren.", nr = m.nr),
                };
                let tittel = format!("{} {} ({})", dato_no(&m.dato), beskrivelse, kr(belop));
                vv.ferdige.push(Ferdig { flagg: None, forklaring: None, id: format!("megler-{}", m.nr), tittel, utfall: betegnelse(h), grunn, automatisk: true, linje: banklinje.cloned(), valgt: None, spoersmaal: None });
                continue;
            }
        };
        let Vurdering { auto, tyder, mer, spoersmaal: s } = regler.vurder(l, id, &tilstand);
        let svar = gyldig_med(&s, Some(l), &mut merknader);
        let flagg = svar.as_ref().and_then(|svar| match (&tyder, &auto) {
            (Some((id, hva)), _) if *id != svar.valg => Some(tr!("Teksten i banken tyder på {hva}, men eieren svarte «{svar}».", hva, svar = svartekst(&s, svar))),
            (_, Some((id, _))) if *id != svar.valg => Some(tr!("Ekorns regel ville ført linja som «{regel}», men eieren svarte «{svar}».", regel = s.valg.iter().find(|v| v.id == *id).map(|v| v.tekst.as_str()).unwrap_or(id), svar = svartekst(&s, svar))),
            _ => None,
        });
        let flagg = flagg.or_else(|| {
            (svar.as_ref().is_some_and(|s| s.valg == "nedbetaling") && l.beskrivelse.to_lowercase().contains("utbytte")).then(|| {
                tr!(
                    "Teksten i banken sier utbytte, men du svarte nedbetaling av lån, og det er ført slik. Var det utbytte, må generalforsamlingen ha vedtatt det. Ta da tilbake svaret og svar på nytt (ekorn foer {aar} --angre {id}). I vinduet er det «Ta tilbake svaret» ved svaret, under «Det som er gjort så langt».",
                    aar,
                    id = s.id
                )
            })
        });
        let til_eier = svar.as_ref().is_some_and(|s| s.valg == "kostnad") && s.valg.iter().any(|v| v.id == "loenn");
        let flagg = flagg.or_else(|| til_eier.then(|| tr!("Pengene gikk til eieren, og er ført som en kostnad for selskapet: et utlegg. Kvitteringen for det eieren betalte er bilaget. Finnes den ikke, er det ikke en kostnad.")));
        let flagg = flagg.or_else(|| (svar.as_ref().is_some_and(|s| s.valg == "kostnad") && har(&l.beskrivelse.to_lowercase(), &ORD_OFFENTLIG)).then(offentlig_flagg));
        let (valgt, grunn, automatisk) = match (&svar, auto) {
            (Some(svar), _) => (svar.valg.clone(), ditt_svar(), false),
            (None, Some((id, grunn))) => (id, grunn, true),
            (None, None) => spoer!(s),
        };
        if let Some(v) = s.valg.iter().find(|v| v.id == valgt && v.utenfor) {
            vv.trenger_megler = valgt == "megler" && !regler.megler;
            let (hva, videre) = if vv.trenger_megler {
                (tr!("{dato} «{tekst}» ({belop}) er besvart med «{svar}». {forklaring}", dato = dato_no(&l.dato), tekst = l.beskrivelse, belop = kr(l.belop), svar = v.tekst, forklaring = v.forklaring), uten_meglerfil(aar))
            } else {
                let hva = tr!("{dato} «{tekst}» ({belop}) er besvart med «{svar}». {forklaring} Ekorn kan derfor ikke føre {aar} for deg.", dato = dato_no(&l.dato), tekst = l.beskrivelse, belop = kr(l.belop), svar = v.tekst, forklaring = v.forklaring, aar);
                let videre = tr!("Dette skjer nå:\n- Svarene dine er lagret, og ingenting er gått tapt.\n- Er svaret riktig, må en regnskapsfører føre {aar}. Gi dem det Ekorn har kommet fram til så langt: ekorn gjennomgang {aar}.\n- Var svaret feil, ta det tilbake og svar på nytt.", aar);
                (hva, videre)
            };
            vv.utenfor = Some(format!("{hva}\n\n{videre}"));
            vv.utenfor_svar = Some(s.id.clone());
            vv.merknader = merknader.vist;
            return Ok(vv);
        }
        // Innskudd og tilbakebetaling av kapital holdes mot det som alt er ført i året.
        let foert = match valgt.as_str() {
            "aksjeinnskudd" => regler.aksjeinnskudd(l, aksjeinnskudd).map(|h| vec![h]),
            "overkurs_tilbake" => regler.overkurs_tilbake(l, tilstand.res.tilbakebetalt).map(|h| vec![h]),
            _ => regler.hendelser(l, &valgt, svar.as_ref(), &tilstand),
        };
        let hendelser = match foert {
            Ok(h) => h,
            Err(feil) => spoer!(Spoersmaal { feil: Some(feil), ..s }),
        };
        aksjeinnskudd += hendelser.iter().map(|h| if let Hendelse::Kapitalforhoyelse { belop, .. } = h { *belop } else { 0 }).sum::<i64>();
        let post = valgt.strip_prefix("utbytte:").and_then(|i| i.parse::<usize>().ok());
        let solgt_foer = post.is_some_and(|i| regler.solgt_foer(i, &l.dato));
        let solgt_ned = solgt_foer || post.is_some_and(|i| solgt_datter && ikke_konsern_31_12(i));
        let mut hendelser = hendelser;
        for h in &mut hendelser {
            if let Hendelse::UtbytteMottatt { andel, .. } = h {
                if *andel > KONSERNGRENSE {
                    // Solgt et tidligere år: da er svaret gitt.
                    konsernutbytte.extend(post.filter(|_| !solgt_foer));
                    if solgt_ned {
                        *andel = KONSERNGRENSE;
                    }
                }
            }
        }
        let mut ny = tilstand.clone();
        // Selges aksjer som er skrevet ned, går nedskrivningen på dem ut først, som en
        // tilbakeføring. Gevinsten eller tapet regnes så mot kostprisen.
        let mut frigjort: Option<(usize, i64)> = None;
        for h in &hendelser {
            if let Hendelse::Salg { kost, kategori, .. } | Hendelse::SalgDelvisBetalt { kost, kategori, .. } = h {
                match nedskrivning_ut_ved_salg(g, &ny.bal, &salg, &(l.beskrivelse.clone(), *kategori, *kost), &ned_eierposter) {
                    Err(feil) => spoer!(Spoersmaal { feil: Some(feil), ..s }),
                    Ok(None) => {}
                    Ok(Some((i, ut))) => {
                        if let Some((neste, _)) = ny.utfoer(&Hendelse::ReverseringEierpost { belop: ut, kategori: *kategori }) {
                            ny = neste;
                            frigjort = Some((i, ut));
                        }
                    }
                }
            }
            match ny.utfoer(h) {
                Some((neste, _)) => ny = neste,
                None => {
                    let feil = match h {
                        Hendelse::Salg { kost, kategori, .. } | Hendelse::SalgDelvisBetalt { kost, kategori, .. } => tr!("Kostprisen {kost} er større enn det som står på linjen ({linja}). Sjekk kostprisen i kjøpsavtalen.", kost = kr(*kost), linja = kr(tilstand.bal.eierposter(*kategori))),
                        Hendelse::UtbetalingAvsetning { belop } => tr!("Utbyttedelen {del} er større enn utestående avsatt utbytte ({avsatt}). Oppgi et lavere beløp.", del = kr(*belop), avsatt = kr(tilstand.bal.avsatt)),
                        Hendelse::NedbetalingLaan { belop } => tr!("Nedbetalingsdelen {del} er større enn utestående lån fra aksjonær ({laan}). Oppgi et høyere beløp for utbyttet.", del = kr(*belop), laan = kr(tilstand.bal.laan)),
                        Hendelse::UtlaanNedbetalt { belop, kategori } => tr!("Nedbetalingsdelen {del} er større enn det selskapet har til gode på lånet ({laan}). Oppgi et høyere beløp for rentene.", del = kr(*belop), laan = kr(ny.bal.utlaan(*kategori))),
                        Hendelse::UtbytteVedtatt { belop } => uten_dekning(&tilstand, *belop, aar, tilstand.bal.aksjekapital - aapning.aksjekapital),
                        _ => tr!("Ekorn kan ikke føre dette valget slik regnskapet står nå. Velg et annet svar. Er svaret riktig, avklar med regnskapsfører."),
                    };
                    spoer!(Spoersmaal { feil: Some(feil), ..s })
                }
            }
        }
        // Et utbytte vedtatt i året merkes med hva slags utbytte det var, når eieren har sagt det.
        let vedtatt_belop = hendelser.iter().find_map(|h| if let Hendelse::UtbytteVedtatt { belop } = h { Some(*belop) } else { None });
        let utbytteslag = svar.as_ref().filter(|_| vedtatt_belop.is_some()).and_then(|s| s.felt.get("slag")).cloned();
        let merk = |h: &Hendelse, tekst: String| match (h, utbytteslag.as_deref()) {
            (Hendelse::UtbytteVedtatt { .. }, Some("ordinaert")) => format!("{tekst} ({})", tr!("ordinært utbytte for {fjoraar}", fjoraar)),
            (Hendelse::UtbytteMottatt { .. }, _) if solgt_ned => tekst.replacen("%)", &format!("%, {})", tr!("eide ikke mer 31.12")), 1),
            (Hendelse::UtbytteVedtatt { .. }, Some("tillegg")) => format!("{tekst} ({})", tr!("tilleggsutbytte")),
            _ => tekst,
        };
        let flagg = flagg.or_else(|| match utbytteslag.as_deref() {
            Some("ordinaert") if aapning.avsatt == 0 => Some(tr!("Du svarte at utbyttet var ordinært utbytte for {fjoraar}. Det står normalt som avsatt utbytte i balansen for {fjoraar}, men åpningsbalansen i selskap.yaml har ikke noe avsatt utbytte. Se i årsregnskapet for {fjoraar} som ble sendt inn. Står det ikke avsatt utbytte der, er alt i orden: utbyttet er ført som vedtatt i {aar}. Står det avsatt utbytte der, er åpningsbalansen feil: rett avsatt_utbytte og annen_egenkapital i selskap.yaml, og kjør veiviseren igjen.", fjoraar, aar)),
            None if valgt == "vedtatt" && svar.as_ref().is_some_and(|s| !s.felt.contains_key("slag")) => Some(tr!("Svaret ble gitt før Ekorn spurte om utbyttet var ordinært utbytte for {fjoraar} eller tilleggsutbytte. Protokollen sier derfor bare når det ble vedtatt. Svar på nytt for å få det med: ekorn foer {aar} --angre {id}.", fjoraar, aar, id = s.id)),
            _ => None,
        });
        tilstand = ny;
        if let Some((i, ut)) = frigjort {
            etter_svar.push(ned_eierposter.gaatt_ut(i, ut, &g.selskap.eierposter[i].selskap));
        }
        let fortegn = l.belop.signum();
        for h in &hendelser {
            match h {
                Hendelse::LaanGitt { belop, kategori } => utlaan_gitt[slagnr(*kategori)] += belop,
                Hendelse::RenterUtlaan { belop, kategori } => utlaansrenter[slagnr(*kategori)] += belop,
                _ => {}
            }
            // Det som går ut av betalbar skatt eller skatt til gode uten en betaling, er ikke
            // en linje i banken: det står på raden for skatten under «Skattemessig».
            if !matches!(h, Hendelse::SkattFastsattLavere { .. } | Hendelse::SkattFastsattMotTilGode { .. }) {
                logg.push((l.dato.clone(), l.beskrivelse.clone(), fortegn * h.belop().unwrap_or(0), sprak::med(Sprak::Nb, || merk(h, betegnelse(h)))));
            }
            match h {
                Hendelse::Kjop { belop, .. } if !g.selskap.eierposter.iter().any(|p| p.kjopt_aar == Some(aar) && p.kostpris == *belop) => merknader.legg(|| {
                    tr!(
                        "Aksjene kjøpt {dato} ({belop}) må inn i selskap.yaml under eierposter, med kjøpsåret så de ikke regnes med i åpningsbalansen:\n  - selskap: \"<navnet på selskapet>\"\n    org_nummer: \"<9 siffer>\"\n    eierandel_prosent: <andel>\n    kostpris: {kostpris}\n    kjopt_aar: {aar}",
                        dato = dato_no(&l.dato),
                        belop = kr(*belop),
                        kostpris = t(*belop).replace(' ', ""),
                        aar
                    )
                }),
                Hendelse::Salg { kost, kategori, .. } => salg.push((l.beskrivelse.clone(), *kategori, *kost)),
                Hendelse::SalgDelvisBetalt { til_gode, kost, kategori, .. } => {
                    salg.push((l.beskrivelse.clone(), *kategori, *kost));
                    salgsdel.delvis += til_gode;
                }
                _ => {}
            }
        }
        let vedtatt = svar.as_ref().zip(vedtatt_belop).and_then(|(s, belop)| vedtak_fra(s, belop));
        let vedtaksdato = vedtatt.as_ref().map(|v| v.dato.clone());
        vv.vedtak.extend(vedtatt);
        if let Some(k) = hendelser.iter().find_map(|h| bilagskrav(&s.id, l, h, &valgt, automatisk, vedtaksdato.as_deref())) {
            // Skatteoppgjøret viser ikke forsinkelsesrentene.
            let forsinket = valgt == "skatt_hoyere" && hendelser.iter().any(|h| matches!(h, Hendelse::Debetrente { .. }));
            vv.bilag.push(if forsinket { Bilagskrav { dokument: tr!("Skatteoppgjøret og kravet fra Skatteetaten, som viser skatten og forsinkelsesrentene"), ..k } } else { k });
        }
        let utfall = |betegn: &dyn Fn(&Hendelse) -> String| {
            let fort = hendelser.iter().map(|h| merk(h, betegn(h))).collect::<Vec<_>>().join(" + ");
            match &vedtaksdato {
                Some(d) => tr!("{utfall} (vedtak datert {dato})", utfall = fort, dato = dato_no(d)),
                None => fort,
            }
        };
        let tittel = format!("{} {} ({})", dato_no(&l.dato), l.beskrivelse, kr(l.belop));
        if !automatisk {
            let nb = sprak::med(Sprak::Nb, || utfall(&betegnelse));
            etter_svar.push(format!("{tittel}: ført som «{nb}» etter svar i veiviseren."));
        }
        // Utbytte ført etter regel vises med selskapet det kom fra. Linjen i resultatet står i grunnen.
        let vist = match (automatisk, valgt.strip_prefix("utbytte:").and_then(|i| i.parse::<usize>().ok()).and_then(|i| g.selskap.eierposter.get(i))) {
            (true, Some(p)) => tr!("Utbytte fra {selskap} (du eier {prosent} %)", selskap = p.selskap, prosent = prosent(p.eierandel.unwrap_or(0))),
            _ => utfall(&betegnelse),
        };
        vv.ferdige.push(Ferdig { flagg, forklaring: mer, id: s.id.clone(), tittel, utfall: vist, grunn, automatisk, linje: Some(l.clone()), valgt: Some(valgt.clone()), spoersmaal: (!automatisk).then(|| s.clone()) });
    }

    salgsmerknader(g, &salg, &tilstand, &mut merknader);
    if let Some(hva) = linjeavvik(g, &salg, &tilstand) {
        let videre = tr!("Dette skjer nå:\n- Svarene dine er lagret, og ingenting er gått tapt.\n- Er eierandelen i selskap.yaml feil, rett den og kjør veiviseren igjen. Valgte du feil linje for et kjøp i {aar}, ta svaret tilbake og svar på nytt.\n- Har eierposten krysset en av grensene, må en regnskapsfører føre {aar}: ekorn gjennomgang {aar} viser det Ekorn har kommet fram til så langt.", aar);
        vv.utenfor = Some(format!("{hva}\n\n{videre}"));
        vv.merknader = merknader.vist;
        return Ok(vv);
    }

    // Overkursen generalforsamlingen vedtok å betale tilbake i året, skal være betalt i året.
    if let Some(t) = g.selskap.tilbakebetaling_i(aar).filter(|t| t.belop != tilstand.res.tilbakebetalt) {
        vv.utenfor = Some(tr!("selskap.yaml har en tilbakebetaling av overkurs på {belop} som generalforsamlingen vedtok {vedtatt}, men utbetalingene som er ført som tilbakebetaling av overkurs i {aar}, er {sum}. Gå tilbake og svar «Tilbakebetaling av innbetalt overkurs» på utbetalingene som gjelder den. Gikk ikke alt ut av kontoen i {aar}, er resten gjeld til aksjonærene ved årsskiftet. Det er utenfor det Ekorn fører, og en regnskapsfører må føre {aar}.", belop = kr(t.belop), vedtatt = dato_no(&t.vedtatt), aar, sum = kr(tilstand.res.tilbakebetalt)));
        vv.merknader = merknader.vist;
        return Ok(vv);
    }

    // Kapitalforhøyelsen som er registrert i året, skal være betalt inn i året, alt sammen.
    if let Some(k) = kapitalendring.filter(|k| k.aksjekapital + k.overkurs != aksjeinnskudd) {
        vv.utenfor = Some(tr!("selskap.yaml har en kapitalforhøyelse på {i_alt} som ble registrert i Foretaksregisteret {registrert} (aksjekapital {aksjekapital} og overkurs {overkurs}), men innbetalingene som er ført som aksjeinnskudd i {aar}, er {sum}. Gå tilbake og svar «Aksjeinnskudd ved kapitalforhøyelsen» på innbetalingene som gjelder den. Kom ikke alt inn på kontoen i {aar}, er det utenfor det Ekorn fører, og en regnskapsfører må føre {aar}.", i_alt = kr(k.aksjekapital + k.overkurs), registrert = dato_no(&k.registrert), aksjekapital = kr(k.aksjekapital), overkurs = kr(k.overkurs), sum = kr(aksjeinnskudd), aar));
        vv.merknader = merknader.vist;
        return Ok(vv);
    }

    // Utbytte er helt fritatt bare når selskapet eier mer enn 90 % ved utgangen av året.
    for i in konsernutbytte.into_iter().filter(|_| solgt_datter) {
        let p = &g.selskap.eierposter[i];
        vv.steg_i_alt += 1;
        let s = Spoersmaal {
            gjelder: p.selskap.clone(),
            lov: vec!["sktl 2-38".into(), "sktl 10-4".into()],
            ..enkelt(
                &konsern_id(i),
                tr!("Eierandelen i {selskap} 31.12", selskap = p.selskap),
                tr!("Eide selskapet fortsatt mer enn 90 % av aksjene og stemmene i {selskap} 31.12.{aar}?", selskap = p.selskap, aar),
                vec![tr!("Utbytte fra et datterselskap er helt skattefritt bare når selskapet eier mer enn 90 % ved utgangen av året. Ble aksjer solgt etter utbyttet, regnes 3 % av utbyttet som skattepliktig inntekt.")],
                vec![
                    valg("ja", &tr!("Ja, mer enn 90 % også 31.12"), &tr!("Utbyttet er helt skattefritt.")),
                    valg("nei", &tr!("Nei, 90 % eller mindre, eller alt er solgt"), &tr!("3 % av utbyttet er skattepliktig inntekt.")),
                ],
            )
        };
        let Some(svar) = gyldig(&s, &mut merknader) else { spoer!(s) };
        vv.ferdige.push(Ferdig { flagg: None, forklaring: None, id: s.id.clone(), tittel: s.tittel.clone(), utfall: svartekst(&s, &svar), grunn: ditt_svar(), automatisk: false, linje: None, valgt: Some(svar.valg.clone()), spoersmaal: Some(s.clone()) });
    }

    // En konto i minus 31.12 er gjeld til banken uten nedbetalingsplan (kassekreditt eller
    // overtrekk), og det er utenfor modellen.
    if tilstand.bal.bank < 0 {
        let hva = tr!("Åpningssaldoen ({aapning}) og linjene i bankeksporten gir {saldo} på kontoen 31.12.{aar}. En konto i minus ved årets slutt er gjeld til banken (kassekreditt eller overtrekk), og det er utenfor det Ekorn fører.", aapning = kr(aapning.bank), saldo = kr(tilstand.bal.bank), aar);
        let videre = tr!("Dette skjer nå:\n- Svarene dine er lagret, og ingenting er gått tapt.\n- Var kontoen ikke i minus, mangler det en innbetaling i bankeksporten, eller åpningssaldoen i selskap.yaml er feil. Rett det og kjør veiviseren igjen.\n- Var den i minus, må en regnskapsfører føre {aar}: ekorn gjennomgang {aar} viser det Ekorn har kommet fram til så langt.", aar);
        vv.utenfor = Some(format!("{hva}\n\n{videre}"));
        vv.merknader = merknader.vist;
        return Ok(vv);
    }

    // Skatt til gode 31.12 er forskuddsskatt som ikke er kommet tilbake i året. Modellen
    // fører den bare når den er gjort opp før årsskiftet.
    if tilstand.bal.skatt_til_gode > 0 {
        // Var skatten avsatt og ikke endret i året, kan skatteoppgjøret si at ingenting kommer
        // tilbake: beløpet er under 100 kr, eller skatten ble fastsatt høyere enn avsatt.
        let mut stoppet = None;
        if tilstand.skatt_ib > 0 && tilstand.res.skatt_fastsatt == 0 {
            vv.skattesteg = true;
            vv.steg_i_alt += 1;
            let (avsatt, til_gode) = (tilstand.skatt_ib, tilstand.bal.skatt_til_gode);
            let under_100 = |belop: i64| belop < 100 * crate::modell::KRONE;
            let mut alle = vec![valg("kommet", &tr!("Pengene kom tilbake i {aar}", aar), &tr!("Da mangler innbetalingen i fila fra banken, og den rettes der. Ekorn sier hva du gjør."))];
            if under_100(til_gode) {
                alle.push(valg("under_100", &tr!("Ingenting kommer tilbake: beløpet var under 100 kr"), &tr!("Beløpet ({til_gode}) er skattekostnad i år, og endrer ikke skattepliktig inntekt. Skatteoppgjøret er bilaget.", til_gode = kr(til_gode))));
            }
            let mut hoyere = valg(
                "hoyere",
                &tr!("Ingenting kommer tilbake: skatten ble fastsatt høyere enn avsatt"),
                &tr!("Skatten var avsatt med {avsatt}. Det selskapet hadde til gode ({til_gode}), dekker økningen, og er skattekostnad i år. Skattepliktig inntekt endres ikke. Skatteoppgjøret er bilaget.", avsatt = kr(avsatt), til_gode = kr(til_gode)),
            );
            hoyere.felt.push(belopsfelt("fastsatt", &tr!("Skatten for {fjoraar}, slik skatteoppgjøret viser den", fjoraar)));
            alle.push(hoyere);
            alle.push(utenfor(
                "annet",
                &tr!("Pengene var ikke kommet tilbake 31.12.{aar}, eller noe annet", aar),
                &tr!("Etter regnskapet har selskapet {til_gode} til gode hos Skatteetaten. Skatt til gode over årsskiftet er utenfor det Ekorn fører. Året stopper, og en regnskapsfører må føre det.", til_gode = kr(til_gode)),
            ));
            let mut hjelp = vec![tr!("Skatteoppgjøret finner du i Altinn og på skattekontoen hos Skatteetaten. Det viser hva skatten for {fjoraar} ble, og hva selskapet skulle få tilbake.", fjoraar)];
            if under_100(til_gode) {
                hjelp.push(tr!("«Skatte- og avgiftskrav samt tilgodebeløp ... som alene utgjør under 100 kroner, betales eller tilbakebetales ikke» (skattebetalingsforskriften § 10-4-1). Et slikt beløp får ikke selskapet tilbake."));
            }
            let s = enkelt(
                "skatt_til_gode",
                tr!("Skatt til gode for {fjoraar}", fjoraar),
                tr!("Selskapet har betalt {til_gode} mer i forskuddsskatt enn skatten i balansen, og bankeksporten viser ikke at pengene kom tilbake i {aar}. Hva sa skatteoppgjøret for {fjoraar}?", til_gode = kr(til_gode), aar, fjoraar),
                hjelp,
                alle,
            );
            let Some(svar) = gyldig(&s, &mut merknader) else { spoer!(s) };
            if svar.valg == "kommet" {
                let feil = tr!("Tilbakebetalingen av skatten for {fjoraar} står ikke i fila fra banken. Kom den inn på selskapets konto, mangler den i fila: last ned hele året fra nettbanken, slett {aar}/bankeksport.csv og legg inn den nye fila (ekorn foer {aar} --bank <fil>). Kom den ikke inn på selskapets konto i {aar}, velg «Pengene var ikke kommet tilbake». Ingenting er lagret.", fjoraar, aar);
                spoer!(Spoersmaal { feil: Some(feil), ..s })
            }
            if let Some(v) = s.valg.iter().find(|v| v.id == svar.valg && v.utenfor) {
                stoppet = Some(tr!("Du svarte «{svar}». {forklaring} Ekorn kan derfor ikke føre {aar} for deg.", svar = v.tekst, forklaring = v.forklaring, aar));
                vv.utenfor_svar = Some(s.id.clone());
            } else {
                // Skatten i skatteoppgjøret er høyere enn avsatt, og mindre enn 100 kr fra det
                // som er betalt: så lite kreves ikke inn, og kommer heller ikke tilbake.
                let betalt = avsatt + til_gode;
                if svar.valg == "hoyere" && !svar.belop("fastsatt").is_some_and(|f| f > avsatt && under_100((betalt - f).abs())) {
                    let feil = tr!("Skatten var avsatt med {avsatt}, og selskapet har betalt {betalt}. Kom ingenting tilbake, og ble ingenting mer krevd, er skatten i skatteoppgjøret høyere enn {avsatt}, og mindre enn 100 kr fra det selskapet har betalt. Kontroller tallet. Stemmer det, er det utenfor det Ekorn fører: velg «Pengene var ikke kommet tilbake». Ingenting er lagret.", avsatt = kr(avsatt), betalt = kr(betalt));
                    spoer!(Spoersmaal { feil: Some(feil), ..s })
                }
                let Some((neste, _)) = tilstand.utfoer(&Hendelse::SkattFastsattMotTilGode { belop: til_gode }) else {
                    spoer!(Spoersmaal { feil: Some(tr!("Ekorn kan ikke føre dette valget slik regnskapet står nå. Velg et annet svar. Er svaret riktig, avklar med regnskapsfører.")), ..s })
                };
                tilstand = neste;
                vv.bilag.push(Bilagskrav { id: "skatteoppgjoer".into(), gjelder: format!("Skatt til gode for {fjoraar} som ikke kommer tilbake ({})", kr(til_gode)), dokument: tr!("Skatteoppgjøret for {fjoraar}", fjoraar), hvorfor: tr!("Skatteoppgjøret viser hva skatten ble, og at ingenting kommer tilbake. Det dokumenterer at beløpet er skattekostnad (bokføringsloven § 10)."), paakrevd: true });
                vv.ferdige.push(Ferdig { flagg: None, forklaring: None, id: s.id.clone(), tittel: s.tittel.clone(), utfall: tr!("{til_gode} av forskuddsskatten kommer ikke tilbake, og er skattekostnad i år.", til_gode = kr(til_gode)), grunn: ditt_svar(), automatisk: false, linje: None, valgt: Some(svar.valg.clone()), spoersmaal: Some(s.clone()) });
            }
        }
        if tilstand.bal.skatt_til_gode > 0 {
            let hva = stoppet.unwrap_or_else(|| tr!(
                "Selskapet har betalt {til_gode} mer i forskuddsskatt enn skatten i balansen, og pengene er ikke kommet tilbake i {aar}: de står til gode hos Skatteetaten 31.12.{aar}. Ekorn fører skatt til gode som kommer tilbake i løpet av året, og ikke en som står over årsskiftet.",
                til_gode = kr(tilstand.bal.skatt_til_gode),
                aar
            ));
            let videre = tr!("Dette skjer nå:\n- Svarene dine er lagret, og ingenting er gått tapt.\n- Kom pengene tilbake i {aar}, står innbetalingen i bankeksporten: svar at den er skatt selskapet hadde til gode, eller legg linja til om den mangler, og kjør veiviseren igjen.\n- Kom de ikke tilbake i {aar}, må en regnskapsfører føre {aar}: ekorn gjennomgang {aar} viser det Ekorn har kommet fram til så langt.", aar);
            vv.utenfor = Some(format!("{hva}\n\n{videre}"));
            vv.merknader = merknader.vist;
            return Ok(vv);
        }
    }

    // Årsslutt: skatteoppgjøret for fjoråret, andre kontoer, saldoen mot banken, ubetalte
    // regninger, lånet og utbytte for året. Et lån gitt i året er kjent når banklinjene er ført,
    // og telles med fra første spørsmål om årsslutten. Det samme gjelder skatt som ikke er betalt.
    if tilstand.bal.laan > 0 && !vv.laansteg {
        vv.laansteg = true;
        vv.steg_i_alt += 1;
    }
    if tilstand.bal.andre_laan > 0 && !vv.selskapslaansteg {
        vv.selskapslaansteg = true;
        vv.steg_i_alt += 1;
    }
    if tilstand.bal.banklaan > 0 && !vv.banklaansteg {
        vv.banklaansteg = true;
        vv.steg_i_alt += 1;
    }
    if utlaan_gitt.iter().any(|g| *g > 0) && !vv.utlaansteg {
        vv.utlaansteg = true;
        vv.steg_i_alt += 1;
    }

    // Et tidligere utbytte som ikke er betalt: betalingsdagen avgjør om det er gjeld i formuen.
    let ubetalt_utbytte = tilstand.bal.avsatt;
    if ubetalt_utbytte > 0 {
        vv.steg_i_alt += 1;
    }

    // Betalbar skatt for fjoråret som ikke er betalt fra kontoen: hva sa skatteoppgjøret?
    if tilstand.bal.skatt > 0 {
        vv.skattesteg = true;
        vv.steg_i_alt += 1;
        let (skatt_ib, rest) = (tilstand.skatt_ib, tilstand.bal.skatt);
        let mut alle = vec![valg(
            "betalt",
            &tr!("Skatten er betalt"),
            &tr!("Da mangler betalingen i fila fra banken, og den rettes der. Ekorn sier hva du gjør."),
        )];
        // Bare et krav under 100 kr kreves ikke inn (skattebetalingsforskriften § 10-4-1). Er noe
        // betalt, er kravet det som er igjen.
        let hundre = 100 * crate::modell::KRONE;
        if rest < hundre {
            alle.push(valg("under_100", &tr!("Ingenting å betale: beløpet var under 100 kr"), &tr!("Det som ikke er betalt av skatten for {fjoraar} ({rest}), går ut av balansen, og årets skattekostnad blir like mye lavere. Skatteoppgjøret er bilaget.", fjoraar, rest = kr(rest))));
        }
        // Skatten ble fastsatt lavere enn avsatt, og selskapet har betalt den, eller så nær at
        // forskjellen verken kreves inn eller betales tilbake. Uten en betaling er den fastsatt
        // til under 100 kr, eller til 0, og det siste fører ikke Ekorn.
        let avsatt = skatt_ib + tilstand.res.skatt_fastsatt;
        let betalt = avsatt - rest;
        if (betalt > 0 || rest >= hundre) && tilstand.res.skatt_fastsatt <= 0 {
            let mut lavere = valg(
                "lavere",
                &tr!("Ingenting mer å betale: skatten ble fastsatt lavere enn avsatt"),
                &tr!("Selskapet har betalt {betalt}. Resten ({rest}) går ut av balansen, og årets skattekostnad blir like mye lavere. Skattepliktig inntekt endres ikke. Skatteoppgjøret er bilaget.", betalt = kr(betalt), rest = kr(rest)),
            );
            lavere.felt.push(belopsfelt("fastsatt", &tr!("Skatten for {fjoraar}, slik skatteoppgjøret viser den", fjoraar)));
            alle.push(lavere);
        }
        alle.push(utenfor(
            "annet",
            &tr!("Noe annet: Skatteetaten krevde et annet beløp, eller skatten ble betalt fra en annen konto"),
            &tr!("Et annet beløp enn det Ekorn kan føre her, eller en betaling som ikke gikk fra selskapets bankkonto, er utenfor det Ekorn fører. Året stopper, og en regnskapsfører må føre det."),
        ));
        let tekst = if rest == skatt_ib {
            tr!("Ved inngangen til {aar} skyldte selskapet {skatt} i skatt for {fjoraar}, og bankeksporten viser ingen betaling av den. Hva sa skatteoppgjøret for {fjoraar}?", aar, skatt = kr(skatt_ib), fjoraar)
        } else {
            tr!("Ved inngangen til {aar} skyldte selskapet {skatt} i skatt for {fjoraar}, og {rest} av det er ikke betalt fra kontoen. Hva sa skatteoppgjøret for {fjoraar}?", aar, skatt = kr(skatt_ib), rest = kr(rest), fjoraar)
        };
        let s = enkelt(
            "skatteoppgjoer",
            tr!("Skatteoppgjøret for {fjoraar}", fjoraar),
            tekst,
            vec![
                tr!("Skatteoppgjøret finner du i Altinn og på skattekontoen hos Skatteetaten. Det viser hva selskapet skulle betale for {fjoraar}.", fjoraar),
                tr!("«Skatte- og avgiftskrav ... som alene utgjør under 100 kroner, betales eller tilbakebetales ikke» (skattebetalingsforskriften § 10-4-1). Selskapet skylder da ikke lenger beløpet: gjelden går ut, og årets skattekostnad blir like mye lavere."),
            ],
            alle,
        );
        let Some(svar) = gyldig(&s, &mut merknader) else { spoer!(s) };
        // Betalt, men ikke i fila: det er grunnlaget som rettes, ikke året som stopper.
        if svar.valg == "betalt" {
            let feil = tr!("Betalingen av skatten for {fjoraar} står ikke i fila fra banken. Ble den betalt fra selskapets konto, mangler den i fila: last ned hele året fra nettbanken, slett {aar}/bankeksport.csv og legg inn den nye fila (ekorn foer {aar} --bank <fil>). Ble den betalt fra en annen konto, eller av deg privat, velg «Noe annet». Ingenting er lagret.", fjoraar, aar);
            spoer!(Spoersmaal { feil: Some(feil), ..s })
        }
        if let Some(v) = s.valg.iter().find(|v| v.id == svar.valg && v.utenfor) {
            let hva = tr!("Du svarte «{svar}». {forklaring} Ekorn kan derfor ikke føre {aar} for deg.", svar = v.tekst, forklaring = v.forklaring, aar);
            let videre = tr!("Dette skjer nå:\n- Svarene dine er lagret, og ingenting er gått tapt.\n- Er svaret riktig, må en regnskapsfører føre {aar}. Gi dem det Ekorn har kommet fram til så langt: ekorn gjennomgang {aar}.\n- Var svaret feil, ta det tilbake og svar på nytt.", aar);
            vv.utenfor = Some(format!("{hva}\n\n{videre}"));
            vv.utenfor_svar = Some(s.id.clone());
            vv.merknader = merknader.vist;
            return Ok(vv);
        }
        // Skatten går ut av balansen mot årets skattekostnad: fordi den ble fastsatt lavere, eller
        // fordi et krav under 100 kr ikke kreves inn.
        let (hendelser, gjelder, hvorfor, utfall) = if svar.valg == "lavere" {
            let Some(fastsatt) = svar.belop("fastsatt").filter(|f| *f > 0 && *f < avsatt && (*f - betalt).abs() < hundre) else {
                // Er den fastsatt som avsatt, og resten under 100 kr, er det svaret over som gjelder.
                if rest < hundre && svar.belop("fastsatt").is_some_and(|f| f >= avsatt && f - betalt < hundre) {
                    spoer!(Spoersmaal { feil: Some(tr!("Skatten er fastsatt til det som var avsatt, eller mer, og mindre enn 100 kr er igjen å betale. Så lite kreves ikke inn: velg «Ingenting å betale: beløpet var under 100 kr». Ingenting er lagret.")), ..s })
                }
                let feil = tr!("Selskapet har betalt {betalt} av skatten for {fjoraar}, og {avsatt} var avsatt. Svaret gjelder når skatteoppgjøret viser mer enn 0 og mindre enn {avsatt}, og under 100 kr fra det som er betalt: så lite kreves ikke inn og betales ikke tilbake. Viser det et annet beløp, skylder selskapet fortsatt skatt, eller det har penger til gode: velg «Noe annet». Ingenting er lagret.", betalt = kr(betalt), avsatt = kr(avsatt), fjoraar);
                spoer!(Spoersmaal { feil: Some(feil), ..s })
            };
            // Det av den fastsatte skatten som ikke er betalt, kreves ikke inn. Resten var for
            // mye avsatt.
            let kreves_ikke = (fastsatt - betalt).max(0);
            let mut hendelser = vec![Hendelse::SkattFastsattLavere { belop: rest - kreves_ikke }];
            if kreves_ikke > 0 {
                hendelser.push(Hendelse::SkattIkkeKrevd { belop: kreves_ikke });
            }
            (
                hendelser,
                format!("Skatt for {fjoraar} fastsatt lavere enn avsatt ({})", kr(rest)),
                tr!("Skatteoppgjøret viser hva skatten ble fastsatt til. Det dokumenterer at resten går ut av balansen mot årets skattekostnad (bokføringsloven § 10)."),
                tr!("Skatten for {fjoraar} ble fastsatt til {fastsatt}. Det som ikke er betalt av det avsatte ({rest}), går ut mot årets skattekostnad.", fjoraar, fastsatt = kr(fastsatt), rest = kr(rest)),
            )
        } else {
            (
                vec![Hendelse::SkattIkkeKrevd { belop: rest }],
                format!("Betalbar skatt for {fjoraar} som ikke kreves inn ({})", kr(rest)),
                tr!("Skatteoppgjøret viser at det ikke er noe å betale, fordi kravet er under 100 kr (skattebetalingsforskriften § 10-4-1). Det dokumenterer at gjelden går ut (bokføringsloven § 10)."),
                tr!("Det som ikke er betalt av skatten for {fjoraar} ({rest}), kreves ikke inn, og går ut mot årets skattekostnad.", fjoraar, rest = kr(rest)),
            )
        };
        for hendelse in &hendelser {
            let Some((neste, _)) = tilstand.utfoer(hendelse) else {
                spoer!(Spoersmaal { feil: Some(tr!("Ekorn kan ikke føre dette valget slik regnskapet står nå. Velg et annet svar. Er svaret riktig, avklar med regnskapsfører.")), ..s })
            };
            tilstand = neste;
        }
        vv.bilag.push(Bilagskrav { id: "skatteoppgjoer".into(), gjelder, dokument: tr!("Skatteoppgjøret for {fjoraar}", fjoraar), hvorfor, paakrevd: true });
        vv.ferdige.push(Ferdig { flagg: None, forklaring: None, id: s.id.clone(), tittel: s.tittel.clone(), utfall, grunn: ditt_svar(), automatisk: false, linje: None, valgt: Some(svar.valg.clone()), spoersmaal: Some(s.clone()) });
    }
    let med_megler = g.megler.is_some();
    let mut kontoer = enkelt(
        "kontoer",
        tr!("Andre bankkontoer"),
        if med_megler {
            tr!("Har selskapet andre kontoer enn bankkontoen bankeksporten er fra, og kontoen hos megleren fila derfra gjelder? Tenk også på sparekonto, valutakonto, kontoer i andre banker og kontoer hos andre meglere.")
        } else {
            tr!("Har selskapet andre bankkontoer enn den bankeksporten er fra? Tenk også på sparekonto, valutakonto, kontoer i andre banker og en konto hos Nordnet eller en annen megler.")
        },
        if med_megler {
            vec![tr!("Regnskapet skal ha med alle kontoene selskapet har. Ekorn fører én bankkonto og én konto hos megler. Årsoppgavene fra banken og megleren viser alle kontoene selskapet har der.")]
        } else {
            vec![tr!("Regnskapet skal ha med alle kontoene selskapet har. Ekorn fører én bankkonto, og én konto hos en megler når fila med bevegelsene der er lagt ved. Årsoppgaven fra banken viser alle kontoene selskapet har der.")]
        },
        Vec::new(),
    );
    if med_megler {
        // Med fila fra megleren gjelder spørsmålet de to kontoene: et svar gitt før den kom, står ikke.
        kontoer.gjelder = "megler".into();
        kontoer.valg.push(valg("nei", &tr!("Nei, bare disse to kontoene"), &tr!("Regnskapet fører disse to kontoene, og begge kontrolleres mot årsoppgavene.")));
    } else {
        kontoer.valg.push(valg("nei", &tr!("Nei, bare denne kontoen"), &tr!("Regnskapet fører denne kontoen, og saldoen kontrolleres mot banken.")));
        kontoer.valg.push(utenfor("megler", &tr!("Ja, en konto hos en megler med aksjer i norske børsnoterte selskaper"), &tr!("Ekorn fører kontoen når fila med bevegelsene hos megleren er lagt ved (ekorn foer <år> --megler <fil>). Uten den stopper året, og en regnskapsfører må føre det.")));
    }
    kontoer.valg.push(utenfor("ja", &tr!("Ja, selskapet har flere kontoer"), &tr!("En konto til, også en som står med 0, er utenfor det Ekorn fører i dag. Året stopper, og en regnskapsfører må føre det.")));

    // Det som ikke står i bankfila, og som ville gitt feil tall uten at Ekorn kunne se det.
    let mut utbytte_ubetalt = valg("utbytte_ubetalt", &tr!("Ikke noe av dette, men dere vedtok i {aar} et utbytte som ikke var betalt ut 31.12", aar), &tr!("Står som avsatt utbytte per 31.12 og reduserer egenkapitalen i {aar}. Det går i aksjonærregisteroppgaven for {aar}, fordi det ble vedtatt da. Styrets forslag hører ikke hjemme her: forslaget for {fjoraar} er alt med, betalt eller ikke, og forslaget for {aar} spør Ekorn om til slutt.", aar, fjoraar));
    utbytte_ubetalt.felt.push(belopsfelt("belop", &tr!("Beløpet som ikke var betalt 31.12")));
    utbytte_ubetalt.felt.extend(vedtaksfelt(fjoraar));
    utbytte_ubetalt.felt.push(Felt { id: "betalingsdag".into(), ledetekst: tr!("Dagen utbyttet skal betales, ifølge protokollen"), slag: Feltslag::Dato, valgfritt: false });
    // Utbytte en eierpost har vedtatt i året og ikke betalt per 31.12. Det er inntekt i
    // vedtaksåret (skatteloven § 14-2 første ledd) og en fordring til pengene kommer.
    let mut til_gode: Vec<TilGode> = Vec::new();
    let utdelere: Vec<(usize, &crate::spor::Eierpost)> = g.selskap.eid_i(aar).collect();
    let til_gode_fra_foer = tilstand.bal.fordring;
    let til_gode_felt = |valgfritt: bool| -> Vec<Felt> {
        utdelere
            .iter()
            .map(|(i, p)| {
                let ledetekst = if valgfritt {
                    tr!("Har også {selskap} vedtatt et utbytte i {aar} som ikke var kommet inn 31.12? Beløpet (la stå tomt hvis ikke)", selskap = p.selskap, aar)
                } else {
                    tr!("{selskap}: vedtatt i {aar} og ikke kommet inn 31.12 (0 hvis ingen)", selskap = p.selskap, aar)
                };
                Felt { valgfritt, ..belopsfelt(&format!("post{i}"), &ledetekst) }
            })
            .collect()
    };
    utbytte_ubetalt.felt.extend(til_gode_felt(true));
    let mut utbytte_til_gode = valg(
        "utbytte_til_gode",
        &tr!("Ikke noe av dette, men et selskap dere eier aksjer i, vedtok i {aar} et utbytte som ikke var kommet inn på kontoen 31.12", aar),
        &tr!("Føres som inntekt i {aar} og som «kortsiktige fordringer» per 31.12: utbytte er inntekt det året generalforsamlingen i selskapet vedtok det (skatteloven § 14-2). Når pengene kommer, er det ikke en ny inntekt. Protokollen fra den generalforsamlingen er bilaget. Har dere også selv vedtatt et utbytte som ikke var betalt ut 31.12, velg det svaret og oppgi utbyttet til gode der.", aar),
    );
    utbytte_til_gode.felt = til_gode_felt(false);
    // Aksjer som er solgt i året uten at noe av salgssummen var betalt 31.12. Salget står ikke
    // i banken, og føres her: kostprisen ut, gevinst eller tap, og en fordring på kjøperen.
    let mut salg_ubetalt = valg(
        "salg_ubetalt",
        &tr!("Ikke noe av dette, men selskapet solgte aksjer i {aar} uten at noe av salgssummen var kommet inn på kontoen 31.12", aar),
        &tr!("Salget føres i {aar}, det året aksjene gikk over til kjøperen: kostprisen går ut av balansen, forskjellen mot salgssummen er gevinst eller tap, og det kjøperen skylder, står som «kortsiktige fordringer». Når pengene kommer, er det ikke en ny inntekt. Salgsavtalen er bilaget. Er en del av salgssummen betalt i {aar}, er dette ikke svaret: oppgi resten på linjen i bankeksporten der oppgjøret kom.", aar),
    );
    salg_ubetalt.felt = vec![
        Felt { id: "solgt".into(), ledetekst: tr!("Hvilket selskap var aksjene i?"), slag: Feltslag::Valg(utdelere.iter().map(|(i, p)| (i.to_string(), p.selskap.clone())).collect()), valgfritt: false },
        belopsfelt("kostpris", &tr!("Kostprisen for aksjene som ble solgt (hele posten, eller den solgte delen)")),
        belopsfelt("salgssum", &tr!("Salgssummen ifølge avtalen")),
    ];
    salg_ubetalt.felt.extend(til_gode_felt(true));
    let mut svarvalg = vec![valg("nei", &tr!("Nei, ingenting av dette"), &tr!("Da føres året slik bankfila og svarene dine viser.")), utbytte_ubetalt];
    if !utdelere.is_empty() {
        svarvalg.push(utbytte_til_gode);
        svarvalg.push(salg_ubetalt);
    }
    svarvalg.push(utenfor("ja", &tr!("Ja, minst én av dem"), &tr!("Det er utenfor det Ekorn fører i dag. Året stopper, og en regnskapsfører må føre det.")));
    let utenfor_ekorn = Spoersmaal {
        lov: vec!["sktl 2-38".into(), "sktl 6-24".into(), "sktl 14-2".into(), "rskl 5-3".into(), "asl 7-6".into()],
        ..enkelt(
            "utenfor_ekorn",
            tr!("Det Ekorn ikke fører"),
            tr!("Gjelder noe av dette for {aar}? Les hele lista før du svarer. Ekorn kan ikke se noe av det i bankfila, og tallene blir feil hvis det er med uten at du sier fra.", aar),
            vec![
                tr!("– Selskapet eier, eller har i løpet av året eid, aksjer i et utenlandsk selskap. Reglene for skatt på utbytte og gevinst er andre enn for norske aksjer (skatteloven § 2-38)."),
                tr!("– Selskapet har betalt megler, advokat eller annen rådgiver for å kjøpe eller selge aksjer. De kostnadene gir ikke fradrag (skatteloven § 6-24)."),
                tr!("– Et selskap dere eier aksjer i, er gått konkurs eller blir avviklet. Aksjer som har falt i verdi uten det, spør Ekorn om etterpå."),
                tr!("– Dere vedtok i {aar} to eller flere utbytter som ikke var betalt 31.12, eller et ekstraordinært utbytte på grunnlag av en mellombalanse (aksjeloven § 8-2 a).", aar),
                tr!("– Aksjer er solgt til en pris som avhenger av noe som skjer senere, eller mot noe annet enn penger. Et salg der salgssummen ikke var betalt 31.12, har sitt eget svar under."),
                tr!("– Selskapet har fått konsernbidrag, eller fått tilbake innbetalt kapital fra et selskap det eier aksjer i."),
                tr!("– Etter stiftelsen har noen kjøpt, solgt, arvet eller fått aksjer i selskapet i {aar}, eller antallet aksjer eller aksjekapitalen er endret på en annen måte enn ved en kapitalforhøyelse som står i selskap.yaml.", aar),
                tr!("– Selskapet har revisor, eller har ikke besluttet å unnlate revisjon (aksjeloven § 7-6). Ekorn sender årsregnskapet som ikke revidert. Enhetsregisteret viser om selskapet har revisor."),
            ]
            .into_iter()
            // Utbytte til gode på aksjer hos megleren fører ikke Ekorn: der stopper året.
            .chain(med_megler.then(|| tr!("– Et selskap dere har aksjer i hos megleren, vedtok i {aar} et utbytte som ikke var kommet inn på kontoen hos megleren 31.12.", aar)))
            .chain((til_gode_fra_foer > 0).then(|| tr!("Selskapet har {fordring} i utbytte til gode fra tidligere år som ikke er betalt inn. Det står fortsatt i balansen, og skal ikke oppgis en gang til.", fordring = kr(til_gode_fra_foer))))
            // Et utbytte eller et salg som er gjort opp mot lånet fra et annet selskap, står ikke i banken.
            .chain((vv.selskapslaansteg && !utdelere.is_empty()).then(|| {
                tr!("Har {laangiver} vedtatt et utbytte til selskapet, eller kjøpt aksjer av selskapet, og er det gjort opp mot lånet i stedet for å bli betalt (motregning)? Det fører Ekorn: velg svaret for utbytte eller salg som ikke var kommet inn på kontoen 31.12, så spør Ekorn om motregningen etterpå.", laangiver = laangivere(&g.selskap).unwrap_or_else(|| tr!("långiveren")))
            }))
            .collect(),
            svarvalg,
        )
    };
    let mut ikke_forfalt = 0;
    for s in [kontoer, utenfor_ekorn] {
        let Some(svar) = gyldig(&s, &mut merknader) else { spoer!(s) };
        if let Some(v) = s.valg.iter().find(|v| v.id == svar.valg && v.utenfor) {
            vv.trenger_megler = svar.valg == "megler" && !med_megler;
            let (hva, videre) = if vv.trenger_megler {
                (tr!("Du svarte «{svar}». {forklaring}", svar = v.tekst, forklaring = v.forklaring), uten_meglerfil(aar))
            } else {
                let hva = tr!("Du svarte «{svar}». {forklaring} Ekorn kan derfor ikke føre {aar} for deg.", svar = v.tekst, forklaring = v.forklaring, aar);
                let videre = tr!("Dette skjer nå:\n- Svarene dine er lagret, og ingenting er gått tapt.\n- Er svaret riktig, må en regnskapsfører føre {aar}. Gi dem det Ekorn har kommet fram til så langt: ekorn gjennomgang {aar}.\n- Var svaret feil, ta det tilbake og svar på nytt.", aar);
                (hva, videre)
            };
            vv.utenfor = Some(format!("{hva}\n\n{videre}"));
            vv.utenfor_svar = Some(s.id.clone());
            vv.merknader = merknader.vist;
            return Ok(vv);
        }
        let mut utfall = svartekst(&s, &svar);
        if svar.valg == "utbytte_ubetalt" {
            let (vedtak, senere) = match ubetalt_vedtak(&svar, aar, &tilstand, forslag_fjor, tilstand.bal.aksjekapital - aapning.aksjekapital) {
                Ok(v) => v,
                Err(feil) => spoer!(Spoersmaal { feil: Some(feil), ..s }),
            };
            let (dato, belop) = (dato_no(&vedtak.dato), vedtak.belop);
            if let Some((neste, _)) = tilstand.utfoer(&Hendelse::UtbytteVedtattUbetalt { belop }) {
                tilstand = neste;
            }
            ikke_forfalt += if senere { belop } else { 0 };
            utfall = tr!("Utbytte på {belop}, vedtatt {dato} og ikke betalt 31.12.", belop = kr(belop), dato);
            etter_svar.push(format!("Utbytte på {}, vedtatt {dato}: ført som «Utbytte vedtatt i året, ikke betalt» etter svar i veiviseren.", kr(belop)));
            vv.bilag.push(Bilagskrav {
                id: s.id.clone(),
                gjelder: format!("Utbytte vedtatt {dato}, ikke betalt per 31.12.{aar} ({})", kr(belop)),
                dokument: tr!("Protokoll fra generalforsamlingen som vedtok utbyttet ({dato})", dato),
                hvorfor: tr!("Utbytte vedtas av generalforsamlingen, og vedtaket skal stå i en signert protokoll (aksjeloven § 5-16 og § 8-2). Den er bilaget for gjelden til eierne."),
                paakrevd: true,
            });
            vv.vedtak.push(vedtak);
        }
        // Aksjer solgt uten at noe er betalt. Banklinjene er ført, så en innbetaling i året kan
        // ikke gjelde et salg som først føres her.
        if s.id == "utenfor_ekorn" && svar.valg == "salg_ubetalt" {
            let Some((_, post)) = svar.felt.get("solgt").and_then(|i| i.parse::<usize>().ok()).and_then(|i| utdelere.iter().find(|(nr, _)| *nr == i)) else {
                spoer!(Spoersmaal { feil: Some(tr!("Velg selskapet aksjene var i.")), ..s })
            };
            let kategori = match post.kategori() {
                Ok(k) => k,
                Err(feil) => spoer!(Spoersmaal { feil: Some(feil), ..s }),
            };
            let Some(kost) = svar.belop("kostpris").filter(|k| *k > 0) else {
                spoer!(Spoersmaal { feil: Some(tr!("Oppgi kostprisen for aksjene som ble solgt, som et beløp over 0. Den står i kjøpsavtalen eller i selskap.yaml.")), ..s })
            };
            let Some(belop) = svar.belop("salgssum").filter(|b| *b > 0) else {
                spoer!(Spoersmaal { feil: Some(tr!("Oppgi salgssummen ifølge avtalen, som et beløp over 0.")), ..s })
            };
            let rad = format!("Solgt og ikke betalt 31.12: {} ({}, kostpris {})", post.selskap, sprak::med(Sprak::Nb, || eierpostslag(kategori)), t(kost).replace(' ', ""));
            // Er aksjene skrevet ned, går nedskrivningen på dem ut først, som ved et salg i banken.
            let frigjort = match nedskrivning_ut_ved_salg(g, &tilstand.bal, &salg, &(rad.clone(), kategori, kost), &ned_eierposter) {
                Ok(frigjort) => frigjort,
                Err(feil) => spoer!(Spoersmaal { feil: Some(feil), ..s }),
            };
            let foer_salget = frigjort.and_then(|(_, ut)| tilstand.utfoer(&Hendelse::ReverseringEierpost { belop: ut, kategori })).map(|(neste, _)| neste);
            match foer_salget.as_ref().unwrap_or(&tilstand).utfoer(&Hendelse::SalgPaaKreditt { belop, kost, kategori }) {
                Some((neste, _)) => tilstand = neste,
                None => spoer!(Spoersmaal { feil: Some(tr!("Kostprisen {kost} er større enn det som står på linjen ({linja}). Sjekk kostprisen i kjøpsavtalen.", kost = kr(kost), linja = kr(tilstand.bal.eierposter(kategori)))), ..s }),
            }
            if let (Some((i, ut)), true) = (frigjort, foer_salget.is_some()) {
                etter_svar.push(ned_eierposter.gaatt_ut(i, ut, &post.selskap));
            }
            salg.push((rad.clone(), kategori, kost));
            salgsdel.ubetalt = Some((rad, belop));
            etter_svar.push(format!("Salg av aksjene i {}, salgssum {}: ført i {aar} med «Kortsiktige fordringer» etter svar i veiviseren.", post.selskap, kr(belop)));
            vv.bilag.push(Bilagskrav {
                id: "salg-ubetalt-avtale".into(),
                gjelder: format!("Salg av aksjene i {}, ikke betalt 31.12.{aar} ({})", post.selskap, kr(belop)),
                dokument: tr!("Salgsavtale eller sluttseddel for aksjene"),
                hvorfor: tr!("Salget står ikke i banken. Avtalen viser at aksjene ble solgt i {aar}, salgssummen og når den skal betales (bokføringsloven §§ 10 og 11).", aar),
                paakrevd: true,
            });
            utfall = tr!("Aksjene i {selskap} er solgt for {belop}, som ikke var betalt 31.12: salget er ført i {aar}.", selskap = post.selskap, belop = kr(belop), aar);
        }
        // Utbytte selskapet har til gode. Banklinjene er ført, så en innbetaling i året kan
        // ikke gjelde et utbytte som først står til gode 31.12.
        if s.id == "utenfor_ekorn" && matches!(svar.valg.as_str(), "utbytte_til_gode" | "utbytte_ubetalt" | "salg_ubetalt") {
            let paakrevd = svar.valg == "utbytte_til_gode";
            let mut etter = tilstand.clone();
            for (i, p) in &utdelere {
                let felt = format!("post{i}");
                if !paakrevd && svar.felt.get(&felt).is_none_or(|f| f.trim().is_empty()) {
                    continue;
                }
                let Some(belop) = svar.belop(&felt).filter(|b| *b >= 0) else {
                    spoer!(Spoersmaal { feil: Some(tr!("Skriv utbyttet fra {selskap} som et beløp i kroner, 0 hvis det ikke er noe.", selskap = p.selskap)), ..s })
                };
                if belop == 0 {
                    continue;
                }
                let Some(andel) = p.eierandel else {
                    spoer!(Spoersmaal { feil: Some(tr!("Eierposten «{selskap}» mangler eierandel_prosent i selskap.yaml. Legg den inn, og kjør veiviseren igjen.", selskap = p.selskap)), ..s })
                };
                // Fullt fritak krever konsern 31.12. Er et datterselskap solgt i året, er det
                // ikke gitt, og spørsmålet om eierandelen 31.12 stilles bare for mottatt utbytte.
                if andel > KONSERNGRENSE && solgt_datter {
                    spoer!(Spoersmaal { feil: Some(tr!("Aksjer i et datterselskap er solgt i {aar}, og {selskap} har vedtatt et utbytte som ikke er betalt. Om det utbyttet er helt fritatt for skatt, avhenger av eierandelen 31.12. Det avgjør ikke Ekorn for et utbytte som ikke er betalt: avklar med regnskapsfører.", aar, selskap = p.selskap)), ..s })
                }
                match etter.utfoer(&Hendelse::UtbytteTilGode { belop, andel }) {
                    Some((neste, _)) => etter = neste,
                    None => spoer!(Spoersmaal { feil: Some(tr!("Ekorn kan ikke føre dette valget slik regnskapet står nå. Velg et annet svar. Er svaret riktig, avklar med regnskapsfører.")), ..s }),
                }
                til_gode.push(TilGode { selskap: p.selskap.clone(), andel, belop });
            }
            if paakrevd && til_gode.is_empty() {
                spoer!(Spoersmaal { feil: Some(tr!("Oppgi et beløp over 0 for minst ett selskap, eller velg et annet svar.")), ..s })
            }
            tilstand = etter;
            for (nr, t) in til_gode.iter().enumerate() {
                etter_svar.push(format!("Utbytte til gode fra {}, {}: ført som inntekt og «Kortsiktige fordringer» etter svar i veiviseren.", t.selskap, kr(t.belop)));
                vv.bilag.push(Bilagskrav {
                    id: format!("utbytte-til-gode-{}", nr + 1),
                    gjelder: format!("Utbytte til gode fra {} 31.12.{aar} ({})", t.selskap, kr(t.belop)),
                    dokument: tr!("Protokollen fra generalforsamlingen i {selskap} som vedtok utbyttet", selskap = t.selskap),
                    hvorfor: tr!("Utbyttet står ikke i banken. Protokollen viser at det ble vedtatt i {aar}, og beløpet (bokføringsloven §§ 10 og 11).", aar),
                    paakrevd: true,
                });
            }
            if !til_gode.is_empty() {
                let om = tr!("Utbytte til gode per 31.12: {sum}, inntekt i {aar}.", sum = kr(til_gode.iter().map(|t| t.belop).sum()), aar);
                utfall = if paakrevd { om } else { format!("{utfall} {om}") };
            }
        }
        vv.ferdige.push(Ferdig { flagg: None, forklaring: None, id: s.id.clone(), tittel: s.tittel.clone(), utfall, grunn: ditt_svar(), automatisk: false, linje: None, valgt: Some(svar.valg.clone()), spoersmaal: Some(s.clone()) });
    }

    // Et datterselskap eller tilknyttet selskap som er solgt ned i året, står bare på samme
    // linje i balansen når selskapet fortsatt har innflytelsen 31.12 (regnskapsloven §§ 1-3 og
    // 1-4). selskap.yaml har eierandelen fra før salget, så Ekorn spør.
    for (p, _) in g.selskap.eierposter_31_12(aar, &salg).into_iter().filter(|(p, rest)| *rest > 0 && *rest < p.kostpris) {
        let (Some(i), Ok(kategori)) = (g.selskap.eierposter.iter().position(|e| std::ptr::eq(e, p)), p.kategori()) else { continue };
        let flyttes = tr!("Den flyttingen fører ikke Ekorn. Året stopper, og en regnskapsfører må føre det.");
        let (tekst, hjelp, lov, ja, nei, da) = match kategori {
            Kategori::Datter => (
                tr!("Selskapet solgte en del av aksjene i {selskap} i {aar}. Er {selskap} fortsatt et datterselskap 31.12.{aar}?", selskap = p.selskap, aar),
                tr!("Et selskap er et datterselskap når eieren har bestemmende innflytelse over det: flertallet av stemmene, eller rett til å velge eller avsette flertallet i styret (regnskapsloven § 1-3). Da står aksjene på linjen «Aksjer i datterselskap» i balansen."),
                "rskl 1-3",
                tr!("Ja, selskapet har fortsatt bestemmende innflytelse"),
                tr!("Nei, ikke lenger"),
                tr!("Aksjene skal da stå på en annen linje i balansen: «Investeringer i tilknyttet selskap» fra 20 % av stemmene, ellers «Andre aksjer»."),
            ),
            Kategori::Tilknyttet => (
                tr!("Selskapet solgte en del av aksjene i {selskap} i {aar}. Eier selskapet fortsatt 20 % eller mer av stemmene i {selskap} 31.12.{aar}?", selskap = p.selskap, aar),
                tr!("Et selskap regnes som tilknyttet når eieren har betydelig innflytelse, som normalt foreligger ved minst 20 % av stemmene (regnskapsloven § 1-4). Da står aksjene på linjen «Investeringer i tilknyttet selskap» i balansen."),
                "rskl 1-4",
                tr!("Ja, 20 % eller mer"),
                tr!("Nei, under 20 %"),
                tr!("Aksjene skal da stå på linjen «Andre aksjer» i balansen."),
            ),
            Kategori::Andre => continue,
        };
        vv.steg_i_alt += 1;
        let s = Spoersmaal {
            gjelder: p.selskap.clone(),
            lov: vec![lov.into()],
            ..enkelt(
                &balanselinje_id(i),
                tr!("{selskap} etter salget", selskap = p.selskap),
                tekst,
                vec![hjelp],
                vec![valg("ja", &ja, &tr!("Aksjene blir stående på linjen «{linje}».", linje = eierpostlinje(kategori))), utenfor("nei", &nei, &format!("{da} {flyttes}"))],
            )
        };
        let Some(svar) = gyldig(&s, &mut merknader) else { spoer!(s) };
        if let Some(v) = s.valg.iter().find(|v| v.id == svar.valg && v.utenfor) {
            let hva = tr!("Du svarte «{svar}». {forklaring} Ekorn kan derfor ikke føre {aar} for deg.", svar = v.tekst, forklaring = v.forklaring, aar);
            let videre = tr!("Dette skjer nå:\n- Svarene dine er lagret, og ingenting er gått tapt.\n- Er svaret riktig, må en regnskapsfører føre {aar}. Gi dem det Ekorn har kommet fram til så langt: ekorn gjennomgang {aar}.\n- Var svaret feil, ta det tilbake og svar på nytt.", aar);
            vv.utenfor = Some(format!("{hva}\n\n{videre}"));
            vv.utenfor_svar = Some(s.id.clone());
            vv.merknader = merknader.vist;
            return Ok(vv);
        }
        vv.ferdige.push(Ferdig { flagg: None, forklaring: None, id: s.id.clone(), tittel: s.tittel.clone(), utfall: svartekst(&s, &svar), grunn: ditt_svar(), automatisk: false, linje: None, valgt: Some(svar.valg.clone()), spoersmaal: Some(s.clone()) });
    }

    // Verdien av aksjene i andre selskaper 31.12. De står til kostpris, og skrives ned når
    // verdien har falt og fallet ikke ventes å gå over (regnskapsloven § 5-3 tredje ledd).
    // Aksjer som er skrevet ned fra før, føres tilbake når grunnen til nedskrivningen er borte.
    // Det hver eierpost er skrevet ned med nå: fra 01.01, minus det som gikk ut ved salg i året.
    let ned_foer = |i: usize| ned_eierposter.naa(i);
    let mut verdiendringer: BTreeMap<usize, (i64, i64)> = BTreeMap::new();
    let eid: Vec<(usize, &spor::Eierpost, i64)> = g.selskap.eierposter_31_12(aar, &salg).into_iter().filter(|(_, rest)| *rest > 0).filter_map(|(p, rest)| g.selskap.eierposter.iter().position(|e| std::ptr::eq(e, p)).map(|i| (i, p, rest))).collect();
    // Steget er talt med fra start. Er alle aksjene solgt i året, faller det bort.
    if vv.verdifallsteg && eid.is_empty() {
        vv.verdifallsteg = false;
        vv.steg_i_alt -= 1;
    }
    if !eid.is_empty() {
        let skrevet_ned: Vec<&(usize, &spor::Eierpost, i64)> = eid.iter().filter(|(i, ..)| ned_foer(*i) > 0).collect();
        let mut oppgi = valg("verdi", &tr!("Nei, oppgi hva aksjene er verdt"), &tr!("Aksjene skrives ned til verdien du oppgir. Er aksjer som er skrevet ned fra før, verdt mer igjen, føres nedskrivningen tilbake, aldri til mer enn kostprisen."));
        oppgi.felt = eid.iter().map(|(i, p, rest)| Felt { id: format!("post{i}"), ledetekst: tr!("Aksjene i {selskap}, som står til {bokfoert}: verdien 31.12.{aar} (la stå tomt når de står som de skal)", selskap = p.selskap, bokfoert = kr(rest - ned_foer(*i)), aar), slag: Feltslag::Belop, valgfritt: true }).collect();
        let holder = if skrevet_ned.is_empty() {
            tr!("Ja, ingen av dem har falt i verdi på en måte som ikke ventes å gå over")
        } else {
            tr!("Ja, ingen av dem har falt i verdi på en måte som ikke ventes å gå over, og aksjene som er skrevet ned fra før, er ikke verdt mer enn de står til")
        };
        let mut hjelp = vec![
            tr!("Aksjer i andre selskaper står i balansen til kostpris. Har verdien falt, og fallet ikke ventes å gå over, skal aksjene skrives ned til virkelig verdi (regnskapsloven § 5-3). Et fall som ventes å gå over, endrer ingenting, og aksjer skrives aldri opp over kostpris."),
            tr!("Virkelig verdi er det aksjene kunne vært solgt for. Selskapets siste årsregnskap, prisen i en ny emisjon eller et salg av aksjer i selskapet sier noe om den."),
            tr!("En nedskrivning er en kostnad i regnskapet, men gir ikke fradrag i skatten, og det som føres tilbake senere, er ikke skattepliktig inntekt."),
        ];
        for (i, p, rest) in &skrevet_ned {
            hjelp.push(tr!("Aksjene i {selskap} kostet {kost} og er skrevet ned med {ned}. Er grunnen til nedskrivningen borte, helt eller delvis, skal den føres tilbake.", selskap = p.selskap, kost = kr(*rest), ned = kr(ned_foer(*i))));
        }
        let s = Spoersmaal {
            // Endres aksjene selskapet eier, eller det de står til, gjelder ikke svaret lenger.
            gjelder: eid.iter().map(|(i, _, rest)| format!("{i}: {}", t(rest - ned_foer(*i)).replace(' ', ""))).collect::<Vec<_>>().join(", "),
            lov: vec!["rskl 5-3".into(), "bokfl 11".into()],
            ..enkelt(
                "verdifall",
                tr!("Verdien av aksjene"),
                tr!("Er aksjene selskapet eier i andre selskaper, verdt minst det de står til i balansen 31.12.{aar}?", aar),
                hjelp,
                vec![
                    valg("ja", &holder, &tr!("Ingenting skrives ned eller føres tilbake.")),
                    oppgi,
                    utenfor("usikker", &tr!("Jeg vet ikke hva aksjene er verdt"), &tr!("Aksjene skal vurderes når årsregnskapet lages (regnskapsloven § 5-3), og det kan ikke Ekorn gjøre for deg. Året stopper til verdien er avklart, for eksempel med regnskapsfører.")),
                ],
            )
        };
        let Some(svar) = gyldig(&s, &mut merknader) else { spoer!(s) };
        if let Some(v) = s.valg.iter().find(|v| v.id == svar.valg && v.utenfor) {
            let hva = tr!("Du svarte «{svar}». {forklaring} Ekorn kan derfor ikke føre {aar} for deg.", svar = v.tekst, forklaring = v.forklaring, aar);
            let videre = tr!("Dette skjer nå:\n- Svarene dine er lagret, og ingenting er gått tapt.\n- Er svaret riktig, må en regnskapsfører føre {aar}. Gi dem det Ekorn har kommet fram til så langt: ekorn gjennomgang {aar}.\n- Var svaret feil, ta det tilbake og svar på nytt.", aar);
            vv.utenfor = Some(format!("{hva}\n\n{videre}"));
            vv.utenfor_svar = Some(s.id.clone());
            vv.merknader = merknader.vist;
            return Ok(vv);
        }
        let mut utfall = svartekst(&s, &svar);
        if svar.valg == "verdi" {
            // Verdien per selskap regnes fra eierpostene i selskap.yaml. Stemmer de ikke med
            // balansen, vet ikke Ekorn hva aksjene i hvert selskap står til.
            for k in [Kategori::Datter, Kategori::Tilknyttet, Kategori::Andre] {
                let liste: i64 = eid.iter().filter(|(_, p, _)| p.kategori().ok() == Some(k)).map(|(.., rest)| rest).sum();
                if liste != tilstand.bal.eierposter(k) {
                    spoer!(Spoersmaal { feil: Some(tr!("Eierpostene i selskap.yaml har kostpris {liste} på linjen «{linje}», men i regnskapet er kostprisen {balanse} der. Da vet ikke Ekorn hva aksjene i hvert selskap står til. Rett eierpostene i selskap.yaml (kjøp, salg og kostpris) før noe skrives ned.", liste = kr(liste), linje = eierpostlinje(k), balanse = kr(tilstand.bal.eierposter(k)))), ..s });
                }
            }
            let mut ny = tilstand.clone();
            let mut deler: Vec<String> = Vec::new();
            for (i, p, rest) in &eid {
                let felt = format!("post{i}");
                if svar.felt.get(&felt).is_none_or(|f| f.trim().is_empty()) {
                    continue;
                }
                let Some(verdi) = svar.belop(&felt).filter(|v| *v >= 0) else {
                    spoer!(Spoersmaal { feil: Some(tr!("Skriv verdien av aksjene i {selskap} som et beløp i kroner, 0 eller mer.", selskap = p.selskap)), ..s })
                };
                // Nedskrivningen følges fra år til år på navnet, så det må være ett.
                if g.selskap.eid_i(aar).filter(|(_, e)| norm(&e.selskap) == norm(&p.selskap)).count() > 1 {
                    spoer!(Spoersmaal { feil: Some(tr!("Aksjene i {selskap} står som flere eierposter i selskap.yaml. Da kan ikke Ekorn følge nedskrivningen fra år til år, og fører den ikke. En regnskapsfører må føre {aar}.", selskap = p.selskap, aar)), ..s })
                }
                let kategori = p.kategori()?;
                let (ned, bokfoert) = (ned_foer(*i), rest - ned_foer(*i));
                let h = match verdi.cmp(&bokfoert) {
                    std::cmp::Ordering::Less => Hendelse::NedskrivningEierpost { belop: bokfoert - verdi, kategori },
                    std::cmp::Ordering::Greater if ned > 0 => Hendelse::ReverseringEierpost { belop: (verdi - bokfoert).min(ned), kategori },
                    std::cmp::Ordering::Greater => spoer!(Spoersmaal { feil: Some(tr!("Aksjene i {selskap} står til kostpris ({bokfoert}), og aksjer skrives ikke opp over kostpris (regnskapsloven § 5-3). La feltet stå tomt.", selskap = p.selskap, bokfoert = kr(bokfoert))), ..s }),
                    std::cmp::Ordering::Equal => spoer!(Spoersmaal { feil: Some(tr!("Aksjene i {selskap} står alt til {bokfoert}. La feltet stå tomt når verdien ikke er endret.", selskap = p.selskap, bokfoert = kr(bokfoert))), ..s }),
                };
                let Some((neste, _)) = ny.utfoer(&h) else {
                    spoer!(Spoersmaal { feil: Some(tr!("Ekorn kan ikke føre endringen for aksjene i {selskap}: det som står på linjen i balansen, stemmer ikke med eierpostene i selskap.yaml. Avklar med regnskapsfører.", selskap = p.selskap)), ..s })
                };
                ny = neste;
                match h {
                    Hendelse::NedskrivningEierpost { belop, .. } => {
                        verdiendringer.insert(*i, (belop, 0));
                        deler.push(tr!("Aksjene i {selskap} skrives ned med {belop}, til {verdi}.", selskap = p.selskap, belop = kr(belop), verdi = kr(bokfoert - belop)));
                        etter_svar.push(format!("Aksjene i {}: skrevet ned med {} til {} etter svar i veiviseren.", p.selskap, kr(belop), kr(bokfoert - belop)));
                    }
                    Hendelse::ReverseringEierpost { belop, .. } => {
                        verdiendringer.insert(*i, (0, belop));
                        deler.push(tr!("{belop} av nedskrivningen på aksjene i {selskap} føres tilbake, så de står til {verdi}.", selskap = p.selskap, belop = kr(belop), verdi = kr(bokfoert + belop)));
                        etter_svar.push(format!("Aksjene i {}: {} av nedskrivningen ført tilbake, til {}, etter svar i veiviseren.", p.selskap, kr(belop), kr(bokfoert + belop)));
                    }
                    _ => {}
                }
            }
            if deler.is_empty() {
                spoer!(Spoersmaal { feil: Some(tr!("Oppgi verdien for aksjene i minst ett selskap, eller svar at ingen av dem har falt i verdi.")), ..s });
            }
            tilstand = ny;
            utfall = deler.join(" ");
            vv.bilag.push(Bilagskrav {
                id: "verdifall-grunnlag".into(),
                gjelder: format!("Verdien av aksjene i andre selskaper 31.12.{aar}"),
                dokument: tr!("Grunnlaget for verdien av aksjene, for eksempel selskapets siste årsregnskap, en emisjonskurs eller en verdivurdering"),
                hvorfor: tr!("Nedskrivningen står ikke i banken. Balansepostene skal være dokumentert når årsregnskapet lages (bokføringsloven § 11), og grunnlaget viser hvorfor aksjene står til den verdien."),
                paakrevd: true,
            });
        }
        vv.ferdige.push(Ferdig { flagg: None, forklaring: None, id: s.id.clone(), tittel: s.tittel.clone(), utfall, grunn: ditt_svar(), automatisk: false, linje: None, valgt: Some(svar.valg.clone()), spoersmaal: Some(s.clone()) });
    }
    // Radene under «Nedskrivning av aksjer»: alt som var skrevet ned 01.01, og årets endringer.
    let mut nedskrivninger: Vec<Nedskrivning> = Vec::new();
    for (i, p) in g.selskap.eierposter.iter().enumerate() {
        let (inn, salg) = (ned_eierposter.foer.get(&i).copied().unwrap_or(0), ned_eierposter.ut_ved_salg.get(&i).copied().unwrap_or(0));
        let (ned, tilbake) = verdiendringer.get(&i).copied().unwrap_or((0, 0));
        if inn != 0 || ned != 0 || tilbake != 0 {
            nedskrivninger.push(Nedskrivning { selskap: p.selskap.clone(), kategori: p.kategori()?, inn, ned, tilbake, salg });
        }
    }

    // Kontoen hos megleren: hva som er der, innskuddet 31.12 og verdien av aksjene 31.12.
    let mut markedsverdier: BTreeMap<String, i64> = BTreeMap::new();
    // Verdipapirene eieren har sagt er andeler i aksjefond.
    let mut fond: BTreeSet<String> = BTreeSet::new();
    let (mut reversert_31_12, mut nedskrevet_31_12) = (0, 0);
    if med_megler {
        let papir = |isin: &str, navn: &str| if navn.is_empty() { isin.to_string() } else { format!("{navn} ({isin})") };
        let papirer = portefolje.verdipapirer();
        let norsk = crate::megler::norsk;
        let land = |isin: &str| crate::megler::land(isin).unwrap_or_default();
        if !papirer.is_empty() {
            let utenlandsk = papirer.iter().any(|(isin, _)| !norsk(isin));
            let liste = papirer.iter().map(|(isin, navn)| papir(isin, navn)).collect::<Vec<_>>().join(", ");
            let mut hjelp = vec![
                tr!("Ekorn fører aksjer i norske selskaper som handles på børs. Gevinst er skattefri og tap gir ikke fradrag (fritaksmetoden, skatteloven § 2-38), og tre prosent av utbyttet er skattepliktig."),
                tr!("Andeler i norske aksjefond fører Ekorn når aksjeandelen i fondet har vært over 80 prosent ved inngangen til hvert år selskapet har eid andelene. Da gjelder fritaksmetoden hele gevinsten og utdelingen (skatteloven § 10-20). Aksjeandelen står i årsoppgaven fra fondet."),
            ];
            if utenlandsk {
                hjelp.push(tr!("Aksjer i selskaper som hører hjemme i et annet EØS-land, fører Ekorn som norske aksjer: fritaksmetoden gjelder også for dem (skatteloven § 2-38 annet ledd a). Landkoden i ISIN-nummeret sier hvor verdipapiret er utstedt. Du bekrefter at selskapet hører hjemme i det landet."));
                hjelp.push(tr!("Et depotbevis på en aksje i et selskap utenfor EØS (for eksempel et svensk depotbevis, SDR), et fond og et børshandlet fond med utenlandsk ISIN-nummer er ikke en aksje i et selskap i landet. Da er svaret nei."));
                hjelp.push(tr!("Har landet trukket kildeskatt av utbyttet, står utbyttet i fila med hele beløpet og kildeskatten på en egen linje. Kildeskatten gir ikke fradrag i norsk skatt (skatteloven § 16-20 første ledd)."));
            }
            hjelp.push(tr!("Andre fond (kombinasjonsfond, rentefond, børshandlede fond og utenlandske fond), egenkapitalbevis, obligasjoner, tegningsretter og andre verdipapirer fører Ekorn ikke, selv om nummeret (ISIN) begynner på NO. For slike fond gjelder fritaksmetoden bare aksjeandelen."));
            hjelp.push(tr!("Et selskap som er registrert i utlandet, er ikke norsk, selv om aksjen handles i Oslo."));
            let s = Spoersmaal {
                gjelder: liste.clone(),
                lov: ["sktl 2-38", "sktl 10-20"].into_iter().chain(utenlandsk.then_some("sktl 16-20")).map(String::from).collect(),
                ..enkelt(
                    "megler_papirer",
                    tr!("Det selskapet har hatt hos megleren"),
                    if utenlandsk {
                        tr!("Er alt dette aksjer i selskaper som hører hjemme i Norge eller et annet EØS-land, eller andeler i norske aksjefond? {liste}", liste)
                    } else {
                        tr!("Er alt dette aksjer i norske aksjeselskaper og allmennaksjeselskaper, eller andeler i norske aksjefond? {liste}", liste)
                    },
                    hjelp,
                    vec![
                        valg("ja", &tr!("Ja, alt er aksjer i norske selskaper"), &tr!("Da fører Ekorn kjøp, salg og utbytte etter fritaksmetoden.")),
                        Valg {
                            felt: papirer
                                .iter()
                                .map(|(isin, navn)| Felt {
                                    id: isin.clone(),
                                    ledetekst: papir(isin, navn),
                                    slag: Feltslag::Valg(if norsk(isin) {
                                        vec![("aksje".into(), tr!("Aksje i norsk selskap")), ("fond".into(), tr!("Andel i norsk aksjefond, med aksjeandel over 80 prosent hvert år selskapet har eid det"))]
                                    } else {
                                        vec![("aksje".into(), tr!("Aksje i et selskap som hører hjemme i {land}", land = land(isin)))]
                                    }),
                                    valgfritt: false,
                                })
                                .collect(),
                            ..valg("fond", &if utenlandsk { tr!("Alt er aksjer i selskaper i landet som står ved hvert av dem, eller andeler i norske aksjefond") } else { tr!("Alt er aksjer i norske selskaper eller andeler i norske aksjefond") }, &tr!("Da fører Ekorn andelene som aksjene: gevinst er skattefri, tap gir ikke fradrag, og tre prosent av en utdeling er skattepliktig."))
                        },
                        utenfor("nei", &tr!("Nei, noe av det er andre fond, andre verdipapirer eller aksjer i utenlandske selskaper"), &tr!("Det er utenfor det Ekorn fører i dag. Året stopper, og en regnskapsfører må føre det.")),
                    ],
                )
            };
            let Some(svar) = gyldig(&s, &mut merknader) else { spoer!(s) };
            if let Some(v) = s.valg.iter().find(|v| v.id == svar.valg && v.utenfor) {
                let hva = tr!("Du svarte «{svar}». {forklaring} Ekorn kan derfor ikke føre {aar} for deg.", svar = v.tekst, forklaring = v.forklaring, aar);
                let videre = tr!("Dette skjer nå:\n- Svarene dine er lagret, og ingenting er gått tapt.\n- Er svaret riktig, må en regnskapsfører føre {aar}. Gi dem det Ekorn har kommet fram til så langt: ekorn gjennomgang {aar}.\n- Var svaret feil, ta det tilbake og svar på nytt.", aar);
                vv.utenfor = Some(format!("{hva}\n\n{videre}"));
                vv.utenfor_svar = Some(s.id.clone());
                vv.merknader = merknader.vist;
                return Ok(vv);
            }
            for (isin, navn) in &papirer {
                match (svar.valg.as_str(), svar.felt.get(isin).map(String::as_str)) {
                    ("fond", Some("fond")) if norsk(isin) => {
                        fond.insert(isin.clone());
                    }
                    ("fond", Some("aksje")) => {}
                    ("ja", _) if norsk(isin) => {}
                    // Et utenlandsk verdipapir føres bare når eieren har bekreftet landet.
                    _ if !norsk(isin) => spoer!(Spoersmaal { feil: Some(tr!("{papir} har et utenlandsk ISIN-nummer ({land}). Velg alternativet under, og bekreft der at selskapet hører hjemme i {land}.", papir = papir(isin, navn), land = land(isin))), ..s }),
                    _ => spoer!(Spoersmaal { feil: Some(tr!("Velg hva {papir} er: aksje i norsk selskap, eller andel i norsk aksjefond.", papir = papir(isin, navn))), ..s }),
                }
                // Aksjer handles ikke i deler.
                if let Some(antall) = portefolje.deler(isin).filter(|_| !fond.contains(isin)) {
                    spoer!(Spoersmaal { feil: Some(tr!("{papir} er kjøpt i deler av en andel ({antall}), og kan ikke være aksjer. Er det andeler i et norsk aksjefond med aksjeandel over 80 prosent, velg det. Ellers er det utenfor det Ekorn fører.", papir = papir(isin, navn), antall = crate::megler::vis_antall(antall))), ..s });
                }
            }
            vv.ferdige.push(Ferdig { flagg: None, forklaring: None, id: s.id.clone(), tittel: s.tittel.clone(), utfall: svartekst(&s, &svar), grunn: ditt_svar(), automatisk: false, linje: None, valgt: Some(svar.valg.clone()), spoersmaal: Some(s.clone()) });
        }

        let mut oppgi = valg("oppgi", &tr!("Oppgi innskuddet"), &tr!("Ekorn sammenligner det med det linjene i fila fra megleren gir. Stemmer de ikke, føres ikke året."));
        oppgi.felt.push(belopsfelt("belop", &tr!("Penger på kontoen hos megleren 31.12.{aar}", aar)));
        let s = enkelt(
            "megler_saldo",
            tr!("Stemmer kontoen hos megleren?"),
            tr!("Hvor mye penger sto på kontoen hos megleren 31.12.{aar}, ifølge årsoppgaven derfra? Verdien av aksjene skal ikke med.", aar),
            vec![tr!("01.01.{aar} sto det {saldo} der. Ekorn regner innskuddet 31.12 fra det og linjene i fila fra megleren. Stemmer det ikke med megleren, mangler en linje i fila, eller en linje står dobbelt.", aar, saldo = kr(aapning.megler))],
            vec![oppgi],
        );
        let Some(svar) = gyldig(&s, &mut merknader) else { spoer!(s) };
        match svar.belop("belop") {
            Some(b) if b == tilstand.bal.megler => {}
            // Tallet som ville gått gjennom oppgis ikke: da kontrollerte svaret ingenting.
            Some(b) => spoer!(Spoersmaal { feil: Some(tr!("{svar} stemmer ikke med innskuddet 01.01 ({aapning}) og linjene i fila fra megleren. Les tallet en gang til på årsoppgaven fra megleren. Er det riktig, mangler en linje i fila, eller en står dobbelt.", svar = kr(b), aapning = kr(aapning.megler))), ..s }),
            None => spoer!(Spoersmaal { feil: Some(tr!("Skriv innskuddet som et beløp i kroner, for eksempel 67413 eller 67 413,50.")), ..s }),
        }
        vv.ferdige.push(Ferdig { flagg: None, forklaring: None, id: s.id.clone(), tittel: s.tittel.clone(), utfall: tr!("Innskuddet hos megleren 31.12 er {saldo}, og stemmer med megleren.", saldo = kr(tilstand.bal.megler)), grunn: ditt_svar(), automatisk: false, linje: None, valgt: Some(svar.valg.clone()), spoersmaal: Some(s.clone()) });

        let eid = portefolje.eid();
        if !eid.is_empty() {
            let mut oppgi = valg("oppgi", &tr!("Oppgi markedsverdien"), &tr!("Er verdien lavere enn kostprisen, skrives aksjene ned til markedsverdien. Er den høyere, står de til kostpris."));
            oppgi.felt = eid.iter().map(|(isin, navn, antall, ..)| Felt { id: isin.clone(), ledetekst: if fond.contains(isin) { tr!("{papir}, {antall} andeler: verdi 31.12.{aar}", papir = papir(isin, navn), antall = crate::megler::vis_antall(*antall), aar) } else { tr!("{papir}, {antall} aksjer: verdi 31.12.{aar}", papir = papir(isin, navn), antall = crate::megler::vis_antall(*antall), aar) }, slag: Feltslag::Belop, valgfritt: false }).collect();
            let s = Spoersmaal {
                // Endres beholdningen, gjelder ikke svaret lenger.
                gjelder: eid.iter().map(|(isin, _, antall, ..)| format!("{isin} {}", crate::megler::vis_antall(*antall))).collect::<Vec<_>>().join(", "),
                lov: vec!["rskl 5-2".into(), "rskl 5-8".into()],
                ..enkelt(
                    "markedsverdi",
                    tr!("Verdien av aksjene 31.12"),
                    if fond.is_empty() { tr!("Hva var aksjene hos megleren verdt 31.12.{aar}, ifølge oppgaven derfra over beholdningen?", aar) } else { tr!("Hva var aksjene og andelene hos megleren verdt 31.12.{aar}, ifølge oppgaven derfra over beholdningen?", aar) },
                    vec![
                        tr!("Børsnoterte aksjer står i balansen til det laveste av kostprisen og markedsverdien 31.12 (regnskapsloven § 5-2). Ekorn vurderer hvert selskap for seg."),
                        tr!("En nedskrivning er en kostnad i regnskapet, men gir ikke fradrag i skatten. Stiger kursen igjen, føres nedskrivningen tilbake, aldri til mer enn kostprisen."),
                        tr!("Skriv verdien i kroner for alle aksjene i selskapet, slik oppgaven fra megleren viser den 31.12."),
                    ],
                    vec![oppgi],
                )
            };
            let Some(svar) = gyldig(&s, &mut merknader) else { spoer!(s) };
            for (isin, navn, ..) in &eid {
                match svar.belop(isin).filter(|b| *b >= 0) {
                    Some(b) => markedsverdier.insert(isin.clone(), b),
                    None => spoer!(Spoersmaal { feil: Some(tr!("Skriv markedsverdien av {papir} 31.12 som et beløp i kroner, 0 eller mer.", papir = papir(isin, navn))), ..s }),
                };
            }
            for h in portefolje.verdsett(&markedsverdier)? {
                let Some((neste, _)) = tilstand.utfoer(&h) else {
                    return Err(tr!("Intern feil: verdsettingen av aksjene hos megleren kan ikke føres ({hendelse}). Ingenting er skrevet.", hendelse = h.navn()));
                };
                tilstand = neste;
                match h {
                    Hendelse::ReverseringMarked { belop } => reversert_31_12 = belop,
                    Hendelse::NedskrivningMarked { belop } => nedskrevet_31_12 = belop,
                    _ => {}
                }
            }
            let verdi = kr(markedsverdier.values().sum());
            let utfall = match (nedskrevet_31_12, reversert_31_12) {
                (0, 0) => tr!("Aksjene er verdt {verdi} 31.12. Ingenting skrives ned eller føres tilbake.", verdi),
                (ned, 0) => tr!("Aksjene er verdt {verdi} 31.12, og skrives ned med {ned}.", verdi, ned = kr(ned)),
                (0, opp) => tr!("Aksjene er verdt {verdi} 31.12, og {opp} av tidligere nedskrivning føres tilbake.", verdi, opp = kr(opp)),
                (ned, opp) => tr!("Aksjene er verdt {verdi} 31.12. {ned} skrives ned, og {opp} av tidligere nedskrivning føres tilbake.", verdi, ned = kr(ned), opp = kr(opp)),
            };
            vv.ferdige.push(Ferdig { flagg: None, forklaring: None, id: s.id.clone(), tittel: s.tittel.clone(), utfall, grunn: tr!("Ditt svar, og det laveste av kostpris og markedsverdi for hvert selskap."), automatisk: false, linje: None, valgt: Some(svar.valg.clone()), spoersmaal: Some(s.clone()) });
        }
        vv.bilag.push(Bilagskrav {
            id: "megler-aaret".into(),
            gjelder: format!("Kontoen hos megleren i {aar}"),
            dokument: tr!("Oversikten fra megleren over alle transaksjonene i {aar}", aar),
            hvorfor: tr!("Kjøp, salg, utbytte og gebyrer hos megleren står ikke i bankeksporten. Oversikten fra megleren dokumenterer dem (bokføringsloven § 10)."),
            paakrevd: true,
        });
        vv.bilag.push(Bilagskrav {
            id: "megler-beholdning".into(),
            gjelder: format!("Innskudd og aksjer hos megleren 31.12.{aar} ({})", kr(tilstand.bal.megler + tilstand.bal.marked - tilstand.bal.marked_ned)),
            dokument: tr!("Oppgaven fra megleren over innskudd og beholdning 31.12.{aar}", aar),
            hvorfor: tr!("Oppgaven viser innskuddet og markedsverdien av aksjene 31.12, som balansen bygger på (bokføringsloven §§ 10 og 11)."),
            paakrevd: true,
        });
    }

    // Lånet fra eier: langsiktig eller kortsiktig gjeld avhenger av vilkårene.
    let mut laan_kortsiktig = false;
    if tilstand.bal.laan > 0 {
        let mut hjelp = vec![
            tr!("Et lån som ikke skal betales tilbake innen ett år, står som langsiktig gjeld. Kan du kreve pengene tilbake når som helst, står det normalt som kortsiktig gjeld. Låneavtalen sier hva som gjelder. Er du i tvil, spør regnskapsføreren."),
            tr!("Et lån med rente gir rentekostnader i selskapet og renteinntekt for deg. Det fører ikke Ekorn."),
        ];
        if fjor.is_none() && aapning.laan > 0 {
            hjelp.push(om_fjoraarets_linje());
        }
        let s = Spoersmaal {
            lov: vec!["rskl 6-2".into(), "bokfl 10".into()],
            ..enkelt(
                "laan",
                tr!("Lånet fra deg"),
                tr!("Selskapet skylder deg {laan} per 31.12.{aar}. Hva er avtalt om lånet?", laan = kr(tilstand.bal.laan), aar),
                hjelp,
                vec![
                    valg("langsiktig", &tr!("Rentefritt, og skal ikke betales tilbake innen ett år"), &tr!("Står som «lån fra aksjonær» under langsiktig gjeld.")),
                    valg("kortsiktig", &tr!("Rentefritt, og kan kreves tilbake når som helst eller skal betales innen ett år"), &tr!("Står som «lån fra aksjonær» under kortsiktig gjeld.")),
                    utenfor("rente", &tr!("Lånet har rente"), &tr!("Renter på lån fra eier er utenfor det Ekorn fører. Året stopper, og en regnskapsfører må føre det.")),
                ],
            )
        };
        let Some(svar) = gyldig(&s, &mut merknader) else { spoer!(s) };
        if let Some(v) = s.valg.iter().find(|v| v.id == svar.valg && v.utenfor) {
            let hva = tr!("Du svarte «{svar}». {forklaring} Ekorn kan derfor ikke føre {aar} for deg.", svar = v.tekst, forklaring = v.forklaring, aar);
            let videre = tr!("Dette skjer nå:\n- Svarene dine er lagret, og ingenting er gått tapt.\n- Er svaret riktig, må en regnskapsfører føre {aar}. Gi dem det Ekorn har kommet fram til så langt: ekorn gjennomgang {aar}.\n- Var svaret feil, ta det tilbake og svar på nytt.", aar);
            vv.utenfor = Some(format!("{hva}\n\n{videre}"));
            vv.utenfor_svar = Some(s.id.clone());
            vv.merknader = merknader.vist;
            return Ok(vv);
        }
        laan_kortsiktig = svar.valg == "kortsiktig";
        vv.ferdige.push(Ferdig { flagg: None, forklaring: None, id: s.id.clone(), tittel: s.tittel.clone(), utfall: svartekst(&s, &svar), grunn: ditt_svar(), automatisk: false, linje: None, valgt: Some(svar.valg.clone()), spoersmaal: Some(s.clone()) });
    }

    // Lånet fra et annet selskap: rentene som er lagt til, det som er gjort opp mot utbytte
    // eller salgssum selskapet har til gode hos långiveren (motregning), og saldoen ifølge
    // långiveren. Alle tre står på oppgaven fra långiveren, og ingen av dem i banken.
    let mut laansdel = Selskapslaansdel { konsern: konsernlaan, ..Default::default() };
    if vv.selskapslaansteg {
        let laangiver = laangivere(&g.selskap).unwrap_or_else(|| tr!("långiveren"));
        let til_gode = [("motregnet_utbytte", tilstand.bal.fordring), ("motregnet_salgssum", tilstand.bal.salgssum)];
        let mut oppgi = valg("oppgi", &tr!("Oppgi rentene og saldoen"), &tr!("Rentene føres som rentekostnad, og lånet øker like mye. Saldoen kontrolleres mot det Ekorn kommer fram til."));
        oppgi.felt = vec![belopsfelt("renter", &tr!("Renter lagt til lånet i {aar} (0 hvis ingen)", aar))];
        if til_gode[0].1 > 0 {
            oppgi.felt.push(Felt { valgfritt: true, ..belopsfelt("motregnet_utbytte", &tr!("Utbytte fra {laangiver} gjort opp mot lånet, av {til_gode} til gode (la stå tomt hvis ikke)", laangiver = laangiver.clone(), til_gode = kr(til_gode[0].1))) });
        }
        if til_gode[1].1 > 0 {
            oppgi.felt.push(Felt { valgfritt: true, ..belopsfelt("motregnet_salgssum", &tr!("Salgssum fra {laangiver} gjort opp mot lånet, av {til_gode} til gode (la stå tomt hvis ikke)", laangiver = laangiver.clone(), til_gode = kr(til_gode[1].1))) });
        }
        oppgi.felt.push(belopsfelt("saldo", &tr!("Saldo på lånet 31.12.{aar} ifølge långiveren", aar)));
        let om_motregning = if til_gode.iter().any(|(_, b)| *b > 0) {
            tr!("Selskapet har {til_gode} til gode i utbytte eller salgssum. Er det {laangiver} som skylder pengene, og er de gjort opp mot lånet i stedet for å bli betalt (motregning), oppgi hvor mye. Da går lånet og det selskapet har til gode ned like mye, og ingenting føres som ny inntekt: utbyttet eller salget er alt ført. Motregning gjelder bare det {laangiver} selv skylder selskapet. Avtalen eller erklæringen om motregning er bilaget, og saldoen fra långiveren skal være etter motregningen.", til_gode = kr(til_gode[0].1 + til_gode[1].1), laangiver = laangiver.clone())
        } else {
            tr!("Har {laangiver} kjøpt aksjer av selskapet, eller vedtatt et utbytte til selskapet, og er det gjort opp mot lånet i stedet for å bli betalt (motregning)? Da står verken salget eller utbyttet i bankeksporten. Ta tilbake svaret på «Det Ekorn ikke fører», og velg der at utbyttet eller salgssummen ikke var kommet inn på kontoen 31.12: da føres inntekten, og motregningen oppgis her.", laangiver = laangiver.clone())
        };
        let s = Spoersmaal {
            lov: vec!["bokfl 10".into(), "sktl 6-41".into()],
            ..enkelt(
                "selskapslaan",
                tr!("Lånet fra {laangiver}", laangiver = laangiver.clone()),
                tr!("Ved inngangen til {aar} skyldte selskapet {laangiver} {laan}. Hvor mye renter ble lagt til lånet i {aar}, og hva er saldoen 31.12.{aar}?", aar, laangiver = laangiver.clone(), laan = kr(aapning.andre_laan)),
                vec![
                    tr!("Renter som ikke betales fra kontoen, men legges til lånet, står ikke i bankeksporten. Långiveren sender en oppgave over renter og saldo ved årets slutt, og den er bilaget."),
                    tr!("Rentene er en kostnad for selskapet og gir fradrag i skatten. Er netto rentekostnader over 5 millioner kroner, kan fradraget avskjæres (skatteloven § 6-41). Det fører ikke Ekorn."),
                    om_motregning,
                ],
                vec![
                    oppgi,
                    utenfor("motregning", &tr!("Lånet er gjort opp, helt eller delvis, på en annen måte uten at pengene gikk over kontoen: ettergivelse, omgjøring til aksjer, eller motregning mot noe annet enn utbytte eller salgssum selskapet hadde til gode"), &tr!("Et slikt oppgjør står ikke i bankeksporten, og det fører ikke Ekorn. Året stopper, og en regnskapsfører må føre det.")),
                    utenfor("annet", &tr!("Noe annet: lånet er i en annen valuta, eller har andre vilkår enn rente og nedbetaling"), &tr!("Det er utenfor det Ekorn fører. Året stopper, og en regnskapsfører må føre det.")),
                ],
            )
        };
        let Some(svar) = gyldig(&s, &mut merknader) else { spoer!(s) };
        if let Some(v) = s.valg.iter().find(|v| v.id == svar.valg && v.utenfor) {
            let hva = tr!("Du svarte «{svar}». {forklaring} Ekorn kan derfor ikke føre {aar} for deg.", svar = v.tekst, forklaring = v.forklaring, aar);
            let videre = tr!("Dette skjer nå:\n- Svarene dine er lagret, og ingenting er gått tapt.\n- Er svaret riktig, må en regnskapsfører føre {aar}. Gi dem det Ekorn har kommet fram til så langt: ekorn gjennomgang {aar}.\n- Var svaret feil, ta det tilbake og svar på nytt.", aar);
            vv.utenfor = Some(format!("{hva}\n\n{videre}"));
            vv.utenfor_svar = Some(s.id.clone());
            vv.merknader = merknader.vist;
            return Ok(vv);
        }
        let Some(renter) = svar.belop("renter").filter(|r| *r >= 0) else {
            spoer!(Spoersmaal { feil: Some(tr!("Skriv rentene som et beløp i kroner, 0 eller mer, for eksempel 12500.")), ..s })
        };
        let Some(saldo) = svar.belop("saldo") else {
            spoer!(Spoersmaal { feil: Some(tr!("Skriv saldoen på lånet som et beløp i kroner, for eksempel 1025000.")), ..s })
        };
        // Et tomt felt er ingen motregning.
        let mut motregnet = [0i64; 2];
        for (i, (felt, kan)) in til_gode.iter().enumerate() {
            if *kan == 0 || svar.felt.get(*felt).is_none_or(|f| f.trim().is_empty()) {
                continue;
            }
            let Some(belop) = svar.belop(felt).filter(|b| *b >= 0) else {
                spoer!(Spoersmaal { feil: Some(tr!("Skriv det som er gjort opp mot lånet som et beløp i kroner, eller la feltet stå tomt.")), ..s })
            };
            if belop > *kan {
                spoer!(Spoersmaal { feil: Some(tr!("Du oppga {belop} gjort opp mot lånet, men selskapet har bare {kan} til gode. Motregningen kan ikke være større enn det som står til gode.", belop = kr(belop), kan = kr(*kan))), ..s })
            }
            motregnet[i] = belop;
        }
        // Rentene legges til før motregningen: da kan hele lånet, med årets renter, gjøres opp.
        let laan_med_renter = tilstand.bal.andre_laan + renter;
        if motregnet[0] + motregnet[1] > laan_med_renter {
            spoer!(Spoersmaal { feil: Some(tr!("Du oppga {belop} gjort opp mot lånet, men lånet er bare {laan} med årets renter. Det selskapet har til gode utover lånet, er ikke gjort opp ved motregning.", belop = kr(motregnet[0] + motregnet[1]), laan = kr(laan_med_renter))), ..s })
        }
        let mut etter = tilstand.clone();
        for (belop, h) in [(renter, Hendelse::RenterLagtTilLaan { belop: renter, konsern: konsernlaan }), (motregnet[0], Hendelse::FordringMotregnet { belop: motregnet[0] }), (motregnet[1], Hendelse::SalgssumMotregnet { belop: motregnet[1] })] {
            if belop > 0 {
                etter = match etter.utfoer(&h) {
                    Some((neste, _)) => neste,
                    None => spoer!(Spoersmaal { feil: Some(tr!("Ekorn kan ikke føre dette valget slik regnskapet står nå. Velg et annet svar. Er svaret riktig, avklar med regnskapsfører.")), ..s }),
                };
            }
        }
        if saldo != etter.bal.andre_laan {
            // Tallet som ville gått gjennom oppgis ikke: da kontrollerte svaret ingenting.
            let mut feil = tr!("Saldoen {saldo} stemmer ikke med lånet 01.01 ({aapning}), linjene om lånet i bankeksporten og rentene du har oppgitt ({renter}). Les tallene en gang til på oppgaven fra långiveren. Er de riktige, mangler en linje om lånet i bankeksporten, en linje er ført som noe annet, eller lånet er gjort opp uten at pengene gikk over kontoen (velg det svaret).", saldo = kr(saldo), aapning = kr(aapning.andre_laan), renter = kr(renter));
            if motregnet[0] + motregnet[1] > 0 {
                feil = format!("{feil} {}", tr!("Motregningen du oppga ({belop}), er regnet med.", belop = kr(motregnet[0] + motregnet[1])));
            } else if til_gode.iter().any(|(_, b)| *b > 0) {
                feil = format!("{feil} {}", tr!("Er noe av det selskapet har til gode, gjort opp mot lånet (motregning), oppgi beløpet i feltet for det."));
            }
            spoer!(Spoersmaal { feil: Some(feil), ..s })
        }
        tilstand = etter;
        laansdel = Selskapslaansdel { konsern: konsernlaan, renter, motregnet_utbytte: motregnet[0], motregnet_salgssum: motregnet[1] };
        if laansdel.motregnet() > 0 {
            vv.bilag.push(Bilagskrav {
                id: "motregning".into(),
                gjelder: format!("Motregning mot lånet fra {laangiver} ({})", kr(laansdel.motregnet())),
                dokument: tr!("Avtalen eller erklæringen om motregning"),
                hvorfor: tr!("Motregningen står ikke i banken. Avtalen eller erklæringen viser hva som er gjort opp mot lånet, og når (bokføringsloven § 10)."),
                paakrevd: true,
            });
        }
        vv.bilag.push(Bilagskrav {
            id: "selskapslaan".into(),
            gjelder: format!("Lån fra {laangiver} 31.12.{aar} ({}), renter lagt til lånet ({})", kr(saldo), kr(renter)),
            dokument: tr!("Oppgaven fra långiveren over renter og saldo for {aar}", aar),
            hvorfor: tr!("Rentene som er lagt til lånet, står ikke i banken. Oppgaven fra långiveren dokumenterer dem og saldoen 31.12 (bokføringsloven §§ 10 og 11)."),
            paakrevd: true,
        });
        vv.bilag.push(Bilagskrav {
            id: "selskapslaan-avtale".into(),
            gjelder: format!("Lån fra {laangiver}"),
            dokument: tr!("Låneavtalen med långiveren"),
            hvorfor: tr!("Avtalen viser at pengene er et lån, og vilkårene: rente, og når lånet skal betales tilbake (bokføringsloven § 10). Én avtale dekker alle linjene om lånet."),
            paakrevd: true,
        });
        let mut utfall = tr!("Renter lagt til lånet: {renter}. Saldo 31.12: {saldo}, og stemmer med långiveren.", renter = kr(renter), saldo = kr(saldo));
        if laansdel.motregnet() > 0 {
            utfall = format!("{utfall} {}", tr!("Gjort opp mot lånet ved motregning: {belop}.", belop = kr(laansdel.motregnet())));
        }
        vv.ferdige.push(Ferdig { flagg: None, forklaring: None, id: s.id.clone(), tittel: s.tittel.clone(), utfall, grunn: tr!("Ditt svar, kontrollert mot lånet."), automatisk: false, linje: None, valgt: Some(svar.valg.clone()), spoersmaal: Some(s.clone()) });
    }

    // Vilkårene for lånet fra et annet selskap avgjør hvor det står i balansen: et lån som skal
    // betales tilbake innen ett år, eller som långiveren kan kreve tilbake når som helst, er
    // kortsiktig gjeld.
    let mut selskapslaan_kortsiktig = false;
    if tilstand.bal.andre_laan > 0 {
        vv.laanevilkaarsteg = true;
        vv.steg_i_alt += 1;
        let laangiver = laangivere(&g.selskap).unwrap_or_else(|| tr!("långiveren"));
        let mut hjelp = vec![
            tr!("Låneavtalen sier når lånet skal betales tilbake. Et lån som løper lenger enn ett år, står som langsiktig gjeld. Betales det ned med avdrag, kan hele lånet stå som langsiktig, også avdragene som forfaller det neste året (regnskapsloven § 5-13 tredje ledd). Slik fører Ekorn det."),
            tr!("Et lån uten avtalt forfall, som långiveren kan kreve tilbake når som helst, står normalt som kortsiktig gjeld. Det gjelder ofte et løpende mellomværende med et selskap du selv eier. Er du i tvil, spør regnskapsføreren."),
        ];
        if fjor.is_none() && aapning.andre_laan > 0 {
            hjelp.push(om_fjoraarets_linje());
        }
        let s = Spoersmaal {
            lov: vec!["rskl 6-2".into(), "rskl 5-13".into()],
            ..enkelt(
                "selskapslaan_vilkaar",
                tr!("Når lånet fra {laangiver} skal betales tilbake", laangiver = laangiver.clone()),
                tr!("Selskapet skylder {laangiver} {laan} per 31.12.{aar}. Hva er avtalt om tilbakebetalingen?", laangiver = laangiver.clone(), laan = kr(tilstand.bal.andre_laan), aar),
                hjelp,
                vec![
                    valg("langsiktig", &tr!("Lånet løper lenger enn ett år etter 31.12.{aar}", aar), &tr!("Står som «andre langsiktige lån» under langsiktig gjeld.")),
                    valg("kortsiktig", &tr!("Hele lånet skal betales tilbake innen ett år etter 31.12.{aar}, eller långiveren kan kreve det tilbake når som helst", aar), &tr!("Står som «lån fra selskap» under kortsiktig gjeld, og sendes inn som annen kortsiktig gjeld.")),
                ],
            )
        };
        let Some(svar) = gyldig(&s, &mut merknader) else { spoer!(s) };
        selskapslaan_kortsiktig = svar.valg == "kortsiktig";
        vv.ferdige.push(Ferdig { flagg: None, forklaring: None, id: s.id.clone(), tittel: s.tittel.clone(), utfall: svartekst(&s, &svar), grunn: ditt_svar(), automatisk: false, linje: None, valgt: Some(svar.valg.clone()), spoersmaal: Some(s.clone()) });
    }

    // Salgssum selskapet har til gode 31.12, etter det som er gjort opp mot lånet over. Ekorn
    // fører den som en kortsiktig fordring til pålydende, og spør om det som gjør at den ikke
    // kan stå slik.
    if tilstand.bal.salgssum > 0 {
        vv.salgssumsteg = true;
        vv.steg_i_alt += 1;
        let til_gode = kr(tilstand.bal.salgssum);
        let s = Spoersmaal {
            lov: vec!["asl 8-7".into(), "sktl 10-11".into(), "rskl 5-2".into(), "sktl 9-2".into(), "bokfl 10".into()],
            ..enkelt(
                "salgssum",
                tr!("Salgssummen selskapet har til gode"),
                tr!("Selskapet har {til_gode} til gode 31.12.{aar} for aksjer det har solgt. Gjelder noe av dette?", til_gode = til_gode.clone(), aar),
                vec![
                    tr!("Ekorn fører salgssummen som en kortsiktig fordring til pålydende: hele beløpet skal betales innen ett år, uten renter. Salget er ført det året aksjene gikk over til kjøperen (skatteloven § 9-2), og gevinsten er skattefri etter fritaksmetoden."),
                    tr!("Kreditt til en aksjonær eller en aksjonærs nærstående er noe annet: selskapet kan bare gi den innenfor det som kan deles ut som utbytte og mot betryggende sikkerhet (aksjeloven § 8-7), og for en personlig aksjonær regnes kreditten som utbytte (skatteloven § 10-11 fjerde ledd)."),
                ],
                vec![
                    valg("ok", &tr!("Nei, ingenting av dette: kjøperen er en uavhengig part, og skal betale alt innen ett år uten renter"), &tr!("Da står {til_gode} som «kortsiktige fordringer» per 31.12.{aar}.", til_gode = til_gode.clone(), aar)),
                    utenfor("naerstaaende", &tr!("Kjøperen er en aksjonær i selskapet, noen i en aksjonærs nære familie, et selskap de har bestemmende innflytelse over, eller et selskap i samme konsern"), &tr!("Kreditt til en aksjonær eller en aksjonærs nærstående kan bare gis innenfor det selskapet kan dele ut som utbytte, og mot betryggende sikkerhet (aksjeloven § 8-7). For en personlig aksjonær regnes kreditten som utbytte (skatteloven § 10-11 fjerde ledd). Det avgjør ikke Ekorn. Året stopper, og en regnskapsfører må føre det.")),
                    utenfor("langsiktig", &tr!("Noe av salgssummen forfaller senere enn ett år etter 31.12.{aar}, eller det er avtalt renter på den", aar), &tr!("Da er det et lån til kjøperen, med renter som er inntekt, og det fører ikke Ekorn for en salgssum. Året stopper, og en regnskapsfører må føre det.")),
                    utenfor("betinget", &tr!("Noe av salgssummen avhenger av noe som skjer senere, eller kan bli justert"), &tr!("Da er ikke salgssummen endelig, og det fører ikke Ekorn. Året stopper, og en regnskapsfører må føre det.")),
                    utenfor("tap", &tr!("Det er usikkert om kjøperen betaler hele beløpet"), &tr!("En fordring skal ikke stå høyere enn det selskapet venter å få inn (regnskapsloven § 5-2). Nedskrivning av en fordring fører ikke Ekorn. Året stopper, og en regnskapsfører må føre det.")),
                ],
            )
        };
        let Some(svar) = gyldig(&s, &mut merknader) else { spoer!(s) };
        if let Some(v) = s.valg.iter().find(|v| v.id == svar.valg && v.utenfor) {
            let hva = tr!("Du svarte «{svar}». {forklaring} Ekorn kan derfor ikke føre {aar} for deg.", svar = v.tekst, forklaring = v.forklaring, aar);
            let videre = tr!("Dette skjer nå:\n- Svarene dine er lagret, og ingenting er gått tapt.\n- Er svaret riktig, må en regnskapsfører føre {aar}. Gi dem det Ekorn har kommet fram til så langt: ekorn gjennomgang {aar}.\n- Var svaret feil, ta det tilbake og svar på nytt.", aar);
            vv.utenfor = Some(format!("{hva}\n\n{videre}"));
            vv.utenfor_svar = Some(s.id.clone());
            vv.merknader = merknader.vist;
            return Ok(vv);
        }
        vv.ferdige.push(Ferdig { flagg: None, forklaring: None, id: s.id.clone(), tittel: s.tittel.clone(), utfall: svartekst(&s, &svar), grunn: ditt_svar(), automatisk: false, linje: None, valgt: Some(svar.valg.clone()), spoersmaal: Some(s.clone()) });
    }

    // Lånet i banken: rentene og gebyrene banken har belastet, de påløpte rentene og
    // restgjelden, alt fra årsoppgaven. Det som er betalt utover rentene og gebyrene, er avdrag.
    let mut banklaansdel = Banklaansdel::default();
    if vv.banklaansteg {
        let (betalt, nytt) = (tilstand.bal.terminer, tilstand.bal.banklaan - aapning.banklaan);
        let mut oppgi = valg("oppgi", &tr!("Oppgi tallene fra årsoppgaven"), &tr!("Rentene og gebyrene føres som rentekostnad, og resten av det som er betalt på lånet, er avdrag. Restgjelden kontrolleres mot det Ekorn kommer fram til."));
        oppgi.felt = vec![
            belopsfelt("renter", &tr!("Renter og gebyrer banken har belastet lånet i {aar} (0 hvis ingen)", aar)),
            belopsfelt("paalopt", &tr!("Påløpte, ikke forfalte renter 31.12.{aar} (0 hvis ingen)", aar)),
            belopsfelt("saldo", &tr!("Restgjeld på lånet 31.12.{aar} ifølge banken", aar)),
            belopsfelt("over_fem", &tr!("Den delen av restgjelden som forfaller mer enn fem år etter 31.12.{aar} (0 hvis ingen)", aar)),
            belopsfelt("pant", &tr!("Den delen av restgjelden som er sikret med pant i selskapets eiendeler (0 hvis ingen)")),
            belopsfelt("pantsatt", &tr!("Balanseført verdi av eiendelene som er pantsatt (0 hvis ingen)")),
        ];
        let s = Spoersmaal {
            lov: vec!["bokfl 10".into(), "sktl 6-40".into(), "sktl 14-2".into(), "sktl 6-41".into(), "rskl 7-40".into()],
            ..enkelt(
                "banklaan",
                tr!("Lånet i banken"),
                tr!("Ved inngangen til {aar} skyldte selskapet banken {laan}. I {aar} er {nytt} lånt og {betalt} betalt på lånet. Hva sier årsoppgaven fra banken for {aar}?", aar, laan = kr(aapning.banklaan), nytt = kr(nytt), betalt = kr(betalt)),
                vec![
                    tr!("Et terminbeløp er avdrag, renter og gebyrer i ett beløp, og bankeksporten viser ikke fordelingen. Årsoppgaven fra banken viser rentene og gebyrene banken har belastet lånet i året, og restgjelden 31.12. Den er bilaget. Har selskapet flere lån i banker, legg sammen tallene."),
                    tr!("Har banken trukket et etableringsgebyr fra utbetalingen, eller lagt renter til lånet i en avdragsfri periode, er også det belastet lånet: ta det med i rentene og gebyrene."),
                    tr!("Renter som er påløpt og ikke forfalt 31.12, er renter for {aar} som betales i neste termin. De hører til {aar} (regnskapsloven § 4-1 og skatteloven § 14-2), og står i årsoppgaven.", aar),
                    tr!("Rentene er en kostnad for selskapet og gir fradrag i skatten (skatteloven § 6-40). Er netto rentekostnader over 5 millioner kroner, kan fradraget avskjæres (skatteloven § 6-41). Det fører ikke Ekorn."),
                    tr!("De tre siste tallene står i noten om gjelden (regnskapsloven § 7-40). Det som forfaller etter fem år, står i nedbetalingsplanen. Har banken pant i aksjene selskapet eier, er den balanseførte verdien det aksjene står til i balansen."),
                ],
                vec![
                    oppgi,
                    utenfor("kortsiktig", &tr!("Hele lånet skal betales tilbake innen ett år, eller det er en kassekreditt eller et byggelån"), &tr!("Et slikt lån står under kortsiktig gjeld, og det fører ikke Ekorn. Året stopper, og en regnskapsfører må føre det.")),
                    utenfor("refinansiert", &tr!("Lånet er innfridd, økt eller flyttet til en annen bank uten at pengene gikk over selskapets konto"), &tr!("Et oppgjør som ikke står i bankeksporten, fører ikke Ekorn. Året stopper, og en regnskapsfører må føre det.")),
                    utenfor("annet", &tr!("Noe annet: lånet er i en annen valuta, har en rentebytteavtale, eller noen har stilt garanti mot betaling"), &tr!("Det er utenfor det Ekorn fører. Året stopper, og en regnskapsfører må føre det.")),
                ],
            )
        };
        let Some(svar) = gyldig(&s, &mut merknader) else { spoer!(s) };
        if let Some(v) = s.valg.iter().find(|v| v.id == svar.valg && v.utenfor) {
            let hva = tr!("Du svarte «{svar}». {forklaring} Ekorn kan derfor ikke føre {aar} for deg.", svar = v.tekst, forklaring = v.forklaring, aar);
            let videre = tr!("Dette skjer nå:\n- Svarene dine er lagret, og ingenting er gått tapt.\n- Er svaret riktig, må en regnskapsfører føre {aar}. Gi dem det Ekorn har kommet fram til så langt: ekorn gjennomgang {aar}.\n- Var svaret feil, ta det tilbake og svar på nytt.", aar);
            vv.utenfor = Some(format!("{hva}\n\n{videre}"));
            vv.utenfor_svar = Some(s.id.clone());
            vv.merknader = merknader.vist;
            return Ok(vv);
        }
        let mut tall = BTreeMap::new();
        for (id, navn) in [("renter", tr!("rentene og gebyrene")), ("paalopt", tr!("de påløpte rentene")), ("saldo", tr!("restgjelden")), ("over_fem", tr!("det som forfaller etter fem år")), ("pant", tr!("det som er sikret med pant")), ("pantsatt", tr!("verdien av det som er pantsatt"))] {
            let Some(v) = svar.belop(id).filter(|v| *v >= 0) else {
                spoer!(Spoersmaal { feil: Some(tr!("Skriv {navn} som et beløp i kroner, 0 eller mer. Har årsoppgaven ingenting der, skriv 0.", navn)), ..s })
            };
            tall.insert(id, v);
        }
        let (renter, paalopt, saldo, over_fem, pant, pantsatt) = (tall["renter"], tall["paalopt"], tall["saldo"], tall["over_fem"], tall["pant"], tall["pantsatt"]);
        let mut etter = tilstand.clone();
        if renter > 0 || betalt > 0 {
            match etter.utfoer(&Hendelse::RenterBanklaan { belop: renter }) {
                Some((neste, _)) => etter = neste,
                None => spoer!(Spoersmaal { feil: Some(tr!("Det er betalt {betalt} på lånet. Med {renter} i renter og gebyrer er resten avdrag, og avdragene blir større enn lånet ({laan}). Les tallene en gang til i årsoppgaven fra banken.", betalt = kr(betalt), renter = kr(renter), laan = kr(tilstand.bal.banklaan))), ..s }),
            }
        }
        if saldo != etter.bal.banklaan {
            // Tallet som ville gått gjennom oppgis ikke: da kontrollerte svaret ingenting.
            spoer!(Spoersmaal { feil: Some(tr!("Restgjelden {saldo} stemmer ikke med lånet 01.01 ({aapning}), det som er lånt ({nytt}) og betalt ({betalt}) ifølge bankeksporten, og rentene og gebyrene du har oppgitt ({renter}). Les tallene en gang til i årsoppgaven fra banken, og husk gebyrene. Er de riktige, mangler en linje om lånet i bankeksporten, en linje er ført som noe annet, eller lånet er endret uten at pengene gikk over kontoen (velg det svaret).", saldo = kr(saldo), aapning = kr(aapning.banklaan), nytt = kr(nytt), betalt = kr(betalt), renter = kr(renter))), ..s })
        }
        if over_fem > saldo {
            spoer!(Spoersmaal { feil: Some(tr!("Det som forfaller mer enn fem år etter 31.12.{aar}, kan ikke være større enn restgjelden ({saldo}).", aar, saldo = kr(saldo))), ..s })
        }
        if pant > saldo {
            spoer!(Spoersmaal { feil: Some(tr!("Det som er sikret med pant, kan ikke være større enn restgjelden ({saldo}).", saldo = kr(saldo))), ..s })
        }
        if (pant > 0) != (pantsatt > 0) {
            spoer!(Spoersmaal { feil: Some(tr!("Er noe av lånet sikret med pant, skal også verdien av det som er pantsatt, stå der. Er ingenting pantsatt, er begge tallene 0.")), ..s })
        }
        if paalopt != etter.bal.paalopt {
            match etter.utfoer(&Hendelse::RenterPaaloept { belop: paalopt }) {
                Some((neste, _)) => etter = neste,
                None => spoer!(Spoersmaal { feil: Some(tr!("De påløpte rentene ({paalopt}) kan ikke føres slik. Uten restgjeld er ingenting påløpt, og rentekostnaden for {aar} blir ikke negativ: ved inngangen til året var {inn} påløpt, og det er betalt i år. Les tallene en gang til i årsoppgaven fra banken.", paalopt = kr(paalopt), aar, inn = kr(aapning.paalopt))), ..s }),
            }
        }
        tilstand = etter;
        banklaansdel = Banklaansdel { nytt, betalt, renter, over_fem, pant, pantsatt };
        vv.bilag.push(Bilagskrav {
            id: "banklaan".into(),
            gjelder: format!("Lån i banken 31.12.{aar} ({}), renter og gebyrer ({}), påløpte renter ({})", kr(saldo), kr(renter), kr(paalopt)),
            dokument: tr!("Årsoppgaven fra banken for {aar}", aar),
            hvorfor: tr!("Fordelingen mellom avdrag, renter og gebyrer står ikke i bankeksporten. Årsoppgaven dokumenterer den, de påløpte rentene og restgjelden 31.12 (bokføringsloven §§ 10 og 11)."),
            paakrevd: true,
        });
        vv.bilag.push(Bilagskrav {
            id: "banklaan-avtale".into(),
            gjelder: "Lån i banken".into(),
            dokument: tr!("Låneavtalen med banken, med nedbetalingsplanen"),
            hvorfor: tr!("Avtalen viser vilkårene: rente, nedbetaling og sikkerhet (bokføringsloven § 10). Nedbetalingsplanen viser hva som forfaller mer enn fem år fram, og avtalen viser pantet. Begge står i noten om gjelden (regnskapsloven § 7-40)."),
            paakrevd: true,
        });
        let utfall = tr!("Renter og gebyrer: {renter}. Påløpte renter 31.12: {paalopt}. Restgjeld 31.12: {saldo}, og stemmer med banken.", renter = kr(renter), paalopt = kr(paalopt), saldo = kr(saldo));
        vv.ferdige.push(Ferdig { flagg: None, forklaring: None, id: s.id.clone(), tittel: s.tittel.clone(), utfall, grunn: tr!("Ditt svar, kontrollert mot lånet."), automatisk: false, linje: None, valgt: Some(svar.valg.clone()), spoersmaal: Some(s.clone()) });
    }

    // Lån selskapet har gitt andre selskaper: rentene som er lagt til, og det selskapet har
    // til gode, per forhold til låntakeren.
    let mut utlaan_lagt_til = [0i64; 3];
    if vv.utlaansteg {
        let del = Utlaansdel { laantakere: &laantakere, gitt: utlaan_gitt, lagt_til: utlaan_lagt_til };
        let i_bruk: Vec<Kategori> = UTLAANSKATEGORIER.into_iter().filter(|k| laantakere.iter().any(|l| l.kategori == *k)).collect();
        let alle = laantakere.iter().map(|l| l.navn.as_str()).collect::<Vec<_>>().join(", ");
        let mut oppgi = valg("oppgi", &tr!("Oppgi rentene og det selskapet har til gode"), &tr!("Rentene føres som renteinntekt, og lånet øker like mye. Beløpet selskapet har til gode, kontrolleres mot det Ekorn kommer fram til."));
        for k in &i_bruk {
            let (id, laantaker) = (k.navn(), del.navn(*k));
            oppgi.felt.push(belopsfelt(&format!("renter_{id}"), &tr!("Renter lagt til lånet til {laantaker} i {aar} (0 hvis ingen)", laantaker = laantaker.clone(), aar)));
            oppgi.felt.push(belopsfelt(&format!("saldo_{id}"), &tr!("Det selskapet har til gode hos {laantaker} 31.12.{aar}", laantaker, aar)));
        }
        let s = Spoersmaal {
            lov: vec!["rskl 5-1".into(), "asl 8-7".into(), "sktl 13-1".into(), "sktfvl 8-11".into(), "bokfl 10".into()],
            ..enkelt(
                "utlaan",
                tr!("Lånet til {laantaker}", laantaker = alle.clone()),
                tr!("Selskapet har lånt ut penger til {laantaker}. Hvor mye renter ble lagt til lånet i {aar} uten å bli betalt, og hvor mye har selskapet til gode 31.12.{aar}?", laantaker = alle.clone(), aar),
                vec![
                    tr!("Renter som ikke betales til kontoen, men legges til lånet, står ikke i bankeksporten. De er likevel inntekt i {aar}, og skattepliktige fullt ut. Renteberegningen etter låneavtalen er bilaget.", aar),
                    tr!("Et lån mellom selskaper med samme eiere skal ha vilkår som mellom uavhengige parter. Uten renter kan Skatteetaten fastsette inntekten ved skjønn (skatteloven § 13-1)."),
                    tr!("Ekorn fører lånet som en langsiktig fordring til pålydende. Svarene under gjelder det Ekorn ikke fører."),
                ],
                vec![
                    oppgi,
                    utenfor("kortsiktig", &tr!("Hele lånet, eller en del av det, skal betales tilbake innen ett år etter 31.12.{aar}", aar), &tr!("En fordring som skal betales tilbake innen ett år, kan ikke stå som anleggsmiddel (regnskapsloven § 5-1), og det fører ikke Ekorn. Året stopper, og en regnskapsfører må føre det.")),
                    utenfor("naerstaaende", &tr!("Låntakeren er en aksjonær i selskapet, eller et selskap som en aksjonær eller en aksjonærs nære familie har bestemmende innflytelse over, og er ikke et datterselskap"), &tr!("Kreditt til en aksjonær eller en aksjonærs nærstående kan bare gis innenfor det selskapet kan dele ut som utbytte, og mot betryggende sikkerhet (aksjeloven § 8-7). Det avgjør ikke Ekorn. Året stopper, og en regnskapsfører må føre det.")),
                    utenfor("tap", &tr!("Det er usikkert om låntakeren kan betale tilbake hele lånet"), &tr!("Da kan lånet måtte skrives ned (regnskapsloven § 5-3), og det fører ikke Ekorn. Året stopper, og en regnskapsfører må føre det.")),
                    utenfor("motregning", &tr!("Lånet er gjort opp, helt eller delvis, uten at pengene gikk over kontoen: ved motregning, ettergivelse eller omgjøring til aksjer"), &tr!("Et slikt oppgjør står ikke i bankeksporten, og det fører ikke Ekorn. Året stopper, og en regnskapsfører må føre det.")),
                    utenfor("annet", &tr!("Noe annet: lånet er i en annen valuta, eller har andre vilkår enn rente og nedbetaling"), &tr!("Det er utenfor det Ekorn fører. Året stopper, og en regnskapsfører må føre det.")),
                ],
            )
        };
        let Some(svar) = gyldig(&s, &mut merknader) else { spoer!(s) };
        if let Some(v) = s.valg.iter().find(|v| v.id == svar.valg && v.utenfor) {
            let hva = tr!("Du svarte «{svar}». {forklaring} Ekorn kan derfor ikke føre {aar} for deg.", svar = v.tekst, forklaring = v.forklaring, aar);
            let videre = tr!("Dette skjer nå:\n- Svarene dine er lagret, og ingenting er gått tapt.\n- Er svaret riktig, må en regnskapsfører føre {aar}. Gi dem det Ekorn har kommet fram til så langt: ekorn gjennomgang {aar}.\n- Var svaret feil, ta det tilbake og svar på nytt.", aar);
            vv.utenfor = Some(format!("{hva}\n\n{videre}"));
            vv.utenfor_svar = Some(s.id.clone());
            vv.merknader = merknader.vist;
            return Ok(vv);
        }
        let mut etter = tilstand.clone();
        for k in &i_bruk {
            let (id, laantaker) = (k.navn(), del.navn(*k));
            let Some(renter) = svar.belop(&format!("renter_{id}")).filter(|r| *r >= 0) else {
                spoer!(Spoersmaal { feil: Some(tr!("Skriv rentene som er lagt til lånet til {laantaker} som et beløp i kroner, 0 eller mer, for eksempel 12500.", laantaker)), ..s })
            };
            let Some(saldo) = svar.belop(&format!("saldo_{id}")).filter(|s| *s >= 0) else {
                spoer!(Spoersmaal { feil: Some(tr!("Skriv det selskapet har til gode hos {laantaker} som et beløp i kroner, 0 eller mer, for eksempel 1025000.", laantaker)), ..s })
            };
            if renter > 0 {
                match etter.utfoer(&Hendelse::RenterLagtTilUtlaan { belop: renter, kategori: *k }) {
                    Some((neste, _)) => etter = neste,
                    None => spoer!(Spoersmaal { feil: Some(tr!("Ekorn kan ikke føre dette valget slik regnskapet står nå. Velg et annet svar. Er svaret riktig, avklar med regnskapsfører.")), ..s }),
                }
            }
            if saldo != etter.bal.utlaan(*k) {
                // Tallet som ville gått gjennom oppgis ikke: da kontrollerte svaret ingenting.
                spoer!(Spoersmaal { feil: Some(tr!("{saldo} til gode hos {laantaker} stemmer ikke med lånet 01.01 ({aapning}), linjene om lånet i bankeksporten og rentene du har oppgitt ({renter}). Les tallene en gang til i låneavtalen og renteberegningen. Er de riktige, mangler en linje om lånet i bankeksporten, en linje er ført som noe annet, eller lånet er gjort opp uten at pengene gikk over kontoen (velg det svaret).", saldo = kr(saldo), laantaker, aapning = kr(aapning.utlaan(*k)), renter = kr(renter))), ..s })
            }
            utlaan_lagt_til[slagnr(*k)] = renter;
        }
        tilstand = etter;
        let (til_gode_31_12, renter): (i64, i64) = (tilstand.bal.utlaan_i_alt(), utlaan_lagt_til.iter().sum());
        // Over grensene skal et selskap med lån til et nærstående selskap levere melding om
        // kontrollerte transaksjoner. Den lager ikke Ekorn, og Ekorn vet ikke sikkert hvem som er
        // nærstående, så grensene måles mot alle lånene selskapet har gitt.
        let (til_gode_01_01, gitt): (i64, i64) = (UTLAANSKATEGORIER.iter().map(|k| aapning.utlaan(*k)).sum(), utlaan_gitt.iter().sum());
        let i_aaret = gitt + (til_gode_01_01 + gitt + renter - til_gode_31_12) + utlaansrenter.iter().sum::<i64>() + renter;
        if i_aaret >= KONTROLLERTE_TRANSAKSJONER || til_gode_31_12 >= KONTROLLERT_MELLOMVAERENDE {
            let hva = tr!(
                "Selskapet har {til_gode} til gode på lån til andre selskaper 31.12.{aar}, og har i {aar} lånt ut, fått tilbake og fått renter for {i_aaret} til sammen. Er låntakeren et selskap dere eier eller kontrollerer minst 50 prosent av, skal selskapet levere melding om kontrollerte transaksjoner når transaksjonene i året er 10 millioner kroner eller mer, eller mellomværendet 31.12 er 25 millioner kroner eller mer (skatteforvaltningsloven § 8-11 og skatteforvaltningsforskriften § 8-11-1). Den meldingen lager ikke Ekorn, og Ekorn kan derfor ikke føre {aar} for deg.",
                til_gode = kr(til_gode_31_12),
                aar,
                i_aaret = kr(i_aaret)
            );
            let videre = tr!("Dette skjer nå:\n- Svarene dine er lagret, og ingenting er gått tapt.\n- En regnskapsfører må føre {aar}. Gi dem det Ekorn har kommet fram til så langt: ekorn gjennomgang {aar}.\n- Er et beløp feil, rett svaret eller bankeksporten og kjør veiviseren igjen.", aar);
            vv.utenfor = Some(format!("{hva}\n\n{videre}"));
            vv.utenfor_svar = Some(s.id.clone());
            vv.merknader = merknader.vist;
            return Ok(vv);
        }
        // Uten renter i året: Ekorn fører det, og sier fra.
        for k in &i_bruk {
            let nr = slagnr(*k);
            if (aapning.utlaan(*k) > 0 || utlaan_gitt[nr] > 0) && utlaansrenter[nr] + utlaan_lagt_til[nr] == 0 {
                let laantaker = del.navn(*k);
                merknader.legg(|| {
                    tr!(
                        "Det er ikke ført renter på lånet til {laantaker} i {aar}. Har selskapene samme eiere, eller eier selskapet aksjer i låntakeren, skal lånet ha vilkår som mellom uavhengige parter. Uten renter kan Skatteetaten fastsette inntekten ved skjønn, som om lånet hadde hatt markedsrente (skatteloven § 13-1). Avklar renten med regnskapsfører.",
                        laantaker = laantaker.clone(),
                        aar
                    )
                });
            }
        }
        vv.bilag.push(Bilagskrav {
            id: "utlaan-avtale".into(),
            gjelder: format!("Lån til {alle}"),
            dokument: tr!("Låneavtalen med låntakeren"),
            hvorfor: tr!("Avtalen viser at pengene er et lån, og vilkårene: rente, sikkerhet og når lånet skal betales tilbake (bokføringsloven § 10). Én avtale dekker alle linjene om lånet."),
            paakrevd: true,
        });
        if til_gode_31_12 > 0 || renter > 0 {
            vv.bilag.push(Bilagskrav {
                id: "utlaan-renter".into(),
                gjelder: format!("Lån til {alle} 31.12.{aar} ({}), renter lagt til lånet ({})", kr(til_gode_31_12), kr(renter)),
                dokument: tr!("Renteberegningen for {aar}, og det selskapet har til gode 31.12, bekreftet av låntakeren", aar),
                hvorfor: tr!("Rentene som er lagt til lånet, står ikke i banken. Beregningen dokumenterer dem, og bekreftelsen fra låntakeren dokumenterer det selskapet har til gode 31.12 (bokføringsloven §§ 10 og 11)."),
                paakrevd: true,
            });
        }
        let utfall = tr!("Renter lagt til lånet: {renter}. Til gode 31.12: {saldo}, og stemmer med lånet.", renter = kr(renter), saldo = kr(til_gode_31_12));
        vv.ferdige.push(Ferdig { flagg: None, forklaring: None, id: s.id.clone(), tittel: s.tittel.clone(), utfall, grunn: tr!("Ditt svar, kontrollert mot lånet."), automatisk: false, linje: None, valgt: Some(svar.valg.clone()), spoersmaal: Some(s.clone()) });
    }
    let utlaansdel = Utlaansdel { laantakere: &laantakere, gitt: utlaan_gitt, lagt_til: utlaan_lagt_til };

    // Rentene i konsernet. Et selskap i konsern skal gi opplysninger om rentene i den norske
    // delen av konsernet i skattemeldingen, også når de er små (skatteloven § 6-41). Ett
    // selskap gir oversikten for alle, og de andre viser til det. Selskapets egne renter er
    // ferdig ført her: ingen av stegene under fører renter.
    let mut renteoversikt: Option<Renteoversikt> = None;
    // Et datterselskap eid ved inngangen til året, eller et morselskap, avgjør saken. Har eieren
    // bare oppgitt at et selskap er i samme konsern, vet Ekorn ikke fra når, og spør.
    let sikkert_med = g.selskap.konsern_ved_inngangen(aar)?;
    let sikkert = !sikkert_med.is_empty();
    let i_konsern_med = if sikkert { sikkert_med } else { g.selskap.oppgitt_konsern(aar)? };
    if !i_konsern_med.is_empty() {
        use crate::modell::hele_kroner;
        vv.rentebegrensningssteg = true;
        vv.steg_i_alt += 1;
        let navn = g.selskap.navn.clone();
        let andre = g.selskap.norsk_konsern(aar)?;
        let liste = |navn: Vec<&str>| navn.join(", ");
        // Samme avrunding som skattemeldingen: hver linje i hele kroner. Renter på
        // tilbakebetalt skatt er ikke med (`skl_finansinntekt`).
        let egen = tilstand.fradrag_rente() + hele_kroner(tilstand.res.rente_til_konsern) - tilstand.skl_finansinntekt() - hele_kroner(tilstand.res.rente_konsern);
        let mut hjelp = vec![
            tr!("Et selskap er i konsern etter denne regelen når det ved utgangen av året før var med i et konsernregnskap, eller kunne ha vært det. Det gjelder også små konsern som ikke lager konsernregnskap: et holdingselskap med et datterselskap er nok (skatteloven § 6-41 femte ledd)."),
            tr!("Netto rentekostnader er rentekostnadene minus renteinntektene. Er de 25 millioner kroner eller lavere til sammen i den norske delen av konsernet, kuttes ikke fradraget, og det er nok med en oversikt over tallet for hvert selskap. Ett selskap gir den, og de andre viser til det i sine skattemeldinger."),
            if andre.is_empty() {
                tr!("Ekorn kjenner ingen andre norske selskaper i konsernet per 31.12.{aar}. Har konsernet flere, skriv dem under konsern i selskap.yaml.", aar)
            } else {
                tr!("Ekorn kjenner disse andre norske selskapene i konsernet per 31.12.{aar}: {selskaper}. Har konsernet flere, skriv dem under konsern i selskap.yaml.", aar, selskaper = liste(andre.iter().map(|k| k.navn.as_str()).collect()))
            },
        ];
        if let Some(mor) = g.selskap.morselskap_ved(&format!("{aar}-12-31")) {
            hjelp.push(tr!("Skattemeldingen oppgir {mor} som det øverste morselskapet. Er det et selskap lenger opp, skriv det under konsernspiss i selskap.yaml.", mor = mor.navn));
        }
        let mut annet = valg(
            "annet",
            &tr!("Et annet selskap i konsernet gir oversikten, og {navn} er med i den", navn = navn.clone()),
            &tr!("Skattemeldingen viser til det selskapet. Du står inne for at oversikten er riktig, og at netto rentekostnader i den norske delen av konsernet er 25 millioner kroner eller lavere til sammen."),
        );
        annet.felt = vec![
            Felt { id: "navn".into(), ledetekst: tr!("Navnet på selskapet som gir oversikten"), slag: Feltslag::Tekst, valgfritt: false },
            Felt { id: "org_nummer".into(), ledetekst: tr!("Organisasjonsnummeret til det selskapet"), slag: Feltslag::Tekst, valgfritt: false },
        ];
        let mut selv = valg(
            "selv",
            &tr!("{navn} gir oversikten", navn = navn.clone()),
            &tr!("Skattemeldingen får netto rentekostnader for hvert norske selskap i konsernet. Tallet for {navn} regner Ekorn ut: {egen}.", navn = navn.clone(), egen = kr(egen)),
        );
        selv.felt = andre
            .iter()
            .enumerate()
            .map(|(i, k)| Felt { valgfritt: true, ..belopsfelt(&format!("rente{}", i + 1), &tr!("Netto rentekostnader i {selskap} i {aar}, med minus foran når renteinntektene er størst (tomt er 0)", selskap = k.navn.clone(), aar)) })
            .collect();
        let uten_nummer: Vec<&str> = andre.iter().filter(|k| !crate::kjerne::orgnr_ok(&k.org_nummer)).map(|k| k.navn.as_str()).collect();
        if !uten_nummer.is_empty() {
            selv.sperret = Some(tr!(
                "{selskap} mangler et gyldig organisasjonsnummer. Skriv org_nummer for selskapet i selskap.yaml. Er selskapet utenlandsk, skriv utenlandsk: true på eierposten: da hører det ikke til den norske delen av konsernet.",
                selskap = liste(uten_nummer)
            ));
        }
        let over = utenfor(
            "over",
            &tr!("Netto rentekostnader i den norske delen av konsernet er over 25 millioner kroner til sammen"),
            &tr!("Da kan rentefradraget avskjæres, og skattemeldingen må ha hele beregningen av rentebegrensningen (skatteloven § 6-41). Den lager ikke Ekorn."),
        );
        let med = liste(i_konsern_med.iter().map(String::as_str).collect());
        let (tekst, alle_valg) = if sikkert {
            let tekst = tr!(
                "{navn} var i konsern med {med} ved inngangen til {aar}. Da skal skattemeldingen ha opplysninger om rentene i den norske delen av konsernet, også når rentene er små. Ett av selskapene gir oversikten for alle. Hvem gir den for {aar}?",
                navn = navn.clone(),
                med,
                aar
            );
            (tekst, vec![annet, selv, over])
        } else {
            let tekst = tr!(
                "Etter selskap.yaml er {navn} i konsern med {med}. Var {navn} i konsern alt ved utgangen av {fjor}, skal skattemeldingen for {aar} ha opplysninger om rentene i den norske delen av konsernet, også når rentene er små. Ett av selskapene gir oversikten for alle. Hvem gir den for {aar}?",
                navn = navn.clone(),
                med,
                fjor = aar - 1,
                aar
            );
            let ikke = valg(
                "ikke",
                &tr!("{navn} var ikke i konsern ved utgangen av {fjor}", navn = navn.clone(), fjor = aar - 1),
                &tr!("Da regnes selskapet ikke som selskap i konsern i {aar}, og skattemeldingen skal ikke ha oversikten.", aar),
            );
            (tekst, vec![annet, selv, ikke, over])
        };
        let s = Spoersmaal {
            lov: vec!["sktl 6-41".into()],
            // Endres konsernet, gjelder ikke tallene i et gammelt svar lenger.
            gjelder: liste(andre.iter().map(|k| k.navn.as_str()).collect()),
            ..enkelt("rentebegrensning", tr!("Rentene i konsernet"), tekst, hjelp, alle_valg)
        };
        let Some(svar) = gyldig(&s, &mut merknader) else { spoer!(s) };
        if let Some(v) = s.valg.iter().find(|v| v.id == svar.valg && v.utenfor) {
            let hva = tr!("Du svarte «{svar}». {forklaring} Ekorn kan derfor ikke føre {aar} for deg.", svar = v.tekst, forklaring = v.forklaring, aar);
            let videre = tr!("Dette skjer nå:\n- Svarene dine er lagret, og ingenting er gått tapt.\n- Er svaret riktig, må en regnskapsfører føre {aar}. Gi dem det Ekorn har kommet fram til så langt: ekorn gjennomgang {aar}.\n- Var svaret feil, ta det tilbake og svar på nytt.", aar);
            vv.utenfor = Some(format!("{hva}\n\n{videre}"));
            vv.utenfor_svar = Some(s.id.clone());
            vv.merknader = merknader.vist;
            return Ok(vv);
        }
        let utfall = if svar.valg == "ikke" {
            tr!("{navn} var ikke i konsern ved utgangen av {fjor}. Skattemeldingen får ikke oversikten over rentene i konsernet.", navn = navn.clone(), fjor = aar - 1)
        } else if svar.valg == "annet" {
            let annet_navn = svar.felt.get("navn").map(|n| n.trim().to_string()).unwrap_or_default();
            let org: String = svar.felt.get("org_nummer").map(|o| o.split_whitespace().collect()).unwrap_or_default();
            if annet_navn.is_empty() {
                spoer!(Spoersmaal { feil: Some(tr!("Navnet på selskapet som gir oversikten, mangler.")), ..s })
            }
            if org == g.selskap.org_nummer {
                spoer!(Spoersmaal { feil: Some(tr!("{org} er organisasjonsnummeret til {navn} selv. Gir {navn} oversikten, velg det svaret. Ellers skriv et annet selskap i konsernet.", org = org.clone(), navn = navn.clone())), ..s })
            }
            if !crate::kjerne::orgnr_ok(&org) {
                spoer!(Spoersmaal { feil: Some(tr!("«{org}» er ikke et gyldig organisasjonsnummer. Det har ni sifre, og det siste er et kontrollsiffer.", org = org.clone())), ..s })
            }
            let utfall = tr!("{selskap} (org.nr. {org}) gir oversikten over rentene i konsernet.", selskap = annet_navn.clone(), org = org.clone());
            renteoversikt = Some(Renteoversikt::Annet(Konsernselskap { navn: annet_navn, org_nummer: org }));
            utfall
        } else {
            let mut rader = vec![(Konsernselskap { navn: navn.clone(), org_nummer: g.selskap.org_nummer.clone() }, egen)];
            for (i, k) in andre.iter().enumerate() {
                let felt = format!("rente{}", i + 1);
                let netto = match svar.felt.get(&felt).filter(|t| !t.trim().is_empty()) {
                    None => 0,
                    Some(_) => match svar.belop(&felt) {
                        Some(b) => hele_kroner(b),
                        None => spoer!(Spoersmaal { feil: Some(tr!("Skriv netto rentekostnader i {selskap} som et beløp i kroner, for eksempel 12500, eller -12500 når renteinntektene er størst.", selskap = k.navn.clone())), ..s }),
                    },
                };
                rader.push((k.clone(), netto));
            }
            let sum: i64 = rader.iter().map(|(_, netto)| netto).sum();
            if sum > 25_000_000 * crate::modell::KRONE {
                spoer!(Spoersmaal { feil: Some(tr!("Netto rentekostnader i den norske delen av konsernet blir {sum}, som er over 25 millioner kroner. Da er det ikke nok med en oversikt. Stemmer tallene, velg det siste svaret.", sum = kr(sum))), ..s })
            }
            renteoversikt = Some(Renteoversikt::Selv(rader));
            tr!("{navn} gir oversikten. Netto rentekostnader i den norske delen av konsernet: {sum}.", navn = navn.clone(), sum = kr(sum))
        };
        vv.ferdige.push(Ferdig { flagg: None, forklaring: None, id: s.id.clone(), tittel: s.tittel.clone(), utfall, grunn: ditt_svar(), automatisk: false, linje: None, valgt: Some(svar.valg.clone()), spoersmaal: Some(s.clone()) });
    }

    let mut oppgi = valg("oppgi", &tr!("Oppgi saldoen"), &tr!("Ekorn sammenligner den med saldoen bankeksporten gir. Stemmer de ikke, føres ikke året."));
    oppgi.felt.push(belopsfelt("belop", &tr!("Saldo på kontoen 31.12.{aar} ifølge banken", aar)));
    let kilde = if fjor.is_some() { tr!("hentet fra {fjoraar}/regnskap.md", fjoraar) } else { tr!("hentet fra åpningsbalansen i selskap.yaml") };
    let s = enkelt(
        "saldo",
        tr!("Stemmer saldoen?"),
        tr!("Hva sto på selskapets bankkonto 31.12.{aar}, ifølge årsoppgaven eller kontoutskriften fra banken?", aar),
        vec![
            tr!("Åpningssaldoen 01.01.{aar} er {saldo}, {kilde}. Årsoppgaven fra banken viser også saldoen 01.01: se at den er den samme.", aar, saldo = kr(aapning.bank), kilde),
            tr!("Ekorn regner saldoen fra åpningssaldoen og linjene i bankeksporten. Stemmer den ikke med banken, mangler det en transaksjon, eller åpningssaldoen er feil. Da skal ikke året føres før det er funnet."),
        ],
        vec![oppgi],
    );
    let Some(svar) = gyldig(&s, &mut merknader) else { spoer!(s) };
    match svar.belop("belop") {
        Some(b) if b == tilstand.bal.bank => {}
        Some(b) => spoer!(Spoersmaal {
            // Tallet som ville gått gjennom oppgis ikke: da kontrollerte svaret ingenting.
            feil: Some(tr!("{svar} stemmer ikke med åpningssaldoen ({aapning}) pluss linjene i bankeksporten. Les tallet en gang til på årsoppgaven fra banken. Er det riktig, mangler en linje i bankeksporten eller står dobbelt, eller åpningssaldoen er feil: da skal ikke året føres før det er funnet.", svar = kr(b), aapning = kr(aapning.bank))),
            ..s
        }),
        None => spoer!(Spoersmaal { feil: Some(tr!("Skriv saldoen som et beløp i kroner, for eksempel 67413 eller 67 413,50.")), ..s }),
    }
    vv.bilag.push(Bilagskrav {
        id: "saldo".into(),
        gjelder: format!("Bankinnskudd 31.12.{aar} ({})", kr(tilstand.bal.bank)),
        dokument: tr!("Årsoppgaven fra banken for {aar}", aar),
        hvorfor: tr!("Alle balanseposter skal være dokumentert når årsregnskapet lages (bokføringsloven § 11). Årsoppgaven viser saldoen 31.12, og alle kontoene selskapet har i banken."),
        paakrevd: true,
    });
    vv.ferdige.push(Ferdig { flagg: None, forklaring: None, id: s.id.clone(), tittel: s.tittel.clone(), utfall: tr!("Saldoen 31.12 er {saldo}, og stemmer med banken.", saldo = kr(tilstand.bal.bank)), grunn: tr!("Ditt svar, kontrollert mot bankeksporten."), automatisk: false, linje: None, valgt: None, spoersmaal: None });

    if til_gode_fra_foer > 0 {
        merknader.legg(|| tr!("Selskapet har fortsatt {fordring} i utbytte til gode som ble vedtatt før {aar}. Kommer ikke pengene, er det et tap på fordringen. Det fører ikke Ekorn: avklar med regnskapsfører.", fordring = kr(til_gode_fra_foer), aar));
    }

    let mut ubetalte: Vec<Ubetalt> = Vec::new();
    let mut ferdig = false;
    let regning = || {
        let mut v = valg("legg_til", &tr!("Legg til en ubetalt regning"), &tr!("Regnes som en kostnad i år, og som penger selskapet skylder (leverandørgjeld). Når regningen betales neste år, er det ikke en ny kostnad."));
        v.felt = vec![
            Felt { id: "leverandoer".into(), ledetekst: tr!("Leverandør"), slag: Feltslag::Tekst, valgfritt: false },
            Felt { id: "fakturadato".into(), ledetekst: tr!("Fakturadato"), slag: Feltslag::Dato, valgfritt: false },
            belopsfelt("belop", &tr!("Beløp")),
        ];
        v
    };
    let ubetalt_spm = |har_noen: bool| {
        enkelt(
            "ubetalte",
            tr!("Ubetalte regninger"),
            if har_noen { tr!("Har selskapet flere ubetalte regninger?") } else { tr!("Har selskapet regninger som gjelder {aar}, men som ikke var betalt 31.12.{aar}?", aar) },
            vec![tr!("Bankeksporten viser bare det som er betalt. En regning fra regnskapsfører eller et gebyr fakturert i desember skal likevel med i årets regnskap. Fakturaen er bilaget.")],
            if har_noen { vec![valg("ferdig", &tr!("Nei, det var alle"), &tr!("Ingen flere regninger føres for året.")), regning()] } else { vec![valg("ingen", &tr!("Nei, ingen ubetalte regninger"), &tr!("Leverandørgjelden fra i år blir 0.")), regning()] },
        )
    };
    for svar in g.svar.for_id("ubetalte") {
        let s = ubetalt_spm(!ubetalte.is_empty());
        match svar.valg.as_str() {
            "legg_til" => {
                let leverandoer = svar.felt.get("leverandoer").map(|l| l.replace('|', "/").trim().to_string()).unwrap_or_default();
                let raa_dato = svar.felt.get("fakturadato").map(|d| d.trim()).unwrap_or("");
                let raatt_belop = svar.felt.get("belop").map(|d| d.trim()).unwrap_or("");
                let feil = if leverandoer.is_empty() {
                    Some(tr!("Leverandør mangler: skriv hvem regningen er fra."))
                } else if iso_dato(raa_dato).is_none() {
                    Some(tr!("Fakturadato: «{dato}» er ikke en dato. Skriv den som DD.MM.ÅÅÅÅ, for eksempel 15.12.{aar}.", dato = raa_dato, aar))
                } else if iso_dato(raa_dato).is_some_and(|d| d[..4].parse::<i32>().is_ok_and(|a| a != aar && a != aar + 1)) {
                    Some(tr!("Fakturadato: {dato} er verken i {aar} eller tidlig i {neste}. En ubetalt regning her er en kostnad for {aar} som sto ubetalt 31.12.{aar}. En eldre regning hører til et tidligere år: avklar med regnskapsfører.", dato = dato_no(&iso_dato(raa_dato).unwrap_or_default()), aar, neste = aar + 1))
                } else if svar.belop("belop").filter(|b| *b > 0).is_none() {
                    Some(tr!("Beløp: «{belop}» er ikke et beløp over 0. Skriv det i kroner, for eksempel 6250 eller 6 250,50.", belop = raatt_belop))
                } else {
                    None
                };
                match (feil, iso_dato(raa_dato), svar.belop("belop")) {
                    (None, Some(fakturadato), Some(belop)) => ubetalte.push(Ubetalt { leverandoer, fakturadato, belop }),
                    (feil, _, _) => spoer!(Spoersmaal { feil: Some(feil.unwrap_or_else(|| tr!("Regningen kunne ikke leses, og er ikke lagt til. Sjekk leverandør, fakturadato og beløp."))), ..s }),
                }
            }
            "ingen" if ubetalte.is_empty() => ferdig = true,
            "ferdig" if !ubetalte.is_empty() => ferdig = true,
            _ => {}
        }
        if ferdig {
            break;
        }
    }
    let s = ubetalt_spm(!ubetalte.is_empty());
    if !ferdig {
        spoer!(s);
    }
    let sum_ubetalt: i64 = ubetalte.iter().map(|u| u.belop).sum();
    for (i, u) in ubetalte.iter().enumerate() {
        vv.bilag.push(Bilagskrav {
            id: format!("ubetalt-{}", i + 1),
            gjelder: format!("Ubetalt regning fra {}, datert {} ({})", u.leverandoer, dato_no(&u.fakturadato), kr(u.belop)),
            dokument: tr!("Fakturaen"),
            hvorfor: med_efaktura(tr!("Bokførte opplysninger skal være dokumentert (bokføringsloven § 10). Fakturaen viser også at kostnaden hører til {aar}.", aar), &u.fakturadato),
            paakrevd: true,
        });
    }
    let utfall = match ubetalte.len() {
        0 => tr!("Ingen ubetalte regninger."),
        1 => tr!("1 regning, {sum}.", sum = kr(sum_ubetalt)),
        n => tr!("{n} regninger, i alt {sum}.", n, sum = kr(sum_ubetalt)),
    };
    // En regning som er ubetalt 31.12 føres alltid med fradrag. Et gebyr eller en mulkt til
    // det offentlige gir normalt ikke det, så den merkes.
    let offentlige: Vec<&str> = ubetalte.iter().filter(|u| har(&u.leverandoer.to_lowercase(), &ORD_OFFENTLIG)).map(|u| u.leverandoer.as_str()).collect();
    let flagg = (!offentlige.is_empty()).then(|| tr!("En ubetalt regning ser ut til å være til det offentlige ({hvem}), og er ført som en kostnad med fradrag: det er alle regninger som er ubetalt 31.12. Tilleggsskatt, forsinkelsesgebyr og tvangsmulkt gir normalt ikke fradrag, og en slik regning som er ubetalt 31.12 fører ikke Ekorn. Avklar med regnskapsfører hva regningen var, og om skattemeldingen må rettes.", hvem = offentlige.join(", ")));
    vv.ferdige.push(Ferdig { flagg, forklaring: None, id: "ubetalte".into(), tittel: s.tittel.clone(), utfall, grunn: ditt_svar(), automatisk: false, linje: None, valgt: None, spoersmaal: None });

    // Utsatt skattefordel av underskuddet til fremføring. Den kan stå i balansen så lenge
    // selskapet venter skattepliktig overskudd å bruke underskuddet mot, og er aldri større enn
    // 22 % av underskuddet etter året. Endringen er skattekostnad, uten at noe betales.
    if vv.skattefordelsteg {
        let inn = tilstand.bal.skattefordel;
        let underskudd = tilstand.underskudd_neste(sum_ubetalt);
        let tak = crate::modell::skattefordel_av(underskudd);
        let folg = valg("folg", &tr!("Behold den, og la den følge underskuddet"), &tr!("Den settes til 22 % av underskuddet til fremføring etter {aar}: {tak}. Endringen fra {inn} føres som skattekostnad.", aar, tak = kr(tak), inn = kr(inn)));
        let uendret = valg("uendret", &tr!("Behold den som den er, uten å øke den"), &tr!("Den blir stående med {inn}. Underskuddet som er kommet til i år, gir ingen ny skattefordel.", inn = kr(inn)));
        let ut = valg("ut", &tr!("Før den ut av balansen"), &tr!("Hele beløpet, {inn}, føres som skattekostnad i {aar}. Underskuddet til fremføring står som før, og gir fortsatt fradrag når selskapet får skattepliktig inntekt.", inn = kr(inn), aar));
        let annet = utenfor("annet", &tr!("Den kommer av noe annet enn underskudd til fremføring"), &tr!("Ekorn fører bare utsatt skattefordel av underskudd til fremføring. Andre forskjeller mellom regnskapet og skatten er utenfor det Ekorn kan føre. Året stopper, og en regnskapsfører må føre det."));
        let mut hjelp = vec![
            tr!("Utsatt skattefordel er skatten selskapet sparer når underskuddet til fremføring brukes mot senere overskudd: 22 % av underskuddet. Etter {aar} er underskuddet {underskudd}, og 22 % av det er {tak}.", aar, underskudd = kr(underskudd), tak = kr(tak)),
            tr!("Den er en eiendel bare så lenge det er sannsynlig at selskapet får skattepliktig overskudd å bruke underskuddet mot. Utbytte og gevinst på aksjer er for det meste skattefrie (fritaksmetoden), så et holdingselskap som ellers bare har kostnader, får sjelden det. Er du i tvil, spør regnskapsføreren."),
            tr!("Endringen føres som skattekostnad i resultatet (regnskapsloven § 4-2), uten at selskapet betaler eller får noe. Skattepliktig inntekt og underskuddet til fremføring er de samme uansett hva du velger."),
            tr!("Skattefordelen teller med i egenkapitalen, og dermed i det loven lar selskapet dele ut. Den er ikke penger."),
        ];
        if tak < inn {
            hjelp.insert(1, tr!("Underskuddet er brukt eller blitt mindre, så skattefordelen kan ikke stå med mer enn {tak}.", tak = kr(tak)));
        }
        let s = Spoersmaal {
            lov: vec!["rskl 6-2".into(), "rskl 4-2".into(), "sktl 14-6".into()],
            ..enkelt(
                "skattefordel",
                tr!("Utsatt skattefordel"),
                tr!("Selskapet hadde {inn} i utsatt skattefordel i balansen ved inngangen til {aar}. Skal den stå der 31.12.{aar}?", inn = kr(inn), aar),
                hjelp,
                if tak > inn { vec![folg, uendret, ut, annet] } else { vec![folg, ut, annet] },
            )
        };
        let Some(svar) = gyldig(&s, &mut merknader) else { spoer!(s) };
        if let Some(v) = s.valg.iter().find(|v| v.id == svar.valg && v.utenfor) {
            let hva = tr!("Du svarte «{svar}». {forklaring} Ekorn kan derfor ikke føre {aar} for deg.", svar = v.tekst, forklaring = v.forklaring, aar);
            let videre = tr!("Dette skjer nå:\n- Svarene dine er lagret, og ingenting er gått tapt.\n- Er svaret riktig, må en regnskapsfører føre {aar}. Gi dem det Ekorn har kommet fram til så langt: ekorn gjennomgang {aar}.\n- Var svaret feil, ta det tilbake og svar på nytt.", aar);
            vv.utenfor = Some(format!("{hva}\n\n{videre}"));
            vv.utenfor_svar = Some(s.id.clone());
            vv.merknader = merknader.vist;
            return Ok(vv);
        }
        let ny = match svar.valg.as_str() {
            "folg" => tak,
            "uendret" => inn.min(tak),
            _ => 0,
        };
        if let Some((neste, _)) = tilstand.utfoer(&Hendelse::UtsattSkattefordel { belop: ny }) {
            tilstand = neste;
        }
        let utfall = if ny == inn {
            tr!("Utsatt skattefordel 31.12: {ny}, som ved inngangen til året.", ny = kr(ny))
        } else if ny < inn {
            tr!("Utsatt skattefordel 31.12: {ny}. Nedgangen, {endring}, er ført som skattekostnad.", ny = kr(ny), endring = kr(inn - ny))
        } else {
            tr!("Utsatt skattefordel 31.12: {ny}. Økningen, {endring}, er trukket fra skattekostnaden.", ny = kr(ny), endring = kr(ny - inn))
        };
        vv.ferdige.push(Ferdig { flagg: None, forklaring: None, id: s.id.clone(), tittel: s.tittel.clone(), utfall, grunn: tr!("Ditt svar, regnet av underskuddet til fremføring."), automatisk: false, linje: None, valgt: Some(svar.valg.clone()), spoersmaal: Some(s.clone()) });
    }

    let overkurs = tilstand.bal.overkurs;
    let fri_ek = tilstand.bal.annen_ek + tilstand.aarsresultat(sum_ubetalt) - tilstand.res.vedtatt;
    let mut belop = valg("belop", &tr!("Ja, styret foreslår utbytte"), &tr!("Avsettes som gjeld per 31.12 og reduserer egenkapitalen i år. Generalforsamlingen vedtar det når den godkjenner årsregnskapet."));
    belop.felt.push(belopsfelt("belop", &tr!("Utbytte for året")));
    if fri_ek <= 0 {
        belop.sperret = Some(match overkurs_ikke_med(overkurs) {
            Some(m) => format!("{} {m}", tr!("Opptjent egenkapital etter årets resultat er {fri}. Det er ikke noe overskudd å dele ut.", fri = kr(fri_ek))),
            None => tr!("Fri egenkapital etter årets resultat er {fri}. Det er ikke noe å dele ut (aksjeloven § 8-1).", fri = kr(fri_ek)),
        });
    }
    // Loven setter en øvre grense for utbyttet. Den sier ikke at pengene finnes.
    let b = &tilstand.bal;
    let ledig = b.bank - b.lev - b.skatt - b.avsatt - sum_ubetalt;
    let resultat = kr(tilstand.aarsresultat(sum_ubetalt));
    let mut hjelp = match overkurs_ikke_med(overkurs) {
        Some(m) => vec![
            tr!("Årsresultatet er {resultat}. Opptjent egenkapital etter årets resultat er {fri}, og Ekorn fører ikke et større utbytte enn det.", resultat, fri = kr(fri_ek)),
            m,
            tr!("Det er en øvre grense, ikke et råd. Selskapet har {bank} i banken, og skal ha nok igjen til å betale regningene sine.", bank = kr(b.bank)),
        ],
        None => vec![
            tr!("Årsresultatet er {resultat}. Fri egenkapital etter årets resultat er {fri}: mer enn det kan ikke deles ut (aksjeloven § 8-1).", resultat, fri = kr(fri_ek)),
            tr!("Det er lovens øvre grense, ikke et råd. Selskapet har {bank} i banken, og skal ha nok igjen til å betale regningene sine.", bank = kr(b.bank)),
        ],
    };
    if b.skattefordel > 0 {
        hjelp.push(tr!("Av egenkapitalen er {fordel} utsatt skattefordel. Den teller med i grensen, men er ikke penger.", fordel = kr(b.skattefordel)));
    }
    if tilstand.res.vedtatt > 0 {
        hjelp.insert(0, tr!("Utbyttet på {belop} som ble vedtatt i {aar}, er alt ført. Dette gjelder et nytt utbytte, som betales i {neste}.", belop = kr(tilstand.res.vedtatt), aar, neste = aar + 1));
    }
    let s = Spoersmaal {
        lov: vec!["asl 8-1".into(), "asl 8-2".into()],
        ..enkelt(
            "utbytte",
            tr!("Utbytte for året"),
            tr!("Foreslår styret utbytte for {aar}?", aar),
            hjelp,
            vec![valg("ingen", &tr!("Nei, ikke noe utbytte for året"), &tr!("Hele resultatet blir stående i selskapet.")), belop],
        )
    };
    let Some(svar) = gyldig(&s, &mut merknader) else { spoer!(s) };
    let avsetning = if svar.valg == "belop" {
        match svar.belop("belop").filter(|b| *b > 0) {
            Some(b) if b <= fri_ek => b,
            Some(b) => {
                let feil = match overkurs_ikke_med(overkurs) {
                    Some(m) => format!("{} {m}", tr!("{belop} er mer enn Ekorn kan føre: opptjent egenkapital etter årets resultat er {fri}. Velg et lavere beløp, eller svar nei.", belop = kr(b), fri = kr(fri_ek))),
                    None => tr!("{belop} har ikke dekning: fri egenkapital etter årets resultat er {fri} (aksjeloven § 8-1). Velg et lavere beløp, eller svar nei.", belop = kr(b), fri = kr(fri_ek)),
                };
                spoer!(Spoersmaal { feil: Some(feil), ..s })
            }
            None => spoer!(Spoersmaal { feil: Some(tr!("Oppgi et beløp over 0, eller svar nei.")), ..s }),
        }
    } else {
        0
    };
    let utfall = if avsetning > 0 { tr!("Avsatt utbytte for året: {belop}. Det betales først når generalforsamlingen har vedtatt det.", belop = kr(avsetning)) } else { tr!("Ikke noe utbytte for året.") };
    vv.ferdige.push(Ferdig { flagg: None, forklaring: None, id: s.id.clone(), tittel: s.tittel.clone(), utfall, grunn: tr!("Ditt svar, kontrollert mot fri egenkapital."), automatisk: false, linje: None, valgt: Some(svar.valg.clone()), spoersmaal: Some(s.clone()) });

    if avsetning > ledig.max(0) {
        merknader.legg(|| tr!("Styret foreslår {belop} i utbytte, men selskapet har {ledig} i banken når regninger, skatt og tidligere utbytte er betalt. Hvordan skal det betales, og er det nok igjen til å drive selskapet? Et utbytte skal bare deles ut når selskapet har forsvarlig egenkapital og likviditet etterpå (aksjeloven § 8-1 fjerde ledd).", belop = kr(avsetning), ledig = kr(ledig.max(0))));
    }

    // Det første året i Ekorn finnes ingen protokoll fra Ekorn: når ble det avsatte utbyttet vedtatt?
    if fjor.is_none() && aapning.avsatt > 0 {
        vv.steg_i_alt += 1;
        let dato = || Felt { id: "vedtaksdato".into(), ledetekst: tr!("Datoen generalforsamlingen vedtok utbyttet"), slag: Feltslag::Dato, valgfritt: false };
        let mut i_aar = valg("i_aar", &tr!("I {aar}, alt på ett møte", aar), &tr!("Hele beløpet går i aksjonærregisteroppgaven for {aar}, betalt eller ikke.", aar));
        i_aar.felt.push(dato());
        let mut noe = valg("noe", &tr!("Noe av det i {aar}, resten før", aar), &tr!("Bare det som ble vedtatt i {aar}, går i oppgaven for {aar}. Resten hører til oppgaven for året det ble vedtatt.", aar));
        noe.felt.push(belopsfelt("belop", &tr!("Hvor mye ble vedtatt i {aar}?", aar)));
        noe.felt.push(dato());
        let s = Spoersmaal {
            lov: vec!["asl 5-5".into(), "asl 8-2".into()],
            ..enkelt(
                "utbytte_aapning",
                tr!("Utbyttet fra før Ekorn"),
                tr!("Selskapet skyldte {belop} i utbytte 01.01.{aar}. Når vedtok generalforsamlingen det?", belop = kr(aapning.avsatt), aar),
                vec![tr!("Datoen står i protokollen fra generalforsamlingen. Aksjonærregisteroppgaven skal ha et utbytte det året det ble vedtatt, også når det betales senere.")],
                vec![
                    i_aar,
                    valg("foer", &tr!("Før {aar}", aar), &tr!("Da hører det til oppgaven for året det ble vedtatt. Se etter at det står i den.")),
                    noe,
                    utenfor("annet", &tr!("Etter {aar}, eller på flere møter i {aar}", aar), &tr!("Det er utenfor det Ekorn fører i dag. Året stopper, og en regnskapsfører må føre det.")),
                ],
            )
        };
        let Some(svar) = gyldig(&s, &mut merknader) else { spoer!(s) };
        if let Some(v) = s.valg.iter().find(|v| v.id == svar.valg && v.utenfor) {
            let hva = tr!("Du svarte «{svar}». {forklaring} Ekorn kan derfor ikke føre {aar} for deg.", svar = v.tekst, forklaring = v.forklaring, aar);
            let videre = tr!("Dette skjer nå:\n- Svarene dine er lagret, og ingenting er gått tapt.\n- Er svaret riktig, må en regnskapsfører føre {aar}. Gi dem det Ekorn har kommet fram til så langt: ekorn gjennomgang {aar}.\n- Var svaret feil, ta det tilbake og svar på nytt.", aar);
            vv.utenfor = Some(format!("{hva}\n\n{videre}"));
            vv.utenfor_svar = Some(s.id.clone());
            vv.merknader = merknader.vist;
            return Ok(vv);
        }
        let betalt: Vec<(&str, i64)> = logg.iter().filter(|(_, _, _, som)| *som == sprak::med(Sprak::Nb, || betegnelse(&Hendelse::UtbetalingAvsetning { belop: 0 }))).map(|(dato, _, belop, _)| (dato.as_str(), belop.abs())).collect();
        let vedtatt = match avsatt_vedtatt(&svar, aar, aapning.avsatt, &betalt, &vv.vedtak) {
            Ok(v) => v,
            Err(feil) => spoer!(Spoersmaal { feil: Some(feil), ..s }),
        };
        let utfall = vedtatt.as_ref().map_or_else(|| svartekst(&s, &svar), |u| tr!("Utbytte på {belop}, vedtatt {dato}.", belop = kr(u.belop), dato = dato_no(&u.dato)));
        vv.avsatt_vedtatt = Some(vedtatt.into_iter().collect());
        vv.ferdige.push(Ferdig { flagg: None, forklaring: None, id: s.id.clone(), tittel: s.tittel.clone(), utfall, grunn: ditt_svar(), automatisk: false, linje: None, valgt: Some(svar.valg.clone()), spoersmaal: Some(s.clone()) });
    }

    // Stilles til slutt, så svarene og bilagskravene i år som alt er ført, er de samme.
    if ubetalt_utbytte > 0 {
        let s = Spoersmaal {
            lov: vec!["sktl 4-3".into(), "asl 8-3".into()],
            ..enkelt(
                "utbytte_forfall",
                tr!("Utbytte som ikke er betalt"),
                tr!("Selskapet har ikke betalt {belop} av et utbytte fra før {aar}. Når skulle det betales?", belop = kr(ubetalt_utbytte), aar),
                vec![tr!("Betalingsdagen står i protokollen fra generalforsamlingen, og kan ikke være senere enn seks måneder etter vedtaket (aksjeloven § 8-3). Den avgjør om utbyttet trekkes fra i formuesverdien av aksjene dine (skatteloven § 4-3). Regnskapet er det samme.")],
                vec![
                    valg("forfalt", &tr!("Senest 31.12.{aar}", aar), &tr!("Utbyttet er forfalt, og trekkes fra som gjeld i formuesverdien.")),
                    valg("senere", &tr!("Etter 31.12.{aar}", aar), &tr!("Utbyttet er ikke forfalt ennå, og trekkes ikke fra i formuesverdien.")),
                    utenfor("laan", &tr!("Det er gjort om til lån fra eierne"), &tr!("Da er det ikke lenger utbytte selskapet skylder, men et lån, og omgjøringen må føres. Det gjør ikke Ekorn ennå.")),
                    utenfor("ikke_vedtatt", &tr!("Generalforsamlingen vedtok det aldri"), &tr!("Da skylder ikke selskapet pengene, og avsetningen må føres tilbake. Det fører ikke Ekorn.")),
                ],
            )
        };
        let Some(svar) = gyldig(&s, &mut merknader) else { spoer!(s) };
        if let Some(v) = s.valg.iter().find(|v| v.id == svar.valg && v.utenfor) {
            let hva = tr!("Du svarte «{svar}». {forklaring} Ekorn kan derfor ikke føre {aar} for deg.", svar = v.tekst, forklaring = v.forklaring, aar);
            let videre = tr!("Dette skjer nå:\n- Svarene dine er lagret, og ingenting er gått tapt.\n- Er svaret riktig, må en regnskapsfører føre {aar}. Gi dem det Ekorn har kommet fram til så langt: ekorn gjennomgang {aar}.\n- Var svaret feil, ta det tilbake og svar på nytt.", aar);
            vv.utenfor = Some(format!("{hva}\n\n{videre}"));
            vv.utenfor_svar = Some(s.id.clone());
            vv.merknader = merknader.vist;
            return Ok(vv);
        }
        if svar.valg == "senere" {
            ikke_forfalt += ubetalt_utbytte;
        }
        vv.ferdige.push(Ferdig { flagg: None, forklaring: None, id: s.id.clone(), tittel: s.tittel.clone(), utfall: svartekst(&s, &svar), grunn: ditt_svar(), automatisk: false, linje: None, valgt: Some(svar.valg.clone()), spoersmaal: Some(s.clone()) });
    }
    let foer = tilstand.clone();
    let Some((slutt, _)) = tilstand.utfoer(&Hendelse::Aarsslutt { ubetalt: sum_ubetalt, avsetning }) else {
        vv.utenfor = Some(tr!(
            "Året kan ikke avsluttes: utbyttet som er vedtatt i året ({utbytte}) gir negativ fri egenkapital per 31.12 ({fri}). Utdelingen kan være ulovlig (aksjeloven §§ 8-1 og 3-7). Avklar med regnskapsfører.",
            utbytte = kr(foer.res.vedtatt),
            fri = kr(overkurs + fri_ek)
        ));
        vv.merknader = merknader.vist;
        return Ok(vv);
    };

    let egenkapital = slutt.egenkapital();
    if egenkapital < 0 {
        merknader.legg(|| tr!("Egenkapitalen er {ek} per 31.12.{aar}. Er egenkapitalen lavere enn forsvarlig, skal styret straks behandle det, innkalle generalforsamlingen innen rimelig tid og foreslå tiltak (aksjeloven § 3-5). Snakk med regnskapsføreren om hva som trengs.", ek = kr(egenkapital), aar));
    }
    // Skatt under 100 kr kreves ikke inn. Det vet ikke Ekorn før skatteoppgjøret er kommet.
    let aarets_skatt = slutt.bal.skatt - foer.bal.skatt;
    if aarets_skatt > 0 && aarets_skatt < 100 * crate::modell::KRONE {
        merknader.legg(|| tr!("Skatten for {aar} er {skatt}. Skatteetaten krever ikke inn krav under 100 kr (skattebetalingsforskriften § 10-4-1). Står det i skatteoppgjøret for {aar} at det ikke er noe å betale, spør veiviseren for {neste} om det, og skatten går da ut av balansen.", aar, skatt = kr(aarets_skatt), neste = aar + 1));
    }
    // En negativ skattekostnad er ikke en feil, men den må forklares.
    if foer.res.ikke_krevd > 0 && foer.res.skatt_fastsatt == 0 {
        let (ikke_krevd, skatt) = (foer.res.ikke_krevd, aarets_skatt.max(0));
        merknader.legg(|| tr!("Skattekostnaden for {aar} er {kostnad}: årets skatt er {skatt}, og {ikke_krevd} i skatt for {fjoraar} som ikke kreves inn, trekkes fra. Derfor kan den bli negativ, og årsresultatet blir like mye høyere.", aar, kostnad = kr(slutt.fjor.skattekostnad), skatt = kr(skatt), ikke_krevd = kr(ikke_krevd), fjoraar = aar - 1));
    }
    // Fjorårets skatt fastsatt annerledes enn avsatt står i årets skattekostnad.
    if foer.res.skatt_fastsatt != 0 {
        let (fastsatt, ikke_krevd, skatt, kostnad) = (foer.res.skatt_fastsatt, foer.res.ikke_krevd, aarets_skatt.max(0), slutt.fjor.skattekostnad);
        merknader.legg(|| {
            if ikke_krevd > 0 {
                tr!("Skattekostnaden for {aar} er {kostnad}: årets skatt er {skatt}. Skatten for {fjoraar} ble fastsatt {fastsatt} lavere enn avsatt, og de siste {ikke_krevd} kreves ikke inn. Begge trekkes fra, så skattekostnaden kan bli negativ, og årsresultatet blir like mye høyere.", aar, kostnad = kr(kostnad), skatt = kr(skatt), fastsatt = kr(-fastsatt), ikke_krevd = kr(ikke_krevd), fjoraar = aar - 1)
            } else if fastsatt > 0 {
                tr!("Skattekostnaden for {aar} er {kostnad}: årets skatt er {skatt}, og skatten for {fjoraar} ble {fastsatt} mer enn avsatt. Det som manglet, er skattekostnad i år, og endrer ikke skattepliktig inntekt.", aar, kostnad = kr(kostnad), skatt = kr(skatt), fastsatt = kr(fastsatt), fjoraar = aar - 1)
            } else {
                tr!("Skattekostnaden for {aar} er {kostnad}: årets skatt er {skatt}, og skatten for {fjoraar} ble {fastsatt} mindre enn avsatt. Det trekkes fra, så skattekostnaden kan bli negativ, og årsresultatet blir like mye høyere.", aar, kostnad = kr(kostnad), skatt = kr(skatt), fastsatt = kr(-fastsatt), fjoraar = aar - 1)
            }
        });
    }
    if foer.res.kildeskatt > 0 {
        let kildeskatt = foer.res.kildeskatt;
        merknader.legg(|| tr!("{kildeskatt} er trukket i kildeskatt i utlandet på årets utbytte. Den står i skattekostnaden, og gir verken fradrag i inntekten eller i norsk skatt (skatteloven § 16-20 første ledd). Har landet trukket mer enn skatteavtalen med Norge tillater, kan det overskytende søkes tilbake derfra. En slik tilbakebetaling fører Ekorn ikke: avklar den med regnskapsfører.", kildeskatt = kr(kildeskatt)));
    }
    let meglerdel = med_megler.then_some(Meglerdel { portefolje: &portefolje, verdier: &markedsverdier, fond: &fond, reversert: reversert_31_12, nedskrevet: nedskrevet_31_12 });
    // Hvor lånene sto i fjorårets regnskap. Uten fjorårets regnskap: som i år.
    let kort_i_fjor = |rad: &str, i_aar: bool| fjor.as_ref().map_or(i_aar, |f| crate::regnskap::er_kortsiktig(&f.balanse, 1, rad));
    let kortsiktig = Kortsiktig { eier: laan_kortsiktig, selskap: selskapslaan_kortsiktig, eier_fjor: kort_i_fjor(LAAN_KORTSIKTIG_RAD, laan_kortsiktig), selskap_fjor: kort_i_fjor(SELSKAPSLAAN_KORTSIKTIG_RAD, selskapslaan_kortsiktig) };
    let md = skriv_md(g, &aapning, &foer, &slutt, &fjortall, &fjor_resultat, &logg, &ubetalte, &etter_svar, &merknader.md, kortsiktig, laansdel, &banklaansdel, ikke_forfalt, &salg, meglerdel.as_ref(), &til_gode, &salgsdel, &utlaansdel, &nedskrivninger, renteoversikt.as_ref());
    // Det ferdige regnskapet må gå gjennom samme kontroll som `ekorn sjekk`.
    let sjekk = spor::sjekk(&md, Some(&g.selskap)).map_err(|e| tr!("Intern feil: regnskapet veiviseren skrev kan ikke leses ({feil}). Ingenting er skrevet.", feil = e))?;
    if !sjekk.avvik.is_empty() {
        return Err(tr!("Intern feil: regnskapet veiviseren skrev går ikke gjennom kontrollen. Ingenting er skrevet. {avvik}", avvik = sjekk.avvik.join(" ")));
    }
    let f = &slutt.fjor;
    vv.noekkeltall = vec![
        (tr!("Årsresultat"), f.aarsresultat),
        (tr!("Skattekostnad"), f.skattekostnad),
        (tr!("Bankinnskudd 31.12"), slutt.bal.bank),
        (tr!("Sum eiendeler"), slutt.eiendeler()),
        (tr!("Egenkapital 31.12"), slutt.egenkapital()),
        (tr!("Avsatt utbytte for året"), f.avsetning),
        (tr!("Underskudd til fremføring neste år"), slutt.fremfoert),
    ];
    vv.regnskap_md = Some(md);
    vv.merknader = merknader.vist;
    Ok(vv)
}

/// Veiviseren som data, for en språkmodell eller et skript som leder brukeren gjennom
/// uten tastaturdialogen. `avvist` er grunnen når det siste svaret ikke kunne brukes.
pub fn til_json(vv: &Veiviser, avvist: Option<&str>) -> serde_json::Value {
    use serde_json::json;
    let aar = vv.aar;
    let felt = |f: &Felt| {
        let (slag, alternativer) = match &f.slag {
            Feltslag::Belop => ("belop_i_kroner", None),
            Feltslag::Tekst => ("tekst", None),
            Feltslag::Dato => ("dato_aaaa-mm-dd", None),
            Feltslag::Valg(a) => ("ett_av", Some(a.iter().map(|(id, tekst)| json!({"id": id, "tekst": tekst})).collect::<Vec<_>>())),
        };
        json!({"id": f.id, "ledetekst": f.ledetekst, "slag": slag, "valgfritt": f.valgfritt, "alternativer": alternativer})
    };
    let neste = vv.neste.as_ref().map(|s| {
        json!({
            "id": s.id, "tittel": s.tittel, "tekst": s.tekst, "hjelp": s.hjelp, "lov": s.lov,
            "valg": s.valg.iter().map(|v| json!({
                "id": v.id, "tekst": v.tekst, "forklaring": v.forklaring, "sperret": v.sperret,
                "utenfor_modellen": v.utenfor, "felt": v.felt.iter().map(felt).collect::<Vec<_>>(),
            })).collect::<Vec<_>>(),
        })
    });
    let (tilstand, slik) = if vv.utenfor.is_some() {
        let slik = match &vv.utenfor_svar {
            Some(id) => tr!("Året kan ikke føres med Ekorn slik det står. Forklar eieren hvorfor, med teksten i «utenfor». Var svaret feil, ta det tilbake med: ekorn foer {aar} --angre {id}. Ellers må regnskapsfører føre året: ekorn gjennomgang {aar} lager det de trenger.", aar, id),
            None => tr!("Året kan ikke føres med Ekorn slik det står. Forklar eieren hvorfor, med teksten i «utenfor». Ellers må regnskapsfører føre året: ekorn gjennomgang {aar} lager det de trenger.", aar),
        };
        ("utenfor_modellen", slik)
    } else if let Some(s) = &vv.neste {
        ("venter_paa_svar", tr!("ekorn foer {aar} --svar {id} <valg-id> [felt=verdi ...]. Still spørsmålet til eieren, og svar aldri på eierens vegne.", aar, id = s.id))
    } else {
        ("klar_til_aa_skrives", tr!("Vis nøkkeltallene til eieren. Når eieren sier ja: ekorn foer {aar} --skriv. Angre et svar med: ekorn foer {aar} --angre <id>.", aar))
    };
    let kroner = |oere: i64| if oere % 100 == 0 { json!(oere / 100) } else { json!(oere as f64 / 100.0) };
    json!({
        "aar": aar,
        "tilstand": tilstand,
        "avvist": avvist,
        "steg": vv.ferdige.len() + usize::from(vv.neste.is_some()),
        "steg_i_alt": vv.steg_i_alt.max(vv.ferdige.len() + usize::from(vv.neste.is_some())),
        "neste": neste,
        "utenfor": vv.utenfor,
        "ferdige": vv.ferdige.iter().map(|f| json!({"id": f.id, "tittel": f.tittel, "utfall": f.utfall, "grunn": f.grunn, "automatisk": f.automatisk, "flagg": f.flagg})).collect::<Vec<_>>(),
        "noekkeltall": if vv.neste.is_none() && vv.utenfor.is_none() { vv.noekkeltall.iter().map(|(n, v)| json!({"navn": n, "kroner": kroner(*v)})).collect::<Vec<_>>() } else { Vec::new() },
        "merknader": vv.merknader,
        "bilag": vv.bilag.iter().enumerate().map(|(i, b)| json!({"nr": i + 1, "gjelder": b.gjelder, "dokument": b.dokument, "hvorfor": b.hvorfor, "paakrevd": b.paakrevd})).collect::<Vec<_>>(),
        "slik_svarer_du": slik,
    })
}

/// Hva stegene i veiviseren er, til innledningen: spørsmålene om fjoråret, ett steg per
/// banklinje og stegene ved årsslutt.
pub fn steg_forklaring(vv: &Veiviser) -> String {
    let (i_alt, n) = (vv.steg_i_alt, vv.banklinjer);
    let (slutt, m) = (ARSSLUTT_STEG + usize::from(vv.laansteg) + usize::from(vv.skattesteg) + usize::from(vv.selskapslaansteg) + usize::from(vv.laanevilkaarsteg) + usize::from(vv.rentebegrensningssteg) + usize::from(vv.banklaansteg) + usize::from(vv.skattefordelsteg) + usize::from(vv.utlaansteg) + usize::from(vv.salgssumsteg) + usize::from(vv.verdifallsteg) + vv.meglersteg, vv.meglerlinjer);
    let fjor = i_alt.saturating_sub(n + m + slutt);
    let deler: Vec<String> = [(vv.skattesteg, tr!("skatteoppgjøret for fjoråret")), (true, tr!("andre bankkontoer")), (true, tr!("det Ekorn ikke fører")), (vv.verdifallsteg, tr!("verdien av aksjene")), (vv.meglersteg > 0, tr!("kontoen hos megleren")), (vv.laansteg, tr!("lånet fra deg")), (vv.selskapslaansteg, tr!("lånet fra selskapet")), (vv.salgssumsteg, tr!("salgssummen selskapet har til gode")), (vv.banklaansteg, tr!("lånet i banken")), (vv.utlaansteg, tr!("lånet til selskapet")), (vv.rentebegrensningssteg, tr!("rentene i konsernet")), (true, tr!("saldoen 31.12")), (true, tr!("ubetalte regninger")), (vv.skattefordelsteg, tr!("utsatt skattefordel"))].into_iter().filter(|(med, _)| *med).map(|(_, del)| del).collect();
    let liste = tr!("{foran} og {siste}", foran = deler.join(", "), siste = tr!("utbytte"));
    let steg = match (fjor, n) {
        (0, n) if m > 0 => tr!("Veiviseren har {i_alt} steg: {n} fra bankeksporten, {m} fra megleren, og {slutt} til slutt ({liste}).", i_alt, n, m, slutt, liste),
        (fjor, n) if m > 0 => tr!("Veiviseren har {i_alt} steg: {fjor} spørsmål om fjoråret, {n} fra bankeksporten, {m} fra megleren, og {slutt} til slutt ({liste}).", i_alt, fjor, n, m, slutt, liste),
        (0, 1) => tr!("Veiviseren har {i_alt} steg: 1 linje i bankeksporten, og {slutt} til slutt ({liste}).", i_alt, slutt, liste),
        (0, n) => tr!("Veiviseren har {i_alt} steg: ett for hver av de {n} linjene i bankeksporten, og {slutt} til slutt ({liste}).", i_alt, n, slutt, liste),
        (fjor, 1) => tr!("Veiviseren har {i_alt} steg: {fjor} spørsmål om fjoråret, 1 linje i bankeksporten, og {slutt} til slutt ({liste}).", i_alt, fjor, slutt, liste),
        (fjor, n) => tr!("Veiviseren har {i_alt} steg: {fjor} spørsmål om fjoråret, ett for hver av de {n} linjene i bankeksporten, og {slutt} til slutt ({liste}).", i_alt, fjor, n, slutt, liste),
    };
    format!("{steg} {}", tr!("Ekorn fører det reglene avgjør (merket ✓), og spør deg om resten."))
}
