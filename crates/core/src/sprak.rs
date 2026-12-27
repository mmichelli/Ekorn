//! Språket appen snakker: bokmål eller engelsk.
//!
//! Teksten i koden er bokmål, og er selv nøkkelen: `tr!("{aar} er låst.", aar)` slår opp
//! den engelske utgaven i `sprak/en/*.txt` og fyller inn verdiene. Mangler en
//! oversettelse, vises bokmål. `tests/sprak.rs` sjekker at hver `tr!` i koden har en
//! oversettelse med de samme plassholderne, og at katalogen ikke har noe som ikke brukes.
//!
//! Det som går til myndighetene og til regnskapsføreren (regnskap.md, spesifikasjoner,
//! SAF-T, protokoll, config.yaml, innsendingsfilene og gjennomgangen) skrives alltid på
//! bokmål, og bruker ikke `tr!`. Se `docs/sprak.md`.
//!
//! Språket velges i denne rekkefølgen: `EKORN_SPRAK` (`nb` eller `en`), `language` i
//! look.json, så maskinens `LC_ALL`, `LC_MESSAGES` og `LANG`. Engelsk brukes bare når
//! maskinen er satt til engelsk; alt annet gir bokmål.

use std::cell::Cell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sprak {
    Nb,
    En,
}

impl Sprak {
    pub const ALLE: [Sprak; 2] = [Sprak::Nb, Sprak::En];

    pub fn kode(self) -> &'static str {
        match self {
            Sprak::Nb => "nb",
            Sprak::En => "en",
        }
    }

    /// Navnet på språket, på språket selv.
    pub fn navn(self) -> &'static str {
        match self {
            Sprak::Nb => "Norsk (bokmål)",
            Sprak::En => "English",
        }
    }

    pub fn fra_kode(kode: &str) -> Option<Sprak> {
        let k = kode.trim().to_ascii_lowercase();
        let k = k.split(['_', '-', '.', '@']).next().unwrap_or("");
        match k {
            "nb" | "no" | "nn" | "nob" | "nno" | "norsk" | "bokmål" | "bokmal" => Some(Sprak::Nb),
            "en" | "eng" | "english" | "engelsk" => Some(Sprak::En),
            _ => None,
        }
    }
}

/// Engelske navn på kommandoene: (engelsk, norsk).
pub const ENGELSKE_NAVN: [(&str, &str); 13] = [
    ("help", "hjelp"),
    ("language", "sprak"),
    ("accountant", "regnskapsforer"),
    ("letter", "brev"),
    ("guide", "foer"),
    ("receipts", "bilag"),
    ("minutes", "protokoll"),
    ("deadlines", "frister"),
    ("check", "sjekk"),
    ("review", "gjennomgang"),
    ("lock", "laas"),
    ("law", "lov"),
    ("doctor", "doktor"),
];

/// Miljøvariabelen som velger språk, foran alt annet.
pub const MILJO: &str = "EKORN_SPRAK";

/// 0: ikke valgt ennå, 1: bokmål, 2: engelsk.
static VALGT: AtomicU8 = AtomicU8::new(0);

thread_local! {
    /// For tester: et språk for bare denne tråden.
    static TRAAD: Cell<Option<Sprak>> = const { Cell::new(None) };
}

fn fra_maskinen() -> Sprak {
    for_utseende(&crate::utseende::Utseende::les(&crate::utseende::mappe()).0)
}

/// Språket et vindu med dette utseendet bruker: `EKORN_SPRAK` foran alt, så valget i
/// `look.json`, og ellers maskinens (`LC_ALL`, `LC_MESSAGES` eller `LANG`, den første som er
/// satt). Bokmål når ingenting sier engelsk.
pub fn for_utseende(u: &crate::utseende::Utseende) -> Sprak {
    let miljo = |navn: &str| std::env::var(navn).ok().filter(|v| !v.is_empty());
    if let Some(s) = miljo(MILJO).as_deref().and_then(Sprak::fra_kode) {
        return s;
    }
    if let Some(s) = Sprak::fra_kode(&u.language) {
        return s;
    }
    // Den første av disse som er satt, avgjør (slik maskinen selv gjør det).
    match ["LC_ALL", "LC_MESSAGES", "LANG"].iter().find_map(|n| miljo(n)) {
        Some(v) if Sprak::fra_kode(&v) == Some(Sprak::En) => Sprak::En,
        _ => Sprak::Nb,
    }
}

