//! Kontoen hos megleren: norske børsnoterte aksjer.
//!
//! Fila med bevegelsene på kontoen leses her, og beholdningen holdes parti for parti, så
//! kostprisen til det som selges er kostprisen til det som ble kjøpt først (skatteloven
//! § 10-36). Hver linje blir én hendelse i bokføringsmodellen. 31.12 verdsettes hver aksje
//! for seg til den laveste av kostpris og markedsverdi (regnskapsloven § 5-2).
//!
//! Fond, utenlandske aksjer, obligasjoner, splitt og fusjon føres ikke: fila avvises med en
//! forklaring i stedet for at noe gjettes.

use std::collections::BTreeMap;

use crate::modell::Hendelse;
use crate::regnskap::{kr, norm, til_ore};
use crate::{n_, tr};
use crate::veiviser::{csv_felt, dato_no, iso_dato, Banklinje};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slag {
    /// Penger inn på kontoen hos megleren, fra bankkontoen.
    Innskudd,
    /// Penger ut fra kontoen hos megleren, til bankkontoen.
    Uttak,
    Kjop,
    Salg,
    Utbytte,
    /// Kildeskatt trukket i utlandet på et utbytte. Utbyttet står med hele beløpet.
    Kildeskatt,
    Gebyr,
    Rente,
}

/// Én bevegelse på kontoen hos megleren.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Meglerlinje {
    /// Nummeret i rekkefølgen linjene skjedde, fra 1.
    pub nr: usize,
    /// ISO-dato.
    pub dato: String,
    pub slag: Slag,
    pub verdipapir: String,
    /// Tom for linjer som ikke gjelder et verdipapir.
    pub isin: String,
    /// Antall aksjer eller andeler kjøpt eller solgt, i titusendeler ([`ANDEL`]). 0 for andre linjer.
    pub antall: i64,
    /// Øre, alltid positivt. For et kjøp er kurtasjen med, for et salg er den trukket fra.
    pub belop: i64,
}

/// Aksjer kjøpt samlet: de selges i den rekkefølgen de ble kjøpt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parti {
    pub isin: String,
    pub navn: String,
    /// Kjøpsdatoen, ISO.
    pub dato: String,
    /// I titusendeler ([`ANDEL`]): andeler i fond handles i deler av en andel.
    pub antall: i64,
    /// Kostprisen for det som står igjen av partiet, i øre.
    pub kost: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Beholdning {
    navn: String,
    /// Eldste først.
    partier: Vec<Parti>,
    /// Det aksjene er skrevet ned med, fra kostpris til markedsverdi.
    nedskrevet: i64,
    /// Et antall selskapet har kjøpt som ikke er helt: bare andeler i fond handles i deler.
    deler: Option<i64>,
    /// Årets utbytte fra verdipapiret, og kildeskatten som er trukket av det.
    utbytte: i64,
    kildeskatt: i64,
}

impl Beholdning {
    fn antall(&self) -> i64 {
        self.partier.iter().map(|p| p.antall).sum()
    }

    fn kost(&self) -> i64 {
        self.partier.iter().map(|p| p.kost).sum()
    }
}

/// Det selskapet eier hos megleren, per verdipapir. Et verdipapir som er solgt helt ut, står
/// igjen uten partier, så et utbytte som kommer etter salget kjennes igjen.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Portefolje(BTreeMap<String, Beholdning>);

/// En del av et beløp, rundet ned: `belop * teller / nevner`.
fn andel(belop: i64, teller: i64, nevner: i64) -> i64 {
    (belop as i128 * teller as i128 / nevner as i128) as i64
}

/// Er dette et gyldig ISIN-nummer (ISO 6166)? To bokstaver, ni tegn og et kontrollsiffer.
pub fn gyldig_isin(isin: &str) -> bool {
    let b = isin.as_bytes();
    if b.len() != 12 || !b[..2].iter().all(u8::is_ascii_uppercase) || !b[2..11].iter().all(|c| c.is_ascii_digit() || c.is_ascii_uppercase()) || !b[11].is_ascii_digit() {
        return false;
    }
    // Bokstaver blir tall (A = 10), og sifrene kontrolleres med Luhn fra høyre.
    let sifre: Vec<u32> = isin.chars().flat_map(|c| c.to_digit(36).map(|v| if v >= 10 { vec![v / 10, v % 10] } else { vec![v] }).unwrap_or_default()).collect();
    let sum: u32 = sifre.iter().rev().enumerate().map(|(i, s)| if i % 2 == 1 { let d = s * 2; d / 10 + d % 10 } else { *s }).sum();
    sum.is_multiple_of(10)
}

