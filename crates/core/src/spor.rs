//! Fra `<år>/regnskap.md` til hendelser, gjennom modellen, og sammenligning av
//! tallene modellen gir med tallene regnskapet oppgir.

use std::collections::BTreeMap;

use yaml_rust2::Yaml;

use crate::megler::Parti;
use crate::modell::{Aapning, Bilag, Hendelse, Kategori, Tilstand};
use crate::regnskap::{balansetall, er_kortsiktig, finn_seksjon, kr, les_tabeller, norm, tall, til_ore, Rader, BALANSELINJER, LAAN_KORTSIKTIG_RAD, SELSKAPSLAAN_KORTSIKTIG_RAD};
use crate::tr;

pub(crate) const RESULTATLINJER: [(&str, &str); 13] = [
    ("andre_driftskostnader", "andre driftskostnader"),
    ("utbytte_fra_datterselskap", "utbytte fra datterselskap"),
    ("utbytte_fra_andre_aksjer", "utbytte fra andre aksjer"),
    ("gevinst_ved_realisasjon_av_aksjer", "gevinst ved realisasjon"),
    ("andre_finansinntekter", "andre finansinntekter"),
    ("renteinntekt_fra_foretak_i_samme_konsern", "renteinntekt fra foretak i samme konsern"),
    ("reversering_av_nedskrivning", "reversering av nedskrivning"),
    (KONSERNRENTE, "rentekostnad til foretak i samme konsern"),
    ("rentekostnader", "rentekostnader"),
    ("tap_ved_realisasjon_av_aksjer", "tap ved realisasjon"),
    ("nedskrivning_av_finansielle_eiendeler", "nedskrivning av finansielle eiendeler"),
    ("skattekostnad", "skattekostnad"),
    ("aarsresultat", "årsresultat"),
];

/// Linjer som finnes i oppstillingen, men ligger utenfor den låste modellen.
const UTENFOR_RESULTAT: [&str; 5] = ["salgsinntekter", "andre driftsinntekter", "lønnskostnader", "avskrivninger", "andre finanskostnader"];
/// Linjen for tilknyttet selskap (rskl. § 6-2 A III nr. 4). Et regnskap uten den har slike
/// eierposter under andre aksjer.
pub const TILKNYTTET_RAD: &str = "investeringer i tilknyttet selskap";
/// Forholdet til låntakeren slik det står i betegnelsene og under «Lån til selskap», og linjen
/// lånet står på i balansen.
pub(crate) const UTLAANSSLAG: [(&str, Kategori, &str); 3] = [
    ("datterselskap", Kategori::Datter, "lån til foretak i samme konsern"),
    ("tilknyttet selskap", Kategori::Tilknyttet, "lån til tilknyttet selskap"),
    ("annet selskap", Kategori::Andre, "andre langsiktige fordringer"),
];
const UTENFOR_BALANSE: [&str; 3] = ["langsiktige fordringer", "skyldige offentlige avgifter", "annen kortsiktig gjeld"];

fn stor_forbokstav(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

fn etikett(felt: &str) -> String {
    match felt {
        "skattepliktig_utbytte" => "Skattepliktig del av utbyttet".into(),
        "skattepliktig_inntekt_foer_fradrag" => "Skattepliktig inntekt før fradrag".into(),
        "anvendt_fremfoert_underskudd" => "Anvendt fremført underskudd".into(),
        "underskudd_til_fremfoering_neste_aar" => "Underskudd til fremføring neste år".into(),
        "skatt_ikke_krevd" => "Avsatt skatt for fjoråret som ikke kreves inn".into(),
        "skatt_fastsatt_endring" => "Skatt for fjoråret fastsatt annerledes enn avsatt".into(),
        "kildeskatt" => "Kildeskatt på utbytte fra utlandet".into(),
        "kostnader_uten_fradrag" => "Driftskostnader uten fradrag".into(),
        "renter_paa_skatt" => "Renter på skatt uten fradrag".into(),
        "renter_paa_tilbakebetalt_skatt" => "Renter på tilbakebetalt skatt, skattefrie".into(),
        "endring_utsatt_skatt" => "Endring i utsatt skattefordel".into(),
        "utbytte_vedtatt_i_aaret" => "Utbytte vedtatt i året (sum)".into(),
        "utbytte_vedtatt_ubetalt" => "Utbytte vedtatt i året, ikke betalt per 31.12".into(),
        "utbytte_utbetalt" => "Utbytte utbetalt i året (sum)".into(),
        _ => RESULTATLINJER.iter().chain(BALANSELINJER.iter()).find(|(k, _)| *k == felt).map(|(_, v)| stor_forbokstav(v)).unwrap_or_else(|| felt.to_string()),
    }
}

/// Hvorfor modellen kan nekte en hendelse (vaktene i `modell.rs` og `tla/Ekorn.tla`), i
/// tilstanden `t` den ble nektet i.
fn hvorfor(t: &Tilstand, h: &Hendelse) -> String {
    match h {
        Hendelse::Aarsslutt { .. } if t.bal.bank < 0 => tr!("Bankinnskuddet er i minus 31.12 ({saldo}). En konto i minus er gjeld til banken (kassekreditt eller overtrekk), og det er utenfor det Ekorn kan føre.", saldo = kr(t.bal.bank)),
        Hendelse::Aarsslutt { .. } if t.bal.skatt_til_gode > 0 => tr!("Året kan ikke avsluttes: selskapet har skatt til gode 31.12 ({til_gode}), og Ekorn fører ikke skatt til gode over årsskiftet. Pengene skal ha kommet tilbake i året («Skatt til gode» i transaksjonsloggen). Kommer de ikke tilbake, fordi beløpet er under 100 kr eller skatten ble fastsatt høyere, står de på raden «For lite (+) / for mye (−) avsatt skatt» under «Skattemessig». Avklar med regnskapsfører.", til_gode = kr(t.bal.skatt_til_gode)),
        Hendelse::Kapitalforhoyelse { .. } => tr!("En kapitalforhøyelse øker alltid aksjekapitalen: hele innbetalingen kan ikke være overkurs."),
        Hendelse::OverkursTilbakebetalt { .. } => tr!("Tilbakebetalingen har ikke dekning i overkursen i sist godkjente balanse (aksjeloven § 8-1): et udekket tap binder like mye av overkursen, og overkursen fra en kapitalforhøyelse i året kan ikke betales tilbake før året er avsluttet."),
        Hendelse::NedbetalingLaan { .. } => tr!("Nedbetalingen er større enn utestående lån fra aksjonær."),
        Hendelse::UtbetalingAvsetning { .. } => tr!("Utbetalingen er større enn utestående avsatt utbytte."),
        Hendelse::UtbytteVedtatt { .. } | Hendelse::UtbytteVedtattUbetalt { .. } => tr!("Utbyttet har ikke dekning i opptjent egenkapital i sist godkjente balanse (aksjeloven § 8-1), medregnet det som alt er vedtatt i år. Utbytte av overkurs fører ikke Ekorn."),
        Hendelse::FordringInnbetalt { .. } => tr!("Innbetalingen er større enn utbyttet selskapet har til gode."),
        Hendelse::SalgssumInnbetalt { .. } => tr!("Innbetalingen er større enn salgssummen selskapet har til gode."),
        Hendelse::UtbytteMottatt { .. } | Hendelse::UtbytteTilGode { .. } => tr!("Eierandelen er ugyldig: den skal være over 0 og høyst 100 %."),
        Hendelse::Salg { .. } | Hendelse::SalgPaaKreditt { .. } | Hendelse::SalgDelvisBetalt { .. } => tr!("Kostprisen som går ut er større enn det som står på balanselinjen. Er aksjene som selges skrevet ned, skal nedskrivningen på dem ut ved salget («Gått ut ved salg» under «Nedskrivning av aksjer»)."),
        Hendelse::SkattBetalt { .. } => tr!("Betalingen er større enn betalbar skatt i balansen."),
        Hendelse::SkattForMye { .. } => tr!("Selskapet har betalbar skatt i balansen, og den gjøres opp først."),
        Hendelse::SkattTilbake { .. } => tr!("Tilbakebetalingen er større enn skatten selskapet har til gode."),
        Hendelse::SkattFastsattHoyere { .. } => tr!("Skatt for fjoråret føres bare som fastsatt høyere når det var avsatt skatt ved inngangen til året, den er gjort opp, og selskapet ikke har skatt til gode."),
        Hendelse::SkattFastsattMotTilGode { .. } => tr!("Skatt for fjoråret føres bare som fastsatt høyere uten en betaling når det var avsatt skatt ved inngangen til året, og det som manglet, ikke er mer enn skatten selskapet har til gode."),
        Hendelse::SkattFastsattTilbake { .. } => tr!("Penger tilbake på fjorårets skatt føres bare når selskapet har betalt mer enn den fastsatte skatten, den fastsatte skatten er over 0, og selskapet ikke har skatt til gode. Kontroller at betalingene av skatten er ført, og står før tilbakebetalingen."),
        Hendelse::SkattFastsattLavere { .. } => tr!("Skatt for fjoråret føres bare som fastsatt lavere når den fastsatte skatten fortsatt er over 0, det som går ut ikke er mer enn betalbar skatt i balansen, og selskapet ikke har skatt til gode."),
        Hendelse::SkattIkkeKrevd { .. } => tr!("Skatt for fjoråret går bare ut fordi den ikke kreves inn når det som er igjen å betale, er under 100 kr (skattebetalingsforskriften § 10-4-1), og da går hele resten ut. Avklar med regnskapsfører."),
        Hendelse::UtsattSkattefordel { .. } => tr!("Utsatt skattefordel 31.12 kan ikke være negativ. Utsatt skatt (gjeld) er utenfor det Ekorn kan føre."),
        Hendelse::LeverandorBetalt { .. } => tr!("Betalingen er større enn leverandørgjelden i balansen."),
        Hendelse::NedbetalingSelskapslaan { .. } => tr!("Nedbetalingen er større enn utestående lån fra selskap."),
        Hendelse::BanklaanBetalt { .. } => tr!("Selskapet har ikke noe lån i banken å betale på."),
        Hendelse::RenterBanklaan { .. } => tr!("Det som er betalt på lånet i banken utover rentene og gebyrene, er avdrag, og avdragene blir større enn lånet. Kontroller tallene mot årsoppgaven fra banken."),
        Hendelse::RenterPaaloept { .. } => tr!("De påløpte rentene kan ikke føres slik: uten lån i banken er ingenting påløpt, og rentekostnaden for året blir ikke negativ. Kontroller tallet mot årsoppgaven fra banken."),
        Hendelse::UtlaanNedbetalt { .. } => tr!("Nedbetalingen er større enn det selskapet har lånt ut på den linjen i balansen."),
        Hendelse::Aarsslutt { .. } => tr!("Året kan ikke avsluttes: utdelingen (avsetning eller utbytte vedtatt i året) har ikke dekning (aksjeloven § 8-1; utbytte av overkurs fører ikke Ekorn), eller netto rentekostnader er over 5 millioner kroner, der rentefradraget kan avskjæres (skatteloven § 6-41), eller det som er betalt på lånet i banken, er ikke fordelt på avdrag og renter («Lån i banken»), eller utsatt skattefordel er større enn 22 % av underskuddet til fremføring neste år («Utsatt skattefordel»). Avklar med regnskapsfører."),
        Hendelse::KildeskattMarked { .. } => tr!("Kildeskatten er større enn årets utbytte fra aksjene hos megleren, eller større enn det som står på kontoen der. Utbyttet skal stå med hele beløpet, før kildeskatten."),
        Hendelse::FraMegler { .. } | Hendelse::KjopMarked { .. } | Hendelse::KostnadMegler { .. } => tr!("Beløpet er større enn det som står på kontoen hos megleren. Kreditt hos megler fører ikke Ekorn."),
        Hendelse::SalgMarked { .. } => tr!("Kostprisen eller nedskrivningen som går ut, er større enn det børsnoterte aksjer står til i balansen."),
        Hendelse::NedskrivningMarked { .. } => tr!("Nedskrivningen er større enn det de børsnoterte aksjene står til i balansen."),
        Hendelse::ReverseringMarked { .. } => tr!("Reverseringen er større enn det som er skrevet ned. Aksjene skrives ikke opp over kostpris (regnskapsloven § 5-2)."),
        Hendelse::NedskrivningEierpost { .. } => tr!("Nedskrivningen er større enn det aksjene står til på balanselinjen."),
        Hendelse::ReverseringEierpost { .. } => tr!("Det som føres tilbake, er større enn det aksjene på balanselinjen er skrevet ned med. Aksjene skrives ikke opp over kostpris (regnskapsloven § 5-3)."),
        _ => tr!("Modellen tillater ikke denne hendelsen her."),
    }
}

// --- selskap.yaml --------------------------------------------------------------

#[derive(Debug, Clone, Default)]
pub struct Eierpost {
    pub selskap: String,
    /// Organisasjonsnummeret, uten mellomrom. Tomt når det ikke står i `selskap.yaml`.
    pub org_nummer: String,
    /// Selskapet er utenlandsk, og hører ikke til den norske delen av konsernet.
    pub utenlandsk: bool,
    /// Hundredels prosent (2500 = 25 %).
    pub eierandel: Option<i64>,
    pub kostpris: i64,
    /// Det aksjene var skrevet ned med i balansen ved inngangen til det første året i Ekorn.
    /// Senere år står nedskrivningen under «Nedskrivning av aksjer» i fjorårets regnskap.
    pub nedskrevet: i64,
    pub datterselskap: Option<bool>,
    /// Året eierposten ble kjøpt, når det er etter åpningsbalansen i `selskap.yaml`.
    /// En slik post er ikke med i åpningsbalansen: kjøpet står i bankeksporten.
    pub kjopt_aar: Option<i32>,
    /// Året hele eierposten ble solgt. Posten blir stående i `selskap.yaml`, fordi
    /// åpningsbalansen bygger på den, men selskapet eier den ikke lenger ved utgangen av året.
    pub solgt_aar: Option<i32>,
}

/// Et salg slik transaksjonsloggen viser det: teksten i banken, balanselinjen og kostprisen.
pub type Salgslinje = (String, Kategori, i64);

impl Eierpost {
    /// Kontroll etter rskl. § 1-3: over 50 %, eller som oppgitt.
    pub fn er_datter(&self) -> Result<bool, String> {
        match (self.datterselskap, self.eierandel) {
            (Some(d), _) => Ok(d),
            (None, Some(a)) if a != 5000 => Ok(a > 5000),
            (None, Some(_)) => Err(tr!("Eierposten «{selskap}»: med nøyaktig 50 % kan Ekorn ikke avgjøre om selskapet er et datterselskap. Har selskapet kontroll (flertallet av stemmene, eller rett til å velge flertallet av styret), skriv datterselskap: true for eierposten i selskap.yaml. Ellers datterselskap: false.", selskap = self.selskap)),
            (None, None) => Err(tr!("Eierposten «{selskap}» mangler eierandelen. Skriv eierandel_prosent for eierposten i selskap.yaml, for eksempel eierandel_prosent: 30.", selskap = self.selskap)),
        }
    }

    /// Linjen i balansen: datterselskap ved kontroll (rskl. § 1-3), ellers tilknyttet selskap
    /// ved betydelig innflytelse, som normalt foreligger ved 20 % av stemmene eller mer
    /// (rskl. § 1-4), ellers andre aksjer. Uten eierandel kan det ikke avgjøres.
    pub fn kategori(&self) -> Result<Kategori, String> {
        if self.er_datter()? {
            return Ok(Kategori::Datter);
        }
        match self.eierandel {
            Some(a) if a >= 2000 => Ok(Kategori::Tilknyttet),
            Some(_) => Ok(Kategori::Andre),
            None => Err(tr!("Eierposten «{selskap}»: Ekorn kan ikke avgjøre om selskapet er et tilknyttet selskap eller andre aksjer uten eierandelen. Skriv eierandel_prosent for eierposten i selskap.yaml.", selskap = self.selskap)),
        }
    }
}

/// Forholdet til et selskap som har lånt selskapet penger, ved utgangen av året.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Laangiverslag {
    /// Et datterselskap: i samme konsern (rskl. § 1-3).
    Datter,
    /// I samme konsern fordi eieren har oppgitt det (`samme_konsern: true`): et søsterselskap
    /// eller morselskapet.
    Konsern,
    /// Et tilknyttet selskap (rskl. § 1-4). Ikke i samme konsern.
    Tilknyttet,
    Andre,
}

impl Laangiverslag {
    pub fn i_konsern(self) -> bool {
        matches!(self, Self::Datter | Self::Konsern)
    }
}

/// En långiver i `selskap.yaml`, med forholdet til selskapet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Laangiver {
    pub navn: String,
    pub slag: Laangiverslag,
    /// Långiveren var et datterselskap til aksjene ble solgt i året. Ved utgangen av året er
    /// den ikke i konsernet, men rentene fram til salget var renter til et konsernselskap.
    pub solgt_i_aaret: bool,
}

/// Et annet selskap i konsernet: navnet og organisasjonsnummeret uten mellomrom. Nummeret er
/// tomt når det ikke står i `selskap.yaml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Konsernselskap {
    pub navn: String,
    pub org_nummer: String,
}

impl Konsernselskap {
    fn fra_yaml(y: &Yaml) -> Option<Self> {
        let navn = tekst(&y["selskap"]).trim().to_string();
        (!navn.is_empty()).then(|| Self { navn, org_nummer: tekst(&y["org_nummer"]).split_whitespace().collect() })
    }

    /// Samme selskap: samme organisasjonsnummer, eller samme navn når et av dem mangler nummer.
    fn er(&self, annet: &Self) -> bool {
        if self.org_nummer.is_empty() || annet.org_nummer.is_empty() { norm(&self.navn) == norm(&annet.navn) } else { self.org_nummer == annet.org_nummer }
    }
}

/// «Rentebegrensning» i regnskap.md: hvem som gir oversikten over rentene i den norske delen
/// av konsernet i skattemeldingen (skatteloven § 6-41).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Renteoversikt {
    /// Et annet selskap i konsernet gir oversikten, og skattemeldingen viser til det.
    Annet(Konsernselskap),
    /// Selskapet gir oversikten selv: selskapene i den norske delen av konsernet, det selv
    /// medregnet, med netto rentekostnader i øre. Netto renteinntekter er negative.
    Selv(Vec<(Konsernselskap, i64)>),
}

/// Overskriften på seksjonen i regnskap.md, og hodet på tabellen når et annet selskap gir
/// oversikten.
pub(crate) const RENTEBEGRENSNING_SEKSJON: &str = "Rentebegrensning";
pub(crate) const OVERSIKTEN_GIS_AV: &str = "Oversikten gis av";

