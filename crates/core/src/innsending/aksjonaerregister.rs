//! Aksjonærregisteroppgaven til Skatteetaten: hovedskjema (RF-1086) og ett underskjema
//! (RF-1086-U) per aksjonær. Portet fra `wenche.aksjonaerregister` (MIT). Filene følger
//! Skatteetatens skjema i `skjema/rf-1086/`.
//!
//! Støtter én aksjeklasse, én kapitalforhøyelse i året med nye aksjer betalt i penger, innbetalt
//! overkurs som betales tilbake til aksjonærene, og ingen kjøp og salg av aksjer i selskapet.
//! Fristen er 31. januar året etter inntektsåret.

use chrono::Datelike;

use super::aarsregnskap::heltall;
use super::config::{Aksjonaer, Aksjonaerregisteroppgave, Kapitalforhoyelse, OverkursTilbakebetalt, Selskap, Utdeling};
use crate::tr;

const HOVEDSKJEMA: &str = include_str!("rf1086_hovedskjema.xml.mal");
const UNDERSKJEMA: &str = include_str!("rf1086_underskjema.xml.mal");

use super::xml::tekst as t;

/// Setter verdiene inn i malen i ett gjennomløp, så en verdi som selv inneholder
/// «{navn}» aldri blir tolket som en plassholder.
fn fyll(mal: &str, verdier: &[(&str, String)]) -> String {
    let mut ut = String::with_capacity(mal.len() + 512);
    let mut rest = mal;
    while let Some(start) = rest.find('{') {
        ut.push_str(&rest[..start]);
        let slutt = rest[start..].find('}').map(|i| start + i).expect("malen har en åpen plassholder");
        let navn = &rest[start + 1..slutt];
        let verdi = verdier.iter().find(|(n, _)| *n == navn).unwrap_or_else(|| panic!("malen bruker {navn}, som mangler"));
        ut.push_str(&verdi.1);
        rest = &rest[slutt + 1..];
    }
    ut.push_str(rest);
    ut
}

/// Tall med inntil `desimaler` desimaler og punktum som skilletegn: hele tall uten desimaler
/// («300»), ellers fast antall desimaler («10000.50»), eller uten etterstilte nuller når
/// `kompakt` («0.1»). Halve rundes til partall, som i Python.
pub fn desimaltall(verdi: f64, desimaler: usize, kompakt: bool) -> String {
    let tekst = format!("{verdi:.desimaler$}");
    let Some((hele, des)) = tekst.split_once('.') else { return tekst };
    if des.bytes().all(|b| b == b'0') {
        return if hele == "-0" { "0".into() } else { hele.to_string() };
    }
    if kompakt { tekst.trim_end_matches('0').to_string() } else { tekst }
}

/// «1,234,567.50», som Pythons `{:,.2f}`.
fn med_tusenskille(verdi: f64, desimaler: usize) -> String {
    let tekst = format!("{:.desimaler$}", verdi.abs());
    let (hele, des) = tekst.split_once('.').map_or((tekst.as_str(), None), |(h, d)| (h, Some(d)));
    let mut ut = String::from(if verdi < 0.0 && tekst.bytes().any(|b| (b'1'..=b'9').contains(&b)) { "-" } else { "" });
    for (i, c) in hele.chars().enumerate() {
        if i > 0 && (hele.len() - i) % 3 == 0 {
            ut.push(',');
        }
        ut.push(c);
    }
    if let Some(d) = des {
        ut.push('.');
        ut.push_str(d);
    }
    ut
}

/// Utbyttebeløp: inntil to desimaler (SSV-6233).
fn beloep(verdi: f64) -> String {
    desimaltall(verdi, 2, false)
}

/// Pålydende og beløp per aksje: inntil seks desimaler (SSV-5278).
fn per_aksje(verdi: f64) -> String {
    desimaltall(verdi, 6, true)
}

/// Stiftelsestidspunktet: den eksakte datoen når den er kjent, ellers 1. januar i stiftelsesåret.
fn stiftelsestidspunkt(s: &Selskap) -> String {
    match s.stiftelsesdato {
        Some(d) => format!("{}T00:00:00", d.format("%Y-%m-%d")),
        None => format!("{}-01-01T00:00:00", s.stiftelsesaar),
    }
}

/// Skatteetaten krever nøyaktig samme tidspunkt i post 8 (selskapet) og post 21 (hver
/// aksjonær), ellers avvises oppgaven (SSV-6233). Derfor ett sted.
fn utbyttetidspunkt(u: &Utdeling) -> String {
    let dato = u.dato.expect("valider() stopper utbytte uten vedtaksdato");
    format!("{}T00:00:00", dato.format("%Y-%m-%d"))
}