/// Landet de to første tegnene i et ISIN-nummer står for, når Ekorn fører aksjer i selskaper
/// derfra: Norge, og EØS-land der den alminnelige selskapsskatten ligger godt over to
/// tredjedeler av den norske, så landet ikke er et lavskatteland (skatteloven § 10-63).
/// Fritaksmetoden gjelder da som for norske aksjer (§ 2-38 annet ledd a og tredje ledd a).
/// Landkoden sier hvor verdipapiret er utstedt: veiviseren spør om selskapet hører hjemme der.
pub fn land_nb(isin: &str) -> Option<&'static str> {
    Some(match isin.get(..2)? {
        "NO" => n_!("Norge"),
        "SE" => n_!("Sverige"),
        "DK" => n_!("Danmark"),
        "FI" => n_!("Finland"),
        "IS" => n_!("Island"),
        "DE" => n_!("Tyskland"),
        "FR" => n_!("Frankrike"),
        "NL" => n_!("Nederland"),
        "BE" => n_!("Belgia"),
        "AT" => n_!("Østerrike"),
        "IT" => n_!("Italia"),
        "ES" => n_!("Spania"),
        "PT" => n_!("Portugal"),
        "GR" => n_!("Hellas"),
        "LU" => n_!("Luxembourg"),
        "PL" => n_!("Polen"),
        "CZ" => n_!("Tsjekkia"),
        "SK" => n_!("Slovakia"),
        "SI" => n_!("Slovenia"),
        "HR" => n_!("Kroatia"),
        _ => return None,
    })
}

/// Landet slik det vises til eieren. I regnskap.md står det på bokmål ([`land_nb`]).
pub fn land(isin: &str) -> Option<String> {
    land_nb(isin).map(crate::sprak::tr)
}

/// Om verdipapiret er utstedt i Norge.
pub fn norsk(isin: &str) -> bool {
    isin.starts_with("NO")
}

/// Stopper på verdipapirer fra land Ekorn ikke fører aksjer fra. Et ISIN-nummer fra et land på
/// lista kan også være et fond, et depotbevis eller en obligasjon: det spør veiviseren om.
fn kontroller_isin(isin: &str, hvor: &str) -> Result<(), String> {
    if !gyldig_isin(isin) {
        return Err(tr!("{hvor}: «{isin}» er ikke et gyldig ISIN-nummer. Det står på sluttseddelen og i oversikten hos megleren, og har tolv tegn (for eksempel NO0010096985).", hvor, isin));
    }
    if land(isin).is_none() {
        return Err(tr!(
            "{hvor}: {isin} har landkoden {kode}. Ekorn fører aksjer i selskaper i Norge og i disse EØS-landene: Sverige, Danmark, Finland, Island, Tyskland, Frankrike, Nederland, Belgia, Østerrike, Italia, Spania, Portugal, Hellas, Luxembourg, Polen, Tsjekkia, Slovakia, Slovenia og Kroatia. Utenfor EØS gjelder fritaksmetoden ikke for slike aksjer, og i et lavskatteland gjelder den ikke alltid (skatteloven § 2-38 tredje ledd). Avklar med regnskapsfører.",
            hvor,
            isin,
            kode = &isin[..2]
        ));
    }
    Ok(())
}

