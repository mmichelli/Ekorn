//! Leser `<år>/config.yaml` til en modell. Formatet, reglene og feilmeldingene er portet
//! fra `wenche.konfig` (MIT). Fødselsnummer leses bare av
//! `les_aksjonaerregisteroppgave`, og vises aldri i feilsøkingsutskrift.

use chrono::{Datelike, NaiveDate};
use yaml_rust2::Yaml;

use crate::{n_, tr};

/// Configen kan ikke leses. `felt` er stien til feltet som må rettes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KonfigFeil {
    pub melding: String,
    pub felt: String,
}

impl std::fmt::Display for KonfigFeil {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.melding)
    }
}

fn feil<T>(melding: String, felt: &str) -> Result<T, KonfigFeil> {
    Err(KonfigFeil { melding, felt: felt.to_string() })
}

#[derive(Debug, Clone, Default)]
pub struct Selskap {
    pub navn: String,
    pub org_nummer: String,
    pub daglig_leder: String,
    pub styreleder: String,
    pub forretningsadresse: String,
    pub stiftelsesaar: i32,
    pub aksjekapital: f64,
    pub kontakt_epost: String,
    pub stiftelsesdato: Option<NaiveDate>,
    pub tinginnskudd_ved_stiftelse: f64,
    pub innbetalt_overkurs: f64,
    pub innbetalt_aksjekapital: Option<f64>,
}

#[derive(Debug, Clone, Default)]
pub struct Resultatregnskap {
    pub salgsinntekter: f64,
    pub andre_driftsinntekter: f64,
    pub loennskostnader: f64,
    pub avskrivninger: f64,
    pub andre_driftskostnader: f64,
    pub utbytte_fra_datterselskap: f64,
    pub utbytte_fra_andre_aksjer: f64,
    /// Renter på lån selskapet har gitt et datterselskap.
    pub renteinntekt_fra_foretak_i_samme_konsern: f64,
    pub andre_finansinntekter: f64,
    pub gevinst_ved_realisasjon_av_aksjer: f64,
    /// Tidligere nedskrivning av børsnoterte aksjer som er tatt tilbake: annen finansinntekt.
    pub reversering_av_nedskrivning: f64,
    /// Renter på lån fra et selskap i samme konsern (regnskapsloven § 6-1 nr. 17).
    pub rentekostnad_til_foretak_i_samme_konsern: f64,
    pub rentekostnader: f64,
    pub andre_finanskostnader: f64,
    pub tap_ved_realisasjon_av_aksjer: f64,
    /// Børsnoterte aksjer skrevet ned til markedsverdi 31.12 (regnskapsloven § 5-2).
    pub nedskrivning_av_finansielle_eiendeler: f64,
    pub skattekostnad: f64,
    /// Den delen av skattekostnaden som er endring i utsatt skattefordel: nedgang er kostnad
    /// (positiv), økning trekker skattekostnaden ned (negativ). Resten er betalbar skatt.
    pub endring_utsatt_skattefordel: f64,
    /// Den delen av skattekostnaden som er fjorårets skatt: for lite avsatt er kostnad
    /// (positiv), og for mye avsatt trekker skattekostnaden ned, også når skatten ikke kreves inn.
    pub for_lite_avsatt_skatt: f64,
}

impl Resultatregnskap {
    /// Hver post rundet til hele kroner, slik de sendes. Summene regnes deretter fra de
    /// avrundede postene, så en sum alltid er lik postene den består av.
    pub fn i_hele_kroner(&self) -> Resultatregnskap {
        let k = |v: f64| v.round_ties_even();
        Resultatregnskap {
            salgsinntekter: k(self.salgsinntekter),
            andre_driftsinntekter: k(self.andre_driftsinntekter),
            loennskostnader: k(self.loennskostnader),
            avskrivninger: k(self.avskrivninger),
            andre_driftskostnader: k(self.andre_driftskostnader),
            utbytte_fra_datterselskap: k(self.utbytte_fra_datterselskap),
            utbytte_fra_andre_aksjer: k(self.utbytte_fra_andre_aksjer),
            renteinntekt_fra_foretak_i_samme_konsern: k(self.renteinntekt_fra_foretak_i_samme_konsern),
            andre_finansinntekter: k(self.andre_finansinntekter),
            gevinst_ved_realisasjon_av_aksjer: k(self.gevinst_ved_realisasjon_av_aksjer),
            reversering_av_nedskrivning: k(self.reversering_av_nedskrivning),
            rentekostnad_til_foretak_i_samme_konsern: k(self.rentekostnad_til_foretak_i_samme_konsern),
            rentekostnader: k(self.rentekostnader),
            andre_finanskostnader: k(self.andre_finanskostnader),
            tap_ved_realisasjon_av_aksjer: k(self.tap_ved_realisasjon_av_aksjer),
            nedskrivning_av_finansielle_eiendeler: k(self.nedskrivning_av_finansielle_eiendeler),
            skattekostnad: k(self.skattekostnad),
            endring_utsatt_skattefordel: k(self.endring_utsatt_skattefordel),
            for_lite_avsatt_skatt: k(self.for_lite_avsatt_skatt),
        }
    }

    pub fn sum_driftsinntekter(&self) -> f64 {
        self.salgsinntekter + self.andre_driftsinntekter
    }
    pub fn sum_driftskostnader(&self) -> f64 {
        self.loennskostnader + self.avskrivninger + self.andre_driftskostnader
    }
    pub fn driftsresultat(&self) -> f64 {
        self.sum_driftsinntekter() - self.sum_driftskostnader()
    }
    pub fn sum_utbytte(&self) -> f64 {
        self.utbytte_fra_datterselskap + self.utbytte_fra_andre_aksjer
    }
    pub fn sum_finansinntekter(&self) -> f64 {
        self.sum_utbytte() + self.sum_renteinntekter() + self.gevinst_ved_realisasjon_av_aksjer + self.reversering_av_nedskrivning
    }
    /// Renter fra banken og renter på lån selskapet har gitt, og renter på tilbakebetalt skatt.
    /// Alt er skattepliktig fullt ut, unntatt rentene på tilbakebetalt skatt
    /// (`renteinntekt_paa_skatt`, skatteloven § 5-60).
    pub fn sum_renteinntekter(&self) -> f64 {
        self.renteinntekt_fra_foretak_i_samme_konsern + self.andre_finansinntekter
    }
    pub fn sum_finanskostnader(&self) -> f64 {
        self.rentekostnad_til_foretak_i_samme_konsern + self.rentekostnader + self.andre_finanskostnader + self.tap_ved_realisasjon_av_aksjer + self.nedskrivning_av_finansielle_eiendeler
    }
    pub fn resultat_foer_skatt(&self) -> f64 {
        self.driftsresultat() + self.sum_finansinntekter() - self.sum_finanskostnader()
    }
    pub fn aarsresultat(&self) -> f64 {
        self.resultat_foer_skatt() - self.skattekostnad
    }
}

#[derive(Debug, Clone, Default)]
pub struct Balanse {
    /// Utsatt skattefordel av underskudd til fremføring (immateriell eiendel, rskl. § 6-2).
    pub utsatt_skattefordel: f64,
    pub aksjer_i_datterselskap: f64,
    pub investeringer_i_tilknyttet_selskap: f64,
    pub andre_aksjer: f64,
    /// Lån selskapet har gitt et datterselskap.
    pub laan_til_foretak_i_samme_konsern: f64,
    /// Lån selskapet har gitt et tilknyttet selskap.
    pub laan_til_tilknyttet_selskap: f64,
    /// Andre langsiktige fordringer: lån selskapet har gitt andre selskaper.
    pub langsiktige_fordringer: f64,
    pub kortsiktige_fordringer: f64,
    /// Børsnoterte aksjer på konto hos megler, til det laveste av kostpris og markedsverdi.
    pub markedsbaserte_aksjer: f64,
    pub bankinnskudd: f64,
    /// Penger som står på kontoen hos megleren.
    pub innskudd_hos_megler: f64,
    pub aksjekapital: f64,
    pub overkursfond: f64,
    pub annen_egenkapital: f64,
    pub laan_fra_aksjonaer: f64,
    pub andre_langsiktige_laan: f64,
    /// Lån i banken.
    pub gjeld_til_kredittinstitusjoner: f64,
    pub leverandoergjeld: f64,
    pub betalbar_skatt: f64,
    pub skyldige_offentlige_avgifter: f64,
    pub avsatt_utbytte: f64,
    /// Renter på lånet i banken som er påløpt og ikke forfalt.
    pub paaloepte_renter: f64,
    pub annen_kortsiktig_gjeld: f64,
}

