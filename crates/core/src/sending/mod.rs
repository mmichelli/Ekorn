//! Innsending til myndighetene. Ingenting her rører nettet selv: hvert kall går gjennom en
//! `Transport`, så flytene kan prøves mot opptak av svar. Hvert kall føres i en journal
//! uten token, nøkler, fødselsnummer eller innhold, så eieren kan se hva som skjedde.

pub mod altinn;
pub mod falsk;
pub mod maskinporten;
pub mod nett;
pub mod oppsett;
pub mod skattemelding;
pub mod skd;
pub mod tilstand;

use crate::tr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Miljo {
    Prod,
    /// Altinn tt02 og Skatteetatens testmiljø.
    Test,
}

impl Miljo {
    /// Navnet slik det står i kvitteringen og i oppsettet. Det er en nøkkel, og er det
    /// samme på alle språk.
    pub fn navn(self) -> &'static str {
        if self == Miljo::Prod { "produksjon" } else { "test" }
    }
    /// Navnet slik eieren ser det, på språket som brukes.
    pub fn vist(self) -> String {
        if self == Miljo::Prod { tr!("produksjon") } else { tr!("testmiljøet") }
    }
    pub fn maskinporten_token(self) -> &'static str {
        if self == Miljo::Prod { "https://maskinporten.no/token" } else { "https://test.maskinporten.no/token" }
    }
    pub fn maskinporten_aud(self) -> &'static str {
        if self == Miljo::Prod { "https://maskinporten.no/" } else { "https://test.maskinporten.no/" }
    }
    pub fn altinn_platform(self) -> &'static str {
        if self == Miljo::Prod { "https://platform.altinn.no" } else { "https://platform.tt02.altinn.no" }
    }
    pub fn altinn_app(self, org: &str, app: &str) -> String {
        format!("https://{org}.apps.{}altinn.no/{org}/{app}", if self == Miljo::Prod { "" } else { "tt02." })
    }
    pub fn altinn_innboks(self) -> &'static str {
        if self == Miljo::Prod { "https://af.altinn.no/inbox" } else { "https://af.tt02.altinn.no/inbox" }
    }
    pub fn skd_api(self) -> &'static str {
        if self == Miljo::Prod { "https://api.skatteetaten.no" } else { "https://api-test.sits.no" }
    }
}

#[derive(Clone)]
pub struct Foresporsel {
    pub metode: String,
    pub url: String,
    pub hoder: Vec<(String, String)>,
    pub kropp: Vec<u8>,
}

#[derive(Clone)]
pub struct Svar {
    pub status: u16,
    pub kropp: Vec<u8>,
}

impl Svar {
    pub fn tekst(&self) -> String {
        String::from_utf8_lossy(&self.kropp).into_owned()
    }
    pub fn json(&self) -> serde_json::Value {
        serde_json::from_slice(&self.kropp).unwrap_or(serde_json::Value::Null)
    }
}

/// Det som faktisk sender en forespørsel. `Err` betyr at det ikke kom noe svar.
pub trait Transport {
    fn send(&mut self, f: &Foresporsel) -> Result<Svar, String>;
}

/// Koden for «fikk ikke svar»: tidsavbrudd, brutt forbindelse, DNS-feil.
pub const NETTVERK: &str = "nettverk";

/// Et kall mot en myndighet feilet. Meldingen viser aldri svarkroppen: den kan inneholde
/// fødselsnummer. Bare feilkoden og korrelasjons-id-en plukkes ut.
#[derive(Debug, Clone)]
pub struct Feil {
    pub tjeneste: &'static str,
    /// Miljøet kallet gikk mot, så meldingen sier om det var test eller produksjon.
    pub miljo: Miljo,
    pub steg: String,
    pub status: Option<u16>,
    pub kode: Option<String>,
    pub korrelasjon: Option<String>,
    /// Hva dette betyr for eieren, og hva som kan gjøres.
    pub forklaring: String,
}