/// Leser fila med bevegelsene på kontoen hos megleren for ett år. Kolonnene er `dato`, `type`,
/// `verdipapir`, `isin`, `antall` og `belop`. Linjene gis i den rekkefølgen de skjedde.
pub fn les_megler(csv: &str, aar: i32) -> Result<Vec<Meglerlinje>, String> {
    let csv = csv.trim_start_matches('\u{feff}');
    let mut linjer = csv.lines().enumerate().filter(|(_, l)| !l.trim().is_empty());
    let Some((_, hode)) = linjer.next() else { return Err(tr!("Fila fra megleren er tom. Den skal ha en overskrift med kolonnene dato, type, verdipapir, isin, antall og belop.")) };
    let skille = if hode.contains(';') { ';' } else { ',' };
    let kolonner: Vec<String> = csv_felt(hode, skille).unwrap_or_default().iter().map(|k| norm(k).replace('ø', "o")).collect();
    let finn = |navn: &str| kolonner.iter().position(|k| k == navn).ok_or_else(|| tr!("Fila fra megleren mangler kolonnen «{navn}». Første linje er «{forste}». Ekorn leser kolonnene dato, type, verdipapir, isin, antall og belop.", navn, forste = kolonner.join(&skille.to_string())));
    let (k_dato, k_type, k_papir, k_isin, k_antall, k_belop) = (finn("dato")?, finn("type")?, finn("verdipapir")?, finn("isin")?, finn("antall")?, finn("belop")?);
    let mut ut = Vec::new();
    for (i, linje) in linjer {
        let hvor = tr!("Fila fra megleren, linje {n}", n = i + 1);
        let felt = csv_felt(linje, skille).ok_or_else(|| tr!("{hvor}: et anførselstegn er ikke lukket. Rett linja i fila.", hvor))?;
        if felt.len() != kolonner.len() {
            return Err(tr!("{hvor}: har {felt} felt, men overskriften har {kolonner}.", hvor, felt = felt.len(), kolonner = kolonner.len()));
        }
        let dato = iso_dato(&felt[k_dato]).ok_or_else(|| tr!("{hvor}: «{verdi}» er ikke en gyldig dato (ÅÅÅÅ-MM-DD eller DD.MM.ÅÅÅÅ).", hvor, verdi = felt[k_dato]))?;
        if !dato.starts_with(&format!("{aar}-")) {
            return Err(tr!("{hvor}: datoen {dato} ligger utenfor {aar}. Fila for {aar} skal bare ha linjer fra {aar}.", hvor, dato, aar));
        }
        let slag = match norm(&felt[k_type]).replace('ø', "o").as_str() {
            "innskudd" => Slag::Innskudd,
            "uttak" => Slag::Uttak,
            "kjop" => Slag::Kjop,
            "salg" => Slag::Salg,
            "utbytte" => Slag::Utbytte,
            "kildeskatt" => Slag::Kildeskatt,
            "gebyr" => Slag::Gebyr,
            "rente" => Slag::Rente,
            _ => return Err(tr!("{hvor}: «{slag}» fører ikke Ekorn. Typene er innskudd, uttak, kjop, salg, utbytte, kildeskatt, gebyr og rente. Splitt, fusjon, emisjon, tegningsretter og annet som endrer antall aksjer uten et kjøp eller salg, må avklares med regnskapsfører.", hvor, slag = felt[k_type])),
        };
        let belop = til_ore(&felt[k_belop]).filter(|b| *b > 0).ok_or_else(|| tr!("{hvor}: «{verdi}» er ikke et gyldig beløp. Beløpet skrives uten fortegn og er større enn null: typen sier om pengene gikk inn eller ut.", hvor, verdi = felt[k_belop]))?;
        let gjelder_papir = matches!(slag, Slag::Kjop | Slag::Salg | Slag::Utbytte | Slag::Kildeskatt);
        if gjelder_papir {
            kontroller_isin(&felt[k_isin], &hvor)?;
        }
        if slag == Slag::Kildeskatt && norsk(&felt[k_isin]) {
            return Err(tr!("{hvor}: kildeskatt på {isin}, som er et norsk verdipapir. Et norsk selskap trekker ikke kildeskatt av utbytte til et norsk selskap. Er det et gebyr, skriv typen gebyr.", hvor, isin = felt[k_isin]));
        }
        let antall = if matches!(slag, Slag::Kjop | Slag::Salg) { antall(&felt[k_antall], &hvor)? } else { 0 };
        let verdipapir = felt[k_papir].replace('|', "/").split_whitespace().collect::<Vec<_>>().join(" ");
        ut.push(Meglerlinje { nr: 0, dato, slag, verdipapir, isin: if gjelder_papir { felt[k_isin].clone() } else { String::new() }, antall, belop });
    }
    // Mange meglere lister det nyeste først. Da snus fila, så linjer på samme dag kommer i den
    // rekkefølgen de skjedde, før alt sorteres på dato.
    if ut.first().map(|l| &l.dato) > ut.last().map(|l| &l.dato) {
        ut.reverse();
    }
    // Kildeskatten er trukket av et utbytte, og føres etter utbyttene samme dag.
    ut.sort_by(|a, b| (&a.dato, a.slag == Slag::Kildeskatt).cmp(&(&b.dato, b.slag == Slag::Kildeskatt)));
    // Nummeret følger rekkefølgen linjene føres i.
    for (i, l) in ut.iter_mut().enumerate() {
        l.nr = i + 1;
    }
    Ok(ut)
}

