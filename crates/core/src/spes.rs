//! Bokføringsspesifikasjon, kontospesifikasjon og transaksjoner med eier i lesbar
//! form (bokføringsloven § 5 og § 13, bokføringsforskriften § 3-1).

use crate::modell::{Hendelse, KONTOER};
use crate::regnskap::kr;
use crate::saft::{bilagsliste, kontonavn};
use crate::spor::Sjekk;

fn tall(ore: i64) -> String {
    if ore == 0 { String::new() } else { kr(ore).trim_end_matches(" kr").to_string() }
}

fn eierart(h: &Hendelse) -> Option<&'static str> {
    match h {
        Hendelse::InnskuddEier { .. } => Some("Lån fra aksjonær, innskudd"),
        Hendelse::Kapitalforhoyelse { .. } => Some("Kapitalforhøyelse, innbetalt aksjeinnskudd"),
        Hendelse::OverkursTilbakebetalt { .. } => Some("Overkurs, tilbakebetalt til aksjonærene"),
        Hendelse::NedbetalingLaan { .. } => Some("Lån fra aksjonær, nedbetaling"),
        Hendelse::UtbetalingAvsetning { .. } => Some("Utbytte, utbetaling av avsetning"),
        Hendelse::UtbytteVedtatt { .. } => Some("Utbytte, vedtatt og utbetalt i året"),
        Hendelse::UtbytteVedtattUbetalt { .. } => Some("Utbytte, vedtatt i året og ikke betalt"),
        _ => None,
    }
}

/// Innholdet i `<år>/spesifikasjoner.md`.
pub fn bygg(s: &Sjekk) -> Result<String, String> {
    let bilag = bilagsliste(s)?;
    let aar = s.aar;
    let (ib, ub) = (&s.tilstander[0].saldo, &s.tilstander[s.tilstander.len() - 1].ub);
    let mut ut: Vec<String> = vec![
        format!("# Spesifikasjoner {aar}, {}", s.navn),
        String::new(),
        "Laget av Ekorn fra hovedboken bokføringsmodellen førte. Ikke rediger for hånd: rett `regnskap.md` og kjør sjekken på nytt.".into(),
        String::new(),
        "## Bokføringsspesifikasjon".into(),
        String::new(),
        "| Bilag | Dato | Dokumentasjon | Tekst | Konto | Debet | Kredit |".into(),
        "|--:|---|---|---|---|--:|--:|".into(),
    ];
    for b in &bilag {
        for (konto, v) in &b.linjer {
            ut.push(format!("| {} | {} | {} | {} | {konto} {} | {} | {} |", b.nr, b.dato, b.referanse, b.tekst, kontonavn(*konto), tall((*v).max(0)), tall((-*v).max(0))));
        }
    }
    ut.extend([String::new(), "## Kontospesifikasjon".into(), String::new()]);
    for k in KONTOER {
        let (inn, utg) = (ib.get(&k).copied().unwrap_or(0), ub.get(&k).copied().unwrap_or(0));
        let poster: Vec<(&crate::saft::Bilag, i64)> = bilag.iter().flat_map(|b| b.linjer.iter().filter(|(konto, _)| *konto == k).map(move |(_, v)| (b, *v))).collect();
        if poster.is_empty() && inn == 0 && utg == 0 {
            continue;
        }
        ut.extend([format!("### {k} {}", kontonavn(k)), String::new(), "| Bilag | Dato | Dokumentasjon | Tekst | Debet | Kredit | Saldo |".into(), "|--:|---|---|---|--:|--:|--:|".into(), format!("| | {aar}-01-01 | | Inngående saldo | | | {} |", kr(inn))]);
        let mut saldo = inn;
        for (b, v) in poster {
            saldo += v;
            ut.push(format!("| {} | {} | {} | {} | {} | {} | {} |", b.nr, b.dato, b.referanse, b.tekst, tall(v.max(0)), tall((-v).max(0)), kr(saldo)));
        }
        ut.extend([format!("| | {aar}-12-31 | | Utgående saldo | | | {} |", kr(utg)), String::new()]);
        if saldo != utg {
            return Err(crate::tr!("Konto {konto}: postene summerer seg til {sum}, men modellen har utgående saldo {saldo}. Spesifikasjonene er ikke skrevet.", konto = k, sum = kr(saldo), saldo = kr(utg)));
        }
    }
    ut.extend([
        "## Transaksjoner med eier".into(),
        String::new(),
        "Innskudd, nedbetaling av lån og utbytte. Selskapet har ikke uttak av eiendeler eller tjenester til eier i den låste modellen.".into(),
        String::new(),
        "| Bilag | Dato | Dokumentasjon | Art | Beløp |".into(),
        "|--:|---|---|---|--:|".into(),
    ]);
    let mut noen = false;
    for b in &bilag {
        if let Some(art) = eierart(&b.hendelse) {
            noen = true;
            ut.push(format!("| {} | {} | {} | {art} | {} |", b.nr, b.dato, b.referanse, kr(b.linjer.iter().map(|(_, v)| *v).max().unwrap_or(0))));
        }
    }
    if !noen {
        ut.push("| | | | Ingen | |".into());
    }
    Ok(ut.join("\n") + "\n")
}
