//! Løpet gjennom ett år: tilstanden som følger med fra steg til steg, og hvordan et steg stanser.

use super::*;

/// Hvorfor løpet stanser før året er ferdig.
pub(super) enum Stans {
    /// Noe i grunnlaget må rettes.
    Feil(String),
    /// Eieren må svare.
    Spoersmaal(Box<Spoersmaal>),
    /// Året er utenfor det Ekorn fører. Teksten står i `vv.utenfor`.
    Utenfor,
}

impl From<String> for Stans {
    fn from(feil: String) -> Self {
        Stans::Feil(feil)
    }
}

/// Stanser steget med et spørsmål.
macro_rules! spoer {
    ($s:expr) => {
        return Err(Stans::Spoersmaal(Box::new($s)))
    };
}
pub(super) use spoer;

/// Året slik det står mellom to steg.
pub(super) struct Loep<'a> {
    pub(super) g: &'a Grunnlag,
    pub(super) aar: i32,
    pub(super) fjoraar: i32,
    /// Det veiviseren svarer med.
    pub(super) vv: Veiviser,
    pub(super) merknader: Merknader,
    /// Fjorårets regnskap, når det finnes.
    pub(super) fjor: Option<spor::Regnskap>,
    /// Tallene i fjorårets regnskap, etter feltnavn.
    pub(super) fjortall: BTreeMap<&'static str, i64>,
    /// Fjorårets resultat, slik eieren oppga det når regnskapet ikke finnes.
    pub(super) fjor_resultat: BTreeMap<&'static str, i64>,
    pub(super) aapning: crate::modell::Aapning,
    /// Kapitalforhøyelsen som er registrert i året.
    pub(super) kapitalendring: Option<spor::Kapitalendring>,
    /// Det aksjene i hvert selskap er skrevet ned med, etter nummeret i eierposter.
    pub(super) ned_eierposter: Nedskrevet,
    /// Beholdningen hos megleren.
    pub(super) portefolje: Portefolje,
    pub(super) meglerlinjer: &'a [Meglerlinje],
    /// Banklinja hver overføring til og fra megleren hører til.
    pub(super) par: Vec<Option<usize>>,
    pub(super) meglerhendelser: Vec<Hendelse>,
    /// Selskapene som har lånt penger av selskapet.
    pub(super) laantakere: Vec<Laantaker>,
    /// Alle långiverne er i samme konsern som selskapet.
    pub(super) konsernlaan: bool,
    /// Styrets forslag til utbytte for fjoråret.
    pub(super) forslag_fjor: i64,
    /// Regnskapet slik det står nå.
    pub(super) tilstand: Tilstand,
    /// Transaksjonsloggen.
    pub(super) logg: Vec<(String, String, i64, String)>,
    pub(super) salg: Vec<Salgslinje>,
    pub(super) salgsdel: Salgsdel,
    /// Aksjer i et datterselskap er solgt i året.
    pub(super) solgt_datter: bool,
    /// Linjene som er ført etter svar, slik de står under «Merknader» i regnskap.md.
    pub(super) etter_svar: Vec<String>,
    /// Det selskapet har lånt ut i året, per forhold til låntakeren.
    pub(super) utlaan_gitt: [i64; 3],
    /// Rentene på utlånene som er betalt til kontoen.
    pub(super) utlaansrenter: [i64; 3],
    /// Rentene som er lagt til utlånene.
    pub(super) utlaan_lagt_til: [i64; 3],
    /// Utbytte og salgssummer selskapet har til gode.
    pub(super) til_gode: Vec<TilGode>,
    /// Utbytte til gode fra tidligere år.
    pub(super) til_gode_fra_foer: i64,
    /// Et tidligere utbytte som ikke er betalt.
    pub(super) ubetalt_utbytte: i64,
    /// Utbyttet som ikke er forfalt 31.12.
    pub(super) ikke_forfalt: i64,
    /// Radene under «Nedskrivning av aksjer».
    pub(super) nedskrivninger: Vec<Nedskrivning>,
    /// Markedsverdien 31.12 per ISIN.
    pub(super) markedsverdier: BTreeMap<String, i64>,
    /// Verdipapirene eieren har sagt er andeler i aksjefond.
    pub(super) fond: BTreeSet<String>,
    pub(super) reversert_31_12: i64,
    pub(super) nedskrevet_31_12: i64,
    pub(super) laan_kortsiktig: bool,
    pub(super) selskapslaan_kortsiktig: bool,
    pub(super) laansdel: Selskapslaansdel,
    pub(super) banklaansdel: Banklaansdel,
    pub(super) renteoversikt: Option<Renteoversikt>,
    /// Regningene for året som ikke er betalt.
    pub(super) ubetalte: Vec<Ubetalt>,
    pub(super) sum_ubetalt: i64,
    /// Utbyttet som settes av for året.
    pub(super) avsetning: i64,
}

