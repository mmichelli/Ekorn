//! «Lagring» som et vindu viser den: hvor trygt det er, steget eieren står på, stedene,
//! årene, nøkkelen og måtene å legge til et sted på. Alt arbeidet gjøres av
//! [`crate::lager`]; her er stegene et vindu tar, med svaret slik eieren ser det.
//!
//! Det som tar tid (prøve, kopiere, kontrollere, hente tilbake, spørre et lagringssted)
//! bør kjøres i en egen tråd.

use std::path::{Path, PathBuf};

use chrono::NaiveDate;

use crate::lager::{self, Farge, Hemmelig, Oppsett, Plass, Slag, Steg};
use crate::{logg, mottakere, sikre, tr};

use super::steg::Bekreft;
use super::tekst::{kort_sti, uten_kommandoer, uten_kommandoer_linjer};

/// Landene i lista, Norge først. Ekorn foreslår bare Norge.
pub const LAND: [&str; 6] = ["NO", "SE", "DK", "FI", "IS", "DE"];

/// Landene med navn: (kode, navn).
pub fn land() -> Vec<(&'static str, String)> {
    LAND.iter().map(|k| (*k, lager::landnavn(k))).collect()
}

/// Fører svaret i loggen (og detaljene fra forbindelsen for seg), og gir det tilbake slik
/// det vises: uten kommandoene fra terminalen.
pub fn foer(rot: &Path, r: Result<Vec<String>, String>) -> Result<String, String> {
    let _ = logg::foer_svar(rot, "lager", None, &r.clone().map(|l| l.join("\n")));
    foer_detaljer(rot);
    r.map(|l| uten_kommandoer_linjer(&l.join("\n"))).map_err(|e| uten_kommandoer_linjer(&e))
}

/// Feilene fra forbindelsen ordrett, som ikke vises, føres i loggen for seg.
pub fn foer_detaljer(rot: &Path) {
    let d = lager::ta_detaljer();
    if !d.is_empty() {
        let _ = logg::foer(rot, "lager-detaljer", None, &logg::Utfall::Ok, &d, &[]);
    }
}

/// Når en tråd stoppet uten svar.
pub fn stoppet() -> String {
    tr!("Arbeidet stoppet uventet. Ingenting er tapt: originalen ligger på maskinen din. Prøv igjen.")
}

/// Uten nøkkel kan ingenting prøves: den lages først, én gang.
fn med_noekkel(rot: &Path, oppsett: &Oppsett, i_dag: &str) -> Result<(), String> {
    if lager::mangler_noekkel(rot, oppsett) {
        sikre::klargjor_nokkel(rot, oppsett, i_dag)?;
    }
    Ok(())
}

/// Prøver et sted med en liten prøvefil. Går ut av maskinen for et sted på nett.
pub fn proev(rot: &Path, oppsett: &Oppsett, navn: &str, i_dag: &str) -> Result<String, String> {
    foer(rot, med_noekkel(rot, oppsett, i_dag).and_then(|_| lager::proev_navn(rot, oppsett, navn, i_dag)).map(|l| vec![l]))
}

/// Eieren godkjenner lista over hvem som kan lese kopiene, etter å ha sett nøklene
/// (`sett` er avtrykket fra da de ble vist).
pub fn godkjenn_mottakere(rot: &Path, oppsett: &Oppsett, sett: &str) -> Result<String, String> {
    foer(rot, mottakere::godkjenn(rot, oppsett, sett).map(|l| std::iter::once(tr!("Lista er godkjent og signert med din nøkkel. Disse kan lese nye kopier:")).chain(l).collect()))
}

/// Før lista over hvem som kan lese kopiene godkjennes: hver nøkkel, og at eieren kjenner dem.
pub fn mottakerbekreftelse(rot: &Path, oppsett: &Oppsett) -> Bekreft {
    let avtrykk = mottakere::avtrykk(rot);
    let nokler = mottakere::beskriv(rot, oppsett).join("; ");
    let b = Bekreft::ny(tr!("Godkjenne hvem som kan lese kopiene?"), tr!("Nye kopier av regnskapet kan leses med disse nøklene: {nokler}. Godkjenn bare hvis du kjenner hver av dem.", nokler), tr!("godkjenn"), tr!("Godkjenn lista"));
    Bekreft { avtrykk, ..b }
}