/// Det «Rentebegrensning» i regnskap.md sier. `None` når seksjonen ikke finnes.
fn renteoversikt(rader: &Rader) -> Result<Option<Renteoversikt>, String> {
    let Some((hode, resten)) = rader.split_first() else { return Ok(None) };
    let celle = |rad: &Vec<String>, i: usize| rad.get(i).map(|c| c.replace('*', "").trim().to_string()).unwrap_or_default();
    let selskap = |rad: &Vec<String>| Konsernselskap { navn: celle(rad, 0), org_nummer: celle(rad, 1).split_whitespace().collect() };
    if norm(&celle(hode, 0)) == norm(OVERSIKTEN_GIS_AV) {
        return match resten.first().map(selskap) {
            Some(s) if !s.navn.is_empty() && crate::kjerne::orgnr_ok(&s.org_nummer) => Ok(Some(Renteoversikt::Annet(s))),
            _ => Err(tr!("regnskap.md, «Rentebegrensning»: tabellen «Oversikten gis av» skal ha én rad med navnet og organisasjonsnummeret til selskapet som gir oversikten.")),
        };
    }
    let mut selskaper = Vec::new();
    for rad in resten.iter().filter(|r| norm(&celle(r, 0)) != "sum") {
        let Some(netto) = til_ore(&celle(rad, 2)) else {
            return Err(tr!("regnskap.md, «Rentebegrensning»: raden «{rad}» mangler netto rentekostnader som et tall.", rad = celle(rad, 0)));
        };
        selskaper.push((selskap(rad), netto));
    }
    Ok(Some(Renteoversikt::Selv(selskaper)))
}

/// Holder oversikten i «Rentebegrensning» mot regnskapet: tallet for selskapet selv, som står
/// først, er rentekostnadene som gir fradrag minus renteinntektene i hele kroner, og
/// oversikten gjelder bare når summen er 25 millioner kroner eller lavere (skatteloven § 6-41
/// fjerde ledd).
fn renteoversikt_mot_regnskapet(oversikt: Option<&Renteoversikt>, beregnet: &[(&str, i64)]) -> Vec<String> {
    use crate::modell::{hele_kroner, KRONE};
    let Some(Renteoversikt::Selv(rader)) = oversikt else { return Vec::new() };
    let tall = |felt: &str| hele_kroner(beregnet.iter().find(|(n, _)| *n == felt).map_or(0, |(_, v)| *v));
    // Renter på skatt gir ikke fradrag, og renter på tilbakebetalt skatt er ikke inntekt:
    // ingen av dem er med.
    let egen = tall("rentekostnader") - tall("renter_paa_skatt") + tall("rentekostnad_til_foretak_i_samme_konsern") - (tall("andre_finansinntekter") - tall("renter_paa_tilbakebetalt_skatt")) - tall("renteinntekt_fra_foretak_i_samme_konsern");
    let mut avvik = Vec::new();
    match rader.first() {
        Some((_, oppgitt)) if *oppgitt == egen => {}
        Some((selskap, oppgitt)) => avvik.push(tr!(
            "Rentebegrensning: regnskap.md har {oppgitt} i netto rentekostnader for {selskap}, rentene i resultatet gir {modell}.",
            oppgitt = kr(*oppgitt),
            selskap = selskap.navn.clone(),
            modell = kr(egen)
        )),
        None => avvik.push(tr!("Rentebegrensning: oversikten i regnskap.md mangler raden for selskapet selv.")),
    }
    let sum: i64 = rader.iter().map(|(_, netto)| netto).sum();
    if sum > 25_000_000 * KRONE {
        avvik.push(tr!("Rentebegrensning: netto rentekostnader i den norske delen av konsernet er {sum}, som er over 25 millioner kroner. Da er det ikke nok med en oversikt, og skattemeldingen må ha hele beregningen av rentebegrensningen.", sum = kr(sum)));
    }
    avvik
}

/// Skatteetatens syntetiske testpersoner har 80 lagt til måneden i fødselsnummeret. Ingen
/// virkelig person har et slikt nummer.
fn er_testnummer(fnr: &str) -> bool {
    let sifre: String = fnr.chars().filter(char::is_ascii_digit).collect();
    sifre.len() == 11 && sifre[2..4].parse::<u8>().is_ok_and(|m| (81..=92).contains(&m))
}

/// Det modellen trenger fra `selskap.yaml`. Fødselsnummer tas aldri med her.
#[derive(Debug, Clone, Default)]
pub struct Selskap {
    pub navn: String,
    pub org_nummer: String,
    pub aksjekapital: i64,
    pub stiftelsesaar: Option<i32>,
    pub forretningsadresse: String,
    /// Daglig leder, ellers styreleder.
    pub kontaktperson: String,
    /// Aksjonærene: (navn, org.nr. hvis eieren er et selskap).
    pub eiere: Vec<(String, String)>,
    /// Aksjonærene som står med et syntetisk testnummer. Selve nummeret holdes utenfor.
    pub eiere_med_testnummer: Vec<String>,
    pub kontakt_epost: String,
    /// Antall aksjer hver av `eiere` har.
    pub aksjer: Vec<i64>,
    pub aapning: Aapning,
    /// Felt i `aapningsbalanse` Ekorn ikke kjenner, og derfor ikke har regnet med.
    pub ukjente_aapningsfelt: Vec<String>,
    pub eierposter: Vec<Eierpost>,
    /// Selskapene som har lånt selskapet penger: (navn, org.nr.).
    pub laangivere: Vec<(String, String)>,
    /// `samme_konsern` for hver av `laangivere`, når eieren har oppgitt det. Et søsterselskap
    /// eller morselskapet står ikke blant eierpostene, så Ekorn kan ikke se det selv.
    pub laangivere_samme_konsern: Vec<Option<bool>>,
    /// Selskapene selskapet har lånt penger til: (navn, org.nr.).
    pub laantakere: Vec<(String, String)>,
    /// Andre norske selskaper i konsernet som ikke står andre steder i fila: søsterselskaper,
    /// og datterselskapenes egne datterselskaper.
    pub konsern: Vec<Konsernselskap>,
    /// Det øverste morselskapet i konsernet, når det ikke er eieren selv, men et selskap
    /// lenger opp.
    pub konsernspiss: Option<Konsernselskap>,
    /// Årene noen andre sender inn, og som eieren bare fører for å sammenligne. De kan ikke
    /// sendes fra Ekorn.
    pub bare_sammenligning: Vec<i32>,
    /// Børsnoterte aksjer hos megler ved inngangen til det første året i Ekorn: partiene, og
    /// det hvert verdipapir er skrevet ned med.
    pub boers: Vec<Parti>,
    pub boers_nedskrevet: Vec<(String, i64)>,
    /// Kapitalforhøyelsene i årene Ekorn fører, eldste først. `aksjekapital` og `aksjer` over er
    /// slik de var før den første av dem.
    pub kapitalendringer: Vec<Kapitalendring>,
    /// Innbetalt overkurs som er betalt tilbake til aksjonærene i årene Ekorn fører, eldste først.
    pub tilbakebetalinger: Vec<Tilbakebetaling>,
}

/// Innbetalt overkurs som generalforsamlingen har vedtatt å betale tilbake til aksjonærene.
/// Selskapsrettslig er det en utdeling etter reglene om utbytte (aksjeloven §§ 3-6 og 8-1),
/// skatterettslig er det ikke utbytte (skatteloven § 10-11 andre ledd).
#[derive(Debug, Clone, PartialEq)]
pub struct Tilbakebetaling {
    /// Datoen generalforsamlingen vedtok tilbakebetalingen (ÅÅÅÅ-MM-DD).
    pub vedtatt: String,
    /// Det som betales tilbake i alt, i øre.
    pub belop: i64,
}

impl Tilbakebetaling {
    pub fn aar(&self) -> i32 {
        self.vedtatt[..4].parse().unwrap_or(0)
    }
}

/// En kapitalforhøyelse med nye aksjer, betalt i penger av aksjonærene (aksjeloven kapittel 10).
#[derive(Debug, Clone, PartialEq)]
pub struct Kapitalendring {
    /// Datoen generalforsamlingen vedtok forhøyelsen (ÅÅÅÅ-MM-DD).
    pub vedtatt: String,
    /// Datoen forhøyelsen ble registrert i Foretaksregisteret. Aksjekapitalen er forhøyet fra da
    /// (aksjeloven § 10-10).
    pub registrert: String,
    /// Økningen i aksjekapitalen, i øre.
    pub aksjekapital: i64,
    /// Det som er betalt utover aksjenes pålydende, i øre.
    pub overkurs: i64,
    /// Nye aksjer til hver aksjonær, i samme rekkefølge som `Selskap::eiere`.
    pub nye_aksjer: Vec<i64>,
}

impl Kapitalendring {
    pub fn aar(&self) -> i32 {
        self.registrert[..4].parse().unwrap_or(0)
    }
}

/// `kapitalendringer` i selskap.yaml: kapitalforhøyelser med nye aksjer, og innbetalt overkurs
/// som er betalt tilbake. Aksjene skal ha samme pålydende som de som finnes fra før, og tegnes
/// av aksjonærene i fila.
fn les_kapitalendringer(rot: &Yaml, aksjekapital: i64, eiere: &[(String, String)], aksjer: &[i64]) -> Result<(Vec<Kapitalendring>, Vec<Tilbakebetaling>), String> {
    let dato = |y: &Yaml, felt: &str, nr: usize| {
        let d = tekst(y);
        chrono::NaiveDate::parse_from_str(d.trim(), "%Y-%m-%d").map(|_| d.trim().to_string()).map_err(|_| tr!("selskap.yaml: kapitalendring {nr} mangler «{felt}», eller datoen kan ikke leses. Skriv den som ÅÅÅÅ-MM-DD, for eksempel 2026-05-12.", nr, felt))
    };
    let mut ut: Vec<Kapitalendring> = Vec::new();
    let mut tilbake: Vec<Tilbakebetaling> = Vec::new();
    for (i, k) in rot["kapitalendringer"].as_vec().map(Vec::as_slice).unwrap_or_default().iter().enumerate() {
        let nr = i + 1;
        let slag = tekst(&k["type"]);
        if slag == "overkurs_tilbakebetalt" {
            let vedtatt = dato(&k["vedtatt"], "vedtatt", nr)?;
            let belop = hundredeler(&k["belop"]).filter(|v| *v != i64::MAX).unwrap_or(0);
            if belop > crate::regnskap::MAKS_ORE {
                return Err(for_stort_beloep());
            }
            if belop <= 0 {
                return Err(tr!("selskap.yaml: kapitalendring {nr} mangler «belop»: det generalforsamlingen vedtok å betale tilbake av overkursen, i alt.", nr));
            }
            if tilbake.last().is_some_and(|forrige| forrige.vedtatt > vedtatt) {
                return Err(tr!("selskap.yaml: tilbakebetalingene av overkurs skal stå i den rekkefølgen de ble vedtatt, eldste først."));
            }
            tilbake.push(Tilbakebetaling { vedtatt, belop });
            continue;
        }
        if slag != "nye_aksjer" {
            return Err(tr!("selskap.yaml: kapitalendring {nr} har typen «{slag}». Ekorn fører «nye_aksjer», en kapitalforhøyelse med nye aksjer betalt i penger av aksjonærene, og «overkurs_tilbakebetalt», innbetalt overkurs som betales tilbake til aksjonærene. Andre kapitalendringer må en regnskapsfører føre.", nr, slag));
        }
        let (vedtatt, registrert) = (dato(&k["vedtatt"], "vedtatt", nr)?, dato(&k["registrert"], "registrert", nr)?);
        if registrert < vedtatt {
            return Err(tr!("selskap.yaml: kapitalendring {nr} er registrert {registrert}, før den ble vedtatt {vedtatt}.", nr, registrert = crate::veiviser::dato_no(&registrert), vedtatt = crate::veiviser::dato_no(&vedtatt)));
        }
        let ore = |y: &Yaml| hundredeler(y).filter(|v| *v != i64::MAX).unwrap_or(0);
        let (okning, overkurs) = (ore(&k["aksjekapital"]), ore(&k["overkurs"]));
        if okning.max(overkurs) > crate::regnskap::MAKS_ORE {
            return Err(for_stort_beloep());
        }
        if okning <= 0 {
            return Err(tr!("selskap.yaml: kapitalendring {nr} mangler «aksjekapital»: beløpet aksjekapitalen er forhøyet med.", nr));
        }
        if overkurs < 0 {
            return Err(tr!("selskap.yaml: kapitalendring {nr} har negativ overkurs. Skriv det som er betalt utover aksjenes pålydende, eller ta feltet bort.", nr));
        }
        let mut nye = vec![0; eiere.len()];
        for n in k["nye_aksjer"].as_vec().map(Vec::as_slice).unwrap_or_default() {
            let navn = tekst(&n["aksjonaer"]);
            let Some(hvem) = eiere.iter().position(|(e, _)| norm(e) == norm(&navn)) else {
                return Err(tr!("selskap.yaml: kapitalendring {nr} gir nye aksjer til «{navn}», som ikke står under aksjonaerer. Ekorn fører bare en kapitalforhøyelse der aksjonærene i fila tegner de nye aksjene.", nr, navn));
            };
            let antall = n["antall"].as_i64().unwrap_or(0);
            if antall <= 0 {
                return Err(tr!("selskap.yaml: kapitalendring {nr} mangler «antall» nye aksjer til {navn}.", nr, navn));
            }
            nye[hvem] += antall;
        }
        // Pålydende er aksjekapitalen delt på aksjene, før forhøyelsen og for de nye aksjene.
        let foer_kapital = aksjekapital + ut.iter().map(|e| e.aksjekapital).sum::<i64>();
        let foer_aksjer = aksjer.iter().sum::<i64>() + ut.iter().flat_map(|e| &e.nye_aksjer).sum::<i64>();
        let nye_i_alt: i64 = nye.iter().sum();
        if nye_i_alt == 0 {
            return Err(tr!("selskap.yaml: kapitalendring {nr} mangler «nye_aksjer»: hvor mange nye aksjer hver aksjonær har tegnet.", nr));
        }
        if aksjer.len() != eiere.len() || foer_aksjer <= 0 || okning as i128 * foer_aksjer as i128 != foer_kapital as i128 * nye_i_alt as i128 {
            return Err(tr!("selskap.yaml: kapitalendring {nr} gir {nye} nye aksjer for {okning} i aksjekapital, men aksjene selskapet har fra før, har et annet pålydende ({foer_kapital} på {foer_aksjer} aksjer). Ekorn fører bare nye aksjer med samme pålydende. Er pålydende endret, må en regnskapsfører føre det.", nr, nye = nye_i_alt, okning = crate::regnskap::kr(okning), foer_kapital = crate::regnskap::kr(foer_kapital), foer_aksjer));
        }
        if ut.last().is_some_and(|forrige| forrige.registrert > registrert) {
            return Err(tr!("selskap.yaml: kapitalendringene skal stå i den rekkefølgen de ble registrert, eldste først."));
        }
        ut.push(Kapitalendring { vedtatt, registrert, aksjekapital: okning, overkurs, nye_aksjer: nye });
    }
    // Det aksjonærene har betalt inn i overkurs, er taket for det som kan betales tilbake som
    // innbetalt kapital (skatteloven § 10-11 andre ledd). Resten av en utdeling er utbytte.
    let mut innbetalt = rot["selskap"]["innbetalt_overkurs"].as_i64().unwrap_or(0).saturating_mul(100);
    let mut forrige_aar = i32::MIN;
    for t in &tilbake {
        let aar = t.aar();
        if aar == forrige_aar {
            return Err(tr!("selskap.yaml har flere tilbakebetalinger av overkurs vedtatt i {aar}. Ekorn fører én i året. En regnskapsfører må føre {aar}.", aar));
        }
        if ut.iter().any(|k| k.aar() == aar) {
            return Err(tr!("selskap.yaml har både en kapitalforhøyelse og en tilbakebetaling av overkurs i {aar}. Ekorn fører ikke begge i samme år. En regnskapsfører må føre {aar}.", aar));
        }
        innbetalt += ut.iter().filter(|k| k.aar() > forrige_aar && k.aar() < aar).map(|k| k.overkurs).sum::<i64>();
        if t.belop > innbetalt {
            return Err(tr!("selskap.yaml: tilbakebetalingen som ble vedtatt {vedtatt}, er på {belop}, men aksjonærene har betalt inn {innbetalt} i overkurs (innbetalt_overkurs under selskap, og overkursen i kapitalforhøyelsene). Det som går utover det aksjonærene har betalt inn, er ikke tilbakebetaling av innbetalt kapital, men utbytte (skatteloven § 10-11 andre ledd). Rett beløpet, eller innbetalt_overkurs hvis det mangler.", vedtatt = crate::veiviser::dato_no(&t.vedtatt), belop = kr(t.belop), innbetalt = kr(innbetalt)));
        }
        innbetalt -= t.belop;
        forrige_aar = aar;
    }
    Ok((ut, tilbake))
}

/// `bare_sammenligning`: ett år eller en liste. Et merke som ikke kan leses, er en feil: ble det
/// oversett, kunne året blitt sendt inn to ganger.
fn sammenligningsaar(y: &Yaml) -> Result<Vec<i32>, String> {
    let feil = || tr!("bare_sammenligning i selskap.yaml skal være årstall, for eksempel [2026].");
    match y {
        Yaml::BadValue | Yaml::Null => Ok(Vec::new()),
        Yaml::Array(v) => v.iter().map(|a| aarstall(a).ok_or_else(feil)).collect(),
        ett => aarstall(ett).map(|a| vec![a]).ok_or_else(feil),
    }
}

impl Selskap {
    /// Långiverne og forholdet til hver av dem ved utgangen av `aar`. Forholdet følger
    /// eierposten med samme navn, slik det gjør for låntakerne: over 50 % er et datterselskap,
    /// og 20 % eller mer et tilknyttet selskap. `samme_konsern` på långiveren går foran.
    pub fn laangiverforhold(&self, aar: i32) -> Result<Vec<Laangiver>, String> {
        let mut ut = Vec::new();
        for (i, (navn, _)) in self.laangivere.iter().enumerate() {
            let poster: Vec<&Eierpost> = self.eierposter.iter().filter(|p| norm(&p.selskap) == norm(navn)).collect();
            let eid = poster.iter().find(|p| p.solgt_aar.is_none_or(|s| s > aar) && p.kjopt_aar.is_none_or(|k| k <= aar));
            let eierforhold = match eid {
                Some(p) => p.kategori()?,
                None => Kategori::Andre,
            };
            let slag = match (self.laangivere_samme_konsern.get(i).copied().flatten(), eierforhold) {
                (Some(false), Kategori::Datter) => Laangiverslag::Andre,
                (_, Kategori::Datter) => Laangiverslag::Datter,
                (Some(true), _) => Laangiverslag::Konsern,
                (_, Kategori::Tilknyttet) => Laangiverslag::Tilknyttet,
                (_, Kategori::Andre) => Laangiverslag::Andre,
            };
            let mut solgt_i_aaret = false;
            for p in poster.iter().filter(|p| p.solgt_aar == Some(aar)) {
                solgt_i_aaret |= !slag.i_konsern() && p.er_datter()?;
            }
            ut.push(Laangiver { navn: navn.clone(), slag, solgt_i_aaret });
        }
        Ok(ut)
    }

