//! Dokumentene etter at regnskapet er ført: protokollen for generalforsamlingen og
//! `config.yaml`, tallgrunnlaget innsendingen bygges fra. Begge lages fra det kontrollerte
//! regnskapet. Det som ikke står der (møtedato, formuesverdi, vedtaksdato) må oppgis:
//! ingenting gjettes.
//!
//! `config.yaml` er den eneste fila Ekorn skriver fødselsnummer i. Den er unntatt fra git.

use yaml_rust2::Yaml;

use crate::modell::Hendelse;
use crate::regnskap::{er_kortsiktig, kr, tall, BALANSELINJER, LAAN_KORTSIKTIG_RAD, SELSKAPSLAAN_KORTSIKTIG_RAD};
use crate::spor::{self, RESULTATLINJER};
use crate::tr;

/// Merket som viser at en protokoll er laget av Ekorn, og derfor kan lages på nytt.
pub const PROTOKOLLMERKE: &str = "Laget med Ekorn";

/// Det brukeren må oppgi til `config.yaml`.
#[derive(Debug, Clone, Default)]
pub struct ConfigInn {
    /// Formuesverdien av aksjene selskapet eier, i øre. Må oppgis, også når den er 0.
    pub formuesverdi_aksjer: Option<i64>,
    /// Utbyttene generalforsamlingen vedtok i året, betalt eller ikke, med ett element per dag.
    pub vedtak: Vec<Utbytte>,
    /// Datoen eieren selv oppga, når den er brukt.
    pub oppgitt: Option<OppgittDato>,
}

/// En vedtaksdato eieren oppga fordi Ekorn ikke fant den, og hvilket utbytte den gjelder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OppgittDato {
    /// Utbyttet som sto avsatt 01.01.
    Avsatt(String),
    /// Utbyttet vedtatt i løpet av et år ført for hånd.
    IAaret(String),
}

impl OppgittDato {
    pub const AVSATT: &'static str = "utbytte_vedtaksdato_avsatt";
    pub const I_AARET: &'static str = "utbytte_vedtaksdato_i_aaret";

    pub fn dato(&self) -> &str {
        let (Self::Avsatt(d) | Self::IAaret(d)) = self;
        d
    }

    /// Feltet i `config.yaml`.
    fn felt(&self) -> &'static str {
        if matches!(self, Self::Avsatt(_)) { Self::AVSATT } else { Self::I_AARET }
    }
}

/// Et utbytte og dagen generalforsamlingen vedtok det.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Utbytte {
    pub dato: String,
    pub belop: i64,
}

fn tekst(y: &Yaml) -> String {
    match y {
        Yaml::String(s) | Yaml::Real(s) => s.trim().to_string(),
        Yaml::Integer(i) => i.to_string(),
        _ => String::new(),
    }
}