impl Loep<'_> {
    /// Kjører stegene i rekkefølge til ett av dem stanser, eller året er ferdig.
    pub(super) fn alle(&mut self) -> Result<(), Stans> {
        self.fjoraaret()?;
        self.banklinjene()?;
        self.skatt_til_gode()?;
        self.stegene_til_slutt()?;
        self.skatteoppgjoer()?;
        self.sjekklista()?;
        self.balanselinjene()?;
        self.verdifall()?;
        self.hos_megler()?;
        self.laan_fra_eier()?;
        self.laan_fra_selskap()?;
        self.salgssum()?;
        self.laan_i_banken()?;
        self.utlaan()?;
        self.renter_i_konsernet()?;
        self.saldoen()?;
        self.ubetalte_regninger()?;
        self.skattefordel()?;
        self.utbytte()?;
        self.ferdig()
    }

    /// Stegene som først er kjent når banklinjene er ført, telles med fra første spørsmål om årsslutten.
    pub(super) fn stegene_til_slutt(&mut self) -> Result<(), Stans> {
        let utlaan_gitt = self.utlaan_gitt;
        let Loep { vv, tilstand, .. } = self;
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
        self.ubetalt_utbytte = ubetalt_utbytte;
        Ok(())
    }
}

impl Veiviser {
    /// Stanser året på et svar som er utenfor det Ekorn fører.
    pub(super) fn stans_utenfor(&mut self, s: &Spoersmaal, v: &Valg) -> Stans {
        let aar = self.aar;
        let hva = tr!("Du svarte «{svar}». {forklaring} Ekorn kan derfor ikke føre {aar} for deg.", svar = v.tekst, forklaring = v.forklaring, aar);
        let videre = tr!("Dette skjer nå:\n- Svarene dine er lagret, og ingenting er gått tapt.\n- Er svaret riktig, må en regnskapsfører føre {aar}. Gi dem det Ekorn har kommet fram til så langt: ekorn gjennomgang {aar}.\n- Var svaret feil, ta det tilbake og svar på nytt.", aar);
        self.utenfor = Some(format!("{hva}\n\n{videre}"));
        self.utenfor_svar = Some(s.id.clone());
        Stans::Utenfor
    }

    /// Legger til et steg eieren har svart på.
    pub(super) fn besvart(&mut self, s: &Spoersmaal, svar: &Svar, utfall: String, grunn: String) {
        self.ferdige.push(Ferdig { flagg: None, forklaring: None, id: s.id.clone(), tittel: s.tittel.clone(), utfall, grunn, automatisk: false, linje: None, valgt: Some(svar.valg.clone()), spoersmaal: Some(s.clone()) });
    }
}

/// Svaret på et spørsmål. Det brukes bare når det er gitt på nøyaktig dette spørsmålet, og valget
/// fortsatt finnes.
pub(super) fn gyldig(g: &Grunnlag, s: &Spoersmaal, linje: Option<&Banklinje>, merknader: &mut Merknader) -> Option<Svar> {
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
}

/// Teksten på valget eieren tok.
pub(super) fn svartekst(s: &Spoersmaal, svar: &Svar) -> String {
    s.valg.iter().find(|v| v.id == svar.valg).map(|v| v.tekst.clone()).unwrap_or_default()
}

pub(super) fn ditt_svar() -> String {
    tr!("Ditt svar.")
}
