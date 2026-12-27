//! Fila fra banken: CSV eller camt.053, og avtrykkene som kjenner igjen en linje.

use super::*;

// --- Bankeksporten -------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Banklinje {
    /// Radnummer i eksporten, fra 1 (overskriften teller ikke).
    pub nr: usize,
    /// ISO-dato.
    pub dato: String,
    pub beskrivelse: String,
    /// Øre, positivt inn og negativt ut.
    pub belop: i64,
}

pub(crate) fn csv_felt(linje: &str, skille: char) -> Option<Vec<String>> {
    let (mut felt, mut naa, mut i_sitat) = (Vec::new(), String::new(), false);
    let mut tegn = linje.chars().peekable();
    while let Some(c) = tegn.next() {
        match c {
            '"' if i_sitat && tegn.peek() == Some(&'"') => {
                naa.push('"');
                tegn.next();
            }
            '"' => i_sitat = !i_sitat,
            c if c == skille && !i_sitat => felt.push(std::mem::take(&mut naa)),
            c => naa.push(c),
        }
    }
    if i_sitat {
        return None;
    }
    felt.push(naa);
    Some(felt.into_iter().map(|f| f.trim().to_string()).collect())
}

pub fn iso_dato(s: &str) -> Option<String> {
    let s = s.trim();
    // «15. juni 2026» (og engelsk «15 June 2026») skrives om til 15.6.2026 før den leses.
    const MAANEDER: [&str; 12] = ["januar", "februar", "mars", "april", "mai", "juni", "juli", "august", "september", "oktober", "november", "desember"];
    const MONTHS: [&str; 12] = ["january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december"];
    let med_navn = {
        let deler: Vec<&str> = s.split_whitespace().collect();
        match deler.as_slice() {
            [dag, maaned, aar] => {
                let m = maaned.to_lowercase();
                MAANEDER.iter().position(|x| *x == m).or_else(|| MONTHS.iter().position(|x| *x == m)).map(|i| format!("{}.{}.{aar}", dag.trim_end_matches('.'), i + 1))
            }
            _ => None,
        }
    };
    let s = med_navn.as_deref().unwrap_or(s);
    let dato = ["%Y-%m-%d", "%d.%m.%Y", "%d/%m/%Y"].iter().find_map(|f| chrono::NaiveDate::parse_from_str(s, f).ok()).filter(|d| chrono::Datelike::year(d) > 1900)?;
    Some(dato.format("%Y-%m-%d").to_string())
}

/// Er teksten en XML-fil, slik bankene leverer kontoutskrifter til regnskapssystemer?
pub fn er_xml(tekst: &str) -> bool {
    tekst.trim_start_matches('\u{feff}').trim_start().starts_with('<')
}