impl Balanse {
    /// Hver post rundet til hele kroner, se [`Resultatregnskap::i_hele_kroner`]. Går balansen
    /// opp i øre, skal den også gjøre det i hele kroner: annen egenkapital tar de få kronene
    /// avrundingen av hver post gir. En balanse som ikke går opp, rettes ikke her.
    pub fn i_hele_kroner(&self) -> Balanse {
        let k = |v: f64| v.round_ties_even();
        let mut rundet = Balanse {
            utsatt_skattefordel: k(self.utsatt_skattefordel),
            aksjer_i_datterselskap: k(self.aksjer_i_datterselskap),
            investeringer_i_tilknyttet_selskap: k(self.investeringer_i_tilknyttet_selskap),
            andre_aksjer: k(self.andre_aksjer),
            laan_til_foretak_i_samme_konsern: k(self.laan_til_foretak_i_samme_konsern),
            laan_til_tilknyttet_selskap: k(self.laan_til_tilknyttet_selskap),
            langsiktige_fordringer: k(self.langsiktige_fordringer),
            kortsiktige_fordringer: k(self.kortsiktige_fordringer),
            markedsbaserte_aksjer: k(self.markedsbaserte_aksjer),
            bankinnskudd: k(self.bankinnskudd),
            innskudd_hos_megler: k(self.innskudd_hos_megler),
            aksjekapital: k(self.aksjekapital),
            overkursfond: k(self.overkursfond),
            annen_egenkapital: k(self.annen_egenkapital),
            laan_fra_aksjonaer: k(self.laan_fra_aksjonaer),
            andre_langsiktige_laan: k(self.andre_langsiktige_laan),
            gjeld_til_kredittinstitusjoner: k(self.gjeld_til_kredittinstitusjoner),
            leverandoergjeld: k(self.leverandoergjeld),
            betalbar_skatt: k(self.betalbar_skatt),
            skyldige_offentlige_avgifter: k(self.skyldige_offentlige_avgifter),
            avsatt_utbytte: k(self.avsatt_utbytte),
            paaloepte_renter: k(self.paaloepte_renter),
            annen_kortsiktig_gjeld: k(self.annen_kortsiktig_gjeld),
        };
        if self.er_i_balanse() {
            rundet.annen_egenkapital += rundet.differanse();
        }
        rundet
    }

    pub fn sum_anleggsmidler(&self) -> f64 {
        self.utsatt_skattefordel + self.sum_finansielle_anleggsmidler()
    }
    /// Aksjene i andre selskaper og lånene selskapet har gitt.
    pub fn sum_finansielle_anleggsmidler(&self) -> f64 {
        self.aksjer_i_datterselskap + self.investeringer_i_tilknyttet_selskap + self.andre_aksjer + self.sum_langsiktige_fordringer()
    }
    /// Lånene selskapet har gitt: til datterselskap, tilknyttet selskap og andre selskaper.
    pub fn sum_langsiktige_fordringer(&self) -> f64 {
        self.laan_til_foretak_i_samme_konsern + self.laan_til_tilknyttet_selskap + self.langsiktige_fordringer
    }
    pub fn sum_omloepsmidler(&self) -> f64 {
        self.kortsiktige_fordringer + self.markedsbaserte_aksjer + self.sum_bankinnskudd()
    }
    /// Banken og kontoen hos megleren: «Bankinnskudd, kontanter og lignende».
    pub fn sum_bankinnskudd(&self) -> f64 {
        self.bankinnskudd + self.innskudd_hos_megler
    }
    pub fn sum_eiendeler(&self) -> f64 {
        self.sum_anleggsmidler() + self.sum_omloepsmidler()
    }
    pub fn sum_egenkapital(&self) -> f64 {
        self.aksjekapital + self.overkursfond + self.annen_egenkapital
    }
    pub fn sum_langsiktig_gjeld(&self) -> f64 {
        self.laan_fra_aksjonaer + self.andre_langsiktige_laan + self.gjeld_til_kredittinstitusjoner
    }
    pub fn sum_kortsiktig_gjeld(&self) -> f64 {
        self.leverandoergjeld + self.betalbar_skatt + self.skyldige_offentlige_avgifter + self.avsatt_utbytte + self.paaloepte_renter + self.annen_kortsiktig_gjeld
    }
    pub fn sum_egenkapital_og_gjeld(&self) -> f64 {
        self.sum_egenkapital() + self.sum_langsiktig_gjeld() + self.sum_kortsiktig_gjeld()
    }
    pub fn differanse(&self) -> f64 {
        self.sum_eiendeler() - self.sum_egenkapital_og_gjeld()
    }
    pub fn er_i_balanse(&self) -> bool {
        self.differanse().abs() < 0.01
    }
}

#[derive(Debug, Clone, Default)]
pub struct Aarsregnskap {
    pub selskap: Selskap,
    pub regnskapsaar: i32,
    pub resultat: Resultatregnskap,
    pub balanse: Balanse,
    pub fjor_resultat: Resultatregnskap,
    pub fjor_balanse: Balanse,
    /// Utbytte avsatt i balansen 31.12 som styrets forslag for året.
    pub utbytte_foreslaatt: f64,
    /// Utbytte vedtatt i året som ikke sto avsatt 01.01: det reduserer årets egenkapital.
    pub utbytte_uten_avsetning: f64,
    /// Alt utbytte generalforsamlingen vedtok i året, også fjorårets forslag.
    pub utbytte_vedtatt: f64,
    pub regnskapsstart: Option<NaiveDate>,
    pub regnskapsslutt: Option<NaiveDate>,
    /// Går også inn som årsverk i årsregnskapet.
    pub antall_ansatte: i64,
    /// Det aksjonærene betalte inn i penger ved en kapitalforhøyelse registrert i året:
    /// aksjekapital og overkurs.
    pub innskutt_ved_kapitalforhoyelse: f64,
    /// Innbetalt overkurs som ble betalt tilbake til aksjonærene i året.
    pub overkurs_tilbakebetalt: f64,
    /// Noten om lånet i banken, når selskapet har et.
    pub gjeldsnote: Option<Gjeldsnote>,
}

/// Det noten om gjelden skal si om lånet i banken (regnskapsloven § 7-40 andre ledd), i kroner.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Gjeldsnote {
    /// Det av lånet som forfaller mer enn fem år etter regnskapsårets slutt.
    pub forfaller_etter_fem_aar: f64,
    /// Det av lånet som er sikret med pant i selskapets eiendeler.
    pub sikret_med_pant: f64,
    /// Det de pantsatte eiendelene står til i balansen.
    pub pantsatte_eiendeler: f64,
}

impl Aarsregnskap {
    /// Tallene slik de sendes, i hele kroner. Årsregnskapet og skattemeldingen bygges begge av
    /// disse, så de ikke kan vise ulike tall for det samme.
    pub fn i_hele_kroner(&self) -> Aarsregnskap {
        Aarsregnskap {
            resultat: self.resultat.i_hele_kroner(),
            balanse: self.balanse.i_hele_kroner(),
            fjor_resultat: self.fjor_resultat.i_hele_kroner(),
            fjor_balanse: self.fjor_balanse.i_hele_kroner(),
            ..self.clone()
        }
    }

    /// Første dag i regnskapsperioden. 1. januar med mindre noe annet er oppgitt.
    pub fn periode_start(&self) -> NaiveDate {
        self.regnskapsstart.or_else(|| NaiveDate::from_ymd_opt(self.regnskapsaar, 1, 1)).unwrap_or_default()
    }
    /// Siste dag i regnskapsperioden. 31. desember med mindre noe annet er oppgitt.
    pub fn periode_slutt(&self) -> NaiveDate {
        self.regnskapsslutt.or_else(|| NaiveDate::from_ymd_opt(self.regnskapsaar, 12, 31)).unwrap_or_default()
    }
    pub fn er_foerste_regnskapsaar(&self) -> bool {
        let i_perioden = self.selskap.stiftelsesdato.is_some_and(|s| self.periode_start() <= s && s <= self.periode_slutt());
        self.selskap.stiftelsesaar >= self.regnskapsaar || i_perioden
    }
}

/// En aksjonær i aksjonærregisteroppgaven. Den eneste modellen som bærer fødselsnummer.
#[derive(Clone, Default)]
pub struct Aksjonaer {
    pub navn: String,
    pub fodselsnummer: String,
    /// Aksjer eid per 31.12.
    pub antall_aksjer: i64,
    pub aksjeklasse: String,
    pub innbetalt_kapital_per_aksje: f64,
}

impl std::fmt::Debug for Aksjonaer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Aksjonaer")
            .field("navn", &self.navn)
            .field("fodselsnummer", &"(skjult)")
            .field("antall_aksjer", &self.antall_aksjer)
            .field("aksjeklasse", &self.aksjeklasse)
            .field("innbetalt_kapital_per_aksje", &self.innbetalt_kapital_per_aksje)
            .finish()
    }
}