impl Meglerlinje {
    /// Om linja øker det som står på kontoen hos megleren.
    pub fn inn_hos_megler(&self) -> bool {
        matches!(self.slag, Slag::Innskudd | Slag::Salg | Slag::Utbytte | Slag::Rente)
    }

    /// Fortegnet i transaksjonsloggen. En overføring står der slik banken viser den: et
    /// innskudd hos megleren er penger ut av bankkontoen.
    pub fn fortegn(&self) -> i64 {
        let overfoering = matches!(self.slag, Slag::Innskudd | Slag::Uttak);
        if self.inn_hos_megler() != overfoering { 1 } else { -1 }
    }

    /// Linja slik den står i transaksjonsloggen i regnskap.md. Alltid bokmål.
    pub fn beskrivelse(&self) -> String {
        let papir = if self.verdipapir.is_empty() { self.isin.clone() } else { format!("{} ({})", self.verdipapir, self.isin) };
        match self.slag {
            Slag::Innskudd => "Innskudd hos megleren".into(),
            Slag::Uttak => "Uttak fra megleren".into(),
            Slag::Kjop => format!("Kjøp {} {papir}", vis_antall(self.antall)),
            Slag::Salg => format!("Salg {} {papir}", vis_antall(self.antall)),
            Slag::Utbytte => format!("Utbytte {papir}"),
            Slag::Kildeskatt => format!("Kildeskatt {papir}"),
            Slag::Gebyr => "Gebyr hos megleren".into(),
            Slag::Rente => "Renter fra megleren".into(),
        }
    }
}

/// Så mange dager kan det gå mellom at en overføring står i banken og hos megleren.
pub const OVERFOERINGSDAGER: i64 = 5;

/// Dagene mellom to ISO-datoer. En dato som ikke kan leses, er aldri nær nok.
fn dager_mellom(a: &str, b: &str) -> i64 {
    let dato = |iso: &str| chrono::NaiveDate::parse_from_str(iso, "%Y-%m-%d").ok();
    dato(a).zip(dato(b)).map_or(i64::MAX, |(a, b)| (a - b).num_days().abs())
}

