//! Siden «Send inn»: hva som kan sendes, hvor hvert dokument står, kvitteringene, oppsettet
//! for Maskinporten og bekreftelsen eieren skriver før noe sendes. Kjernens innsending
//! (`kjerne::send` og vennene) er det som faktisk gjør noe; dette er det et vindu trenger
//! rundt den.

use std::path::Path;

use crate::kjerne::{self, Sendes};
use crate::sending::maskinporten::Klientdata;
use crate::sending::{oppsett as mp, Foresporsel, Miljo, Svar, Transport};
use crate::utseende::Utseende;
use crate::{laas, tr};

use super::{t, tf};

/// Det som kan sendes fra siden.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hva {
    Aksjonaerregister,
    Aarsregnskap,
    Skattemelding,
}

pub const ALLE: [Hva; 3] = [Hva::Aksjonaerregister, Hva::Aarsregnskap, Hva::Skattemelding];

impl Hva {
    /// Navnet i filnavnene og kvitteringen: det samme på alle språk.
    pub fn navn(self) -> &'static str {
        match self {
            Hva::Aksjonaerregister => "aksjonaerregister",
            Hva::Aarsregnskap => "aarsregnskap",
            Hva::Skattemelding => "skattemelding",
        }
    }

    pub fn fra_navn(navn: &str) -> Option<Hva> {
        ALLE.into_iter().find(|h| h.navn() == navn)
    }

    /// Det kjernen kan sende i dag. `None`: kommer.
    fn i_kjernen(self) -> Option<Sendes> {
        match self {
            Hva::Aksjonaerregister => Some(Sendes::Aksjonaerregister),
            Hva::Aarsregnskap => Some(Sendes::Aarsregnskap),
            Hva::Skattemelding => Some(Sendes::Skattemelding),
        }
    }

    pub fn tittel(self, u: &Utseende) -> String {
        t(u, &format!("send.{}", self.navn()))
    }

    /// Hvem det går til, og hva som skjer etterpå.
    pub fn til(self, u: &Utseende) -> String {
        t(u, &format!("send.{}.til", self.navn()))
    }

    pub fn mottaker(self) -> String {
        if self == Hva::Aarsregnskap { tr!("Regnskapsregisteret") } else { tr!("Skatteetaten") }
    }
}

/// Om en ting kan sendes nå.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Klar {
    /// Organisasjonsnummeret og filene som sendes, hovedskjemaet først, og avtrykket av dem,
    /// som følger med til [`send`].
    Ja { org: String, filer: Vec<String>, avtrykk: String },
    /// Grunnen, med kjernens ord. Ingenting er sendt.
    Sperret(String),
    /// Kjernen kan ikke sende dette ennå.
    Kommer,
}

/// Kontrollen før sending: `kjerne::kan_sendes`, med porten for produksjon.
pub fn klar(rot: &Path, aar: i32, hva: Hva, miljo: Miljo, u: &Utseende) -> Klar {
    let Some(sendes) = hva.i_kjernen() else { return Klar::Kommer };
    if laas::er_laast(rot, aar) {
        return Klar::Sperret(tr!("{aar} er låst: året er allerede sendt inn og bekreftet. Ingenting er sendt.", aar));
    }
    if sendes_annet_sted(rot, aar) {
        return Klar::Sperret(t(u, "send.annet_sted"));
    }
    match kjerne::kan_sendes(rot, aar, sendes, miljo) {
        Ok(f) => Klar::Ja { org: f.org_nummer, filer: filer(rot, aar, hva), avtrykk: f.avtrykk },
        Err(grunn) => Klar::Sperret(grunn),
    }
}

/// Hvordan en sending gikk, når den først kom i gang.
#[derive(Debug, Clone, Default)]
pub struct Utfall {
    /// Journalen og utfallet, slik kjernen sier det.
    pub linjer: Vec<String>,
    /// Det som gikk galt. Tom når alt gikk.
    pub avvik: Vec<String>,
    /// Adressen der eieren signerer, etter årsregnskapet.
    pub innboks: Option<String>,
    /// Et kall med innholdet fikk ikke svar: det kan ha kommet fram likevel.
    pub usikker: bool,
}

/// Sender én ting. `si` får en linje for hvert kall så snart svaret er kommet.
/// `bekreftelse` er det eieren skrev, og kjernen avgjør om det holder. `sett` er avtrykket
/// fra [`klar`] da eieren ble spurt.
/// `Err`: ingenting er sendt.
#[allow(clippy::too_many_arguments)]
pub fn send(rot: &Path, aar: i32, hva: Hva, bekreftelse: &str, sett: &str, klient: &Klientdata, miljo: Miljo, transport: &mut dyn Transport, si: &dyn Fn(String), u: &Utseende) -> Result<Utfall, String> {
    let Some(sendes) = hva.i_kjernen() else { return Err(tr!("Skattemeldingen kan ikke sendes fra Ekorn ennå. Ingenting er sendt.")) };
    if sendes_annet_sted(rot, aar) {
        return Err(t(u, "send.annet_sted"));
    }
    let mut meldende = Meldende { indre: transport, si };
    let k = kjerne::send(rot, aar, sendes, bekreftelse, sett, klient, miljo, &mut meldende)?;
    let innboks = (hva == Hva::Aarsregnskap && k.avvik.is_empty()).then(|| miljo.altinn_innboks().to_string());
    let usikker = kjerne::sendestatus(rot, aar, sendes) == kjerne::Sendestatus::Usikker;
    Ok(Utfall { linjer: k.linjer, avvik: k.avvik, innboks, usikker })
}