/// Før et sted tas ut av lista. Innloggingen til stedet går med, så det kan ikke angres med ett trykk.
pub fn fjernbekreftelse(navn: &str) -> Bekreft {
    Bekreft::ny(tr!("Fjerne {navn} fra lista?", navn), tr!("Ekorn legger ingen flere kopier der. Kopiene som alt ligger der, slettes ikke. Vil du bruke stedet igjen, må du legge det til på nytt."), tr!("fjern"), tr!("Fjern stedet"))
}

/// Lager den krypterte kopien av et låst år på hvert sted.
pub fn sikre(rot: &Path, oppsett: &Oppsett, aar: i32, i_dag: &str) -> Result<String, String> {
    foer(rot, lager::sikre(rot, oppsett, aar, i_dag))
}

/// Lager arbeidskopien og holder den oppdatert, eller slutter med det.
pub fn arbeidskopi(rot: &Path, oppsett: &Oppsett, paa: bool) -> Result<String, String> {
    foer(rot, if paa { lager::arbeidskopi::slaa_paa(rot, oppsett, lager::arbeidskopi::naa()) } else { lager::arbeidskopi::slaa_av(rot, oppsett) })
}

/// Kontrollerer kopiene på hvert sted.
pub fn kontroller(rot: &Path, oppsett: &Oppsett, i_dag: &str) -> Result<String, String> {
    foer(
        rot,
        lager::kontroller(rot, oppsett, i_dag).map(|r| {
            let mut l = Vec::new();
            if r.kontrollert == 0 && r.funn.is_empty() {
                // Ingen år er kopiert ennå: linjene sier det.
            } else if r.funn.is_empty() {
                l.push(tr!("Årskontrollen fant ingenting galt."));
            } else {
                l.extend(r.funn.iter().map(|f| format!("• {f}")));
            }
            l.extend(r.linjer);
            l
        }),
    )
}

/// Lista Ekorn fant i lagringsstedene og eieren må godta før kontrollen, på en ny maskin:
/// (tittelen, teksten, knappen). Bare en liste signert av eieren: en annen godtas bare ved
/// tastaturet, og da sier kontrollen det. Går ut av maskinen.
pub fn listeforslag(rot: &Path, oppsett: &Oppsett) -> Option<(lager::Listeforslag, [String; 3])> {
    let lagre = lager::aapne(oppsett, &lager::Konfig::les(oppsett).ok()?);
    match lager::finn_liste(rot, oppsett, &lagre).valg {
        lager::Listevalg::MaaGodtas(f) if f.trygt() => {
            let tekst = f.tekst();
            Some((f, [tr!("Bruke lista over kopiene fra lagringsstedet?"), tekst, tr!("Bruk lista")]))
        }
        _ => None,
    }
}

/// Eieren har sett lista og vil bruke den: da gjøres kontrollen med den.
pub fn godta_og_kontroller(rot: &Path, oppsett: &Oppsett, f: &lager::Listeforslag, i_dag: &str) -> Result<String, String> {
    match lager::godta_liste(rot, oppsett, f) {
        Ok(()) => kontroller(rot, oppsett, i_dag),
        Err(e) => foer(rot, Err(e)),
    }
}

/// Prøver å hente et år tilbake fra en kopi: (tittel, tekst). Den opplåste kopien pakkes ut i
/// en midlertidig mappe bare eieren kan lese, og slettes igjen. Regnskapsmappa endres ikke.
pub fn hent_tilbake(rot: &Path, oppsett: &Oppsett, aar: i32) -> Result<(String, String), String> {
    match lager::hent_tilbake(rot, oppsett, aar, None) {
        Ok((_, filer, fra)) => Ok((
            tr!("{aar} kan hentes tilbake", aar),
            format!("{}\n\n{}", tr!("Ekorn hentet kopien fra {fra}, låste den opp og pakket ut {n} filer. Den opplåste kopien er slettet igjen, og ingenting i regnskapsmappa er endret.", fra, n = filer.len()), filer.join("\n")),
        )),
        Err(e) => {
            foer_detaljer(rot);
            Err(uten_kommandoer_linjer(&e.vindu()))
        }
    }
}

