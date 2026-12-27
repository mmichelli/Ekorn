//! Skattemeldingen for AS (RF-1028) og konvolutten den sendes i sammen med
//! næringsspesifikasjonen. Portet fra `wenche.skattemelding_xml`,
//! `wenche.skattemelding_konvolutt` og `wenche.skattemelding` (MIT). Skjemaene ligger i
//! `skjema/skattemelding/`.
//!
//! Dokumentene trenger partsnummeret fra den forhåndsutfylte skattemeldingen, som
//! Skatteetaten utleverer. Modulen bygger bare dokumentene. Ingenting sendes herfra.

use base64::Engine;

use super::aarsregnskap::{heltall, valider_periode};
use super::config::{self, Aarsregnskap, Foretak, Rentebegrensning, Renteoversikt, SkattemeldingKonfig};
use super::kodelister::{self, Liste};
use super::naering;
use super::skatt::{beregn_skatt, Skatteberegning};
use crate::tr;
use super::xml::El;


/// Skatteetaten gir ut nye skjemaer for hvert inntektsår. Ekorn har dem for 2025
/// (skattemelding v5, næringsspesifikasjon v6) og 2026 (v6 og v7), se `skjema/skattemelding/`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Skjema {
    Aar2025,
    Aar2026,
}

impl Skjema {
    /// Skjemaene for inntektsåret. Et år Ekorn ikke har skjemaene for stoppes, i stedet for
    /// å sende på et skjema som kanskje ikke gjelder.
    pub fn for_aar(aar: i32) -> Result<Skjema, String> {
        match aar {
            2025 => Ok(Skjema::Aar2025),
            2026 => Ok(Skjema::Aar2026),
            _ => Err(tr!("Ekorn har ikke Skatteetatens skjemaer for inntektsår {aar} (bare 2025 og 2026). Oppdater Ekorn, eller lever skattemeldingen i Altinn.", aar)),
        }
    }

    pub fn inntektsaar(self) -> i32 {
        match self {
            Skjema::Aar2025 => 2025,
            Skjema::Aar2026 => 2026,
        }
    }

    pub fn ns_skattemelding(self) -> &'static str {
        match self {
            Skjema::Aar2025 => "urn:no:skatteetaten:fastsetting:formueinntekt:skattemelding:upersonlig:ekstern:v5",
            Skjema::Aar2026 => "urn:no:skatteetaten:fastsetting:formueinntekt:skattemelding:upersonlig:ekstern:v6",
        }
    }

    pub fn ns_naeringsspesifikasjon(self) -> &'static str {
        match self {
            Skjema::Aar2025 => "urn:no:skatteetaten:fastsetting:formueinntekt:naeringsspesifikasjon:ekstern:v6",
            Skjema::Aar2026 => "urn:no:skatteetaten:fastsetting:formueinntekt:naeringsspesifikasjon:ekstern:v7",
        }
    }
}
const NS_KONVOLUTT: &str = "no:skatteetaten:fastsetting:formueinntekt:skattemeldingognaeringsspesifikasjon:request:v2";

/// Navnet systemet oppgir til Skatteetaten.
const SYSTEMNAVN: &str = "Ekorn";

/// Alt som hører til én skattemelding.
#[derive(Debug, Clone)]
pub struct Bygg {
    pub naeringsspesifikasjon: String,
    pub skattemelding: String,
    /// De to dokumentene pakket for innsending.
    pub konvolutt: String,
    pub beregning: Skatteberegning,
    /// (Samlet verdi før verdsettingsrabatt, samlet gjeld), når formuesverdien er oppgitt.
    pub formue: Option<(i64, i64)>,
    /// Netto verdi bak aksjene: verdi før rabatt minus gjeld, aldri under 0.
    pub verdi_bak_aksjene: Option<i64>,
}

