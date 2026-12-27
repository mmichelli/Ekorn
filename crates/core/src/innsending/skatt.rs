//! Skatteberegningen for et AS (RF-1028). Portet fra `wenche.skatteberegning` (MIT).
//!
//! Egen modul fordi tallene trengs flere steder som ikke skal kunne sprike:
//! skattemeldingen, næringsspesifikasjonens permanente forskjeller og kontrollen av ført
//! skattekostnad. Beregningen modellerer ikke utsatt skatt: endringen i utsatt skattefordel er en
//! del av skattekostnaden, og holdes utenfor sammen med den.

use super::config::{Resultatregnskap, SkattemeldingKonfig};

/// 22 % selskapsskatt.
pub const SKATTESATS: f64 = 0.22;

/// Utbytte er helt fritatt bare når mottakeren eier mer enn ni tideler av aksjene
/// (sktl. § 2-38 sjette ledd, jf. § 10-4). Nøyaktig 90 % gir 3 %-sjablonen.
pub const GRENSE_FULLT_UTBYTTEFRITAK: f64 = 90.0;

/// Om utbyttet er helt fritatt, uten 3 %-sjablon. Eneste sted grensen avgjøres.
pub fn har_fullt_utbyttefritak(konfig: &SkattemeldingKonfig) -> bool {
    konfig.eierandel_for_fritaksmetoden > GRENSE_FULLT_UTBYTTEFRITAK
}

/// Resultatet av skatteberegningen. Alle beløp i kroner.
#[derive(Debug, Clone, PartialEq)]
pub struct Skatteberegning {
    /// Mottatt utbytte i alt, før fritaksmetoden.
    pub utbytte: f64,
    pub fritatt_utbytte: f64,
    /// Den skattepliktige delen av utbyttet (3 %-sjablonen).
    pub skattepliktig_utbytte: f64,
    /// Før fradrag for fremført underskudd.
    pub skattepliktig_inntekt_brutto: f64,
    pub fradrag_underskudd: f64,
    /// Grunnlaget for skatten.
    pub skattepliktig_inntekt_netto: f64,
    /// Underskudd til fremføring neste år.
    pub nytt_underskudd: f64,
    /// 22 % av netto skattepliktig inntekt, rundet ned til hel krone (skattebetalingsforskriften
    /// § 10-4-4). Wenche runder opp.
    pub beregnet_skatt: f64,
    /// Gevinst på aksjer som fritaksmetoden holder utenfor skattegrunnlaget.
    pub fritatt_gevinst_aksjer: f64,
    /// Tap på aksjer som ikke gir fradrag.
    pub ikke_fradragsberettiget_tap_aksjer: f64,
    /// Driftskostnader som ikke gir fradrag, lagt til igjen i hele kroner.
    pub kostnader_uten_fradrag: f64,
    /// Renter på skatt, som ikke gir fradrag, lagt til igjen i hele kroner.
    pub rentekostnad_paa_skatt: f64,
    /// Renter på tilbakebetalt skatt, som ikke er skattepliktig inntekt, trukket fra i hele kroner.
    pub renteinntekt_paa_skatt: f64,
}