    /// Lånet fra selskap er gjeld til foretak i samme konsern: alle långiverne er i konsernet.
    /// Lånene fra flere selskaper føres samlet, så er bare noen av dem i konsernet, kan gjelden
    /// ikke skilles, og alt føres som gjeld til andre.
    pub fn laan_fra_konsern(&self, aar: i32) -> Result<bool, String> {
        let forhold = self.laangiverforhold(aar)?;
        Ok(!forhold.is_empty() && forhold.iter().all(|l| l.slag.i_konsern()))
    }

    /// Långiverne som er i samme konsern som selskapet ved utgangen av `aar`.
    pub fn laangivere_i_konsern(&self, aar: i32) -> Result<Vec<Konsernselskap>, String> {
        Ok(self.laangiverforhold(aar)?.iter().zip(&self.laangivere).filter(|(l, _)| l.slag.i_konsern()).map(|(l, (_, org))| Konsernselskap { navn: l.navn.clone(), org_nummer: org.split_whitespace().collect() }).collect())
    }

    /// Låntakerne som er datterselskap ved utgangen av `aar`: rentene fra dem er renteinntekt
    /// fra foretak i samme konsern.
    pub fn laantakere_i_konsern(&self, aar: i32) -> Result<Vec<Konsernselskap>, String> {
        let mut ut = Vec::new();
        for (navn, org) in &self.laantakere {
            let eid = self.eierposter.iter().find(|p| norm(&p.selskap) == norm(navn) && p.solgt_aar.is_none() && p.kjopt_aar.is_none_or(|k| k <= aar));
            if let Some(p) = eid {
                if p.er_datter()? {
                    ut.push(Konsernselskap { navn: navn.clone(), org_nummer: org.split_whitespace().collect() });
                }
            }
        }
        Ok(ut)
    }

    /// Eieren som er et selskap med over halvparten av aksjene på datoen (ÅÅÅÅ-MM-DD).
    fn majoritetseier(&self, dato: &str) -> Option<Konsernselskap> {
        let aksjer = self.aksjer_ved(dato);
        let i_alt: i64 = aksjer.iter().sum();
        let siffer = |org: &str| org.chars().filter(char::is_ascii_digit).collect::<String>();
        self.eiere.iter().zip(&aksjer).find(|((_, org), n)| siffer(org).len() == 9 && 2 * **n > i_alt).map(|((navn, org), _)| Konsernselskap { navn: navn.clone(), org_nummer: siffer(org) })
    }

    /// Det øverste morselskapet på datoen, slik skattemeldingen skal ha det: `konsernspiss` i
    /// selskap.yaml når eieren har skrevet den, ellers eieren som er et selskap med over
    /// halvparten av aksjene. `None` når selskapet ikke har noe morselskap.
    pub fn morselskap_ved(&self, dato: &str) -> Option<Konsernselskap> {
        let eier = self.majoritetseier(dato)?;
        Some(self.konsernspiss.clone().unwrap_or(eier))
    }

    /// Selskapet er «selskap i konsern» etter regelen om rentebegrensning i `aar`: ved
    /// utgangen av året før var det med i et konsernregnskap, eller kunne ha vært det
    /// (skatteloven § 6-41 femte ledd). Ekorn ser det av et datterselskap selskapet eide ved
    /// inngangen til året, og av en eier som er et selskap med over halvparten av aksjene.
    /// For et selskap stiftet i året gjelder stiftelsen, som er det åpningsbalansen viser.
    pub fn i_konsern_ved_inngangen(&self, aar: i32) -> Result<bool, String> {
        Ok(!self.konsern_ved_inngangen(aar)?.is_empty())
    }

    /// Selskapene som gjør selskapet til «selskap i konsern» i `aar`: datterselskapene det
    /// eide ved inngangen til året, og eieren som er et selskap med over halvparten av aksjene.
    pub fn konsern_ved_inngangen(&self, aar: i32) -> Result<Vec<String>, String> {
        let mut navn = Vec::new();
        for p in &self.eierposter {
            if p.kjopt_aar.is_none_or(|k| k < aar) && p.solgt_aar.is_none_or(|s| s >= aar) && p.er_datter()? {
                navn.push(p.selskap.clone());
            }
        }
        navn.extend(self.majoritetseier(&format!("{}-12-31", aar - 1)).map(|k| k.navn));
        Ok(navn)
    }

    /// Selskapene eieren har oppgitt at selskapet er i konsern med, uten at selskap.yaml sier
    /// når forholdet oppsto: långivere merket `samme_konsern`, og selskapene under `konsern`.
    pub fn oppgitt_konsern(&self, aar: i32) -> Result<Vec<String>, String> {
        let mut navn: Vec<String> = self.laangiverforhold(aar)?.iter().filter(|l| l.slag == Laangiverslag::Konsern).map(|l| l.navn.clone()).collect();
        navn.extend(self.konsern.iter().map(|k| k.navn.clone()));
        Ok(navn)
    }

    /// De andre norske selskapene i konsernet ved utgangen av `aar`, slik selskap.yaml viser
    /// dem: datterselskapene selskapet eier 31.12, långivere i samme konsern, morselskapet og
    /// selskapene under `konsern`. Et selskap uten organisasjonsnummer er med, med tomt nummer.
    pub fn norsk_konsern(&self, aar: i32) -> Result<Vec<Konsernselskap>, String> {
        let mut alle: Vec<Konsernselskap> = Vec::new();
        for p in &self.eierposter {
            if !p.utenlandsk && p.kjopt_aar.is_none_or(|k| k <= aar) && p.solgt_aar.is_none_or(|s| s > aar) && p.er_datter()? {
                alle.push(Konsernselskap { navn: p.selskap.clone(), org_nummer: p.org_nummer.clone() });
            }
        }
        // En långiver som er et datterselskap, står alt over. Her kommer søsterselskap og morselskap.
        for (i, l) in self.laangiverforhold(aar)?.iter().enumerate().filter(|(_, l)| l.slag == Laangiverslag::Konsern) {
            alle.push(Konsernselskap { navn: l.navn.clone(), org_nummer: self.laangivere[i].1.split_whitespace().collect() });
        }
        alle.extend(self.majoritetseier(&format!("{aar}-12-31")));
        alle.extend(self.konsern.iter().cloned());
        let mut ut: Vec<Konsernselskap> = Vec::new();
        for k in alle {
            if !ut.iter().any(|u| u.er(&k)) {
                ut.push(k);
            }
        }
        Ok(ut)
    }

    /// Sier fra om felt i `aapningsbalanse` som ikke er regnet med, når balansen ikke går opp.
    pub fn ukjente_felt(&self) -> Option<String> {
        let ukjente = &self.ukjente_aapningsfelt;
        (!ukjente.is_empty()).then(|| tr!("Ekorn kjenner ikke {felt} under aapningsbalanse i selskap.yaml, og har ikke regnet det med. Feltene heter {kjente}.", felt = ukjente.iter().map(|f| format!("«{f}»")).collect::<Vec<_>>().join(", "), kjente = AAPNINGSFELT.join(", ")))
    }

    /// Eierpostene selskapet eide på et tidspunkt i året, med nummeret i `eierposter`.
    pub fn eid_i(&self, aar: i32) -> impl Iterator<Item = (usize, &Eierpost)> {
        self.eierposter.iter().enumerate().filter(move |(_, p)| p.kjopt_aar.is_none_or(|k| k <= aar) && p.solgt_aar.is_none_or(|s| s >= aar))
    }

    /// Eierposten hvert salg gjelder: den teksten i banken navngir. Navngir den ingen, er det den
    /// eneste med den kostprisen, ellers den eneste på balanselinjen. `None` når det ikke kan
    /// avgjøres.
    pub fn solgte(&self, aar: i32, salg: &[Salgslinje]) -> Vec<Option<usize>> {
        let mut igjen: BTreeMap<usize, i64> = self.eid_i(aar).map(|(i, p)| (i, p.kostpris)).collect();
        let den_eneste = |v: Vec<usize>| if let [i] = v[..] { Some(i) } else { None };
        salg.iter()
            .map(|(tekst, kategori, kost)| {
                let tekst = norm(tekst);
                let mulige: Vec<usize> = igjen.iter().filter(|(i, rest)| *rest >= kost && self.eierposter[**i].kategori().ok() == Some(*kategori)).map(|(i, _)| *i).collect();
                let blant = |vilkaar: &dyn Fn(usize) -> bool| den_eneste(mulige.iter().copied().filter(|i| vilkaar(*i)).collect());
                let navngitt = |i: usize| !self.eierposter[i].selskap.trim().is_empty() && tekst.contains(&norm(&self.eierposter[i].selskap));
                let valgt = if igjen.keys().any(|i| navngitt(*i)) { blant(&navngitt) } else { blant(&|i| igjen[&i] == *kost).or_else(|| blant(&|_| true)) };
                if let Some(rest) = valgt.and_then(|i| igjen.get_mut(&i)) {
                    *rest -= kost;
                }
                valgt
            })
            .collect()
    }

    /// Eierpostene selskapet eier 31.12, med kostprisen som er igjen etter salgene i året.
    pub fn eierposter_31_12(&self, aar: i32, salg: &[Salgslinje]) -> Vec<(&Eierpost, i64)> {
        let solgte = self.solgte(aar, salg);
        self.eid_i(aar)
            .filter(|(_, p)| p.solgt_aar != Some(aar))
            .map(|(i, p)| (p, p.kostpris - solgte.iter().zip(salg).filter(|(s, _)| **s == Some(i)).map(|(_, (_, _, kost))| kost).sum::<i64>()))
            .filter(|(p, rest)| *rest > 0 || p.kostpris == 0)
            .collect()
    }

    /// Kapitalforhøyelsen som ble registrert i året. Ekorn fører én i året.
    pub fn kapitalendring_i(&self, aar: i32) -> Result<Option<&Kapitalendring>, String> {
        let mut i_aaret = self.kapitalendringer.iter().filter(|k| k.aar() == aar);
        let foerste = i_aaret.next();
        if i_aaret.next().is_some() {
            return Err(tr!("selskap.yaml har flere kapitalforhøyelser registrert i {aar}. Ekorn fører én kapitalforhøyelse i året. En regnskapsfører må føre {aar}.", aar));
        }
        Ok(foerste)
    }

    /// Tilbakebetalingen av overkurs som ble vedtatt i året. Ekorn fører én i året.
    pub fn tilbakebetaling_i(&self, aar: i32) -> Option<&Tilbakebetaling> {
        self.tilbakebetalinger.iter().find(|t| t.aar() == aar)
    }

    /// `aar` er det første året i Ekorn. En kapitalforhøyelse registrert før det står alt i
    /// åpningsbalansen, og kan ikke også stå i lista: da ville den blitt regnet to ganger. Det
    /// samme gjelder overkurs som er betalt tilbake før det.
    pub fn uten_kapitalendring_foer(&self, aar: i32) -> Result<(), String> {
        if let Some(t) = self.tilbakebetalinger.iter().find(|t| t.aar() < aar) {
            return Err(tr!("selskap.yaml har en tilbakebetaling av overkurs som ble vedtatt {vedtatt}, før {aar}, som er det første året du fører i Ekorn. Åpningsbalansen har den alt med. Skriv overkursfond og innbetalt_overkurs slik de var ved inngangen til {aar}, og ta tilbakebetalingen ut av kapitalendringer.", vedtatt = crate::veiviser::dato_no(&t.vedtatt), aar));
        }
        match self.kapitalendringer.iter().find(|k| k.aar() < aar) {
            None => Ok(()),
            Some(k) => Err(tr!("selskap.yaml har en kapitalforhøyelse som ble registrert {registrert}, før {aar}, som er det første året du fører i Ekorn. Åpningsbalansen har den alt med. Skriv aksjekapitalen og aksjene øverst i fila slik de var ved inngangen til {aar}, og ta forhøyelsen ut av kapitalendringer.", registrert = crate::veiviser::dato_no(&k.registrert), aar)),
        }
    }

    /// Aksjekapitalen slik den var registrert på datoen (ÅÅÅÅ-MM-DD), i øre.
    pub fn aksjekapital_ved(&self, dato: &str) -> i64 {
        self.aksjekapital + self.kapitalendringer.iter().filter(|k| k.registrert.as_str() <= dato).map(|k| k.aksjekapital).sum::<i64>()
    }

    /// Aksjene hver av `eiere` hadde på datoen (ÅÅÅÅ-MM-DD).
    pub fn aksjer_ved(&self, dato: &str) -> Vec<i64> {
        let mut aksjer = self.aksjer.clone();
        for k in self.kapitalendringer.iter().filter(|k| k.registrert.as_str() <= dato) {
            for (a, nye) in aksjer.iter_mut().zip(&k.nye_aksjer) {
                *a += nye;
            }
        }
        aksjer
    }

    /// Åpningsbalansen for det første året som føres i Ekorn. Eierposter kjøpt i året
    /// eller senere regnes ikke med: de kommer inn når kjøpet føres. Poster kjøpt
    /// tidligere sto i balansen ved inngangen til året, med mindre de også var solgt.
    pub fn aapning_for(&self, aar: i32) -> Aapning {
        let mut a = self.aapning.clone();
        let solgt = |p: &&Eierpost| p.solgt_aar.is_some_and(|s| s < aar);
        for p in self.eierposter.iter().filter(|p| p.kjopt_aar.is_none()).filter(solgt) {
            if let Ok(k) = p.kategori() {
                *a.eierpost(k) -= p.kostpris;
                *a.nedskrevet(k) -= p.nedskrevet;
            }
        }
        for p in self.eierposter.iter().filter(|p| p.kjopt_aar.is_some_and(|k| k < aar) && !solgt(p)) {
            if let Ok(k) = p.kategori() {
                *a.eierpost(k) += p.kostpris;
            }
        }
        a
    }
}

/// Et tall i YAML som hundredeler (kroner -> øre, prosent -> hundredels prosent). Avkortes som i Python-utgaven.
/// Et tall som er for stort til å regnes med, blir `i64::MAX`, og [`Selskap::les`] sier fra.
fn hundredeler(y: &Yaml) -> Option<i64> {
    let ganger_hundre = |hele: i128, des: i128| i64::try_from(hele.saturating_mul(100).saturating_add(des)).unwrap_or(i64::MAX);
    let tekst = match y {
        Yaml::Integer(i) => return Some(ganger_hundre(i128::from(*i), 0)),
        Yaml::Real(s) | Yaml::String(s) => s.trim().to_string(),
        _ => return None,
    };
    let (negativ, t) = match tekst.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, tekst.as_str()),
    };
    let (hele, des) = t.split_once('.').unwrap_or((t, ""));
    if hele.is_empty() && des.is_empty() || !hele.bytes().chain(des.bytes()).all(|b| b.is_ascii_digit()) {
        return None;
    }
    let des: String = des.chars().chain("00".chars()).take(2).collect();
    let v = ganger_hundre(if hele.is_empty() { 0 } else { hele.parse().unwrap_or(i128::MAX) }, des.parse().ok()?);
    Some(if negativ { -v } else { v })
}

fn tekst(y: &Yaml) -> String {
    match y {
        Yaml::String(s) | Yaml::Real(s) => s.clone(),
        Yaml::Integer(i) => i.to_string(),
        _ => String::new(),
    }
}

fn aarstall(y: &Yaml) -> Option<i32> {
    y.as_i64().and_then(|a| i32::try_from(a).ok())
}

fn for_stort_beloep() -> String {
    tr!("selskap.yaml har et beløp som er større enn Ekorn regner med (13 sifre i kroner). Kontroller fila.")
}

/// Et tall i selskap.yaml som ikke kan leses, ville blitt 0 uten et ord: «45 000», «45000 kr»,
/// «45000,50». «45.000» ville blitt 45. `None` når tallet er greit eller ikke er fylt inn.
fn uleselig_tall(y: &Yaml, belop: bool) -> Option<String> {
    let t = match y {
        Yaml::Integer(_) | Yaml::Null | Yaml::BadValue => return None,
        Yaml::Real(s) | Yaml::String(s) => s.trim(),
        _ => return Some("…".into()),
    };
    let uten_fortegn = t.strip_prefix('-').unwrap_or(t);
    let (hele, des) = uten_fortegn.split_once('.').unwrap_or((uten_fortegn, ""));
    let siffer = |d: &str| d.bytes().all(|b| b.is_ascii_digit());
    let ok = t.is_empty() || (!hele.is_empty() && siffer(hele) && siffer(des) && !(t.contains('.') && des.is_empty()) && !(belop && des.len() > 2));
    (!ok).then(|| t.to_string())
}

/// Feltene i `aapningsbalanse`.
const AAPNINGSFELT: [&str; 17] = ["bankinnskudd", "innskudd_hos_megler", "utbytte_til_gode", "salgssum_til_gode", "laan_til_foretak_i_samme_konsern", "laan_til_tilknyttet_selskap", "andre_langsiktige_fordringer", "utsatt_skattefordel", "overkursfond", "annen_egenkapital", "laan_fra_aksjonaer", "andre_langsiktige_laan", "gjeld_til_kredittinstitusjoner", "paaloepte_renter", "leverandoergjeld", "betalbar_skatt", "avsatt_utbytte"];

/// Tallene i selskap.yaml som ikke kan leses, med navnet på feltet.
fn tallfeil(rot: &Yaml) -> Vec<String> {
    let mut feil = Vec::new();
    let mut sjekk = |felt: String, y: &Yaml, belop: bool| {
        if let Some(skrevet) = uleselig_tall(y, belop) {
            feil.push(if belop {
                tr!("{felt} er skrevet «{skrevet}», og kan ikke leses som et beløp. Skriv kroner med bare siffer, for eksempel 85000. Øre skrives med punktum: 85000.50.", felt, skrevet)
            } else {
                tr!("{felt} er skrevet «{skrevet}», og kan ikke leses som en prosent. Skriv bare tallet, for eksempel 40 eller 33.3.", felt, skrevet)
            });
        }
    };
    sjekk("selskap.aksjekapital".into(), &rot["selskap"]["aksjekapital"], true);
    sjekk("selskap.innbetalt_overkurs".into(), &rot["selskap"]["innbetalt_overkurs"], true);
    for felt in AAPNINGSFELT {
        sjekk(format!("aapningsbalanse.{felt}"), &rot["aapningsbalanse"][felt], true);
    }
    for (i, p) in rot["eierposter"].as_vec().map(Vec::as_slice).unwrap_or_default().iter().enumerate() {
        let navn = Some(tekst(&p["selskap"])).filter(|n| !n.trim().is_empty()).unwrap_or_else(|| (i + 1).to_string());
        sjekk(format!("eierposter ({navn}): kostpris"), &p["kostpris"], true);
        sjekk(format!("eierposter ({navn}): eierandel_prosent"), &p["eierandel_prosent"], false);
    }
    feil
}

