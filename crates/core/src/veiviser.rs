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

mod aapning;
mod avslutning;
mod bankfil;
mod banklinjene;
mod bilagskrav;
mod eierposter;
mod hos_megler;
mod laan;
mod loep;
mod regler;
mod renter;
mod sjekklista;
mod skatteoppgjoer;
mod skriv;
mod svar;

pub use bankfil::*;
pub use bilagskrav::Bilagskrav;
pub use svar::*;
use bilagskrav::*;
use loep::*;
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
pub(crate) fn aapning_hint(selskap: &Selskap, a: &crate::modell::Aapning, avvik: i64, fjoraar: i32) -> String {
    let forskjell = kr(avvik.abs());
    let aar = fjoraar + 1;
    if let Some(p) = selskap.eierposter.iter().find(|p| p.kostpris > 0 && p.kostpris == -avvik && p.kjopt_aar.is_none() && p.solgt_aar.is_none()) {
        return tr!("Forskjellen er {forskjell}, like mye som aksjene i {selskap} kostet. Ble de kjøpt i {aar}, skriver du kjopt_aar: {aar} på eierposten i selskap.yaml: da er de ikke med i åpningsbalansen. Eide selskapet dem fra før, mangler pengene de ble kjøpt for på den andre siden.", forskjell, selskap = p.selskap, aar);
    }
    if selskap.stiftelsesaar == Some(aar) {
        return tr!("Forskjellen er {forskjell}. Selskapet er stiftet i {aar}, så åpningsbalansen er balansen fra stiftelsen: bankinnskudd er pengene aksjonærene betalte inn, og aksjekapital og overkursfond er det samme beløpet på den andre siden.", forskjell, aar);
    }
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
    Spoersmaal { id: id.into(), gjelder: String::new(), tittel, tekst, hjelp, lov: Vec::new(), valg, vanlige: 0, feil: None }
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
    let mut loep = Loep::ny(g)?;
    match loep.alle() {
        Ok(()) | Err(Stans::Utenfor) => {}
        Err(Stans::Spoersmaal(s)) => loep.vv.neste = Some(*s),
        Err(Stans::Feil(feil)) => return Err(feil),
    }
    loep.vv.merknader = loep.merknader.vist;
    Ok(loep.vv)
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