/// Grunnlaget for formuen bak aksjene. Formuesverdien av aksjene selskapet eier (RF-1088S)
/// erstatter bokført verdi, og bank og fordringer regnes til pålydende. `None` når verken
/// formuesverdien eller en overstyring er oppgitt.
///
/// To poster i balansen er ikke gjeld her (skatteloven § 4-3 første ledd): utbytte som ikke er
/// forfalt 31.12 (bokstav d), enten styret bare har foreslått det eller betalingsdagen er året
/// etter, og årets skatt, som ikke er fastsatt ved utgangen av året (bokstav e). Forfalt
/// utbytte og skatt fra tidligere år er gjeld.
pub fn formue_inputs(r: &Aarsregnskap, konfig: &SkattemeldingKonfig, aarets_skatt: f64) -> Option<(i64, i64)> {
    let b = &r.balanse;
    let uten = (konfig.foreslaatt_utbytte + konfig.utbytte_ikke_forfalt).clamp(0.0, b.avsatt_utbytte.max(0.0)) + aarets_skatt.clamp(0.0, b.betalbar_skatt.max(0.0));
    let gjeld = heltall(b.sum_langsiktig_gjeld() + b.sum_kortsiktig_gjeld() - uten);
    if let Some(overstyrt) = konfig.samlet_verdi_bak_aksjene {
        return Some((heltall(overstyrt).max(0) + gjeld, gjeld));
    }
    let aksjer = konfig.formuesverdi_aksjer?;
    // Børsnoterte aksjer teller med kursverdien 31.12, uten rabatt (skatteloven § 4-12 første og
    // sjuende ledd), ikke med det de står til i balansen.
    let boersnoterte = konfig.markedsverdi_boersnoterte_aksjer.unwrap_or(0.0);
    Some((heltall(aksjer + boersnoterte + b.sum_bankinnskudd() + b.kortsiktige_fordringer + b.sum_langsiktige_fordringer()), gjeld))
}

/// Det skattemeldingen krever av et år med børsnoterte aksjer. Tom liste betyr at den kan bygges.
fn valider_boersnoterte(r: &Aarsregnskap, konfig: &SkattemeldingKonfig) -> Vec<String> {
    let (res, bokfoert) = (&r.resultat, r.balanse.markedsbaserte_aksjer);
    let mut feil = super::aarsregnskap::valider_megler(r);
    if konfig.markedsverdi_boersnoterte_aksjer.is_some_and(|m| m < 0.0) {
        feil.push(tr!("skattemelding.markedsverdi_boersnoterte_aksjer er negativ. Det kan en markedsverdi ikke være. Lag tallgrunnlaget på nytt: ekorn config <år>"));
    }
    // Uten fritaksmetoden er nedskrivningen en midlertidig forskjell som gir utsatt skatt, og
    // gevinst og tap er skattepliktige. Det regner Ekorn ikke. Det gjelder også aksjer i andre
    // selskaper som er skrevet ned.
    // Markedsverdien står i tallgrunnlaget hvert år selskapet har en konto hos megler, også når alt er solgt.
    let megler = konfig.markedsverdi_boersnoterte_aksjer.is_some() || bokfoert != 0.0 || res.nedskrivning_av_finansielle_eiendeler != 0.0 || res.reversering_av_nedskrivning != 0.0;
    if !konfig.anvend_fritaksmetoden && megler {
        feil.push(tr!("Regnskapet har børsnoterte aksjer, eller aksjer som er skrevet ned, og skattemelding.anvend_fritaksmetoden er satt til false. Ekorn lager bare skattemeldingen for slike aksjer når de er omfattet av fritaksmetoden (skatteloven § 2-38). Avklar med regnskapsfører."));
    }
    if bokfoert > 0.0 && konfig.samlet_verdi_bak_aksjene.is_none() && konfig.formuesverdi_aksjer.is_some() {
        match konfig.markedsverdi_boersnoterte_aksjer {
            None => feil.push(tr!("skattemelding.markedsverdi_boersnoterte_aksjer mangler. Balansen har børsnoterte aksjer, og formuen bak aksjene i selskapet regnes med markedsverdien av dem 31.12. Lag tallgrunnlaget på nytt: ekorn config <år>")),
            // Aksjene står til det laveste av kostpris og markedsverdi, så markedsverdien er aldri lavere.
            Some(marked) if marked.round_ties_even() < bokfoert => {
                feil.push(tr!("skattemelding.markedsverdi_boersnoterte_aksjer er {marked} kr, lavere enn det aksjene står til i balansen ({bokfoert} kr). Aksjene står til det laveste av kostpris og markedsverdi, så det kan ikke stemme. Lag tallgrunnlaget på nytt: ekorn config <år>", marked = heltall(marked), bokfoert = heltall(bokfoert)));
            }
            Some(_) => {}
        }
    }
    feil
}