/// Gjør en kontoutskrift i ISO 20022 (camt.053) om til Ekorns egen bankeksport:
/// `dato,beskrivelse,belop`, med årets bokførte poster. Det som utelates (ikke bokført,
/// utenfor året) sies i merknadene. Alt som ikke kan leses sikkert (annen valuta, ukjent
/// retning, ugyldig beløp, to kontoer, en utskrift som ikke går opp) stopper importen.
pub fn camt053_til_csv(xml: &str, aar: i32) -> Result<(String, Vec<String>), String> {
    let dok = roxmltree::Document::parse(xml.trim_start_matches('\u{feff}')).map_err(|e| tr!("Fila kan ikke leses som XML ({feil}).", feil = e))?;
    fn barn<'a, 'i>(n: roxmltree::Node<'a, 'i>, navn: &str) -> Option<roxmltree::Node<'a, 'i>> {
        n.children().find(|c| c.tag_name().name() == navn)
    }
    fn foerste_tekst<'a>(n: roxmltree::Node<'a, '_>) -> &'a str {
        n.descendants().filter_map(|c| c.text()).map(str::trim).find(|t| !t.is_empty()).unwrap_or("")
    }
    /// Et beløp uten fortegn, i øre.
    fn ore(belop: &str) -> Option<i64> {
        let (kr, des) = belop.split_once('.').unwrap_or((belop, ""));
        if kr.is_empty() || kr.len() > 13 || des.len() > 2 || belop.ends_with('.') || !kr.chars().chain(des.chars()).all(|c| c.is_ascii_digit()) {
            return None;
        }
        Some(kr.parse::<i64>().ok()? * 100 + format!("{des:0<2}").parse::<i64>().ok()?)
    }
    let under = |n: roxmltree::Node, navn: &str| n.descendants().filter(|c| c.tag_name().name() == navn).filter_map(|c| c.text()).map(|t| t.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|t| !t.is_empty()).collect::<Vec<String>>();
    if !dok.descendants().any(|n| n.tag_name().name() == "BkToCstmrStmt") {
        return Err(tr!("Fila er XML, men ikke en kontoutskrift i formatet camt.053 (BkToCstmrStmt). Be banken om kontoutskriften i camt.053, eller last ned transaksjonene som CSV."));
    }
    // Én konto per regnskap: to kontoer i samme fil skal ikke flyte sammen.
    let utskrifter: Vec<roxmltree::Node> = dok.descendants().filter(|n| n.tag_name().name() == "Stmt").collect();
    let mut kontoer: Vec<String> = utskrifter.iter().filter_map(|s| barn(*s, "Acct")).filter_map(|a| barn(a, "Id")).map(|i| foerste_tekst(i).to_string()).filter(|k| !k.is_empty()).collect();
    kontoer.sort();
    kontoer.dedup();
    if kontoer.len() > 1 {
        return Err(if kontoer.len() == 2 {
            tr!("Fila har utskrifter for to kontoer. Ekorn fører én bankkonto: hent en utskrift for bare den kontoen. Har selskapet flere kontoer, er det utenfor det Ekorn kan føre i dag.")
        } else {
            tr!("Fila har utskrifter for {n} kontoer. Ekorn fører én bankkonto: hent en utskrift for bare den kontoen. Har selskapet flere kontoer, er det utenfor det Ekorn kan føre i dag.", n = kontoer.len())
        });
    }
    let mut rader: Vec<(String, String, i64)> = Vec::new();
    let (mut ikke_bokfoert, mut utenfor, mut sum_alle) = (0, 0, 0i64);
    for (n, post) in dok.descendants().filter(|n| n.tag_name().name() == "Ntry").enumerate() {
        let tekst = |navn: &str| barn(post, navn).and_then(|c| c.text()).map(str::trim).unwrap_or("");
        // Status står som <Sts>BOOK</Sts> i eldre versjoner og <Sts><Cd>BOOK</Cd></Sts> i nyere.
        if barn(post, "Sts").map(foerste_tekst).unwrap_or("") != "BOOK" {
            ikke_bokfoert += 1;
            continue;
        }
        let dato = barn(post, "BookgDt").or_else(|| barn(post, "ValDt")).map(foerste_tekst).and_then(|d| d.get(..10)).unwrap_or("");
        let hvor = tr!("Post {n} ({dato})", n = n + 1, dato);
        if chrono::NaiveDate::parse_from_str(dato, "%Y-%m-%d").is_err() {
            return Err(tr!("Post {n} mangler en gyldig bokføringsdato (BookgDt).", n = n + 1));
        }
        let belop_node = barn(post, "Amt").ok_or_else(|| tr!("{hvor} mangler beløp (Amt).", hvor))?;
        let valuta = belop_node.attribute("Ccy").unwrap_or("");
        if valuta.is_empty() {
            return Err(tr!("{hvor} sier ikke hvilken valuta beløpet er i. Ekorn fører bare kontoer i norske kroner.", hvor));
        }
        if valuta != "NOK" {
            return Err(tr!("{hvor} er i {valuta}. Ekorn fører bare kontoer i norske kroner: en valutakonto er utenfor det Ekorn fører.", hvor, valuta));
        }
        let belop = belop_node.text().map(str::trim).unwrap_or("");
        let Some(oere) = ore(belop) else { return Err(tr!("{hvor} har et beløp Ekorn ikke kan lese: «{belop}».", hvor, belop)) };
        // CdtDbtInd er retningen pengene faktisk gikk, også for en tilbakeføring (RvslInd).
        let inn = match tekst("CdtDbtInd") {
            "CRDT" => true,
            "DBIT" => false,
            annet => return Err(tr!("{hvor} sier ikke om pengene gikk inn eller ut (CdtDbtInd er «{annet}»).", hvor, annet)),
        };
        let med_fortegn = if inn { oere } else { -oere };
        sum_alle = sum_alle.checked_add(med_fortegn).ok_or_else(|| tr!("Bankeksporten har beløp som til sammen er større enn Ekorn regner med (13 sifre i kroner). Kontroller fila."))?;
        if oere == 0 {
            return Err(tr!("{hvor} har beløpet 0. Det er ikke en transaksjon: be banken om en utskrift uten slike poster, eller last ned transaksjonene som CSV.", hvor));
        }
        if !dato.starts_with(&format!("{aar}-")) {
            utenfor += 1;
            continue;
        }
        // Teksten eieren kjenner igjen: bankens egen tekst, meldingen, og motparten.
        let mut deler = under(post, "AddtlNtryInf");
        deler.extend(under(post, "Ustrd"));
        let motpart = if inn { "Dbtr" } else { "Cdtr" };
        deler.extend(post.descendants().filter(|c| c.tag_name().name() == motpart).flat_map(|c| c.children().filter(|x| x.tag_name().name() == "Nm").filter_map(|x| x.text()).map(|t| t.trim().to_string()).collect::<Vec<_>>()).filter(|t| !t.is_empty()));
        deler.dedup();
        let mut beskrivelse = deler.join(" ");
        if beskrivelse.is_empty() {
            // Står i bankeksport.csv og videre i regnskap.md: alltid bokmål.
            beskrivelse = "Uten tekst fra banken".into();
        }
        rader.push((dato.to_string(), beskrivelse, med_fortegn));
    }
    let mut merknader = Vec::new();
    // Utskriftens egen kontroll: inngående saldo pluss alle bokførte poster skal gi utgående.
    if utskrifter.len() == 1 {
        let saldo = |slag: &str| -> Option<i64> {
            let b = barn(utskrifter[0], "Bal").into_iter().chain(utskrifter[0].children().filter(|c| c.tag_name().name() == "Bal")).find(|b| under(*b, "Cd").first().is_some_and(|c| c == slag))?;
            let belop = ore(barn(b, "Amt")?.text()?.trim())?;
            Some(if barn(b, "CdtDbtInd").and_then(|c| c.text()).map(str::trim) == Some("DBIT") { -belop } else { belop })
        };
        if let (Some(inn), Some(ut)) = (saldo("OPBD"), saldo("CLBD")) {
            if inn.checked_add(sum_alle) != Some(ut) {
                return Err(tr!("Utskriften henger ikke sammen: inngående saldo pluss de bokførte postene gir ikke utgående saldo. Det mangler poster i fila. Hent utskriften på nytt fra banken."));
            }
            merknader.push(tr!("Utskriften henger sammen: inngående saldo pluss postene gir utgående saldo."));
        }
    }
    match ikke_bokfoert {
        0 => {}
        1 => merknader.push(tr!("1 post i utskriften er ikke bokført av banken ennå (reservert eller til orientering), og er ikke tatt med.")),
        n => merknader.push(tr!("{n} poster i utskriften er ikke bokført av banken ennå (reservert eller til orientering), og er ikke tatt med.", n)),
    }
    match utenfor {
        0 => {}
        1 => merknader.push(tr!("1 post er datert utenfor {aar}, og er ikke tatt med.", aar)),
        n => merknader.push(tr!("{n} poster er datert utenfor {aar}, og er ikke tatt med.", n, aar)),
    }
    if rader.is_empty() {
        return Err(if utenfor > 0 { tr!("Kontoutskriften har ingen bokførte poster i {aar}.", aar) } else { tr!("Kontoutskriften har ingen bokførte poster.") });
    }
    let mut ut = String::from("dato,beskrivelse,belop\n");
    for (dato, tekst, oere) in rader {
        let tekst = if tekst.contains([',', '"', ';']) { format!("\"{}\"", tekst.replace('"', "\"\"")) } else { tekst };
        ut += &format!("{dato},{tekst},{}{}.{:02}\n", if oere < 0 { "-" } else { "" }, oere.abs() / 100, oere.abs() % 100);
    }
    Ok((ut, merknader))
}

