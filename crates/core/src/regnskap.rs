//! Leser tabellene i `<år>/regnskap.md`.

use std::path::Path;

/// Balanselinjene i den låste modellen: (nøkkel i låsen, start på etiketten i tabellen).
pub const BALANSELINJER: [(&str, &str); 23] = [
    ("utsatt_skattefordel", "utsatt skattefordel"),
    ("aksjer_i_datterselskap", "aksjer i datterselskap"),
    ("investeringer_i_tilknyttet_selskap", "investeringer i tilknyttet selskap"),
    ("andre_aksjer", "andre aksjer"),
    ("laan_til_foretak_i_samme_konsern", "lån til foretak i samme konsern"),
    ("laan_til_tilknyttet_selskap", "lån til tilknyttet selskap"),
    ("andre_langsiktige_fordringer", "andre langsiktige fordringer"),
    ("markedsbaserte_aksjer", "markedsbaserte aksjer"),
    ("bankinnskudd", "bankinnskudd"),
    ("innskudd_hos_megler", "innskudd hos megler"),
    ("kortsiktige_fordringer", "kortsiktige fordringer"),
    ("sum_eiendeler", "sum eiendeler"),
    ("aksjekapital", "aksjekapital"),
    ("overkursfond", "overkursfond"),
    ("annen_egenkapital", "annen egenkapital"),
    ("laan_fra_aksjonaer", "lån fra aksjonær"),
    ("andre_langsiktige_laan", "andre langsiktige lån"),
    ("gjeld_til_kredittinstitusjoner", "gjeld til kredittinstitusjoner"),
    ("paaloepte_renter", "påløpte renter"),
    ("leverandoergjeld", "leverandørgjeld"),
    ("betalbar_skatt", "betalbar skatt"),
    ("avsatt_utbytte", "avsatt utbytte"),
    ("sum_egenkapital_og_gjeld", "sum egenkapital og gjeld"),
];

pub fn norm(s: &str) -> String {
    s.replace('*', "").split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// Et beløp i en tabellcelle, i øre. `None` hvis cella ikke er et tall.
pub fn til_ore(celle: &str) -> Option<i64> {
    if !mellomrom_er_tusenskiller(celle) {
        return None;
    }
    let mut s: String = celle
        .replace('*', "")
        .replace("kr", "")
        .replace(['−', '–'], "-")
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '\u{a0}' && *c != '\u{202f}')
        .collect();
    // «6.250,-» er en vanlig skrivemåte for hele kroner.
    if let Some(uten) = s.strip_suffix(",-") {
        s = uten.to_string();
    }
    if matches!(s.as_str(), "" | "-" | "..." | "…" | "—") {
        return None;
    }
    if s.contains(',') {
        s = s.replace('.', "").replace(',', ".");
    } else if er_tusenskilt(&s) {
        s = s.replace('.', "");
    }
    let (negativ, tall) = match s.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, s.as_str()),
    };
    let (hele, des) = tall.split_once('.').unwrap_or((tall, ""));
    if hele.is_empty() || !hele.bytes().all(|b| b.is_ascii_digit()) || !des.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if des.len() > 2 || hele.len() > 13 {
        return None;
    }
    let ore = hele.parse::<i64>().ok()?.checked_mul(100)?.checked_add(format!("{des:0<2}").parse::<i64>().ok()?)?;
    Some(if negativ { -ore } else { ore })
}

/// Største beløp Ekorn regner med, i øre: 13 sifre i kroner. Også summen av alle beløpene i
/// en bankeksport holdes under dette, så ingen sum i regnskapet kan gå over.
pub const MAKS_ORE: i64 = 1_000_000_000_000_000 - 1;

/// «1.234.567»: punktum som tusenskille, uten desimaler.
/// Mellomrom inne i et tall skal dele det i grupper på tre sifre («50 000»). «50 0000» er
/// en skrivefeil, ikke et beløp.
fn mellomrom_er_tusenskiller(celle: &str) -> bool {
    let rent = celle.replace('*', "").replace("kr", "").replace(['\u{a0}', '\u{202f}'], " ");
    let heltall = rent.trim().split(',').next().unwrap_or("").trim().trim_start_matches(['-', '−', '–']).trim().to_string();
    let grupper: Vec<&str> = heltall.split(' ').filter(|g| !g.is_empty()).collect();
    if grupper.len() < 2 || !grupper.iter().all(|g| g.bytes().all(|b| b.is_ascii_digit())) {
        return true;
    }
    (1..=3).contains(&grupper[0].len()) && grupper[1..].iter().all(|g| g.len() == 3)
}