/// Én utdeling: utbyttet generalforsamlingen vedtok én dag, og hver aksjonærs del av det.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Utdeling {
    /// Dagen vedtaket ble gjort. `None` når den mangler i configen.
    pub dato: Option<NaiveDate>,
    /// Delene i samme rekkefølge som aksjonærene.
    pub per_aksjonaer: Vec<f64>,
}

impl Utdeling {
    pub fn sum(&self) -> f64 {
        self.per_aksjonaer.iter().sum()
    }
}

/// Innbetalt overkurs som ble betalt tilbake til aksjonærene i året.
#[derive(Debug, Clone, PartialEq)]
pub struct OverkursTilbakebetalt {
    /// Dagen pengene gikk ut av kontoen. Aksjenes inngangsverdi går ned fra da (skatteloven § 10-35).
    pub betalt: NaiveDate,
    /// Det som ble betalt tilbake i alt.
    pub belop: f64,
    /// Delene i samme rekkefølge som aksjonærene.
    pub per_aksjonaer: Vec<f64>,
}

/// En kapitalforhøyelse med nye aksjer, betalt i penger, som ble registrert i året.
#[derive(Debug, Clone, PartialEq)]
pub struct Kapitalforhoyelse {
    /// Dagen forhøyelsen ble registrert i Foretaksregisteret. De nye aksjene teller fra da.
    pub registrert: NaiveDate,
    /// Økningen i aksjekapitalen.
    pub aksjekapital: f64,
    /// Overkursen som ble betalt for de nye aksjene.
    pub overkurs: f64,
    /// De nye aksjene, i samme rekkefølge som aksjonærene.
    pub nye_aksjer: Vec<i64>,
}

impl Kapitalforhoyelse {
    pub fn antall_nye(&self) -> i64 {
        self.nye_aksjer.iter().sum()
    }
}

/// Aksjonærregisteroppgaven (RF-1086). Tallene i regnskapet leses ikke.
#[derive(Debug, Clone, Default)]
pub struct Aksjonaerregisteroppgave {
    pub selskap: Selskap,
    pub regnskapsaar: i32,
    pub aksjonaerer: Vec<Aksjonaer>,
    /// Utbyttene generalforsamlingen vedtok i året, ett element per vedtak.
    pub utdelinger: Vec<Utdeling>,
    /// Kapitalforhøyelsen som ble registrert i året, når det var en.
    pub kapitalforhoyelse: Option<Kapitalforhoyelse>,
    /// Innbetalt overkurs som ble betalt tilbake i året, når noe ble det.
    pub overkurs_tilbakebetalt: Option<OverkursTilbakebetalt>,
}

impl Aksjonaerregisteroppgave {
    pub fn totalt_antall_aksjer(&self) -> i64 {
        self.aksjonaerer.iter().map(|a| a.antall_aksjer).sum()
    }

    /// Aksjene hver aksjonær hadde ved inngangen til året: de de har 31.12 uten de nye.
    pub fn aksjer_ved_inngangen(&self) -> Vec<i64> {
        let nye = self.kapitalforhoyelse.as_ref().map(|k| k.nye_aksjer.as_slice()).unwrap_or_default();
        self.aksjonaerer.iter().enumerate().map(|(i, a)| a.antall_aksjer - nye.get(i).copied().unwrap_or(0)).collect()
    }

    /// Aksjene hver aksjonær hadde den dagen. De nye aksjene teller fra dagen forhøyelsen
    /// ble registrert (aksjeloven § 10-11). Uten dato: aksjene 31.12.
    pub fn aksjer_ved(&self, dato: Option<NaiveDate>) -> Vec<i64> {
        match (&self.kapitalforhoyelse, dato) {
            (Some(k), Some(d)) if d < k.registrert => self.aksjer_ved_inngangen(),
            _ => self.aksjonaerer.iter().map(|a| a.antall_aksjer).collect(),
        }
    }
}

/// Kategoriene en post i næringsspesifikasjonen kan høre til, i skjemaets rekkefølge.
pub const NAERINGSKATEGORIER: [&str; 12] = ["salgsinntekt", "annenDriftsinntekt", "loennskostnad", "annenDriftskostnad", "finansinntekt", "finanskostnad", "skattekostnad", "balanseverdiForAnleggsmiddel", "balanseverdiForOmloepsmiddel", "egenkapital", "langsiktigGjeld", "kortsiktigGjeld"];

/// Kategoriene som er balanseposter. Der kan beløpet ikke være negativt.
const BALANSEKATEGORIER: [&str; 5] = ["balanseverdiForAnleggsmiddel", "balanseverdiForOmloepsmiddel", "egenkapital", "langsiktigGjeld", "kortsiktigGjeld"];

/// Én post i næringsspesifikasjonen: beløpet som rapporteres på en kode i Skatteetatens
/// grupperingskodeliste.
#[derive(Debug, Clone, PartialEq)]
pub struct NaeringsPost {
    pub kategori: String,
    pub kode: String,
    pub beloep: f64,
}

/// Valgene i `skattemelding`-seksjonen.
#[derive(Debug, Clone, PartialEq)]
pub struct SkattemeldingKonfig {
    /// Fremførbart underskudd fra tidligere år.
    pub underskudd_til_fremfoering: f64,
    /// Fritaksmetoden (sktl. § 2-38) for utbytte og gevinst eller tap på aksjer.
    pub anvend_fritaksmetoden: bool,
    /// Eierandel i selskapet som deler ut utbytte, i prosent.
    pub eierandel_for_fritaksmetoden: f64,
    /// Den delen av utbyttet fra datterselskap og tilknyttet selskap som får 3 %-sjablonen, når
    /// året også har utbytte som er helt fritatt (eierandel over 90 %). `None` ellers: da
    /// avgjør eierandelen for hele linja.
    pub utbytte_med_sjablon_fra_datterselskap: Option<f64>,
    /// Den delen av andre driftskostnader som ikke gir fradrag i skattepliktig inntekt:
    /// tvangsmulkt, forsinkelsesgebyr, tilleggsskatt, bøter og gaver.
    pub kostnader_uten_fradrag: f64,
    /// Den delen av rentekostnadene som er renter på skatt, og ikke gir fradrag i skattepliktig
    /// inntekt (skatteloven § 6-40 femte ledd): rentetillegg på restskatt og renter ved endring.
    pub rentekostnad_paa_skatt: f64,
    /// Den delen av andre finansinntekter som er renter på skatt Skatteetaten har betalt
    /// tilbake etter skatteoppgjøret, og ikke er skattepliktig inntekt (skatteloven § 5-60).
    pub renteinntekt_paa_skatt: f64,
    pub boersnotert: bool,
    /// Formuesverdi av aksjene selskapet eier (RF-1088S post 209). 0 når selskapet ikke
    /// eier aksjer, `None` når den ikke er oppgitt.
    pub formuesverdi_aksjer: Option<f64>,
    /// Markedsverdien 31.12 av de børsnoterte aksjene selskapet eier. `None` når den ikke er
    /// oppgitt: da kan formuen bak aksjene ikke regnes ut for et selskap som eier slike.
    pub markedsverdi_boersnoterte_aksjer: Option<f64>,
    /// Den delen av avsatt utbytte som er foreslått for året, og ikke vedtatt per 31.12.
    pub foreslaatt_utbytte: f64,
    /// Den delen av avsatt utbytte som er vedtatt før året, med betalingsdag etter 31.12.
    pub utbytte_ikke_forfalt: f64,
    /// Lånet fra aksjonær per 31.12, enten det er lang- eller kortsiktig, når selskapet hadde
    /// et slikt lån i løpet av året. 0 når det er betalt tilbake, `None` uten lån.
    pub laan_fra_aksjonaer: Option<f64>,
    /// Lånet fra et selskap i samme konsern per 31.12, enten det er lang- eller kortsiktig.
    /// `None` når selskapet ikke skylder et konsernselskap penger.
    pub gjeld_til_foretak_i_samme_konsern: Option<f64>,
    /// Alle aksjonærene er personer: ingen av dem står med org_nummer. Gjeld til personlige
    /// eiere har egne koder i næringsspesifikasjonen.
    pub eiere_er_personer: bool,
    /// Det øverste morselskapet ved utgangen av året før, og ved utgangen av året. `None` når
    /// selskapet ikke har noe morselskap.
    pub morselskap_forrige_aar: Option<Foretak>,
    pub morselskap: Option<Foretak>,
    /// Opplysningene om rentene i konsernet (skatteloven § 6-41). `None` når selskapet ikke
    /// var i konsern ved inngangen til året.
    pub rentebegrensning: Option<Rentebegrensning>,
    /// Overstyrer den beregnede netto formuesverdien bak aksjene.
    pub samlet_verdi_bak_aksjene: Option<f64>,
    /// Valgfri, komplett kodefordeling for næringsspesifikasjonen.
    pub naeringsspesifikasjonsposter: Vec<NaeringsPost>,
}