fn sitat(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

/// Kroner slik YAML-fila skal ha dem: hele kroner uten desimaler, ellers to desimaler.
fn k(ore: i64) -> String {
    if ore % 100 == 0 {
        (ore / 100).to_string()
    } else {
        format!("{}{}.{:02}", if ore < 0 { "-" } else { "" }, ore.abs() / 100, ore.abs() % 100)
    }
}

fn iso(dato: &str) -> Option<chrono::NaiveDate> {
    // Samme regler som i veiviseren: også «15. juni 2026», og aldri et tosifret årstall.
    crate::veiviser::iso_dato(dato).and_then(|d| chrono::NaiveDate::parse_from_str(&d, "%Y-%m-%d").ok())
}

/// Leser en dato slik brukeren skriver den.
pub fn les_dato(dato: &str) -> Option<chrono::NaiveDate> {
    iso(dato)
}

struct Grunnlag {
    aar: i32,
    sjekk: spor::Sjekk,
    regnskap: spor::Regnskap,
    selskap: spor::Selskap,
    yaml: Yaml,
}

impl Grunnlag {
    fn les(md: &str, selskap_yaml: &str) -> Result<Self, String> {
        let selskap = spor::Selskap::les(selskap_yaml)?;
        let sjekk = spor::sjekk(md, Some(&selskap))?;
        if !sjekk.avvik.is_empty() || sjekk.beregnet.is_empty() {
            return Err(tr!("Regnskapet for {aar} har avvik, og Ekorn lager ikke dokumenter fra et regnskap som ikke stemmer. Ingenting er skrevet. Se avvikene med ekorn sjekk {aar}, og rett dem først.", aar = sjekk.aar));
        }
        let yaml = crate::yaml::last(selskap_yaml).map_err(|e| tr!("selskap.yaml kan ikke leses: {e}", e))?.into_iter().next().unwrap_or(Yaml::Null);
        Ok(Self { aar: sjekk.aar, regnskap: spor::les_regnskap(md)?, sjekk, selskap, yaml })
    }

    fn tall(&self, felt: &str) -> i64 {
        self.sjekk.beregnet.iter().find(|(n, _)| *n == felt).map(|(_, v)| *v).unwrap_or(0)
    }

    fn selskapsfelt(&self, felt: &str) -> String {
        tekst(&self.yaml["selskap"][felt])
    }

    /// (navn, antall aksjer) for hver aksjonær. Fødselsnummer leses ikke her.
    fn aksjonaerer(&self) -> Result<Vec<(String, i64)>, String> {
        let liste = self.yaml["aksjonaerer"].as_vec().filter(|l| !l.is_empty()).ok_or_else(|| tr!("selskap.yaml mangler aksjonaerer. Fyll inn minst én aksjonær."))?;
        liste
            .iter()
            .enumerate()
            .map(|(i, a)| {
                let navn = tekst(&a["navn"]);
                let antall = a["antall_aksjer"].as_i64().filter(|n| *n > 0).ok_or_else(|| if navn.is_empty() { tr!("selskap.yaml: aksjonær nr. {nr} (uten navn) mangler antall_aksjer, eller det er 0.", nr = i + 1) } else { tr!("selskap.yaml: aksjonær nr. {nr} ({navn}) mangler antall_aksjer, eller det er 0.", nr = i + 1, navn) })?;
                if navn.is_empty() {
                    return Err(tr!("selskap.yaml: aksjonær nr. {nr} mangler navn.", nr = i + 1));
                }
                Ok((navn, antall))
            })
            .collect()
    }
}

/// Protokollen fra ordinær generalforsamling. `moetedato` er den faktiske møtedatoen.
/// `vedtak_i_aaret` er datoen for et utbytte som ble vedtatt og utbetalt i løpet av året:
/// protokollen omtaler det som et faktum, og vedtar det ikke i ettertid.
pub fn protokoll(md: &str, selskap_yaml: &str, moetedato: &str, vedtak_i_aaret: &[Vedtak]) -> Result<String, String> {
    let g = Grunnlag::les(md, selskap_yaml)?;
    let aar = g.aar;
    let dato = iso(moetedato).ok_or_else(|| tr!("«{moetedato}» er ikke en dato. Oppgi møtedatoen for generalforsamlingen som DD.MM.ÅÅÅÅ.", moetedato))?;
    if chrono::Datelike::year(&dato) <= aar {
        return Err(tr!("Den ordinære generalforsamlingen for {aar} holdes etter at året er slutt, altså i {neste} eller senere. {dato} er ikke etter 31.12.{aar}.", aar, neste = aar + 1, dato = dato.format("%d.%m.%Y")));
    }
    let (resultat, avsetning, vedtatt) = (g.tall("aarsresultat"), g.tall("avsatt_for_aaret"), g.tall("utbytte_vedtatt_i_aaret"));
    let fri_ek = g.tall("overkursfond") + g.tall("annen_egenkapital");
    let styreleder = [g.selskapsfelt("styreleder"), g.selskapsfelt("daglig_leder")].into_iter().find(|n| !n.is_empty()).ok_or_else(|| tr!("selskap.yaml mangler styreleder."))?;
    let no = |d: &str| iso(d).map(|d| d.format("%d.%m.%Y").to_string()).unwrap_or_else(|| d.to_string());

    let mut punkt3: Vec<String> = Vec::new();
    if avsetning > 0 {
        let rest = match resultat - avsetning {
            d if d > 0 => format!(" Resten av årsresultatet, {}, overføres til annen egenkapital.", kr(d)),
            d if d < 0 => format!(" Differansen mellom avsetningen og årsresultatet, {}, dekkes av annen egenkapital.", kr(-d)),
            _ => String::new(),
        };
        punkt3.push(format!(
            "Generalforsamlingen vedtok styrets forslag om et utbytte på **{}**, avsatt i årsregnskapet per 31.12.{aar} og oppført som kortsiktig gjeld. Utbyttet belastes fri egenkapital, som etter avsetningen utgjør {}. Utbetaling skjer i {}.{rest}",
            kr(avsetning),
            kr(fri_ek),
            aar + 1
        ));
    }
    if vedtatt > 0 {
        if vedtak_i_aaret.is_empty() {
            return Err(tr!("Det ble delt ut {belop} i utbytte som ble vedtatt i løpet av {aar}. Protokollen må si når det ble vedtatt: oppgi datoen i vedtaket. Ekorn lager ikke det vedtaket i ettertid.", belop = kr(vedtatt), aar));
        }
        // Protokollen sier bare det eieren har svart: uten svar om slaget står bare datoen.
        let fjor = aar - 1;
        let mut hvert: Vec<String> = vedtak_i_aaret
            .iter()
            .map(|v| match (v.slag.as_deref(), v.fjor_godkjent.as_deref()) {
                (Some("ordinaert"), _) => format!("{} som ordinært utbytte for {fjor}, på generalforsamlingen som godkjente årsregnskapet for {fjor}", no(&v.dato)),
                (Some("tillegg"), Some(godkjent)) => format!("{} som tilleggsutbytte på grunnlag av årsregnskapet for {fjor}, godkjent {}", no(&v.dato), no(godkjent)),
                _ => no(&v.dato),
            })
            .collect();
        hvert.dedup();
        let ubetalt = match g.tall("utbytte_vedtatt_ubetalt") {
            0 => String::new(),
            b => format!(" Av dette var {} ikke betalt per 31.12.{aar}, og står som kortsiktig gjeld.", kr(b)),
        };
        punkt3.push(format!("Det ble i løpet av regnskapsåret utdelt utbytte på {}, vedtatt {}.{ubetalt} Utdelingen framgår av årsregnskapet som nå godkjennes. Bilaget for utdelingen er protokollen fra generalforsamlingen som vedtok den, ikke denne protokollen.", kr(vedtatt), hvert.join(" og ")));
    }
    if avsetning == 0 {
        punkt3.push(if resultat >= 0 {
            format!("Generalforsamlingen vedtok at årets overskudd på {} overføres til annen egenkapital. Det avsettes ikke utbytte.", kr(resultat))
        } else {
            format!("Generalforsamlingen vedtok at årets underskudd på {} dekkes av annen egenkapital. Det avsettes ikke utbytte.", kr(-resultat))
        });
    }
    // Aksjene og aksjekapitalen slik de er registrert på møtedatoen: en kapitalforhøyelse
    // gjelder fra den er registrert i Foretaksregisteret (aksjeloven § 10-10).
    let moete_iso = dato.format("%Y-%m-%d").to_string();
    let liste: Vec<(String, i64)> = g.aksjonaerer()?.into_iter().zip(g.selskap.aksjer_ved(&moete_iso)).map(|((navn, _), antall)| (navn, antall)).collect();
    let aksjonaerer: Vec<String> = liste.iter().map(|(navn, antall)| format!("- {navn}, {antall} aksjer")).collect();
    // Én aksjeeier: forenklet generalforsamling uten møte (aksjeloven §§ 5-7 og 5-7 a), signert
    // av styreleder. Flere: møte, med møteleder og en til som signerer (§§ 5-12 og 5-16).
    let en = liste.len() == 1;
    let (punkt1, signatur) = if en {
        (
            format!(
                "## 1. Behandlingsmåte\n\
Sakene ble behandlet som forenklet generalforsamling uten møte etter aksjeloven § 5-7, {dato}. Selskapet har én aksjeeier, som deltok i behandlingen og ikke motsatte seg forenklet behandling. Styret og daglig leder fikk anledning til å uttale seg. Kravene i aksjeloven §§ 5-8 til 5-16, blant annet om innkalling og møte, gjelder derfor ikke.\n\n\
Aksjeeier som deltok:\n\
{}",
                aksjonaerer.join("\n"),
                dato = dato.format("%d.%m.%Y")
            ),
            format!("Sted og dato: ___________________________\n\n___________________________\n{styreleder}, styreleder\n\nProtokollen sendes til aksjeeieren (aksjeloven § 5-7 a)."),
        )
    } else {
        (
            format!(
                "## 1. Åpning og konstituering\n\
Generalforsamlingen ble åpnet av styrets leder, {styreleder}. Følgende aksjonærer var representert:\n\
{}\n\n\
{styreleder} ble valgt til møteleder. ___________________________ ble valgt til å signere protokollen sammen med møteleder.\n\n\
Innkalling og dagsorden ble godkjent.",
                aksjonaerer.join("\n")
            ),
            format!("___________________________\n{styreleder}, møteleder\n\n___________________________\nValgt til å signere sammen med møteleder"),
        )
    };
    let tekst = format!(
        "# Protokoll fra ordinær generalforsamling, {navn}\n\n\
**Org.nr.:** {org}\n\
**Regnskapsår:** {aar}\n\
**Dato for generalforsamling:** {dato}\n\
**Sted:** {sted}\n\n\
{punkt1}\n\n\
## 2. Godkjenning av årsregnskapet\n\
Årsregnskapet for {aar} ble fremlagt, med et **årsresultat på {resultat}**. Generalforsamlingen vedtok å godkjenne resultatregnskapet og balansen.\n\n\
## 3. Disponering av årsresultatet\n\
{punkt3}\n\n\
## 4. Revisjon\n\
Selskapet har valgt bort revisjon (aksjeloven § 7-6), og årsregnskapet er fastsatt uten revisor.\n\n\
## 5. Avslutning\n\
Det forelå ingen øvrige saker.{hevet}\n\n\
{signatur}\n\n\
*{PROTOKOLLMERKE} {versjon} fra det kontrollerte regnskapet for {aar}. Les gjennom, rett det som ikke stemmer med det som ble besluttet, og signer. Kontroller mot det som er registrert i Enhetsregisteret og Foretaksregisteret (brreg.no): navn, org.nr., styreleder ({styreleder}), aksjekapital ({aksjekapital}), og at revisjon er valgt bort. Ekorn har ikke hentet noe derfra. Har selskapet revisor, stemmer ikke punkt 4.*\n",
        navn = g.sjekk.navn,
        org = g.selskap.org_nummer,
        dato = dato.format("%d.%m.%Y"),
        sted = if en { "Forenklet behandling uten møte".to_string() } else { g.selskapsfelt("forretningsadresse") },
        resultat = kr(resultat),
        punkt3 = punkt3.iter().map(|p| format!("- {p}")).collect::<Vec<_>>().join("\n"),
        hevet = if en { "" } else { " Møtet ble hevet." },
        aksjekapital = kr(g.selskap.aksjekapital_ved(&moete_iso)),
        versjon = env!("CARGO_PKG_VERSION"),
    );
    Ok(med_kontrollkode(&tekst))
}

/// Et utbytte vedtatt i året, slik eieren svarte i veiviseren.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vedtak {
    pub belop: i64,
    /// ISO-dato for vedtaket.
    pub dato: String,
    /// «ordinaert» eller «tillegg», når eieren er spurt.
    pub slag: Option<String>,
    /// ISO-dato fjorårets årsregnskap ble godkjent, når eieren er spurt.
    pub fjor_godkjent: Option<String>,
}