/// Språket som brukes nå.
pub fn naa() -> Sprak {
    if let Some(s) = TRAAD.with(Cell::get) {
        return s;
    }
    match VALGT.load(Ordering::Relaxed) {
        1 => Sprak::Nb,
        2 => Sprak::En,
        _ => {
            // Bokmål mens valget leses, så det å lese look.json ikke kan spørre om språket igjen.
            sett(Sprak::Nb);
            let s = fra_maskinen();
            sett(s);
            s
        }
    }
}

/// Bytter språk for hele programmet (innstillingene i appen).
pub fn sett(s: Sprak) {
    VALGT.store(if s == Sprak::En { 2 } else { 1 }, Ordering::Relaxed);
}

/// Kjører `f` med språket `s` i denne tråden, og setter det tilbake etterpå.
pub fn med<T>(s: Sprak, f: impl FnOnce() -> T) -> T {
    /// Setter språket tilbake også når `f` får panikk: testtråder brukes om igjen.
    struct Tilbake(Option<Sprak>);
    impl Drop for Tilbake {
        fn drop(&mut self) {
            let foer = self.0;
            TRAAD.with(|t| t.set(foer));
        }
    }
    let _tilbake = Tilbake(TRAAD.with(|t| t.replace(Some(s))));
    f()
}

/// Den engelske katalogen, én fil per område.
pub const KATALOG_EN: &[(&str, &str)] = &[
    ("felles", include_str!("../sprak/en/felles.txt")),
    ("vindu", include_str!("../sprak/en/vindu.txt")),
    ("terminal", include_str!("../sprak/en/terminal.txt")),
    ("veiviser", include_str!("../sprak/en/veiviser.txt")),
    ("kjerne", include_str!("../sprak/en/kjerne.txt")),
    ("import", include_str!("../sprak/en/import.txt")),
    ("sending", include_str!("../sprak/en/sending.txt")),
    ("assistent", include_str!("../sprak/en/assistent.txt")),
    ("lager", include_str!("../sprak/en/lager.txt")),
    ("regnskapsforer", include_str!("../sprak/en/regnskapsforer.txt")),
    ("skjema", include_str!("../sprak/en/skjema.txt")),
    ("doktor", include_str!("../sprak/en/doktor.txt")),
];

/// Leser en katalog: oppføringer skilt med en tom linje, hver med en `nb:`-linje og en
/// `en:`-linje. En tekst som går over flere linjer fortsetter på linjer som begynner med
/// to mellomrom; de settes sammen med linjeskift. Linjer som begynner med `#` er kommentarer.
pub fn les_katalog(tekst: &str) -> Result<Vec<(String, String)>, String> {
    let mut ut = Vec::new();
    let (mut nb, mut en): (Option<String>, Option<String>) = (None, None);
    let mut siste: Option<char> = None;
    let mut ferdig = |nb: &mut Option<String>, en: &mut Option<String>, linje: usize| -> Result<(), String> {
        match (nb.take(), en.take()) {
            (Some(n), Some(e)) => {
                ut.push((n, e));
                Ok(())
            }
            (None, None) => Ok(()),
            (Some(n), None) => Err(format!("linje {linje}: «{n}» mangler en en:-linje")),
            (None, Some(e)) => Err(format!("linje {linje}: «{e}» mangler en nb:-linje")),
        }
    };
    for (i, linje) in tekst.lines().enumerate() {
        if linje.starts_with('#') {
            continue;
        }
        if linje.trim().is_empty() {
            ferdig(&mut nb, &mut en, i + 1)?;
            siste = None;
        } else if let Some(r) = linje.strip_prefix("nb: ") {
            ferdig(&mut nb, &mut en, i + 1)?;
            nb = Some(r.to_string());
            siste = Some('n');
        } else if let Some(r) = linje.strip_prefix("en: ") {
            if en.is_some() || nb.is_none() {
                return Err(format!("linje {}: en:-linje uten nb:-linje foran", i + 1));
            }
            en = Some(r.to_string());
            siste = Some('e');
        } else if let Some(r) = linje.strip_prefix("  ") {
            let maal = match siste {
                Some('n') => nb.as_mut(),
                Some('e') => en.as_mut(),
                _ => None,
            };
            let Some(m) = maal else { return Err(format!("linje {}: fortsettelse uten tekst foran", i + 1)) };
            m.push('\n');
            m.push_str(r);
        } else {
            return Err(format!("linje {}: begynner verken med «nb: », «en: », to mellomrom eller #", i + 1));
        }
    }
    ferdig(&mut nb, &mut en, tekst.lines().count())?;
    Ok(ut)
}