/// Om året sendes fra et annet vindu eller terminalen nå: kjernens lås for sending.
pub fn sendes_annet_sted(rot: &Path, aar: i32) -> bool {
    crate::sending::tilstand::pagaar(&rot.join(aar.to_string()).join("innsending")).is_some_and(|p| !p.foreldet())
}

/// Det et vindu vet som ikke står på disk: hva det selv sender nå. Resten (usikker,
/// sendt) fører kjernen.
#[derive(Debug, Default, Clone)]
pub struct Lokalt {
    pub sender: Option<(i32, Hva)>,
}

/// Statusen til én ting, de fem tilstandene i tla/Innsending.tla.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    Sender,
    /// Svaret kom ikke fram: eieren ser etter i Altinn-innboksen.
    Usikker,
    IkkeSendt,
    SendtMenEndret(Kvittering),
    Sendt(Kvittering),
}

impl Status {
    /// Navnet i hjelpeprogrammets tilstand.
    pub fn navn(&self) -> &'static str {
        match self {
            Status::Sender => "sender",
            Status::Usikker => "usikker",
            Status::IkkeSendt => "ikke_sendt",
            Status::SendtMenEndret(_) => "sendt_men_endret",
            Status::Sendt(_) => "sendt",
        }
    }

    pub fn kvittering(&self) -> Option<&Kvittering> {
        match self {
            Status::Sendt(k) | Status::SendtMenEndret(k) => Some(k),
            _ => None,
        }
    }
}

/// Kjernens status (`kjerne::sendestatus`), med detaljene fra kvitteringen.
pub fn status(rot: &Path, aar: i32, hva: Hva, lokalt: &Lokalt) -> Status {
    use kjerne::Sendestatus as S;
    if lokalt.sender == Some((aar, hva)) {
        return Status::Sender;
    }
    let Some(sendes) = hva.i_kjernen() else { return Status::IkkeSendt };
    let kv = || kvittering(rot, aar, hva).unwrap_or(Kvittering { miljo: Miljo::Test, tid: String::new(), referanse: None, endret: false });
    match kjerne::sendestatus(rot, aar, sendes) {
        S::Sender => Status::Sender,
        S::Usikker => Status::Usikker,
        S::IkkeSendt => Status::IkkeSendt,
        S::SendtMenEndret => Status::SendtMenEndret(Kvittering { endret: true, ..kv() }),
        S::Sendt => Status::Sendt(kv()),
    }
}

/// Eieren har sett etter i Altinn: `ligger_der` er om innsendingen kom fram. Kjernen
/// skriver svaret, så det huskes også når vinduet lukkes.
pub fn avklar_usikker(rot: &Path, aar: i32, hva: Hva, ligger_der: bool) -> Result<Vec<String>, String> {
    let Some(sendes) = hva.i_kjernen() else { return Ok(Vec::new()) };
    kjerne::avklar_usikker(rot, aar, sendes, ligger_der).map(|k| k.linjer.into_iter().chain(k.avvik).collect())
}

/// Om knappen «Send» skal stå. Årsregnskapet sendes aldri på nytt: etter en kvittering
/// rettes det i Altinn.
pub fn kan_sendes_igjen(hva: Hva, status: &Status) -> bool {
    match status {
        Status::IkkeSendt => true,
        Status::Sender | Status::Usikker => false,
        Status::Sendt(_) | Status::SendtMenEndret(_) => hva != Hva::Aarsregnskap,
    }
}

/// Statusen i én kort linje, til årskortet: sendt, lastet opp til signering og levert er
/// tre forskjellige ting, og en prøve mot testmiljøet er ingen av dem.
pub fn kort_status(hva: Hva, status: &Status) -> String {
    let dok = match hva {
        Hva::Aksjonaerregister => tr!("Aksjonærregisteroppgaven"),
        Hva::Aarsregnskap => tr!("Årsregnskapet"),
        Hva::Skattemelding => tr!("Skattemeldingen"),
    };
    let dag = |k: &Kvittering| k.tid.split_whitespace().next().unwrap_or_default().to_string();
    match status {
        Status::Sender => tr!("{dok}: sendes nå.", dok),
        Status::Usikker => tr!("{dok}: usikkert om den kom fram. Se i Altinn-innboksen.", dok),
        Status::IkkeSendt => tr!("{dok}: ikke sendt.", dok),
        Status::Sendt(k) | Status::SendtMenEndret(k) if k.miljo == Miljo::Test => tr!("{dok}: prøvd mot testmiljøet, ikke levert.", dok),
        Status::SendtMenEndret(k) => tr!("{dok}: sendt {dag}, men filene er endret etterpå.", dok, dag = dag(k)),
        Status::Sendt(k) if hva == Hva::Aarsregnskap => tr!("{dok}: lastet opp {dag}. Levert først når du har signert i Altinn.", dok, dag = dag(k)),
        Status::Sendt(k) if hva == Hva::Skattemelding => tr!("{dok}: lastet opp {dag}. Levert først når du har trykket «Send inn» i Altinn.", dok, dag = dag(k)),
        Status::Sendt(k) => tr!("{dok}: sendt {dag}.", dok, dag = dag(k)),
    }
}