/// Linja YAML-leseren stoppet på, når den sier det («… at byte 458 line 11 column 13»).
fn linje_i_yamlfeil(e: &str) -> Option<&str> {
    let rest = e.rsplit_once(" line ")?.1;
    let slutt = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
    Some(&rest[..slutt]).filter(|l| !l.is_empty())
}

impl Selskap {
    pub fn les(yaml: &str) -> Result<Self, String> {
        let dok = crate::yaml::last(yaml).map_err(|e| match linje_i_yamlfeil(&e) {
            Some(linje) => tr!("selskap.yaml kan ikke leses: noe er galt ved linje {linje}. Se på innrykket (mellomrom, ikke tabulator, og like langt inn som linjene rundt) og at linja har formen navn: verdi. ({e})", linje, e),
            None => tr!("selskap.yaml kan ikke leses: {e}", e),
        })?;
        let Some(rot) = dok.first() else { return Ok(Self::default()) };
        let tallfeil = tallfeil(rot);
        if !tallfeil.is_empty() {
            return Err(tr!("selskap.yaml må rettes:\n  - {feil}", feil = tallfeil.join("\n  - ")));
        }
        let (s, a) = (&rot["selskap"], &rot["aapningsbalanse"]);
        let for_stort = std::cell::Cell::new(false);
        let tall = |y: &Yaml| {
            let v = hundredeler(y);
            for_stort.set(for_stort.get() || v.is_some_and(|v| v.unsigned_abs() > crate::regnskap::MAKS_ORE.unsigned_abs()));
            v
        };
        let kr = |y: &Yaml| tall(y).unwrap_or(0);
        let eierposter: Vec<Eierpost> = rot["eierposter"]
            .as_vec()
            .map(|v| v.iter().map(|p| Eierpost { selskap: tekst(&p["selskap"]), org_nummer: tekst(&p["org_nummer"]).split_whitespace().collect(), utenlandsk: p["utenlandsk"].as_bool().unwrap_or(false), eierandel: tall(&p["eierandel_prosent"]), kostpris: kr(&p["kostpris"]), nedskrevet: kr(&p["nedskrevet"]), datterselskap: p["datterselskap"].as_bool(), kjopt_aar: aarstall(&p["kjopt_aar"]), solgt_aar: aarstall(&p["solgt_aar"]) }).collect())
            .unwrap_or_default();
        if for_stort.get() {
            return Err(for_stort_beloep());
        }
        let (mut boers, mut boers_nedskrevet): (Vec<Parti>, Vec<(String, i64)>) = (Vec::new(), Vec::new());
        for p in rot["boersnoterte_aksjer"].as_vec().into_iter().flatten() {
            let isin = tekst(&p["isin"]);
            let dato = crate::veiviser::iso_dato(&tekst(&p["kjopt"])).ok_or_else(|| tr!("selskap.yaml: «kjopt» for {isin} under boersnoterte_aksjer er ikke en dato. Skriv den som ÅÅÅÅ-MM-DD.", isin = isin.clone()))?;
            boers.push(Parti { isin: isin.clone(), navn: tekst(&p["navn"]), dato, antall: crate::megler::les_antall(&tekst(&p["antall"])).unwrap_or(0), kost: kr(&p["kostpris"]) });
            let ned = kr(&p["nedskrevet"]);
            match boers_nedskrevet.iter_mut().find(|(i, _)| *i == isin) {
                Some(x) => x.1 += ned,
                None if ned != 0 => boers_nedskrevet.push((isin, ned)),
                None => {}
            }
        }
        let portefolje = crate::megler::Portefolje::ny(boers.clone(), boers_nedskrevet.clone()).map_err(|e| format!("selskap.yaml, boersnoterte_aksjer: {e}"))?;
        // Aksjer som var skrevet ned før det første året i Ekorn: kostprisen og nedskrivningen.
        for p in eierposter.iter().filter(|p| p.nedskrevet != 0) {
            if p.nedskrevet < 0 || p.nedskrevet > p.kostpris {
                return Err(tr!("selskap.yaml: «nedskrevet» for aksjene i {selskap} er {ned}, men kostprisen er {kost}. Aksjer kan være skrevet ned med fra 0 til kostprisen.", selskap = p.selskap, ned = crate::regnskap::kr(p.nedskrevet), kost = crate::regnskap::kr(p.kostpris)));
            }
            if p.kjopt_aar.is_some() {
                return Err(tr!("selskap.yaml: aksjene i {selskap} har både kjopt_aar og «nedskrevet». «nedskrevet» er det aksjene var skrevet ned med før det første året i Ekorn. Aksjer kjøpt i et år Ekorn fører, skrives ned når du svarer på spørsmålet om verdien ved slutten av året.", selskap = p.selskap));
            }
        }
        let mut aapning = Aapning::default();
        for p in eierposter.iter().filter(|p| p.kjopt_aar.is_none()) {
            // Uavklart kategori stopper først når åpningsbalansen faktisk må bygges herfra.
            if let Ok(k) = p.kategori() {
                *aapning.eierpost(k) += p.kostpris;
                *aapning.nedskrevet(k) += p.nedskrevet;
            }
        }
        let (datter, tilknyttet, andre) = (aapning.datter, aapning.tilknyttet, aapning.andre);
        let (ned_datter, ned_tilknyttet, ned_andre) = (aapning.ned_datter, aapning.ned_tilknyttet, aapning.ned_andre);
        let aksjekapital = kr(&s["aksjekapital"]);
        let selskap = Self {
            navn: tekst(&s["navn"]),
            // «927 000 342» er samme nummer som 927000342.
            org_nummer: tekst(&s["org_nummer"]).split_whitespace().collect(),
            aksjekapital,
            stiftelsesaar: aarstall(&s["stiftelsesaar"]),
            forretningsadresse: tekst(&s["forretningsadresse"]),
            kontaktperson: [tekst(&s["daglig_leder"]), tekst(&s["styreleder"])].into_iter().find(|t| !t.trim().is_empty()).unwrap_or_default(),
            eiere_med_testnummer: rot["aksjonaerer"].as_vec().map(|v| v.iter().filter(|e| er_testnummer(&tekst(&e["fodselsnummer"]))).map(|e| tekst(&e["navn"])).collect()).unwrap_or_default(),
            kontakt_epost: tekst(&s["kontakt_epost"]),
            aksjer: rot["aksjonaerer"].as_vec().map(|v| v.iter().filter(|e| !tekst(&e["navn"]).is_empty()).map(|e| e["antall_aksjer"].as_i64().unwrap_or(0)).collect()).unwrap_or_default(),
            eiere: rot["aksjonaerer"].as_vec().map(|v| v.iter().map(|e| (tekst(&e["navn"]), tekst(&e["org_nummer"]))).filter(|(n, _)| !n.is_empty()).collect()).unwrap_or_default(),
            aapning: Aapning { bank: kr(&a["bankinnskudd"]), megler: kr(&a["innskudd_hos_megler"]), fordring: kr(&a["utbytte_til_gode"]), salgssum: kr(&a["salgssum_til_gode"]), utlaan_datter: kr(&a["laan_til_foretak_i_samme_konsern"]), utlaan_tilknyttet: kr(&a["laan_til_tilknyttet_selskap"]), utlaan_andre: kr(&a["andre_langsiktige_fordringer"]), skattefordel: kr(&a["utsatt_skattefordel"]), marked: portefolje.kost(), marked_ned: portefolje.nedskrevet(), datter, tilknyttet, andre, ned_datter, ned_tilknyttet, ned_andre, aksjekapital, overkurs: kr(&a["overkursfond"]), annen_ek: kr(&a["annen_egenkapital"]), laan: kr(&a["laan_fra_aksjonaer"]), andre_laan: kr(&a["andre_langsiktige_laan"]), banklaan: kr(&a["gjeld_til_kredittinstitusjoner"]), paalopt: kr(&a["paaloepte_renter"]), lev: kr(&a["leverandoergjeld"]), skatt: kr(&a["betalbar_skatt"]), avsatt: kr(&a["avsatt_utbytte"]), fremfoert: 0 },
            ukjente_aapningsfelt: a.as_hash().map(|h| h.keys().map(tekst).filter(|k| !AAPNINGSFELT.contains(&k.as_str())).collect()).unwrap_or_default(),
            eierposter,
            laangivere: rot["laangivere"].as_vec().map(|v| v.iter().map(|l| (tekst(&l["selskap"]), tekst(&l["org_nummer"]))).filter(|(n, _)| !n.trim().is_empty()).collect()).unwrap_or_default(),
            laangivere_samme_konsern: rot["laangivere"].as_vec().map(|v| v.iter().filter(|l| !tekst(&l["selskap"]).trim().is_empty()).map(|l| l["samme_konsern"].as_bool()).collect()).unwrap_or_default(),
            laantakere: rot["laantakere"].as_vec().map(|v| v.iter().map(|l| (tekst(&l["selskap"]), tekst(&l["org_nummer"]))).filter(|(n, _)| !n.trim().is_empty()).collect()).unwrap_or_default(),
            konsern: rot["konsern"].as_vec().map(|v| v.iter().filter_map(Konsernselskap::fra_yaml).collect()).unwrap_or_default(),
            konsernspiss: Konsernselskap::fra_yaml(&rot["konsernspiss"]),
            bare_sammenligning: sammenligningsaar(&rot["bare_sammenligning"])?,
            boers,
            boers_nedskrevet,
            kapitalendringer: Vec::new(),
            tilbakebetalinger: Vec::new(),
        };
        let (kapitalendringer, tilbakebetalinger) = les_kapitalendringer(rot, selskap.aksjekapital, &selskap.eiere, &selskap.aksjer)?;
        // I stiftelsesåret finnes det ikke noe godkjent årsregnskap å dele ut på grunnlag av.
        if let Some(t) = tilbakebetalinger.iter().find(|t| Some(t.aar()) == selskap.stiftelsesaar) {
            return Err(tr!(
                "selskap.yaml har en tilbakebetaling av overkurs som ble vedtatt {vedtatt}, samme år som selskapet ble stiftet. Da har selskapet ikke noe godkjent årsregnskap å dele ut på grunnlag av (aksjeloven § 8-1), og en utdeling på grunnlag av en mellombalanse (§ 8-2 a) fører ikke Ekorn. En regnskapsfører må føre {aar}.",
                vedtatt = crate::veiviser::dato_no(&t.vedtatt),
                aar = t.aar()
            ));
        }
        let selskap = Selskap { kapitalendringer, tilbakebetalinger, ..selskap };
        if for_stort.get() { Err(for_stort_beloep()) } else { Ok(selskap) }
    }
}

// --- regnskap.md ---------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct Regnskap {
    pub aar: i32,
    pub navn: String,
    pub resultat: Rader,
    pub balanse: Rader,
    pub skatt: Rader,
    pub utbytte: Rader,
    pub ubetalte: Rader,
    /// «Lån fra selskap»: renter lagt til lånet står her, ikke i banken.
    pub selskapslaan: Rader,
    /// Seksjonen heter «Lån fra selskap i samme konsern»: långiveren er i konsernet, så rentene
    /// er rentekostnad til foretak i samme konsern, og gjelden er gjeld til konsernselskap.
    pub selskapslaan_konsern: bool,
    /// «Rentebegrensning»: hvem som gir oversikten over rentene i den norske delen av konsernet.
    pub rentebegrensning: Rader,
    /// «Lån i banken»: rentene og gebyrene banken har belastet, og de påløpte rentene, står
    /// her, ikke i banken.
    pub banklaan: Rader,
    /// «Utsatt skattefordel»: det fordelen sto med 01.01 og står med 31.12. Endringen er
    /// skattekostnad, og står ikke i banken.
    pub skattefordel: Rader,
    /// «Fordringer»: utbytte eierposter har vedtatt og ikke betalt, salgssum for solgte aksjer
    /// som ikke er betalt, og det som er betalt inn.
    pub fordringer: Rader,
    /// «Lån til selskap»: det selskapet har lånt ut, per forhold til låntakeren.
    pub utlaan: Rader,
    /// «Nedskrivning av aksjer»: det aksjene i hvert selskap er skrevet ned med.
    pub nedskrivninger: Rader,
    pub logg: Rader,
    /// «Børsnoterte aksjer»: kostpris og nedskrivning 01.01 og 31.12, og årets verdsetting.
    pub boers: Rader,
    /// «Beholdning 31.12»: én rad per verdipapir.
    pub beholdning: Rader,
    /// «Partier 31.12»: én rad per kjøp som står igjen. Neste år starter herfra.
    pub partier: Rader,
}

/// Én rad under «Nedskrivning av aksjer»: aksjene i ett selskap, linjen de står på i balansen,
/// og det de er skrevet ned med fra kostpris (regnskapsloven § 5-3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Nedskrivningsrad {
    pub selskap: String,
    pub kategori: Kategori,
    /// Nedskrevet 01.01.
    pub inn: i64,
    /// Skrevet ned i året.
    pub ned: i64,
    /// Ført tilbake i året.
    pub tilbake: i64,
    /// Gått ut i året fordi aksjene er solgt.
    pub salg: i64,
    /// Nedskrevet 31.12.
    pub ut: i64,
}

/// Linjen i balansen, slik den står i parentes etter navnet: «(andre aksjer)».
fn linje_i_parentes(tekst: &str) -> Option<(&str, Kategori)> {
    let i = tekst.rfind('(')?;
    let k = norm(&tekst[i..]);
    let kategori = if k.contains("datterselskap") {
        Kategori::Datter
    } else if k.contains("tilknyttet selskap") {
        Kategori::Tilknyttet
    } else if k.contains("andre aksjer") {
        Kategori::Andre
    } else {
        return None;
    };
    Some((tekst[..i].trim(), kategori))
}

/// Radene under «Nedskrivning av aksjer», én per selskap. Overskriften og summen er ikke med.
pub fn nedskrivningsrader(r: &Regnskap) -> Result<Vec<Nedskrivningsrad>, String> {
    let mut ut = Vec::new();
    for rad in &r.nedskrivninger {
        let navn = rad.first().map(|c| c.replace('*', "")).unwrap_or_default();
        if norm(&navn) == "sum" || rad.get(1).is_none_or(|c| til_ore(c).is_none()) {
            continue;
        }
        let Some((selskap, kategori)) = linje_i_parentes(&navn) else {
            return Err(tr!("«{rad}» under «Nedskrivning av aksjer» mangler linjen aksjene står på. Skriv den slik: Navnet AS (andre aksjer).", rad = navn.trim()));
        };
        let tall: Vec<i64> = (1..=5).filter_map(|i| rad.get(i).and_then(|c| til_ore(c))).collect();
        let [inn, ned, tilbake, salg, ved_slutt] = tall[..] else {
            return Err(tr!("«{rad}» under «Nedskrivning av aksjer» skal ha fem beløp: nedskrevet 01.01, nedskrevet i året, ført tilbake i året, gått ut ved salg og nedskrevet 31.12.", rad = navn.trim()));
        };
        if [inn, ned, tilbake, salg, ved_slutt].iter().any(|v| *v < 0) || inn + ned - tilbake - salg != ved_slutt {
            return Err(tr!("«{rad}» under «Nedskrivning av aksjer» går ikke opp: {inn} 01.01, pluss {ned} skrevet ned, minus {tilbake} ført tilbake og {salg} gått ut ved salg, er ikke {ved_slutt}.", rad = navn.trim(), inn = kr(inn), ned = kr(ned), tilbake = kr(tilbake), salg = kr(salg), ved_slutt = kr(ved_slutt)));
        }
        ut.push(Nedskrivningsrad { selskap: selskap.to_string(), kategori, inn, ned, tilbake, salg, ut: ved_slutt });
    }
    Ok(ut)
}

/// «Børsnoterte aksjer» i regnskap.md skal henge sammen med seg selv og med balansen: partiene
/// gir kostprisen, og hvert verdipapir står til det laveste av kostpris og markedsverdi.
fn megleravvik(r: &Regnskap) -> Vec<String> {
    if r.boers.is_empty() {
        return Vec::new();
    }
    let rad = |navn: &str| tall(&r.boers, 1, navn).unwrap_or(0);
    let ulik = |hva: &str, oppgitt: i64, kilde: String, gir: i64| (oppgitt != gir).then(|| tr!("«{hva}» under «Børsnoterte aksjer» er {oppgitt}, men {kilde} gir {gir}.", hva, oppgitt = kr(oppgitt), kilde, gir = kr(gir)));
    let tabellen = |navn: &str| tr!("tabellen «{navn}»", navn);
    let (kost, ned) = (rad("kostpris 31.12"), rad("nedskrevet 31.12"));
    let mut avvik: Vec<String> = Vec::new();
    let bokfoert = tall(&r.balanse, 1, "markedsbaserte aksjer").unwrap_or(0);
    if kost - ned != bokfoert {
        avvik.push(tr!("«Kostpris 31.12» minus «Nedskrevet 31.12» under «Børsnoterte aksjer» er {oppgitt}, men «Markedsbaserte aksjer» i balansen er {bokfoert}.", oppgitt = kr(kost - ned), bokfoert = kr(bokfoert)));
    }
    let hos_megler = tall(&r.balanse, 1, "innskudd hos megler").unwrap_or(0);
    if rad("innskudd hos megler 31.12") != hos_megler {
        avvik.push(tr!("«Innskudd hos megler 31.12» under «Børsnoterte aksjer» er {oppgitt}, men «Innskudd hos megler» i balansen er {bokfoert}.", oppgitt = kr(rad("innskudd hos megler 31.12")), bokfoert = kr(hos_megler)));
    }
    let (partier, nedskrevet) = match beholdning(r) {
        Ok(b) => b,
        Err(feil) => {
            avvik.push(feil);
            return avvik;
        }
    };
    avvik.extend(ulik("Kostpris 31.12", kost, tabellen("Partier 31.12"), partier.iter().map(|p| p.kost).sum()));
    avvik.extend(ulik("Nedskrevet 31.12", ned, tabellen("Beholdning 31.12"), nedskrevet.iter().map(|(_, n)| n).sum()));
    let mut i_beholdningen = 0;
    for rad in r.beholdning.iter().filter(|rad| rad.first().is_some_and(|c| crate::megler::gyldig_isin(c))) {
        let isin = &rad[0];
        let celle = |kol: usize| rad.get(kol).and_then(|c| til_ore(c)).unwrap_or(0);
        let (antall, kostpris, verdi, nedskrevet) = (rad.get(2).and_then(|c| crate::megler::les_antall(c)).unwrap_or(0), celle(3), celle(4), celle(5));
        let egne = || partier.iter().filter(|p| p.isin == *isin);
        i_beholdningen += kostpris;
        if antall != egne().map(|p| p.antall).sum::<i64>() || kostpris != egne().map(|p| p.kost).sum::<i64>() {
            avvik.push(tr!("{isin}: antall og kostpris under «Beholdning 31.12» stemmer ikke med «Partier 31.12».", isin));
        }
        if nedskrevet != (kostpris - verdi).max(0) {
            avvik.push(tr!("{isin} står ikke til det laveste av kostpris ({kost}) og markedsverdi ({verdi}): nedskrevet er {ned}.", isin, kost = kr(kostpris), verdi = kr(verdi), ned = kr(nedskrevet)));
        }
    }
    avvik.extend(ulik("Kostpris 31.12", kost, tabellen("Beholdning 31.12"), i_beholdningen));
    avvik
}

