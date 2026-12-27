//! Hva som skal dokumenteres for det som er ført (bokføringsloven § 10).

use super::*;

/// Et bilag året trenger. Bankgebyrer og renter er dokumentert av bankens egne
/// utskrifter, og står ikke her.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bilagskrav {
    /// Steget kravet følger av: `linje-N`, `ubetalt-N` eller `saldo`.
    pub id: String,
    /// Det som er ført, slik eieren kjenner det igjen. Alltid bokmål: det er en del av
    /// nøkkelen et vedlagt bilag lagres under i `bilag.yaml`, og skal ikke endre seg med språket.
    pub gjelder: String,
    /// Dokumentet som trengs.
    pub dokument: String,
    pub hvorfor: String,
    /// Påkrevd etter loven. Ellers anbefalt.
    pub paakrevd: bool,
}

pub(super) fn b10() -> String {
    tr!("Bokførte opplysninger skal være dokumentert (bokføringsloven § 10).")
}

/// Fra 1. januar 2027 skal kjøp fra andre bokføringspliktige dokumenteres med en elektronisk
/// faktura (bokføringsloven § 10 annet ledd), som oppbevares i sitt opprinnelige format
/// (§ 13 annet ledd), jf. endringslov 2026-06-19 nr. 39 og res. 2026-06-19 nr. 1154.
pub(super) fn med_efaktura(hvorfor: String, dato: &str) -> String {
    if aar_i(dato) < 2027 {
        return hvorfor;
    }
    format!("{hvorfor} {}", tr!("Fra 2027 skal en faktura fra en annen bokføringspliktig komme som elektronisk faktura, som EHF (bokføringsloven § 10 annet ledd), og den skal oppbevares i sitt opprinnelige format (§ 13). Får du bare en PDF, avklar med regnskapsfører."))
}

/// Året i en dato skrevet ÅÅÅÅ-MM-DD.
pub(super) fn aar_i(dato: &str) -> i32 {
    dato.get(..4).and_then(|a| a.parse().ok()).unwrap_or(0)
}

/// Hva forskuddsskatt er, og hva som skjer når den er større enn skatten.
/// Bilaget når skatten for fjoråret er fastsatt til et annet beløp enn det som var avsatt.
pub(super) fn fastsatt_bilag() -> (String, String, bool) {
    (
        tr!("Skatteoppgjøret, som viser skatten slik den ble fastsatt"),
        tr!("Bokførte opplysninger skal være dokumentert (bokføringsloven § 10). Skatteoppgjøret viser hva skatten ble fastsatt til, og dermed hvor mye av beløpet som er skattekostnad i år."),
        true,
    )
}