/// Legger til en mappe som lagringssted. Navnet foreslås fra mappa.
pub fn legg_til_mappe(rot: &Path, oppsett: &Oppsett, sti: &Path, land: &str, i_dag: &str) -> Result<(String, String), String> {
    let navn = lager::foreslaa_navn(&sti.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
    let plass = Plass { navn: navn.clone(), slag: Slag::Mappe { sti: sti.to_path_buf() }, land: sjekk_land(land)?.into(), drift: String::new() };
    lager::legg_til(rot, oppsett, plass, None, i_dag).map(|l| (uten_kommandoer_linjer(&l.join("\n")), navn)).map_err(|e| uten_kommandoer_linjer(&e))
}

/// S3-lagringen eieren har fylt ut. Den hemmelige nøkkelen lagres bare på maskinen.
pub struct S3 {
    pub navn: String,
    pub adresse: String,
    pub bucket: String,
    pub region: String,
    pub nokkel_id: String,
    pub hemmelig: String,
    pub land: String,
}

/// Legger til S3-lagring: (svaret, navnet stedet fikk).
pub fn legg_til_s3(rot: &Path, oppsett: &Oppsett, s: S3, i_dag: &str) -> Result<(String, String), String> {
    let bucket = s.bucket.trim().to_string();
    let navn = if s.navn.trim().is_empty() { lager::foreslaa_navn(&bucket) } else { s.navn.trim().to_string() };
    let plass = Plass { navn: navn.clone(), slag: Slag::S3 { endpoint: s.adresse.trim().into(), bucket, region: s.region.trim().into(), nokkel_id: s.nokkel_id.trim().into() }, land: sjekk_land(&s.land)?.into(), drift: String::new() };
    let h = s.hemmelig.trim().to_string();
    lager::legg_til(rot, oppsett, plass, (!h.is_empty()).then(|| Hemmelig::ny(h)), i_dag).map(|l| (uten_kommandoer_linjer(&l.join("\n")), navn)).map_err(|e| uten_kommandoer_linjer(&e))
}

fn sjekk_land(land: &str) -> Result<&'static str, String> {
    LAND.iter().copied().find(|k| *k == land).ok_or_else(|| tr!("Landet «{land}» er ikke et av dem Ekorn kjenner: {mulige}. Ingenting er lagt til.", land, mulige = LAND.join(", ")))
}

/// Det en invitasjon er.
pub enum Invitasjon {
    /// En adresse til et åpent lagringssted: spør det hvem det er før noe legges til.
    Adresse(String),
    /// En kode: stedet er lagt til, med svaret og navnet det fikk.
    LagtTil(String, Option<String>),
}

/// En kode eller en adresse fra en invitasjon.
pub fn invitasjon(rot: &Path, oppsett: &Oppsett, kode: &str, i_dag: &str) -> Result<Invitasjon, String> {
    let k = kode.trim();
    if k.starts_with("https://") || k.starts_with("http://") {
        return Ok(Invitasjon::Adresse(k.trim_end_matches('/').to_string()));
    }
    let l = lager::bli_med(rot, oppsett, kode, i_dag).map_err(|e| uten_kommandoer_linjer(&e))?;
    Ok(Invitasjon::LagtTil(uten_kommandoer_linjer(&l.join("\n")), siste_navn(oppsett)))
}

fn siste_navn(oppsett: &Oppsett) -> Option<String> {
    lager::Konfig::les(oppsett).ok().and_then(|k| k.plasser.last().map(|p| p.navn.clone()))
}

/// Det et åpent lagringssted sa om seg selv.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Om {
    pub adresse: String,
    pub linje: String,
    pub forklaring: Vec<String>,
    /// Tar imot flere: knappen «Legg til og prøv». Ellers er det fullt.
    pub aapent: bool,
    pub knapp: String,
    pub fullt: String,
}

/// Spør et åpent lagringssted hvem det er. Ingenting om selskapet sendes, og ingenting
/// legges til før eieren har sett svaret og valgt det. Går ut av maskinen.
pub fn spoer_sted(adresse: &str) -> Result<Om, String> {
    let om = lager::paamelding::om(adresse, &lager::s3::Nett::default())?;
    Ok(Om {
        adresse: adresse.to_string(),
        linje: lager::paamelding::omlinje(&om),
        forklaring: vec![
            tr!("Ekorn ber stedet om en plass, og får en nøkkel som bare gjelder den. Ingenting om selskapet sendes, og du trenger ingen konto."),
            tr!("Når du legger det til, prøver Ekorn stedet med en liten prøvefil. Selve kopien lages når et år er sendt inn og låst, og du kan hente den tilbake når som helst."),
            tr!("Adresse: {adresse}", adresse = om.s3),
        ],
        aapent: om.aapent,
        knapp: tr!("Legg til og prøv"),
        fullt: tr!("Stedet er fullt og tar ikke imot flere akkurat nå. Velg et annet lagringssted."),
    })
}

