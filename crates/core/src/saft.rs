//! Hovedboken som SAF-T Financial, Skatteetatens standardformat (1.30 til og med
//! regnskapsåret 2026, 1.40 fra 2027). Fødselsnummer skrives aldri ut.

use crate::modell::{Hendelse, KONTOER};
use crate::spor::{Selskap, Sjekk};

/// (konto, navn, GroupingCategory, GroupingCode). Kodene er fra Skatteetatens
/// kodeliste for næringsspesifikasjonen (`skjema/saf-t/`).
pub const KONTOPLAN: [(u16, &str, &str, &str); 42] = [
    (1070, "Utsatt skattefordel", "balanseverdiForAnleggsmiddel", "1070"),
    (1300, "Aksjer i datterselskap", "balanseverdiForAnleggsmiddel", "1313"),
    (1320, "Lån til foretak i samme konsern", "balanseverdiForAnleggsmiddel", "1320"),
    (1330, "Investeringer i tilknyttet selskap", "balanseverdiForAnleggsmiddel", "1332"),
    (1340, "Lån til tilknyttet selskap", "balanseverdiForAnleggsmiddel", "1340"),
    (1350, "Andre aksjer", "balanseverdiForAnleggsmiddel", "1350"),
    (1390, "Andre langsiktige fordringer", "balanseverdiForAnleggsmiddel", "1390"),
    (1570, "Andre kortsiktige fordringer", "balanseverdiForOmloepsmiddel", "1570"),
    (1575, "Salgssum til gode", "balanseverdiForOmloepsmiddel", "1570"),
    (1579, "Skatt til gode", "balanseverdiForOmloepsmiddel", "1570"),
    (1580, "Betalt på lån i banken, ikke fordelt på avdrag og renter", "balanseverdiForOmloepsmiddel", "1570"),
    (1810, "Markedsbaserte aksjer", "balanseverdiForOmloepsmiddel", "1810"),
    (1920, "Bankinnskudd", "balanseverdiForOmloepsmiddel", "1920"),
    (1930, "Innskudd hos megler", "balanseverdiForOmloepsmiddel", "1920"),
    (2000, "Aksjekapital", "egenkapital", "2000"),
    (2020, "Overkurs", "egenkapital", "2020"),
    (2050, "Annen egenkapital", "egenkapital", "2050"),
    (2220, "Gjeld til kredittinstitusjoner", "langsiktigGjeld", "2220"),
    (2250, "Lån fra aksjonær", "langsiktigGjeld", "2250"),
    (2290, "Andre langsiktige lån", "langsiktigGjeld", "2290"),
    (2400, "Leverandørgjeld", "kortsiktigGjeld", "2400"),
    (2500, "Betalbar skatt", "kortsiktigGjeld", "2500"),
    (2800, "Avsatt utbytte", "kortsiktigGjeld", "2800"),
    (2950, "Påløpte renter", "kortsiktigGjeld", "2950"),
    (7790, "Andre driftskostnader", "annenDriftskostnad", "7700"),
    (7791, "Andre driftskostnader uten fradrag", "annenDriftskostnad", "7700"),
    (8000, "Utbytte fra datterselskap og tilknyttet selskap", "finansinntekt", "8090"),
    (8030, "Renteinntekt fra foretak i samme konsern", "finansinntekt", "8030"),
    (8050, "Renteinntekter", "finansinntekt", "8050"),
    (8055, "Renter på tilbakebetalt skatt, skattefrie", "finansinntekt", "8050"),
    (8071, "Utbytte fra andre aksjer", "finansinntekt", "8090"),
    (8078, "Gevinst ved realisasjon av aksjer", "finansinntekt", "8074"),
    (8079, "Reversering av nedskrivning av finansielle eiendeler", "finansinntekt", "8079"),
    (8115, "Nedskrivning av finansielle eiendeler", "finanskostnad", "8115"),
    (8130, "Rentekostnad til foretak i samme konsern", "finanskostnad", "8130"),
    (8150, "Rentekostnader", "finanskostnad", "8150"),
    (8155, "Rentekostnader på skatt uten fradrag", "finanskostnad", "8150"),
    (8178, "Tap ved realisasjon av aksjer", "finanskostnad", "8174"),
    (8300, "Skattekostnad", "skattekostnad", "8300"),
    (8320, "Endring i utsatt skattefordel", "skattekostnad", "8321"),
    (8920, "Avsatt utbytte (disponering)", "resultatDisponeringForSAF-T", "8800"),
    (8960, "Overført annen egenkapital", "resultatDisponeringForSAF-T", "8800"),
];

pub fn kontonavn(konto: u16) -> &'static str {
    KONTOPLAN.iter().find(|k| k.0 == konto).map(|k| k.1).unwrap_or("")
}