/// Finner banklinja hvert innskudd og uttak hos megleren hører sammen med: samme beløp,
/// motsatt vei, og høyst [`OVERFOERINGSDAGER`] dager unna. Svaret har én plass per linje fra
/// megleren, med plassen i `bank` for overføringene. En overføring uten banklinje er en feil:
/// pengene kom da ikke fra, eller gikk ikke til, kontoen Ekorn fører.
pub fn par_overfoeringer(bank: &[Banklinje], linjer: &[Meglerlinje]) -> Result<Vec<Option<usize>>, String> {
    let mut eldste_foerst: Vec<usize> = (0..bank.len()).collect();
    eldste_foerst.sort_by(|a, b| bank[*a].dato.cmp(&bank[*b].dato));
    let mut brukt = vec![false; bank.len()];
    let mut par = Vec::new();
    for m in linjer {
        let i_banken = match m.slag {
            Slag::Innskudd => -m.belop,
            Slag::Uttak => m.belop,
            _ => {
                par.push(None);
                continue;
            }
        };
        // Den eldste ledige linja først, så en senere overføring på samme beløp også finner sin.
        let funnet = eldste_foerst.iter().copied().find(|i| !brukt[*i] && bank[*i].belop == i_banken && dager_mellom(&bank[*i].dato, &m.dato) <= OVERFOERINGSDAGER);
        let Some(i) = funnet else {
            let (belop, dato, dager) = (kr(m.belop), dato_no(&m.dato), OVERFOERINGSDAGER);
            return Err(if m.slag == Slag::Innskudd {
                tr!("Fila fra megleren har et innskudd på {belop} {dato}, men bankeksporten har ingen betaling ut på samme beløp innen {dager} dager. Gikk pengene fra selskapets bankkonto, mangler linja i bankeksporten. Kom de fra et annet sted, eller ble de sendt året før, er det utenfor det Ekorn fører.", belop, dato, dager)
            } else {
                tr!("Fila fra megleren har et uttak på {belop} {dato}, men bankeksporten har ingen innbetaling på samme beløp innen {dager} dager. Gikk pengene til selskapets bankkonto, mangler linja i bankeksporten. Gikk de et annet sted, eller kom de fram året etter, er det utenfor det Ekorn fører.", belop, dato, dager)
            });
        };
        brukt[i] = true;
        par.push(Some(i));
    }
    Ok(par)
}

/// Én aksje eller andel. Antall regnes i titusendeler, for andeler i fond handles med inntil
/// fire desimaler.
pub const ANDEL: i64 = 10_000;

/// Et antall over null med inntil fire desimaler, i titusendeler. Komma eller punktum.
pub fn les_antall(felt: &str) -> Option<i64> {
    let s: String = felt.chars().filter(|c| !c.is_whitespace() && *c != '\u{a0}' && *c != '\u{202f}').collect();
    let (hele, desimaler) = s.split_once([',', '.']).unwrap_or((&s, ""));
    let sifre = |t: &str| t.bytes().all(|c| c.is_ascii_digit());
    if hele.is_empty() || !sifre(hele) || !sifre(desimaler) || desimaler.len() > 4 {
        return None;
    }
    let deler = format!("{desimaler:0<4}").parse::<i64>().ok()?;
    hele.parse::<i64>().ok()?.checked_mul(ANDEL)?.checked_add(deler).filter(|n| *n > 0)
}

/// Antallet slik det skrives: hele tall uten desimaler, ellers med komma og uten nuller bakerst.
pub fn vis_antall(antall: i64) -> String {
    let (hele, deler) = (antall / ANDEL, antall % ANDEL);
    match deler {
        0 => hele.to_string(),
        _ => format!("{hele},{}", format!("{deler:04}").trim_end_matches('0')),
    }
}

/// Antall aksjer eller andeler på en linje i fila: over null, med inntil fire desimaler.
fn antall(felt: &str, hvor: &str) -> Result<i64, String> {
    les_antall(felt).ok_or_else(|| tr!("{hvor}: et kjøp eller salg må ha antall aksjer eller andeler, over null og med høyst fire desimaler. Her står «{verdi}».", hvor, verdi = felt))
}

impl Portefolje {
    /// Beholdningen ved inngangen til året: partiene, og det hvert verdipapir er skrevet ned med.
    pub fn ny(partier: Vec<Parti>, nedskrevet: Vec<(String, i64)>) -> Result<Self, String> {
        let mut p = Portefolje::default();
        for parti in partier {
            let hvor = tr!("Beholdningen 01.01, {isin}", isin = parti.isin);
            kontroller_isin(&parti.isin, &hvor)?;
            if parti.antall <= 0 || parti.kost < 0 {
                return Err(tr!("{hvor}: et parti må ha et antall over null og en kostpris som ikke er negativ.", hvor));
            }
            let b = p.0.entry(parti.isin.clone()).or_default();
            b.navn.clone_from(&parti.navn);
            b.deler = b.deler.or(Some(parti.antall).filter(|n| n % ANDEL != 0));
            b.partier.push(parti);
        }
        for b in p.0.values_mut() {
            b.partier.sort_by(|x, y| x.dato.cmp(&y.dato));
        }
        for (isin, ned) in nedskrevet {
            let kost = p.0.get(&isin).map(Beholdning::kost).unwrap_or(0);
            if ned < 0 || ned > kost {
                return Err(tr!("Beholdningen 01.01, {isin}: nedskrivningen ({ned}) er større enn kostprisen ({kost}), eller negativ.", isin, ned = kr(ned), kost = kr(kost)));
            }
            if let Some(b) = p.0.get_mut(&isin) {
                b.nedskrevet = ned;
            }
        }
        Ok(p)
    }