/// Leser `<år>/bankeksport.csv`: kolonnene `dato`, `beskrivelse` og `belop` (eller `beløp`),
/// skilt med komma eller semikolon. Andre kolonner, som `folio_id`, ignoreres. Alt som ikke
/// kan leses entydig er en feil med linjenummer: en linje hoppes aldri over i stillhet.
pub fn les_bankeksport(csv: &str, aar: i32) -> Result<Vec<Banklinje>, String> {
    let csv = csv.trim_start_matches('\u{feff}');
    // Et regneark eller en PDF er ikke tekst, og første «linje» ville blitt uleselige tegn.
    let start = csv.trim_start();
    if let Some(slag) = [("PK\u{3}\u{4}", "Excel"), ("%PDF", "PDF"), ("\u{d0}\u{cf}\u{11}", "Excel")].iter().find(|(m, _)| start.starts_with(m)).map(|(_, s)| *s) {
        return Err(tr!("Dette er en {slag}-fil, ikke en CSV-fil. Last ned transaksjonene på nytt i nettbanken og velg CSV (noen banker kaller det «tekstfil» eller «semikolonseparert»).", slag));
    }
    let mut linjer = csv.lines().enumerate().filter(|(_, l)| !l.trim().is_empty());
    let Some((_, hode)) = linjer.next() else { return Err(tr!("Bankeksporten er tom. Last ned transaksjonene for året fra nettbanken på nytt.")) };
    let skille = if hode.contains(';') { ';' } else { ',' };
    let kolonner: Vec<String> = csv_felt(hode, skille).unwrap_or_default().iter().map(|k| norm(k).replace('ø', "o")).collect();
    // Bankene kaller kolonnene forskjellig. Første treff i hver liste brukes.
    let finn = |navn: &[&str]| navn.iter().find_map(|n| kolonner.iter().position(|k| k == n));
    let forste = kolonner.join(&skille.to_string());
    let mangler = |hva: String| tr!("Bankeksporten mangler en kolonne for {hva}. Første linje er «{forste}». Ekorn leser «dato», «beskrivelse» (eller «tekst», «forklaring») og «belop» (eller én kolonne for inn og én for ut).", hva, forste);
    let k_dato = finn(&["dato", "bokfort", "bokforingsdato", "bokfort dato", "utfort dato", "rentedato"]).ok_or_else(|| mangler(tr!("datoen")))?;
    let k_tekst = finn(&["beskrivelse", "tekst", "forklaring", "melding", "transaksjonstekst", "transaksjonstype"]).ok_or_else(|| mangler(tr!("beskrivelsen")))?;
    let k_belop = finn(&["belop", "belop i nok", "belop nok"]);
    let k_inn = finn(&["inn", "inn pa konto", "inn på konto", "innskudd", "kredit"]);
    let k_ut = finn(&["ut", "ut av konto", "ut fra konto", "uttak", "debet"]);
    if k_belop.is_none() && (k_inn.is_none() || k_ut.is_none()) {
        return Err(mangler(tr!("beløpet")));
    }
    let mut ut = Vec::new();
    for (i, linje) in linjer {
        let hvor = tr!("Bankeksporten, linje {n}", n = i + 1);
        let felt = csv_felt(linje, skille).ok_or_else(|| tr!("{hvor}: et anførselstegn er ikke lukket. Rett linja i fila.", hvor))?;
        if felt.len() != kolonner.len() {
            return Err(tr!("{hvor}: har {felt} felt, men overskriften har {kolonner}. Står det et skilletegn i beskrivelsen, sett beskrivelsen i anførselstegn.", hvor, felt = felt.len(), kolonner = kolonner.len()));
        }
        let dato = iso_dato(&felt[k_dato]).ok_or_else(|| tr!("{hvor}: «{verdi}» er ikke en gyldig dato (ÅÅÅÅ-MM-DD eller DD.MM.ÅÅÅÅ).", hvor, verdi = felt[k_dato]))?;
        if !dato.starts_with(&format!("{aar}-")) {
            return Err(tr!("{hvor}: datoen {dato} ligger utenfor {aar}. Bankeksporten for {aar} skal bare ha linjer fra {aar}.", hvor, dato, aar));
        }
        let les = |k: usize| -> Result<Option<i64>, String> {
            if felt[k].is_empty() {
                return Ok(None);
            }
            til_ore(&felt[k]).map(Some).ok_or_else(|| tr!("{hvor}: «{verdi}» er ikke et gyldig beløp.", hvor, verdi = felt[k]))
        };
        let belop = match (k_belop, k_inn, k_ut) {
            (Some(k), _, _) => les(k)?.ok_or_else(|| tr!("{hvor}: mangler beløp.", hvor))?,
            (None, Some(inn), Some(ut)) => match (les(inn)?.filter(|b| *b != 0), les(ut)?.filter(|b| *b != 0)) {
                (Some(_), Some(_)) => return Err(tr!("{hvor}: har beløp både inn og ut. Del linja i to.", hvor)),
                (Some(b), None) if b < 0 => return Err(tr!("{hvor}: negativt beløp i kolonnen for penger inn. Ekorn gjetter ikke på om det er en korreksjon eller en utbetaling. Gikk pengene ut av kontoen, flytt beløpet til kolonnen for penger ut, uten minus.", hvor)),
                (Some(b), None) => b,
                (None, Some(b)) => -b.abs(),
                (None, None) => 0,
            },
            _ => unreachable!("kontrollert over"),
        };
        if belop == 0 {
            return Err(tr!("{hvor}: beløpet er 0. Fjern linja hvis den ikke er en transaksjon.", hvor));
        }
        // Loddrett strek er kolonneskille i regnskap.md.
        let beskrivelse = felt[k_tekst].replace('|', "/").split_whitespace().collect::<Vec<_>>().join(" ");
        if beskrivelse.is_empty() {
            return Err(tr!("{hvor}: mangler beskrivelse.", hvor));
        }
        ut.push(Banklinje { nr: ut.len() + 1, dato, beskrivelse, belop });
    }
    if ut.iter().try_fold(0i64, |sum, l| sum.checked_add(l.belop.abs())).is_none_or(|sum| sum > crate::regnskap::MAKS_ORE) {
        return Err(tr!("Bankeksporten har beløp som til sammen er større enn Ekorn regner med (13 sifre i kroner). Kontroller fila."));
    }
    Ok(ut)
}