const AARSSLUTT_TEKST: [&str; 4] = ["Ubetalte regninger per 31.12", "Skattekostnad for året", "Avsetning av utbytte for året", "Overføring av årsresultat til annen egenkapital"];
const LEVERANDOR_ID: &str = "L1";

pub fn versjon_for(aar: i32) -> &'static str {
    if aar >= 2027 { "1.40" } else { "1.30" }
}

/// Ett bilag i hovedboken, slik det skrives ut.
#[derive(Debug, Clone)]
pub struct Bilag {
    pub nr: usize,
    pub dato: String,
    /// Dokumentasjonshenvisning (bokføringsforskriften § 3-1).
    pub referanse: String,
    pub tekst: String,
    pub hendelse: Hendelse,
    /// (konto, beløp), debet først og så etter kontonummer.
    pub linjer: Vec<(u16, i64)>,
}

/// Bilagene modellen førte, fortløpende nummerert, uten nullinjer.
/// `Err` hvis året ikke gikk gjennom modellen: da finnes det ingen hovedbok å skrive ut.
pub fn bilagsliste(s: &Sjekk) -> Result<Vec<Bilag>, String> {
    if s.beregnet.is_empty() {
        return Err(crate::tr!("Året gikk ikke gjennom bokføringsmodellen, så SAF-T-fila er ikke skrevet. Rett avvikene først."));
    }
    let mut ut: Vec<Bilag> = Vec::new();
    let mut nr_i_hendelse = vec![0usize; s.spor.len() + 1];
    for (nr, linjer) in &s.journal {
        let j = nr_i_hendelse[*nr]; // årsavslutningen gir flere bilag, i fast rekkefølge
        nr_i_hendelse[*nr] += 1;
        let mut linjer: Vec<(u16, i64)> = linjer.iter().copied().filter(|(_, v)| *v != 0).collect();
        if linjer.is_empty() {
            continue;
        }
        linjer.sort_by_key(|(k, v)| (*v < 0, *k));
        let p = &s.spor[nr - 1];
        let aarsslutt = matches!(p.hendelse, Hendelse::Aarsslutt { .. });
        ut.push(Bilag { nr: ut.len() + 1, dato: p.dato.clone(), referanse: p.bilag.clone(), tekst: if aarsslutt { AARSSLUTT_TEKST[j].to_string() } else { p.beskrivelse.clone() }, hendelse: p.hendelse.clone(), linjer });
    }
    Ok(ut)
}

fn belop(ore: i64) -> String {
    format!("{}.{:02}", ore.abs() / 100, ore.abs() % 100)
}

fn el(navn: &str, verdi: impl std::fmt::Display) -> String {
    let v = crate::innsending::xml_tekst(&verdi.to_string());
    format!("<{navn}>{v}</{navn}>")
}

/// «Eksempelgata 1, 0001 Oslo» -> (gate, postnummer, sted). Uten postnummer: alt er gate.
pub fn del_adresse(adresse: &str) -> (String, String, String) {
    let a = adresse.trim();
    let tegn: Vec<(usize, char)> = a.char_indices().collect();
    for (n, (i, _)) in tegn.iter().enumerate() {
        let Some(fire) = tegn.get(n..n + 4) else { break };
        let Some((etter, mellomrom)) = tegn.get(n + 4) else { break };
        if fire.iter().all(|(_, c)| c.is_ascii_digit()) && mellomrom.is_whitespace() && !a[*etter..].trim().is_empty() {
            let gate = a[..*i].trim_end();
            return (gate.strip_suffix(',').unwrap_or(gate).trim().to_string(), a[*i..*etter].to_string(), a[*etter..].trim().to_string());
        }
    }
    (a.to_string(), String::new(), String::new())
}

fn siffer(s: &str) -> String {
    s.chars().filter(char::is_ascii_digit).collect()
}