fn er_tusenskilt(s: &str) -> bool {
    let t = s.strip_prefix('-').unwrap_or(s);
    let deler: Vec<&str> = t.split('.').collect();
    deler.len() > 1
        && (1..=3).contains(&deler[0].len())
        && deler.iter().all(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
        && deler[1..].iter().all(|d| d.len() == 3)
}

pub type Rader = Vec<Vec<String>>;

/// Tabellradene under hver overskrift, i rekkefølgen de står.
pub fn les_tabeller(tekst: &str) -> Vec<(String, Rader)> {
    let mut ut: Vec<(String, Rader)> = Vec::new();
    let mut seksjon = String::new();
    for linje in tekst.lines() {
        let hasj = linje.bytes().take_while(|b| *b == b'#').count();
        if (1..=4).contains(&hasj) && linje[hasj..].starts_with(char::is_whitespace) {
            seksjon = norm(&linje[hasj..]);
            continue;
        }
        let linje = linje.trim();
        if !linje.starts_with('|') {
            continue;
        }
        let celler: Vec<String> = linje.trim_matches('|').split('|').map(|c| c.trim().to_string()).collect();
        let skille = |c: &str| {
            let k = c.trim_start_matches(':').trim_end_matches(':');
            !k.is_empty() && k.bytes().all(|b| b == b'-')
        };
        if celler.iter().any(|c| !c.is_empty()) && celler.iter().filter(|c| !c.is_empty()).all(|c| skille(c)) {
            continue;
        }
        match ut.iter_mut().find(|(n, _)| *n == seksjon) {
            Some((_, rader)) => rader.push(celler),
            None => ut.push((seksjon.clone(), vec![celler])),
        }
    }
    ut
}

pub(crate) fn finn_seksjon(tabeller: &[(String, Rader)], start: &str) -> Rader {
    tabeller.iter().find(|(n, _)| n.starts_with(start)).map(|(_, r)| r.clone()).unwrap_or_default()
}

pub(crate) fn tall(rader: &Rader, kol: usize, prefiks: &str) -> Option<i64> {
    let rad = rader.iter().find(|r| r.first().is_some_and(|c| norm(c).starts_with(prefiks)))?;
    til_ore(rad.get(kol)?)
}

/// Radene i balansen for et lån fra aksjonær og et lån fra et annet selskap som står under
/// kortsiktig gjeld.
pub(crate) const LAAN_KORTSIKTIG_RAD: &str = "Lån fra aksjonær (kortsiktig)";
pub(crate) const SELSKAPSLAAN_KORTSIKTIG_RAD: &str = "Lån fra selskap (kortsiktig)";

/// Tallet for et felt i balansen. Et lån står på én rad under langsiktig gjeld eller en annen
/// under kortsiktig, og på begge det året det skifter plass: da står årets tall på den ene og
/// fjorårets på den andre, og feltet er summen i hver kolonne.
pub(crate) fn balansetall(rader: &Rader, kol: usize, felt: &str, prefiks: &str) -> Option<i64> {
    let kort = norm(match felt {
        "laan_fra_aksjonaer" => LAAN_KORTSIKTIG_RAD,
        "andre_langsiktige_laan" => SELSKAPSLAAN_KORTSIKTIG_RAD,
        _ => return tall(rader, kol, prefiks),
    });
    let er_lang = |c: &String| {
        let n = norm(c);
        n.starts_with(prefiks) && !n.starts_with(&kort)
    };
    let lang = rader.iter().find(|r| r.first().is_some_and(er_lang)).and_then(|r| til_ore(r.get(kol)?));
    match (lang, tall(rader, kol, &kort)) {
        (None, None) => None,
        (lang, kort) => Some(lang.unwrap_or(0) + kort.unwrap_or(0)),
    }
}

/// Om lånet står på raden `rad` under kortsiktig gjeld: i år (kolonne 1) eller i fjor (kolonne 2).
pub(crate) fn er_kortsiktig(balanse: &Rader, kol: usize, rad: &str) -> bool {
    tall(balanse, kol, &norm(rad)).is_some_and(|v| v != 0)
}

fn balansetabell(sti: &Path) -> Result<Rader, String> {
    let tekst = std::fs::read_to_string(sti).map_err(|e| crate::tr!("Kunne ikke lese {fil}: {e}", fil = sti.display(), e))?;
    let tab = les_tabeller(&tekst);
    let mut b = finn_seksjon(&tab, "eiendeler");
    b.extend(finn_seksjon(&tab, "egenkapital og gjeld"));
    if b.is_empty() {
        return Err(crate::tr!("{fil} mangler balansetabellene.", fil = sti.display()));
    }
    Ok(b)
}

/// Utgående balanse (årets kolonne), i øre.
pub fn utgaaende_balanse(sti: &Path) -> Result<Vec<(&'static str, i64)>, String> {
    let b = balansetabell(sti)?;
    Ok(BALANSELINJER.iter().map(|(k, p)| (*k, balansetall(&b, 1, k, p).unwrap_or(0))).collect())
}

/// Inngående balanse (fjorårskolonnen). `None` hvis regnskapet ikke har fjorårstall.
pub fn inngaaende_balanse(sti: &Path) -> Result<Option<Vec<(&'static str, i64)>>, String> {
    let b = balansetabell(sti)?;
    if tall(&b, 2, "bankinnskudd").is_none() {
        return Ok(None);
    }
    Ok(Some(BALANSELINJER.iter().map(|(k, p)| (*k, balansetall(&b, 2, k, p).unwrap_or(0))).collect()))
}

/// «67 413 kr», med øre bare når det er øre.
pub fn kr(ore: i64) -> String {
    let (hele, rest) = (ore.abs() / 100, ore.abs() % 100);
    let siffer = hele.to_string();
    let mut tekst = String::new();
    for (i, c) in siffer.chars().enumerate() {
        if i > 0 && (siffer.len() - i) % 3 == 0 {
            tekst.push(' ');
        }
        tekst.push(c);
    }
    let ore_del = if rest > 0 { format!(",{rest:02}") } else { String::new() };
    format!("{}{tekst}{ore_del} kr", if ore < 0 { "-" } else { "" })
}

#[cfg(test)]
mod tester {
    use super::*;

    #[test]
    fn belop() {
        assert_eq!(til_ore("67 413"), Some(6_741_300));
        assert_eq!(til_ore("**-1 234,50 kr**"), Some(-123_450));
        assert_eq!(til_ore("1.234.567"), Some(123_456_700));
        assert_eq!(til_ore("−50"), Some(-5000));
        assert_eq!(til_ore("12.5"), Some(1250));
        assert_eq!(til_ore("-"), None);
        assert_eq!(til_ore("tekst"), None);
        // Et beløp med flere enn 13 sifre i kroner er ikke et beløp, og går aldri rundt.
        assert_eq!(til_ore("9999999999999,99"), Some(999_999_999_999_999));
        assert_eq!(til_ore("92233720368547758"), None);
        assert_eq!(til_ore("-92233720368547758,07"), None);
        assert_eq!(kr(6_741_300), "67 413 kr");
        assert_eq!(kr(-123_450), "-1 234,50 kr");
        assert_eq!(kr(0), "0 kr");
    }

    #[test]
    fn tabeller() {
        let t = les_tabeller("## Eiendeler\n| Post | 2025 | 2024 |\n|---|--:|--:|\n| **Bankinnskudd** | 67 413 | 100 |\n");
        assert_eq!(t[0].0, "eiendeler");
        assert_eq!(t[0].1.len(), 2);
        assert_eq!(tall(&t[0].1, 1, "bankinnskudd"), Some(6_741_300));
        assert_eq!(tall(&t[0].1, 2, "bankinnskudd"), Some(10_000));
    }
}