/// Det et spørsmål om en banklinje gjelder: dato, beløp i kroner og tekst, slik linja står
/// i bankeksporten («2025-06-15 -10000 Utbytte til aksjonaer»).
pub(super) fn linje_gjelder(l: &Banklinje) -> String {
    let (fortegn, oere) = (if l.belop < 0 { "-" } else { "" }, l.belop.unsigned_abs());
    let belop = if oere % 100 == 0 { format!("{fortegn}{}", oere / 100) } else { format!("{fortegn}{},{:02}", oere / 100, oere % 100) };
    format!("{} {belop} {}", l.dato, l.beskrivelse)
}

/// Samme som [`linje_gjelder`], slik Ekorn skrev det før: beløpet i øre. Et svar med id-en
/// «linje-N» fra den tiden har denne formen.
pub(super) fn gammel_gjelder(l: &Banklinje) -> String {
    format!("{} {} {}", l.dato, l.belop, l.beskrivelse)
}

/// Om `gjelder` fra svar.yaml gjelder linja `l`, på dagens eller den gamle formen.
pub(super) fn samme_linje(l: &Banklinje, gjelder: &str) -> bool {
    gjelder == linje_gjelder(l) || gjelder == gammel_gjelder(l)
}

/// Id-ene til spørsmålene om banklinjene, i samme rekkefølge som `bank`. Id-en er et
/// avtrykk av dato, beløp og tekst, så et svar følger linja selv om eksporten får nye linjer
/// foran. To like linjer får «-2», «-3» og så videre etter avtrykket.
pub fn linje_ider(bank: &[Banklinje]) -> Vec<String> {
    use sha2::Digest;
    let mut sett: BTreeMap<String, usize> = BTreeMap::new();
    bank.iter()
        .map(|l| {
            let gjelder = linje_gjelder(l);
            let avtrykk: String = sha2::Sha256::digest(gjelder.as_bytes()).iter().take(4).map(|b| format!("{b:02x}")).collect();
            let n = sett.entry(gjelder).or_insert(0);
            *n += 1;
            if *n == 1 { format!("linje-{avtrykk}") } else { format!("linje-{avtrykk}-{n}") }
        })
        .collect()
}

/// Gjør «linje-4» (linje 4 i bankeksporten, slik id-ene var før) om til id-en spørsmålet har
/// nå. Andre id-er er uendret.
pub fn los_id(bank: &[Banklinje], id: &str) -> String {
    match id.strip_prefix("linje-").and_then(|n| n.parse::<usize>().ok()) {
        Some(nr) => bank.iter().position(|l| l.nr == nr).map(|i| linje_ider(bank)[i].clone()).unwrap_or_else(|| id.to_string()),
        None => id.to_string(),
    }
}

/// Et svar fra før id-ene ble avtrykk: «linje-N», gitt på linje N med samme innhold.
pub(super) fn gammel_id(l: &Banklinje) -> String {
    format!("linje-{}", l.nr)
}