const UTBYTTEGRUPPE_HOVEDSKJEMA: (&str, &str) = ("UtdeltSkatterettsligUtbytteILopetAvInntektsaret-grp-3451", "3451");
const UTBYTTEGRUPPE_UNDERSKJEMA: (&str, &str) = ("UtdeltUtbyttePerAksjonar-grp-3991", "3991");

/// Gruppen skjemaet har for utbytte, gjentatt for hver utdeling: hver skal stå for seg med sitt
/// beløp og sitt tidspunkt. Uten utbytte står gruppen én gang, med `tom` som innhold.
fn grupper(utdelinger: Vec<&Utdeling>, (tagg, id): (&str, &str), tom: &str, innhold: impl Fn(&Utdeling) -> String) -> String {
    let gruppe = |inni: String| format!("<{tagg} gruppeid=\"{id}\">{inni}</{tagg}>");
    if utdelinger.is_empty() {
        return gruppe(tom.to_string());
    }
    utdelinger.into_iter().map(|u| gruppe(innhold(u))).collect::<Vec<_>>().join("\n        ")
}

/// Innbetalt aksjekapital (post 5): det oppgitte beløpet, ellers aksjekapitalen.
pub fn innbetalt_aksjekapital(s: &Selskap) -> f64 {
    s.innbetalt_aksjekapital.unwrap_or(s.aksjekapital)
}

/// Dagen kapitalforhøyelsen ble registrert, som tidspunktet for de nye aksjene.
fn registreringstidspunkt(k: &Kapitalforhoyelse) -> String {
    k.registrert.format("%Y-%m-%dT00:00:00").to_string()
}

/// Dagen overkursen ble betalt tilbake, som tidspunktet i postene 13 og 28.
fn tilbakebetalingstidspunkt(t: &OverkursTilbakebetalt) -> String {
    t.betalt.format("%Y-%m-%dT00:00:00").to_string()
}

/// Det hver aksjonær betalte for sine nye aksjer: aksjekapitalen og overkursen i forhøyelsen,
/// fordelt etter antall nye aksjer. Summen er alltid hele innskuddet, øre for øre, så post 23
/// går opp med post 9 (MAKH_053).
fn betalt_for_nye_aksjer(k: &Kapitalforhoyelse) -> Vec<f64> {
    let i_alt = ((k.aksjekapital + k.overkurs) * 100.0).round() as i128;
    let nye = k.antall_nye().max(1) as i128;
    let mut hittil = 0i128;
    let mut betalt_hittil = 0i128;
    k.nye_aksjer
        .iter()
        .map(|n| {
            hittil += *n as i128;
            let til_og_med = hittil * i_alt / nye;
            let del = til_og_med - betalt_hittil;
            betalt_hittil = til_og_med;
            del as f64 / 100.0
        })
        .collect()
}

fn fnr_uten_mellomrom(a: &Aksjonaer) -> String {
    a.fodselsnummer.replace(' ', "")
}