/// Et norsk foretak skattemeldingen viser til. Organisasjonsnummeret er uten mellomrom, og
/// tomt når det ikke er kjent.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Foretak {
    pub navn: String,
    pub org_nummer: String,
}

/// Hvem som gir oversikten over netto rentekostnader i den norske delen av konsernet.
#[derive(Debug, Clone, PartialEq)]
pub enum Renteoversikt {
    /// Et annet selskap i konsernet gir den, og skattemeldingen viser til det.
    Annet(Foretak),
    /// Selskapet gir den selv: de andre selskapene, med netto rentekostnader i kroner. Netto
    /// renteinntekter er negative. Selskapets eget tall følger av resultatet.
    Selv(Vec<(Foretak, f64)>),
}

/// Renter til og fra ett selskap i samme konsern.
#[derive(Debug, Clone, PartialEq)]
pub struct Konsernrente {
    pub foretak: Foretak,
    pub rentekostnad: f64,
    pub renteinntekt: f64,
}

/// Det skattemeldingen skal ha om rentene når selskapet er i konsern, og netto rentekostnader
/// i den norske delen av konsernet er 25 millioner kroner eller lavere.
#[derive(Debug, Clone, PartialEq)]
pub struct Rentebegrensning {
    pub oversikt: Renteoversikt,
    pub konsernrenter: Vec<Konsernrente>,
}

impl Default for SkattemeldingKonfig {
    fn default() -> Self {
        SkattemeldingKonfig { underskudd_til_fremfoering: 0.0, anvend_fritaksmetoden: true, eierandel_for_fritaksmetoden: 100.0, utbytte_med_sjablon_fra_datterselskap: None, kostnader_uten_fradrag: 0.0, rentekostnad_paa_skatt: 0.0, renteinntekt_paa_skatt: 0.0, boersnotert: false, formuesverdi_aksjer: None, markedsverdi_boersnoterte_aksjer: None, foreslaatt_utbytte: 0.0, utbytte_ikke_forfalt: 0.0, laan_fra_aksjonaer: None, gjeld_til_foretak_i_samme_konsern: None, eiere_er_personer: true, morselskap_forrige_aar: None, morselskap: None, rentebegrensning: None, samlet_verdi_bak_aksjene: None, naeringsspesifikasjonsposter: Vec::new() }
    }
}

// --- YAML ----------------------------------------------------------------------

static MANGLER: Yaml = Yaml::BadValue;

fn hent<'a>(seksjon: &'a Yaml, nokkel: &str) -> &'a Yaml {
    seksjon.as_hash().and_then(|h| h.get(&Yaml::String(nokkel.to_string()))).unwrap_or(&MANGLER)
}

fn er_tom(y: &Yaml) -> bool {
    match y {
        Yaml::Null | Yaml::BadValue => true,
        Yaml::String(s) => s.trim().is_empty(),
        _ => false,
    }
}

/// Verdien slik brukeren skrev den, til feilmeldinger.
fn vist(y: &Yaml) -> String {
    match y {
        Yaml::String(s) | Yaml::Real(s) => s.clone(),
        Yaml::Integer(i) => i.to_string(),
        Yaml::Boolean(b) => b.to_string(),
        _ => tr!("noe som ikke er en verdi"),
    }
}

fn tekst(y: &Yaml) -> String {
    if matches!(y, Yaml::Null | Yaml::BadValue) { String::new() } else { vist(y) }
}

fn som_tall(y: &Yaml) -> Option<f64> {
    match y {
        Yaml::Integer(i) => Some(*i as f64),
        Yaml::Real(s) | Yaml::String(s) => s.trim().parse::<f64>().ok().filter(|v| v.is_finite()),
        _ => None,
    }
}

/// Valgfritt tallfelt. Tomt er 0.
fn tall(y: &Yaml, felt: &str) -> Result<f64, KonfigFeil> {
    if er_tom(y) {
        return Ok(0.0);
    }
    som_tall(y).ok_or(()).or_else(|()| feil(tr!("{felt} må være et tall (fikk «{verdi}»).", felt, verdi = vist(y)), felt))
}

/// Merket for et tall eieren ikke har ennå (`skattemelding.formuesverdi_aksjer`).
pub const VENTER_PAA_TALL: &str = "mangler";

fn valgfritt_tall(y: &Yaml, felt: &str) -> Result<Option<f64>, KonfigFeil> {
    if er_tom(y) { Ok(None) } else { tall(y, felt).map(Some) }
}

fn heltall(y: &Yaml, felt: &str) -> Result<i64, KonfigFeil> {
    if er_tom(y) {
        return Ok(0);
    }
    som_tall(y).filter(|v| v.fract() == 0.0).map(|v| v as i64).ok_or(()).or_else(|()| feil(tr!("{felt} må være et heltall (fikk «{verdi}»).", felt, verdi = vist(y)), felt))
}

fn paakrevd_tall(y: &Yaml, felt: &str, etikett: &str, hvor: &str, hel: bool) -> Result<f64, KonfigFeil> {
    if er_tom(y) {
        return feil(tr!("{etikett} mangler {hvor}.", etikett, hvor), felt);
    }
    som_tall(y).filter(|v| !hel || v.fract() == 0.0).ok_or(()).or_else(|()| feil(tr!("{etikett} må være et tall (fikk «{verdi}»).", etikett, verdi = vist(y)), felt))
}

/// Regnskapsåret i configen. Egne tekster, så ordet ikke deles med andre steder i appen.
fn regnskapsaar_fra(y: &Yaml) -> Result<i32, KonfigFeil> {
    if er_tom(y) {
        return feil(tr!("Regnskapsår mangler i configen."), "regnskapsaar");
    }
    som_tall(y).filter(|v| v.fract() == 0.0).map(|v| v as i32).ok_or(()).or_else(|()| feil(tr!("Regnskapsår må være et tall (fikk «{verdi}»).", verdi = vist(y)), "regnskapsaar"))
}

fn dato(y: &Yaml, felt: &str) -> Result<Option<NaiveDate>, KonfigFeil> {
    if er_tom(y) {
        return Ok(None);
    }
    let t = vist(y);
    let d = t.trim().split('T').next().unwrap_or("");
    let gyldig = d.len() == 10 && d.as_bytes()[4] == b'-' && d.as_bytes()[7] == b'-';
    match NaiveDate::parse_from_str(d, "%Y-%m-%d") {
        Ok(v) if gyldig => Ok(Some(v)),
        _ => feil(tr!("«{verdi}» er ikke en gyldig dato. Bruk formatet ÅÅÅÅ-MM-DD.", verdi = t), felt),
    }
}

/// En påkrevd seksjon med undernøkler.
fn seksjon<'a>(rot: &'a Yaml, navn: &str) -> Result<&'a Yaml, KonfigFeil> {
    let v = hent(rot, navn);
    if matches!(v, Yaml::Null | Yaml::BadValue) {
        let navn_tekst = match navn {
            "selskap" => tr!("Selskapsopplysningene"),
            "resultatregnskap" => tr!("Resultatregnskapet"),
            "balanse" => tr!("Balansen"),
            "regnskapsaar" => tr!("Regnskapsåret"),
            "aksjonaerer" => tr!("Aksjonærene"),
            _ => tr!("Seksjonen «{navn}»", navn),
        };
        return feil(tr!("{seksjon} mangler i configen.", seksjon = navn_tekst), navn);
    }
    if v.as_hash().is_none() {
        return feil(ikke_seksjon(navn), navn);
    }
    Ok(v)
}

fn ikke_seksjon(navn: &str) -> String {
    tr!("{navn} i configen må være en seksjon med undernøkler.", navn)
}

/// Et felt som må finnes i configen (verdien kan være tom).
fn maa_finnes<'a>(s: &'a Yaml, nokkel: &str, felt: &str) -> Result<&'a Yaml, KonfigFeil> {
    match s.as_hash().and_then(|h| h.get(&Yaml::String(nokkel.to_string()))) {
        Some(v) => Ok(v),
        None => feil(tr!("Feltet «{felt}» mangler i configen.", felt), felt),
    }
}

pub fn les_raa(yaml: &str) -> Result<Yaml, KonfigFeil> {
    let mut dok = crate::yaml::last(yaml).map_err(|e| KonfigFeil { melding: tr!("config.yaml er ikke gyldig YAML: {feil}", feil = e), felt: String::new() })?;
    let rot = if dok.is_empty() { Yaml::Hash(Default::default()) } else { dok.remove(0) };
    match rot {
        Yaml::Null => Ok(Yaml::Hash(Default::default())),
        Yaml::Hash(_) => Ok(rot),
        _ => feil(tr!("config.yaml inneholder ikke en config (forventet nøkler som selskap og regnskapsaar)."), ""),
    }
}