/// `<tag><beloep><beloepSomHeltall>1</beloepSomHeltall></beloep></tag>`, uten erOverstyrt.
/// For avledede felt der Skatteetaten skjuler verdien når overstyring er satt.
fn heltall_med_beloep(parent: &mut El, tag: &str, verdi: i64) {
    parent.barn(tag).barn("beloep").tekst("beloepSomHeltall", verdi.to_string());
}

fn overstyrt_heltall(parent: &mut El, tag: &str, verdi: i64) {
    let el = parent.barn(tag);
    el.barn("beloep").tekst("beloepSomHeltall", verdi.to_string());
    el.barn("erOverstyrt").tekst("boolsk", "true");
}

/// Et norsk foretak, slik skjemaet vil ha det: navn, organisasjonsnummer og land.
fn foretak_xml(el: &mut El, f: &Foretak) {
    el.barn("navn").tekst("organisasjonsnavn", f.navn.clone());
    if !f.org_nummer.is_empty() {
        el.barn("identifikator").tekst("identifikator", f.org_nummer.clone());
    }
    el.barn("landkode").tekst("landkode", "NO");
}

/// Opplysningene om rentene i konsernet (skatteloven § 6-41), når netto rentekostnader i den
/// norske delen av konsernet er 25 millioner kroner eller lavere. Da kuttes ikke fradraget,
/// og det selskapet har ført til fradrag, er lik netto rentekostnader.
///
/// Renter på skatt (`rente_av_skatt`) gir ikke fradrag (§ 6-40 femte ledd), og er ikke med i
/// rentekostnadene her. Renter på tilbakebetalt skatt (`rente_skattefri`) regnes ikke som
/// inntekt (§ 5-60), og er ikke med i renteinntektene.
fn rentebegrensning_xml(el: &mut El, r: &Aarsregnskap, rb: &Rentebegrensning, rente_av_skatt: f64, rente_skattefri: f64) {
    fn boolsk(el: &mut El, tag: &str, verdi: bool) {
        el.barn(tag).tekst("boolsk", if verdi { "true" } else { "false" });
    }
    fn beloep(el: &mut El, tag: &str, verdi: i64) {
        el.barn(tag).tekst("beloepSomHeltall", verdi.to_string());
    }
    // Samme tall som næringsspesifikasjonen har på rentekodene, uten rentene på skatt: de gir
    // ikke fradrag eller er ikke inntekt, og er ikke med i netto rentekostnader.
    let res = &r.resultat;
    let kostnad = heltall(res.rentekostnad_til_foretak_i_samme_konsern) + heltall(res.rentekostnader) - heltall(rente_av_skatt);
    let inntekt = heltall(res.renteinntekt_fra_foretak_i_samme_konsern) + heltall(res.andre_finansinntekter) - heltall(rente_skattefri);

    boolsk(el, "harRentekostnadLavereEnnTerskelbeloepPerNorskDelAvKonsern", true);
    boolsk(el, "erKonsernIhtRegelverkForRentebegrensning", true);
    if let Renteoversikt::Selv(andre) = &rb.oversikt {
        let egen = (Foretak { navn: r.selskap.navn.clone(), org_nummer: r.selskap.org_nummer.split_whitespace().collect() }, (kostnad - inntekt) as f64);
        for (i, (f, netto)) in std::iter::once(&egen).chain(andre).enumerate() {
            let rad = el.barn("annetSelskapIKonsern");
            rad.tekst("id", (i + 1).to_string());
            rad.barn("selskapetsNavn").tekst("organisasjonsnavn", f.navn.clone());
            rad.barn("selskapetsOrganisasjonsnummer").tekst("organisasjonsnummer", f.org_nummer.clone());
            beloep(rad, "nettoRentekostnad", heltall(*netto));
            beloep(rad, "nettoFradragsfoertRentekostnad", heltall(*netto));
        }
    }
    let grunnlag = el.barn("grunnlagForBeregningAvSelskapetsNettoRentekostnad");
    beloep(grunnlag, "totalRentekostnad", kostnad);
    beloep(grunnlag, "totalRenteinntekt", inntekt);
    if !rb.konsernrenter.is_empty() {
        let naerstaaende = el.barn("grunnlagForBeregningAvSelskapetsNettoRentekostnadTilNaerstaaendeMv");
        for (i, k) in rb.konsernrenter.iter().enumerate() {
            let rad = naerstaaende.barn("transaksjonTilEllerFraNaerstaaendeMv");
            rad.tekst("id", (i + 1).to_string());
            foretak_xml(rad.barn("naerstaaendePart"), &k.foretak);
            for (tag, verdi) in [("rentekostnadBetaltTilSelskapMvISammeKonsern", heltall(k.rentekostnad)), ("renteinntektMottattFraSelskapMvISammeKonsern", heltall(k.renteinntekt))] {
                if verdi != 0 {
                    beloep(rad, tag, verdi);
                }
            }
        }
    }
    match &rb.oversikt {
        Renteoversikt::Annet(annet) => {
            boolsk(el, "annetForetakRapportererPaaVegneAvKonsern", true);
            foretak_xml(el.barn("annetForetakSomRapportererPaaVegneAvKonsern"), annet);
        }
        Renteoversikt::Selv(_) => boolsk(el, "annetForetakRapportererPaaVegneAvKonsern", false),
    }
}