    /// Kostprisen for alt selskapet eier.
    pub fn kost(&self) -> i64 {
        self.0.values().map(Beholdning::kost).sum()
    }

    /// Det beholdningen er skrevet ned med i alt.
    pub fn nedskrevet(&self) -> i64 {
        self.0.values().map(|b| b.nedskrevet).sum()
    }

    pub fn nedskrevet_paa(&self, isin: &str) -> i64 {
        self.0.get(isin).map(|b| b.nedskrevet).unwrap_or(0)
    }

    /// Et antall selskapet har kjøpt av verdipapiret som ikke er helt, i titusendeler. Da er
    /// det ikke aksjer.
    pub fn deler(&self, isin: &str) -> Option<i64> {
        self.0.get(isin).and_then(|b| b.deler)
    }

    /// I titusendeler ([`ANDEL`]).
    pub fn antall(&self, isin: &str) -> i64 {
        self.0.get(isin).map(Beholdning::antall).unwrap_or(0)
    }

    /// Alle verdipapirene selskapet har eid hos megleren: (ISIN, navn).
    pub fn verdipapirer(&self) -> Vec<(String, String)> {
        self.0.iter().map(|(isin, b)| (isin.clone(), b.navn.clone())).collect()
    }

    /// Det selskapet eier nå: (ISIN, navn, antall, kostpris, nedskrevet).
    pub fn eid(&self) -> Vec<(String, String, i64, i64, i64)> {
        self.0.iter().filter(|(_, b)| b.antall() > 0).map(|(isin, b)| (isin.clone(), b.navn.clone(), b.antall(), b.kost(), b.nedskrevet)).collect()
    }

    /// Partiene selskapet eier nå, per verdipapir og eldste først.
    pub fn partier(&self) -> impl Iterator<Item = &Parti> {
        self.0.values().flat_map(|b| b.partier.iter())
    }