fn hovedskjema(o: &Aksjonaerregisteroppgave) -> String {
    let s = &o.selskap;
    let aksjer = o.totalt_antall_aksjer();
    let paalydende = if aksjer > 0 { per_aksje(s.aksjekapital / aksjer as f64) } else { "0".to_string() };
    // Stiftelsestransaksjonen hører bare hjemme i stiftelsesåret, og da er inngangen 0. Etter en
    // kapitalforhøyelse er inngangen det selskapet hadde før den. Ellers er beholdningen
    // uendret. Skatteetaten krever transaksjonsdatoer i inntektsåret (MTRA_004).
    let stiftet_i_aar = s.stiftelsesaar == o.regnskapsaar;
    let fjor = |verdi: String| if stiftet_i_aar { "0".to_string() } else { verdi };
    let forhoyelse = o.kapitalforhoyelse.as_ref();
    let (okt_ak, okt_overkurs, nye) = forhoyelse.map_or((0.0, 0.0, 0), |k| (k.aksjekapital, k.overkurs, k.antall_nye()));
    let ak = heltall(s.aksjekapital).to_string();
    let innbetalt = heltall(innbetalt_aksjekapital(s)).to_string();
    let overkurs = beloep(s.innbetalt_overkurs);
    let fjor_ak = heltall(s.aksjekapital - okt_ak).to_string();
    let fjor_innbetalt = heltall(innbetalt_aksjekapital(s) - okt_ak).to_string();
    // Innbetalt overkurs ved inngangen: uten årets forhøyelse, og med det som er betalt tilbake i året.
    let tilbake = o.overkurs_tilbakebetalt.as_ref();
    let fjor_overkurs = beloep(s.innbetalt_overkurs - okt_overkurs + tilbake.map_or(0.0, |t| t.belop));
    // Post 13: det som er betalt tilbake til aksjonærene i alt, og dagen pengene gikk ut.
    let overkurs_tilbake = tilbake.map_or(String::new(), |t| {
        format!(
            r#"
            <AksjerOverkursNedsettelse-datadef-17707 orid="17707">{belop}</AksjerOverkursNedsettelse-datadef-17707>
            <AksjerOverkursNedsettelseTidspunkt-datadef-17708 orid="17708">{tid}</AksjerOverkursNedsettelseTidspunkt-datadef-17708>
        "#,
            belop = beloep(t.belop),
            tid = tilbakebetalingstidspunkt(t)
        )
    });

    let stiftelse = if stiftet_i_aar {
        // Post 9 må ha overkurs per aksje når selskapet har overkurs (MAKH_053, MAKJ_040).
        let overkurs_per_aksje = if s.innbetalt_overkurs > 0.0 && aksjer > 0 {
            format!("\n            <AksjerNyutstedteStiftelseMvOverkurs-datadef-23948 orid=\"23948\">{}</AksjerNyutstedteStiftelseMvOverkurs-datadef-23948>", per_aksje(s.innbetalt_overkurs / aksjer as f64))
        } else {
            String::new()
        };
        format!(
            r#"
            <AksjerNyutstedteStiftelseMvAntall-datadef-17668 orid="17668">{aksjer}</AksjerNyutstedteStiftelseMvAntall-datadef-17668>
            <AksjerStiftelseMvAntall-datadef-17669 orid="17669">{aksjer}</AksjerStiftelseMvAntall-datadef-17669>
            <AksjerNyutstedteStiftelseMvType-datadef-17670 orid="17670">N</AksjerNyutstedteStiftelseMvType-datadef-17670>
            <AksjerNyutstedteStiftelseMvTidspunkt-datadef-17671 orid="17671">{tid}</AksjerNyutstedteStiftelseMvTidspunkt-datadef-17671>
            <AksjerNyutstedteStiftelseMvPalydende-datadef-23947 orid="23947">{paalydende}</AksjerNyutstedteStiftelseMvPalydende-datadef-23947>{overkurs_per_aksje}"#,
            tid = stiftelsestidspunkt(s)
        )
    } else if let Some(k) = forhoyelse {
        // Post 9 for en nyemisjon: de nye aksjene, aksjene i alt etterpå, og dagen forhøyelsen
        // ble registrert i Foretaksregisteret.
        let overkurs_per_aksje = if k.overkurs > 0.0 && nye > 0 {
            format!("\n            <AksjerNyutstedteStiftelseMvOverkurs-datadef-23948 orid=\"23948\">{}</AksjerNyutstedteStiftelseMvOverkurs-datadef-23948>", per_aksje(k.overkurs / nye as f64))
        } else {
            String::new()
        };
        format!(
            r#"
            <AksjerNyutstedteStiftelseMvAntall-datadef-17668 orid="17668">{nye}</AksjerNyutstedteStiftelseMvAntall-datadef-17668>
            <AksjerStiftelseMvAntall-datadef-17669 orid="17669">{aksjer}</AksjerStiftelseMvAntall-datadef-17669>
            <AksjerNyutstedteStiftelseMvType-datadef-17670 orid="17670">N</AksjerNyutstedteStiftelseMvType-datadef-17670>
            <AksjerNyutstedteStiftelseMvTidspunkt-datadef-17671 orid="17671">{tid}</AksjerNyutstedteStiftelseMvTidspunkt-datadef-17671>
            <AksjerNyutstedteStiftelseMvPalydende-datadef-23947 orid="23947">{paalydende}</AksjerNyutstedteStiftelseMvPalydende-datadef-23947>{overkurs_per_aksje}"#,
            tid = registreringstidspunkt(k)
        )
    } else {
        String::new()
    };

    // Post 8: utdelt utbytte for aksjeklassen, én gruppe per vedtak. Summen av aksjonærenes post 21.
    let utbytte = grupper(o.utdelinger.iter().filter(|u| u.sum() > 0.0).collect(), UTBYTTEGRUPPE_HOVEDSKJEMA, "", |u| {
        format!(
            r#"
            <AksjeUtbytteISINAksjetype-datadef-17665 orid="17665">{sum}</AksjeUtbytteISINAksjetype-datadef-17665>
            <AksjeUtbyttePerAksje-datadef-23946 orid="23946">{per}</AksjeUtbyttePerAksje-datadef-23946>
            <AksjeUtbytteHendelsestype-datadef-36564 orid="36564">Y</AksjeUtbytteHendelsestype-datadef-36564>
            <AksjeUtbytteTidspunkt-datadef-17667 orid="17667">{tid}</AksjeUtbytteTidspunkt-datadef-17667>
        "#,
            sum = beloep(u.sum()),
            // Per aksje etter aksjene som fantes den dagen utbyttet ble vedtatt.
            per = per_aksje(u.sum() / o.aksjer_ved(u.dato).iter().sum::<i64>() as f64),
            tid = utbyttetidspunkt(u)
        )
    });

    fyll(
        HOVEDSKJEMA,
        &[
            ("org", t(&s.org_nummer)),
            ("navn", t(&s.navn)),
            ("adresse", t(&s.forretningsadresse)),
            ("aar", o.regnskapsaar.to_string()),
            ("epost", t(&s.kontakt_epost)),
            ("fjor_ak", fjor(fjor_ak)),
            ("ak", ak),
            ("fjor_paalydende", fjor(paalydende.clone())),
            ("paalydende", paalydende),
            ("fjor_aksjer", fjor((aksjer - nye).to_string())),
            ("aksjer", aksjer.to_string()),
            ("fjor_innbetalt", fjor(fjor_innbetalt)),
            ("innbetalt", innbetalt),
            ("fjor_overkurs", fjor(fjor_overkurs)),
            ("overkurs", overkurs),
            ("utbytte", utbytte),
            ("stiftelse", stiftelse),
            ("overkurs_tilbake", overkurs_tilbake),
        ],
    )
}