/// Merket ved navnet på raden: teksten, og hvordan det vises (`dim`, `accent`, `warning`
/// eller `success`).
pub fn merke(klar: &Klar, status: &Status, u: &Utseende) -> (String, &'static str) {
    match (klar, status) {
        (Klar::Kommer, _) => (t(u, "send.kommer"), "dim"),
        (_, Status::Sender) => (t(u, "send.sendes_naa"), "accent"),
        (_, Status::Usikker) => (t(u, "send.usikker"), "warning"),
        (_, Status::SendtMenEndret(_)) => (t(u, "send.endret"), "warning"),
        (_, Status::Sendt(k)) if k.miljo == Miljo::Test => (t(u, "send.proevd"), "dim"),
        (_, Status::Sendt(_)) => (t(u, "send.sendt"), "success"),
        (Klar::Sperret(_), Status::IkkeSendt) => (t(u, "send.ikke_klar"), "warning"),
        (Klar::Ja { .. }, Status::IkkeSendt) => (t(u, "send.ikke_sendt"), "dim"),
    }
}

/// Linja om forrige sending: når, hvor, og referansen.
pub fn kvitteringslinje(hva: Hva, k: &Kvittering, u: &Utseende) -> String {
    let linje = if k.tid.is_empty() {
        t(u, "send.sett_i_altinn")
    } else if hva == Hva::Aarsregnskap {
        tf(u, "send.lastet_opp", &[("tid", &k.tid), ("miljo", &k.miljo.vist())])
    } else {
        tf(u, "send.sendt_da", &[("tid", &k.tid), ("miljo", &k.miljo.vist())])
    };
    match &k.referanse {
        Some(r) => format!("{linje} {}", tf(u, "send.referanse", &[("referanse", r)])),
        None => linje,
    }
}

/// Det som står i dialogen før noe sendes: tittelen, teksten med filene, og hva eieren
/// skal skrive. I testmiljøet skrives `send`, i produksjon organisasjonsnummeret.
pub struct Bekreftelse {
    pub tittel: String,
    pub tekst: String,
    pub felt: String,
    pub knapp: String,
    /// Produksjon: knappen er en advarsel, ikke den vanlige.
    pub ekte: bool,
}

pub fn bekreftelse(aar: i32, hva: Hva, miljo: Miljo, org: &str, filer: &[String], u: &Utseende) -> Bekreftelse {
    // Advarselen er Ekorns egen, og kan ikke byttes ut i look.json.
    let mut tekst = if miljo == Miljo::Prod {
        tr!("Dette er den ekte innsendingen til {mottaker}. Den kan ikke angres. Skriv organisasjonsnummeret {org} for å sende.", mottaker = hva.mottaker(), org)
    } else {
        tf(u, "send.bekreft.test", &[("mottaker", &hva.mottaker())])
    };
    tekst += &format!("\n\n{}\n{}", tf(u, "send.filer", &[("aar", &aar.to_string())]), filer.iter().map(|f| format!("•  {f}")).collect::<Vec<_>>().join("\n"));
    if hva == Hva::Aksjonaerregister && miljo == Miljo::Test {
        tekst += &format!("\n\n{}", tr!("Merk: filene inneholder fødselsnumrene fra selskap.yaml. Testmiljøet skal bare ha syntetiske personer og selskaper (fra Tenor). Avbryt hvis dette er selskapets ekte opplysninger."));
    }
    Bekreftelse {
        tittel: tf(u, "send.bekreft.tittel", &[("hva", &hva.tittel(u))]),
        tekst: super::tekst::uten_fnr(&tekst),
        felt: if miljo == Miljo::Prod { t(u, "send.bekreft.felt.prod") } else { t(u, "send.bekreft.felt") },
        knapp: t(u, "send.knapp"),
        ekte: miljo == Miljo::Prod,
    }
}

/// Det som står i `kvittering_<hva>.json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kvittering {
    pub miljo: Miljo,
    /// Tiden slik den vises: 19.12.2026 kl. 11.12, i maskinens tidssone.
    pub tid: String,
    pub referanse: Option<String>,
    /// Filene i innsending/ er endret etter at kvitteringen ble skrevet.
    pub endret: bool,
}