fn skattemelding_xml(r: &Aarsregnskap, konfig: &SkattemeldingKonfig, beregning: &Skatteberegning, formue: Option<(i64, i64)>, partsnummer: u64, skjoenn: bool, skjema: Skjema) -> String {
    // Årets underskudd er skattemessig, ikke regnskapsmessig: et holdingselskap med fritatt
    // utbytte kan ha regnskapsmessig overskudd og skattemessig underskudd samtidig.
    let aarets_underskudd = heltall(-beregning.skattepliktig_inntekt_brutto).max(0);
    let fremfoert = konfig.underskudd_til_fremfoering.trunc() as i64;

    let mut rot = El::rot("skattemelding", skjema.ns_skattemelding());
    rot.tekst("partsnummer", partsnummer.to_string());
    rot.tekst("inntektsaar", r.regnskapsaar.to_string());

    if fremfoert > 0 || aarets_underskudd > 0 {
        let iou = rot.barn("inntektOgUnderskudd");
        let utf = iou.barn("underskuddTilFremfoering");
        if fremfoert > 0 {
            utf.barn("fremfoertUnderskuddFraTidligereAar").tekst("beloepSomHeltall", fremfoert.to_string());
        }
        if aarets_underskudd > 0 {
            heltall_med_beloep(utf, "fremfoerbartUnderskuddIInntekt", aarets_underskudd + fremfoert);
            iou.barn("inntektsfradrag").barn("underskudd").tekst("beloepSomHeltall", aarets_underskudd.to_string());
            iou.barn("inntektFoerFradragForEventueltAvgittKonsernbidrag").tekst("beloepSomHeltall", (-aarets_underskudd).to_string());
            heltall_med_beloep(iou, "samletUnderskudd", aarets_underskudd);
        }
    }

    // Formuesgrunnlaget bak aksjene. Feltene er avledet hos Skatteetaten, og settes
    // overstyrt så seksjonen vises og verdien utledes riktig.
    if let Some((foer_rabatt, gjeld)) = formue {
        let fog = rot.barn("formueOgGjeld");
        overstyrt_heltall(fog, "samletVerdiFoerEventuellVerdsettingsrabatt", foer_rabatt);
        overstyrt_heltall(fog, "samletGjeld", gjeld);
    }

    let opl = rot.barn("opplysningOmSkattesubjekt");
    opl.tekst("erBoersnotert", if konfig.boersnotert { "true" } else { "false" });
    // Utbytte vedtatt i året er en ytelse, og et lån fra aksjonær også når det er betalt tilbake.
    opl.tekst("harYtelseMellomAksjonaerEllerNaerstaaendeOgSelskapEllerSelskapetsDatterselskap", if naering::har_ytelse(r, konfig) { "true" } else { "false" });
    if konfig.morselskap_forrige_aar.is_some() || konfig.morselskap.is_some() {
        let eierskap = opl.barn("eierskap");
        for (tag, mor) in [("ultimatMorforetakVedUtgangAvForrigeInntektsaar", &konfig.morselskap_forrige_aar), ("ultimatMorforetakVedUtgangAvInntektsaaret", &konfig.morselskap)] {
            if let Some(mor) = mor {
                foretak_xml(eierskap.barn(tag), mor);
            }
        }
    }

    // En innsending mot en skjønnsfastsatt skattemelding er en klage, og må ha flagget.
    if skjoenn {
        rot.tekst("gjelderSkjoennsfastsetting", "true");
    }

    if let Some((foer_rabatt, gjeld)) = formue {
        heltall_med_beloep(rot.barn("verdsettingAvAksje"), "samletVerdiBakAksjeneISelskapet", (foer_rabatt - gjeld).max(0));
    }
    if let Some(rb) = &konfig.rentebegrensning {
        // Delen heter «rentebegrensning» i skjemaet for 2025, og «rentebegrensningFastland» fra 2026.
        let del = if skjema == Skjema::Aar2025 { "rentebegrensning" } else { "rentebegrensningFastland" };
        rentebegrensning_xml(rot.barn("begrensningAvRentefradragIKonsernOgMellomNaerstaaende").barn(del), r, rb, konfig.rentekostnad_paa_skatt, konfig.renteinntekt_paa_skatt);
    }
    rot.skriv()
}