/// `nr` er aksjonærens plass i lista.
fn underskjema(nr: usize, a: &Aksjonaer, o: &Aksjonaerregisteroppgave) -> String {
    let s = &o.selskap;
    let stiftet_i_aar = s.stiftelsesaar == o.regnskapsaar;
    let antall = a.antall_aksjer;
    let tilgang = if stiftet_i_aar {
        format!(
            r#"
                <AksjerKjopAntall-datadef-12153 orid="12153">{antall}</AksjerKjopAntall-datadef-12153>
                <AksjeErvervType-datadef-17745 orid="17745">N</AksjeErvervType-datadef-17745>
                <AksjerErvervsdato-datadef-17746 orid="17746">{tid}</AksjerErvervsdato-datadef-17746>
                <AksjeAnskaffelsesverdi-datadef-17636 orid="17636">{verdi}</AksjeAnskaffelsesverdi-datadef-17636>"#,
            tid = stiftelsestidspunkt(s),
            verdi = heltall(a.innbetalt_kapital_per_aksje * antall as f64)
        )
    } else if let Some((k, nye)) = o.kapitalforhoyelse.as_ref().and_then(|k| k.nye_aksjer.get(nr).filter(|n| **n > 0).map(|n| (k, *n))) {
        // Post 23: aksjonærens nye aksjer og det de betalte for dem, overkursen medregnet.
        format!(
            r#"
                <AksjerKjopAntall-datadef-12153 orid="12153">{nye}</AksjerKjopAntall-datadef-12153>
                <AksjeErvervType-datadef-17745 orid="17745">N</AksjeErvervType-datadef-17745>
                <AksjerErvervsdato-datadef-17746 orid="17746">{tid}</AksjerErvervsdato-datadef-17746>
                <AksjeAnskaffelsesverdi-datadef-17636 orid="17636">{verdi}</AksjeAnskaffelsesverdi-datadef-17636>"#,
            tid = registreringstidspunkt(k),
            verdi = beloep(betalt_for_nye_aksjer(k)[nr])
        )
    } else {
        String::new()
    };
    // Post 28: aksjonærens del av overkursen som er betalt tilbake (post 13), med samme tidspunkt.
    let overkurs_tilbake = o.overkurs_tilbakebetalt.as_ref().filter(|t| t.per_aksjonaer[nr] > 0.0).map_or(String::new(), |t| {
        format!(
            r#"
            <OverkursTilbakebetalt-datadef-17765 orid="17765">{del}</OverkursTilbakebetalt-datadef-17765>
            <OverkursTilbakebetaltTidspunkt-datadef-17766 orid="17766">{tid}</OverkursTilbakebetaltTidspunkt-datadef-17766>
        "#,
            del = beloep(t.per_aksjonaer[nr]),
            tid = tilbakebetalingstidspunkt(t)
        )
    });
    // Post 21: aksjonærens del av hver utdeling i post 8, med samme tidspunkt.
    const MOTREGNING: &str = "\n            <AutomatiskMotregningOnskerIkke-datadef-37159 orid=\"37159\">0</AutomatiskMotregningOnskerIkke-datadef-37159>\n        ";
    let utbytte = grupper(o.utdelinger.iter().filter(|u| u.per_aksjonaer[nr] > 0.0).collect(), UTBYTTEGRUPPE_UNDERSKJEMA, MOTREGNING, |u| {
        format!(
            r#"
            <Aksjeutbytte-datadef-29169 orid="29169">{sum}</Aksjeutbytte-datadef-29169>
            <AksjerUtbytteAntall-datadef-17742 orid="17742">{antall}</AksjerUtbytteAntall-datadef-17742>
            <AksjerUtbytteTidspunkt-datadef-17769 orid="17769">{tid}</AksjerUtbytteTidspunkt-datadef-17769>{MOTREGNING}"#,
            sum = beloep(u.per_aksjonaer[nr]),
            antall = o.aksjer_ved(u.dato)[nr],
            tid = utbyttetidspunkt(u)
        )
    });
    fyll(
        UNDERSKJEMA,
        &[
            ("org", t(&s.org_nummer)),
            ("aar", o.regnskapsaar.to_string()),
            ("fnr", t(&fnr_uten_mellomrom(a))),
            ("fjor_aksjer", if stiftet_i_aar { "0".to_string() } else { o.aksjer_ved_inngangen()[nr].to_string() }),
            ("aksjer", antall.to_string()),
            ("utbytte", utbytte),
            ("tilgang", tilgang),
            ("overkurs_tilbake", overkurs_tilbake),
        ],
    )
}

