//! Den låste bokføringsmodellen som tilstandsmaskin. Dette er Rust-utgaven av
//! `tla/Ekorn.tla`: samme tilstand, samme vakter, samme bilag. Endres en regel
//! her, skal den endres der, og `scripts/rust_mot_tla.sh` (`docs/tla.md`) sammenligner de to.
//!
//! Alle beløp er i øre. En hendelse modellen ikke tillater gir `None`: det er
//! det CLAUDE.md kaller «flagg og spør».

use std::collections::BTreeMap;

/// Øre per krone. Avrunding til hel krone i skatteberegningen bruker denne.
pub const KRONE: i64 = 100;

pub const KONTOER: [u16; 42] = [1070, 1300, 1320, 1330, 1340, 1350, 1390, 1570, 1575, 1579, 1580, 1810, 1920, 1930, 2000, 2020, 2050, 2220, 2250, 2290, 2400, 2500, 2800, 2950, 7790, 7791, 8000, 8030, 8050, 8055, 8071, 8078, 8079, 8115, 8130, 8150, 8155, 8178, 8300, 8320, 8920, 8960];

/// Netto rentekostnader over dette er utenfor modellen: da kan rentefradraget avskjæres
/// (skatteloven § 6-41 fjerde ledd, terskelbeløpet for selskap som ikke er i konsern).
pub const RENTETERSKEL: i64 = 5_000_000 * KRONE;

/// Konto -> saldo, debet positiv og kredit negativ.
pub type Saldo = BTreeMap<u16, i64>;
/// Ett bilag: linjer (konto, beløp) som summerer seg til null.
pub type Bilag = Vec<(u16, i64)>;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Aapning {
    pub bank: i64,
    pub datter: i64,
    pub tilknyttet: i64,
    pub andre: i64,
    /// Markedsbaserte aksjer til kostpris (konto 1810, sammen med nedskrivningen).
    pub marked: i64,
    /// Det markedsbaserte aksjer er skrevet ned med, fra kostpris til markedsverdi.
    pub marked_ned: i64,
    /// Det aksjene i andre selskaper er skrevet ned med, fra kostpris til virkelig verdi
    /// (rskl. § 5-3). Linjene i balansen viser kostprisen minus nedskrivningen.
    pub ned_datter: i64,
    pub ned_tilknyttet: i64,
    pub ned_andre: i64,
    /// Innskudd på konto hos megler (konto 1930).
    pub megler: i64,
    /// Utbytte selskapet har til gode fra eierposter (konto 1570).
    pub fordring: i64,
    /// Salgssum selskapet har til gode for aksjer det har solgt (konto 1575).
    pub salgssum: i64,
    /// Lån til datterselskap (konto 1320, lån til foretak i samme konsern).
    pub utlaan_datter: i64,
    /// Lån til tilknyttet selskap (konto 1340).
    pub utlaan_tilknyttet: i64,
    /// Lån til andre selskaper (konto 1390, andre langsiktige fordringer).
    pub utlaan_andre: i64,
    /// Utsatt skattefordel av underskudd til fremføring (konto 1070).
    pub skattefordel: i64,
    pub aksjekapital: i64,
    pub overkurs: i64,
    pub annen_ek: i64,
    pub laan: i64,
    /// Lån fra et annet selskap (konto 2290), med renter.
    pub andre_laan: i64,
    /// Lån i banken (konto 2220, gjeld til kredittinstitusjoner).
    pub banklaan: i64,
    /// Renter på lånet i banken som er påløpt og ikke forfalt (konto 2950).
    pub paalopt: i64,
    pub lev: i64,
    pub skatt: i64,
    pub avsatt: i64,
    pub fremfoert: i64,
}

impl Aapning {
    /// Sum eiendeler 01.01. Aksjer står til kostpris minus nedskrivningen.
    pub fn eiendeler(&self) -> i64 {
        self.bank + self.megler + self.fordring + self.salgssum + self.marked - self.marked_ned + self.datter + self.tilknyttet + self.andre - self.ned_datter - self.ned_tilknyttet - self.ned_andre + self.utlaan_datter + self.utlaan_tilknyttet + self.utlaan_andre + self.skattefordel
    }

    /// Sum egenkapital og gjeld 01.01.
    pub fn egenkapital_og_gjeld(&self) -> i64 {
        self.aksjekapital + self.overkurs + self.annen_ek + self.laan + self.andre_laan + self.banklaan + self.paalopt + self.lev + self.skatt + self.avsatt
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Balanse {
    pub bank: i64,
    pub datter: i64,
    pub tilknyttet: i64,
    pub andre: i64,
    /// Markedsbaserte aksjer til kostpris (konto 1810, sammen med nedskrivningen).
    pub marked: i64,
    /// Det markedsbaserte aksjer er skrevet ned med, fra kostpris til markedsverdi.
    pub marked_ned: i64,
    /// Det aksjene i andre selskaper er skrevet ned med, fra kostpris til virkelig verdi
    /// (rskl. § 5-3). `datter`, `tilknyttet` og `andre` er kostprisen: linjene i balansen
    /// viser kostprisen minus nedskrivningen.
    pub ned_datter: i64,
    pub ned_tilknyttet: i64,
    pub ned_andre: i64,
    /// Innskudd på konto hos megler (konto 1930).
    pub megler: i64,
    /// Utbytte eierposter har vedtatt og ikke betalt (konto 1570, andre kortsiktige fordringer).
    pub fordring: i64,
    /// Salgssum for solgte aksjer som kjøperen ikke har betalt (konto 1575, på samme linje i
    /// balansen som utbyttet til gode).
    pub salgssum: i64,
    /// Langsiktige lån til andre selskaper, på linjen for forholdet til låntakeren
    /// (kontoene 1320, 1340 og 1390).
    pub utlaan_datter: i64,
    pub utlaan_tilknyttet: i64,
    pub utlaan_andre: i64,
    /// Utsatt skattefordel av underskudd til fremføring (konto 1070): 22 % av den delen av
    /// underskuddet selskapet regner med å få brukt. Aldri mer enn 22 % av underskuddet.
    pub skattefordel: i64,
    pub aksjekapital: i64,
    pub overkurs: i64,
    /// Inngående verdi fram til årsavslutningen.
    pub annen_ek: i64,
    pub laan: i64,
    pub andre_laan: i64,
    /// Lån i banken (konto 2220, gjeld til kredittinstitusjoner).
    pub banklaan: i64,
    /// Betalt til banken på lånet i året, før beløpet er fordelt på avdrag og renter
    /// (konto 1580). Fordeles ved årets slutt, etter årsoppgaven fra banken.
    pub terminer: i64,
    /// Renter på lånet i banken som er påløpt og ikke forfalt (konto 2950).
    pub paalopt: i64,
    pub lev: i64,
    pub skatt: i64,
    /// Skatt selskapet har betalt for mye og har til gode hos Skatteetaten (konto 1579):
    /// forskuddsskatt utover skatten i balansen. Kommer tilbake etter skatteoppgjøret, og er
    /// alltid 0 når året er avsluttet.
    pub skatt_til_gode: i64,
    pub avsatt: i64,
}

/// Årets løpende poster. Nullstilles ved årsavslutning.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Lopende {
    pub drift: i64,
    /// Driftskostnader som ikke gir fradrag i skattepliktig inntekt (konto 7791): tvangsmulkt,
    /// forsinkelsesgebyr, tilleggsskatt, bøter og gaver. Ikke med i `drift`.
    pub uten_fradrag: i64,
    pub utb_fritatt: i64,
    pub utb_datter_sjablon: i64,
    pub utb_andre: i64,
    pub fin: i64,
    /// Renter på lån til datterselskap: renteinntekt fra foretak i samme konsern (konto 8030).
    pub rente_konsern: i64,
    /// Renter på lån fra et selskap i samme konsern: rentekostnad til foretak i samme konsern
    /// (konto 8130).
    pub rente_til_konsern: i64,
    pub rente: i64,
    /// Renter Skatteetaten har lagt på skatten (konto 8155): rentetillegg på restskatt, og
    /// renter når skatten er økt ved en endring. De gir ikke fradrag i skattepliktig inntekt
    /// (skatteloven § 6-40 femte ledd). Ikke med i `rente`.
    pub rente_av_skatt: i64,
    /// Renter Skatteetaten har betalt på skatt som er betalt tilbake etter skatteoppgjøret
    /// (konto 8055). De regnes ikke som inntekt (skatteloven § 5-60). Ikke med i `fin`.
    pub rente_skattefri: i64,
    pub gevinst: i64,
    pub tap: i64,
    /// Utbytte vedtatt i året, både betalt og ubetalt.
    pub vedtatt: i64,
    /// Den delen av `vedtatt` som ikke er betalt per 31.12.
    pub vedtatt_ubetalt: i64,
    pub utbetalt: i64,
    /// Fjorårets betalbar skatt som ikke kreves inn (under 100 kr), ført mot skattekostnaden.
    pub ikke_krevd: i64,
    /// Fjorårets skatt fastsatt annerledes enn avsatt, ført mot skattekostnaden: positiv når
    /// den ble fastsatt høyere (for lite avsatt), negativ når den ble fastsatt lavere.
    pub skatt_fastsatt: i64,
    /// Aksjer skrevet ned i året: markedsbaserte aksjer til markedsverdi, og aksjer i andre
    /// selskaper til virkelig verdi.
    pub nedskrevet: i64,
    /// Tidligere nedskrivning som er reversert, eller gått ut ved salg.
    pub reversert: i64,
    /// Kildeskatt trukket i utlandet på utbytte. Skattekostnad, uten fradrag i norsk skatt.
    pub kildeskatt: i64,
    /// Endringen i utsatt skattefordel i året (konto 8320): en nedgang er skattekostnad,
    /// en økning er negativ skattekostnad.
    pub utsatt: i64,
    /// Det aksjekapitalen er forhøyet med i året.
    pub forhoyet: i64,
    /// Innbetalt overkurs som er betalt tilbake til aksjonærene i året.
    pub tilbakebetalt: i64,
}

/// Tallene fra sist avsluttede år.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Fjor {
    /// Andre driftskostnader i resultatet, med dem som ikke gir fradrag.
    pub drift: i64,
    /// Den delen av `drift` som ikke gir fradrag i skattepliktig inntekt.
    pub uten_fradrag: i64,
    pub utb_datter: i64,
    pub utb_andre: i64,
    /// Andre finansinntekter i resultatet, med rentene på tilbakebetalt skatt.
    pub fin: i64,
    /// Den delen av `fin` som er renter på tilbakebetalt skatt, og ikke er skattepliktig inntekt.
    pub rente_skattefri: i64,
    pub rente_konsern: i64,
    pub rente_til_konsern: i64,
    /// Rentekostnader i resultatet, med rentene på skatt.
    pub rente: i64,
    /// Den delen av `rente` som er renter på skatt, og ikke gir fradrag i skattepliktig inntekt.
    pub rente_av_skatt: i64,
    pub gevinst: i64,
    pub tap: i64,
    pub nedskrevet: i64,
    pub reversert: i64,
    pub skl_utbytte: i64,
    pub skl_inntekt: i64,
    pub anvendt: i64,
    /// Årets skatt, kildeskatten og endringen i utsatt skattefordel, minus fjorårets skatt som
    /// ikke kreves inn. Kan være negativ.
    pub skattekostnad: i64,
    pub skatt_ikke_krevd: i64,
    /// Fjorårets skatt fastsatt annerledes enn avsatt: positiv når den ble fastsatt høyere.
    pub skatt_fastsatt: i64,
    pub kildeskatt: i64,
    /// Endringen i utsatt skattefordel: positiv når fordelen er redusert.
    pub utsatt: i64,
    pub aarsresultat: i64,
    pub vedtatt: i64,
    pub vedtatt_ubetalt: i64,
    pub utbetalt: i64,
    /// Innbetalt overkurs betalt tilbake til aksjonærene.
    pub tilbakebetalt: i64,
    pub avsetning: i64,
}