/// Kontrollkoden står i siste linje av en protokoll Ekorn har laget, og er et avtrykk av
/// teksten over. Stemmer den, er protokollen urørt og kan trygt lages på nytt.
fn kontrollkode(over: &str) -> String {
    use sha2::Digest;
    sha2::Sha256::digest(over.as_bytes()).iter().take(6).map(|b| format!("{b:02x}")).collect()
}

const KODELINJE: &str = "\n*Kontrollkode ";

fn med_kontrollkode(tekst: &str) -> String {
    let over = tekst.trim_end();
    format!("{over}\n{KODELINJE}{}*\n", kontrollkode(over))
}

/// `Some(true)` når protokollen er nøyaktig slik Ekorn skrev den, `Some(false)` når den er
/// rettet etterpå, og `None` når den ikke har kontrollkode (laget av en eldre Ekorn).
pub fn protokoll_uroert(tekst: &str) -> Option<bool> {
    let (over, kode) = tekst.rsplit_once(KODELINJE)?;
    Some(over.contains(PROTOKOLLMERKE) && kode == format!("{}*\n", kontrollkode(over.trim_end())))
}

/// Sier de to protokollene det samme? Versjonen av Ekorn og kontrollkoden, som følger av den,
/// teller ikke: en signert protokoll er like god etter at Ekorn er oppdatert.
pub fn samme_protokoll(a: &str, b: &str) -> bool {
    let innhold = |t: &str| {
        let t = t.rsplit_once(KODELINJE).map_or(t, |(over, _)| over).trim_end();
        match t.split_once(PROTOKOLLMERKE) {
            Some((foer, etter)) => (foer.to_string(), etter.trim_start().split_once(' ').map_or("", |(_, e)| e).to_string()),
            None => (t.to_string(), String::new()),
        }
    };
    innhold(a) == innhold(b)
}

/// Datoen i «Dato for generalforsamling» i en protokoll.
pub fn moetedato_i(protokoll: &str) -> Option<String> {
    let linje = protokoll.lines().find(|l| l.contains("Dato for generalforsamling"))?;
    let dato = linje.rsplit(':').next()?.replace('*', "");
    iso(&dato).map(|d| d.format("%Y-%m-%d").to_string())
}

/// Linjene for lån til datterselskap og tilknyttet selskap er bare med når de har et beløp.
const UTLAANSLINJER: [&str; 3] = ["laan_til_foretak_i_samme_konsern", "laan_til_tilknyttet_selskap", "renteinntekt_fra_foretak_i_samme_konsern"];


/// Linjene for utsatt skattefordel og endringen i den er bare med når de har et beløp.
const SKATTEFORDELSLINJER: [&str; 2] = ["utsatt_skattefordel", "endring_utsatt_skatt"];

/// Linjene for lån i banken og påløpte renter er bare med når de har et beløp.
const BANKLAANSLINJER: [&str; 2] = ["gjeld_til_kredittinstitusjoner", "paaloepte_renter"];

/// Linjene i balansen for kontoen hos megleren er bare med når selskapet har en. Linjene for
/// nedskrivning er med da, og når aksjer i andre selskaper er skrevet ned.
const MEGLERLINJER: [&str; 4] = ["reversering_av_nedskrivning", "nedskrivning_av_finansielle_eiendeler", "markedsbaserte_aksjer", "innskudd_hos_megler"];

fn resultat_yaml(innrykk: &str, f: &dyn Fn(&str) -> i64, nedskrivning: bool) -> String {
    let f = |felt: &str| match felt {
        "for_lite_avsatt_skatt" => f("skatt_fastsatt_endring") - f("skatt_ikke_krevd"),
        felt => f(felt),
    };
    let linjer = [
        ("driftsinntekter:", None),
        ("  salgsinntekter: 0", None),
        ("  andre_driftsinntekter: 0", None),
        ("driftskostnader:", None),
        ("  loennskostnader: 0", None),
        ("  avskrivninger: 0", None),
        ("  andre_driftskostnader: ", Some("andre_driftskostnader")),
        ("finansposter:", None),
        ("  utbytte_fra_datterselskap: ", Some("utbytte_fra_datterselskap")),
        ("  utbytte_fra_andre_aksjer: ", Some("utbytte_fra_andre_aksjer")),
        ("  renteinntekt_fra_foretak_i_samme_konsern: ", Some("renteinntekt_fra_foretak_i_samme_konsern")),
        ("  andre_finansinntekter: ", Some("andre_finansinntekter")),
        // Renter til et selskap i samme konsern: linjen er bare med når den har et beløp.
        ("  rentekostnad_til_foretak_i_samme_konsern: ", Some(crate::spor::KONSERNRENTE)),
        ("  rentekostnader: ", Some("rentekostnader")),
        ("  andre_finanskostnader: 0", None),
        ("  gevinst_ved_realisasjon_av_aksjer: ", Some("gevinst_ved_realisasjon_av_aksjer")),
        ("  tap_ved_realisasjon_av_aksjer: ", Some("tap_ved_realisasjon_av_aksjer")),
        ("  reversering_av_nedskrivning: ", Some("reversering_av_nedskrivning")),
        ("  nedskrivning_av_finansielle_eiendeler: ", Some("nedskrivning_av_finansielle_eiendeler")),
        ("skattekostnad: ", Some("skattekostnad")),
        // Den delen av skattekostnaden som er endring i utsatt skattefordel.
        ("endring_utsatt_skattefordel: ", Some("endring_utsatt_skatt")),
        // Den delen som er fjorårets skatt: for lite avsatt er positivt, for mye avsatt
        // negativt. Skatt som ikke kreves inn, er også for mye avsatt.
        ("for_lite_avsatt_skatt: ", Some("for_lite_avsatt_skatt")),
    ];
    let tom = |felt: Option<&str>| (!nedskrivning && felt.is_some_and(|x| MEGLERLINJER.contains(&x))) || felt.is_some_and(|x| (UTLAANSLINJER.contains(&x) || SKATTEFORDELSLINJER.contains(&x) || x == crate::spor::KONSERNRENTE || x == "for_lite_avsatt_skatt") && f(x) == 0);
    linjer.iter().filter(|(_, felt)| !tom(*felt)).map(|(l, felt)| format!("{innrykk}{l}{}\n", felt.map(|x| k(f(x))).unwrap_or_default())).collect()
}