impl Feil {
    pub fn melding(&self) -> String {
        let (tjeneste, steg, miljo) = (self.tjeneste, &self.steg, self.miljo.vist());
        let hva = match (self.status, self.kode.as_deref()) {
            (None, Some(NETTVERK)) => tr!("{tjeneste} ({miljo}): fikk ikke svar under {steg}.", tjeneste, miljo, steg),
            (Some(status), Some(kode)) => tr!("{tjeneste} ({miljo}): {steg} feilet (HTTP {status}, {kode}).", tjeneste, miljo, steg, status, kode),
            (Some(status), None) => tr!("{tjeneste} ({miljo}): {steg} feilet (HTTP {status}).", tjeneste, miljo, steg, status),
            (None, Some(kode)) => tr!("{tjeneste} ({miljo}): {steg} feilet ({kode}).", tjeneste, miljo, steg, kode),
            (None, None) => tr!("{tjeneste} ({miljo}): {steg} feilet.", tjeneste, miljo, steg),
        };
        let referanse = self.korrelasjon.as_ref().map(|referanse| format!(" {}", tr!("Oppgi referansen {referanse} hvis du kontakter {tjeneste}.", referanse, tjeneste))).unwrap_or_default();
        format!("{hva} {}{referanse}", self.forklaring)
    }
}

/// Én linje i journalen: hva som ble forsøkt og hvordan det gikk.
#[derive(Debug, Clone)]
pub struct Journalpost {
    pub tjeneste: &'static str,
    pub steg: String,
    pub metode: String,
    /// Adressen uten spørrestreng.
    pub url: String,
    pub bytes_sendt: usize,
    pub status: Option<u16>,
    pub kode: Option<String>,
}

impl Journalpost {
    /// Kallet som fullfører en innsending: bekreftelsen av aksjonærregisteroppgaven, og
    /// «process/next» i Altinn.
    fn er_siste_kall(&self) -> bool {
        self.url.ends_with("/process/next") || self.url.ends_with("/bekreft")
    }

    pub fn linje(&self) -> String {
        let utfall = match (self.status, &self.kode) {
            (Some(s), Some(k)) => format!("HTTP {s}, {k}"),
            (Some(s), None) => format!("HTTP {s}"),
            (None, _) => tr!("ikke noe svar"),
        };
        tr!("{tjeneste}: {steg} ({metode} {url}, {bytes} byte sendt): {utfall}", tjeneste = self.tjeneste, steg = self.steg, metode = self.metode, url = self.url, bytes = self.bytes_sendt, utfall)
    }
}

pub struct Klient<'a> {
    transport: &'a mut dyn Transport,
    pub miljo: Miljo,
    pub journal: Vec<Journalpost>,
}

/// Feilkoder slik myndighetene skriver dem: AUTH-00004, AKSJ-012, GLD_022.
fn finn_kode(kropp: &str) -> Option<String> {
    let j: serde_json::Value = serde_json::from_str(kropp).unwrap_or(serde_json::Value::Null);
    for felt in ["kode", "error", "code"] {
        if let Some(k) = j[felt].as_str().filter(|k| !k.is_empty() && k.len() <= 60 && !k.chars().any(char::is_whitespace)) {
            return Some(k.to_string());
        }
    }
    let tegn: Vec<char> = kropp.chars().collect();
    let mut i = 0;
    while i < tegn.len() {
        if tegn[i].is_ascii_uppercase() && (i == 0 || !tegn[i - 1].is_ascii_alphanumeric()) {
            let mut j = i;
            while j < tegn.len() && tegn[j].is_ascii_uppercase() {
                j += 1;
            }
            if (2..=14).contains(&(j - i)) && j < tegn.len() && (tegn[j] == '-' || tegn[j] == '_') {
                let mut k = j + 1;
                while k < tegn.len() && tegn[k].is_ascii_digit() {
                    k += 1;
                }
                if (3..=6).contains(&(k - j - 1)) && (k == tegn.len() || !tegn[k].is_ascii_alphanumeric()) {
                    return Some(tegn[i..k].iter().collect());
                }
            }
            i = j.max(i + 1);
        } else {
            i += 1;
        }
    }
    None
}