/// Ber om plassen og blir med: (svaret, navnet stedet fikk). Prøv det etterpå.
pub fn ta_plass(rot: &Path, oppsett: &Oppsett, adresse: &str, i_dag: &str) -> Result<(String, Option<String>), String> {
    let r = med_noekkel(rot, oppsett, i_dag).and_then(|_| lager::paamelding::bli_med(rot, oppsett, adresse, &lager::s3::Nett::default(), i_dag));
    foer(rot, r).map(|t| (t, siste_navn(oppsett)))
}

/// Tar et sted ut av lista. Kopiene der slettes ikke.
pub fn fjern(rot: &Path, oppsett: &Oppsett, navn: &str, i_dag: &str) -> Result<String, String> {
    foer(rot, lager::fjern(rot, oppsett, navn, i_dag))
}

/// Skriver gjenopprettingsarket: fila, og hva eieren gjør med den.
pub fn gjenopprettingsark(rot: &Path, oppsett: &Oppsett, i_dag: &str) -> Result<(PathBuf, String), String> {
    lager::gjenopprettingsark(rot, oppsett, i_dag, lager::standardmappe_for_ark().as_deref()).map(|fil| {
        let t = tr!("Gjenopprettingsarket er åpnet fra {fil}. Skriv det ut, legg det et trygt sted, og slett fila: den inneholder nøkkelen din.", fil = kort_sti(&fil));
        (fil, t)
    })
}

/// Nøkkelfila slik den står, og den offentlige delen av nøkkelen (regnet ut fra den
/// hemmelige). Vises og logges aldri.
pub fn noekkel(oppsett: &Oppsett) -> Option<(String, String)> {
    let innhold = std::fs::read_to_string(&oppsett.nokkel).ok()?;
    let offentlig = mottakere::offentlig_fra_hemmelig(&innhold)?;
    Some((innhold, offentlig))
}

/// Den offentlige delen av nøkkelen kopiene i denne mappa er laget med, når nøkkelfila
/// ikke finnes: den en nøkkelring kan ha en kopi av.
pub fn savnet_noekkel(rot: &Path, oppsett: &Oppsett) -> Vec<String> {
    if oppsett.nokkel.exists() {
        return Vec::new();
    }
    mottakere::les(rot).into_iter().map(|m| m.nokkel).collect()
}

/// Legger nøkkelen tilbake fra en nøkkelring (eller en passordbehandler). Bare en nøkkel som
/// hører til denne mappa legges tilbake, og aldri over en fil som finnes. Den offentlige delen
/// regnes ut fra den hemmelige: kommentaren `# public key:` kan hvem som helst skrive.
pub fn legg_tilbake_noekkel(rot: &Path, oppsett: &Oppsett, innhold: &str) -> Result<String, String> {
    let offentlig = mottakere::offentlig_fra_hemmelig(innhold);
    let hoerer_til = offentlig.is_some_and(|o| mottakere::les(rot).iter().any(|m| m.nokkel == o));
    if !hoerer_til {
        return Err(tr!("Nøkkelen i nøkkelringen hører ikke til dette regnskapet. Ingenting er endret."));
    }
    skriv_noekkel(&oppsett.nokkel, innhold).map(|_| tr!("Nøkkelen er lagt tilbake fra nøkkelringen. Kopiene kan låses opp igjen."))
}

/// Skriver nøkkelfila, bare lesbar for eieren der filsystemet kan si det. Skriver aldri over
/// en fil som finnes.
pub fn skriv_noekkel(sti: &Path, innhold: &str) -> Result<(), String> {
    use std::io::Write;
    if let Some(m) = sti.parent() {
        std::fs::create_dir_all(m).map_err(|e| e.to_string())?;
    }
    let mut valg = std::fs::OpenOptions::new();
    valg.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        valg.mode(0o600);
    }
    valg.open(sti).and_then(|mut f| f.write_all(innhold.as_bytes())).map_err(|e| tr!("Kunne ikke skrive nøkkelfila {fil}: {e}", fil = sti.display(), e))
}