/// `valgt` er svaret eieren ga på linja.
pub(super) fn bilagskrav(id: &str, l: &Banklinje, h: &Hendelse, valgt: &str, automatisk: bool, vedtak: Option<&str>) -> Option<Bilagskrav> {
    use Hendelse::*;
    let (dokument, hvorfor, paakrevd): (String, String, bool) = match h {
        // Forsinkelsesrenter til Skatteetaten står ikke på kontoutskriften som renter, og
        // skatteoppgjøret viser dem ikke.
        Debetrente { .. } if valgt == "forsinkelsesrente" => (tr!("Kravet fra Skatteetaten, som viser forsinkelsesrentene"), b10(), true),
        SkattBetalt { .. } if valgt == "skatt_forsinket" => (tr!("Kravet fra Skatteetaten, som viser skatten og forsinkelsesrentene"), b10(), true),
        // Forskuddsskatten står ikke i skatteoppgjøret for året den gjør opp: kravet viser den.
        SkattBetalt { .. } if valgt == "skatt_forskudd" => (tr!("Kravet om forskuddsskatt fra Skatteetaten"), b10(), true),
        SkattForMye { .. } => (tr!("Kravet om forskuddsskatt fra Skatteetaten"), b10(), true),
        // Skatten for fjoråret fastsatt annerledes enn avsatt: skatteoppgjøret viser den.
        SkattBetalt { .. } if valgt == "skatt_hoyere" => fastsatt_bilag(),
        SkattFastsattHoyere { .. } | SkattFastsattTilbake { .. } => fastsatt_bilag(),
        SkattTilbake { .. } | RenteSkattTilbake { .. } => (
            tr!("Skatteoppgjøret, som viser hva selskapet fikk tilbake og rentene"),
            tr!("Bokførte opplysninger skal være dokumentert (bokføringsloven § 10). Skatteoppgjøret viser også hvor mye av innbetalingen som er renter, og dermed hvorfor de ikke er tatt med som skattepliktig inntekt."),
            true,
        ),
        // Banken er selv motparten, og kontoutskriften er dokumentasjonen.
        Renteinntekt { .. } | Debetrente { .. } => return None,
        Driftskostnad { .. } if automatisk => return None,
        Driftskostnad { .. } => (tr!("Faktura eller kvittering"), med_efaktura(b10(), &l.dato), true),
        KostnadUtenFradrag { .. } => (tr!("Vedtaket, kravet eller kvitteringen"), tr!("Bokførte opplysninger skal være dokumentert (bokføringsloven § 10). Dokumentet viser også hva betalingen var, og dermed hvorfor den ikke er trukket fra i skattemeldingen."), true),
        LeverandorBetalt { .. } => (tr!("Fakturaen som ble betalt"), med_efaktura(b10(), &l.dato), true),
        UtbytteVedtatt { .. } => (
            match vedtak {
                Some(d) => tr!("Protokoll fra generalforsamlingen som vedtok utbyttet ({dato})", dato = dato_no(d)),
                None => tr!("Protokoll fra generalforsamlingen som vedtok utbyttet"),
            },
            tr!("Utbytte vedtas av generalforsamlingen, og vedtaket skal stå i en signert protokoll (aksjeloven § 5-16 og § 8-2). Den er bilaget for utbetalingen."),
            true,
        ),
        Kjop { .. } => (tr!("Kjøpsavtale eller sluttseddel for aksjene"), tr!("Bokførte opplysninger skal være dokumentert (bokføringsloven § 10). Kostprisen brukes også til å regne ut gevinst eller tap den dagen aksjene selges."), true),
        Salg { .. } | SalgDelvisBetalt { .. } => (tr!("Salgsavtale eller sluttseddel for aksjene"), b10(), true),
        // Salgsavtalen er bilaget for salget, og kreves det året aksjene ble solgt. Et salg der
        // ingenting er betalt, er ikke en banklinje: avtalen kreves i steget om det.
        SalgPaaKreditt { .. } | SalgssumInnbetalt { .. } => return None,
        SkattBetalt { .. } => (tr!("Skatteoppgjøret eller kravet fra Skatteetaten"), b10(), true),
        RenteAvSkatt { .. } => (tr!("Skatteoppgjøret eller kravet fra Skatteetaten, som viser rentene"), tr!("Bokførte opplysninger skal være dokumentert (bokføringsloven § 10). Dokumentet viser også at beløpet er renter på skatt, og dermed hvorfor det ikke er trukket fra i skattepliktig inntekt."), true),
        Kapitalforhoyelse { .. } => (tr!("Protokollen fra generalforsamlingen som vedtok kapitalforhøyelsen, og bekreftelsen fra Foretaksregisteret på at den er registrert"), tr!("Bokførte opplysninger skal være dokumentert (bokføringsloven § 10). Kontoutskriften viser at pengene kom inn, men ikke at de er aksjeinnskudd. Protokollen viser hvor mye aksjekapitalen forhøyes med og hva som betales for hver aksje (aksjeloven § 10-1), og aksjekapitalen er først forhøyet når forhøyelsen er registrert i Foretaksregisteret (§ 10-10). De samme dokumentene dekker alle innbetalingene i forhøyelsen."), true),
        OverkursTilbakebetalt { .. } => (
            tr!("Protokollen fra generalforsamlingen som vedtok å betale tilbake overkursen"),
            tr!("Bokførte opplysninger skal være dokumentert (bokføringsloven § 10). Kontoutskriften viser at pengene gikk ut, men ikke hva de var. En tilbakebetaling av overkurs er en utdeling som generalforsamlingen vedtar etter reglene om utbytte (aksjeloven §§ 3-6 og 8-2). Protokollen skal si at det er innbetalt overkurs som betales tilbake: det er forskjellen på utbytte og tilbakebetaling av innbetalt kapital for aksjonærene (skatteloven § 10-11 andre ledd)."),
            true,
        ),
        InnskuddEier { .. } | NedbetalingLaan { .. } => (tr!("Låneavtale mellom deg og selskapet"), tr!("Bokførte opplysninger skal være dokumentert (bokføringsloven § 10). Kontoutskriften viser at pengene gikk inn eller ut, men ikke at de er et lån. Avtalen viser det, og vilkårene: rente, og når lånet skal betales tilbake. Én avtale kan dekke alle linjene om lånet. Finnes det ingen skriftlig avtale, skriv den nå, slik lånet faktisk er avtalt, og dater den dagen du signerer. Ikke dater den tilbake."), true),
        RenterSelskapslaan { .. } => (tr!("Renteoppgaven eller fakturaen fra långiveren"), tr!("Bokførte opplysninger skal være dokumentert (bokføringsloven § 10). Kontoutskriften viser at pengene gikk ut, men ikke at de var renter på lånet. Oppgaven fra långiveren viser det."), true),
        // Låneavtalen kreves én gang, i steget om lånet ved årets slutt. Rentene som er
        // lagt til lånet, er ikke en banklinje: oppgaven fra långiveren kreves der.
        // Avtalen om motregningen kreves der også.
        LaanFraSelskap { .. } | NedbetalingSelskapslaan { .. } | RenterLagtTilLaan { .. } | FordringMotregnet { .. } | SalgssumMotregnet { .. } => return None,
        // Låneavtalen og årsoppgaven fra banken kreves én gang, i steget om lånet ved årets slutt.
        BanklaanOpptatt { .. } | BanklaanBetalt { .. } | RenterBanklaan { .. } | RenterPaaloept { .. } => return None,
        // Beregningen står i regnskap.md, og underskuddet er dokumentert med skattemeldingen.
        UtsattSkattefordel { .. } => return None,
        RenterUtlaan { .. } => (tr!("Renteberegningen eller fakturaen selskapet har sendt låntakeren"), tr!("Bokførte opplysninger skal være dokumentert (bokføringsloven § 10). Kontoutskriften viser at pengene kom inn, men ikke at de var renter på lånet. Renteberegningen viser det."), true),
        // Låneavtalen kreves én gang, i steget om lånet ved årets slutt, og renteberegningen
        // for renter som er lagt til lånet, kreves der.
        LaanGitt { .. } | UtlaanNedbetalt { .. } | RenterLagtTilUtlaan { .. } => return None,
        UtbytteMottatt { .. } | FordringInnbetalt { .. } => (tr!("Utbyttemelding eller protokoll fra selskapet som delte ut"), tr!("Anbefalt: viser at innbetalingen er utbytte, og hvilket år det gjelder."), false),
        // Avsetningen ble vedtatt i fjorårets protokoll. Skatt som ikke kreves inn er ikke en
        // banklinje: skatteoppgjøret kreves i steget om skatteoppgjøret.
        // Et vedtatt og ubetalt utbytte er heller ikke det: protokollen kreves i steget om det.
        UtbetalingAvsetning { .. } | UtbytteVedtattUbetalt { .. } | UtbytteTilGode { .. } | Aarsslutt { .. } | SkattIkkeKrevd { .. } | SkattFastsattLavere { .. } | SkattFastsattMotTilGode { .. } => return None,
        // Det som skjer hos megleren, er dokumentert av oversikten derfra over årets transaksjoner,
        // som kreves én gang. Nedskrivning og reversering er ikke en linje på en konto: oppgaven
        // over beholdningen 31.12 kreves i steget om den.
        KjopMarked { .. } | SalgMarked { .. } | TilMegler { .. } | FraMegler { .. } | UtbytteMarked { .. } | KildeskattMarked { .. } | RenteMegler { .. } | KostnadMegler { .. } | NedskrivningMarked { .. } | ReverseringMarked { .. } => return None,
        // Ikke banklinjer: grunnlaget for vurderingen kreves i steget om verdien av aksjene.
        NedskrivningEierpost { .. } | ReverseringEierpost { .. } => return None,
    };
    Some(Bilagskrav { id: id.into(), gjelder: format!("{} {} ({})", dato_no(&l.dato), l.beskrivelse, kr(l.belop)), dokument, hvorfor, paakrevd })
}