/// Modulus 11-kontrollen av de to siste sifrene i et fødselsnummer på 11 siffer.
pub fn fnr_modulus11_ok(fnr: &str) -> bool {
    if fnr.len() != 11 || !fnr.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    let siffer: Vec<u32> = fnr.bytes().map(|b| u32::from(b - b'0')).collect();
    let kontroll = |vekter: &[u32]| (11 - vekter.iter().zip(&siffer).map(|(v, d)| v * d).sum::<u32>() % 11) % 11;
    let (k1, k2) = (kontroll(&[3, 7, 6, 1, 8, 9, 4, 5, 2]), kontroll(&[5, 4, 3, 2, 7, 6, 5, 4, 3, 2]));
    k1 < 10 && k2 < 10 && k1 == siffer[9] && k2 == siffer[10]
}

/// Feil som må rettes før oppgaven kan bygges. Meldingene nevner aldri fødselsnummeret.
pub fn valider(o: &Aksjonaerregisteroppgave) -> Vec<String> {
    let mut feil = Vec::new();
    let s = &o.selskap;
    let aar = o.regnskapsaar;

    if o.aksjonaerer.is_empty() {
        feil.push(tr!("Minst én aksjonær må være registrert."));
    }
    if s.kontakt_epost.is_empty() {
        feil.push(tr!("kontakt_epost mangler i config.yaml under selskap. Påkrevd av SKDs API."));
    }
    // Org.nummeret går inn i filnavnene, så det må være ni siffer og ikke noe annet.
    if s.org_nummer.len() != 9 || !s.org_nummer.bytes().all(|b| b.is_ascii_digit()) {
        feil.push(tr!("Organisasjonsnummer må være 9 siffer."));
    }
    for a in &o.aksjonaerer {
        let fnr = fnr_uten_mellomrom(a);
        if fnr.len() != 11 || !fnr.bytes().all(|b| b.is_ascii_digit()) {
            // Meldingen viser navnet, aldri fødselsnummeret.
            feil.push(tr!("Ugyldig fødselsnummer for {navn}: må være 11 siffer.", navn = a.navn));
        } else if !fnr_modulus11_ok(&fnr) {
            feil.push(tr!("Fødselsnummeret for {navn} har ugyldige kontrollsifre. Dobbeltsjekk at sifrene er korrekt skrevet inn.", navn = a.navn));
        }
    }
    for a in &o.aksjonaerer {
        if a.antall_aksjer < 0 {
            feil.push(tr!("Antall aksjer for {navn} kan ikke være negativt.", navn = a.navn));
        }
    }
    if o.totalt_antall_aksjer() <= 0 {
        feil.push(tr!("Totalt antall aksjer må være større enn 0."));
    }
    if s.innbetalt_overkurs < 0.0 {
        feil.push(tr!("Innbetalt overkurs kan ikke være negativ."));
    }
    if s.innbetalt_aksjekapital.is_some_and(|v| v < 0.0) {
        feil.push(tr!("Innbetalt aksjekapital kan ikke være negativ."));
    }
    if s.stiftelsesaar > aar {
        feil.push(tr!("stiftelsesaar ({stiftet}) kan ikke være etter regnskapsåret ({aar}).", stiftet = s.stiftelsesaar, aar));
    }

    // Ved stiftelse i inntektsåret må innbetalt kapital per aksje være over 0, ellers blir
    // anskaffelsesverdien i stiftelsestransaksjonen 0 og Skatteetaten avviser oppgaven.
    if s.stiftelsesaar == aar {
        for a in &o.aksjonaerer {
            if a.innbetalt_kapital_per_aksje <= 0.0 {
                feil.push(tr!("innbetalt_kapital_per_aksje må være > 0 for {navn} når selskapet er stiftet i inntektsåret ({aar}).", navn = a.navn, aar));
            }
        }
        // Post 9 (selskapet) skal være lik post 23 (aksjonærene), MAKH_053.
        let sum_innbetalt = o.aksjonaerer.iter().fold(0.0, |sum, a| sum + a.innbetalt_kapital_per_aksje * a.antall_aksjer as f64);
        let innskutt = s.aksjekapital + s.innbetalt_overkurs;
        if heltall(sum_innbetalt) != heltall(innskutt) {
            feil.push(tr!(
                "Sum innbetalt kapital fra aksjonærer ({innbetalt} kr) må matche selskapets aksjekapital pluss innbetalt overkurs ({innskutt} kr) ved nyemisjon. Juster antall_aksjer eller innbetalt_kapital_per_aksje per aksjonær slik at summen blir lik.",
                innbetalt = med_tusenskille(heltall(sum_innbetalt) as f64, 0),
                innskutt = med_tusenskille(heltall(innskutt) as f64, 0)
            ));
        }
    }

    if let Some(k) = &o.kapitalforhoyelse {
        let om_forhoyelsen = valider_forhoyelse(o, k);
        if !om_forhoyelsen.is_empty() {
            // Utbyttene regnes etter aksjene før og etter forhøyelsen, så den må stemme først.
            feil.extend(om_forhoyelsen);
            return feil;
        }
    }
    if let Some(t) = &o.overkurs_tilbakebetalt {
        let om_tilbakebetalingen = valider_tilbakebetaling(o, t);
        if !om_tilbakebetalingen.is_empty() {
            // Underskjemaene slår opp hver aksjonærs del, så delene må stemme først.
            feil.extend(om_tilbakebetalingen);
            return feil;
        }
    }
    for u in &o.utdelinger {
        feil.extend(valider_utdeling(o, u));
    }
    feil
}