pub fn les_selskap(rot: &Yaml) -> Result<Selskap, KonfigFeil> {
    let s = seksjon(rot, "selskap")?;
    Ok(Selskap {
        navn: tekst(maa_finnes(s, "navn", "selskap.navn")?),
        org_nummer: tekst(maa_finnes(s, "org_nummer", "selskap.org_nummer")?).trim().to_string(),
        daglig_leder: tekst(hent(s, "daglig_leder")),
        styreleder: tekst(hent(s, "styreleder")),
        forretningsadresse: tekst(maa_finnes(s, "forretningsadresse", "selskap.forretningsadresse")?),
        stiftelsesaar: paakrevd_tall(hent(s, "stiftelsesaar"), "selskap.stiftelsesaar", &tr!("Stiftelsesår"), &tr!("i selskapsopplysningene"), true)? as i32,
        aksjekapital: paakrevd_tall(hent(s, "aksjekapital"), "selskap.aksjekapital", &tr!("Aksjekapital"), &tr!("i selskapsopplysningene"), false)?,
        kontakt_epost: tekst(hent(s, "kontakt_epost")),
        stiftelsesdato: dato(hent(s, "stiftelsesdato"), "selskap.stiftelsesdato")?,
        tinginnskudd_ved_stiftelse: tall(hent(s, "tinginnskudd_ved_stiftelse"), "selskap.tinginnskudd_ved_stiftelse")?,
        innbetalt_overkurs: tall(hent(s, "innbetalt_overkurs"), "selskap.innbetalt_overkurs")?,
        innbetalt_aksjekapital: valgfritt_tall(hent(s, "innbetalt_aksjekapital"), "selskap.innbetalt_aksjekapital")?,
    })
}

fn les_resultat(r: &Yaml, felt: &str) -> Result<Resultatregnskap, KonfigFeil> {
    let t = |sti: &str, nokkel: &str| tall(hent(hent(r, sti), nokkel), &format!("{felt}.{sti}.{nokkel}"));
    Ok(Resultatregnskap {
        salgsinntekter: t("driftsinntekter", "salgsinntekter")?,
        andre_driftsinntekter: t("driftsinntekter", "andre_driftsinntekter")?,
        loennskostnader: t("driftskostnader", "loennskostnader")?,
        avskrivninger: t("driftskostnader", "avskrivninger")?,
        andre_driftskostnader: t("driftskostnader", "andre_driftskostnader")?,
        utbytte_fra_datterselskap: t("finansposter", "utbytte_fra_datterselskap")?,
        utbytte_fra_andre_aksjer: t("finansposter", "utbytte_fra_andre_aksjer")?,
        renteinntekt_fra_foretak_i_samme_konsern: t("finansposter", "renteinntekt_fra_foretak_i_samme_konsern")?,
        andre_finansinntekter: t("finansposter", "andre_finansinntekter")?,
        gevinst_ved_realisasjon_av_aksjer: t("finansposter", "gevinst_ved_realisasjon_av_aksjer")?,
        reversering_av_nedskrivning: t("finansposter", "reversering_av_nedskrivning")?,
        rentekostnad_til_foretak_i_samme_konsern: t("finansposter", "rentekostnad_til_foretak_i_samme_konsern")?,
        rentekostnader: t("finansposter", "rentekostnader")?,
        andre_finanskostnader: t("finansposter", "andre_finanskostnader")?,
        tap_ved_realisasjon_av_aksjer: t("finansposter", "tap_ved_realisasjon_av_aksjer")?,
        nedskrivning_av_finansielle_eiendeler: t("finansposter", "nedskrivning_av_finansielle_eiendeler")?,
        skattekostnad: tall(hent(r, "skattekostnad"), &format!("{felt}.skattekostnad"))?,
        endring_utsatt_skattefordel: tall(hent(r, "endring_utsatt_skattefordel"), &format!("{felt}.endring_utsatt_skattefordel"))?,
        for_lite_avsatt_skatt: tall(hent(r, "for_lite_avsatt_skatt"), &format!("{felt}.for_lite_avsatt_skatt"))?,
    })
}

fn les_balanse(b: &Yaml, felt: &str) -> Result<Balanse, KonfigFeil> {
    let t = |sti: &str, nokkel: &str| {
        let seksjon = sti.split('.').fold(b, hent);
        tall(hent(seksjon, nokkel), &format!("{felt}.{sti}.{nokkel}"))
    };
    let (am, om) = ("eiendeler.anleggsmidler", "eiendeler.omloepmidler");
    let (ek, lg, kg) = ("egenkapital_og_gjeld.egenkapital", "egenkapital_og_gjeld.langsiktig_gjeld", "egenkapital_og_gjeld.kortsiktig_gjeld");
    Ok(Balanse {
        utsatt_skattefordel: t(am, "utsatt_skattefordel")?,
        aksjer_i_datterselskap: t(am, "aksjer_i_datterselskap")?,
        investeringer_i_tilknyttet_selskap: t(am, "investeringer_i_tilknyttet_selskap")?,
        andre_aksjer: t(am, "andre_aksjer")?,
        laan_til_foretak_i_samme_konsern: t(am, "laan_til_foretak_i_samme_konsern")?,
        laan_til_tilknyttet_selskap: t(am, "laan_til_tilknyttet_selskap")?,
        langsiktige_fordringer: t(am, "langsiktige_fordringer")?,
        kortsiktige_fordringer: t(om, "kortsiktige_fordringer")?,
        markedsbaserte_aksjer: t(om, "markedsbaserte_aksjer")?,
        bankinnskudd: t(om, "bankinnskudd")?,
        innskudd_hos_megler: t(om, "innskudd_hos_megler")?,
        aksjekapital: t(ek, "aksjekapital")?,
        overkursfond: t(ek, "overkursfond")?,
        annen_egenkapital: t(ek, "annen_egenkapital")?,
        laan_fra_aksjonaer: t(lg, "laan_fra_aksjonaer")?,
        andre_langsiktige_laan: t(lg, "andre_langsiktige_laan")?,
        gjeld_til_kredittinstitusjoner: t(lg, "gjeld_til_kredittinstitusjoner")?,
        leverandoergjeld: t(kg, "leverandoergjeld")?,
        betalbar_skatt: t(kg, "betalbar_skatt")?,
        skyldige_offentlige_avgifter: t(kg, "skyldige_offentlige_avgifter")?,
        avsatt_utbytte: t(kg, "avsatt_utbytte")?,
        paaloepte_renter: t(kg, "paaloepte_renter")?,
        annen_kortsiktig_gjeld: t(kg, "annen_kortsiktig_gjeld")?,
    })
}

/// Årsregnskapet (også grunnlaget for skattemeldingen) fra `config.yaml`.
pub fn les_aarsregnskap(yaml: &str) -> Result<Aarsregnskap, KonfigFeil> {
    aarsregnskap_fra(&les_raa(yaml)?)
}

fn aarsregnskap_fra(rot: &Yaml) -> Result<Aarsregnskap, KonfigFeil> {
    let selskap = les_selskap(rot)?;
    let resultat = les_resultat(seksjon(rot, "resultatregnskap")?, "resultatregnskap")?;
    let balanse = les_balanse(seksjon(rot, "balanse")?, "balanse")?;
    let fa = hent(rot, "foregaaende_aar");
    // Seksjoner som mangler gir tomme modeller (første regnskapsår).
    let fjor_resultat = les_resultat(hent(fa, "resultatregnskap"), "foregaaende_aar.resultatregnskap")?;
    let fjor_balanse = les_balanse(hent(fa, "balanse"), "foregaaende_aar.balanse")?;
    let regnskapsaar = regnskapsaar_fra(hent(rot, "regnskapsaar"))?;
    let (utbytte_foreslaatt, utbytte_uten_avsetning, utbytte_vedtatt) = match hent(rot, "utbytte_vedtak") {
        Yaml::BadValue => {
            // En config fra før Ekorn førte hvert vedtak for seg har bare det som ble utbetalt.
            // Da er det som går ut over fjorårets avsetning, vedtatt i året.
            let utbetalt: f64 = utbetalt_per_aksjonaer(rot)?.iter().sum();
            (balanse.avsatt_utbytte, (utbetalt.max(0.0) - fjor_balanse.avsatt_utbytte.max(0.0)).max(0.0), 0.0)
        }
        _ => {
            let mut vedtatt = 0.0;
            for u in les_utdelinger(rot, None)? {
                vedtatt += u.sum();
            }
            (tall(hent(skatteseksjon(rot)?, "foreslaatt_utbytte"), "skattemelding.foreslaatt_utbytte")?, tall(hent(rot, "utbytte_uten_avsetning"), "utbytte_uten_avsetning")?, vedtatt)
        }
    };
    let noter = hent(rot, "noter");
    if !matches!(noter, Yaml::Null | Yaml::BadValue | Yaml::Hash(_)) {
        return feil(ikke_seksjon("noter"), "noter");
    }
    let r = Aarsregnskap {
        selskap,
        regnskapsaar,
        resultat,
        balanse,
        fjor_resultat,
        fjor_balanse,
        utbytte_foreslaatt,
        utbytte_uten_avsetning,
        utbytte_vedtatt,
        regnskapsstart: dato(hent(rot, "regnskapsstart"), "regnskapsstart")?,
        regnskapsslutt: dato(hent(rot, "regnskapsslutt"), "regnskapsslutt")?,
        antall_ansatte: heltall(hent(noter, "antall_ansatte"), "noter.antall_ansatte")?,
        innskutt_ved_kapitalforhoyelse: les_kapitalforhoyelse(rot)?.map_or(0.0, |k| k.aksjekapital + k.overkurs),
        overkurs_tilbakebetalt: les_overkurs_tilbakebetalt(rot)?.map_or(0.0, |t| t.belop),
        gjeldsnote: les_gjeldsnote(rot)?,
    };
    if NaiveDate::from_ymd_opt(r.regnskapsaar, 1, 1).is_none() || !(1000..=9999).contains(&r.periode_slutt().year()) {
        return feil(tr!("Regnskapsår må være et tall (fikk «{verdi}»).", verdi = r.regnskapsaar), "regnskapsaar");
    }
    Ok(r)
}