/// Kvitteringen for forrige sending, hvis det finnes en.
pub fn kvittering(rot: &Path, aar: i32, hva: Hva) -> Option<Kvittering> {
    let mappe = rot.join(aar.to_string()).join("innsending");
    let j: serde_json::Value = serde_json::from_str(&crate::trygt::les(rot, mappe.join(format!("kvittering_{}.json", hva.navn()))).ok()?).ok()?;
    let miljo = if j["miljo"] == "produksjon" { Miljo::Prod } else { Miljo::Test };
    let tid = j["tid"].as_str().map(vis_tid).unwrap_or_default();
    // Et eget felt hvis kjernen skriver det, ellers id-en i svaret.
    let referanse = j["referanse"].as_str().map(str::to_string).or_else(|| j["svar"].as_array().into_iter().flatten().filter_map(|s| s.as_str()).find_map(referanse_i));
    let endret = j["filer"].as_object().is_some_and(|filer| filer.iter().any(|(navn, sum)| laas::sha256(&mappe.join(navn)).ok().as_deref() != sum.as_str()));
    Some(Kvittering { miljo, tid, referanse, endret })
}

/// Forsendelses-id-en i Skatteetatens svar, slik kjernen skriver det på bokmål.
fn referanse_i(linje: &str) -> Option<String> {
    let (_, rest) = linje.split_once("forsendelses-id ")?;
    let id: String = rest.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '-').collect();
    (!id.is_empty()).then_some(id)
}

/// `20261219T101200Z` som 19.12.2026 kl. 11.12 i maskinens tidssone.
fn vis_tid(utc: &str) -> String {
    match chrono::NaiveDateTime::parse_from_str(utc, "%Y%m%dT%H%M%SZ") {
        Ok(t) => {
            let lokal = t.and_utc().with_timezone(&chrono::Local);
            tr!("{dato} kl. {klokka}", dato = lokal.format("%d.%m.%Y"), klokka = lokal.format("%H.%M"))
        }
        Err(_) => utc.to_string(),
    }
}

/// Filene i innsending/ som hører til en ting, hovedskjemaet først.
pub fn filer(rot: &Path, aar: i32, hva: Hva) -> Vec<String> {
    let start = format!("{}_{aar}_", hva.navn());
    let mut ut: Vec<String> = std::fs::read_dir(rot.join(aar.to_string()).join("innsending")).into_iter().flatten().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.starts_with(&start) && n.ends_with(".xml")).collect();
    ut.sort_by_key(|n| (!n.contains("hovedskjema") && !n.ends_with("_skattemelding.xml"), n.len(), n.clone()));
    ut
}

/// Om året har filer å sende: da står knappen «Send inn» på årskortet.
pub fn har_filer(rot: &Path, aar: i32) -> bool {
    ALLE.iter().any(|h| !filer(rot, aar, *h).is_empty())
}

/// Om alle tre dokumentene er sendt til produksjon, med filene slik de er nå.
pub fn sendt_paa_ordentlig(rot: &Path, aar: i32) -> bool {
    ALLE.iter().all(|h| kvittering(rot, aar, *h).is_some_and(|k| k.miljo == Miljo::Prod && !k.endret))
}

/// Om det eieren skrev i bekreftelsen er det som kreves: `send` i testmiljøet, og
/// organisasjonsnummeret i produksjon.
pub fn bekreftet(miljo: Miljo, org: &str, skrevet: &str) -> bool {
    match miljo {
        Miljo::Test => skrevet.trim().eq_ignore_ascii_case("send"),
        Miljo::Prod => {
            let sifre: String = skrevet.chars().filter(|c| !c.is_whitespace()).collect();
            !org.is_empty() && sifre == org
        }
    }
}

/// Hvor langt oppsettet for Maskinporten er kommet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Oppsett {
    IngenNoekkel,
    /// Nøkkelen finnes, men klient-ID-en eller kid mangler, eller fila er gal.
    Ufullstendig(String),
    Klar { klient_id: String, miljo: Miljo },
}

pub fn oppsett(mappe: &Path) -> Oppsett {
    if !mappe.join(mp::NOEKKELFIL).exists() {
        return Oppsett::IngenNoekkel;
    }
    match mp::les(mappe) {
        // Nøkkelen selv blir ikke med videre.
        Ok((k, miljo)) => Oppsett::Klar { klient_id: k.klient_id, miljo },
        Err(e) => Oppsett::Ufullstendig(e),
    }
}

/// Lager nøkkelparet til Maskinporten. En nøkkel overskrives aldri.
pub fn lag_noekkel(mappe: &Path) -> Result<String, String> {
    use super::tekst::kort_sti;
    mp::ny_noekkel(mappe).map(|fil| tr!("Nøkkelen er laget. Last opp den offentlige delen i Digdirs selvbetjening: {fil}. Den private delen blir liggende i {mappe}, og skal aldri deles eller legges i regnskapsmappa.", fil = kort_sti(&fil), mappe = kort_sti(mappe)))
}

/// Lagrer klient-ID-en og nøkkel-ID-en fra Digdir.
pub fn lagre_klient(mappe: &Path, klient_id: &str, kid: &str) -> Result<String, String> {
    mp::lagre_klient(mappe, klient_id, kid).map(|fil| tr!("Lagret i {fil}. Prøv innloggingen.", fil = super::tekst::kort_sti(&fil)))
}