fn finn_korrelasjon(kropp: &str) -> Option<String> {
    let j: serde_json::Value = serde_json::from_str(kropp).ok()?;
    ["korrelasjonsid", "korrelasjonsId", "traceId", "trace_id"].iter().find_map(|f| j[*f].as_str()).filter(|k| k.len() <= 80 && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')).map(str::to_string)
}

impl<'a> Klient<'a> {
    pub fn ny(transport: &'a mut dyn Transport, miljo: Miljo) -> Self {
        Klient { transport, miljo, journal: Vec::new() }
    }

    /// Ett kall. Alt annet enn 2xx, og manglende svar, blir en `Feil` med steget navngitt.
    /// `forklaring` får status og kode, og sier hva det betyr for eieren.
    pub fn kall(&mut self, tjeneste: &'static str, steg: &str, f: Foresporsel, forklaring: &dyn Fn(Option<u16>, Option<&str>) -> String) -> Result<Svar, Feil> {
        let mut post = Journalpost { tjeneste, steg: steg.to_string(), metode: f.metode.clone(), url: f.url.split('?').next().unwrap_or("").to_string(), bytes_sendt: f.kropp.len(), status: None, kode: None };
        // Er svaret på siste steg uklart, kan dokumentet ha kommet fram: da skal ingen
        // forklaring be eieren sende på nytt før Altinn-innboksen er sjekket.
        let siste = post.er_siste_kall();
        let forklaring = |status: Option<u16>, kode: Option<&str>| {
            if siste && er_uklar(status) {
                tr!("Fikk ikke et klart svar på siste steg. Innsendingen kan ha kommet fram. Se i Altinn-innboksen før du gjør noe mer, og si så fra til Ekorn om den ligger der.")
            } else {
                forklaring(status, kode)
            }
        };
        match self.transport.send(&f) {
            Err(_) => {
                self.journal.push(post);
                let forklaring = forklaring(None, Some(NETTVERK));
                Err(Feil { tjeneste, miljo: self.miljo, steg: steg.to_string(), status: None, kode: Some(NETTVERK.into()), korrelasjon: None, forklaring })
            }
            Ok(svar) if (200..300).contains(&svar.status) => {
                post.status = Some(svar.status);
                self.journal.push(post);
                Ok(svar)
            }
            Ok(svar) => {
                let kropp = svar.tekst();
                let kode = finn_kode(&kropp);
                post.status = Some(svar.status);
                post.kode = kode.clone();
                self.journal.push(post);
                Err(Feil { tjeneste, miljo: self.miljo, steg: steg.to_string(), status: Some(svar.status), korrelasjon: finn_korrelasjon(&kropp), forklaring: forklaring(Some(svar.status), kode.as_deref()), kode })
            }
        }
    }
}

/// Sier statusen ikke om kallet ble utført? Bare et klart nei (HTTP 4xx) gjør det: et svar som
/// ble borte, en feil hos mottakeren og et tidsavbrudd (408) kan komme etter at det ble utført.
fn er_uklar(status: Option<u16>) -> bool {
    !status.is_some_and(|s| (400..500).contains(&s) && s != 408)
}

/// Kan dokumentet ha kommet fram, selv om innsendingen endte med en feil? Det kan det når
/// forsøket nådde det siste kallet og ikke fikk et klart nei. Et svar med HTTP 200 som Ekorn
/// ikke kan lese, er heller ikke klart.
pub fn uklart_siste_kall(journal: &[Journalpost]) -> bool {
    journal.last().is_some_and(|j| j.er_siste_kall() && er_uklar(j.status))
}

pub(crate) fn bearer(token: &str) -> (String, String) {
    ("Authorization".into(), format!("Bearer {token}"))
}

/// Forklaringen som er felles for alle kall: tilgang, nettverk, feil hos mottakeren.
pub(crate) fn vanlig_forklaring(status: Option<u16>, ellers: &str) -> String {
    let hva = match status {
        None => tr!("Fikk ikke noe svar. Det er ikke sikkert om forespørselen kom fram. Kontroller nettforbindelsen og prøv igjen."),
        Some(401) => tr!("Innloggingen ble ikke godtatt."),
        Some(403) => tr!("Selskapet eller systembrukeren mangler tilgang til denne tjenesten."),
        Some(s) if s >= 500 => tr!("Feilen ligger hos mottakeren. Prøv igjen senere."),
        Some(_) => String::new(),
    };
    format!("{hva} {ellers}").trim().to_string()
}