/// Fødselsnummeret som tekst. YAML leser et tall uten anførselstegn som heltall og mister
/// en ledende null, så et tisifret heltall får nullen tilbake.
fn fodselsnummer(y: &Yaml) -> String {
    match y {
        Yaml::Integer(i) if (1_000_000_000..10_000_000_000).contains(i) => format!("0{i}"),
        _ => tekst(y),
    }
}

fn les_aksjonaerer(rot: &Yaml) -> Result<Vec<Aksjonaer>, KonfigFeil> {
    let liste = match hent(rot, "aksjonaerer") {
        Yaml::Array(l) => l.as_slice(),
        y if er_tom(y) => &[],
        Yaml::Hash(h) if h.is_empty() => &[],
        _ => return feil(tr!("aksjonaerer i configen må være en liste."), "aksjonaerer"),
    };
    let mut ut = Vec::new();
    for (i, a) in liste.iter().enumerate() {
        let felt = format!("aksjonaerer[{}]", i + 1);
        if a.as_hash().is_none() {
            return feil(tr!("Aksjonær {nr} i configen må ha undernøkler (navn, fodselsnummer, antall_aksjer).", nr = i + 1), &felt);
        }
        ut.push(Aksjonaer {
            navn: tekst(hent(a, "navn")),
            fodselsnummer: fodselsnummer(hent(a, "fodselsnummer")),
            antall_aksjer: heltall(hent(a, "antall_aksjer"), &format!("{felt}.antall_aksjer"))?,
            aksjeklasse: tekst(maa_finnes(a, "aksjeklasse", &format!("{felt}.aksjeklasse"))?),
            innbetalt_kapital_per_aksje: tall(hent(a, "innbetalt_kapital_per_aksje"), &format!("{felt}.innbetalt_kapital_per_aksje"))?,
        });
    }
    Ok(ut)
}

/// Det hver aksjonær har fått utbetalt, i en config uten `utbytte_vedtak`.
fn utbetalt_per_aksjonaer(rot: &Yaml) -> Result<Vec<f64>, KonfigFeil> {
    let aksjonaerer = hent(rot, "aksjonaerer").as_vec().into_iter().flatten().enumerate();
    aksjonaerer.filter(|(_, a)| a.as_hash().is_some()).map(|(i, a)| tall(hent(a, "utbytte_utbetalt"), &format!("aksjonaerer[{}].utbytte_utbetalt", i + 1))).collect()
}

/// Utdelingene i `utbytte_vedtak`. Med `aksjonaerer` skal hvert vedtak ha én del per aksjonær,
/// og delene skal summere til beløpet.
fn les_utdelinger(rot: &Yaml, aksjonaerer: Option<usize>) -> Result<Vec<Utdeling>, KonfigFeil> {
    let liste = match hent(rot, "utbytte_vedtak") {
        Yaml::Array(l) => l,
        Yaml::BadValue => {
            let per_aksjonaer = utbetalt_per_aksjonaer(rot)?;
            let dato = dato(hent(rot, "utbytte_vedtaksdato"), "utbytte_vedtaksdato")?;
            return Ok(if per_aksjonaer.iter().all(|b| *b == 0.0) { Vec::new() } else { vec![Utdeling { dato, per_aksjonaer }] });
        }
        _ => return feil(tr!("utbytte_vedtak i configen må være en liste."), "utbytte_vedtak"),
    };
    let mut ut = Vec::new();
    for (i, v) in liste.iter().enumerate() {
        let felt = format!("utbytte_vedtak[{}]", i + 1);
        let deler = hent(v, "per_aksjonaer").as_vec().map(Vec::as_slice).unwrap_or_default();
        let per_aksjonaer = deler.iter().map(|d| tall(d, &format!("{felt}.per_aksjonaer"))).collect::<Result<Vec<_>, _>>()?;
        let u = Utdeling { dato: dato(hent(v, "vedtaksdato"), &format!("{felt}.vedtaksdato"))?, per_aksjonaer };
        let belop = tall(hent(v, "belop"), &format!("{felt}.belop"))?;
        if (u.sum() - belop).abs() > 0.005 || aksjonaerer.is_some_and(|n| n != u.per_aksjonaer.len()) {
            return feil(tr!("Utbyttevedtak {nr} i configen må ha én del per aksjonær, og delene må summere til beløpet.", nr = i + 1), &felt);
        }
        ut.push(u);
    }
    Ok(ut)
}

/// Året configen gjelder.
pub fn les_regnskapsaar(yaml: &str) -> Result<i32, KonfigFeil> {
    regnskapsaar_fra(hent(&les_raa(yaml)?, "regnskapsaar"))
}

/// Aksjonærregisteroppgaven fra `config.yaml`.
pub fn les_aksjonaerregisteroppgave(yaml: &str) -> Result<Aksjonaerregisteroppgave, KonfigFeil> {
    let rot = les_raa(yaml)?;
    let selskap = les_selskap(&rot)?;
    let regnskapsaar = regnskapsaar_fra(hent(&rot, "regnskapsaar"))?;
    let aksjonaerer = les_aksjonaerer(&rot)?;
    let utdelinger = les_utdelinger(&rot, Some(aksjonaerer.len()))?;
    let kapitalforhoyelse = les_kapitalforhoyelse(&rot)?;
    let overkurs_tilbakebetalt = les_overkurs_tilbakebetalt(&rot)?;
    Ok(Aksjonaerregisteroppgave { selskap, regnskapsaar, aksjonaerer, utdelinger, kapitalforhoyelse, overkurs_tilbakebetalt })
}

/// Noten om lånet i banken i `gjeldsnote`, når configen har en.
fn les_gjeldsnote(rot: &Yaml) -> Result<Option<Gjeldsnote>, KonfigFeil> {
    let n = hent(rot, "gjeldsnote");
    if er_tom(n) {
        return Ok(None);
    }
    if n.as_hash().is_none() {
        return feil(ikke_seksjon("gjeldsnote"), "gjeldsnote");
    }
    let t = |nokkel: &str| tall(hent(n, nokkel), &format!("gjeldsnote.{nokkel}"));
    Ok(Some(Gjeldsnote { forfaller_etter_fem_aar: t("forfaller_etter_fem_aar")?, sikret_med_pant: t("sikret_med_pant")?, pantsatte_eiendeler: t("pantsatte_eiendeler")? }))
}

/// Tilbakebetalingen i `overkurs_tilbakebetalt`, når configen har en.
fn les_overkurs_tilbakebetalt(rot: &Yaml) -> Result<Option<OverkursTilbakebetalt>, KonfigFeil> {
    let t = hent(rot, "overkurs_tilbakebetalt");
    if er_tom(t) {
        return Ok(None);
    }
    if t.as_hash().is_none() {
        return feil(ikke_seksjon("overkurs_tilbakebetalt"), "overkurs_tilbakebetalt");
    }
    let Some(betalt) = dato(hent(t, "betalt"), "overkurs_tilbakebetalt.betalt")? else {
        return feil(tr!("overkurs_tilbakebetalt i configen mangler betalt: dagen pengene gikk ut av kontoen."), "overkurs_tilbakebetalt.betalt");
    };
    let Some(deler) = hent(t, "per_aksjonaer").as_vec() else {
        return feil(tr!("overkurs_tilbakebetalt.per_aksjonaer i configen må være en liste med ett beløp per aksjonær."), "overkurs_tilbakebetalt.per_aksjonaer");
    };
    let per_aksjonaer = deler.iter().map(|d| tall(d, "overkurs_tilbakebetalt.per_aksjonaer")).collect::<Result<Vec<_>, _>>()?;
    Ok(Some(OverkursTilbakebetalt { betalt, belop: tall(hent(t, "belop"), "overkurs_tilbakebetalt.belop")?, per_aksjonaer }))
}