/// Linjen en eierpost står på i balansen (`Kategorier` i `tla/Ekorn.tla`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kategori {
    /// Kontroll: over 50 % av stemmene (rskl. § 1-3). Konto 1300.
    Datter,
    /// Betydelig innflytelse, normalt 20 % av stemmene eller mer (rskl. § 1-4). Konto 1330.
    Tilknyttet,
    /// Andre aksjer. Konto 1350.
    Andre,
}

impl Kategori {
    /// Navnet i `tla/Ekorn.tla`, som også er feltet i `bal`.
    pub fn navn(self) -> &'static str {
        match self {
            Self::Datter => "datter",
            Self::Tilknyttet => "tilknyttet",
            Self::Andre => "andre",
        }
    }

    pub fn konto(self) -> u16 {
        match self {
            Self::Datter => 1300,
            Self::Tilknyttet => 1330,
            Self::Andre => 1350,
        }
    }

    /// Kontoen et langsiktig lån til et selskap av kategorien står på (rskl. § 6-2): lån til
    /// foretak i samme konsern, lån til tilknyttet selskap, ellers andre fordringer.
    pub fn utlaanskonto(self) -> u16 {
        match self {
            Self::Datter => 1320,
            Self::Tilknyttet => 1340,
            Self::Andre => 1390,
        }
    }

    /// Kontoen rentene på lånet inntektsføres på: renteinntekt fra foretak i samme konsern
    /// for et datterselskap, ellers annen renteinntekt.
    pub fn rentekonto(self) -> u16 {
        match self {
            Self::Datter => 8030,
            Self::Tilknyttet | Self::Andre => 8050,
        }
    }
}

impl Aapning {
    /// Det som er lånt ut til selskaper av kategorien 01.01.
    pub fn utlaan(&self, k: Kategori) -> i64 {
        match k {
            Kategori::Datter => self.utlaan_datter,
            Kategori::Tilknyttet => self.utlaan_tilknyttet,
            Kategori::Andre => self.utlaan_andre,
        }
    }

    pub fn eierpost(&mut self, k: Kategori) -> &mut i64 {
        match k {
            Kategori::Datter => &mut self.datter,
            Kategori::Tilknyttet => &mut self.tilknyttet,
            Kategori::Andre => &mut self.andre,
        }
    }

    /// Det eierpostene av kategorien er skrevet ned med 01.01.
    pub fn nedskrevet(&mut self, k: Kategori) -> &mut i64 {
        match k {
            Kategori::Datter => &mut self.ned_datter,
            Kategori::Tilknyttet => &mut self.ned_tilknyttet,
            Kategori::Andre => &mut self.ned_andre,
        }
    }
}

impl Balanse {
    /// Verdien på linjen eierposter av kategorien står på.
    pub fn eierposter(&self, k: Kategori) -> i64 {
        match k {
            Kategori::Datter => self.datter,
            Kategori::Tilknyttet => self.tilknyttet,
            Kategori::Andre => self.andre,
        }
    }

    fn eierpost(&mut self, k: Kategori) -> &mut i64 {
        match k {
            Kategori::Datter => &mut self.datter,
            Kategori::Tilknyttet => &mut self.tilknyttet,
            Kategori::Andre => &mut self.andre,
        }
    }

    /// Det eierpostene av kategorien er skrevet ned med.
    pub fn nedskrevet(&self, k: Kategori) -> i64 {
        match k {
            Kategori::Datter => self.ned_datter,
            Kategori::Tilknyttet => self.ned_tilknyttet,
            Kategori::Andre => self.ned_andre,
        }
    }

    fn nedskrevet_mut(&mut self, k: Kategori) -> &mut i64 {
        match k {
            Kategori::Datter => &mut self.ned_datter,
            Kategori::Tilknyttet => &mut self.ned_tilknyttet,
            Kategori::Andre => &mut self.ned_andre,
        }
    }

    /// Det linjen i balansen viser: kostprisen minus nedskrivningen.
    pub fn bokfoert(&self, k: Kategori) -> i64 {
        self.eierposter(k) - self.nedskrevet(k)
    }

    /// Det som er lånt ut til selskaper av kategorien.
    pub fn utlaan(&self, k: Kategori) -> i64 {
        match k {
            Kategori::Datter => self.utlaan_datter,
            Kategori::Tilknyttet => self.utlaan_tilknyttet,
            Kategori::Andre => self.utlaan_andre,
        }
    }

    fn utlaan_mut(&mut self, k: Kategori) -> &mut i64 {
        match k {
            Kategori::Datter => &mut self.utlaan_datter,
            Kategori::Tilknyttet => &mut self.utlaan_tilknyttet,
            Kategori::Andre => &mut self.utlaan_andre,
        }
    }

    /// Sum langsiktige lån til andre selskaper.
    pub fn utlaan_i_alt(&self) -> i64 {
        self.utlaan_datter + self.utlaan_tilknyttet + self.utlaan_andre
    }
}

/// Kontoen rentene på et lån fra et annet selskap kostnadsføres på: rentekostnad til foretak
/// i samme konsern når långiveren er i konsernet, ellers annen rentekostnad.
pub fn rentekonto_laan(konsern: bool) -> u16 {
    if konsern { 8130 } else { 8150 }
}

impl Lopende {
    /// Rentekostnaden på et lån fra et annet selskap.
    fn laanerente(&mut self, konsern: bool) -> &mut i64 {
        if konsern { &mut self.rente_til_konsern } else { &mut self.rente }
    }