/// Nedskrivningen 31.12 mot eierpostene i selskap.yaml: aksjer som etter selskap.yaml ikke
/// eies 31.12, kan ikke stå som skrevet ned. Da er nedskrivningen på aksjer som er solgt,
/// blitt stående. Kostprisen i selskap.yaml brukes ikke: den rettes etter et delsalg.
fn nedskrivning_mot_eierposter(r: &Regnskap, selskap: &Selskap) -> Result<Vec<String>, String> {
    let eies = |p: &Eierpost| p.kjopt_aar.is_none_or(|k| k <= r.aar) && p.solgt_aar.is_none_or(|s| s > r.aar);
    let mut avvik = Vec::new();
    for rad in nedskrivningsrader(r)?.iter().filter(|rad| rad.ut != 0) {
        let mut poster = selskap.eierposter.iter().filter(|p| norm(&p.selskap) == norm(&rad.selskap)).peekable();
        if poster.peek().is_some() && !poster.any(eies) {
            avvik.push(tr!("Aksjene i {selskap} er skrevet ned med {ned} 31.12 under «Nedskrivning av aksjer», men etter selskap.yaml er de solgt. Nedskrivningen på aksjer som er solgt, skal ut ved salget.", selskap = rad.selskap, ned = kr(rad.ut)));
        }
    }
    Ok(avvik)
}

/// Om en av radene har et tall ulikt null, i år eller i sammenligningstallene.
fn har_tall(tabell: &Rader, rader: &[&str]) -> bool {
    rader.iter().any(|rad| [1, 2].iter().any(|kol| tall(tabell, *kol, rad).is_some_and(|v| v != 0)))
}

/// Om regnskapet har noe på en konto hos megler, i år eller i sammenligningstallene.
pub fn har_megler(r: &Regnskap) -> bool {
    !r.boers.is_empty() || har_tall(&r.balanse, &["markedsbaserte aksjer", "innskudd hos megler"])
}

/// Om regnskapet har en nedskrivning av aksjer, eller en som er ført tilbake, i år eller i
/// sammenligningstallene: børsnoterte aksjer eller aksjer i andre selskaper.
pub fn har_nedskrivning(r: &Regnskap) -> bool {
    har_tall(&r.resultat, &["nedskrivning av finansielle eiendeler", "reversering av nedskrivning"])
}

/// Tallene til noten om gjelden (regnskapsloven § 7-40 andre ledd), fra «Lån i banken»: det som
/// forfaller mer enn fem år etter regnskapsårets slutt, det som er sikret med pant, og den
/// balanseførte verdien av de pantsatte eiendelene. `None` uten lån i banken 31.12.
pub fn gjeldsnote(r: &Regnskap) -> Option<[i64; 3]> {
    tall(&r.banklaan, 1, "lån i banken 31.12").filter(|restgjeld| *restgjeld != 0)?;
    Some(["forfaller mer enn fem år etter 31.12", "sikret med pant i selskapets eiendeler", "balanseført verdi av pantsatte eiendeler"].map(|rad| tall(&r.banklaan, 1, rad).unwrap_or(0)))
}

/// Markedsverdien 31.12 av de børsnoterte aksjene, summert over «Beholdning 31.12».
pub fn markedsverdi_boers(r: &Regnskap) -> Result<i64, String> {
    let mut sum = 0;
    for rad in r.beholdning.iter().filter(|rad| rad.first().is_some_and(|c| crate::megler::gyldig_isin(c))) {
        sum += rad.get(4).and_then(|c| til_ore(c)).filter(|v| *v >= 0).ok_or_else(|| tr!("raden for {isin} under «{tabell}» kan ikke leses.", isin = rad[0], tabell = "Beholdning 31.12"))?;
    }
    Ok(sum)
}

/// Beholdningen hos megleren 31.12, slik regnskap.md har den: partiene, og det hvert
/// verdipapir er skrevet ned med.
pub fn beholdning(r: &Regnskap) -> Result<(Vec<Parti>, Vec<(String, i64)>), String> {
    let isin = |rad: &Vec<String>| rad.first().filter(|c| crate::megler::gyldig_isin(c)).cloned();
    let uleselig = |isin: &str, tabell: &str| tr!("raden for {isin} under «{tabell}» kan ikke leses.", isin, tabell);
    let mut partier = Vec::new();
    for rad in &r.partier {
        let Some(isin) = isin(rad) else { continue };
        let les = || Some(Parti { isin: isin.clone(), navn: rad.get(1)?.clone(), dato: rad.get(2).filter(|d| er_dato(d))?.clone(), antall: crate::megler::les_antall(rad.get(3)?)?, kost: til_ore(rad.get(4)?)? });
        partier.push(les().ok_or_else(|| uleselig(&isin, "Partier 31.12"))?);
    }
    let mut nedskrevet = Vec::new();
    for rad in &r.beholdning {
        let Some(isin) = isin(rad) else { continue };
        let ned = rad.get(5).and_then(|c| til_ore(c)).ok_or_else(|| uleselig(&isin, "Beholdning 31.12"))?;
        if ned != 0 {
            nedskrevet.push((isin, ned));
        }
    }
    Ok((partier, nedskrevet))
}

pub fn les_regnskap(tekst: &str) -> Result<Regnskap, String> {
    let hode = tekst.lines().find_map(|l| {
        let rest = l.strip_prefix('#')?;
        if !rest.starts_with(char::is_whitespace) {
            return None;
        }
        let rest = rest.trim_start().strip_prefix("Regnskap")?;
        if !rest.starts_with(char::is_whitespace) {
            return None;
        }
        let rest = rest.trim_start();
        let aar: i32 = rest.get(..4).filter(|a| a.bytes().all(|b| b.is_ascii_digit()))?.parse().ok()?;
        let navn = rest[4..].trim_start();
        Some((aar, navn.strip_prefix(',').unwrap_or(navn).trim().to_string()))
    });
    let Some((aar, navn)) = hode else { return Err(tr!("regnskap.md mangler overskriften «# Regnskap <år>, <selskapsnavn>».")) };
    let tab = les_tabeller(tekst);
    let resultat = finn_seksjon(&tab, "resultatregnskap");
    let mut balanse = finn_seksjon(&tab, "eiendeler");
    balanse.extend(finn_seksjon(&tab, "egenkapital og gjeld"));
    if resultat.is_empty() || balanse.is_empty() {
        return Err(tr!("regnskap.md mangler tabellene for resultatregnskap eller balanse."));
    }
    Ok(Regnskap { aar, navn, resultat, balanse, skatt: finn_seksjon(&tab, "skattemessig"), utbytte: finn_seksjon(&tab, "utbytte"), ubetalte: finn_seksjon(&tab, "ubetalte regninger"), selskapslaan: finn_seksjon(&tab, "lån fra selskap"), selskapslaan_konsern: tab.iter().any(|(n, _)| n.starts_with(&norm(KONSERNLAAN_SEKSJON))), rentebegrensning: finn_seksjon(&tab, &norm(RENTEBEGRENSNING_SEKSJON)), banklaan: finn_seksjon(&tab, "lån i banken"), skattefordel: finn_seksjon(&tab, "utsatt skattefordel"), fordringer: finn_seksjon(&tab, "fordringer"), utlaan: finn_seksjon(&tab, "lån til selskap"), nedskrivninger: finn_seksjon(&tab, "nedskrivning av aksjer"), logg: finn_seksjon(&tab, "transaksjonslogg"), boers: finn_seksjon(&tab, "børsnoterte aksjer"), beholdning: finn_seksjon(&tab, "beholdning 31.12"), partier: finn_seksjon(&tab, "partier 31.12") })
}

/// Åpningsbalansen 01.01: fjorårskolonnen i regnskap.md hvis den har tall, ellers selskap.yaml.
pub fn aapningsbalanse(r: &Regnskap, selskap: Option<&Selskap>) -> Result<(Aapning, Vec<String>), String> {
    let mut merknader = Vec::new();
    let fjor = |p: &str| tall(&r.balanse, 2, p);
    let mut aap = match (fjor("bankinnskudd"), fjor("aksjekapital")) {
        (Some(bank), Some(aksjekapital)) => {
            if let Some(navn) = UTENFOR_BALANSE.iter().find(|n| fjor(n).is_some_and(|v| v != 0)) {
                return Err(tr!("Åpningsbalansen har «{linje}» ulik 0. Det er utenfor det Ekorn kan føre.", linje = navn));
            }
            let f = |p: &str| fjor(p).unwrap_or(0);
            // Utbytte til gode og salgssum til gode står på samme linje i balansen. Delingen
            // står under «Fordringer».
            let salgssum = tall(&r.fordringer, 1, "salgssum til gode 01.01").unwrap_or(0);
            if salgssum < 0 || salgssum > f("kortsiktige fordringer") {
                return Err(tr!("«Salgssum til gode 01.01» under Fordringer er {salgssum}, men «Kortsiktige fordringer» i åpningsbalansen er {linje}.", salgssum = kr(salgssum), linje = kr(f("kortsiktige fordringer"))));
            }
            // Linjene for aksjer viser kostprisen minus nedskrivningen. Nedskrivningen 01.01
            // står under «Nedskrivning av aksjer», og kostprisen er summen av de to.
            let mut ned = Aapning::default();
            for rad in nedskrivningsrader(r)? {
                *ned.nedskrevet(rad.kategori) += rad.inn;
            }
            Aapning { ned_datter: ned.ned_datter, ned_tilknyttet: ned.ned_tilknyttet, ned_andre: ned.ned_andre, bank, megler: f("innskudd hos megler"), fordring: f("kortsiktige fordringer") - salgssum, salgssum, utlaan_datter: f("lån til foretak i samme konsern"), utlaan_tilknyttet: f("lån til tilknyttet selskap"), utlaan_andre: f("andre langsiktige fordringer"), skattefordel: f("utsatt skattefordel"), marked: tall(&r.boers, 1, "kostpris 01.01").unwrap_or(0), marked_ned: tall(&r.boers, 1, "nedskrevet 01.01").unwrap_or(0), datter: f("aksjer i datterselskap") + ned.ned_datter, tilknyttet: f(TILKNYTTET_RAD) + ned.ned_tilknyttet, andre: f("andre aksjer") + ned.ned_andre, aksjekapital, overkurs: f("overkursfond"), annen_ek: f("annen egenkapital"), laan: balansetall(&r.balanse, 2, "laan_fra_aksjonaer", "lån fra aksjonær").unwrap_or(0), andre_laan: balansetall(&r.balanse, 2, "andre_langsiktige_laan", "andre langsiktige lån").unwrap_or(0), banklaan: f("gjeld til kredittinstitusjoner"), paalopt: f("påløpte renter"), lev: f("leverandørgjeld"), skatt: f("betalbar skatt"), avsatt: f("avsatt utbytte"), fremfoert: 0 }
        }
        _ => {
            let Some(s) = selskap else { return Err(tr!("regnskap.md har ingen fjorårstall i balansen, og selskap.yaml finnes ikke. Åpningsbalansen kan ikke fastslås.")) };
            for p in &s.eierposter {
                p.kategori()?;
            }
            // I det første året står nedskrivningen 01.01 i selskap.yaml, selskap for selskap.
            let i_selskap = |navn: &str| s.eierposter.iter().filter(|p| p.kjopt_aar.is_none() && p.solgt_aar.is_none_or(|solgt| solgt >= r.aar) && norm(&p.selskap) == norm(navn)).map(|p| p.nedskrevet).sum::<i64>();
            let rader = nedskrivningsrader(r)?;
            let i_regnskapet = |navn: &str| rader.iter().filter(|rad| norm(&rad.selskap) == norm(navn)).map(|rad| rad.inn).sum::<i64>();
            let mut navn = rader.iter().filter(|rad| rad.inn != 0).map(|rad| rad.selskap.clone()).chain(s.eierposter.iter().filter(|p| p.nedskrevet != 0).map(|p| p.selskap.clone()));
            if let Some(navn) = navn.find(|n| i_selskap(n) != i_regnskapet(n)) {
                return Err(tr!("Aksjene i {selskap} var skrevet ned med {oppgitt} 01.01 etter «Nedskrivning av aksjer», men eierposten i selskap.yaml sier {i_selskap} («nedskrevet»). Det første året i Ekorn starter fra selskap.yaml.", selskap = navn, oppgitt = kr(i_regnskapet(&navn)), i_selskap = kr(i_selskap(&navn))));
            }
            merknader.push(tr!("Åpningsbalansen er hentet fra selskap.yaml (ingen fjorårstall i regnskap.md)."));
            s.uten_kapitalendring_foer(r.aar)?;
            let mut a = s.aapning_for(r.aar);
            // Et regnskap uten linjen for tilknyttet selskap har slike eierposter under andre aksjer.
            if tall(&r.balanse, 1, TILKNYTTET_RAD).is_none() {
                a.andre += std::mem::take(&mut a.tilknyttet);
                a.ned_andre += std::mem::take(&mut a.ned_tilknyttet);
            }
            a
        }
    };
    aap.fremfoert = tall(&r.skatt, 1, "fremførbart underskudd 01.01").unwrap_or_else(|| {
        merknader.push(tr!("Fant ikke «Fremførbart underskudd 01.01» under «Skattemessig» i regnskap.md. Ekorn regner med 0."));
        0
    });
    if let Some(feil) = skattefordel_uten_underskudd(&aap) {
        return Err(feil);
    }
    Ok((aap, merknader))
}

/// Det høyeste utsatt skattefordel kan stå med 01.01: 22 % av underskuddet til fremføring. En
/// regnskapsfører kan ha rundet av til nærmeste krone, så det runder opp.
pub(crate) fn skattefordel_tak(fremfoert: i64) -> i64 {
    (22 * fremfoert + 9_999) / 10_000 * 100
}

/// Ekorn fører bare utsatt skattefordel av underskudd til fremføring. Er den større enn det
/// underskuddet gir, kommer den av andre forskjeller, og det er utenfor modellen.
pub(crate) fn skattefordel_uten_underskudd(aap: &Aapning) -> Option<String> {
    (aap.skattefordel > skattefordel_tak(aap.fremfoert)).then(|| {
        tr!("Utsatt skattefordel 01.01 er {fordel}, men 22 % av underskuddet til fremføring ({underskudd}) er {tak}. Ekorn fører bare utsatt skattefordel av underskudd til fremføring. Kommer den av andre forskjeller mellom regnskapet og skatten, er det utenfor det Ekorn kan føre.", fordel = kr(aap.skattefordel), underskudd = kr(aap.fremfoert), tak = kr(skattefordel_tak(aap.fremfoert)))
    })
}

/// Tallet rett foran et prosenttegn, i hundredels prosent: «(12,5 %)» -> 1250.
fn prosent(klass: &str) -> Option<i64> {
    let foer = klass[..klass.find('%')?].trim_end();
    let start = foer.rfind(|c: char| !(c.is_ascii_digit() || c == '.' || c == ',')).map(|i| i + foer[i..].chars().next().map_or(1, char::len_utf8)).unwrap_or(0);
    let tall = foer[start..].trim_start_matches(['.', ',']).replace(',', ".");
    hundredeler(&Yaml::Real(tall))
}

fn finn_andel(klass: &str, beskrivelse: &str, selskap: Option<&Selskap>) -> Result<i64, String> {
    if let Some(a) = prosent(klass) {
        return Ok(a);
    }
    let b = norm(beskrivelse);
    let treff: Vec<&Eierpost> = selskap.map(|s| s.eierposter.iter().filter(|p| !p.selskap.is_empty() && b.contains(&norm(&p.selskap))).collect()).unwrap_or_default();
    match treff.as_slice() {
        [p] if p.eierandel.is_some() => Ok(p.eierandel.unwrap_or(0)),
        _ => Err(tr!("Utbyttet «{beskrivelse}» kan ikke knyttes til en eierandel. Skriv eierandelen i «Klassifisert som», for eksempel «Utbytte fra datterselskap og tilknyttet selskap (25 %)».", beskrivelse)),
    }
}