/// Kapitalforhøyelsen i `kapitalforhoyelse`, når configen har en.
fn les_kapitalforhoyelse(rot: &Yaml) -> Result<Option<Kapitalforhoyelse>, KonfigFeil> {
    let k = hent(rot, "kapitalforhoyelse");
    if er_tom(k) {
        return Ok(None);
    }
    if k.as_hash().is_none() {
        return feil(ikke_seksjon("kapitalforhoyelse"), "kapitalforhoyelse");
    }
    let Some(registrert) = dato(hent(k, "registrert"), "kapitalforhoyelse.registrert")? else {
        return feil(tr!("kapitalforhoyelse i configen mangler registrert: datoen forhøyelsen ble registrert i Foretaksregisteret."), "kapitalforhoyelse.registrert");
    };
    let Some(nye) = hent(k, "nye_aksjer").as_vec() else {
        return feil(tr!("kapitalforhoyelse.nye_aksjer i configen må være en liste med ett tall per aksjonær."), "kapitalforhoyelse.nye_aksjer");
    };
    let nye_aksjer = nye.iter().map(|n| heltall(n, "kapitalforhoyelse.nye_aksjer")).collect::<Result<Vec<_>, _>>()?;
    Ok(Some(Kapitalforhoyelse { registrert, aksjekapital: tall(hent(k, "aksjekapital"), "kapitalforhoyelse.aksjekapital")?, overkurs: tall(hent(k, "overkurs"), "kapitalforhoyelse.overkurs")?, nye_aksjer }))
}

// --- Skattemeldingen -----------------------------------------------------------

fn enkel<T>(melding: String) -> Result<T, KonfigFeil> {
    feil(melding, "")
}

const EIERANDEL_FELT: &str = "skattemelding.eierandel_for_fritaksmetoden";

/// Eierandelen for fritaksmetoden i prosent. Tom er 100 %. Desimaler tillates, med komma
/// eller punktum, fordi grensen for fullt fritak er mer enn 90 %.
fn eierandel(y: &Yaml) -> Result<f64, KonfigFeil> {
    let etikett = tr!("Eierandel for fritaksmetoden");
    if er_tom(y) {
        return Ok(100.0);
    }
    let tall = match y {
        Yaml::Integer(i) => Some(*i as f64),
        Yaml::Real(s) => s.trim().parse::<f64>().ok(),
        Yaml::String(s) => s.replace(['\u{a0}', ' '], "").replace(',', ".").trim().parse::<f64>().ok(),
        _ => None,
    };
    let Some(tall) = tall else {
        return feil(tr!("{etikett} må være et tall (fikk «{verdi}»).", etikett, verdi = vist(y)), EIERANDEL_FELT);
    };
    if !(0.0..=100.0).contains(&tall) {
        return feil(tr!("{etikett} må være mellom 0 og 100 % (fikk «{verdi}»).", etikett, verdi = vist(y)), EIERANDEL_FELT);
    }
    Ok(tall)
}

/// Et ja/nei-felt. Mangler det, gjelder standardvalget. Alt annet enn true og false (og
/// YAML 1.1 sine yes/no/on/off) stopper, så et valg aldri blir gjettet.
fn boolsk(seksjon: &Yaml, nokkel: &str, standard: bool, felt: &str) -> Result<bool, KonfigFeil> {
    let Some(y) = seksjon.as_hash().and_then(|h| h.get(&Yaml::String(nokkel.to_string()))) else { return Ok(standard) };
    let lest = match y {
        Yaml::Boolean(b) => Some(*b),
        Yaml::String(s) => match s.as_str() {
            "yes" | "Yes" | "YES" | "true" | "True" | "TRUE" | "on" | "On" | "ON" => Some(true),
            "no" | "No" | "NO" | "false" | "False" | "FALSE" | "off" | "Off" | "OFF" => Some(false),
            _ => None,
        },
        _ => None,
    };
    lest.ok_or(()).or_else(|()| {
        let fikk = if er_tom(y) { tr!("ingenting") } else { format!("«{}»", vist(y)) };
        feil(tr!("{felt} må være true eller false (fikk {fikk}).", felt, fikk), felt)
    })
}

fn les_naeringsposter(rot: &Yaml) -> Result<Vec<NaeringsPost>, KonfigFeil> {
    let poster = match hent(hent(rot, "naeringsspesifikasjon"), "poster") {
        Yaml::Array(l) => l.as_slice(),
        y if er_tom(y) => &[],
        _ => return enkel(tr!("naeringsspesifikasjon.poster må være en liste.")),
    };
    let mut ut: Vec<NaeringsPost> = Vec::new();
    for (i, post) in poster.iter().enumerate() {
        let nummer = i + 1;
        if post.as_hash().is_none() {
            return enkel(tr!("Næringsspesifikasjonspost {nummer} må være et objekt.", nummer));
        }
        let kategori = tekst(hent(post, "kategori")).trim().to_string();
        let kode = tekst(hent(post, "kode")).trim().to_string();
        if !NAERINGSKATEGORIER.contains(&kategori.as_str()) {
            return enkel(tr!("Næringsspesifikasjonspost {nummer} har ukjent kategori «{kategori}».", nummer, kategori));
        }
        if kode.len() != 4 || !kode.bytes().all(|b| b.is_ascii_digit()) {
            return enkel(tr!("Næringsspesifikasjonspost {nummer} må ha en firesifret kode.", nummer));
        }
        let beloep = match hent(post, "beloep") {
            Yaml::Integer(i) => Some(*i as f64),
            Yaml::Real(s) | Yaml::String(s) => s.trim().parse::<f64>().ok(),
            _ => None,
        };
        let Some(beloep) = beloep else {
            return enkel(tr!("Næringsspesifikasjonspost {nummer} må ha et numerisk beløp.", nummer));
        };
        if !beloep.is_finite() {
            return enkel(tr!("Næringsspesifikasjonspost {nummer} har ugyldig beløp.", nummer));
        }
        if BALANSEKATEGORIER.contains(&kategori.as_str()) && beloep < 0.0 {
            return enkel(tr!("Næringsspesifikasjonspost {nummer} må ha positivt balansebeløp.", nummer));
        }
        if ut.iter().any(|p| p.kategori == kategori && p.kode == kode) {
            return enkel(tr!("Næringsspesifikasjonen har duplikat for {kategori} kode {kode}.", kategori, kode));
        }
        ut.push(NaeringsPost { kategori, kode, beloep });
    }
    ut.sort_by(|a, b| (&a.kategori, &a.kode).cmp(&(&b.kategori, &b.kode)));
    Ok(ut)
}

fn skatteseksjon(rot: &Yaml) -> Result<&Yaml, KonfigFeil> {
    let sm = hent(rot, "skattemelding");
    if matches!(sm, Yaml::Null | Yaml::BadValue | Yaml::Hash(_)) { Ok(sm) } else { feil(ikke_seksjon("skattemelding"), "skattemelding") }
}

/// Navnet og organisasjonsnummeret under en nøkkel. `None` når nøkkelen mangler.
fn les_foretak(y: &Yaml, felt: &str) -> Result<Option<Foretak>, KonfigFeil> {
    if er_tom(y) {
        return Ok(None);
    }
    let navn = tekst(hent(y, "navn")).trim().to_string();
    if navn.is_empty() {
        return feil(tr!("{felt} mangler navnet på selskapet.", felt), felt);
    }
    Ok(Some(Foretak { navn, org_nummer: tekst(hent(y, "org_nummer")).split_whitespace().collect() }))
}