/// Tekstene om nøkkelen og nøkkelringen.
pub struct Noekkeltekster {
    pub ta_vare: String,
    pub ta_vare_tekst: String,
    pub ark: String,
    pub kopier: String,
    pub kopiert: String,
    pub i_ringen: String,
    pub fra_ringen_tittel: String,
    pub fra_ringen_tekst: String,
    pub hent_fra_ringen: String,
    pub ikke_i_ringen: String,
}

pub fn noekkeltekster() -> Noekkeltekster {
    Noekkeltekster {
        ta_vare: tr!("Ta vare på nøkkelen"),
        ta_vare_tekst: tr!("Kopiene kan bare låses opp med nøkkelen din. Mister du både maskinen og nøkkelen, kan ingen lese dem: heller ikke Ekorn. Skriv ut gjenopprettingsarket og legg det et trygt sted, eller kopier nøkkelen til passordbehandleren din."),
        ark: tr!("Skriv ut gjenopprettingsark"),
        kopier: tr!("Kopier nøkkelen"),
        kopiert: tr!("Nøkkelen ligger på utklippstavla i ett minutt. Lim den inn i passordbehandleren din som et sikkert notat. Legg den aldri sammen med kopiene."),
        i_ringen: tr!("En kopi av nøkkelen ligger også i nøkkelringen på denne maskinen. Den redder en slettet fil, men ikke en tapt maskin."),
        fra_ringen_tittel: tr!("Nøkkelen ligger i nøkkelringen"),
        fra_ringen_tekst: tr!("Nøkkelfila finnes ikke på denne maskinen, men maskinens nøkkelring har en kopi av den. Ekorn kan legge den tilbake."),
        hent_fra_ringen: tr!("Hent nøkkelen fra nøkkelringen"),
        ikke_i_ringen: tr!("Nøkkelen lå ikke i nøkkelringen likevel. Ingenting er endret."),
    }
}

/// En måte å legge til et sted på.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Maate {
    /// `standard` (Forrådet), `kode`, `mappe` eller `s3`.
    pub id: &'static str,
    pub tittel: String,
    pub under: String,
    /// For `standard`: adressen som spørres.
    pub adresse: Option<String>,
}

/// Måtene å legge til et sted på, og hjelpeteksten under dem.
pub fn maater(oppsett: &Oppsett) -> (Vec<Maate>, String) {
    // Standardstedet først, når denne utgaven av Ekorn har ett: da trengs ingen kode.
    // Har eieren det allerede, tilbys det ikke en gang til.
    let konfig = lager::Konfig::les(oppsett).unwrap_or_default();
    let har_standard = konfig.standard.is_some();
    let mut ut = Vec::new();
    if let Some(adresse) = lager::paamelding::adresse().filter(|_| !har_standard) {
        ut.push(Maate { id: "standard", tittel: tr!("Forrådet"), under: tr!("Ekorns eget lagringssted, med egen sikkerhetskopi. Teller som to av de tre du trenger. Gratis og uten konto."), adresse: Some(adresse) });
    }
    ut.push(Maate { id: "kode", tittel: tr!("En invitasjon"), under: tr!("En kode eller en adresse fra noen som driver et lagringssted."), adresse: None });
    ut.push(Maate { id: "mappe", tittel: tr!("En mappe"), under: tr!("En USB-disk, en NAS, eller en mappe Jottacloud eller Syncthing speiler."), adresse: None });
    ut.push(Maate { id: "s3", tittel: tr!("S3-lagring"), under: tr!("Lagring du leier hos en leverandør i Norge. For deg som kjenner S3."), adresse: None });
    // Hva de tre kan være, sagt med ting folk har.
    let hjelp = if har_standard && konfig.teller() >= lager::MINST {
        tr!("Du har de lagringsstedene du trenger. Flere er valgfritt.")
    } else if har_standard {
        tr!("Forrådet teller som to av de tre du trenger. Det tredje skal ikke hvile på Ekorn: en USB-disk hjemme, en NAS, eller en mappe en skytjeneste speiler.")
    } else {
        tr!("Tre steder kan for eksempel være ett på nett, en USB-disk hjemme og en mappe en skytjeneste speiler.")
    };
    (ut, hjelp)
}