fn prosenttekst(andel: i64) -> String {
    let t = format!("{}.{:02}", andel / 100, andel % 100);
    t.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// Gjør én rad i transaksjonsloggen om til en hendelse i modellen. `belop` er i øre, med fortegn.
pub fn klassifiser(belop: i64, klass: &str, beskrivelse: &str, selskap: Option<&Selskap>) -> Result<Hendelse, String> {
    use Hendelse::*;
    let k = norm(klass);
    let inn = belop > 0;
    let b = belop.abs();
    let krev = |retning_inn: bool, h: Hendelse| -> Result<Hendelse, String> {
        if inn != retning_inn {
            return Err(if inn { tr!("«{beskrivelse}» er klassifisert som «{klass}», men beløpet går inn.", beskrivelse, klass) } else { tr!("«{beskrivelse}» er klassifisert som «{klass}», men beløpet går ut.", beskrivelse, klass) });
        }
        Ok(h)
    };
    // Kontoen hos megleren. Betegnelsene er de veiviseren skriver, og kjennes igjen på starten.
    let tall_etter = |ord: &str| {
        let rest = k[k.find(ord)? + ord.len()..].trim_start();
        let slutt = rest.find(|c: char| !(c.is_ascii_digit() || c.is_whitespace() || matches!(c, '.' | ',' | '\u{a0}'))).unwrap_or(rest.len());
        til_ore(rest[..slutt].trim_end_matches(|c: char| !c.is_ascii_digit()))
    };
    for (start, h) in [
        ("overføring til konto hos megler", TilMegler { belop: b }),
        ("overføring fra konto hos megler", FraMegler { belop: b }),
        ("kjøp av børsnoterte aksjer", KjopMarked { belop: b }),
        ("utbytte fra børsnoterte aksjer", UtbytteMarked { belop: b }),
        ("kildeskatt på utbytte fra utlandet", KildeskattMarked { belop: b }),
        ("renter på konto hos megler", RenteMegler { belop: b }),
        ("gebyr hos megler", KostnadMegler { belop: b }),
    ] {
        if k.starts_with(start) {
            return krev(matches!(h, FraMegler { .. } | UtbytteMarked { .. } | RenteMegler { .. }), h);
        }
    }
    if k.starts_with("salg av børsnoterte aksjer") {
        return match (tall_etter("kostpris"), tall_etter("nedskrevet")) {
            (Some(kost), Some(nedskrevet)) => krev(true, SalgMarked { belop: b, kost, nedskrevet }),
            _ => Err(tr!("Salget «{beskrivelse}» mangler kostpris eller nedskrivning. Skriv dem i «Klassifisert som», for eksempel «Salg av børsnoterte aksjer (kostpris 50000, nedskrevet 0)».", beskrivelse)),
        };
    }
    if k.contains("utbytte") && k.contains("vedtatt i") {
        return krev(false, UtbytteVedtatt { belop: b });
    }
    if k.contains("avsatt utbytte") {
        return krev(false, UtbetalingAvsetning { belop: b });
    }
    // Lån selskapet har gitt et annet selskap: forholdet til låntakeren står i betegnelsen.
    if let Some(kategori) = UTLAANSSLAG.iter().find(|(slag, _, _)| k.contains(&format!("lån til {slag}"))).map(|(_, kategori, _)| *kategori) {
        if k.starts_with("renter på lån til") {
            return krev(true, RenterUtlaan { belop: b, kategori });
        }
        return Ok(if inn { UtlaanNedbetalt { belop: b, kategori } } else { LaanGitt { belop: b, kategori } });
    }
    if k.contains("renter på lån fra selskap") {
        return krev(false, RenterSelskapslaan { belop: b, konsern: k.contains("samme konsern") });
    }
    // Lånet i banken: penger inn er et nytt lån, og penger ut er en betaling på lånet, med
    // avdrag, renter og gebyrer i samme beløp. Fordelingen står under «Lån i banken».
    if k.contains("lån i banken") {
        return Ok(if inn { BanklaanOpptatt { belop: b } } else { BanklaanBetalt { belop: b } });
    }
    if k.contains("lån fra selskap") {
        return Ok(if inn { LaanFraSelskap { belop: b } } else { NedbetalingSelskapslaan { belop: b } });
    }
    if k.contains("lån fra aksjonær") {
        return Ok(if inn { InnskuddEier { belop: b } } else { NedbetalingLaan { belop: b } });
    }
    // Aksjeinnskudd ved en kapitalforhøyelse: delingen mellom aksjekapital og overkurs står i
    // betegnelsen, og skal gå opp med beløpet.
    if k.starts_with("kapitalforhøyelse") {
        let (Some(aksjekapital), Some(overkurs)) = (tall_etter("aksjekapital"), tall_etter("overkurs")) else {
            return Err(tr!("Kapitalforhøyelsen «{beskrivelse}» mangler aksjekapital eller overkurs. Skriv dem i «Klassifisert som», f.eks. «Kapitalforhøyelse (aksjekapital 20000, overkurs 80000)».", beskrivelse));
        };
        if aksjekapital + overkurs != b {
            return Err(tr!("Kapitalforhøyelsen «{beskrivelse}» er på {belop}, men aksjekapital {aksjekapital} og overkurs {overkurs} er til sammen {sum}.", beskrivelse, belop = kr(b), aksjekapital = kr(aksjekapital), overkurs = kr(overkurs), sum = kr(aksjekapital + overkurs)));
        }
        return krev(true, Kapitalforhoyelse { belop: b, overkurs });
    }
    if k.contains("tilbakebetaling av innbetalt overkurs") {
        return krev(false, OverkursTilbakebetalt { belop: b });
    }
    // Salgssum selskapet hadde til gode er oppgjør for et salg som alt er ført.
    if k.contains("salgssum selskapet hadde til gode") {
        return krev(true, SalgssumInnbetalt { belop: b });
    }
    // Utbytte selskapet hadde til gode er ikke en ny inntekt når det kommer inn.
    if k.contains("hadde til gode") {
        return krev(true, FordringInnbetalt { belop: b });
    }
    if k.contains("utbytte fra") {
        krev(true, Renteinntekt { belop: b })?;
        let andel = finn_andel(klass, beskrivelse, selskap)?;
        if k.contains("datterselskap") != (andel >= 2000) {
            let linje = if andel >= 2000 { "Utbytte fra datterselskap og tilknyttet selskap" } else { "Utbytte fra andre aksjer" };
            return Err(tr!("«{beskrivelse}»: eierandel {andel} % hører hjemme på linjen «{linje}», men er klassifisert som «{klass}».", beskrivelse, andel = prosenttekst(andel), linje, klass));
        }
        return Ok(UtbytteMottatt { belop: b, andel });
    }
    if k.contains("leverandørgjeld") {
        return krev(false, LeverandorBetalt { belop: b });
    }
    if k.contains("betalbar skatt") {
        return krev(false, SkattBetalt { belop: b });
    }
    // Fjorårets skatt fastsatt annerledes enn avsatt: det som manglet og er betalt, og det
    // som var betalt for mye og er kommet tilbake.
    if k.contains("fastsatt høyere") {
        return krev(false, SkattFastsattHoyere { belop: b });
    }
    if k.contains("fastsatt lavere") {
        return krev(true, SkattFastsattTilbake { belop: b });
    }
    if k.contains("renter på tilbakebetalt skatt") {
        return krev(true, RenteSkattTilbake { belop: b });
    }
    // Skatt betalt utover skatten i balansen, og det samme beløpet når det kommer tilbake.
    if k.contains("skatt til gode") {
        return Ok(if inn { SkattTilbake { belop: b } } else { SkattForMye { belop: b } });
    }
    if k.contains("renter på skatt") {
        return krev(false, RenteAvSkatt { belop: b });
    }
    if k.contains("eierpost") || k.contains("aksjer") {
        let kategori = if k.contains("datter") {
            Kategori::Datter
        } else if k.contains("tilknyttet") {
            Kategori::Tilknyttet
        } else {
            Kategori::Andre
        };
        if !inn {
            return Ok(Kjop { belop: b, kategori });
        }
        let kost = k.find("kostpris").and_then(|i| {
            let rest = k[i + "kostpris".len()..].trim_start().trim_start_matches(':');
            let slutt = rest.find(|c: char| !(c.is_ascii_digit() || c.is_whitespace() || matches!(c, '-' | '.' | ',' | '\u{a0}'))).unwrap_or(rest.len());
            til_ore(rest[..slutt].trim_end_matches(|c: char| !c.is_ascii_digit()))
        });
        // En del av salgssummen kan stå til gode: «til gode 20000» etter kostprisen.
        if k.contains("til gode") {
            return match (kost, tall_etter("til gode")) {
                (Some(kost), Some(til_gode)) if kost != 0 && til_gode != 0 => Ok(SalgDelvisBetalt { belop: b, til_gode, kost, kategori }),
                _ => Err(tr!("Salget «{beskrivelse}» mangler kostpris eller det som står til gode. Skriv dem i «Klassifisert som», for eksempel «Salg av eierpost (andre aksjer, kostpris 50000, til gode 20000)».", beskrivelse)),
            };
        }
        return match kost {
            Some(kost) if kost != 0 => Ok(Salg { belop: b, kost, kategori }),
            _ => Err(tr!("Salget «{beskrivelse}» mangler kostpris. Skriv den i «Klassifisert som», for eksempel «Salg av eierpost (andre aksjer, kostpris 50000)».", beskrivelse)),
        };
    }
    if k.contains("finansinntekt") || k.contains("renteinntekt") {
        return krev(true, Renteinntekt { belop: b });
    }
    if k.contains("rentekostnad") {
        return krev(false, Debetrente { belop: b });
    }
    if k.contains("driftskostnad") && k.contains("uten fradrag") {
        return krev(false, KostnadUtenFradrag { belop: b });
    }
    if k.contains("driftskostnad") {
        return krev(false, Driftskostnad { belop: b });
    }
    Err(tr!("«{beskrivelse}»: Ekorn kjenner ikke klassifiseringen «{klass}». Bruk betegnelsene i bokforing-skillen under «Transaksjonslogg».", beskrivelse, klass))
}

/// Salgene i sporet, slik [`Selskap::eierposter_31_12`] trenger dem.
pub fn salg_i(spor: &[Post]) -> Vec<Salgslinje> {
    spor.iter().filter_map(|p| if let Hendelse::Salg { kost, kategori, .. } | Hendelse::SalgPaaKreditt { kost, kategori, .. } | Hendelse::SalgDelvisBetalt { kost, kategori, .. } = p.hendelse { Some((p.beskrivelse.clone(), kategori, kost)) } else { None }).collect()
}

/// En hendelse med det som trengs for å finne tilbake til bilaget.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Post {
    pub dato: String,
    pub beskrivelse: String,
    /// Dokumentasjonshenvisning (bokføringsforskriften § 3-1).
    pub bilag: String,
    pub hendelse: Hendelse,
}

fn er_dato(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 10 && b.iter().enumerate().all(|(i, c)| if i == 4 || i == 7 { *c == b'-' } else { c.is_ascii_digit() }) && chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").is_ok()
}

pub fn bygg_spor(r: &Regnskap, selskap: Option<&Selskap>) -> Result<Vec<Post>, String> {
    let aar = r.aar;
    let mut spor = Vec::new();
    for rad in &r.logg {
        if rad.len() < 4 {
            continue;
        }
        let dato = rad[0].trim();
        let b = dato.as_bytes();
        if !(b.len() == 10 && b.iter().enumerate().all(|(i, c)| if i == 4 || i == 7 { *c == b'-' } else { c.is_ascii_digit() })) {
            continue; // tabellhodet, eller en rad som ikke er en transaksjon
        }
        let (beskrivelse, klass) = (&rad[1], &rad[3]);
        if !dato.starts_with(&aar.to_string()) {
            return Err(tr!("Transaksjonen «{beskrivelse}» ({dato}) ligger utenfor {aar}.", beskrivelse, dato, aar));
        }
        if !er_dato(dato) {
            return Err(tr!("Transaksjonen «{beskrivelse}» har datoen {dato}, som ikke finnes.", beskrivelse, dato));
        }
        let belop = til_ore(&rad[2]).filter(|b| *b != 0).ok_or_else(|| tr!("Transaksjonen «{beskrivelse}» ({dato}) har ikke et beløp Ekorn kan lese.", beskrivelse, dato))?;
        spor.push(Post { dato: dato.to_string(), beskrivelse: beskrivelse.clone(), bilag: rad.get(4).map(|s| s.trim().to_string()).unwrap_or_default(), hendelse: klassifiser(belop, klass, beskrivelse, selskap)? });
    }
    spor.sort_by(|a, b| a.dato.cmp(&b.dato)); // stabil: beholder rekkefølgen innen dagen
    // Linjene fra banken og linjene fra megleren nummereres hver for seg.
    let (mut i_banken, mut hos_megler) = (0, 0);
    for p in spor.iter_mut() {
        let megler = matches!(p.hendelse, Hendelse::KjopMarked { .. } | Hendelse::SalgMarked { .. } | Hendelse::UtbytteMarked { .. } | Hendelse::KildeskattMarked { .. } | Hendelse::RenteMegler { .. } | Hendelse::KostnadMegler { .. });
        let nr = if megler { &mut hos_megler } else { &mut i_banken };
        *nr += 1;
        if p.bilag.is_empty() {
            p.bilag = if megler { format!("Megler {aar} nr. {nr}") } else { format!("Bankeksport {aar} nr. {nr}") };
        }
    }
    // Verdsettingen 31.12 er ikke en linje på en konto. Den står under «Børsnoterte aksjer».
    for (rad, beskrivelse, opp) in [("reversering 31.12", "Reversering av nedskrivning av børsnoterte aksjer", true), ("nedskrivning 31.12", "Nedskrivning av børsnoterte aksjer til markedsverdi", false)] {
        if let Some(belop) = tall(&r.boers, 1, rad).filter(|b| *b != 0) {
            let hendelse = if opp { Hendelse::ReverseringMarked { belop } } else { Hendelse::NedskrivningMarked { belop } };
            spor.push(Post { dato: format!("{aar}-12-31"), beskrivelse: beskrivelse.into(), bilag: format!("Oppgaven fra megleren over beholdningen 31.12.{aar}"), hendelse });
        }
    }
    // Fjorårets skatt fastsatt annerledes enn avsatt er ikke alltid en banklinje. Raden under
    // «Skattemessig» har hele endringen. Det av den som ikke står i transaksjonsloggen, går
    // ut av betalbar skatt når skatten ble fastsatt lavere, og ut av skatt til gode når den
    // ble fastsatt høyere.
    if let Some(endring) = skatt_fastsatt(r) {
        let i_loggen: i64 = spor
            .iter()
            .map(|p| match p.hendelse {
                Hendelse::SkattFastsattHoyere { belop } => belop,
                Hendelse::SkattFastsattTilbake { belop } => -belop,
                _ => 0,
            })
            .sum();
        if endring - i_loggen > 0 {
            let fjor = aar - 1;
            // Veiviseren fører det samme dag som betalingen eller tilbakebetalingen det hører
            // til, rett foran den: resten av året møter da samme balanse. Det er den første
            // betalingen som er ført som fastsatt høyere, eller den første tilbakebetalingen
            // som er mindre enn det selskapet har til gode. Ellers 31.12.
            let mut til_gode = 0;
            let foran = spor.iter().position(|p| match p.hendelse {
                Hendelse::SkattFastsattHoyere { .. } => true,
                Hendelse::SkattForMye { belop } => {
                    til_gode += belop;
                    false
                }
                Hendelse::SkattTilbake { belop } if belop < til_gode => true,
                Hendelse::SkattTilbake { belop } => {
                    til_gode -= belop;
                    false
                }
                _ => false,
            });
            let (plass, dato) = foran.map_or((spor.len(), format!("{aar}-12-31")), |i| (i, spor[i].dato.clone()));
            spor.insert(plass, Post { dato, beskrivelse: format!("Skatt for {fjor} mer enn avsatt, mot skatt til gode"), bilag: format!("Skatteoppgjøret for {fjor}"), hendelse: Hendelse::SkattFastsattMotTilGode { belop: endring - i_loggen } });
        }
        if i_loggen - endring > 0 {
            let fjor = aar - 1;
            // Kom det også penger tilbake, går resten ut samme dag, rett etter innbetalingen:
            // betalinger senere i året møter da en balanse uten betalbar skatt. Ellers 31.12.
            let etter = spor.iter().rposition(|p| matches!(p.hendelse, Hendelse::SkattFastsattTilbake { .. }));
            let (plass, dato) = etter.map_or((spor.len(), format!("{aar}-12-31")), |i| (i + 1, spor[i].dato.clone()));
            spor.insert(plass, Post { dato, beskrivelse: format!("Skatt for {fjor} fastsatt lavere enn avsatt"), bilag: format!("Skatteoppgjøret for {fjor}"), hendelse: Hendelse::SkattFastsattLavere { belop: i_loggen - endring } });
        }
    }
    // Fjorårets skatt som ikke kreves inn, er ikke en banklinje. Den står under «Skattemessig»,
    // og går ut til slutt: grensen på 100 kr gjelder det som da er igjen å betale.
    if let Some(belop) = skatt_ikke_krevd(r).filter(|b| *b != 0) {
        let fjor = aar - 1;
        spor.push(Post { dato: format!("{aar}-12-31"), beskrivelse: format!("Betalbar skatt for {fjor} som ikke kreves inn"), bilag: format!("Skatteoppgjøret for {fjor}"), hendelse: Hendelse::SkattIkkeKrevd { belop } });
    }
    // Renter långiveren har lagt til lånet, er ikke en banklinje. De står under «Lån fra selskap».
    if let Some(belop) = renter_lagt_til(r).filter(|b| *b != 0) {
        spor.push(Post { dato: format!("{aar}-12-31"), beskrivelse: format!("Renter for {aar} lagt til lånet fra selskap"), bilag: format!("Renteoppgaven fra långiveren for {aar}"), hendelse: Hendelse::RenterLagtTilLaan { belop, konsern: r.selskapslaan_konsern } });
    }
    // Rentene og gebyrene banken har belastet lånet, og de påløpte rentene 31.12, er ikke
    // banklinjer. De står under «Lån i banken», og årsoppgaven fra banken er bilaget.
    let betalt_paa_laanet = spor.iter().any(|p| matches!(p.hendelse, Hendelse::BanklaanBetalt { .. }));
    if let Some(belop) = tall(&r.banklaan, 1, RENTER_BANKLAAN_RAD).filter(|b| *b != 0 || betalt_paa_laanet) {
        spor.push(Post { dato: format!("{aar}-12-31"), beskrivelse: format!("Renter og gebyrer på lånet i banken for {aar}"), bilag: format!("Årsoppgaven fra banken for {aar}"), hendelse: Hendelse::RenterBanklaan { belop } });
    }
    if let Some(belop) = tall(&r.banklaan, 1, PAALOEPT_RAD).filter(|b| *b != tall(&r.banklaan, 1, "påløpte renter 01.01").unwrap_or(0)) {
        spor.push(Post { dato: format!("{aar}-12-31"), beskrivelse: format!("Påløpte renter på lånet i banken 31.12.{aar}"), bilag: format!("Årsoppgaven fra banken for {aar}"), hendelse: Hendelse::RenterPaaloept { belop } });
    }
    // Utsatt skattefordel er ikke en banklinje. Det den står med 31.12, står under «Utsatt
    // skattefordel», og endringen fra 01.01 er skattekostnad.
    if let Some(belop) = tall(&r.skattefordel, 1, SKATTEFORDEL_RAD).filter(|b| *b != tall(&r.skattefordel, 1, "utsatt skattefordel 01.01").unwrap_or(0)) {
        spor.push(Post { dato: format!("{aar}-12-31"), beskrivelse: format!("Utsatt skattefordel 31.12.{aar}"), bilag: format!("Beregningen under «Utsatt skattefordel» i regnskapet for {aar}"), hendelse: Hendelse::UtsattSkattefordel { belop } });
    }
    // Renter som er lagt til et lån selskapet har gitt, er ikke en banklinje. De står under
    // «Lån til selskap», én rad per forhold til låntakeren.
    for (slag, kategori, _) in UTLAANSSLAG {
        if let Some(belop) = tall(&r.utlaan, 1, &format!("{RENTER_LAGT_TIL_UTLAAN_RAD} {slag}")).filter(|b| *b != 0) {
            spor.push(Post { dato: format!("{aar}-12-31"), beskrivelse: format!("Renter for {aar} lagt til lånet til {slag}"), bilag: format!("Låneavtalen og renteberegningen for {aar}"), hendelse: Hendelse::RenterLagtTilUtlaan { belop, kategori } });
        }
    }
    // Utbytte en eierpost har vedtatt og ikke betalt, er ikke en banklinje. Det står under
    // «Fordringer», én rad per eierpost, med eierandelen.
    for rad in r.fordringer.iter().filter(|rad| rad.first().is_some_and(|c| norm(c).starts_with(TIL_GODE_RAD))) {
        let (tekst, belop) = (&rad[0], rad.get(1).and_then(|c| til_ore(c)).unwrap_or(0));
        if belop == 0 {
            continue;
        }
        let Some(andel) = tekst.rfind("eierandel").and_then(|i| prosent(&tekst[i..])) else {
            return Err(tr!("«{rad}» under Fordringer mangler eierandelen. Skriv den slik: (eierandel 25 %).", rad = tekst));
        };
        spor.push(Post { dato: format!("{aar}-12-31"), beskrivelse: tekst.clone(), bilag: "Protokollen fra generalforsamlingen i selskapet som vedtok utbyttet".into(), hendelse: Hendelse::UtbytteTilGode { belop, andel } });
    }
    // Aksjer som er solgt uten at noe av salgssummen er betalt, er ikke en banklinje. Salget
    // står under «Fordringer», med slaget eierpost og kostprisen.
    for rad in r.fordringer.iter().filter(|rad| rad.first().is_some_and(|c| norm(c).starts_with(SOLGT_RAD))) {
        let (tekst, belop) = (&rad[0], rad.get(1).and_then(|c| til_ore(c)).unwrap_or(0));
        if belop == 0 {
            continue;
        }
        let k = norm(tekst);
        let i_parentes = k.rfind('(').map_or("", |i| &k[i..]);
        let kost = i_parentes.find("kostpris").and_then(|i| {
            let rest = i_parentes[i + "kostpris".len()..].trim_start();
            let slutt = rest.find(|c: char| !(c.is_ascii_digit() || c.is_whitespace() || matches!(c, '.' | ',' | '\u{a0}'))).unwrap_or(rest.len());
            til_ore(rest[..slutt].trim_end_matches(|c: char| !c.is_ascii_digit()))
        });
        let Some(kost) = kost.filter(|k| *k != 0) else {
            return Err(tr!("«{rad}» under Fordringer mangler kostprisen. Skriv den slik: (andre aksjer, kostpris 50000).", rad = tekst));
        };
        let kategori = if i_parentes.contains("datter") {
            Kategori::Datter
        } else if i_parentes.contains("tilknyttet") {
            Kategori::Tilknyttet
        } else {
            Kategori::Andre
        };
        spor.push(Post { dato: format!("{aar}-12-31"), beskrivelse: tekst.clone(), bilag: "Avtalen om salget av aksjene".into(), hendelse: Hendelse::SalgPaaKreditt { belop, kost, kategori } });
    }
    // Det som er gjort opp mot lånet fra selskap ved motregning, er ikke en banklinje. Det står
    // under «Lån fra selskap», og kommer etter det som er blitt til gode i året.
    for (rad, utbytte) in [(MOTREGNET_RADER[0], true), (MOTREGNET_RADER[1], false)] {
        if let Some(belop) = tall(&r.selskapslaan, 1, rad).map(i64::abs).filter(|b| *b != 0) {
            let (hva, hendelse) = if utbytte { ("Utbytte", Hendelse::FordringMotregnet { belop }) } else { ("Salgssum", Hendelse::SalgssumMotregnet { belop }) };
            spor.push(Post { dato: format!("{aar}-12-31"), beskrivelse: format!("{hva} til gode gjort opp mot lånet fra selskap"), bilag: "Avtalen om motregningen".into(), hendelse });
        }
    }
    // Aksjer som er skrevet ned, eller der nedskrivningen er ført tilbake, er ikke en banklinje.
    // Det står under «Nedskrivning av aksjer», én rad per selskap.
    for rad in nedskrivningsrader(r)? {
        // Nedskrivningen på aksjer som er solgt, går ut rett før salget: da regnes gevinsten
        // eller tapet mot kostprisen, og det som står igjen på linjen, er ikke skrevet ned
        // med mer enn det kostet.
        if rad.salg != 0 {
            let er_salg = |p: &Post| matches!(p.hendelse, Hendelse::Salg { kategori, .. } | Hendelse::SalgPaaKreditt { kategori, .. } | Hendelse::SalgDelvisBetalt { kategori, .. } if kategori == rad.kategori);
            // Helst salget som navngir selskapet, ellers det første fra linjen.
            let navngir = |p: &Post| er_salg(p) && norm(&p.beskrivelse).contains(&norm(&rad.selskap));
            let Some(i) = spor.iter().position(navngir).or_else(|| spor.iter().position(er_salg)) else {
                return Err(tr!("«{selskap}» under «Nedskrivning av aksjer» har {belop} som er gått ut ved salg, men regnskapet har ikke noe salg av aksjer fra den linjen i året.", selskap = rad.selskap, belop = kr(rad.salg)));
            };
            let (dato, bilag) = (spor[i].dato.clone(), spor[i].bilag.clone());
            spor.insert(i, Post { dato, beskrivelse: format!("Nedskrivningen på de solgte aksjene i {} ført tilbake", rad.selskap), bilag, hendelse: Hendelse::ReverseringEierpost { belop: rad.salg, kategori: rad.kategori } });
        }
        let bilag = "Grunnlaget for vurderingen av verdien av aksjene 31.12";
        if rad.tilbake != 0 {
            spor.push(Post { dato: format!("{aar}-12-31"), beskrivelse: format!("Nedskrivningen av aksjene i {} ført tilbake", rad.selskap), bilag: bilag.into(), hendelse: Hendelse::ReverseringEierpost { belop: rad.tilbake, kategori: rad.kategori } });
        }
        if rad.ned != 0 {
            spor.push(Post { dato: format!("{aar}-12-31"), beskrivelse: format!("Aksjene i {} skrevet ned til virkelig verdi", rad.selskap), bilag: bilag.into(), hendelse: Hendelse::NedskrivningEierpost { belop: rad.ned, kategori: rad.kategori } });
        }
    }
    // Utbytte vedtatt i året som ikke er betalt, er ikke en banklinje. Det står under «Utbytte».
    if let Some(belop) = vedtatt_ubetalt(r).filter(|b| *b != 0) {
        spor.push(Post { dato: format!("{aar}-12-31"), beskrivelse: format!("Utbytte vedtatt i {aar}, ikke betalt per 31.12"), bilag: "Protokollen fra generalforsamlingen som vedtok utbyttet".into(), hendelse: Hendelse::UtbytteVedtattUbetalt { belop } });
    }
    spor.push(Post {
        dato: format!("{aar}-12-31"),
        beskrivelse: "Årsavslutning".into(),
        bilag: format!("Årsoppgjør {aar}"),
        hendelse: Hendelse::Aarsslutt { ubetalt: tall(&r.ubetalte, 1, "ubetalte regninger per 31.12").unwrap_or(0), avsetning: tall(&r.utbytte, 1, "avsatt for året").unwrap_or(0) },
    });
    Ok(spor)
}