fn les_rentebegrensning(sm: &Yaml) -> Result<Option<Rentebegrensning>, KonfigFeil> {
    const FELT: &str = "skattemelding.rentebegrensning";
    let rb = hent(sm, "rentebegrensning");
    if er_tom(rb) {
        return Ok(None);
    }
    let liste = |nokkel: &str| hent(rb, nokkel).as_vec().map(Vec::as_slice).unwrap_or_default();
    let med_nummer = |y: &Yaml| match les_foretak(y, FELT)? {
        Some(f) if crate::kjerne::orgnr_ok(&f.org_nummer) => Ok(f),
        _ => feil(tr!("{felt} må ha navnet og et gyldig organisasjonsnummer for hvert selskap.", felt = FELT), FELT),
    };
    let oversikt = match tekst(hent(rb, "oversikt")).as_str() {
        "annet" => Renteoversikt::Annet(med_nummer(rb)?),
        "selv" => {
            let mut selskaper = Vec::new();
            for s in liste("selskaper") {
                selskaper.push((med_nummer(s)?, tall(hent(s, "netto_rentekostnad"), "skattemelding.rentebegrensning.selskaper.netto_rentekostnad")?));
            }
            Renteoversikt::Selv(selskaper)
        }
        annet => return feil(tr!("{felt}.oversikt må være «annet» eller «selv» (fikk «{verdi}»).", felt = FELT, verdi = annet.to_string()), FELT),
    };
    let mut konsernrenter = Vec::new();
    for k in liste("konsernrenter") {
        let Some(foretak) = les_foretak(k, "skattemelding.rentebegrensning.konsernrenter")? else { continue };
        konsernrenter.push(Konsernrente {
            foretak,
            rentekostnad: tall(hent(k, "rentekostnad"), "skattemelding.rentebegrensning.konsernrenter.rentekostnad")?,
            renteinntekt: tall(hent(k, "renteinntekt"), "skattemelding.rentebegrensning.konsernrenter.renteinntekt")?,
        });
    }
    Ok(Some(Rentebegrensning { oversikt, konsernrenter }))
}

fn les_skattekonfig(rot: &Yaml) -> Result<SkattemeldingKonfig, KonfigFeil> {
    let sm = skatteseksjon(rot)?;
    Ok(SkattemeldingKonfig {
        underskudd_til_fremfoering: tall(hent(sm, "underskudd_til_fremfoering"), "skattemelding.underskudd_til_fremfoering")?,
        anvend_fritaksmetoden: boolsk(sm, "anvend_fritaksmetoden", true, "skattemelding.anvend_fritaksmetoden")?,
        eierandel_for_fritaksmetoden: eierandel(hent(sm, "eierandel_for_fritaksmetoden"))?,
        utbytte_med_sjablon_fra_datterselskap: valgfritt_tall(hent(sm, "utbytte_med_sjablon_fra_datterselskap"), "skattemelding.utbytte_med_sjablon_fra_datterselskap")?,
        kostnader_uten_fradrag: valgfritt_tall(hent(sm, "kostnader_uten_fradrag"), "skattemelding.kostnader_uten_fradrag")?.unwrap_or(0.0),
        rentekostnad_paa_skatt: valgfritt_tall(hent(sm, "rentekostnad_paa_skatt"), "skattemelding.rentekostnad_paa_skatt")?.unwrap_or(0.0),
        renteinntekt_paa_skatt: valgfritt_tall(hent(sm, "renteinntekt_paa_skatt"), "skattemelding.renteinntekt_paa_skatt")?.unwrap_or(0.0),
        boersnotert: boolsk(sm, "boersnotert", false, "skattemelding.boersnotert")?,
        formuesverdi_aksjer: match hent(sm, "formuesverdi_aksjer") {
            y if y.as_str() == Some(VENTER_PAA_TALL) => return Err(KonfigFeil { melding: tr!("Formuesverdien av aksjene selskapet eier mangler, så skattemeldingen kan ikke lages ennå. Oppgi den når du har den: ekorn config <år>"), felt: "skattemelding.formuesverdi_aksjer".into() }),
            y => valgfritt_tall(y, "skattemelding.formuesverdi_aksjer")?,
        },
        markedsverdi_boersnoterte_aksjer: valgfritt_tall(hent(sm, "markedsverdi_boersnoterte_aksjer"), "skattemelding.markedsverdi_boersnoterte_aksjer")?,
        foreslaatt_utbytte: tall(hent(sm, "foreslaatt_utbytte"), "skattemelding.foreslaatt_utbytte")?,
        utbytte_ikke_forfalt: tall(hent(sm, "utbytte_ikke_forfalt"), "skattemelding.utbytte_ikke_forfalt")?,
        laan_fra_aksjonaer: valgfritt_tall(hent(sm, "laan_fra_aksjonaer"), "skattemelding.laan_fra_aksjonaer")?,
        gjeld_til_foretak_i_samme_konsern: valgfritt_tall(hent(sm, "gjeld_til_foretak_i_samme_konsern"), "skattemelding.gjeld_til_foretak_i_samme_konsern")?,
        eiere_er_personer: hent(rot, "aksjonaerer").as_vec().is_none_or(|eiere| eiere.iter().all(|a| tekst(hent(a, "org_nummer")).trim().is_empty())),
        morselskap_forrige_aar: les_foretak(hent(sm, "morselskap_forrige_aar"), "skattemelding.morselskap_forrige_aar")?,
        morselskap: les_foretak(hent(sm, "morselskap"), "skattemelding.morselskap")?,
        rentebegrensning: les_rentebegrensning(sm)?,
        samlet_verdi_bak_aksjene: valgfritt_tall(hent(sm, "samlet_verdi_bak_aksjene"), "skattemelding.samlet_verdi_bak_aksjene")?,
        naeringsspesifikasjonsposter: les_naeringsposter(rot)?,
    })
}

/// Selskapsfelt skattemeldingen krever, men som mangler, er tomme eller ikke er tall, og
/// en ugyldig eierandel. Tom liste betyr at configen kan leses videre.
pub fn valider_selskap_for_skattemelding(rot: &Yaml) -> Vec<String> {
    let s = hent(rot, "selskap");
    let mut ut = Vec::new();
    for (nokkel, etikett) in [("navn", n_!("Selskapsnavn")), ("org_nummer", n_!("Organisasjonsnummer")), ("forretningsadresse", n_!("Forretningsadresse")), ("stiftelsesaar", n_!("Stiftelsesår")), ("aksjekapital", n_!("Aksjekapital"))] {
        let v = hent(s, nokkel);
        let etikett = crate::sprak::tr(etikett);
        if er_tom(v) {
            ut.push(tr!("{etikett} mangler. Fyll inn under selskapsopplysninger.", etikett));
        } else if matches!(nokkel, "stiftelsesaar" | "aksjekapital") && som_tall(v).is_none() {
            ut.push(tr!("{etikett} må være et tall.", etikett));
        } else if nokkel == "org_nummer" {
            let org = tekst(v);
            let org = org.trim();
            if org.len() != 9 || !org.bytes().all(|b| b.is_ascii_digit()) {
                ut.push(tr!("Organisasjonsnummer må være 9 siffer."));
            }
        }
    }
    if er_tom(hent(s, "daglig_leder")) && er_tom(hent(s, "styreleder")) {
        ut.push(tr!("Daglig leder eller styreleder mangler. Fyll inn minst én bekreftende selskapsrepresentant."));
    }
    match skatteseksjon(rot) {
        Ok(sm) => ut.extend(eierandel(hent(sm, "eierandel_for_fritaksmetoden")).err().map(|e| e.melding)),
        Err(e) => ut.push(e.melding),
    }
    ut
}

/// Årsregnskapet og skattevalgene fra en lest config.
pub fn les_skattemelding(rot: &Yaml) -> Result<(Aarsregnskap, SkattemeldingKonfig), KonfigFeil> {
    let (r, konfig) = (aarsregnskap_fra(rot)?, les_skattekonfig(rot)?);
    // De to delbeløpene er en del av hver sin linje i resultatet, og kan ikke være større enn den.
    let del_av = |del: f64, hele: f64, felt: &str, linje: &str| {
        if (0.0..=hele).contains(&del) { Ok(()) } else { feil(tr!("{felt} er {del}, men må være mellom 0 og {linje} ({hele}): beløpet er en del av den linja.", felt, del, linje, hele), felt) }
    };
    del_av(konfig.kostnader_uten_fradrag, r.resultat.andre_driftskostnader, "skattemelding.kostnader_uten_fradrag", "driftskostnader.andre_driftskostnader")?;
    // Uten renter på skatt er det ingenting å holde opp mot rentekostnadene.
    if konfig.rentekostnad_paa_skatt != 0.0 {
        del_av(konfig.rentekostnad_paa_skatt, r.resultat.rentekostnader, "skattemelding.rentekostnad_paa_skatt", "finansposter.rentekostnader")?;
    }
    // Det samme gjelder renter på tilbakebetalt skatt og andre finansinntekter.
    if konfig.renteinntekt_paa_skatt != 0.0 {
        del_av(konfig.renteinntekt_paa_skatt, r.resultat.andre_finansinntekter, "skattemelding.renteinntekt_paa_skatt", "finansposter.andre_finansinntekter")?;
    }
    if let Some(med_sjablon) = konfig.utbytte_med_sjablon_fra_datterselskap {
        del_av(med_sjablon, r.resultat.utbytte_fra_datterselskap, "skattemelding.utbytte_med_sjablon_fra_datterselskap", "finansinntekter.utbytte_fra_datterselskap")?;
    }
    Ok((r, konfig))
}