/// Teksten i hvert av skjemaene for å legge til et sted.
pub struct Skjematekster {
    pub tilbake: String,
    pub kode: String,
    pub kode_knapp: String,
    pub mappe: String,
    pub mappe_land: String,
    pub mappe_knapp: String,
    pub mappe_dialog: String,
    pub s3_tittel: String,
    pub s3_tekst: String,
    /// (id, ledetekst), i rekkefølge. `hemmelig` vises ikke mens det skrives.
    pub s3_felt: Vec<(&'static str, String)>,
    pub s3_land: String,
    pub s3_knapp: String,
}

pub fn skjematekster() -> Skjematekster {
    Skjematekster {
        tilbake: tr!("‹ Velg en annen måte"),
        kode: tr!("Lim inn koden du har fått fra den som driver lagringsstedet. Koden er et passord, og vises ikke. Har du fått adressen til et åpent lagringssted (https://…), lim inn den."),
        kode_knapp: tr!("Legg til"),
        mappe: tr!("Velg mappa kopiene skal ligge i. Ekorn spør hvilket land den ligger i, fordi regnskapet skal oppbevares i Norge."),
        mappe_land: tr!("Landet mappa ligger i:"),
        mappe_knapp: tr!("Velg en mappe"),
        mappe_dialog: tr!("Velg mappa kopiene skal ligge i"),
        s3_tittel: tr!("S3-lagring"),
        s3_tekst: tr!("Feltene står hos leverandøren. Den hemmelige nøkkelen lagres bare på denne maskinen, og vises ikke igjen."),
        s3_felt: vec![("navn", tr!("Navn i Ekorn")), ("adresse", tr!("Adresse (https://…)")), ("bucket", tr!("Bøtte (bucket)")), ("region", tr!("Region")), ("nokkel_id", tr!("Nøkkel-id")), ("hemmelig", tr!("Hemmelig nøkkel"))],
        s3_land: tr!("Land"),
        s3_knapp: tr!("Legg til og prøv"),
    }
}

/// Steget eieren står på mens lagringen settes opp.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stegside {
    pub nr: usize,
    /// «Steg 1 av 3».
    pub overskrift: String,
    pub tittel: String,
    pub setning: String,
    /// `velg_sted`, `proev` eller `forste_kopi`.
    pub id: &'static str,
    /// For `proev`: (knapp, navnet på stedet). For `forste_kopi`: (knapp, året).
    pub knapp: Option<(String, String)>,
}

/// Ett lagringssted i lista.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sted {
    pub navn: String,
    pub under: String,
    /// `success`, `warning` eller `error`.
    pub farge: &'static str,
    pub farge_hjelp: String,
}

/// Ett år i lista.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Aar {
    pub aar: i32,
    pub tekst: String,
    /// Det finnes en kopi: knappen «Prøv å hente tilbake».
    pub kan_hentes: bool,
}

/// Lista over hvem som kan lese kopiene, når eieren ikke har godkjent den slik den står.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mottakerside {
    pub tittel: String,
    pub tekst: String,
    /// Én linje per nøkkel, hele nøkkelen, med merknaden og om den er ny.
    pub nokler: Vec<String>,
    pub knapp: String,
    /// Avtrykket av lista som vises, til [`godkjenn_mottakere`].
    pub avtrykk: String,
}

/// Kopien av det som ikke er låst. Knappen slår den på eller av.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arbeidskopiside {
    pub tittel: String,
    pub tekst: String,
    pub knapp: String,
    pub paa: bool,
}

/// Hele «Lagring».
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Side {
    pub tittel: String,
    /// Det viktigste først, alltid: hvor trygt det er.
    pub sammendrag: String,
    pub minst: Option<String>,
    /// Når lista over hvem som kan lese kopiene ikke er godkjent: den, og knappen som godkjenner.
    pub mottakere: Option<Mottakerside>,
    /// `None` når lagringen er satt opp.
    pub steg: Option<Stegside>,
    pub noekkel_finnes: bool,
    pub steder_tittel: String,
    pub steder: Vec<Sted>,
    pub proev: String,
    pub fjern_hjelp: String,
    pub kontroller: String,
    pub aar_tittel: String,
    pub aar: Vec<Aar>,
    pub hent: String,
    /// `None` når alt er låst, eller lagringen ikke er satt opp.
    pub arbeidskopi: Option<Arbeidskopiside>,
    pub merk_tittel: String,
    pub advarsler: Vec<String>,
    pub legg_til_tittel: String,
    pub drift: String,
}