/// Bytter miljøet det sendes til. Ingenting sendes.
pub fn bytt_miljo(mappe: &Path, ny: Miljo) -> Result<String, String> {
    mp::sett_miljo(mappe, ny).map(|_| tr!("Fra nå sender Ekorn til {miljo}. Ingenting er sendt. Prøv innloggingen.", miljo = ny.vist()))
}

/// Spørsmålet før det byttes til produksjon: (tittel, tekst, knapp).
pub fn til_produksjon_spoersmaal() -> (String, String, String) {
    (
        tr!("Bytte til produksjon?"),
        tr!("Da går innsendingene til myndighetene på ordentlig. Produksjon trenger en egen klient fra Digdirs vanlige selvbetjening (ikke testmiljøets), med samme offentlige nøkkel. Lagre klient-ID-en og nøkkel-ID-en derfra etterpå hvis de er andre. Før hver sending skriver du fortsatt organisasjonsnummeret."),
        tr!("Bytt til produksjon"),
    )
}

/// Den første linja mens noe sendes.
pub fn sender_til(hva: Hva, miljo: Miljo) -> String {
    tr!("Sender til {mottaker} ({miljo}) …", mottaker = hva.mottaker(), miljo = miljo.vist())
}

/// Linja mens innloggingen prøves.
pub fn proever_innlogging(miljo: Miljo) -> String {
    tr!("Prøver innloggingen i Maskinporten ({miljo}) …", miljo = miljo.vist())
}

/// Logger inn i Maskinporten uten å sende noe til myndighetene.
pub fn proev_innlogging(klient: &Klientdata, miljo: Miljo, transport: &mut dyn Transport) -> Result<String, String> {
    let k = kjerne::maskinporten_test(klient, miljo, transport);
    let mut linjer = k.linjer;
    linjer.extend(k.avvik.iter().cloned());
    if k.avvik.is_empty() { Ok(linjer.join("\n")) } else { Err(linjer.join("\n")) }
}

/// Utfallet som ett svar: journalen, og avvikene som punkter.
pub fn som_svar(u: &Utfall) -> Result<String, String> {
    let mut alt = u.linjer.clone();
    alt.extend(u.avvik.iter().map(|a| format!("- {a}")));
    if u.avvik.is_empty() { Ok(alt.join("\n")) } else { Err(alt.join("\n")) }
}

/// Overskriften over feltene når klienten er satt opp fra før.
pub fn endre_klient() -> String {
    tr!("Endre klient-ID og nøkkel-ID")
}

/// «Til Skatteetaten».
pub fn til_mottaker(hva: Hva) -> String {
    tr!("Til {mottaker}", mottaker = hva.mottaker())
}

/// Navnene på de to miljøene i valget: (testmiljøet, produksjon), og ledeteksten foran.
pub fn miljovalg() -> (String, String, String) {
    (tr!("Sender til:"), tr!("Testmiljøet"), tr!("Produksjon"))
}

/// En transport som sier fra om hvert kall når svaret er kommet, uten innhold, token
/// eller spørrestreng.
struct Meldende<'a> {
    indre: &'a mut dyn Transport,
    si: &'a dyn Fn(String),
}

fn tjeneste(url: &str) -> &'static str {
    let vert = url.split("://").nth(1).unwrap_or("").split('/').next().unwrap_or("");
    if vert.contains("maskinporten") {
        "Maskinporten"
    } else if vert.contains("altinn") {
        "Altinn"
    } else {
        "Skatteetaten"
    }
}

impl Transport for Meldende<'_> {
    fn send(&mut self, f: &Foresporsel) -> Result<Svar, String> {
        let svar = self.indre.send(f);
        let (tjeneste, metode, url) = (tjeneste(&f.url), f.metode.as_str(), f.url.split('?').next().unwrap_or(""));
        (self.si)(match &svar {
            Ok(s) => tr!("{tjeneste}: {metode} {url}: HTTP {status}", tjeneste, metode, url, status = s.status),
            Err(_) => tr!("{tjeneste}: {metode} {url}: ikke noe svar", tjeneste, metode, url),
        });
        svar
    }
}

#[cfg(test)]
mod tester {
    use super::*;
    use crate::sending::falsk::Falsk;
    use std::cell::RefCell;
    use std::fs;

    fn u() -> Utseende {
        Utseende::default()
    }