/// SAF-T-fila for året. `i_dag` er datoen fila lages (ÅÅÅÅ-MM-DD).
pub fn bygg(s: &Sjekk, selskap: &Selskap, versjon: &str, i_dag: &str) -> Result<String, String> {
    if !matches!(versjon, "1.30" | "1.40") {
        return Err(crate::tr!("Ekorn kjenner ikke SAF-T-versjon «{versjon}». Bruk 1.30 eller 1.40.", versjon));
    }
    let bilag = bilagsliste(s)?;
    let orgnr = siffer(&selskap.org_nummer);
    if orgnr.len() != 9 {
        return Err(crate::tr!("selskap.yaml mangler et gyldig org_nummer (9 siffer), så SAF-T-fila er ikke skrevet."));
    }
    let aar = s.aar;
    let (gate, postnr, sted) = del_adresse(&selskap.forretningsadresse);
    let eller = |t: String, reserve: &str| if t.is_empty() { reserve.to_string() } else { t };
    let kontakt: Vec<&str> = if selskap.kontaktperson.trim().is_empty() { vec!["Ukjent"] } else { selskap.kontaktperson.split_whitespace().collect() };
    let fornavn = eller(kontakt[..kontakt.len() - 1].join(" "), kontakt[0]);
    let (ib, ub) = (&s.tilstander[0].saldo, &s.tilstander[s.tilstander.len() - 1].ub);
    let saldo = |m: &crate::modell::Saldo, k: u16| m.get(&k).copied().unwrap_or(0);
    let brukt: Vec<u16> = KONTOER.iter().copied().filter(|k| saldo(ib, *k) != 0 || saldo(ub, *k) != 0 || bilag.iter().any(|b| b.linjer.iter().any(|(konto, _)| konto == k))).collect();

    let mut ut: Vec<String> = vec![
        r#"<?xml version="1.0" encoding="UTF-8"?>"#.into(),
        r#"<AuditFile xmlns="urn:StandardAuditFile-Taxation-Financial:NO">"#.into(),
        "<Header>".into(),
        el("AuditFileVersion", versjon),
        el("AuditFileCountry", "NO"),
        el("AuditFileDateCreated", i_dag),
        el("SoftwareCompanyName", "Ekorn"),
        el("SoftwareID", "Ekorn"),
        el("SoftwareVersion", env!("CARGO_PKG_VERSION")),
        "<Company>".into(),
        el("RegistrationNumber", &orgnr),
        el("Name", if selskap.navn.is_empty() { &s.navn } else { &selskap.navn }),
        "<Address>".into(),
        el("StreetName", eller(gate, "Ukjent")),
        el("City", eller(sted, "Ukjent")),
        el("PostalCode", eller(postnr, "0000")),
        el("Country", "NO"),
        "</Address>".into(),
        "<Contact><ContactPerson>".into(),
        el("FirstName", fornavn),
        el("LastName", kontakt[kontakt.len() - 1]),
        "</ContactPerson></Contact>".into(),
        "</Company>".into(),
        el("DefaultCurrencyCode", "NOK"),
        "<SelectionCriteria>".into(),
        el("PeriodStart", 1),
        el("PeriodStartYear", aar),
        el("PeriodEnd", 12),
        el("PeriodEndYear", aar),
        "</SelectionCriteria>".into(),
        el("HeaderComment", "Passivt holdingselskap, ikke registrert i Merverdiavgiftsregisteret. Hovedbok og reskontro fra samme system."),
        el("TaxAccountingBasis", "A"),
        "</Header>".into(),
        "<MasterFiles><GeneralLedgerAccounts>".into(),
    ];
    for k in &brukt {
        let (_, navn, kategori, kode) = KONTOPLAN.iter().find(|p| p.0 == *k).expect("kontoen står i kontoplanen");
        // Negativ egenkapital (udekket tap) har egen kode.
        let kode = if *k == 2050 && saldo(ub, *k) > 0 { "2080" } else { kode };
        // En økning i utsatt skattefordel trekker skattekostnaden ned, og har egen kode.
        let kode = if *k == 8320 && saldo(ub, *k) < 0 { "8322" } else { kode };
        // Lån fra aksjonær: kortsiktig eller langsiktig etter vilkårene, og til personlige
        // eiere eller «annen» gjeld når et selskap er blant eierne (konsern vet Ekorn ikke).
        let (kategori, kode) = if *k == 2250 {
            let personlige = selskap.eiere.iter().all(|(_, org)| siffer(org).len() != 9);
            match (s.laan_kortsiktig, personlige) {
                (false, true) => ("langsiktigGjeld", "2250"),
                (false, false) => ("langsiktigGjeld", "2290"),
                (true, true) => ("kortsiktigGjeld", "2910"),
                (true, false) => ("kortsiktigGjeld", "2990"),
            }
        } else if *k == 2290 {
            // Lån fra et annet selskap: kortsiktig når det skal betales tilbake innen ett år,
            // og gjeld til selskap i samme konsern når långiveren er i konsernet.
            match (s.selskapslaan_kortsiktig, s.selskapslaan_konsern) {
                (false, false) => ("langsiktigGjeld", "2290"),
                (false, true) => ("langsiktigGjeld", "2260"),
                (true, false) => ("kortsiktigGjeld", "2990"),
                (true, true) => ("kortsiktigGjeld", "2920"),
            }
        } else {
            (*kategori, kode)
        };
        let (i, u) = (saldo(ib, *k), saldo(ub, *k));
        ut.extend([
            "<Account>".into(),
            el("AccountID", k),
            el("AccountDescription", navn),
            el("GroupingCategory", kategori),
            el("GroupingCode", kode),
            el("AccountType", "GL"),
            el(if i >= 0 { "OpeningDebitBalance" } else { "OpeningCreditBalance" }, belop(i)),
            el(if u >= 0 { "ClosingDebitBalance" } else { "ClosingCreditBalance" }, belop(u)),
            "</Account>".into(),
        ]);
    }
    ut.push("</GeneralLedgerAccounts>".into());
    if brukt.contains(&2400) {
        // Modellen fører leverandørgjeld som én post, uten navn på leverandøren.
        let reskontro = |prefiks: &str, v: i64| el(&format!("{prefiks}{}Balance", if v > 0 { "Debit" } else { "Credit" }), belop(v));
        ut.extend(["<Suppliers><Supplier>".into(), el("Name", "Diverse leverandører"), el("SupplierID", LEVERANDOR_ID), "<BalanceAccount>".into(), el("AccountID", 2400), reskontro("Opening", saldo(ib, 2400)), reskontro("Closing", saldo(ub, 2400)), "</BalanceAccount>".into(), "</Supplier></Suppliers>".into()]);
    }
    if !selskap.eiere.is_empty() {
        let mut eierkontoer: Vec<u16> = [2250, 2800].into_iter().filter(|k| brukt.contains(k)).collect();
        if versjon == "1.30" {
            eierkontoer.truncate(1); // 1.30 tillater én konto per eier
        }
        ut.push("<Owners>".into());
        for (n, (navn, org)) in selskap.eiere.iter().enumerate() {
            ut.push("<Owner>".into());
            // Fødselsnummer skrives aldri ut. Org.nr. tas med for eiere som er selskap.
            let org = siffer(org);
            if org.len() == 9 {
                ut.push(el("RegistrationNumber", org));
            }
            ut.extend([el("Name", navn), el("OwnerID", format!("E{}", n + 1))]);
            ut.extend(eierkontoer.iter().map(|k| el("AccountID", k)));
            ut.push("</Owner>".into());
        }
        ut.push("</Owners>".into());
    }
    ut.push("</MasterFiles>".into());

    let alle = || bilag.iter().flat_map(|b| b.linjer.iter().map(|(_, v)| *v));
    let debet: i64 = alle().filter(|v| *v > 0).sum();
    let kredit: i64 = -alle().filter(|v| *v < 0).sum::<i64>();
    ut.extend(["<GeneralLedgerEntries>".into(), el("NumberOfEntries", bilag.len()), el("TotalDebit", belop(debet)), el("TotalCredit", belop(kredit)), "<Journal>".into(), el("JournalID", "GL"), el("Description", "Hovedbok"), el("Type", "GL")]);
    for b in &bilag {
        // Årsavslutningen og skatt som ikke kreves inn er ikke banklinjer.
        let aarsslutt = b.hendelse.belop().is_none();
        let maaned: u32 = b.dato.get(5..7).and_then(|m| m.parse().ok()).unwrap_or(12);
        ut.extend([
            "<Transaction>".into(),
            el("TransactionID", b.nr),
            el("Period", maaned),
            el("PeriodYear", aar),
            el("TransactionDate", &b.dato),
            el("SourceID", "Ekorn"),
            el("VoucherType", if aarsslutt { "AARS" } else { "BANK" }),
            el("VoucherDescription", if aarsslutt { "Årsoppgjør" } else { "Banktransaksjon" }),
            el("TransactionType", "Normal"),
            el("Description", &b.tekst),
            el("SystemEntryDate", i_dag),
            el("GLPostingDate", &b.dato),
        ]);
        // SourceDocumentID rommer 35 tegn: behold slutten, der nummeret står.
        let tegn: Vec<char> = b.referanse.chars().collect();
        let referanse: String = tegn[tegn.len().saturating_sub(35)..].iter().collect();
        for (lnr, (konto, v)) in b.linjer.iter().enumerate() {
            let side = if *v > 0 { "Debit" } else { "Credit" };
            ut.extend(["<Line>".into(), el("RecordID", format!("{}-{}", b.nr, lnr + 1)), el("AccountID", konto), el("ValueDate", &b.dato), el("SourceDocumentID", &referanse)]);
            if *konto == 2400 {
                ut.push(el("SupplierID", LEVERANDOR_ID));
            }
            ut.extend([el("Description", &b.tekst), format!("<{side}Amount>{}</{side}Amount>", el("Amount", belop(*v))), "</Line>".into()]);
        }
        ut.push("</Transaction>".into());
    }
    ut.extend(["</Journal>".into(), "</GeneralLedgerEntries>".into(), "</AuditFile>".into()]);
    Ok(ut.join("\n") + "\n")
}