/// Overkursen skal være betalt tilbake i inntektsåret, likt per aksje, og delene til
/// aksjonærene (post 28) skal til sammen være beløpet i post 13.
fn valider_tilbakebetaling(o: &Aksjonaerregisteroppgave, t: &OverkursTilbakebetalt) -> Vec<String> {
    let mut feil = Vec::new();
    let (s, aar) = (&o.selskap, o.regnskapsaar);
    if s.stiftelsesaar == aar {
        feil.push(tr!("Selskapet er stiftet i {aar} og har betalt tilbake overkurs samme år. Det lager ikke Ekorn oppgaven for.", aar));
    }
    if o.kapitalforhoyelse.is_some() {
        feil.push(tr!("Configen har både en kapitalforhøyelse og en tilbakebetaling av overkurs i {aar}. Ekorn lager ikke oppgaven for et år med begge.", aar));
    }
    if t.betalt.year() != aar {
        feil.push(tr!("Overkursen ble betalt tilbake {dato}, som ikke ligger i inntektsåret ({aar}). Tilbakebetalingen hører til oppgaven for året pengene gikk ut.", dato = t.betalt.format("%Y-%m-%d"), aar));
    }
    if t.belop <= 0.0 {
        feil.push(tr!("Tilbakebetalingen av overkurs må ha et beløp over 0."));
    }
    if t.per_aksjonaer.len() != o.aksjonaerer.len() {
        feil.push(tr!("overkurs_tilbakebetalt.per_aksjonaer skal ha ett beløp per aksjonær ({aksjonaerer}), men har {antall}.", aksjonaerer = o.aksjonaerer.len(), antall = t.per_aksjonaer.len()));
        return feil;
    }
    let sum: f64 = t.per_aksjonaer.iter().sum();
    if (sum - t.belop).abs() > 0.005 {
        feil.push(tr!("Delene i overkurs_tilbakebetalt.per_aksjonaer er til sammen {sum} kr, men beløpet er {belop} kr. Postene 13 og 28 i oppgaven skal stemme med hverandre.", sum = med_tusenskille(sum, 2), belop = med_tusenskille(t.belop, 2)));
    }
    let aksjer = o.totalt_antall_aksjer();
    if aksjer <= 0 || !feil.is_empty() {
        return feil;
    }
    for (a, del) in o.aksjonaerer.iter().zip(&t.per_aksjonaer) {
        let forventet = t.belop * a.antall_aksjer as f64 / aksjer as f64;
        // Ett øre slingringsmonn: beløpet fordeles på øret, og resten går til noen av aksjonærene.
        if (del - forventet).abs() > 0.011 {
            feil.push(tr!(
                "{navn} har {antall} av {aksjer} aksjer og skal ha {forventet} kr av overkursen som er betalt tilbake, men per_aksjonaer sier {del} kr. Ekorn støtter én aksjeklasse, så overkursen betales tilbake likt per aksje.",
                navn = a.navn,
                antall = a.antall_aksjer,
                aksjer,
                forventet = med_tusenskille(forventet, 2),
                del = med_tusenskille(*del, 2)
            ));
        }
    }
    feil
}