    /// Fører én linje fra fila, og gir hendelsen den er i bokføringsmodellen. En linje som
    /// avvises, endrer ingenting.
    pub fn foer(&mut self, l: &Meglerlinje) -> Result<Hendelse, String> {
        let belop = l.belop;
        let hvor = tr!("Fila fra megleren, {dato}", dato = dato_no(&l.dato));
        Ok(match l.slag {
            Slag::Innskudd => Hendelse::TilMegler { belop },
            Slag::Uttak => Hendelse::FraMegler { belop },
            Slag::Gebyr => Hendelse::KostnadMegler { belop },
            Slag::Rente => Hendelse::RenteMegler { belop },
            Slag::Utbytte => {
                let Some(b) = self.0.get_mut(&l.isin) else {
                    return Err(tr!("{hvor}: utbytte fra {isin}, som selskapet ikke har eid hos megleren. Mangler et kjøp i fila, eller i beholdningen 01.01?", hvor, isin = l.isin));
                };
                b.utbytte += belop;
                Hendelse::UtbytteMarked { belop }
            }
            Slag::Kildeskatt => {
                // Et verdipapir selskapet ikke har eid, har ikke gitt utbytte.
                let b = self.0.entry(l.isin.clone()).or_default();
                if b.kildeskatt + belop > b.utbytte {
                    return Err(tr!("{hvor}: kildeskatt på {belop} fra {isin}, men årets utbytte derfra er {utbytte} så langt. Utbyttet skal stå i fila med hele beløpet, før kildeskatten er trukket, og kildeskatten på en egen linje.", hvor, belop = kr(b.kildeskatt + belop), isin = l.isin, utbytte = kr(b.utbytte)));
                }
                b.kildeskatt += belop;
                Hendelse::KildeskattMarked { belop }
            }
            Slag::Kjop => {
                let b = self.0.entry(l.isin.clone()).or_default();
                b.navn.clone_from(&l.verdipapir);
                b.deler = b.deler.or(Some(l.antall).filter(|n| n % ANDEL != 0));
                b.partier.push(Parti { isin: l.isin.clone(), navn: l.verdipapir.clone(), dato: l.dato.clone(), antall: l.antall, kost: belop });
                Hendelse::KjopMarked { belop }
            }
            Slag::Salg => {
                let Some(b) = self.0.get_mut(&l.isin).filter(|b| b.antall() >= l.antall) else {
                    return Err(tr!("{hvor}: salg av {solgt} aksjer i {isin}, men selskapet eier {eid}. Mangler et kjøp i fila, eller i beholdningen 01.01?", hvor, solgt = vis_antall(l.antall), isin = l.isin, eid = vis_antall(self.antall(&l.isin))));
                };
                let kost_foer = b.kost();
                // Først inn, først ut. Av et parti som selges delvis, går en forholdsmessig del av kostprisen.
                let (mut igjen, mut kost) = (l.antall, 0);
                while igjen > 0 {
                    let p = &mut b.partier[0];
                    if p.antall <= igjen {
                        igjen -= p.antall;
                        kost += p.kost;
                        b.partier.remove(0);
                    } else {
                        let del = andel(p.kost, igjen, p.antall);
                        p.kost -= del;
                        p.antall -= igjen;
                        kost += del;
                        igjen = 0;
                    }
                }
                // De solgte aksjene tar med seg sin del av nedskrivningen, etter kostpris.
                let nedskrevet = if b.partier.is_empty() { b.nedskrevet } else { andel(b.nedskrevet, kost, kost_foer.max(1)) };
                b.nedskrevet -= nedskrevet;
                Hendelse::SalgMarked { belop, kost, nedskrevet }
            }
        })
    }

    /// Verdsetter beholdningen 31.12. `verdier` er markedsverdien per verdipapir, i øre, fra
    /// oppgaven hos megleren. Hver aksje står til den laveste av kostpris og markedsverdi, for
    /// seg: at én har steget, veier ikke opp at en annen har falt. Gir hendelsene for årets
    /// reversering og nedskrivning.
    pub fn verdsett(&mut self, verdier: &BTreeMap<String, i64>) -> Result<Vec<Hendelse>, String> {
        let eid: Vec<&String> = self.0.iter().filter(|(_, b)| b.antall() > 0).map(|(isin, _)| isin).collect();
        if let Some(isin) = eid.iter().find(|isin| !verdier.contains_key(**isin)) {
            return Err(tr!("Markedsverdien 31.12 mangler for {isin} ({navn}). Den står i oppgaven fra megleren over beholdningen ved årets slutt.", isin, navn = self.0[*isin].navn));
        }
        if let Some((isin, v)) = verdier.iter().find(|(isin, v)| **v < 0 || !eid.contains(isin)) {
            return Err(if *v < 0 { tr!("Markedsverdien for {isin} kan ikke være negativ.", isin) } else { tr!("Det er oppgitt en markedsverdi for {isin}, men selskapet eier ikke det verdipapiret 31.12.", isin) });
        }
        let (mut ned, mut opp) = (0, 0);
        for (isin, b) in self.0.iter_mut().filter(|(_, b)| b.antall() > 0) {
            let skal = (b.kost() - verdier[isin]).max(0);
            if skal > b.nedskrevet {
                ned += skal - b.nedskrevet;
            } else {
                opp += b.nedskrevet - skal;
            }
            b.nedskrevet = skal;
        }
        let mut ut = Vec::new();
        if opp > 0 {
            ut.push(Hendelse::ReverseringMarked { belop: opp });
        }
        if ned > 0 {
            ut.push(Hendelse::NedskrivningMarked { belop: ned });
        }
        Ok(ut)
    }
}