fn engelsk() -> &'static HashMap<String, String> {
    static KART: OnceLock<HashMap<String, String>> = OnceLock::new();
    KART.get_or_init(|| {
        let mut kart = HashMap::new();
        for (navn, tekst) in KATALOG_EN {
            // Testene sier fra om en fil som ikke kan leses; appen viser da bokmål.
            for (nb, en) in les_katalog(tekst).unwrap_or_else(|e| {
                debug_assert!(false, "sprak/en/{navn}.txt: {e}");
                Vec::new()
            }) {
                kart.insert(nb, en);
            }
        }
        kart
    })
}

/// Teksten på språket som brukes nå. Bruk helst [`tr!`].
pub fn tr(nb: &str) -> String {
    match naa() {
        Sprak::Nb => nb.to_string(),
        Sprak::En => engelsk().get(nb).cloned().unwrap_or_else(|| nb.to_string()),
    }
}

/// Teksten på et bestemt språk.
pub fn tr_paa(s: Sprak, nb: &str) -> String {
    med(s, || tr(nb))
}

/// Har bokmålsteksten en engelsk utgave?
pub fn har_engelsk(nb: &str) -> bool {
    engelsk().contains_key(nb)
}

/// Bytter `{navn}` med verdiene. Doble krøllparenteser blir enkle, som i `format!`.
pub fn fyll_inn(tekst: &str, verdier: &[(&str, &dyn std::fmt::Display)]) -> String {
    let mut ut = String::with_capacity(tekst.len() + 16);
    let mut rest = tekst;
    while let Some(i) = rest.find(['{', '}']) {
        ut.push_str(&rest[..i]);
        let tegn = rest.as_bytes()[i];
        let etter = &rest[i + 1..];
        if etter.as_bytes().first() == Some(&tegn) {
            ut.push(tegn as char);
            rest = &etter[1..];
            continue;
        }
        if tegn == b'{' {
            if let Some(slutt) = etter.find('}') {
                let navn = &etter[..slutt];
                if let Some((_, v)) = verdier.iter().find(|(n, _)| *n == navn) {
                    ut.push_str(&v.to_string());
                    rest = &etter[slutt + 1..];
                    continue;
                }
            }
        }
        ut.push(tegn as char);
        rest = etter;
    }
    ut.push_str(rest);
    ut
}

/// Plassholderne i en tekst, sortert og uten like: `{aar} og {aar}` gir `["aar"]`.
pub fn plassholdere(tekst: &str) -> Vec<String> {
    let uten = tekst.replace("{{", "").replace("}}", "");
    let mut ut: Vec<String> = uten.split('{').skip(1).filter_map(|d| d.split_once('}')).map(|(n, _)| n.to_string()).filter(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')).collect();
    ut.sort();
    ut.dedup();
    ut
}

/// Teksten på språket som brukes nå, med verdiene fylt inn.
///
/// ```
/// use ekorn_core::tr;
/// let aar = 2025;
/// assert_eq!(tr!("{aar} er låst.", aar), "2025 er låst.");
/// assert_eq!(tr!("{n} linjer", n = 3), "3 linjer");
/// ```
#[macro_export]
macro_rules! tr {
    ($tekst:literal) => {
        $crate::sprak::fyll_inn(&$crate::sprak::tr($tekst), &[])
    };
    ($tekst:literal, $($navn:ident $(= $verdi:expr)?),+ $(,)?) => {
        $crate::sprak::fyll_inn(&$crate::sprak::tr($tekst), &[$((stringify!($navn), &$crate::tr!(@verdi $navn $(= $verdi)?) as &dyn ::std::fmt::Display)),+])
    };
    (@verdi $navn:ident) => { $navn };
    (@verdi $navn:ident = $verdi:expr) => { $verdi };
}

/// Merker en tekst i en fast tabell for oversettelse, uten å oversette den der den står
/// (som `N_` i gettext). Vis den med [`tr`] der den brukes.
#[macro_export]
macro_rules! n_ {
    ($tekst:literal) => {
        $tekst
    };
}