/// Radene under «Fordringer» for utbytte en eierpost har vedtatt i året og ikke betalt.
pub(crate) const TIL_GODE_RAD: &str = "vedtatt og ikke betalt 31.12";

/// Raden under «Fordringer» for aksjer som er solgt i året uten at noe av salgssummen er betalt.
pub(crate) const SOLGT_RAD: &str = "solgt og ikke betalt 31.12";

/// Raden under «Skattemessig» for fjorårets skatt som ikke kreves inn, som et positivt beløp.
/// Raden står med minus, fordi den trekkes fra skattekostnaden.
pub(crate) const IKKE_KREVD_RAD: &str = "avsatt skatt for";

pub fn skatt_ikke_krevd(r: &Regnskap) -> Option<i64> {
    tall(&r.skatt, 1, IKKE_KREVD_RAD).map(i64::abs)
}

/// Raden under «Skattemessig» for fjorårets skatt som er fastsatt til et annet beløp enn det
/// som var avsatt. Positiv når den ble fastsatt høyere. Raden finnes bare når det er noe.
pub(crate) const FASTSATT_RAD: &str = "for lite (+) / for mye (−) avsatt skatt";

pub fn skatt_fastsatt(r: &Regnskap) -> Option<i64> {
    tall(&r.skatt, 1, FASTSATT_RAD)
}

/// Raden under «Skattemessig» for driftskostnader som ikke gir fradrag. Raden finnes bare
/// når det er noe.
pub(crate) const UTEN_FRADRAG_RAD: &str = "driftskostnader uten fradrag";

/// Raden under «Skattemessig» for renter på skatt, som ikke gir fradrag. Raden finnes bare
/// når det er noe.
pub(crate) const RENTE_AV_SKATT_RAD: &str = "renter på skatt uten fradrag";

/// Raden under «Skattemessig» for renter på tilbakebetalt skatt, som ikke er skattepliktig
/// inntekt. Raden finnes bare når det er noe.
pub(crate) const RENTE_SKATTEFRI_RAD: &str = "renter på tilbakebetalt skatt, skattefrie";

/// Raden under «Skattemessige tall» for kildeskatt trukket i utlandet på utbytte.
pub(crate) const KILDESKATT_RAD: &str = "kildeskatt på utbytte fra utlandet";

/// Kildeskatt trukket i utlandet på årets utbytte. Raden finnes bare når det er noe.
pub fn kildeskatt(r: &Regnskap) -> Option<i64> {
    tall(&r.skatt, 1, KILDESKATT_RAD)
}

/// Radene under «Lån til selskap» for renter lagt til lånet i året, fulgt av forholdet til
/// låntakeren.
pub(crate) const RENTER_LAGT_TIL_UTLAAN_RAD: &str = "renter lagt til lånet til";

/// Raden under «Utsatt skattefordel» for det fordelen står med 31.12.
pub(crate) const SKATTEFORDEL_RAD: &str = "utsatt skattefordel 31.12";
/// Raden under «Skattemessig» for endringen i utsatt skattefordel: en nedgang står med pluss,
/// fordi den legges til skattekostnaden. Raden finnes bare når det er en endring.
pub(crate) const ENDRING_UTSATT_RAD: &str = "endring i utsatt skattefordel";

/// Endringen i utsatt skattefordel i året, slik den inngår i skattekostnaden.
pub fn endring_utsatt(r: &Regnskap) -> Option<i64> {
    tall(&r.skatt, 1, ENDRING_UTSATT_RAD)
}

/// Raden under «Lån i banken» for rentene og gebyrene banken har belastet lånet i året.
pub(crate) const RENTER_BANKLAAN_RAD: &str = "renter og gebyrer belastet lånet";
/// Raden under «Lån i banken» for rentene som er påløpt og ikke forfalt 31.12.
pub(crate) const PAALOEPT_RAD: &str = "påløpte renter 31.12";

/// Feltet for renter på lån fra et selskap i samme konsern, i resultatet og i `config.yaml`.
pub(crate) const KONSERNRENTE: &str = "rentekostnad_til_foretak_i_samme_konsern";

/// Overskriften på seksjonen om lånet fra selskap når långiveren er i samme konsern. Den
/// begynner som den vanlige, «Lån fra selskap», så radene leses likt.
pub(crate) const KONSERNLAAN_SEKSJON: &str = "Lån fra selskap i samme konsern";
/// Raden under «Lån fra selskap» for renter lagt til lånet i året.
pub(crate) const RENTER_LAGT_TIL_RAD: &str = "renter lagt til lånet";
/// Radene under «Lån fra selskap» for det som er gjort opp mot utbytte og mot salgssum
/// selskapet hadde til gode hos långiveren (motregning). Radene finnes bare når det er noe.
pub(crate) const MOTREGNET_RADER: [&str; 2] = ["motregnet mot utbytte til gode", "motregnet mot salgssum til gode"];

/// Raden under «Utbytte» for et vedtatt utbytte som ikke er forfalt 31.12.
const IKKE_FORFALT_RAD: &str = "vedtatt tidligere, med betalingsdag etter 31.12";

/// Vedtatt og ubetalt utbytte som ikke er forfalt 31.12, og derfor ikke er gjeld i formuen.
pub fn ikke_forfalt_utbytte(r: &Regnskap) -> i64 {
    tall(&r.utbytte, 1, IKKE_FORFALT_RAD).unwrap_or(0)
}

/// Raden under «Utbytte» for utbytte vedtatt i året som ikke er betalt.
pub(crate) const VEDTATT_UBETALT_RAD: &str = "utbytte vedtatt i året, ikke betalt per 31.12";

/// Utbytte vedtatt i året som ikke er betalt per 31.12. Raden finnes bare når det er noe.
pub fn vedtatt_ubetalt(r: &Regnskap) -> Option<i64> {
    tall(&r.utbytte, 1, VEDTATT_UBETALT_RAD)
}

pub fn renter_lagt_til(r: &Regnskap) -> Option<i64> {
    tall(&r.selskapslaan, 1, RENTER_LAGT_TIL_RAD)
}