pub fn beregn_skatt(r: &Resultatregnskap, konfig: &SkattemeldingKonfig) -> Skatteberegning {
    // Fritaksmetoden (sktl. § 2-38): ved eierandel på 90 % eller lavere er 3 % av utbyttet
    // skattepliktig. Fullt fritak forutsetter konsern, så det kan bare gjelde utbytte fra
    // datterselskap. Utbytte fra andre aksjer får alltid sjablonen. Har året utbytte fra
    // datterselskap og tilknyttet selskap på begge sider av 90 %, sier tallgrunnlaget hvor mye
    // som får sjablonen, i hele kroner slik posten står i skattemeldingen.
    let utbytte = r.sum_utbytte();
    let (skattepliktig_utbytte, fritatt_utbytte) = if konfig.anvend_fritaksmetoden && utbytte > 0.0 {
        let grunnlag = match konfig.utbytte_med_sjablon_fra_datterselskap {
            Some(med_sjablon) => med_sjablon.round_ties_even() + r.utbytte_fra_andre_aksjer,
            None if har_fullt_utbyttefritak(konfig) => r.utbytte_fra_andre_aksjer,
            None => utbytte,
        };
        let skattepliktig = if grunnlag != 0.0 { (grunnlag * 0.03).ceil() } else { 0.0 };
        (skattepliktig, utbytte - skattepliktig)
    } else {
        (utbytte, 0.0)
    };

    // Gevinst på aksjer innenfor fritaksmetoden er skattefri, og tap gir ikke fradrag.
    // Sjablonen gjelder bare utbytte, så hele gevinsten er fritatt uansett eierandel.
    let gevinst = r.gevinst_ved_realisasjon_av_aksjer;
    let tap = r.tap_ved_realisasjon_av_aksjer;
    let fritatt_gevinst = if konfig.anvend_fritaksmetoden && gevinst > 0.0 { gevinst } else { 0.0 };
    let ikke_fradrag_tap = if konfig.anvend_fritaksmetoden && tap > 0.0 { tap } else { 0.0 };

    // Grunnlaget er postene før skatt: skattekostnaden er ikke fradragsberettiget (§ 6-1).
    // Nedskrivning av børsnoterte aksjer er ikke et realisert tap og gir ikke fradrag, og
    // reverseringen er ikke inntekt: verdien av aksjene teller først når de selges.
    // Det samme gjelder driftskostnader som ikke gir fradrag: de står i driftsresultatet, og
    // legges til igjen i hele kroner.
    let uten_fradrag = konfig.kostnader_uten_fradrag.round_ties_even();
    // Renter på skatt står i rentekostnadene, og legges til igjen på samme måte (§ 6-40 femte ledd).
    let rente_av_skatt = konfig.rentekostnad_paa_skatt.round_ties_even();
    // Renter på tilbakebetalt skatt står i andre finansinntekter, og regnes ikke som inntekt
    // (§ 5-60): de trekkes fra i hele kroner.
    let rente_skattefri = konfig.renteinntekt_paa_skatt.round_ties_even();
    let brutto = r.driftsresultat() + uten_fradrag + rente_av_skatt + skattepliktig_utbytte + r.sum_renteinntekter() - rente_skattefri + gevinst - fritatt_gevinst - (r.sum_finanskostnader() - ikke_fradrag_tap - r.nedskrivning_av_finansielle_eiendeler);

    // Skattemeldingen har underskuddet uten øre.
    let fremfoert = konfig.underskudd_til_fremfoering.trunc();
    let fradrag = if brutto > 0.0 && fremfoert > 0.0 { fremfoert.min(brutto) } else { 0.0 };
    let netto = brutto - fradrag;
    let nytt_underskudd = if brutto < 0.0 { fremfoert + brutto.abs() } else { fremfoert - fradrag };
    // «Ved beregning av skatte- og avgiftskrav avrundes beløpet ned til nærmeste hele krone»
    // (skattebetalingsforskriften § 10-4-4). Regnet i hele øre, så et helt tall ikke blir en
    // krone for lite fordi 0,22 ikke kan skrives eksakt som flyttall.
    let beregnet_skatt = if netto > 0.0 { ((netto * 100.0).round() as i64 * 22).div_euclid(10_000) as f64 } else { 0.0 };

    Skatteberegning {
        utbytte,
        fritatt_utbytte,
        skattepliktig_utbytte,
        skattepliktig_inntekt_brutto: brutto,
        fradrag_underskudd: fradrag,
        skattepliktig_inntekt_netto: netto,
        nytt_underskudd,
        beregnet_skatt,
        fritatt_gevinst_aksjer: fritatt_gevinst,
        ikke_fradragsberettiget_tap_aksjer: ikke_fradrag_tap,
        kostnader_uten_fradrag: uten_fradrag,
        rentekostnad_paa_skatt: rente_av_skatt,
        renteinntekt_paa_skatt: rente_skattefri,
    }
}