/// Pakker skattemeldingen og næringsspesifikasjonen i konvolutten Skatteetaten krever.
/// `dokument_id` er id-en til den forhåndsutfylte skattemeldingen innsendingen bygger på.
fn konvolutt(skattemelding: &str, naeringsspesifikasjon: &str, inntektsaar: i32, org_nummer: &str, dokument_id: Option<&str>, klage: bool) -> String {
    let b64 = |xml: &str| base64::engine::general_purpose::STANDARD.encode(xml.as_bytes());
    let mut rot = El::rot("skattemeldingOgNaeringsspesifikasjonRequest", NS_KONVOLUTT);
    let dokumenter = rot.barn("dokumenter");
    for (slag, xml) in [("skattemeldingUpersonlig", skattemelding), ("naeringsspesifikasjon", naeringsspesifikasjon)] {
        let d = dokumenter.barn("dokument");
        d.tekst("type", slag);
        d.tekst("encoding", "utf-8");
        d.tekst("content", b64(xml));
    }
    if let Some(id) = dokument_id.filter(|id| !id.is_empty()) {
        let referanse = rot.barn("dokumentreferanseTilGjeldendeDokument");
        referanse.tekst("dokumenttype", "skattemeldingUpersonlig");
        referanse.tekst("dokumentidentifikator", id);
    }
    rot.tekst("inntektsaar", inntektsaar.to_string());
    let info = rot.barn("innsendingsinformasjon");
    info.tekst("innsendingstype", "komplett");
    info.tekst("opprettetAv", SYSTEMNAVN);
    if !org_nummer.is_empty() {
        info.tekst("tin", org_nummer);
    }
    info.tekst("innsendingsformaal", if klage { "klage" } else { "egenfastsetting" });
    rot.skriv()
}