    /// Renteinntekten på et lån til et selskap av kategorien.
    fn utlaansrente(&mut self, k: Kategori) -> &mut i64 {
        match k {
            Kategori::Datter => &mut self.rente_konsern,
            Kategori::Tilknyttet | Kategori::Andre => &mut self.fin,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Hendelse {
    InnskuddEier { belop: i64 },
    NedbetalingLaan { belop: i64 },
    UtbetalingAvsetning { belop: i64 },
    /// Utbytte vedtatt i året og betalt fra kontoen.
    UtbytteVedtatt { belop: i64 },
    /// Utbytte vedtatt i året som ikke er betalt per 31.12. Ingen banktransaksjon:
    /// protokollen fra generalforsamlingen er bilaget.
    UtbytteVedtattUbetalt { belop: i64 },
    /// `andel` er eierandelen i hundredels prosent (2500 = 25 %).
    UtbytteMottatt { belop: i64, andel: i64 },
    /// Utbytte en eierpost har vedtatt i året og ikke betalt per 31.12. Ingen banktransaksjon:
    /// protokollen fra generalforsamlingen i selskapet er bilaget.
    UtbytteTilGode { belop: i64, andel: i64 },
    /// Utbytte selskapet hadde til gode, betalt inn på kontoen.
    FordringInnbetalt { belop: i64 },
    Renteinntekt { belop: i64 },
    Debetrente { belop: i64 },
    Driftskostnad { belop: i64 },
    /// En driftskostnad som ikke gir fradrag i skattepliktig inntekt: tvangsmulkt,
    /// forsinkelsesgebyr, tilleggsskatt, bot eller gave. Kostnad i regnskapet, permanent
    /// forskjell i skattemeldingen.
    KostnadUtenFradrag { belop: i64 },
    /// Renter Skatteetaten har lagt på skatten: rentetillegg på restskatt, eller renter når
    /// skatten er økt ved en endring. Rentekostnad i regnskapet, permanent forskjell i
    /// skattemeldingen (skatteloven § 6-40 femte ledd bokstav b og c).
    RenteAvSkatt { belop: i64 },
    /// Skatt betalt til Skatteetaten utover skatten i balansen: forskuddsskatten settes lik
    /// skatten ved siste skattefastsetting (skattebetalingsloven § 6-5), og kan være større enn
    /// årets skatt. Selskapet har beløpet til gode til skatteoppgjøret. Ikke en kostnad.
    SkattForMye { belop: i64 },
    /// Skatt selskapet hadde til gode, betalt tilbake av Skatteetaten.
    SkattTilbake { belop: i64 },
    /// Renter Skatteetaten betaler på skatt som betales tilbake etter skatteoppgjøret
    /// (skattebetalingsloven § 11-5). Finansinntekt i regnskapet, og ikke skattepliktig inntekt
    /// (skatteloven § 5-60): permanent forskjell i skattemeldingen.
    RenteSkattTilbake { belop: i64 },
    /// Skatten for fjoråret er fastsatt høyere enn det som var avsatt, og forskjellen er betalt:
    /// for lite avsatt skatt er skattekostnad i året skatteoppgjøret kommer. Skattepliktig
    /// inntekt endres ikke.
    SkattFastsattHoyere { belop: i64 },
    /// Skatten for fjoråret er fastsatt lavere enn det som var avsatt, og selskapet får tilbake
    /// det som var betalt for mye: for mye avsatt skatt reduserer årets skattekostnad.
    SkattFastsattTilbake { belop: i64 },
    /// Skatten for fjoråret er fastsatt lavere enn det som var avsatt, og det som står igjen i
    /// balansen, skal ikke betales. Ingen banktransaksjon: skatteoppgjøret er bilaget.
    SkattFastsattLavere { belop: i64 },
    /// Skatten for fjoråret er fastsatt høyere enn det som var avsatt, mens selskapet har
    /// skatt til gode: det som manglet, kommer ikke tilbake, og går fra skatt til gode til
    /// skattekostnaden. Ingen banktransaksjon: skatteoppgjøret er bilaget.
    SkattFastsattMotTilGode { belop: i64 },
    Kjop { belop: i64, kategori: Kategori },
    Salg { belop: i64, kost: i64, kategori: Kategori },
    /// Aksjer som er solgt uten at salgssummen er betalt. `belop` er hele salgssummen. Ingen
    /// banktransaksjon: avtalen om salget er bilaget. Det som er betalt i salgsåret, er en
    /// [`Hendelse::SalgssumInnbetalt`] etterpå.
    SalgPaaKreditt { belop: i64, kost: i64, kategori: Kategori },
    /// Aksjer som er solgt der en del av salgssummen er betalt inn på kontoen (`belop`), og
    /// resten står til gode (`til_gode`).
    SalgDelvisBetalt { belop: i64, til_gode: i64, kost: i64, kategori: Kategori },
    /// Salgssum selskapet hadde til gode, betalt inn på kontoen.
    SalgssumInnbetalt { belop: i64 },
    SkattBetalt { belop: i64 },
    /// Betalbar skatt fra fjoråret som Skatteetaten ikke krever inn, fordi kravet er under
    /// 100 kr (skattebetalingsforskriften § 10-4-1). Ingen banktransaksjon: skatteoppgjøret
    /// er bilaget.
    SkattIkkeKrevd { belop: i64 },
    /// Utsatt skattefordel av underskudd til fremføring. `belop` er det fordelen skal stå med
    /// 31.12. Endringen er skattekostnad: en nedgang er en kostnad, en økning en inntekt.
    /// Ingen banktransaksjon, og skattepliktig inntekt endres ikke.
    UtsattSkattefordel { belop: i64 },
    LeverandorBetalt { belop: i64 },
    /// Penger inn fra et annet selskap som lån.
    LaanFraSelskap { belop: i64 },
    NedbetalingSelskapslaan { belop: i64 },
    /// Renter på lånet fra selskapet, betalt fra kontoen. `konsern`: långiveren er i samme
    /// konsern, og rentene er rentekostnad til foretak i samme konsern (rskl. § 6-1 nr. 17).
    RenterSelskapslaan { belop: i64, konsern: bool },
    /// Utbytte selskapet hadde til gode hos långiveren, gjort opp mot lånet fra långiveren
    /// (motregning). Ingen banktransaksjon: avtalen om motregningen er bilaget.
    FordringMotregnet { belop: i64 },
    /// Salgssum selskapet hadde til gode hos långiveren, gjort opp mot lånet (motregning).
    SalgssumMotregnet { belop: i64 },
    /// Renter långiveren har lagt til lånet. Ingen banktransaksjon: oppgaven fra
    /// långiveren er bilaget.
    RenterLagtTilLaan { belop: i64, konsern: bool },
    /// Penger inn fra banken som lån (nedbetalingslån).
    BanklaanOpptatt { belop: i64 },
    /// Betalt til banken på lånet: terminbeløp eller innfrielse, med avdrag, renter og gebyrer
    /// i samme beløp. Fordelingen føres ved årets slutt (`RenterBanklaan`).
    BanklaanBetalt { belop: i64 },
    /// Renter og gebyrer banken har belastet lånet i året, ifølge årsoppgaven. Resten av det
    /// som er betalt på lånet, er avdrag. Er rentene større enn det som er betalt, øker lånet.
    /// Ingen banktransaksjon: årsoppgaven er bilaget.
    RenterBanklaan { belop: i64 },
    /// Renter på lånet i banken som er påløpt og ikke forfalt 31.12. `belop` er det som står
    /// i årsoppgaven: det som var påløpt ved inngangen til året, går ut. Ingen banktransaksjon.
    RenterPaaloept { belop: i64 },
    /// Lån gitt til et annet selskap, betalt fra kontoen. `kategori` er forholdet til
    /// låntakeren: datterselskap, tilknyttet selskap eller et annet selskap.
    LaanGitt { belop: i64, kategori: Kategori },
    /// Låntakeren betaler ned på lånet.
    UtlaanNedbetalt { belop: i64, kategori: Kategori },
    /// Renter på lånet, betalt inn på kontoen.
    RenterUtlaan { belop: i64, kategori: Kategori },
    /// Renter som er lagt til lånet i stedet for å bli betalt. Ingen banktransaksjon:
    /// låneavtalen og renteberegningen er bilaget.
    RenterLagtTilUtlaan { belop: i64, kategori: Kategori },
    /// Penger flyttet fra bankkontoen til kontoen hos megleren.
    TilMegler { belop: i64 },
    /// Penger flyttet fra kontoen hos megleren til bankkontoen.
    FraMegler { belop: i64 },
    /// Kjøp av børsnoterte aksjer fra kontoen hos megleren. Beløpet er med kurtasje.
    KjopMarked { belop: i64 },
    /// Salg av børsnoterte aksjer. `belop` er det som kom inn etter kurtasje, `kost` kostprisen
    /// til de solgte (først inn, først ut), og `nedskrevet` det de var skrevet ned med.
    SalgMarked { belop: i64, kost: i64, nedskrevet: i64 },
    /// Utbytte fra børsnoterte aksjer, inn på kontoen hos megleren.
    UtbytteMarked { belop: i64 },
    /// Kildeskatt trukket i utlandet på utbytte fra en aksje hos megleren. Utbyttet er ført
    /// med hele beløpet, og skatten går ut av kontoen hos megleren.
    KildeskattMarked { belop: i64 },
    /// Renter på kontoen hos megleren.
    RenteMegler { belop: i64 },
    /// Gebyr megleren har trukket fra kontoen.
    KostnadMegler { belop: i64 },
    /// Nedskrivning til markedsverdi 31.12 (rskl. § 5-2). Ingen banktransaksjon: oppgaven
    /// fra megleren over beholdning og kurser er bilaget.
    NedskrivningMarked { belop: i64 },
    /// Reversering av tidligere nedskrivning når kursen er oppe igjen, høyst til kostpris.
    ReverseringMarked { belop: i64 },
    /// Aksjer i et annet selskap skrevet ned til virkelig verdi, når verdifallet ikke ventes å
    /// være forbigående (rskl. § 5-3 tredje ledd). Ingen banktransaksjon: grunnlaget for
    /// vurderingen er bilaget.
    NedskrivningEierpost { belop: i64, kategori: Kategori },
    /// Nedskrivningen ført tilbake når grunnlaget for den ikke lenger er til stede, høyst til
    /// kostpris.
    ReverseringEierpost { belop: i64, kategori: Kategori },
    /// Aksjeinnskudd ved en kapitalforhøyelse med nye aksjer, betalt inn på kontoen (aksjeloven
    /// kapittel 10). `belop` er det som er betalt inn, og `overkurs` den delen som er betalt
    /// utover aksjenes pålydende. Resten er økningen i aksjekapitalen.
    Kapitalforhoyelse { belop: i64, overkurs: i64 },
    /// Innbetalt overkurs betalt tilbake til aksjonærene fra kontoen. Selskapsrettslig er det en
    /// utdeling etter reglene om utbytte (aksjeloven §§ 3-6 og 8-1), skatterettslig er det ikke
    /// utbytte (skatteloven § 10-11 andre ledd).
    OverkursTilbakebetalt { belop: i64 },
    Aarsslutt { ubetalt: i64, avsetning: i64 },
}

impl Hendelse {
    /// Navnet hendelsen har i `tla/Ekorn.tla`.
    pub fn navn(&self) -> &'static str {
        match self {
            Self::InnskuddEier { .. } => "innskudd_eier",
            Self::Kapitalforhoyelse { .. } => "kapitalforhoyelse",
            Self::OverkursTilbakebetalt { .. } => "overkurs_tilbakebetalt",
            Self::NedbetalingLaan { .. } => "nedbetaling_laan",
            Self::UtbetalingAvsetning { .. } => "utbetaling_avsetning",
            Self::UtbytteVedtatt { .. } => "utbytte_vedtatt",
            Self::UtbytteVedtattUbetalt { .. } => "utbytte_vedtatt_ubetalt",
            Self::UtbytteMottatt { .. } => "utbytte_mottatt",
            Self::UtbytteTilGode { .. } => "utbytte_til_gode",
            Self::FordringInnbetalt { .. } => "fordring_innbetalt",
            Self::Renteinntekt { .. } => "renteinntekt",
            Self::Debetrente { .. } => "debetrente",
            Self::Driftskostnad { .. } => "driftskostnad",
            Self::KostnadUtenFradrag { .. } => "kostnad_uten_fradrag",
            Self::RenteAvSkatt { .. } => "rente_av_skatt",
            Self::SkattForMye { .. } => "skatt_for_mye",
            Self::SkattTilbake { .. } => "skatt_tilbake",
            Self::RenteSkattTilbake { .. } => "rente_skatt_tilbake",
            Self::SkattFastsattHoyere { .. } => "skatt_fastsatt_hoyere",
            Self::SkattFastsattTilbake { .. } => "skatt_fastsatt_tilbake",
            Self::SkattFastsattLavere { .. } => "skatt_fastsatt_lavere",
            Self::SkattFastsattMotTilGode { .. } => "skatt_fastsatt_mot_til_gode",
            Self::Kjop { .. } => "kjop",
            Self::Salg { .. } => "salg",
            Self::SalgPaaKreditt { .. } => "salg_paa_kreditt",
            Self::SalgDelvisBetalt { .. } => "salg_delvis_betalt",
            Self::SalgssumInnbetalt { .. } => "salgssum_innbetalt",
            Self::SkattBetalt { .. } => "skatt_betalt",
            Self::SkattIkkeKrevd { .. } => "skatt_ikke_krevd",
            Self::UtsattSkattefordel { .. } => "utsatt_skattefordel",
            Self::LeverandorBetalt { .. } => "leverandor_betalt",
            Self::LaanFraSelskap { .. } => "laan_fra_selskap",
            Self::NedbetalingSelskapslaan { .. } => "nedbetaling_selskapslaan",
            Self::RenterSelskapslaan { .. } => "renter_selskapslaan",
            Self::RenterLagtTilLaan { .. } => "renter_lagt_til_laan",
            Self::FordringMotregnet { .. } => "fordring_motregnet",
            Self::SalgssumMotregnet { .. } => "salgssum_motregnet",
            Self::BanklaanOpptatt { .. } => "banklaan_opptatt",
            Self::BanklaanBetalt { .. } => "banklaan_betalt",
            Self::RenterBanklaan { .. } => "renter_banklaan",
            Self::RenterPaaloept { .. } => "renter_paaloept",
            Self::LaanGitt { .. } => "laan_gitt",
            Self::UtlaanNedbetalt { .. } => "utlaan_nedbetalt",
            Self::RenterUtlaan { .. } => "renter_utlaan",
            Self::RenterLagtTilUtlaan { .. } => "renter_lagt_til_utlaan",
            Self::TilMegler { .. } => "til_megler",
            Self::FraMegler { .. } => "fra_megler",
            Self::KjopMarked { .. } => "kjop_marked",
            Self::SalgMarked { .. } => "salg_marked",
            Self::UtbytteMarked { .. } => "utbytte_marked",
            Self::KildeskattMarked { .. } => "kildeskatt_marked",
            Self::RenteMegler { .. } => "rente_megler",
            Self::KostnadMegler { .. } => "kostnad_megler",
            Self::NedskrivningMarked { .. } => "nedskrivning_marked",
            Self::ReverseringMarked { .. } => "reversering_marked",
            Self::NedskrivningEierpost { .. } => "nedskrivning_eierpost",
            Self::ReverseringEierpost { .. } => "reversering_eierpost",
            Self::Aarsslutt { .. } => "aarsslutt",
        }
    }

    /// Beløpet i banken eller på kontoen hos megleren. `None` for hendelsene som ikke er en
    /// transaksjon på en konto.
    pub fn belop(&self) -> Option<i64> {
        match self {
            Self::InnskuddEier { belop }
            | Self::Kapitalforhoyelse { belop, .. }
            | Self::OverkursTilbakebetalt { belop }
            | Self::NedbetalingLaan { belop }
            | Self::UtbetalingAvsetning { belop }
            | Self::UtbytteVedtatt { belop }
            | Self::UtbytteMottatt { belop, .. }
            | Self::FordringInnbetalt { belop }
            | Self::Renteinntekt { belop }
            | Self::Debetrente { belop }
            | Self::Driftskostnad { belop }
            | Self::KostnadUtenFradrag { belop }
            | Self::RenteAvSkatt { belop }
            | Self::SkattForMye { belop }
            | Self::SkattTilbake { belop }
            | Self::RenteSkattTilbake { belop }
            | Self::SkattFastsattHoyere { belop }
            | Self::SkattFastsattTilbake { belop }
            | Self::Kjop { belop, .. }
            | Self::Salg { belop, .. }
            | Self::SalgDelvisBetalt { belop, .. }
            | Self::SalgssumInnbetalt { belop }
            | Self::SkattBetalt { belop }
            | Self::LeverandorBetalt { belop }
            | Self::LaanFraSelskap { belop }
            | Self::NedbetalingSelskapslaan { belop }
            | Self::RenterSelskapslaan { belop, .. }
            | Self::BanklaanOpptatt { belop }
            | Self::BanklaanBetalt { belop }
            | Self::LaanGitt { belop, .. }
            | Self::UtlaanNedbetalt { belop, .. }
            | Self::RenterUtlaan { belop, .. }
            | Self::TilMegler { belop }
            | Self::FraMegler { belop }
            | Self::KjopMarked { belop }
            | Self::SalgMarked { belop, .. }
            | Self::UtbytteMarked { belop }
            | Self::KildeskattMarked { belop }
            | Self::RenteMegler { belop }
            | Self::KostnadMegler { belop } => Some(*belop),
            Self::SkattIkkeKrevd { .. } | Self::SkattFastsattLavere { .. } | Self::SkattFastsattMotTilGode { .. } | Self::UtsattSkattefordel { .. } | Self::FordringMotregnet { .. } | Self::SalgssumMotregnet { .. } | Self::RenterLagtTilLaan { .. } | Self::RenterBanklaan { .. } | Self::RenterPaaloept { .. } | Self::RenterLagtTilUtlaan { .. } | Self::UtbytteVedtattUbetalt { .. } | Self::UtbytteTilGode { .. } | Self::SalgPaaKreditt { .. } | Self::NedskrivningMarked { .. } | Self::ReverseringMarked { .. } | Self::NedskrivningEierpost { .. } | Self::ReverseringEierpost { .. } | Self::Aarsslutt { .. } => None,
        }
    }

    /// Beløpet hendelsen gjelder når den ikke går gjennom banken.
    pub fn belop_utenfor_bank(&self) -> Option<i64> {
        match self {
            Self::SkattIkkeKrevd { belop } | Self::SkattFastsattLavere { belop } | Self::SkattFastsattMotTilGode { belop } | Self::UtsattSkattefordel { belop } | Self::FordringMotregnet { belop } | Self::SalgssumMotregnet { belop } | Self::RenterLagtTilLaan { belop, .. } | Self::RenterBanklaan { belop } | Self::RenterPaaloept { belop } | Self::RenterLagtTilUtlaan { belop, .. } | Self::UtbytteVedtattUbetalt { belop } | Self::UtbytteTilGode { belop, .. } | Self::SalgPaaKreditt { belop, .. } | Self::NedskrivningMarked { belop } | Self::ReverseringMarked { belop } | Self::NedskrivningEierpost { belop, .. } | Self::ReverseringEierpost { belop, .. } => Some(*belop),
            _ => None,
        }
    }
}

/// 22 % av underskuddet til fremføring, rundet ned til hele kroner: det meste utsatt
/// skattefordel kan stå med.
pub fn skattefordel_av(underskudd: i64) -> i64 {
    rund_ned(22 * underskudd, 100)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tilstand {
    pub bal: Balanse,
    pub res: Lopende,
    /// Fremførbart underskudd 01.01.
    pub fremfoert: i64,
    /// Det som kan deles ut etter sist avsluttede balanse (asl. § 8-1): opptjent egenkapital.
    /// Overkursen er ikke med, for tilbakebetaling av den er ikke utbytte (sktl. § 10-11).
    pub fri_ek_sist: i64,
    /// Betalbar skatt 01.01: skatten for fjoråret, før noe er betalt.
    pub skatt_ib: i64,
    pub fjor: Fjor,
    /// Antall avsluttede år.
    pub aar_nr: i64,
    /// Hovedboken.
    pub saldo: Saldo,
    /// Hovedbokens utgående saldoer for sist avsluttede år.
    pub ub: Saldo,
}

/// n/d rundet opp til nærmeste hele krone, for n >= 0.
fn rund_opp(n: i64, d: i64) -> i64 {
    KRONE * ((n + d * KRONE - 1).div_euclid(d * KRONE))
}

/// n/d rundet ned til nærmeste hele krone, for n >= 0. Skatten rundes slik
/// (skattebetalingsforskriften § 10-4-4).
fn rund_ned(n: i64, d: i64) -> i64 {
    KRONE * n.div_euclid(d * KRONE)
}

/// Beløpet i hele kroner, slik en post står i skattemeldingen: en halv krone rundes til nærmeste
/// partall (som `Resultatregnskap::i_hele_kroner`). For n >= 0.
pub(crate) fn hele_kroner(n: i64) -> i64 {
    let (kr, rest) = (n.div_euclid(KRONE), n.rem_euclid(KRONE));
    let opp = 2 * rest > KRONE || (2 * rest == KRONE && kr % 2 == 1);
    KRONE * (kr + i64::from(opp))
}

/// Skattetallene for et år slik de ble regnet før skatten fulgte skattemeldingens hele kroner.
pub(crate) struct SkattIOere {
    pub skl_utbytte: i64,
    pub skl_inntekt: i64,
    pub anvendt: i64,
    pub skatt: i64,
    pub underskudd_neste: i64,
}

impl Tilstand {
    pub fn ny(a: &Aapning) -> Self {
        let mut saldo: Saldo = KONTOER.iter().map(|k| (*k, 0)).collect();
        for (konto, v) in [(1070, a.skattefordel), (1920, a.bank), (1300, a.datter - a.ned_datter), (1330, a.tilknyttet - a.ned_tilknyttet), (1350, a.andre - a.ned_andre), (1570, a.fordring), (1575, a.salgssum), (1320, a.utlaan_datter), (1340, a.utlaan_tilknyttet), (1390, a.utlaan_andre), (1810, a.marked - a.marked_ned), (1930, a.megler), (2000, -a.aksjekapital), (2020, -a.overkurs), (2050, -a.annen_ek), (2250, -a.laan), (2290, -a.andre_laan), (2220, -a.banklaan), (2950, -a.paalopt), (2400, -a.lev), (2500, -a.skatt), (2800, -a.avsatt)] {
            saldo.insert(konto, v);
        }
        Self {
            bal: Balanse { bank: a.bank, datter: a.datter, tilknyttet: a.tilknyttet, andre: a.andre, ned_datter: a.ned_datter, ned_tilknyttet: a.ned_tilknyttet, ned_andre: a.ned_andre, marked: a.marked, marked_ned: a.marked_ned, megler: a.megler, fordring: a.fordring, salgssum: a.salgssum, utlaan_datter: a.utlaan_datter, utlaan_tilknyttet: a.utlaan_tilknyttet, utlaan_andre: a.utlaan_andre, skattefordel: a.skattefordel, aksjekapital: a.aksjekapital, overkurs: a.overkurs, annen_ek: a.annen_ek, laan: a.laan, andre_laan: a.andre_laan, banklaan: a.banklaan, terminer: 0, paalopt: a.paalopt, lev: a.lev, skatt: a.skatt, skatt_til_gode: 0, avsatt: a.avsatt },
            res: Lopende::default(),
            fremfoert: a.fremfoert,
            fri_ek_sist: a.annen_ek,
            skatt_ib: a.skatt,
            fjor: Fjor::default(),
            aar_nr: 0,
            saldo,
            ub: KONTOER.iter().map(|k| (*k, 0)).collect(),
        }
    }

    pub fn eiendeler(&self) -> i64 {
        self.bal.bank + self.bal.megler + self.bal.fordring + self.bal.salgssum + self.bal.datter + self.bal.tilknyttet + self.bal.andre - self.bal.ned_datter - self.bal.ned_tilknyttet - self.bal.ned_andre + self.bal.utlaan_i_alt() + self.bal.marked - self.bal.marked_ned + self.bal.terminer + self.bal.skattefordel + self.bal.skatt_til_gode
    }

    /// Løpende resultat før skatt og før ubetalte regninger per 31.12.
    fn resultat_hittil(&self) -> i64 {
        let r = &self.res;
        r.utb_fritatt + r.utb_datter_sjablon + r.utb_andre + r.fin + r.rente_skattefri + r.rente_konsern + r.gevinst + r.reversert - r.tap - r.nedskrevet - r.drift - r.uten_fradrag - r.rente - r.rente_av_skatt - r.rente_til_konsern
    }

    /// Utbytte vedtatt i året reduserer egenkapitalen det året, også når det ikke er betalt.
    /// Skatt som ikke kreves inn, øker den, og kildeskatt, en nedgang i utsatt skattefordel og
    /// fjorårets skatt fastsatt høyere enn avsatt reduserer den.
    pub fn egenkapital(&self) -> i64 {
        self.bal.aksjekapital + self.bal.overkurs + self.bal.annen_ek + self.resultat_hittil() + self.res.ikke_krevd - self.res.skatt_fastsatt - self.res.kildeskatt - self.res.utsatt - self.res.vedtatt
    }

    pub fn gjeld(&self) -> i64 {
        self.bal.laan + self.bal.andre_laan + self.bal.banklaan + self.bal.paalopt + self.bal.lev + self.bal.skatt + self.bal.avsatt
    }

    /// Fritaksmetoden: 3 % av utbytte fra eierposter på 90 % eller lavere. Skatten regnes av
    /// postene i hele kroner, som i skattemeldingen, så bøkene og den gir samme skatt.
    pub(crate) fn skl_utbytte(&self) -> i64 {
        rund_opp(3 * (hele_kroner(self.res.utb_datter_sjablon) + hele_kroner(self.res.utb_andre)), 100)
    }

    /// Andre driftskostnader i resultatet: med og uten fradrag, og regningene som er ubetalt 31.12.
    fn driftskost(&self, u: i64) -> i64 {
        self.res.drift + self.res.uten_fradrag + u
    }

    /// Driftskostnadene som gir fradrag, i hele kroner slik skattemeldingen regner: linja i
    /// resultatet, og så tillegget for det som ikke gir fradrag.
    fn fradrag_drift(&self, u: i64) -> i64 {
        hele_kroner(self.driftskost(u)) - hele_kroner(self.res.uten_fradrag)
    }

    /// Rentekostnadene i resultatet: med og uten fradrag.
    fn rentekost(&self) -> i64 {
        self.res.rente + self.res.rente_av_skatt
    }

    /// Rentekostnadene som gir fradrag, i hele kroner slik skattemeldingen regner: linja i
    /// resultatet, og så tillegget for rentene på skatt.
    pub(crate) fn fradrag_rente(&self) -> i64 {
        hele_kroner(self.rentekost()) - hele_kroner(self.res.rente_av_skatt)
    }

    /// Andre finansinntekter i resultatet: de skattepliktige, og rentene på tilbakebetalt skatt.
    fn finansinntekt(&self) -> i64 {
        self.res.fin + self.res.rente_skattefri
    }

    /// Finansinntektene som er skattepliktige, i hele kroner slik skattemeldingen regner: linja
    /// i resultatet, og så fradraget for rentene på tilbakebetalt skatt.
    pub(crate) fn skl_finansinntekt(&self) -> i64 {
        hele_kroner(self.finansinntekt()) - hele_kroner(self.res.rente_skattefri)
    }

    /// Renteinntekter fullt ut. Gevinst og tap på aksjer holdes utenfor, og det gjør nedskrivning av
    /// markedsbaserte aksjer og reversering av den: verdiendringen er ikke realisert. `u` = ubetalte regninger per 31.12.
    pub(crate) fn skl_inntekt(&self, u: i64) -> i64 {
        self.skl_utbytte() + self.skl_finansinntekt() + hele_kroner(self.res.rente_konsern) - self.fradrag_drift(u) - self.fradrag_rente() - hele_kroner(self.res.rente_til_konsern)
    }

    /// Fremført underskudd slik skattemeldingen har det: uten øre.
    fn fremfoert_kroner(&self) -> i64 {
        rund_ned(self.fremfoert, 1)
    }

    pub(crate) fn anvendt(&self, u: i64) -> i64 {
        self.skl_inntekt(u).clamp(0, self.fremfoert_kroner())
    }

    /// Årets skatt regnet i øre, som før. Bare for å kjenne igjen et år som er ført slik.
    pub(crate) fn skatt_i_oere(&self, u: i64) -> SkattIOere {
        let r = &self.res;
        let skl_utbytte = rund_opp(3 * (r.utb_datter_sjablon + r.utb_andre), 100);
        let skl_inntekt = skl_utbytte + r.fin + r.rente_konsern - (r.drift + u) - r.rente - r.rente_til_konsern;
        let anvendt = skl_inntekt.clamp(0, self.fremfoert);
        let skatt = rund_ned(22 * (skl_inntekt.max(0) - anvendt), 100);
        SkattIOere { skl_utbytte, skl_inntekt, anvendt, skatt, underskudd_neste: self.fremfoert - anvendt - skl_inntekt.min(0) }
    }

    /// Årets skatt (betalbar skatt for året).
    pub(crate) fn skattekostnad(&self, u: i64) -> i64 {
        let s = self.skl_inntekt(u);
        rund_ned(22 * if s > 0 { s - self.anvendt(u) } else { 0 }, 100)
    }

    /// Skattekostnaden i resultatregnskapet: årets skatt, kildeskatt trukket i utlandet,
    /// endringen i utsatt skattefordel og fjorårets skatt fastsatt annerledes enn avsatt, minus
    /// fjorårets skatt som ikke kreves inn. Permanente forskjeller: skattepliktig inntekt
    /// endres ikke.
    pub(crate) fn sum_skattekostnad(&self, u: i64) -> i64 {
        self.skattekostnad(u) + self.res.kildeskatt - self.res.ikke_krevd + self.res.skatt_fastsatt + self.res.utsatt
    }

    /// Fjorårets skatt slik den er fastsatt, etter det som er ført i året: det som var avsatt,
    /// med endringene.
    fn fastsatt_fjor(&self) -> i64 {
        self.skatt_ib + self.res.skatt_fastsatt
    }

    /// Underskuddet til fremføring etter året, uten øre.
    pub(crate) fn underskudd_neste(&self, u: i64) -> i64 {
        let s = self.skl_inntekt(u);
        self.fremfoert_kroner() - if s < 0 { s } else { self.anvendt(u) }
    }

    pub(crate) fn aarsresultat(&self, u: i64) -> i64 {
        self.resultat_hittil() - u - self.sum_skattekostnad(u)
    }

    /// Bilagene hendelsen gir i hovedboken.
    fn bilag(&self, h: &Hendelse) -> Vec<Bilag> {
        use Hendelse::*;
        match *h {
            InnskuddEier { belop } => vec![vec![(1920, belop), (2250, -belop)]],
            Kapitalforhoyelse { belop, overkurs } => vec![vec![(1920, belop), (2000, overkurs - belop), (2020, -overkurs)]],
            OverkursTilbakebetalt { belop } => vec![vec![(2020, belop), (1920, -belop)]],
            NedbetalingLaan { belop } => vec![vec![(2250, belop), (1920, -belop)]],
            UtbetalingAvsetning { belop } => vec![vec![(2800, belop), (1920, -belop)]],
            UtbytteVedtatt { belop } => vec![vec![(2050, belop), (1920, -belop)]],
            UtbytteVedtattUbetalt { belop } => vec![vec![(2050, belop), (2800, -belop)]],
            UtbytteMottatt { belop, andel } => vec![vec![(1920, belop), (if andel >= 2000 { 8000 } else { 8071 }, -belop)]],
            UtbytteTilGode { belop, andel } => vec![vec![(1570, belop), (if andel >= 2000 { 8000 } else { 8071 }, -belop)]],
            FordringInnbetalt { belop } => vec![vec![(1920, belop), (1570, -belop)]],
            Renteinntekt { belop } => vec![vec![(1920, belop), (8050, -belop)]],
            Debetrente { belop } => vec![vec![(8150, belop), (1920, -belop)]],
            Driftskostnad { belop } => vec![vec![(7790, belop), (1920, -belop)]],
            KostnadUtenFradrag { belop } => vec![vec![(7791, belop), (1920, -belop)]],
            RenteAvSkatt { belop } => vec![vec![(8155, belop), (1920, -belop)]],
            SkattForMye { belop } => vec![vec![(1579, belop), (1920, -belop)]],
            SkattTilbake { belop } => vec![vec![(1920, belop), (1579, -belop)]],
            RenteSkattTilbake { belop } => vec![vec![(1920, belop), (8055, -belop)]],
            SkattFastsattHoyere { belop } => vec![vec![(8300, belop), (1920, -belop)]],
            SkattFastsattTilbake { belop } => vec![vec![(1920, belop), (8300, -belop)]],
            SkattFastsattLavere { belop } => vec![vec![(2500, belop), (8300, -belop)]],
            SkattFastsattMotTilGode { belop } => vec![vec![(8300, belop), (1579, -belop)]],
            Kjop { belop, kategori } => vec![vec![(kategori.konto(), belop), (1920, -belop)]],
            Salg { belop, kost, kategori } => {
                vec![vec![(1920, belop), (kategori.konto(), -kost), if belop >= kost { (8078, -(belop - kost)) } else { (8178, kost - belop) }]]
            }
            SalgPaaKreditt { belop, kost, kategori } => {
                vec![vec![(1575, belop), (kategori.konto(), -kost), if belop >= kost { (8078, -(belop - kost)) } else { (8178, kost - belop) }]]
            }
            SalgDelvisBetalt { belop, til_gode, kost, kategori } => {
                let sum = belop + til_gode;
                vec![vec![(1920, belop), (1575, til_gode), (kategori.konto(), -kost), if sum >= kost { (8078, -(sum - kost)) } else { (8178, kost - sum) }]]
            }
            SalgssumInnbetalt { belop } => vec![vec![(1920, belop), (1575, -belop)]],
            SkattBetalt { belop } => vec![vec![(2500, belop), (1920, -belop)]],
            SkattIkkeKrevd { belop } => vec![vec![(2500, belop), (8300, -belop)]],
            UtsattSkattefordel { belop } => vec![vec![(8320, self.bal.skattefordel - belop), (1070, belop - self.bal.skattefordel)]],
            LeverandorBetalt { belop } => vec![vec![(2400, belop), (1920, -belop)]],
            LaanFraSelskap { belop } => vec![vec![(1920, belop), (2290, -belop)]],
            NedbetalingSelskapslaan { belop } => vec![vec![(2290, belop), (1920, -belop)]],
            RenterSelskapslaan { belop, konsern } => vec![vec![(rentekonto_laan(konsern), belop), (1920, -belop)]],
            RenterLagtTilLaan { belop, konsern } => vec![vec![(rentekonto_laan(konsern), belop), (2290, -belop)]],
            FordringMotregnet { belop } => vec![vec![(2290, belop), (1570, -belop)]],
            SalgssumMotregnet { belop } => vec![vec![(2290, belop), (1575, -belop)]],
            BanklaanOpptatt { belop } => vec![vec![(1920, belop), (2220, -belop)]],
            BanklaanBetalt { belop } => vec![vec![(1580, belop), (1920, -belop)]],
            RenterBanklaan { belop } => vec![vec![(8150, belop), (2220, self.bal.terminer - belop), (1580, -self.bal.terminer)]],
            RenterPaaloept { belop } => vec![vec![(8150, belop - self.bal.paalopt), (2950, self.bal.paalopt - belop)]],
            LaanGitt { belop, kategori } => vec![vec![(kategori.utlaanskonto(), belop), (1920, -belop)]],
            UtlaanNedbetalt { belop, kategori } => vec![vec![(1920, belop), (kategori.utlaanskonto(), -belop)]],
            RenterUtlaan { belop, kategori } => vec![vec![(1920, belop), (kategori.rentekonto(), -belop)]],
            RenterLagtTilUtlaan { belop, kategori } => vec![vec![(kategori.utlaanskonto(), belop), (kategori.rentekonto(), -belop)]],
            TilMegler { belop } => vec![vec![(1930, belop), (1920, -belop)]],
            FraMegler { belop } => vec![vec![(1920, belop), (1930, -belop)]],
            KjopMarked { belop } => vec![vec![(1810, belop), (1930, -belop)]],
            // Kontoen står til kostpris minus nedskrivning. Gevinst og tap regnes mot kostprisen, og
            // nedskrivningen på de solgte aksjene går ut som reversering.
            SalgMarked { belop, kost, nedskrevet } => {
                vec![vec![(1930, belop), (1810, -(kost - nedskrevet)), if belop >= kost { (8078, -(belop - kost)) } else { (8178, kost - belop) }, (8079, -nedskrevet)]]
            }
            UtbytteMarked { belop } => vec![vec![(1930, belop), (8071, -belop)]],
            KildeskattMarked { belop } => vec![vec![(8300, belop), (1930, -belop)]],
            RenteMegler { belop } => vec![vec![(1930, belop), (8050, -belop)]],
            KostnadMegler { belop } => vec![vec![(7790, belop), (1930, -belop)]],
            NedskrivningMarked { belop } => vec![vec![(8115, belop), (1810, -belop)]],
            ReverseringMarked { belop } => vec![vec![(1810, belop), (8079, -belop)]],
            NedskrivningEierpost { belop, kategori } => vec![vec![(8115, belop), (kategori.konto(), -belop)]],
            ReverseringEierpost { belop, kategori } => vec![vec![(kategori.konto(), belop), (8079, -belop)]],
            Aarsslutt { ubetalt: u, avsetning } => {
                let skatt = self.skattekostnad(u);
                let rest = self.aarsresultat(u) - avsetning;
                vec![vec![(7790, u), (2400, -u)], vec![(8300, skatt), (2500, -skatt)], vec![(8920, avsetning), (2800, -avsetning)], vec![(8960, rest), (2050, -rest)]]
            }
        }
    }

    /// Modellens del av steget: balanse og løpende poster. `None` hvis en vakt nekter.
    fn modell(&self, h: &Hendelse) -> Option<Self> {
        use Hendelse::*;
        let mut t = self.clone();
        let (bal, res) = (&mut t.bal, &mut t.res);
        if h.belop().is_some_and(|b| b <= 0) {
            return None;
        }
        match *h {
            InnskuddEier { belop } => {
                bal.bank += belop;
                bal.laan += belop;
            }
            Kapitalforhoyelse { belop, overkurs } => {
                if overkurs < 0 || overkurs >= belop {
                    return None;
                }
                bal.bank += belop;
                bal.aksjekapital += belop - overkurs;
                bal.overkurs += overkurs;
                res.forhoyet += belop - overkurs;
                // Et utbytte vedtatt senere i året skal også gi dekning for den nye
                // aksjekapitalen (aksjeloven § 8-1 første ledd annet punktum): rommet etter sist
                // godkjente balanse går ned med økningen, men aldri under det som alt er vedtatt.
                t.fri_ek_sist = t.fri_ek_sist.min(res.vedtatt.max(t.fri_ek_sist - (belop - overkurs)));
            }
            OverkursTilbakebetalt { belop } => {
                // Dekningen regnes etter sist godkjente balanse (aksjeloven § 8-1): et udekket
                // tap binder like mye av overkursen. Overkursen fra en forhøyelse i året står
                // ikke i den balansen, og forhøyelsen binder mer aksjekapital, så etter en
                // forhøyelse betales ingenting tilbake før året er avsluttet.
                if res.forhoyet != 0 || belop > bal.overkurs + self.fri_ek_sist.min(0) {
                    return None;
                }
                bal.bank -= belop;
                bal.overkurs -= belop;
                res.tilbakebetalt += belop;
            }
            NedbetalingLaan { belop } => {
                if belop > bal.laan {
                    return None;
                }
                bal.bank -= belop;
                bal.laan -= belop;
            }
            UtbetalingAvsetning { belop } => {
                if belop > bal.avsatt {
                    return None;
                }
                bal.bank -= belop;
                bal.avsatt -= belop;
                res.utbetalt += belop;
            }
            UtbytteVedtatt { belop } => {
                if res.vedtatt + belop > self.fri_ek_sist {
                    return None;
                }
                bal.bank -= belop;
                res.vedtatt += belop;
                res.utbetalt += belop;
            }
            UtbytteVedtattUbetalt { belop } => {
                if belop <= 0 || res.vedtatt + belop > self.fri_ek_sist {
                    return None;
                }
                bal.avsatt += belop;
                res.vedtatt += belop;
                res.vedtatt_ubetalt += belop;
            }
            // Utbyttet er inntekt enten det er betalt eller eierposten skylder det.
            UtbytteMottatt { belop, andel } | UtbytteTilGode { belop, andel } => {
                if belop <= 0 || andel <= 0 || andel > 10_000 {
                    return None;
                }
                if matches!(h, UtbytteMottatt { .. }) {
                    bal.bank += belop;
                } else {
                    bal.fordring += belop;
                }
                // Hvert utbytte følger eierandelen i selskapet det kom fra (sktl. § 2-38 sjette ledd).
                if andel > 9000 {
                    res.utb_fritatt += belop;
                } else if andel >= 2000 {
                    res.utb_datter_sjablon += belop;
                } else {
                    res.utb_andre += belop;
                }
            }
            FordringInnbetalt { belop } => {
                if belop > bal.fordring {
                    return None;
                }
                bal.bank += belop;
                bal.fordring -= belop;
            }
            Renteinntekt { belop } => {
                bal.bank += belop;
                res.fin += belop;
            }
            Debetrente { belop } => {
                bal.bank -= belop;
                res.rente += belop;
            }
            Driftskostnad { belop } => {
                bal.bank -= belop;
                res.drift += belop;
            }
            KostnadUtenFradrag { belop } => {
                bal.bank -= belop;
                res.uten_fradrag += belop;
            }
            RenteAvSkatt { belop } => {
                bal.bank -= belop;
                res.rente_av_skatt += belop;
            }
            SkattForMye { belop } => {
                // Bare når skatten i balansen er gjort opp: selskapet kan ikke både skylde
                // skatt og ha skatt til gode.
                if bal.skatt != 0 {
                    return None;
                }
                bal.bank -= belop;
                bal.skatt_til_gode += belop;
            }
            SkattTilbake { belop } => {
                if belop > bal.skatt_til_gode {
                    return None;
                }
                bal.bank += belop;
                bal.skatt_til_gode -= belop;
            }
            RenteSkattTilbake { belop } => {
                bal.bank += belop;
                res.rente_skattefri += belop;
            }
            // Bare når det var avsatt skatt for fjoråret, og bare én vei i året. Det som var
            // avsatt, gjøres opp først, og selskapet kan ikke ha skatt til gode samtidig.
            SkattFastsattHoyere { belop } => {
                if belop <= 0 || self.skatt_ib <= 0 || bal.skatt != 0 || bal.skatt_til_gode != 0 || res.skatt_fastsatt < 0 || res.ikke_krevd != 0 {
                    return None;
                }
                bal.bank -= belop;
                res.skatt_fastsatt += belop;
            }
            // Den fastsatte skatten er fortsatt over 0: en skatt fastsatt til 0 kan bety et
            // underskudd modellen ikke kjenner.
            SkattFastsattTilbake { belop } => {
                if belop <= 0 || res.ikke_krevd != 0 || bal.skatt_til_gode != 0 || res.skatt_fastsatt > 0 || self.fastsatt_fjor() - belop <= 0 {
                    return None;
                }
                // Penger kommer tilbake bare når mer enn den fastsatte skatten er betalt.
                if bal.skatt > self.fastsatt_fjor() - belop {
                    return None;
                }
                bal.bank += belop;
                res.skatt_fastsatt -= belop;
            }
            SkattFastsattLavere { belop } => {
                if belop <= 0 || res.ikke_krevd != 0 || belop > bal.skatt || res.skatt_fastsatt > 0 || self.fastsatt_fjor() - belop <= 0 {
                    return None;
                }
                bal.skatt -= belop;
                res.skatt_fastsatt -= belop;
            }
            // Høyst det selskapet har til gode: det som manglet utover det, er en betaling.
            SkattFastsattMotTilGode { belop } => {
                if belop <= 0 || belop > bal.skatt_til_gode || self.skatt_ib <= 0 || res.skatt_fastsatt < 0 || res.ikke_krevd != 0 {
                    return None;
                }
                bal.skatt_til_gode -= belop;
                res.skatt_fastsatt += belop;
            }
            Kjop { belop, kategori } => {
                bal.bank -= belop;
                *bal.eierpost(kategori) += belop;
            }
            Salg { belop, kost, kategori } => {
                // Det som står igjen på linjen, kan ikke være skrevet ned med mer enn kostprisen.
                let ned = bal.nedskrevet(kategori);
                let post = bal.eierpost(kategori);
                if kost <= 0 || kost > *post - ned {
                    return None;
                }
                *post -= kost;
                bal.bank += belop;
                if belop >= kost {
                    res.gevinst += belop - kost;
                } else {
                    res.tap += kost - belop;
                }
            }
            // Salget er gjennomført selv om kjøperen ikke har betalt: kostprisen går ut, og
            // gevinsten eller tapet føres nå. Det kjøperen skylder, er en fordring.
            SalgPaaKreditt { belop, kost, kategori } => {
                let ned = bal.nedskrevet(kategori);
                let post = bal.eierpost(kategori);
                if belop <= 0 || kost <= 0 || kost > *post - ned {
                    return None;
                }
                *post -= kost;
                bal.salgssum += belop;
                if belop >= kost {
                    res.gevinst += belop - kost;
                } else {
                    res.tap += kost - belop;
                }
            }
            SalgDelvisBetalt { belop, til_gode, kost, kategori } => {
                let ned = bal.nedskrevet(kategori);
                let post = bal.eierpost(kategori);
                if til_gode <= 0 || kost <= 0 || kost > *post - ned {
                    return None;
                }
                *post -= kost;
                bal.bank += belop;
                bal.salgssum += til_gode;
                let sum = belop + til_gode;
                if sum >= kost {
                    res.gevinst += sum - kost;
                } else {
                    res.tap += kost - sum;
                }
            }
            SalgssumInnbetalt { belop } => {
                if belop > bal.salgssum {
                    return None;
                }
                bal.bank += belop;
                bal.salgssum -= belop;
            }
            SkattBetalt { belop } => {
                if belop > bal.skatt {
                    return None;
                }
                bal.bank -= belop;
                bal.skatt -= belop;
            }
            SkattIkkeKrevd { belop } => {
                // Bare et krav under 100 kr betales ikke (skattebetalingsforskriften § 10-4-1).
                // Kravet er det som er igjen å betale etter forskuddsskatten, og hele resten går
                // ut. Etterpå er skatten gjort opp, og endres ikke igjen i året.
                if belop <= 0 || belop != bal.skatt || belop >= 100 * KRONE || belop > self.fastsatt_fjor() {
                    return None;
                }
                bal.skatt -= belop;
                res.ikke_krevd += belop;
            }
            // Endringen i utsatt skattefordel er skattekostnad (regnskapsloven § 6-1): hele
            // nedgangen er en kostnad, hele økningen en inntekt. Om beløpet har dekning i
            // underskuddet, avgjøres når året avsluttes og underskuddet er kjent.
            UtsattSkattefordel { belop } => {
                if belop < 0 || belop == bal.skattefordel {
                    return None;
                }
                res.utsatt += bal.skattefordel - belop;
                bal.skattefordel = belop;
            }
            LeverandorBetalt { belop } => {
                if belop > bal.lev {
                    return None;
                }
                bal.bank -= belop;
                bal.lev -= belop;
            }
            LaanFraSelskap { belop } => {
                bal.bank += belop;
                bal.andre_laan += belop;
            }
            NedbetalingSelskapslaan { belop } => {
                if belop > bal.andre_laan {
                    return None;
                }
                bal.bank -= belop;
                bal.andre_laan -= belop;
            }
            RenterSelskapslaan { belop, konsern } => {
                bal.bank -= belop;
                *res.laanerente(konsern) += belop;
            }
            RenterLagtTilLaan { belop, konsern } => {
                if belop <= 0 {
                    return None;
                }
                bal.andre_laan += belop;
                *res.laanerente(konsern) += belop;
            }
            // Motregning: det selskapet har til gode hos långiveren og det selskapet skylder
            // långiveren, går ned like mye. Inntekten er ført da fordringen oppsto.
            FordringMotregnet { belop } => {
                if belop <= 0 || belop > bal.fordring || belop > bal.andre_laan {
                    return None;
                }
                bal.fordring -= belop;
                bal.andre_laan -= belop;
            }
            SalgssumMotregnet { belop } => {
                if belop <= 0 || belop > bal.salgssum || belop > bal.andre_laan {
                    return None;
                }
                bal.salgssum -= belop;
                bal.andre_laan -= belop;
            }
            BanklaanOpptatt { belop } => {
                bal.bank += belop;
                bal.banklaan += belop;
            }
            // Et terminbeløp er avdrag, renter og gebyrer i ett. Fordelingen står i årsoppgaven
            // fra banken, og til den er ført, står betalingen for seg.
            BanklaanBetalt { belop } => {
                if bal.banklaan == 0 {
                    return None;
                }
                bal.bank -= belop;
                bal.terminer += belop;
            }
            // Det som er betalt utover rentene og gebyrene, er avdrag. Lånet blir aldri negativt.
            RenterBanklaan { belop } => {
                if belop < 0 || (belop == 0 && bal.terminer == 0) || bal.banklaan + belop < bal.terminer {
                    return None;
                }
                bal.banklaan += belop - bal.terminer;
                bal.terminer = 0;
                res.rente += belop;
            }
            // Rentene hører til året de gjelder (regnskapsloven § 4-1, skatteloven § 14-2): det
            // som var påløpt ved inngangen til året, går ut, og det som er påløpt nå, kommer inn.
            // Uten lån er ingenting påløpt, og årets rentekostnad blir aldri negativ.
            RenterPaaloept { belop } => {
                if belop < 0 || belop == bal.paalopt || (belop > 0 && bal.banklaan == 0) || res.rente + belop < bal.paalopt {
                    return None;
                }
                res.rente += belop - bal.paalopt;
                bal.paalopt = belop;
            }
            // Et lån til et annet selskap er ikke en kostnad: pengene blir en fordring.
            LaanGitt { belop, kategori } => {
                if belop <= 0 {
                    return None;
                }
                bal.bank -= belop;
                *bal.utlaan_mut(kategori) += belop;
            }
            // Nedbetalingen er ikke en inntekt, og aldri mer enn det som er lånt ut.
            UtlaanNedbetalt { belop, kategori } => {
                if belop <= 0 || belop > bal.utlaan(kategori) {
                    return None;
                }
                bal.bank += belop;
                *bal.utlaan_mut(kategori) -= belop;
            }
            RenterUtlaan { belop, kategori } => {
                if belop <= 0 {
                    return None;
                }
                bal.bank += belop;
                *res.utlaansrente(kategori) += belop;
            }
            RenterLagtTilUtlaan { belop, kategori } => {
                if belop <= 0 {
                    return None;
                }
                *bal.utlaan_mut(kategori) += belop;
                *res.utlaansrente(kategori) += belop;
            }
            TilMegler { belop } => {
                bal.bank -= belop;
                bal.megler += belop;
            }
            // Kontoen hos megleren går ikke i minus: kreditt hos megler er utenfor modellen.
            FraMegler { belop } => {
                if belop > bal.megler {
                    return None;
                }
                bal.megler -= belop;
                bal.bank += belop;
            }
            KjopMarked { belop } => {
                if belop > bal.megler {
                    return None;
                }
                bal.megler -= belop;
                bal.marked += belop;
            }
            SalgMarked { belop, kost, nedskrevet } => {
                if kost <= 0 || kost > bal.marked || nedskrevet < 0 || nedskrevet > kost || nedskrevet > bal.marked_ned {
                    return None;
                }
                // Det som står igjen, kan ikke være skrevet ned med mer enn kostprisen.
                if bal.marked_ned - nedskrevet > bal.marked - kost {
                    return None;
                }
                bal.megler += belop;
                bal.marked -= kost;
                bal.marked_ned -= nedskrevet;
                res.reversert += nedskrevet;
                if belop >= kost {
                    res.gevinst += belop - kost;
                } else {
                    res.tap += kost - belop;
                }
            }
            UtbytteMarked { belop } => {
                bal.megler += belop;
                res.utb_andre += belop;
            }
            // Aldri mer enn årets utbytte: skatten er trukket av det (skatteloven § 16-20).
            KildeskattMarked { belop } => {
                if belop <= 0 || belop > bal.megler || res.kildeskatt + belop > res.utb_andre {
                    return None;
                }
                bal.megler -= belop;
                res.kildeskatt += belop;
            }
            RenteMegler { belop } => {
                bal.megler += belop;
                res.fin += belop;
            }
            KostnadMegler { belop } => {
                if belop > bal.megler {
                    return None;
                }
                bal.megler -= belop;
                res.drift += belop;
            }
            // Laveste verdis prinsipp (rskl. § 5-2): ned til markedsverdi, aldri under null.
            NedskrivningMarked { belop } => {
                if belop <= 0 || bal.marked_ned + belop > bal.marked {
                    return None;
                }
                bal.marked_ned += belop;
                res.nedskrevet += belop;
            }
            // Opp igjen når kursen stiger, men aldri over kostpris.
            ReverseringMarked { belop } => {
                if belop <= 0 || belop > bal.marked_ned {
                    return None;
                }
                bal.marked_ned -= belop;
                res.reversert += belop;
            }
            // Anleggsmidler skrives ned til virkelig verdi ved verdifall som ikke ventes å være
            // forbigående (rskl. § 5-3 tredje ledd), aldri under null.
            NedskrivningEierpost { belop, kategori } => {
                if belop <= 0 || belop > bal.bokfoert(kategori) {
                    return None;
                }
                *bal.nedskrevet_mut(kategori) += belop;
                res.nedskrevet += belop;
            }
            // Tilbake når grunnlaget for nedskrivningen er borte, men aldri over kostpris.
            ReverseringEierpost { belop, kategori } => {
                if belop <= 0 || belop > bal.nedskrevet(kategori) {
                    return None;
                }
                *bal.nedskrevet_mut(kategori) -= belop;
                res.reversert += belop;
            }
            Aarsslutt { ubetalt: u, avsetning } => {
                if u < 0 || avsetning < 0 {
                    return None;
                }
                // En konto i minus er gjeld til banken (kassekreditt, overtrekk), utenfor modellen.
                if self.bal.bank < 0 {
                    return None;
                }
                // Det som er betalt på lånet i banken, skal være fordelt på avdrag og renter, og
                // uten lån står ingen renter som påløpt.
                if self.bal.terminer != 0 || (self.bal.banklaan == 0 && self.bal.paalopt != 0) {
                    return None;
                }
                // Skatt til gode skal være gjort opp i året: modellen fører den ikke over årsskiftet.
                if self.bal.skatt_til_gode != 0 {
                    return None;
                }
                // Over terskelen kan rentefradraget avskjæres (skatteloven § 6-41).
                if self.res.rente + self.res.rente_til_konsern - self.res.fin - self.res.rente_konsern > RENTETERSKEL {
                    return None;
                }
                // Utsatt skattefordel er aldri større enn 22 % av underskuddet til fremføring
                // etter året: modellen har ingen andre forskjeller den kan komme av.
                if self.bal.skattefordel * 100 > 22 * self.underskudd_neste(u) {
                    return None;
                }
                let skatt = self.skattekostnad(u);
                let ny_ek = self.bal.annen_ek + self.aarsresultat(u) - avsetning - self.res.vedtatt;
                // Utdeling krever fri egenkapital >= 0 etterpå (asl. § 8-1). En avsetning dekkes
                // ikke av overkursen. Et utbytte vedtatt i året hadde dekning da det ble vedtatt:
                // et tap etterpå kan stå mot overkursen. Det samme gjelder overkurs som er betalt
                // tilbake i året.
                if (avsetning > 0 && ny_ek < 0) || ((self.res.vedtatt > 0 || self.res.tilbakebetalt > 0) && self.bal.overkurs + ny_ek < 0) {
                    return None;
                }
                let s = self.skl_inntekt(u);
                t.fjor = Fjor {
                    drift: self.driftskost(u),
                    uten_fradrag: self.res.uten_fradrag,
                    utb_datter: self.res.utb_fritatt + self.res.utb_datter_sjablon,
                    utb_andre: self.res.utb_andre,
                    fin: self.finansinntekt(),
                    rente_skattefri: self.res.rente_skattefri,
                    rente_konsern: self.res.rente_konsern,
                    rente_til_konsern: self.res.rente_til_konsern,
                    rente: self.rentekost(),
                    rente_av_skatt: self.res.rente_av_skatt,
                    gevinst: self.res.gevinst,
                    tap: self.res.tap,
                    nedskrevet: self.res.nedskrevet,
                    reversert: self.res.reversert,
                    skl_utbytte: self.skl_utbytte(),
                    skl_inntekt: s,
                    anvendt: self.anvendt(u),
                    skattekostnad: self.sum_skattekostnad(u),
                    skatt_ikke_krevd: self.res.ikke_krevd,
                    skatt_fastsatt: self.res.skatt_fastsatt,
                    kildeskatt: self.res.kildeskatt,
                    utsatt: self.res.utsatt,
                    aarsresultat: self.aarsresultat(u),
                    vedtatt: self.res.vedtatt,
                    vedtatt_ubetalt: self.res.vedtatt_ubetalt,
                    utbetalt: self.res.utbetalt,
                    tilbakebetalt: self.res.tilbakebetalt,
                    avsetning,
                };
                t.fremfoert = self.underskudd_neste(u);
                t.fri_ek_sist = ny_ek;
                t.bal.annen_ek = ny_ek;
                t.bal.lev += u;
                t.bal.skatt += skatt;
                t.skatt_ib = t.bal.skatt;
                t.bal.avsatt += avsetning;
                t.res = Lopende::default();
                t.aar_nr += 1;
            }
        }
        Some(t)
    }

    /// Utfører hendelsen: modellen og hovedboken føres i samme steg.
    /// `None` hvis modellen ikke tillater hendelsen i denne tilstanden.
    pub fn utfoer(&self, h: &Hendelse) -> Option<(Self, Vec<Bilag>)> {
        let mut t = self.modell(h)?;
        let bilag = self.bilag(h);
        let mut s = self.saldo.clone();
        for (konto, belop) in bilag.iter().flatten() {
            *s.entry(*konto).or_insert(0) += belop;
        }
        if matches!(h, Hendelse::Aarsslutt { .. }) {
            t.saldo = s.iter().map(|(k, v)| (*k, if *k >= 3000 { 0 } else { *v })).collect();
            t.ub = s;
        } else {
            t.saldo = s;
        }
        Some((t, bilag))
    }

    /// Navnet på den første egenskapen i `tla/Ekorn.tla` som ikke holder, om noen.
    pub fn brutt_invariant(&self) -> Option<&'static str> {
        let (b, r, f, s) = (&self.bal, &self.res, &self.fjor, &self.saldo);
        let sum = |m: &Saldo, fra: u16| m.iter().filter(|(k, _)| **k >= fra).map(|(_, v)| v).sum::<i64>();
        let hovedbok = s[&1920] == b.bank
            && s[&1070] == b.skattefordel
            && s[&1300] == b.datter - b.ned_datter
            && s[&1330] == b.tilknyttet - b.ned_tilknyttet
            && s[&1350] == b.andre - b.ned_andre
            && s[&1570] == b.fordring
            && s[&1575] == b.salgssum
            && s[&1320] == b.utlaan_datter
            && s[&1340] == b.utlaan_tilknyttet
            && s[&1390] == b.utlaan_andre
            && s[&1810] == b.marked - b.marked_ned
            && s[&1930] == b.megler
            && -s[&2000] == b.aksjekapital
            && -s[&2020] == b.overkurs
            && -s[&2050] == b.annen_ek - r.vedtatt
            && -s[&2250] == b.laan
            && -s[&2290] == b.andre_laan
            && -s[&2220] == b.banklaan
            && s[&1580] == b.terminer
            && -s[&2950] == b.paalopt
            && -s[&2400] == b.lev
            && -s[&2500] == b.skatt
            && -s[&2800] == b.avsatt
            && s[&7790] == r.drift
            && s[&7791] == r.uten_fradrag
            && -s[&8000] == r.utb_fritatt + r.utb_datter_sjablon
            && -s[&8071] == r.utb_andre
            && -s[&8050] == r.fin
            && -s[&8055] == r.rente_skattefri
            && s[&1579] == b.skatt_til_gode
            && -s[&8030] == r.rente_konsern
            && s[&8130] == r.rente_til_konsern
            && s[&8150] == r.rente
            && s[&8155] == r.rente_av_skatt
            && -s[&8078] == r.gevinst
            && s[&8178] == r.tap
            && -s[&8079] == r.reversert
            && s[&8115] == r.nedskrevet
            && s[&8300] == r.kildeskatt - r.ikke_krevd + r.skatt_fastsatt
            && s[&8320] == r.utsatt
            && s[&8920] == 0
            && s[&8960] == 0;
        let disponert = self.aar_nr == 0 || (sum(&self.ub, 3000) == 0 && sum(&self.ub, 0) == 0 && self.ub[&8300] + self.ub[&8320] == f.skattekostnad && self.ub[&8320] == f.utsatt && self.ub[&8920] == f.avsetning && self.ub[&7790] + self.ub[&7791] == f.drift && self.ub[&7791] == f.uten_fradrag && self.ub[&8150] + self.ub[&8155] == f.rente && self.ub[&8155] == f.rente_av_skatt && -(self.ub[&8050] + self.ub[&8055]) == f.fin && -self.ub[&8055] == f.rente_skattefri && self.ub[&1579] == 0);
        [
            ("Proevebalanse", sum(s, 0) == 0),
            ("BalansenGaarOpp", self.eiendeler() == self.egenkapital() + self.gjeld()),
            ("HovedbokStemmer", hovedbok),
            ("IngenNegativePoster", b.skattefordel >= 0 && b.skatt_til_gode >= 0 && b.laan >= 0 && b.andre_laan >= 0 && b.banklaan >= 0 && b.terminer >= 0 && b.paalopt >= 0 && b.lev >= 0 && b.skatt >= 0 && b.avsatt >= 0 && b.datter >= 0 && b.tilknyttet >= 0 && b.andre >= 0 && b.megler >= 0 && b.fordring >= 0 && b.salgssum >= 0 && b.utlaan_datter >= 0 && b.utlaan_tilknyttet >= 0 && b.utlaan_andre >= 0 && self.fremfoert >= 0),
            ("MarkedTilLavesteVerdi", b.marked_ned >= 0 && b.marked_ned <= b.marked),
            ("EierposterHoeystTilKostpris", b.ned_datter >= 0 && b.ned_datter <= b.datter && b.ned_tilknyttet >= 0 && b.ned_tilknyttet <= b.tilknyttet && b.ned_andre >= 0 && b.ned_andre <= b.andre),
            ("VedtattHarDekning", r.vedtatt <= 0 || r.vedtatt <= self.fri_ek_sist),
            ("UtdelingHarDekning", (f.avsetning <= 0 || self.fri_ek_sist >= 0) && ((f.vedtatt <= 0 && f.tilbakebetalt <= 0) || b.overkurs + self.fri_ek_sist >= 0)),
            ("IngenSkattMedUnderskudd", f.skattekostnad - f.kildeskatt - f.utsatt - f.skatt_fastsatt <= 0 || self.fremfoert == 0),
            ("SkattKreverInntekt", f.skattekostnad - f.kildeskatt - f.utsatt - f.skatt_fastsatt <= 0 || f.skl_inntekt > f.anvendt),
            ("KildeskattUnderUtbytte", r.kildeskatt >= 0 && r.kildeskatt <= r.utb_andre),
            ("IkkeKrevdUnder100", r.ikke_krevd <= 0 || (r.ikke_krevd <= self.fastsatt_fjor() && r.ikke_krevd < 100 * KRONE)),
            ("FastsattSkattErOverNull", r.skatt_fastsatt == 0 || (self.skatt_ib > 0 && self.skatt_ib + r.skatt_fastsatt > 0)),
            ("SkattHoeystFastsatt", b.skatt <= self.fastsatt_fjor()),
            ("BankenIkkeIMinusVedAarsslutt", self.aar_nr == 0 || self.ub[&1920] >= 0),
            ("AvsluttetAarErDisponert", disponert),
            ("SkattTilGodeBareUtenGjeld", b.skatt == 0 || b.skatt_til_gode == 0),
            ("SkattefordelDekketAvUnderskudd", self.aar_nr == 0 || self.ub[&1070] * 100 <= 22 * self.fremfoert),
            ("BanklaanFordeltVedAarsslutt", self.aar_nr == 0 || (self.ub[&1580] == 0 && (self.ub[&2220] != 0 || self.ub[&2950] == 0))),
        ]
        .into_iter()
        .find(|(_, holder)| !holder)
        .map(|(navn, _)| navn)
    }

    /// Tallene for det sist avsluttede året, med de samme navnene som i `tla/Spor.tla`.
    pub fn beregnet(&self) -> Vec<(&'static str, i64)> {
        let (b, f) = (&self.bal, &self.fjor);
        vec![
            ("utsatt_skattefordel", b.skattefordel),
            ("bankinnskudd", b.bank),
            ("aksjer_i_datterselskap", b.datter - b.ned_datter),
            ("investeringer_i_tilknyttet_selskap", b.tilknyttet - b.ned_tilknyttet),
            ("andre_aksjer", b.andre - b.ned_andre),
            ("markedsbaserte_aksjer", b.marked - b.marked_ned),
            ("innskudd_hos_megler", b.megler),
            ("kortsiktige_fordringer", b.fordring + b.salgssum),
            ("laan_til_foretak_i_samme_konsern", b.utlaan_datter),
            ("laan_til_tilknyttet_selskap", b.utlaan_tilknyttet),
            ("andre_langsiktige_fordringer", b.utlaan_andre),
            ("sum_eiendeler", self.eiendeler()),
            ("aksjekapital", b.aksjekapital),
            ("overkursfond", b.overkurs),
            ("annen_egenkapital", b.annen_ek),
            ("laan_fra_aksjonaer", b.laan),
            ("andre_langsiktige_laan", b.andre_laan),
            ("gjeld_til_kredittinstitusjoner", b.banklaan),
            ("paaloepte_renter", b.paalopt),
            ("leverandoergjeld", b.lev),
            ("betalbar_skatt", b.skatt),
            ("avsatt_utbytte", b.avsatt),
            ("sum_egenkapital_og_gjeld", self.egenkapital() + self.gjeld()),
            ("andre_driftskostnader", f.drift),
            ("kostnader_uten_fradrag", f.uten_fradrag),
            ("utbytte_fra_datterselskap", f.utb_datter),
            ("utbytte_fra_andre_aksjer", f.utb_andre),
            ("gevinst_ved_realisasjon_av_aksjer", f.gevinst),
            ("andre_finansinntekter", f.fin),
            ("renteinntekt_fra_foretak_i_samme_konsern", f.rente_konsern),
            ("rentekostnad_til_foretak_i_samme_konsern", f.rente_til_konsern),
            ("rentekostnader", f.rente),
            ("renter_paa_skatt", f.rente_av_skatt),
            ("renter_paa_tilbakebetalt_skatt", f.rente_skattefri),
            ("tap_ved_realisasjon_av_aksjer", f.tap),
            ("nedskrivning_av_finansielle_eiendeler", f.nedskrevet),
            ("reversering_av_nedskrivning", f.reversert),
            ("skattekostnad", f.skattekostnad),
            ("skatt_ikke_krevd", f.skatt_ikke_krevd),
            ("skatt_fastsatt_endring", f.skatt_fastsatt),
            ("kildeskatt", f.kildeskatt),
            ("endring_utsatt_skatt", f.utsatt),
            ("aarsresultat", f.aarsresultat),
            ("skattepliktig_utbytte", f.skl_utbytte),
            ("skattepliktig_inntekt_foer_fradrag", f.skl_inntekt),
            ("anvendt_fremfoert_underskudd", f.anvendt),
            ("underskudd_til_fremfoering_neste_aar", self.fremfoert),
            ("utbytte_utbetalt", f.utbetalt),
            ("utbytte_vedtatt_i_aaret", f.vedtatt),
            ("utbytte_vedtatt_ubetalt", f.vedtatt_ubetalt),
            ("avsatt_for_aaret", f.avsetning),
        ]
    }
}