/// Kapitalforhøyelsen skal være registrert i inntektsåret, ha ett antall nye aksjer per
/// aksjonær, og de nye aksjene skal ha samme pålydende som de gamle.
fn valider_forhoyelse(o: &Aksjonaerregisteroppgave, k: &Kapitalforhoyelse) -> Vec<String> {
    let mut feil = Vec::new();
    let (s, aar) = (&o.selskap, o.regnskapsaar);
    if s.stiftelsesaar == aar {
        feil.push(tr!("Selskapet er stiftet i {aar} og har forhøyet aksjekapitalen samme år. Da skal både stiftelsen og forhøyelsen stå i post 9, og det lager ikke Ekorn.", aar));
    }
    if k.registrert.year() != aar {
        feil.push(tr!("Kapitalforhøyelsen ble registrert {dato}, som ikke ligger i inntektsåret ({aar}). De nye aksjene hører til oppgaven for året forhøyelsen ble registrert.", dato = k.registrert.format("%Y-%m-%d"), aar));
    }
    if k.nye_aksjer.len() != o.aksjonaerer.len() {
        feil.push(tr!("kapitalforhoyelse.nye_aksjer skal ha ett tall per aksjonær ({aksjonaerer}), men har {antall}.", aksjonaerer = o.aksjonaerer.len(), antall = k.nye_aksjer.len()));
        return feil;
    }
    for (a, nye) in o.aksjonaerer.iter().zip(&k.nye_aksjer) {
        if *nye < 0 {
            feil.push(tr!("Antall nye aksjer for {navn} kan ikke være negativt.", navn = a.navn));
        } else if *nye > a.antall_aksjer {
            feil.push(tr!("{navn} har fått {nye} nye aksjer i kapitalforhøyelsen, men eier bare {antall} aksjer 31.12.", navn = a.navn, nye, antall = a.antall_aksjer));
        }
    }
    let (nye, aksjer) = (k.antall_nye(), o.totalt_antall_aksjer());
    if nye <= 0 || k.aksjekapital <= 0.0 {
        feil.push(tr!("Kapitalforhøyelsen må ha nye aksjer og en økning i aksjekapitalen."));
    } else if nye >= aksjer || k.aksjekapital >= s.aksjekapital {
        feil.push(tr!("Kapitalforhøyelsen ({okning} kr, {nye} nye aksjer) kan ikke være hele aksjekapitalen ({aksjekapital} kr, {aksjer} aksjer): selskapet hadde aksjer før den.", okning = med_tusenskille(k.aksjekapital, 0), nye, aksjekapital = med_tusenskille(s.aksjekapital, 0), aksjer));
    } else if (k.aksjekapital * aksjer as f64 - s.aksjekapital * nye as f64).abs() > 0.5 {
        feil.push(tr!(
            "De nye aksjene skal ha samme pålydende som de gamle. Aksjene har {etter} kr i pålydende 31.12, mens forhøyelsen gir {nytt} kr per ny aksje. En forhøyelse som endrer pålydende, lager ikke Ekorn oppgaven for.",
            etter = per_aksje(s.aksjekapital / aksjer as f64),
            nytt = per_aksje(k.aksjekapital / nye as f64)
        ));
    }
    if k.overkurs < 0.0 || heltall(k.overkurs) > heltall(s.innbetalt_overkurs) {
        feil.push(tr!("Overkursen i kapitalforhøyelsen ({overkurs} kr) kan ikke være negativ eller større enn innbetalt overkurs i alt ({i_alt} kr).", overkurs = med_tusenskille(k.overkurs, 0), i_alt = med_tusenskille(s.innbetalt_overkurs, 0)));
    }
    feil
}