    /// Årskortet: sendt, lastet opp til signering og en prøve er tre forskjellige ting.
    #[test]
    fn kortstatusen_skiller_proeve_opplasting_og_sendt() {
        crate::sprak::med(crate::sprak::Sprak::Nb, || {
            let k = |miljo| Kvittering { miljo, tid: "19.01.2027 kl. 11.12".into(), referanse: None, endret: false };
            let s = |h, st: Status| kort_status(h, &st);
            assert!(s(Hva::Aksjonaerregister, Status::Sendt(k(Miljo::Prod))).ends_with("sendt 19.01.2027."));
            assert!(s(Hva::Aksjonaerregister, Status::Sendt(k(Miljo::Test))).contains("ikke levert"));
            assert!(s(Hva::Aksjonaerregister, Status::SendtMenEndret(k(Miljo::Test))).contains("ikke levert"));
            let aars = s(Hva::Aarsregnskap, Status::Sendt(k(Miljo::Prod)));
            assert!(aars.contains("lastet opp 19.01.2027") && aars.contains("signert"), "{aars}");
            assert!(s(Hva::Skattemelding, Status::SendtMenEndret(k(Miljo::Prod))).contains("endret etterpå"));
            assert!(s(Hva::Skattemelding, Status::IkkeSendt).contains("ikke sendt"));
            assert!(s(Hva::Aarsregnskap, Status::Usikker).contains("Altinn-innboksen"));
        });
    }

    const SELSKAP: &str = include_str!("../../../../selskap.example.yaml");
    const BANK: &str = include_str!("../../../../bankeksport.example.csv");

    fn svar(rot: &Path, valg: &str, felt: &[(&str, &str)]) {
        let s = kjerne::veiviser_naa(rot, 2025).unwrap().neste.expect("et spørsmål venter");
        if let kjerne::Svarutfall::Avvist(f) = kjerne::veiviser_svar(rot, 2025, &s, valg, felt).unwrap() {
            panic!("avvist: {f}");
        }
    }

    /// Et år med filene til myndighetene, som i kjernens egne tester.
    fn klart_aar() -> tempfile::TempDir {
        let t = tempfile::tempdir().unwrap();
        let rot = t.path();
        fs::create_dir(rot.join("2025")).unwrap();
        fs::write(rot.join("selskap.yaml"), SELSKAP).unwrap();
        fs::write(rot.join("2025/bankeksport.csv"), BANK).unwrap();
        svar(rot, "ingen", &[]);
        svar(rot, "tall", &[("andre_driftskostnader", "100")]);
        svar(rot, "stemmer", &[]);
        svar(rot, "laan_inn", &[]);
        svar(rot, "vedtatt", &[("vedtaksdato", "2025-06-01"), ("slag", "ordinaert"), ("fjor_godkjent", "2025-06-01")]);
        svar(rot, "nei", &[]);
        svar(rot, "nei", &[]);
        svar(rot, "ja", &[]);
        svar(rot, "langsiktig", &[]);
        svar(rot, "oppgi", &[("belop", "67413")]);
        svar(rot, "ingen", &[]);
        svar(rot, "ingen", &[]);
        assert!(kjerne::veiviser_skriv(rot, 2025, false, "2026-02-01").unwrap().avvik.is_empty());
        kjerne::skriv_protokoll(rot, 2025, "20.05.2026").unwrap();
        kjerne::skriv_config(rot, 2025, Some(5_000_000), None).unwrap();
        kjerne::skriv_innsending(rot, 2025, None, None, "2026-12-18").unwrap();
        t
    }

    fn klient() -> Klientdata {
        Klientdata { klient_id: "k".into(), kid: "kid".into(), privat_pem: crate::sending::maskinporten::ny_noekkel(2048).unwrap().privat_pem }
    }

    fn sett(rot: &Path, hva: Hva) -> String {
        match klar(rot, 2025, hva, Miljo::Test, &u()) {
            Klar::Ja { avtrykk, .. } => avtrykk,
            _ => String::new(),
        }
    }

    #[test]
    fn bekreftelsen_krever_send_i_test_og_org_nummeret_i_produksjon() {
        assert!(bekreftet(Miljo::Test, "123456789", "send"));
        assert!(bekreftet(Miljo::Test, "123456789", " Send "));
        for galt in ["", "sen", "send inn", "ja", "123456789"] {
            assert!(!bekreftet(Miljo::Test, "123456789", galt), "{galt}");
        }
        assert!(bekreftet(Miljo::Prod, "123456789", "123456789"));
        assert!(bekreftet(Miljo::Prod, "123456789", "123 456 789"));
        for galt in ["send", "", "12345678", "1234567890", "987654321"] {
            assert!(!bekreftet(Miljo::Prod, "123456789", galt), "{galt}");
        }
        assert!(!bekreftet(Miljo::Prod, "", ""), "uten org.nr. sendes ingenting til produksjon");
    }