pub fn side(rot: &Path, oppsett: &Oppsett, i_dag: NaiveDate) -> Side {
    let steg = lager::steg(rot, oppsett, i_dag);
    let stegside = (steg != Steg::Ferdig).then(|| {
        let (nr, tittel, setning) = lager::stegtekst(&steg);
        let (id, knapp) = match &steg {
            Steg::VelgSted { .. } | Steg::VelgUavhengig => ("velg_sted", None),
            Steg::Proev { navn } => ("proev", Some((tr!("Prøv {navn}", navn), navn.clone()))),
            Steg::ForsteKopi { aar } => ("forste_kopi", Some((tr!("Lag kopien"), aar.to_string()))),
            Steg::Ferdig => ("ferdig", None),
        };
        Stegside { nr, overskrift: tr!("Steg {nr} av 3", nr), tittel, setning, id, knapp }
    });
    let konfig = lager::Konfig::les(oppsett).unwrap_or_default();
    let steder = konfig
        .plasser
        .iter()
        .zip(lager::plasstatus(rot, oppsett, i_dag))
        .map(|(p, st)| {
            let under = match &st.hva_vindu() {
                Some(g) => format!("{}, {}\n{} {g}", p.hvor(), lager::landnavn(&p.land), st.tekst),
                None => format!("{}, {}\n{}", p.hvor(), lager::landnavn(&p.land), st.tekst),
            };
            let (farge, farge_hjelp) = match st.farge {
                Farge::Gronn => ("success", tr!("I orden")),
                Farge::Gul => ("warning", tr!("Trenger en kontroll")),
                Farge::Rod => ("error", tr!("Virker ikke")),
            };
            Sted { navn: p.navn.clone(), under, farge, farge_hjelp }
        })
        .collect();
    let o = lager::oversikt(rot, oppsett, i_dag);
    let vis_aar = o.aar.iter().any(|(_, t)| *t != lager::Tilstand::IkkeSikret);
    Side {
        tittel: tr!("Lagring"),
        sammendrag: uten_kommandoer(&lager::sammendrag(rot, oppsett, i_dag)),
        arbeidskopi: lager::arbeidskopi::linje(rot, oppsett).filter(|_| oppsett.nokkel.exists()).map(|l| {
            let paa = lager::arbeidskopi::er_paa(rot, oppsett);
            Arbeidskopiside {
                tittel: tr!("Det du holder på med"),
                tekst: uten_kommandoer(&l),
                knapp: if paa { tr!("Slutt å holde kopien oppdatert") } else { tr!("Kopier nå, og hold kopien oppdatert") },
                paa,
            }
        }),
        minst: lager::minst_tekst(oppsett),
        mottakere: match mottakere::status(rot, oppsett) {
            mottakere::Status::IkkeGodkjent { grunn, .. } => Some(Mottakerside {
                avtrykk: mottakere::avtrykk(rot),
                tittel: tr!("Hvem kan lese kopiene?"),
                tekst: tr!("{grunn} Ingen kopier lages før du har godkjent lista. Sjekk hver nøkkel: en nøkkel du ikke kjenner, kan noen ha lagt til. Fjern den fra {fil} før du godkjenner.", grunn, fil = mottakere::FIL),
                nokler: mottakere::beskriv(rot, oppsett),
                knapp: tr!("Godkjenn lista"),
            }),
            _ => None,
        },
        steg: stegside,
        noekkel_finnes: oppsett.nokkel.exists(),
        steder_tittel: tr!("Lagringssteder"),
        steder,
        proev: tr!("Prøv"),
        fjern_hjelp: tr!("Fjern fra lista. Kopiene der slettes ikke."),
        kontroller: tr!("Kontroller nå"),
        aar_tittel: tr!("År"),
        aar: if vis_aar { o.aar.iter().map(|(a, t)| Aar { aar: *a, tekst: lager::tilstandstekst(*a, t), kan_hentes: *t != lager::Tilstand::IkkeSikret }).collect() } else { Vec::new() },
        hent: tr!("Prøv å hente tilbake"),
        merk_tittel: tr!("Merk"),
        advarsler: o.advarsler.iter().map(|a| uten_kommandoer(a)).collect(),
        legg_til_tittel: tr!("Legg til et lagringssted"),
        drift: tr!("Driv et lagringssted for venner …"),
    }
}