/// `kortsiktig`: lånet fra aksjonær og lånet fra et annet selskap står under kortsiktig gjeld
/// i regnskap.md («Lån fra aksjonær (kortsiktig)», «Lån fra selskap (kortsiktig)»). De føres
/// da som annen kortsiktig gjeld.
fn balanse_yaml(innrykk: &str, f: &dyn Fn(&str) -> i64, kortsiktig: (bool, bool), megler: bool) -> String {
    let (eier, selskap) = kortsiktig;
    let f = |k: &str| match k {
        "laan_fra_aksjonaer" if eier => 0,
        "andre_langsiktige_laan" if selskap => 0,
        "annen_kortsiktig_gjeld" => (if eier { f("laan_fra_aksjonaer") } else { 0 }) + (if selskap { f("andre_langsiktige_laan") } else { 0 }),
        k => f(k),
    };
    let linjer = [
        ("eiendeler:", None),
        ("  anleggsmidler:", None),
        ("    utsatt_skattefordel: ", Some("utsatt_skattefordel")),
        ("    aksjer_i_datterselskap: ", Some("aksjer_i_datterselskap")),
        ("    laan_til_foretak_i_samme_konsern: ", Some("laan_til_foretak_i_samme_konsern")),
        ("    investeringer_i_tilknyttet_selskap: ", Some("investeringer_i_tilknyttet_selskap")),
        ("    laan_til_tilknyttet_selskap: ", Some("laan_til_tilknyttet_selskap")),
        ("    andre_aksjer: ", Some("andre_aksjer")),
        // Lån til andre selskaper enn datterselskap og tilknyttet selskap.
        ("    langsiktige_fordringer: ", Some("andre_langsiktige_fordringer")),
        ("  omloepmidler:", None),
        ("    kortsiktige_fordringer: ", Some("kortsiktige_fordringer")),
        ("    markedsbaserte_aksjer: ", Some("markedsbaserte_aksjer")),
        ("    bankinnskudd: ", Some("bankinnskudd")),
        ("    innskudd_hos_megler: ", Some("innskudd_hos_megler")),
        ("egenkapital_og_gjeld:", None),
        ("  egenkapital:", None),
        ("    aksjekapital: ", Some("aksjekapital")),
        ("    overkursfond: ", Some("overkursfond")),
        ("    annen_egenkapital: ", Some("annen_egenkapital")),
        ("  langsiktig_gjeld:", None),
        ("    laan_fra_aksjonaer: ", Some("laan_fra_aksjonaer")),
        ("    andre_langsiktige_laan: ", Some("andre_langsiktige_laan")),
        ("    gjeld_til_kredittinstitusjoner: ", Some("gjeld_til_kredittinstitusjoner")),
        ("  kortsiktig_gjeld:", None),
        ("    leverandoergjeld: ", Some("leverandoergjeld")),
        ("    betalbar_skatt: ", Some("betalbar_skatt")),
        ("    skyldige_offentlige_avgifter: 0", None),
        ("    avsatt_utbytte: ", Some("avsatt_utbytte")),
        ("    paaloepte_renter: ", Some("paaloepte_renter")),
        ("    annen_kortsiktig_gjeld: ", Some("annen_kortsiktig_gjeld")),
    ];
    // Linja for tilknyttet selskap er bare med når selskapet har slike aksjer.
    let tom = |felt: Option<&str>| (felt == Some("investeringer_i_tilknyttet_selskap") && f("investeringer_i_tilknyttet_selskap") == 0) || felt.is_some_and(|x| (UTLAANSLINJER.contains(&x) || BANKLAANSLINJER.contains(&x) || SKATTEFORDELSLINJER.contains(&x)) && f(x) == 0) || (!megler && felt.is_some_and(|x| MEGLERLINJER.contains(&x)));
    linjer.iter().filter(|(_, felt)| !tom(*felt)).map(|(l, felt)| format!("{innrykk}{l}{}\n", felt.map(|x| k(f(x))).unwrap_or_default())).collect()
}

/// `config.yaml` for året: tallgrunnlaget `ekorn innsending` bygger filene fra.
pub fn config(md: &str, selskap_yaml: &str, inn: &ConfigInn) -> Result<String, String> {
    config_med(md, selskap_yaml, inn, false)
}

/// Som [`config`], når eieren ikke vet formuesverdien ennå. Aksjonærregisteroppgaven trenger den
/// ikke og har frist 31. januar. Tallet merkes som [`crate::innsending::config::VENTER_PAA_TALL`], og skattemeldingen lages ikke.
pub fn config_uten_formuesverdi(md: &str, selskap_yaml: &str, inn: &ConfigInn) -> Result<String, String> {
    config_med(md, selskap_yaml, inn, true)
}

/// `belop` delt etter antall aksjer, i hele øre. Ørene som ikke går opp, går til dem med størst
/// rest, så delene alltid summerer til beløpet.
pub(crate) fn fordel(belop: i64, aksjer: &[i64]) -> Vec<i64> {
    let i_alt: i128 = aksjer.iter().map(|n| i128::from(*n)).sum();
    if i_alt <= 0 {
        return Vec::new();
    }
    let produkt = |n: i64| i128::from(belop) * i128::from(n);
    let mut deler: Vec<i64> = aksjer.iter().map(|n| (produkt(*n) / i_alt) as i64).collect();
    let mut rekkefoelge: Vec<usize> = (0..aksjer.len()).collect();
    rekkefoelge.sort_by_key(|i| std::cmp::Reverse(produkt(aksjer[*i]) % i_alt));
    let rest = belop - deler.iter().sum::<i64>();
    for i in rekkefoelge.into_iter().take(rest as usize) {
        deler[i] += 1;
    }
    deler
}