/// Bygger skattemeldingen, næringsspesifikasjonen og konvolutten fra `config.yaml`.
/// `skjoenn` settes når gjeldende skattemelding hos Skatteetaten er skjønnsfastsatt:
/// innsendingen blir da en klage. Feil returneres som lesbare meldinger, og da bygges
/// ingenting.
pub fn bygg(yaml: &str, partsnummer: u64, dokument_id: Option<&str>, skjoenn: bool) -> Result<Bygg, Vec<String>> {
    bygg_med(None, yaml, partsnummer, dokument_id, skjoenn)
}

/// Som [`bygg`], men på et bestemt skjema uansett inntektsår. Brukes av testene som
/// sammenligner med Wenche, som skriver 2025-skjemaene for alle år.
pub fn bygg_etter(skjema: Skjema, yaml: &str, partsnummer: u64, dokument_id: Option<&str>, skjoenn: bool) -> Result<Bygg, Vec<String>> {
    bygg_med(Some(skjema), yaml, partsnummer, dokument_id, skjoenn)
}

fn bygg_med(skjema: Option<Skjema>, yaml: &str, partsnummer: u64, dokument_id: Option<&str>, skjoenn: bool) -> Result<Bygg, Vec<String>> {
    let rot = config::les_raa(yaml).map_err(|e| vec![e.melding])?;
    let feil = config::valider_selskap_for_skattemelding(&rot);
    if !feil.is_empty() {
        return Err(feil);
    }
    let (r, konfig) = config::les_skattemelding(&rot).map_err(|e| vec![e.melding])?;
    // Skattemeldingen leveres per kalenderår, fra samme periode som årsregnskapet.
    let feil = valider_periode(&r);
    if !feil.is_empty() {
        return Err(feil);
    }
    // Skattemeldingen føres i hele kroner. Postene rundes først og summene regnes fra dem,
    // ellers kan en sum avvike med en krone fra postene den består av.
    let r = r.i_hele_kroner();
    let (eiendeler, ek_og_gjeld) = (heltall(r.balanse.sum_eiendeler()), heltall(r.balanse.sum_egenkapital() + r.balanse.sum_langsiktig_gjeld() + r.balanse.sum_kortsiktig_gjeld()));
    if eiendeler != ek_og_gjeld {
        return Err(vec![tr!("Balansen går ikke opp i hele kroner: sum eiendeler er {eiendeler} kr, sum egenkapital og gjeld er {ek_og_gjeld} kr. Skatteetaten avviser en næringsspesifikasjon der de to ikke er like.", eiendeler, ek_og_gjeld)]);
    }
    let feil = valider_boersnoterte(&r, &konfig);
    if !feil.is_empty() {
        return Err(feil);
    }
    let skjema = match skjema {
        Some(s) => s,
        None => Skjema::for_aar(r.regnskapsaar).map_err(|e| vec![e])?,
    };
    let ukjente: Vec<String> = konfig
        .naeringsspesifikasjonsposter
        .iter()
        .filter(|p| !kodelister::finnes(skjema, Liste::ResultatregnskapOgBalanse, &p.kode))
        .map(|p| tr!("naeringsspesifikasjon.poster: koden «{kode}» ({kategori}) finnes ikke i Skatteetatens kodeliste for inntektsår {aar}.", kode = p.kode, kategori = p.kategori, aar = skjema.inntektsaar()))
        .collect();
    if !ukjente.is_empty() {
        return Err(ukjente);
    }
    let beregning = beregn_skatt(&r.resultat, &konfig);
    let formue = formue_inputs(&r, &konfig, beregning.beregnet_skatt);
    let naeringsspesifikasjon = naering::generer(&r, partsnummer, &konfig, skjema).map_err(|e| vec![e])?;
    let skattemelding = skattemelding_xml(&r, &konfig, &beregning, formue, partsnummer, skjoenn, skjema);
    let konvolutt = konvolutt(&skattemelding, &naeringsspesifikasjon, r.regnskapsaar, &r.selskap.org_nummer, dokument_id, skjoenn);
    Ok(Bygg { naeringsspesifikasjon, skattemelding, konvolutt, beregning, formue, verdi_bak_aksjene: formue.map(|(foer, gjeld)| (foer - gjeld).max(0)) })
}