/// Tallene regnskap.md oppgir for året, i øre. Bare de som finnes.
pub fn rapportert(r: &Regnskap) -> Vec<(&'static str, i64)> {
    let mut ut: Vec<(&'static str, Option<i64>)> = Vec::new();
    ut.extend(RESULTATLINJER.iter().map(|(f, p)| (*f, tall(&r.resultat, 1, p))));
    ut.extend(BALANSELINJER.iter().map(|(f, p)| (*f, balansetall(&r.balanse, 1, f, p))));
    let (s, u) = (&r.skatt, &r.utbytte);
    ut.push(("skattepliktig_utbytte", tall(s, 1, "skattepliktig del av utbyttet")));
    ut.push(("skattepliktig_inntekt_foer_fradrag", tall(s, 1, "skattepliktig inntekt før fradrag")));
    ut.push(("anvendt_fremfoert_underskudd", tall(s, 1, "anvendt fremført underskudd")));
    ut.push(("underskudd_til_fremfoering_neste_aar", tall(s, 1, "underskudd til fremføring neste år")));
    ut.push(("skatt_ikke_krevd", skatt_ikke_krevd(r)));
    ut.push(("skatt_fastsatt_endring", skatt_fastsatt(r)));
    ut.push(("kildeskatt", kildeskatt(r)));
    ut.push(("kostnader_uten_fradrag", tall(s, 1, UTEN_FRADRAG_RAD)));
    ut.push(("renter_paa_skatt", tall(s, 1, RENTE_AV_SKATT_RAD)));
    ut.push(("renter_paa_tilbakebetalt_skatt", tall(s, 1, RENTE_SKATTEFRI_RAD)));
    ut.push(("endring_utsatt_skatt", endring_utsatt(r)));
    let mot = tall(u, 1, "utbetalt i året mot den avsetningen");
    let vedtatt_betalt = tall(u, 1, "utbytte vedtatt og utbetalt i året");
    let ubetalt = vedtatt_ubetalt(r).unwrap_or(0);
    ut.push(("utbytte_vedtatt_i_aaret", vedtatt_betalt.map(|b| b + ubetalt)));
    ut.push(("utbytte_vedtatt_ubetalt", vedtatt_betalt.map(|_| ubetalt)));
    ut.push(("utbytte_utbetalt", mot.zip(vedtatt_betalt).map(|(a, b)| a + b)));
    ut.into_iter().filter_map(|(k, v)| v.map(|v| (k, v))).collect()
}

/// Kontroller som ikke trenger modellen: linjer utenfor modellen skal være 0,
/// og seksjonene i regnskap.md skal ikke si mot hverandre.
fn egenkontroll(r: &Regnskap, aap: &Aapning) -> Vec<String> {
    let mut avvik = Vec::new();
    for (rader, navn) in UTENFOR_RESULTAT.iter().map(|n| (&r.resultat, n)).chain(UTENFOR_BALANSE.iter().map(|n| (&r.balanse, n))) {
        if let Some(v) = tall(rader, 1, navn).filter(|v| *v != 0) {
            avvik.push(tr!("«{linje}» er {belop}, men linjen er utenfor det Ekorn fører og skal være 0.", linje = stor_forbokstav(navn), belop = kr(v)));
        }
    }
    for (navn, oppgitt, aapning) in [
        ("Utestående avsatt utbytte 01.01", tall(&r.utbytte, 1, "utestående avsatt utbytte 01.01"), aap.avsatt),
        ("Leverandørgjeld 01.01", tall(&r.ubetalte, 1, "leverandørgjeld 01.01"), aap.lev),
        ("Lån fra selskap 01.01", tall(&r.selskapslaan, 1, "lån fra selskap 01.01"), aap.andre_laan),
        ("Lån i banken 01.01", tall(&r.banklaan, 1, "lån i banken 01.01"), aap.banklaan),
        ("Påløpte renter 01.01", tall(&r.banklaan, 1, "påløpte renter 01.01"), aap.paalopt),
        ("Utsatt skattefordel 01.01", tall(&r.skattefordel, 1, "utsatt skattefordel 01.01"), aap.skattefordel),
        ("Utbytte til gode 01.01", tall(&r.fordringer, 1, "utbytte til gode 01.01"), aap.fordring),
        ("Salgssum til gode 01.01", tall(&r.fordringer, 1, "salgssum til gode 01.01"), aap.salgssum),
        ("Markedsbaserte aksjer 01.01", tall(&r.balanse, 2, "markedsbaserte aksjer"), aap.marked - aap.marked_ned),
        ("Innskudd hos megler 01.01", tall(&r.boers, 1, "innskudd hos megler 01.01"), aap.megler),
    ] {
        if let Some(o) = oppgitt.filter(|o| *o != aapning) {
            avvik.push(tr!("«{linje}» er {oppgitt}, men åpningsbalansen har {aapning}.", linje = navn, oppgitt = kr(o), aapning = kr(aapning)));
        }
    }
    // Utsatt skattefordel: det som står under «Utsatt skattefordel», er det samme som i balansen.
    if let Some(o) = tall(&r.skattefordel, 1, SKATTEFORDEL_RAD) {
        let i_balansen = tall(&r.balanse, 1, "utsatt skattefordel").unwrap_or(0);
        if o != i_balansen {
            avvik.push(tr!("«Utsatt skattefordel 31.12» under Utsatt skattefordel er {oppgitt}, men «Utsatt skattefordel» i balansen er {i_balansen}.", oppgitt = kr(o), i_balansen = kr(i_balansen)));
        }
    }
    // Lånet i banken: det som står under «Lån i banken», er det samme som i balansen, og
    // tallene til noten om gjelden er aldri større enn restgjelden.
    for (rad, linje) in [("lån i banken 31.12", "gjeld til kredittinstitusjoner"), ("påløpte renter 31.12", "påløpte renter")] {
        if let Some(o) = tall(&r.banklaan, 1, rad) {
            let i_balansen = tall(&r.balanse, 1, linje).unwrap_or(0);
            if o != i_balansen {
                avvik.push(tr!("«{rad}» under Lån i banken er {oppgitt}, men «{linje}» i balansen er {i_balansen}.", rad = stor_forbokstav(rad), oppgitt = kr(o), linje = stor_forbokstav(linje), i_balansen = kr(i_balansen)));
            }
        }
    }
    let restgjeld = tall(&r.balanse, 1, "gjeld til kredittinstitusjoner").unwrap_or(0);
    for rad in ["forfaller mer enn fem år etter 31.12", "sikret med pant i selskapets eiendeler"] {
        if let Some(o) = tall(&r.banklaan, 1, rad).filter(|o| *o < 0 || *o > restgjeld) {
            avvik.push(tr!("«{rad}» under Lån i banken er {oppgitt}, men restgjelden i balansen er {restgjeld}.", rad = stor_forbokstav(rad), oppgitt = kr(o), restgjeld = kr(restgjeld)));
        }
    }
    // Lån til andre selskaper: det som står under «Lån til selskap», er det samme som i
    // åpningsbalansen og i balansen.
    for (slag, kategori, linje) in UTLAANSSLAG {
        let aapning = aap.utlaan(kategori);
        if let Some(o) = tall(&r.utlaan, 1, &format!("lån til {slag} 01.01")).filter(|o| *o != aapning) {
            avvik.push(tr!("«{linje}» er {oppgitt}, men åpningsbalansen har {aapning}.", linje = format!("Lån til {slag} 01.01"), oppgitt = kr(o), aapning = kr(aapning)));
        }
        if let Some(o) = tall(&r.utlaan, 1, &format!("lån til {slag} 31.12")) {
            let i_balansen = tall(&r.balanse, 1, linje).unwrap_or(0);
            if o != i_balansen {
                avvik.push(tr!("«Lån til {slag} 31.12» er {oppgitt}, men «{linje}» i balansen er {i_balansen}.", slag, oppgitt = kr(o), linje = stor_forbokstav(linje), i_balansen = kr(i_balansen)));
            }
        }
    }
    avvik.extend(megleravvik(r));
    // Det selskapet har til gode 31.12 er det samme under «Fordringer» som i balansen.
    let (utbytte, salgssum) = (tall(&r.fordringer, 1, "utbytte til gode 31.12"), tall(&r.fordringer, 1, "salgssum til gode 31.12"));
    let i_balansen = tall(&r.balanse, 1, "kortsiktige fordringer").unwrap_or(0);
    match (utbytte, salgssum) {
        (Some(til_gode), None) if til_gode != i_balansen => {
            avvik.push(tr!("«Utbytte til gode 31.12» er {til_gode}, men «Kortsiktige fordringer» i balansen er {i_balansen}.", til_gode = kr(til_gode), i_balansen = kr(i_balansen)));
        }
        (utbytte, Some(salgssum)) if utbytte.unwrap_or(0) + salgssum != i_balansen => {
            avvik.push(tr!("«Utbytte til gode 31.12» ({utbytte}) og «Salgssum til gode 31.12» ({salgssum}) er {sum} til sammen, men «Kortsiktige fordringer» i balansen er {i_balansen}.", utbytte = kr(utbytte.unwrap_or(0)), salgssum = kr(salgssum), sum = kr(utbytte.unwrap_or(0) + salgssum), i_balansen = kr(i_balansen)));
        }
        _ => {}
    }
    if let (Some(b), Some(s)) = (tall(&r.skatt, 1, "beregnet skatt"), tall(&r.resultat, 1, "skattekostnad")) {
        let (k, kilde, utsatt, fastsatt) = (skatt_ikke_krevd(r).unwrap_or(0), kildeskatt(r).unwrap_or(0), endring_utsatt(r).unwrap_or(0), skatt_fastsatt(r).unwrap_or(0));
        if b + kilde - k + utsatt + fastsatt != s {
            avvik.push(if fastsatt != 0 {
                tr!("«Beregnet skatt» ({beregnet}) med tilleggene og fradragene under «Skattemessig», der skatten for fjoråret er fastsatt annerledes enn avsatt ({fastsatt}), skal være «Skattekostnad» ({kostnad}).", beregnet = kr(b), fastsatt = kr(fastsatt), kostnad = kr(s))
            } else if utsatt != 0 {
                tr!("«Beregnet skatt» ({beregnet}) pluss kildeskatt ({kildeskatt}) og endringen i utsatt skattefordel ({utsatt}), minus skatt som ikke kreves inn ({ikke_krevd}), skal være «Skattekostnad» ({kostnad}).", beregnet = kr(b), kildeskatt = kr(kilde), utsatt = kr(utsatt), ikke_krevd = kr(k), kostnad = kr(s))
            } else if kilde != 0 {
                tr!("«Beregnet skatt» ({beregnet}) pluss kildeskatt ({kildeskatt}) minus skatt som ikke kreves inn ({ikke_krevd}) skal være «Skattekostnad» ({kostnad}).", beregnet = kr(b), kildeskatt = kr(kilde), ikke_krevd = kr(k), kostnad = kr(s))
            } else if k != 0 {
                tr!("«Beregnet skatt» ({beregnet}) minus skatt som ikke kreves inn ({ikke_krevd}) skal være «Skattekostnad» ({kostnad}).", beregnet = kr(b), ikke_krevd = kr(k), kostnad = kr(s))
            } else {
                tr!("«Beregnet skatt» ({beregnet}) og «Skattekostnad» ({kostnad}) er ulike.", beregnet = kr(b), kostnad = kr(s))
            });
        }
    }
    avvik
}

fn beskriv(p: &Post) -> String {
    match p.hendelse.belop().or(p.hendelse.belop_utenfor_bank()) {
        None => tr!("årsavslutningen"),
        Some(b) => format!("{} «{}» ({}, {})", p.dato, p.beskrivelse, p.hendelse.navn(), kr(b)),
    }
}

/// Resultatet av å kjøre et regnskapsår gjennom modellen.
#[derive(Debug, Clone)]
pub struct Sjekk {
    pub aar: i32,
    pub navn: String,
    pub aapning: Aapning,
    pub spor: Vec<Post>,
    /// Tilstanden før første hendelse, og etter hver hendelse som gikk gjennom.
    pub tilstander: Vec<Tilstand>,
    /// Bilagene i hovedboken: (hendelsesnummer fra 1, linjer).
    pub journal: Vec<(usize, Bilag)>,
    /// Tallene modellen kom fram til. Tom hvis sporet ikke gikk gjennom.
    pub beregnet: Vec<(&'static str, i64)>,
    pub avvik: Vec<String>,
    pub merknader: Vec<String>,
    /// Lånet fra aksjonær er kortsiktig («Lån fra aksjonær (kortsiktig)» i balansen).
    pub laan_kortsiktig: bool,
    /// Lånet fra et annet selskap er kortsiktig («Lån fra selskap (kortsiktig)» i balansen).
    pub selskapslaan_kortsiktig: bool,
    /// Lånet fra et annet selskap er gjeld til foretak i samme konsern («Lån fra selskap i
    /// samme konsern»).
    pub selskapslaan_konsern: bool,
    /// Det «Rentebegrensning» sier om oversikten over rentene i konsernet. `None` når
    /// regnskapet ikke har seksjonen.
    pub renteoversikt: Option<Renteoversikt>,
    /// Alle avvikene kommer av at skatten er regnet i øre, som før Ekorn 1.7.0.
    skatt_i_oere: bool,
}

impl Sjekk {
    /// Kontrollen for et låst år. Et år som er sendt inn, endres ikke fordi avrundingen av
    /// skattegrunnlaget er blitt en annen: da er det en merknad, og ikke et avvik.
    pub fn som_laast(mut self) -> Self {
        if self.skatt_i_oere {
            self.avvik.clear();
            self.merknader.push(tr!("Skatten er regnet i øre, slik Ekorn gjorde før 1.7.0. Nå regnes den av hele kroner, som i skattemeldingen. Året er låst, og skal ikke rettes."));
        }
        self
    }
}

/// Tallene modellen ville gitt med skatten regnet i øre.
fn med_skatt_i_oere(beregnet: &[(&'static str, i64)], foer: &Tilstand, ubetalt: i64) -> Vec<(&'static str, i64)> {
    let gammel = foer.skatt_i_oere(ubetalt);
    let mer_skatt = gammel.skatt - foer.skattekostnad(ubetalt);
    let endret = |felt: &str, v: i64| match felt {
        "skattepliktig_utbytte" => gammel.skl_utbytte,
        "skattepliktig_inntekt_foer_fradrag" => gammel.skl_inntekt,
        "anvendt_fremfoert_underskudd" => gammel.anvendt,
        "underskudd_til_fremfoering_neste_aar" => gammel.underskudd_neste,
        "skattekostnad" | "betalbar_skatt" => v + mer_skatt,
        "aarsresultat" | "annen_egenkapital" => v - mer_skatt,
        _ => v,
    };
    beregnet.iter().map(|(felt, v)| (*felt, endret(felt, *v))).collect()
}

/// Linjene i regnskap.md som ikke stemmer med tallene: (felt, oppgitt, tallet).
fn ulike(r: &Regnskap, tall: &[(&'static str, i64)]) -> Vec<(&'static str, i64, i64)> {
    rapportert(r).into_iter().map(|(felt, oppgitt)| (felt, oppgitt, tall.iter().find(|(k, _)| *k == felt).map(|(_, v)| *v).unwrap_or(0))).filter(|(_, oppgitt, tall)| oppgitt != tall).collect()
}

/// Kjører `regnskap.md` gjennom modellen. `Err` betyr at regnskapet ikke kan tolkes,
/// `Ok` med `avvik` at det kan tolkes, men ikke stemmer.
/// Det som er ført som kapitalforhøyelse i året, skal være kapitalforhøyelsen selskap.yaml har
/// registrert i året: samme økning i aksjekapitalen og samme overkurs, betalt før registreringen.
fn kapitalforhoyelse_mot_selskap(aar: i32, spor: &[Post], selskap: &Selskap) -> Result<Vec<String>, String> {
    let foert: Vec<(&Post, i64, i64)> = spor.iter().filter_map(|p| if let Hendelse::Kapitalforhoyelse { belop, overkurs } = p.hendelse { Some((p, belop - overkurs, overkurs)) } else { None }).collect();
    let (aksjekapital, overkurs) = foert.iter().fold((0, 0), |(a, o), (_, da, d_o)| (a + da, o + d_o));
    let mut avvik = Vec::new();
    match selskap.kapitalendring_i(aar)? {
        None if foert.is_empty() => {}
        None => avvik.push(tr!("Transaksjonsloggen fører en kapitalforhøyelse i {aar} (aksjekapital {aksjekapital}, overkurs {overkurs}), men selskap.yaml har ingen kapitalforhøyelse som er registrert i {aar} (kapitalendringer).", aar, aksjekapital = kr(aksjekapital), overkurs = kr(overkurs))),
        Some(k) if foert.is_empty() => avvik.push(tr!("selskap.yaml har en kapitalforhøyelse som ble registrert {registrert}, men ingen innbetaling i transaksjonsloggen er ført som kapitalforhøyelse i {aar}.", registrert = crate::veiviser::dato_no(&k.registrert), aar)),
        Some(k) => {
            if (k.aksjekapital, k.overkurs) != (aksjekapital, overkurs) {
                avvik.push(tr!("Transaksjonsloggen fører {aksjekapital} som aksjekapital og {overkurs} som overkurs ved kapitalforhøyelsen, men selskap.yaml har {i_aksjekapital} i aksjekapital og {i_overkurs} i overkurs for kapitalforhøyelsen som ble registrert {registrert}.", aksjekapital = kr(aksjekapital), overkurs = kr(overkurs), i_aksjekapital = kr(k.aksjekapital), i_overkurs = kr(k.overkurs), registrert = crate::veiviser::dato_no(&k.registrert)));
            }
            if let Some((p, _, _)) = foert.iter().find(|(p, _, _)| p.dato > k.registrert) {
                avvik.push(tr!("Innbetalingen {dato} er ført som aksjeinnskudd ved kapitalforhøyelsen, men forhøyelsen ble registrert {registrert}. Aksjeinnskuddet skal være betalt før forhøyelsen meldes til Foretaksregisteret (aksjeloven § 10-9).", dato = crate::veiviser::dato_no(&p.dato), registrert = crate::veiviser::dato_no(&k.registrert)));
            }
        }
    }
    Ok(avvik)
}

/// Det som er ført som tilbakebetaling av overkurs i året, skal være det generalforsamlingen
/// vedtok etter selskap.yaml: samme beløp, betalt etter vedtaket.
fn tilbakebetaling_mot_selskap(aar: i32, spor: &[Post], selskap: &Selskap) -> Vec<String> {
    let foert: Vec<(&Post, i64)> = spor.iter().filter_map(|p| if let Hendelse::OverkursTilbakebetalt { belop } = p.hendelse { Some((p, belop)) } else { None }).collect();
    let sum: i64 = foert.iter().map(|(_, b)| b).sum();
    let mut avvik = Vec::new();
    match selskap.tilbakebetaling_i(aar) {
        None if foert.is_empty() => {}
        None => avvik.push(tr!("Transaksjonsloggen fører {sum} som tilbakebetaling av innbetalt overkurs i {aar}, men selskap.yaml har ingen tilbakebetaling av overkurs som er vedtatt i {aar} (kapitalendringer).", sum = kr(sum), aar)),
        Some(t) if foert.is_empty() => avvik.push(tr!("selskap.yaml har en tilbakebetaling av overkurs som ble vedtatt {vedtatt}, men ingen utbetaling i transaksjonsloggen er ført som tilbakebetaling av innbetalt overkurs i {aar}.", vedtatt = crate::veiviser::dato_no(&t.vedtatt), aar)),
        Some(t) => {
            if t.belop != sum {
                avvik.push(tr!("Transaksjonsloggen fører {sum} som tilbakebetaling av innbetalt overkurs, men generalforsamlingen vedtok {vedtatt} å betale tilbake {belop} etter selskap.yaml.", sum = kr(sum), vedtatt = crate::veiviser::dato_no(&t.vedtatt), belop = kr(t.belop)));
            }
            if let Some((p, _)) = foert.iter().find(|(p, _)| p.dato < t.vedtatt) {
                avvik.push(tr!("Utbetalingen {dato} er ført som tilbakebetaling av innbetalt overkurs, men tilbakebetalingen ble vedtatt {vedtatt}. En utdeling må være vedtatt av generalforsamlingen før den betales ut (aksjeloven § 8-2).", dato = crate::veiviser::dato_no(&p.dato), vedtatt = crate::veiviser::dato_no(&t.vedtatt)));
            }
        }
    }
    avvik
}

pub fn sjekk(regnskap_md: &str, selskap: Option<&Selskap>) -> Result<Sjekk, String> {
    let r = les_regnskap(regnskap_md)?;
    let renteoversikt = renteoversikt(&r.rentebegrensning)?;
    let (aapning, merknader) = aapningsbalanse(&r, selskap)?;
    let spor = bygg_spor(&r, selskap)?;
    let mut avvik = egenkontroll(&r, &aapning);
    if let Some(selskap) = selskap {
        avvik.extend(nedskrivning_mot_eierposter(&r, selskap)?);
        avvik.extend(kapitalforhoyelse_mot_selskap(r.aar, &spor, selskap)?);
        avvik.extend(tilbakebetaling_mot_selskap(r.aar, &spor, selskap));
    }
    let mut tilstander = vec![Tilstand::ny(&aapning)];
    let mut journal = Vec::new();
    let mut feil = tilstander[0].brutt_invariant().map(|navn| (navn, tr!("i åpningsbalansen")));
    if feil.is_none() {
        for (n, p) in spor.iter().enumerate() {
            let Some((neste, bilag)) = tilstander[n].utfoer(&p.hendelse) else {
                avvik.push(tr!("Modellen tillater ikke hendelse {nr}: {hendelse}. {grunn}", nr = n + 1, hendelse = beskriv(p), grunn = hvorfor(&tilstander[n], &p.hendelse)));
                break;
            };
            journal.extend(bilag.into_iter().map(|b| (n + 1, b)));
            feil = neste.brutt_invariant().map(|navn| (navn, tr!("etter hendelse {nr}: {hendelse}", nr = n + 1, hendelse = beskriv(p))));
            tilstander.push(neste);
            if feil.is_some() {
                break;
            }
        }
    }
    let mut beregnet = Vec::new();
    let mut skatt_i_oere = false;
    if let Some((navn, hvor)) = feil {
        let forklaring = match navn {
            "Proevebalanse" => tr!("Hovedboken går ikke i null (debet er ulik kredit)."),
            "BalansenGaarOpp" => tr!("Balansen går ikke opp: sum eiendeler er ulik sum egenkapital og gjeld."),
            _ => tr!("Regelen {navn} i modellen er brutt.", navn),
        };
        avvik.push(tr!("{forklaring} Det skjedde {hvor}.", forklaring, hvor));
    } else if tilstander.len() == spor.len() + 1 {
        beregnet = tilstander[spor.len()].beregnet();
        let feil = ulike(&r, &beregnet);
        if let Some(Hendelse::Aarsslutt { ubetalt, .. }) = spor.last().map(|p| &p.hendelse) {
            skatt_i_oere = avvik.is_empty() && !feil.is_empty() && ulike(&r, &med_skatt_i_oere(&beregnet, &tilstander[spor.len() - 1], *ubetalt)).is_empty();
        }
        avvik.extend(feil.into_iter().map(|(felt, oppgitt, modell)| tr!("{linje}: regnskap.md har {oppgitt}, modellen gir {modell}.", linje = etikett(felt), oppgitt = kr(oppgitt), modell = kr(modell))));
        avvik.extend(renteoversikt_mot_regnskapet(renteoversikt.as_ref(), &beregnet));
    }
    let (laan_kortsiktig, selskapslaan_kortsiktig) = (er_kortsiktig(&r.balanse, 1, LAAN_KORTSIKTIG_RAD), er_kortsiktig(&r.balanse, 1, SELSKAPSLAAN_KORTSIKTIG_RAD));
    Ok(Sjekk { aar: r.aar, navn: r.navn, aapning, spor, tilstander, journal, beregnet, avvik, merknader, laan_kortsiktig, selskapslaan_kortsiktig, selskapslaan_konsern: r.selskapslaan_konsern, renteoversikt, skatt_i_oere })
}