    #[test]
    fn status_leses_fra_kvitteringen_og_merker_endrede_filer() {
        crate::sprak::med(crate::sprak::Sprak::Nb, || {
            let t = klart_aar();
            let rot = t.path();
            assert_eq!(kvittering(rot, 2025, Hva::Aksjonaerregister), None);
            assert!(har_filer(rot, 2025));
            assert_eq!(filer(rot, 2025, Hva::Aksjonaerregister), ["aksjonaerregister_2025_123456789_hovedskjema.xml", "aksjonaerregister_2025_123456789_underskjema_1.xml"]);
            let Klar::Ja { org, filer: sendes, .. } = klar(rot, 2025, Hva::Aksjonaerregister, Miljo::Test, &u()) else { panic!("skal være klar") };
            assert_eq!((org.as_str(), sendes.len()), ("123456789", 2));
            // Med den falske transporten: hvert kall meldes mens det skjer, og kvitteringen skrives.
            let mut falsk = Falsk::default();
            let underveis = RefCell::new(Vec::new());
            let si = |l: String| underveis.borrow_mut().push(l);
            let ut = send(rot, 2025, Hva::Aksjonaerregister, "send", &sett(rot, Hva::Aksjonaerregister), &klient(), Miljo::Test, &mut falsk, &si, &u()).unwrap();
            assert!(ut.avvik.is_empty() && ut.innboks.is_none(), "{:?}", ut.avvik);
            assert_eq!(underveis.borrow().len(), falsk.kall.len());
            assert_eq!(underveis.borrow()[0], "Maskinporten: POST https://test.maskinporten.no/token: HTTP 200");
            assert!(falsk.kall.iter().all(|(_, url)| url.contains("test.maskinporten.no") || url.contains("api-test.sits.no")), "bare testmiljøet: {:?}", falsk.kall);
            assert!(ut.linjer.iter().any(|l| l.contains("Maskinporten: innlogging")), "journalen fra kjernen: {:?}", ut.linjer);
            let k = kvittering(rot, 2025, Hva::Aksjonaerregister).expect("kvittering");
            assert_eq!((k.miljo, k.referanse.as_deref(), k.endret), (Miljo::Test, Some("f-2025-1"), false));
            assert!(k.tid.contains(" kl. ") && k.tid.len() >= 16, "{}", k.tid);
            // Produksjon er sperret av kjernen.
            assert!(matches!(klar(rot, 2025, Hva::Aksjonaerregister, Miljo::Prod, &u()), Klar::Sperret(g) if g.contains("produksjon")));
            // En fil som endres etterpå, gjør kvitteringen gammel.
            fs::write(rot.join("2025/innsending/aksjonaerregister_2025_123456789_underskjema_1.xml"), "<endret/>").unwrap();
            assert!(kvittering(rot, 2025, Hva::Aksjonaerregister).unwrap().endret);
            assert_ne!(klar(rot, 2025, Hva::Skattemelding, Miljo::Test, &u()), Klar::Kommer, "skattemeldingen sendes fra kjernen");
        });
    }

    #[test]
    fn de_fem_tilstandene_og_hva_som_kan_sendes_paa_nytt() {
        let t = klart_aar();
        let rot = t.path();
        let mut lokalt = Lokalt::default();
        assert_eq!(status(rot, 2025, Hva::Aksjonaerregister, &lokalt), Status::IkkeSendt);
        lokalt.sender = Some((2025, Hva::Aksjonaerregister));
        assert_eq!(status(rot, 2025, Hva::Aksjonaerregister, &lokalt), Status::Sender);
        assert_eq!(status(rot, 2025, Hva::Aarsregnskap, &lokalt), Status::IkkeSendt, "bare det som sendes");
        lokalt.sender = None;

        // Bekreftelsen fikk ikke svar: det kan ha kommet fram, og eieren ser etter i Altinn.
        let mut falsk = Falsk { uten_svar: Some("/bekreft"), ..Falsk::default() };
        let ut = send(rot, 2025, Hva::Aksjonaerregister, "send", &sett(rot, Hva::Aksjonaerregister), &klient(), Miljo::Test, &mut falsk, &|_| {}, &u()).unwrap();
        assert!(ut.usikker && !ut.avvik.is_empty(), "{ut:?}");
        let s = status(rot, 2025, Hva::Aksjonaerregister, &lokalt);
        assert_eq!(s, Status::Usikker);
        assert!(!kan_sendes_igjen(Hva::Aksjonaerregister, &s), "ikke send på nytt før eieren har sett etter");
        avklar_usikker(rot, 2025, Hva::Aksjonaerregister, false).unwrap();
        assert_eq!(status(rot, 2025, Hva::Aksjonaerregister, &lokalt), Status::IkkeSendt, "svaret huskes av kjernen");
        let mut falsk = Falsk { uten_svar: Some("/bekreft"), ..Falsk::default() };
        send(rot, 2025, Hva::Aksjonaerregister, "send", &sett(rot, Hva::Aksjonaerregister), &klient(), Miljo::Test, &mut falsk, &|_| {}, &u()).unwrap();
        avklar_usikker(rot, 2025, Hva::Aksjonaerregister, true).unwrap();
        assert!(matches!(status(rot, 2025, Hva::Aksjonaerregister, &lokalt), Status::Sendt(_)));

        // Innloggingen uten svar er ikke usikker: ingenting av innholdet er sendt.
        let mut falsk = Falsk { uten_svar: Some("/token"), ..Falsk::default() };
        assert!(!send(rot, 2025, Hva::Aksjonaerregister, "send", &sett(rot, Hva::Aksjonaerregister), &klient(), Miljo::Test, &mut falsk, &|_| {}, &u()).unwrap().usikker);

        // Sendt, og så endret.
        send(rot, 2025, Hva::Aksjonaerregister, "send", &sett(rot, Hva::Aksjonaerregister), &klient(), Miljo::Test, &mut Falsk::default(), &|_| {}, &u()).unwrap();
        let s = status(rot, 2025, Hva::Aksjonaerregister, &lokalt);
        assert!(matches!(&s, Status::Sendt(k) if k.miljo == Miljo::Test));
        assert!(kan_sendes_igjen(Hva::Aksjonaerregister, &s));
        fs::write(rot.join("2025/innsending/aksjonaerregister_2025_123456789_hovedskjema.xml"), "<endret/>").unwrap();
        let s = status(rot, 2025, Hva::Aksjonaerregister, &lokalt);
        assert!(matches!(s, Status::SendtMenEndret(_)));
        assert!(kan_sendes_igjen(Hva::Aksjonaerregister, &s));
        // Årsregnskapet sendes aldri på nytt etter en kvittering.
        let k = Kvittering { miljo: Miljo::Test, tid: String::new(), referanse: None, endret: false };
        assert!(kan_sendes_igjen(Hva::Aarsregnskap, &Status::IkkeSendt));
        for s in [Status::Sendt(k.clone()), Status::SendtMenEndret(k), Status::Usikker, Status::Sender] {
            assert!(!kan_sendes_igjen(Hva::Aarsregnskap, &s), "{s:?}");
        }
    }