fn config_med(md: &str, selskap_yaml: &str, inn: &ConfigInn, uten_formuesverdi: bool) -> Result<String, String> {
    let g = Grunnlag::les(md, selskap_yaml)?;
    let aar = g.aar;
    let formue = if uten_formuesverdi { Ok(crate::innsending::config::VENTER_PAA_TALL.to_string()) } else { inn.formuesverdi_aksjer.filter(|f| *f >= 0).map(k).ok_or_else(|| tr!("Formuesverdien av aksjene selskapet eier per 31.12 mangler, så tallgrunnlaget er ikke laget. Den står ikke i bankfila. Verdien per aksje fastsettes for selskapet du eier aksjer i, og står i aksjonærregisteroppgaven (RF-1086) det selskapet sender. Selskapet ditt finner den i aksjeoppgaven (RF-1088) i sin skattemelding, eller kan spørre det selskapet. Eier selskapet ingen aksjer, er den 0.\nHar du ikke tallet ennå, kan bilag, gjennomgang og protokoll gjøres først. Skriv det inn når du har det (ekorn config <år> --formuesverdi <kroner>).")) }?;
    let epost = g.selskapsfelt("kontakt_epost");
    if epost.is_empty() {
        return Err(tr!("selskap.yaml mangler selskap.kontakt_epost. Skatteetaten sender tilbakemeldingen på aksjonærregisteroppgaven dit."));
    }
    for felt in ["navn", "org_nummer", "daglig_leder", "styreleder", "forretningsadresse", "stiftelsesaar"] {
        if g.selskapsfelt(felt).is_empty() {
            return Err(tr!("selskap.yaml mangler selskap.{felt}.", felt));
        }
    }
    let foerste_aar = g.selskap.stiftelsesaar == Some(aar);
    // Kapitalforhøyelsen som ble registrert i året. De nye aksjene står i aksjonærregisteroppgaven
    // (postene 9 og 23), og innskuddet i skattemeldingens egenkapitalavstemming.
    let forhoyelse = g.selskap.kapitalendring_i(aar)?;
    if let Some(k) = forhoyelse.filter(|_| foerste_aar) {
        return Err(tr!("Selskapet er stiftet i {aar} og fikk en kapitalforhøyelse registrert {registrert}, samme år. Da skal både stiftelsen og forhøyelsen stå i aksjonærregisteroppgaven, og det lager ikke Ekorn. Regnskapet for {aar} er ført og kontrollert. En regnskapsfører må sende inn {aar}. Gi dem det Ekorn har kommet fram til: ekorn regnskapsforer {aar}.", aar, registrert = crate::veiviser::dato_no(&k.registrert)));
    }
    let stiftelsesdato = g.selskapsfelt("stiftelsesdato");

    let mut ut = format!(
        "# Tallgrunnlaget for innsendingen av {aar}, laget av Ekorn {} fra det kontrollerte regnskapet.\n\
# Fila inneholder fødselsnummer og skal ikke i git (den er unntatt i .gitignore).\n\
# Lag den på nytt med ekorn config {aar} i stedet for å rette tall her: tallene skal komme fra regnskapet.\n\
#\n\
# Se over før innsending:\n\
#   - formuesverdi_aksjer er tallet du oppga, fra aksjeoppgaven (RF-1088).\n\
#   - foregaaende_aar er lik fjorårets innsendte årsregnskap.\n\
#   - utbytte_vedtak er utbyttene generalforsamlingen vedtok i {aar}, betalt eller ikke.\n\
#   - eierandel_for_fritaksmetoden er eierandelen i selskapet utbyttet kom fra. Kom det\n\
#     utbytte fra eierposter både over og på eller under 90 %, står det som får 3 %-sjablonen\n\
#     i utbytte_med_sjablon_fra_datterselskap.\n\n",
        env!("CARGO_PKG_VERSION")
    );
    ut += "selskap:\n";
    for felt in ["navn", "org_nummer", "daglig_leder", "styreleder", "forretningsadresse"] {
        ut += &format!("  {felt}: {}\n", sitat(&g.selskapsfelt(felt)));
    }
    ut += &format!("  stiftelsesaar: {}\n", g.selskapsfelt("stiftelsesaar"));
    if !stiftelsesdato.is_empty() {
        let d = iso(&stiftelsesdato).ok_or_else(|| tr!("selskap.yaml: stiftelsesdato «{stiftelsesdato}» er ikke en dato. Skriv den som ÅÅÅÅ-MM-DD.", stiftelsesdato))?;
        ut += &format!("  stiftelsesdato: \"{}\"\n", d.format("%Y-%m-%d"));
    }
    ut += &format!("  aksjekapital: {}\n", k(g.tall("aksjekapital")));
    // Innbetalt overkurs (post 6 i aksjonærregisteroppgaven) står ikke i regnskapet: overkursfondet
    // kan være brukt til noe siden. Har balansen overkurs, må eieren oppgi tallet.
    // Overkursen i kapitalforhøyelsene som står i selskap.yaml, kommer i tillegg til det tallet,
    // og det som er betalt tilbake til aksjonærene, går fra.
    let innbetalt_overkurs = &g.yaml["selskap"]["innbetalt_overkurs"];
    let fra_forhoyelser: i64 = g.selskap.kapitalendringer.iter().filter(|k| k.aar() <= aar).map(|k| k.overkurs).sum();
    let betalt_tilbake: i64 = g.selskap.tilbakebetalinger.iter().filter(|t| t.aar() <= aar).map(|t| t.belop).sum();
    let overkursfond = (g.tall("overkursfond") - fra_forhoyelser).max(g.selskap.aapning.overkurs);
    match innbetalt_overkurs.as_i64() {
        Some(kroner) if kroner >= 0 => ut += &format!("  innbetalt_overkurs: {}\n", k(kroner * 100 + fra_forhoyelser - betalt_tilbake)),
        Some(_) => return Err(tr!("selskap.yaml: selskap.innbetalt_overkurs kan ikke være negativ.")),
        None if !innbetalt_overkurs.is_badvalue() && !innbetalt_overkurs.is_null() => return Err(tr!("selskap.yaml: selskap.innbetalt_overkurs skal være hele kroner, med bare siffer.")),
        None if overkursfond > 0 => {
            return Err(tr!(
                "Balansen har overkursfond ({belop}), men selskap.yaml sier ikke hvor mye overkurs aksjonærene har betalt inn. Aksjonærregisteroppgaven skal ha det tallet (post 6), også når overkursen senere er brukt til noe, og uten det ville Ekorn sendt 0. Skriv det i selskap.yaml, under selskap: innbetalt_overkurs: <kroner>. Tallet står i stiftelsesdokumentet, i vedtak om kapitalforhøyelse og i aksjonærregisteroppgaven for i fjor. Er selskapet stiftet i år, skal innbetalt_kapital_per_aksje hos hver aksjonær være pålydende pluss overkurs per aksje. Kjør så ekorn config {aar} på nytt. Ingenting er skrevet.",
                belop = crate::regnskap::kr(overkursfond),
                aar
            ));
        }
        None if fra_forhoyelser > 0 => ut += &format!("  innbetalt_overkurs: {}\n", k(fra_forhoyelser)),
        None => {}
    }
    let ting = g.yaml["selskap"]["tinginnskudd_ved_stiftelse"].as_i64().unwrap_or(0);
    if foerste_aar && ting > 0 {
        ut += &format!("  tinginnskudd_ved_stiftelse: {ting}\n");
    }
    ut += &format!("  kontakt_epost: {}\n\nregnskapsaar: {aar}\n", sitat(&epost));
    if foerste_aar {
        if let Some(d) = iso(&stiftelsesdato).filter(|d| d.format("%m-%d").to_string() != "01-01") {
            ut += &format!("regnskapsstart: \"{}\"\n", d.format("%Y-%m-%d"));
        }
    }
    ut += "\nresultatregnskap:\n";
    // Linjene for nedskrivning er med for en konto hos megler, og når aksjer i andre selskaper er
    // skrevet ned. Linjene i balansen for kontoen hos megleren er bare med når det finnes en.
    let megler = spor::har_megler(&g.regnskap);
    let nedskrivning = megler || spor::har_nedskrivning(&g.regnskap);
    ut += &resultat_yaml("  ", &|f| g.tall(f), nedskrivning);
    ut += "\nbalanse:\n";
    // Fjorårets tall står der fjorårets regnskap hadde lånet, så kolonnene avgjøres hver for seg.
    let kortsiktig = |kol: usize| (er_kortsiktig(&g.regnskap.balanse, kol, LAAN_KORTSIKTIG_RAD), er_kortsiktig(&g.regnskap.balanse, kol, SELSKAPSLAAN_KORTSIKTIG_RAD));
    ut += &balanse_yaml("  ", &|f| g.tall(f), kortsiktig(1), megler);

    if !foerste_aar {
        let r = &g.regnskap;
        if tall(&r.resultat, 2, "årsresultat").is_none() {
            return Err(tr!("{aar}/regnskap.md har ikke fjorårets resultat i sammenligningskolonnen. Uten det ville fjorårets tall blitt sendt inn som 0. Ingenting er skrevet.", aar));
        }
        let fjor_resultat = |felt: &str| RESULTATLINJER.iter().find(|(f, _)| *f == felt).and_then(|(_, post)| tall(&r.resultat, 2, post)).unwrap_or(0);
        let a = &g.sjekk.aapning;
        let fjor_balanse = |felt: &str| match felt {
            "utsatt_skattefordel" => a.skattefordel,
            "aksjer_i_datterselskap" => a.datter,
            "investeringer_i_tilknyttet_selskap" => a.tilknyttet,
            "andre_aksjer" => a.andre,
            "bankinnskudd" => a.bank,
            "markedsbaserte_aksjer" => a.marked - a.marked_ned,
            "innskudd_hos_megler" => a.megler,
            "kortsiktige_fordringer" => a.fordring + a.salgssum,
            "laan_til_foretak_i_samme_konsern" => a.utlaan_datter,
            "laan_til_tilknyttet_selskap" => a.utlaan_tilknyttet,
            "andre_langsiktige_fordringer" => a.utlaan_andre,
            "aksjekapital" => a.aksjekapital,
            "overkursfond" => a.overkurs,
            "annen_egenkapital" => a.annen_ek,
            "laan_fra_aksjonaer" => a.laan,
            "andre_langsiktige_laan" => a.andre_laan,
            "gjeld_til_kredittinstitusjoner" => a.banklaan,
            "paaloepte_renter" => a.paalopt,
            "leverandoergjeld" => a.lev,
            "betalbar_skatt" => a.skatt,
            "avsatt_utbytte" => a.avsatt,
            _ => 0,
        };
        debug_assert!(BALANSELINJER.iter().any(|(f, _)| *f == "bankinnskudd"));
        ut += "\nforegaaende_aar:\n  resultatregnskap:\n";
        ut += &resultat_yaml("    ", &fjor_resultat, nedskrivning);
        ut += "  balanse:\n";
        ut += &balanse_yaml("    ", &fjor_balanse, kortsiktig(2), megler);
    }

    // Eierandelen i selskapet utbyttet kom fra: en eierpost på 20 % eller mer hvis det
    // finnes utbytte derfra, ellers den høyeste. Uten utbytte: den høyeste eierposten.
    // Utbytte selskapet har til gode er inntekt i året på lik linje med det som er betalt.
    let andeler: Vec<i64> = g.sjekk.spor.iter().filter_map(|p| if let Hendelse::UtbytteMottatt { andel, .. } | Hendelse::UtbytteTilGode { andel, .. } = p.hendelse { Some(andel) } else { None }).collect();
    // Har året utbytte fra eierposter på 20 % eller mer både over og på eller under 90 %, er
    // bare en del av linja «utbytte fra datterselskap» helt fritatt (sktl. § 2-38 sjette ledd).
    // Da står det som får 3 %-sjablonen for seg.
    let (mut fritatt, mut med_sjablon) = (0, 0);
    for p in &g.sjekk.spor {
        if let Hendelse::UtbytteMottatt { belop, andel } | Hendelse::UtbytteTilGode { belop, andel } = p.hendelse {
            match andel {
                a if a > 9000 => fritatt += belop,
                a if a >= 2000 => med_sjablon += belop,
                _ => {}
            }
        }
    }
    let blandet = if fritatt > 0 && med_sjablon > 0 { format!("  # Utbytte fra eierposter på 20 til 90 %: tre prosent er skattepliktig. Resten av utbyttet fra datterselskap er helt fritatt.\n  utbytte_med_sjablon_fra_datterselskap: {}\n", k(med_sjablon)) } else { String::new() };
    // Driftskostnader eieren har ført uten fradrag: skattemeldingen legger dem til igjen.
    let uten_fradrag: i64 = g.sjekk.spor.iter().filter_map(|p| if let Hendelse::KostnadUtenFradrag { belop } = p.hendelse { Some(belop) } else { None }).sum();
    let uten_fradrag = if uten_fradrag > 0 { format!("  # Driftskostnader som ikke gir fradrag (tvangsmulkt, forsinkelsesgebyr, tilleggsskatt, bøter, gaver). De er med i andre_driftskostnader, og legges til igjen i skattepliktig inntekt.\n  kostnader_uten_fradrag: {}\n", k(uten_fradrag)) } else { String::new() };
    // Renter Skatteetaten har lagt på skatten: skattemeldingen legger dem til igjen.
    let rente_av_skatt = g.tall("renter_paa_skatt");
    let rente_av_skatt = if rente_av_skatt > 0 { format!("  # Renter på skatt (rentetillegg på restskatt, renter ved endring). De er med i rentekostnader, og legges til igjen i skattepliktig inntekt (skatteloven § 6-40 femte ledd).\n  rentekostnad_paa_skatt: {}\n", k(rente_av_skatt)) } else { String::new() };
    // Renter på skatt Skatteetaten har betalt tilbake: skattemeldingen trekker dem fra.
    let rente_skattefri = g.tall("renter_paa_tilbakebetalt_skatt");
    let rente_skattefri = if rente_skattefri > 0 { format!("  # Renter på skatt som er betalt tilbake etter skatteoppgjøret. De er med i andre_finansinntekter, og trekkes fra igjen i skattepliktig inntekt (skatteloven § 5-60).\n  renteinntekt_paa_skatt: {}\n", k(rente_skattefri)) } else { String::new() };
    let eierandel = andeler.iter().copied().filter(|a| *a >= 2000).max().or_else(|| andeler.iter().copied().max()).or_else(|| g.selskap.eierposter.iter().filter_map(|p| p.eierandel).max()).unwrap_or(10_000);
    ut += &format!(
        "\nskattemelding:\n  # Fremførbart underskudd fra tidligere år, per 01.01. Årets underskudd regner skattemeldingen ut selv.\n  underskudd_til_fremfoering: {}\n  anvend_fritaksmetoden: true\n  eierandel_for_fritaksmetoden: {}\n{}{}{}{}  boersnotert: false\n  formuesverdi_aksjer: {}\n",
        k(g.sjekk.aapning.fremfoert),
        k(eierandel),
        blandet,
        uten_fradrag,
        rente_av_skatt,
        rente_skattefri,
        formue
    );
    if megler {
        let marked = spor::markedsverdi_boers(&g.regnskap).map_err(|e| tr!("{aar}/regnskap.md: {e}", aar, e))?;
        ut += &format!("  # Markedsverdien 31.12 av de børsnoterte aksjene, fra regnskapet. Den teller i formuen bak aksjene.\n  markedsverdi_boersnoterte_aksjer: {}\n", k(marked));
    }
    // Det skattemeldingen trenger ut over balansen: et utbytte som ikke er forfalt, er ikke gjeld i
    // formuen, og et lån fra aksjonær oppgis også når det er kortsiktig eller betalt tilbake.
    let foreslaatt = g.tall("avsatt_for_aaret");
    if foreslaatt > 0 {
        ut += &format!("  foreslaatt_utbytte: {}\n", k(foreslaatt));
    }
    let ikke_forfalt = spor::ikke_forfalt_utbytte(&g.regnskap).clamp(0, (g.tall("avsatt_utbytte") - foreslaatt).max(0));
    if ikke_forfalt > 0 {
        ut += &format!("  utbytte_ikke_forfalt: {}\n", k(ikke_forfalt));
    }
    if g.sjekk.aapning.laan > 0 || g.sjekk.spor.iter().any(|p| matches!(p.hendelse, Hendelse::InnskuddEier { .. })) {
        ut += &format!("  laan_fra_aksjonaer: {}\n", k(g.tall("laan_fra_aksjonaer")));
    }
    // Lånet fra et selskap i samme konsern, enten det er lang- eller kortsiktig: gjeld til
    // konsernselskap har egne koder i næringsspesifikasjonen.
    if g.sjekk.selskapslaan_konsern && g.tall("andre_langsiktige_laan") != 0 {
        ut += &format!("  gjeld_til_foretak_i_samme_konsern: {}\n", k(g.tall("andre_langsiktige_laan")));
    }
    // Morselskapet ved utgangen av fjoråret og av året, og opplysningene om rentene i konsernet.
    let foretak = |innrykk: &str, f: &spor::Konsernselskap| format!("{innrykk}navn: {}\n{innrykk}org_nummer: {}\n", sitat(&f.navn), sitat(&f.org_nummer));
    for (nokkel, dato) in [("morselskap_forrige_aar", format!("{}-12-31", aar - 1)), ("morselskap", format!("{aar}-12-31"))] {
        if let Some(mor) = g.selskap.morselskap_ved(&dato) {
            ut += &format!("  {nokkel}:\n{}", foretak("    ", &mor));
        }
    }
    if let Some(oversikt) = &g.sjekk.renteoversikt {
        ut += "  # Rentene i konsernet (skatteloven § 6-41), fra «Rentebegrensning» i regnskapet. Tallet for\n  # selskapet selv regner skattemeldingen ut av rentene i resultatet.\n  rentebegrensning:\n";
        match oversikt {
            spor::Renteoversikt::Annet(annet) => ut += &format!("    oversikt: annet\n{}", foretak("    ", annet)),
            spor::Renteoversikt::Selv(rader) => {
                let andre: Vec<_> = rader.iter().filter(|(f, _)| f.org_nummer != g.selskap.org_nummer).collect();
                ut += if andre.is_empty() { "    oversikt: selv\n    selskaper: []\n" } else { "    oversikt: selv\n    selskaper:\n" };
                for (f, netto) in andre {
                    ut += &format!("      - {}        netto_rentekostnad: {}\n", foretak("        ", f).trim_start(), k(*netto));
                }
            }
        }
        // Rentene til og fra selskaper i samme konsern, for hvert selskap. Regnskapet har dem
        // samlet, så Ekorn kan bare fordele dem når det er ett selskap på hver side.
        let mut renter: Vec<(spor::Konsernselskap, i64, i64)> = Vec::new();
        let kostnad = g.tall("rentekostnad_til_foretak_i_samme_konsern");
        if kostnad != 0 {
            let parter = g.selskap.laangivere_i_konsern(aar)?;
            let [part] = parter.as_slice() else {
                return Err(tr!(
                    "Selskapet har {belop} i rentekostnader til selskaper i samme konsern, og selskap.yaml har {antall} långivere i konsernet. Skattemeldingen skal ha rentene for hvert selskap, og den fordelingen har ikke Ekorn. En regnskapsfører må lage skattemeldingen for {aar}.",
                    belop = kr(kostnad),
                    antall = parter.len(),
                    aar
                ));
            };
            renter.push((part.clone(), kostnad, 0));
        }
        let inntekt = g.tall("renteinntekt_fra_foretak_i_samme_konsern");
        if inntekt != 0 {
            let parter = g.selskap.laantakere_i_konsern(aar)?;
            let [part] = parter.as_slice() else {
                return Err(tr!(
                    "Selskapet har {belop} i renteinntekter fra selskaper i samme konsern, og selskap.yaml har {antall} låntakere i konsernet. Skattemeldingen skal ha rentene for hvert selskap, og den fordelingen har ikke Ekorn. En regnskapsfører må lage skattemeldingen for {aar}.",
                    belop = kr(inntekt),
                    antall = parter.len(),
                    aar
                ));
            };
            match renter.iter_mut().find(|(f, ..)| f == part) {
                Some(rad) => rad.2 = inntekt,
                None => renter.push((part.clone(), 0, inntekt)),
            }
        }
        if !renter.is_empty() {
            ut += "    konsernrenter:\n";
        }
        for (f, kostnad, inntekt) in &renter {
            ut += &format!("      - {}", foretak("        ", f).trim_start());
            for (nokkel, belop) in [("rentekostnad", kostnad), ("renteinntekt", inntekt)] {
                if *belop != 0 {
                    ut += &format!("        {nokkel}: {}\n", k(*belop));
                }
            }
        }
    }

    // Aksjonærene. Hvert utbytte vedtatt i året fordeles etter antall aksjer (aksjeloven § 4-1).
    let har_utbytte = !inn.vedtak.is_empty() || g.sjekk.aapning.avsatt > 0 || g.tall("utbytte_vedtatt_i_aaret") > 0;
    // Aksjene hver har 31.12: en kapitalforhøyelse teller fra den er registrert.
    let antall: Vec<(String, i64)> = g.aksjonaerer()?.into_iter().zip(g.selskap.aksjer_ved(&format!("{aar}-12-31"))).map(|((navn, _), n)| (navn, n)).collect();
    ut += "\naksjonaerer:\n";
    for (i, (navn, n)) in antall.iter().enumerate() {
        let a = &g.yaml["aksjonaerer"][i];
        let fnr = match &a["fodselsnummer"] {
            Yaml::Integer(tall) => format!("{tall:011}"),
            annet => tekst(annet),
        };
        ut += &format!("  - navn: {}\n", sitat(navn));
        if !fnr.is_empty() {
            ut += &format!("    fodselsnummer: {}\n", sitat(&fnr));
        }
        let org = tekst(&a["org_nummer"]);
        if !org.is_empty() {
            ut += &format!("    org_nummer: {}\n", sitat(&org));
        }
        if fnr.is_empty() && org.is_empty() {
            return Err(tr!("selskap.yaml: aksjonæren {navn} mangler fødselsnummer (eller org_nummer for et selskap).", navn));
        }
        let klasse = tekst(&a["aksjeklasse"]);
        ut += &format!("    antall_aksjer: {n}\n    aksjeklasse: {}\n", sitat(if klasse.is_empty() { "ordinære" } else { &klasse }));
        if !har_utbytte {
            ut += "    utbytte_utbetalt: 0\n";
        }
        let innbetalt = tekst(&a["innbetalt_kapital_per_aksje"]);
        if innbetalt.is_empty() {
            return Err(tr!("selskap.yaml: aksjonæren {navn} mangler innbetalt_kapital_per_aksje.", navn));
        }
        ut += &format!("    innbetalt_kapital_per_aksje: {innbetalt}\n");
    }
    if let Some(e) = forhoyelse {
        let nye: Vec<String> = e.nye_aksjer.iter().map(i64::to_string).collect();
        ut += &format!(
            "\n# Kapitalforhøyelsen som ble registrert i Foretaksregisteret i {aar}, fra selskap.yaml: økningen i\n# aksjekapitalen, overkursen og de nye aksjene til hver aksjonær, i samme rekkefølge som over.\nkapitalforhoyelse:\n  registrert: {}\n  aksjekapital: {}\n  overkurs: {}\n  nye_aksjer: [{}]\n",
            e.registrert,
            k(e.aksjekapital),
            k(e.overkurs),
            nye.join(", ")
        );
    }
    if let Some(t) = g.selskap.tilbakebetaling_i(aar) {
        // Oppgaven skal ha hver aksjonærs del per utbetaling (postene 13 og 28). Ekorn vet hva som
        // gikk ut hver dag, ikke til hvem, så utbetalingene må ha gått ut samme dag.
        let mut dager: Vec<&str> = g.sjekk.spor.iter().filter(|p| matches!(p.hendelse, Hendelse::OverkursTilbakebetalt { .. })).map(|p| p.dato.as_str()).collect();
        dager.sort_unstable();
        dager.dedup();
        let [dag] = dager[..] else {
            let dager: Vec<String> = dager.iter().map(|d| crate::veiviser::dato_no(d)).collect();
            return Err(tr!(
                "Overkursen som er betalt tilbake i {aar}, gikk ut av kontoen på flere dager ({dager}). Aksjonærregisteroppgaven skal ha hver aksjonærs del per utbetaling, og Ekorn vet ikke hvem som fikk hva hvilken dag. Regnskapet for {aar} er ført og kontrollert. En regnskapsfører må sende inn {aar}. Gi dem det Ekorn har kommet fram til: ekorn regnskapsforer {aar}",
                aar,
                dager = dager.join(", ")
            ));
        };
        // Likt per aksje, etter aksjene den dagen tilbakebetalingen ble vedtatt.
        let deler: Vec<String> = fordel(t.belop, &g.selskap.aksjer_ved(&t.vedtatt)).into_iter().map(k).collect();
        ut += &format!(
            "\n# Innbetalt overkurs som ble betalt tilbake til aksjonærene i {aar}, etter vedtaket i selskap.yaml: dagen\n# pengene gikk ut, beløpet i alt, og hver aksjonærs del i samme rekkefølge som over.\noverkurs_tilbakebetalt:\n  betalt: {dag}\n  belop: {}\n  per_aksjonaer: [{}]\n",
            k(t.belop),
            deler.join(", ")
        );
    }
    if let Some([over_fem, pant, pantsatt]) = spor::gjeldsnote(&g.regnskap) {
        ut += &format!(
            "\n# Noten om lånet i banken (regnskapsloven § 7-40), fra «Lån i banken» i regnskap.md: det som forfaller\n# mer enn fem år etter 31.12.{aar}, det som er sikret med pant i selskapets eiendeler, og hva de\n# pantsatte eiendelene står til i balansen.\ngjeldsnote:\n  forfaller_etter_fem_aar: {}\n  sikret_med_pant: {}\n  pantsatte_eiendeler: {}\n",
            k(over_fem),
            k(pant),
            k(pantsatt)
        );
    }
    if har_utbytte {
        // Vedtatt i året uten avsetning går fra årets egenkapital. Fjorårets forslag gjorde det i fjor.
        let uten_avsetning = g.tall("utbytte_vedtatt_i_aaret");
        let sum: i64 = inn.vedtak.iter().map(|u| u.belop).sum();
        if sum < uten_avsetning {
            return Err(tr!("Det ble delt ut {belop} i utbytte vedtatt i {aar}. Oppgi datoen generalforsamlingen vedtok det: den skal i aksjonærregisteroppgaven.", belop = kr(uten_avsetning - sum), aar));
        }
        ut += &format!("\nutbytte_uten_avsetning: {}\nutbytte_vedtak:{}\n", k(uten_avsetning), if inn.vedtak.is_empty() { " []" } else { "" });
        for u in &inn.vedtak {
            let dato = u.dato.as_str();
            let d = iso(dato).ok_or_else(|| tr!("«{dato}» er ikke en dato. Skriv den som DD.MM.ÅÅÅÅ.", dato))?;
            if chrono::Datelike::year(&d) != aar {
                return Err(tr!("Vedtaksdatoen {dato} ligger ikke i {aar}. Aksjonærregisteroppgaven for {aar} har med utbytte vedtatt i {aar}: se etter om feil protokoll er brukt. Er datoen riktig, avklar med regnskapsfører.", dato = d.format("%d.%m.%Y"), aar));
            }
            // Fordelt etter aksjene den dagen utbyttet ble vedtatt.
            let aksjer = g.selskap.aksjer_ved(&d.format("%Y-%m-%d").to_string());
            let deler: Vec<String> = fordel(u.belop, &aksjer).into_iter().map(k).collect();
            ut += &format!("  - vedtaksdato: {}\n    belop: {}\n    per_aksjonaer: [{}]\n", d.format("%Y-%m-%d"), k(u.belop), deler.join(", "));
        }
        if let Some(o) = &inn.oppgitt {
            ut += &format!("# Datoen eieren oppga for et vedtak Ekorn ikke fant datoen til.\n{}: {}\n", o.felt(), o.dato());
        }
    }
    Ok(ut)
}