/// Post 8 oppgir utbytte per aksje for aksjeklassen og post 21 hver aksjonærs del. Med én
/// aksjeklasse må alle ha fått likt per aksje, ellers går ikke postene opp.
fn valider_utdeling(o: &Aksjonaerregisteroppgave, u: &Utdeling) -> Vec<String> {
    let mut feil = Vec::new();
    let aar = o.regnskapsaar;
    let deler = || o.aksjonaerer.iter().zip(&u.per_aksjonaer);
    for (a, del) in deler() {
        if *del < 0.0 {
            feil.push(tr!("Utbytte utbetalt for {navn} kan ikke være negativt.", navn = a.navn));
        }
    }
    let totalt = u.sum();
    if totalt <= 0.0 || !feil.is_empty() {
        return feil;
    }
    match u.dato {
        None => feil.push(tr!("Vedtaksdato for utbytte mangler. Skatteetaten krever datoen generalforsamlingen vedtok utbyttet når det er utbetalt utbytte (utbytte_vedtaksdato i config.yaml).")),
        Some(d) if d.year() != aar => feil.push(tr!("Vedtaksdatoen for utbytte ({dato}) må ligge i inntektsåret ({aar}). Aksjonærregisteroppgaven rapporterer utbytte vedtatt i løpet av året.", dato = d.format("%Y-%m-%d"), aar)),
        Some(_) => {}
    }
    // Aksjene den dagen utbyttet ble vedtatt: en kapitalforhøyelse senere i året teller ikke.
    let da = o.aksjer_ved(u.dato);
    let aksjer: i64 = da.iter().sum();
    if aksjer <= 0 {
        return feil;
    }
    let per = totalt / aksjer as f64;
    for ((a, del), antall) in deler().zip(&da) {
        let forventet = per * *antall as f64;
        // Én krone slingringsmonn for avrunding til hele kroner per aksjonær.
        if (del - forventet).abs() > 1.0 {
            feil.push(tr!(
                "Utbyttet til {navn} ({utbetalt} kr) stemmer ikke med aksjene. Med {per_aksje} kr per aksje og {aksjer} aksjer skulle det vært {forventet} kr. Ekorn støtter én aksjeklasse, så alle aksjonærer må ha fått like mye per aksje.",
                navn = a.navn,
                utbetalt = med_tusenskille(*del, 2),
                per_aksje = med_tusenskille(per, 6),
                aksjer = antall,
                forventet = med_tusenskille(forventet, 2)
            ));
        }
    }
    feil
}

/// Filene oppgaven består av, med filnavn: hovedskjemaet og ett underskjema per aksjonær.
/// En oppgave med feil bygges ikke. Da returneres feilene fra `valider`.
/// Filene inneholder fødselsnummer og skal aldri i git.
pub fn bygg_filer(o: &Aksjonaerregisteroppgave) -> Result<Vec<(String, String)>, Vec<String>> {
    let feil = valider(o);
    if !feil.is_empty() {
        return Err(feil);
    }
    let base = format!("aksjonaerregister_{}_{}", o.regnskapsaar, o.selskap.org_nummer);
    let mut filer = vec![(format!("{base}_hovedskjema.xml"), hovedskjema(o))];
    for (i, a) in o.aksjonaerer.iter().enumerate() {
        filer.push((format!("{base}_underskjema_{}.xml", i + 1), underskjema(i, a, o)));
    }
    Ok(filer)
}