    #[test]
    fn et_laast_aar_sendes_ikke() {
        crate::sprak::med(crate::sprak::Sprak::Nb, || {
            let t = klart_aar();
            let rot = t.path();
            fs::write(rot.join("2025").join(laas::LAASFIL), "{}").unwrap();
            assert!(matches!(klar(rot, 2025, Hva::Aksjonaerregister, Miljo::Test, &u()), Klar::Sperret(g) if g.contains("låst")));
            let mut falsk = Falsk::default();
            assert!(send(rot, 2025, Hva::Aksjonaerregister, "send", &sett(rot, Hva::Aksjonaerregister), &klient(), Miljo::Test, &mut falsk, &|_| {}, &u()).is_err());
            assert!(falsk.kall.is_empty());
        });
    }

    #[test]
    fn en_sperret_sending_sier_hvorfor_og_sender_ingenting() {
        crate::sprak::med(crate::sprak::Sprak::Nb, || {
            let t = klart_aar();
            let rot = t.path();
            // Eksempelselskapet eier andre aksjer: uten aksjenoten sendes ikke årsregnskapet.
            fs::remove_file(rot.join("2025/innsending/aarsregnskap_2025_123456789_aksjenote.pdf")).unwrap();
            let Klar::Sperret(grunn) = klar(rot, 2025, Hva::Aarsregnskap, Miljo::Test, &u()) else { panic!("skal være sperret") };
            assert!(grunn.contains("Ingenting er sendt"), "{grunn}");
            let mut falsk = Falsk::default();
            assert!(send(rot, 2025, Hva::Aarsregnskap, "send", &sett(rot, Hva::Aarsregnskap), &klient(), Miljo::Test, &mut falsk, &|_| {}, &u()).is_err());
            assert!(falsk.kall.is_empty());
            assert_eq!(kvittering(rot, 2025, Hva::Aarsregnskap), None);
        });
    }

    #[test]
    fn referansen_og_tiden_leses_ut_av_kvitteringen() {
        assert_eq!(referanse_i("Skatteetaten kvitterte med forsendelses-id f-1."), Some("f-1".into()));
        assert_eq!(referanse_i("Dialog-id i Altinn: d-1."), None);
        assert_eq!(vis_tid("ikke en tid"), "ikke en tid");
    }

    #[test]
    fn oppsettet_sier_hva_som_mangler_uten_aa_ta_med_noekkelen() {
        let t = tempfile::tempdir().unwrap();
        let m = t.path();
        assert_eq!(oppsett(m), Oppsett::IngenNoekkel);
        mp::ny_noekkel(m).unwrap();
        assert!(matches!(oppsett(m), Oppsett::Ufullstendig(g) if g.contains("klient_id")));
        mp::lagre_klient(m, "klient-1", "kid-1").unwrap();
        assert_eq!(oppsett(m), Oppsett::Klar { klient_id: "klient-1".into(), miljo: Miljo::Test });
        assert!(!format!("{:?}", oppsett(m)).contains("PRIVATE"));
    }

    #[test]
    fn hvert_kall_navngis_etter_mottakeren() {
        assert_eq!(tjeneste("https://test.maskinporten.no/token"), "Maskinporten");
        assert_eq!(tjeneste("https://platform.tt02.altinn.no/authentication/x"), "Altinn");
        assert_eq!(tjeneste("https://brg.apps.tt02.altinn.no/brg/x/instances"), "Altinn");
        assert_eq!(tjeneste("https://api-test.sits.no/api/aksjonaerregister/v1/2025/1086H"), "Skatteetaten");
    }
}
