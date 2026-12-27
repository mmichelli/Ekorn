//! Skriver et hendelsesforløp fra Rust-modellen som en TLA+-modul, så TLC kan
//! kontrollere at `modell.rs` og `tla/Ekorn.tla` er samme modell (`tla/Rust.tla`).
//! Brukes bare under utvikling. Ingenting her kjører Java.

use crate::modell::{Aapning, Hendelse, Kategori, Saldo, Tilstand, KRONE};

fn felt(par: &[(&str, String)]) -> String {
    format!("[{}]", par.iter().map(|(k, v)| format!("{k} |-> {v}")).collect::<Vec<_>>().join(", "))
}

fn sann(b: bool) -> String {
    if b { "TRUE" } else { "FALSE" }.to_string()
}

pub fn hendelse(h: &Hendelse) -> String {
    use Hendelse::*;
    let mut par = vec![("type", format!("\"{}\"", h.navn()))];
    if let Some(b) = h.belop().or(h.belop_utenfor_bank()) {
        par.push(("belop", b.to_string()));
    }
    match *h {
        UtbytteMottatt { andel, .. } | UtbytteTilGode { andel, .. } => par.push(("andel", andel.to_string())),
        Kjop { kategori, .. } | LaanGitt { kategori, .. } | UtlaanNedbetalt { kategori, .. } | RenterUtlaan { kategori, .. } | RenterLagtTilUtlaan { kategori, .. } | NedskrivningEierpost { kategori, .. } | ReverseringEierpost { kategori, .. } => par.push(("kategori", format!("\"{}\"", kategori.navn()))),
        Salg { kost, kategori, .. } | SalgPaaKreditt { kost, kategori, .. } => {
            par.push(("kost", kost.to_string()));
            par.push(("kategori", format!("\"{}\"", kategori.navn())));
        }
        SalgDelvisBetalt { til_gode, kost, kategori, .. } => {
            par.push(("tilGode", til_gode.to_string()));
            par.push(("kost", kost.to_string()));
            par.push(("kategori", format!("\"{}\"", kategori.navn())));
        }
        SalgMarked { kost, nedskrevet, .. } => {
            par.push(("kost", kost.to_string()));
            par.push(("nedskrevet", nedskrevet.to_string()));
        }
        RenterSelskapslaan { konsern, .. } | RenterLagtTilLaan { konsern, .. } => par.push(("konsern", sann(konsern))),
        Kapitalforhoyelse { overkurs, .. } => par.push(("overkurs", overkurs.to_string())),
        Aarsslutt { ubetalt, avsetning } => {
            par.push(("ubetalt", ubetalt.to_string()));
            par.push(("avsetning", avsetning.to_string()));
        }
        _ => {}
    }
    felt(&par)
}

fn aapning(a: &Aapning) -> String {
    felt(&[("bank", a.bank.to_string()), ("datter", a.datter.to_string()), ("tilknyttet", a.tilknyttet.to_string()), ("andre", a.andre.to_string()), ("nedDatter", a.ned_datter.to_string()), ("nedTilknyttet", a.ned_tilknyttet.to_string()), ("nedAndre", a.ned_andre.to_string()), ("marked", a.marked.to_string()), ("markedNed", a.marked_ned.to_string()), ("megler", a.megler.to_string()), ("fordring", a.fordring.to_string()), ("salgssum", a.salgssum.to_string()), ("utlaanDatter", a.utlaan_datter.to_string()), ("utlaanTilknyttet", a.utlaan_tilknyttet.to_string()), ("utlaanAndre", a.utlaan_andre.to_string()), ("skattefordel", a.skattefordel.to_string()), ("aksjekapital", a.aksjekapital.to_string()), ("overkurs", a.overkurs.to_string()), ("annenEK", a.annen_ek.to_string()), ("laan", a.laan.to_string()), ("andreLaan", a.andre_laan.to_string()), ("banklaan", a.banklaan.to_string()), ("paalopt", a.paalopt.to_string()), ("lev", a.lev.to_string()), ("skatt", a.skatt.to_string()), ("avsatt", a.avsatt.to_string()), ("fremfoert", a.fremfoert.to_string())])
}

fn saldo(s: &Saldo) -> String {
    format!("({})", s.iter().map(|(k, v)| format!("{k} :> {v}")).collect::<Vec<_>>().join(" @@ "))
}

pub fn tilstand(t: &Tilstand) -> String {
    let (b, r, f) = (&t.bal, &t.res, &t.fjor);
    let n = |v: i64| v.to_string();
    felt(&[
        ("bal", felt(&[("bank", n(b.bank)), ("datter", n(b.datter)), ("tilknyttet", n(b.tilknyttet)), ("andre", n(b.andre)), ("nedDatter", n(b.ned_datter)), ("nedTilknyttet", n(b.ned_tilknyttet)), ("nedAndre", n(b.ned_andre)), ("marked", n(b.marked)), ("markedNed", n(b.marked_ned)), ("megler", n(b.megler)), ("fordring", n(b.fordring)), ("salgssum", n(b.salgssum)), ("utlaanDatter", n(b.utlaan_datter)), ("utlaanTilknyttet", n(b.utlaan_tilknyttet)), ("utlaanAndre", n(b.utlaan_andre)), ("skattefordel", n(b.skattefordel)), ("aksjekapital", n(b.aksjekapital)), ("overkurs", n(b.overkurs)), ("annenEK", n(b.annen_ek)), ("laan", n(b.laan)), ("andreLaan", n(b.andre_laan)), ("banklaan", n(b.banklaan)), ("terminer", n(b.terminer)), ("paalopt", n(b.paalopt)), ("lev", n(b.lev)), ("skatt", n(b.skatt)), ("skattTilGode", n(b.skatt_til_gode)), ("avsatt", n(b.avsatt))])),
        ("res", felt(&[("drift", n(r.drift)), ("utenFradrag", n(r.uten_fradrag)), ("utbFritatt", n(r.utb_fritatt)), ("utbDatterSjablon", n(r.utb_datter_sjablon)), ("utbAndre", n(r.utb_andre)), ("fin", n(r.fin)), ("renteSkattefri", n(r.rente_skattefri)), ("renteKonsern", n(r.rente_konsern)), ("renteTilKonsern", n(r.rente_til_konsern)), ("rente", n(r.rente)), ("renteAvSkatt", n(r.rente_av_skatt)), ("gevinst", n(r.gevinst)), ("tap", n(r.tap)), ("nedskrevet", n(r.nedskrevet)), ("reversert", n(r.reversert)), ("vedtatt", n(r.vedtatt)), ("vedtattUbetalt", n(r.vedtatt_ubetalt)), ("utbetalt", n(r.utbetalt)), ("ikkeKrevd", n(r.ikke_krevd)), ("skattFastsatt", n(r.skatt_fastsatt)), ("kildeskatt", n(r.kildeskatt)), ("utsatt", n(r.utsatt)), ("forhoyet", n(r.forhoyet)), ("tilbakebetalt", n(r.tilbakebetalt))])),
        ("fremfoert", n(t.fremfoert)),
        ("friEKSist", n(t.fri_ek_sist)),
        ("skattIB", n(t.skatt_ib)),
        ("fjor", felt(&[("drift", n(f.drift)), ("utenFradrag", n(f.uten_fradrag)), ("utbDatter", n(f.utb_datter)), ("utbAndre", n(f.utb_andre)), ("fin", n(f.fin)), ("renteSkattefri", n(f.rente_skattefri)), ("renteKonsern", n(f.rente_konsern)), ("renteTilKonsern", n(f.rente_til_konsern)), ("rente", n(f.rente)), ("renteAvSkatt", n(f.rente_av_skatt)), ("gevinst", n(f.gevinst)), ("tap", n(f.tap)), ("nedskrevet", n(f.nedskrevet)), ("reversert", n(f.reversert)), ("sklUtbytte", n(f.skl_utbytte)), ("sklInntekt", n(f.skl_inntekt)), ("anvendt", n(f.anvendt)), ("skattekostnad", n(f.skattekostnad)), ("skattIkkeKrevd", n(f.skatt_ikke_krevd)), ("skattFastsatt", n(f.skatt_fastsatt)), ("kildeskatt", n(f.kildeskatt)), ("utsatt", n(f.utsatt)), ("aarsresultat", n(f.aarsresultat)), ("vedtatt", n(f.vedtatt)), ("vedtattUbetalt", n(f.vedtatt_ubetalt)), ("utbetalt", n(f.utbetalt)), ("tilbakebetalt", n(f.tilbakebetalt)), ("avsetning", n(f.avsetning))])),
        ("aarNr", n(t.aar_nr)),
        ("saldo", saldo(&t.saldo)),
        ("ub", saldo(&t.ub)),
    ])
}

fn sekvens(deler: Vec<String>) -> String {
    format!("<<\n    {}\n>>", deler.join(",\n    "))
}

/// Det som gjelder i hver tilstand, i rekkefølgen fra tla/Ekorn.tla. `tests/tla_lister.rs` holder listene like.
pub const INVARIANTER: [&str; 19] = [
    "BalansenGaarOpp",
    "Proevebalanse",
    "HovedbokStemmer",
    "AvsluttetAarErDisponert",
    "SkattefordelDekketAvUnderskudd",
    "BanklaanFordeltVedAarsslutt",
    "IngenNegativePoster",
    "SkattTilGodeBareUtenGjeld",
    "MarkedTilLavesteVerdi",
    "EierposterHoeystTilKostpris",
    "VedtattHarDekning",
    "UtdelingHarDekning",
    "IngenSkattMedUnderskudd",
    "SkattKreverInntekt",
    "KildeskattUnderUtbytte",
    "IkkeKrevdUnder100",
    "FastsattSkattErOverNull",
    "SkattHoeystFastsatt",
    "BankenIkkeIMinusVedAarsslutt",
];

/// Det som gjelder for hvert steg fra en tilstand til den neste, i rekkefølgen fra tla/Ekorn.tla.
pub const EGENSKAPER: [&str; 26] = [
    "UtsattSkattErSkattekostnad",
    "UtenFradragGirIkkeFradrag",
    "RenteAvSkattGirIkkeFradrag",
    "SkattTilGodeErIkkeResultat",
    "RenteSkattefriErIkkeInntekt",
    "FastsattSkattErSkattekostnad",
    "OppgjoerRoererIkkeEK",
    "VedtattUbetaltErGjeld",
    "LaanRoererIkkeEK",
    "SelskapslaanBareRenterIResultat",
    "SelskapslaanNedBetaltEllerMotregnet",
    "BanklaanBareRenterIResultat",
    "PaaloepteRenterErRentekostnad",
    "UtlaanBareRenterIResultat",
    "BetalingErIkkeKostnad",
    "InnbetaltFordringErIkkeInntekt",
    "FordringErInntekt",
    "InnbetaltSalgssumErIkkeInntekt",
    "SalgssumKommerAvSalg",
    "OverfoeringErIkkeResultat",
    "KjopMarkedErIkkeKostnad",
    "VerdiendringErIkkeSkatt",
    "NedskrivningErIkkeSkatt",
    "SalgMaalesMotKostpris",
    "InnskuttKapitalBareInnbetalt",
    "OverkursBareTilbakebetalt",
];

/// (RustData.tla, RustData.cfg). `tilstander` har én mer enn `spor`, og `proever[n]`
/// er hendelsene som ble prøvd i `tilstander[n]`, med svaret Rust ga.
pub fn modul(a: &Aapning, spor: &[Hendelse], tilstander: &[Tilstand], proever: &[Vec<(Hendelse, bool)>]) -> (String, String) {
    assert_eq!(tilstander.len(), spor.len() + 1);
    assert_eq!(proever.len(), tilstander.len());
    let tla = format!(
        "------------------------------ MODULE RustData ------------------------------\nEXTENDS Rust\n\nd_Aapning == {}\n\nd_Spor == {}\n\nd_Forventet == {}\n\nd_Proever == {}\n\nd_Hendelser == {{}}\n=============================================================================\n",
        aapning(a),
        sekvens(spor.iter().map(hendelse).collect()),
        sekvens(tilstander.iter().map(tilstand).collect()),
        sekvens(proever.iter().map(|p| format!("<<{}>>", p.iter().map(|(h, ok)| felt(&[("h", hendelse(h)), ("ok", sann(*ok))])).collect::<Vec<_>>().join(", "))).collect()),
    );
    let cfg = format!(
        "SPECIFICATION SporSpec\nCONSTANTS\n    Krone = {KRONE}\n    Aapning <- d_Aapning\n    Hendelser <- d_Hendelser\n    Spor <- d_Spor\n    Forventet <- d_Forventet\n    Proever <- d_Proever\nINVARIANTS\n{}\n    RustStemmer\n    RustVakter\nPROPERTIES\n{}\n",
        INVARIANTER.map(|n| format!("    {n}")).join("\n"),
        EGENSKAPER.map(|n| format!("    {n}")).join("\n"),
    );
    (tla, cfg)
}

/// Enkel, fast tallgenerator: samme frø gir samme forløp på alle maskiner.
pub struct Tilfeldig(pub u64);

impl Tilfeldig {
    pub fn neste(&mut self, under: u64) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 33) % under
    }

    fn kategori(&mut self) -> Kategori {
        [Kategori::Datter, Kategori::Tilknyttet, Kategori::Andre][self.neste(3) as usize]
    }

    fn belop(&mut self) -> i64 {
        const B: [i64; 12] = [0, 1, 33, 99, 100, 101, 3_333, 5_000, 12_345, 100_000, 1_000_000, 2_500_000];
        B[self.neste(B.len() as u64) as usize]
    }

    pub fn hendelse(&mut self) -> Hendelse {
        use Hendelse::*;
        const ANDELER: [i64; 8] = [0, 1, 1999, 2000, 9000, 9001, 10_000, 10_001];
        let belop = self.belop();
        match self.neste(67) {
            0 => InnskuddEier { belop },
            1 => NedbetalingLaan { belop },
            2 => UtbetalingAvsetning { belop },
            3 => UtbytteVedtatt { belop },
            4 => UtbytteMottatt { belop, andel: ANDELER[self.neste(8) as usize] },
            5 => Renteinntekt { belop },
            6 => Debetrente { belop },
            7 => Driftskostnad { belop },
            8 => Kjop { belop, kategori: self.kategori() },
            9 => Salg { belop, kost: self.belop(), kategori: self.kategori() },
            10 => SkattBetalt { belop },
            11 => LeverandorBetalt { belop },
            // Bare hele resten går ut: oftest skatten ved inngangen, eller den minus 100 eller 5 000.
            12 => SkattIkkeKrevd { belop: [6_300, 9_999, 10_000, 9_900, 5_000, belop][self.neste(6) as usize] },
            13 => LaanFraSelskap { belop },
            14 => NedbetalingSelskapslaan { belop },
            15 => RenterSelskapslaan { belop, konsern: self.neste(2) == 1 },
            16 => RenterLagtTilLaan { belop, konsern: self.neste(2) == 1 },
            17 => UtbytteVedtattUbetalt { belop },
            18 => TilMegler { belop },
            19 => FraMegler { belop },
            20 => KjopMarked { belop },
            21 => SalgMarked { belop, kost: self.belop(), nedskrevet: [0, 0, 33, 5_000, 100_000][self.neste(5) as usize] },
            22 => UtbytteMarked { belop },
            23 => RenteMegler { belop },
            24 => KostnadMegler { belop },
            25 => NedskrivningMarked { belop },
            26 => ReverseringMarked { belop },
            27 => KildeskattMarked { belop },
            28 => UtbytteTilGode { belop, andel: ANDELER[self.neste(8) as usize] },
            29 => FordringInnbetalt { belop },
            30 => LaanGitt { belop, kategori: self.kategori() },
            31 => UtlaanNedbetalt { belop, kategori: self.kategori() },
            32 => RenterUtlaan { belop, kategori: self.kategori() },
            33 => RenterLagtTilUtlaan { belop, kategori: self.kategori() },
            34 => SalgPaaKreditt { belop, kost: self.belop(), kategori: self.kategori() },
            35 => SalgDelvisBetalt { belop, til_gode: self.belop(), kost: self.belop(), kategori: self.kategori() },
            36 => SalgssumInnbetalt { belop },
            37 => NedskrivningEierpost { belop, kategori: self.kategori() },
            38 => ReverseringEierpost { belop, kategori: self.kategori() },
            // Overkursen er oftest lovlig (null eller en del av beløpet), og av og til for stor eller negativ.
            39 => Kapitalforhoyelse { belop, overkurs: [0, 0, belop / 3, belop - 1, belop, self.belop(), -1][self.neste(7) as usize] },
            40 => OverkursTilbakebetalt { belop },
            41 => BanklaanOpptatt { belop },
            42 => BanklaanBetalt { belop },
            43 => RenterBanklaan { belop },
            44 => RenterPaaloept { belop },
            47 => KostnadUtenFradrag { belop },
            50 => FordringMotregnet { belop },
            51 => SalgssumMotregnet { belop },
            53 => RenteAvSkatt { belop },
            // Skatt til gode stenger årsavslutningen til den er betalt tilbake. Beløpet er
            // derfor fast, og tilbakebetalingen trekkes oftere enn betalingen, så forløpene
            // fortsatt krysser årsskifter. Av og til er tilbakebetalingen for stor.
            54 => SkattForMye { belop: 5_000 },
            55..=58 => SkattTilbake { belop: [5_000, 5_000, 5_000, belop][self.neste(4) as usize] },
            59 => RenteSkattTilbake { belop },
            // Fjorårets skatt fastsatt annerledes enn avsatt. Skatten ved inngangen betales av
            // og til med nøyaktig det som sto der, så «fastsatt høyere» også prøves der den er
            // tillatt.
            60 => SkattBetalt { belop: [6_300, 9_999, 10_000][self.neste(3) as usize] },
            61 => SkattFastsattHoyere { belop },
            62 => SkattFastsattTilbake { belop },
            65 | 66 => SkattFastsattMotTilGode { belop: [5_000, 100, 33, belop][self.neste(4) as usize] },
            63 | 64 => SkattFastsattLavere { belop: [33, 100, 5_000, belop][self.neste(4) as usize] },
            // Oftest null eller et lite beløp, så året kan avsluttes, og av og til for mye.
            45 | 46 => UtsattSkattefordel { belop: [0, 0, 33, 100_000, belop][self.neste(5) as usize] },
            _ => Aarsslutt { ubetalt: self.belop() - if self.neste(20) == 0 { 1 } else { 0 }, avsetning: if self.neste(2) == 0 { 0 } else { self.belop() } },
        }
    }
}

/// Et tilfeldig, lovlig forløp på `lengde` hendelser, med `per_steg` prøvde hendelser i hver tilstand.
pub fn tilfeldig_forloep(froe: u64, lengde: usize, per_steg: usize) -> (Aapning, Vec<Hendelse>, Vec<Tilstand>, Vec<Vec<(Hendelse, bool)>>) {
    let mut t = Tilfeldig(froe);
    // Betalbar skatt 01.01 under og over 100 kr, så skatt som ikke kreves inn prøves begge veier.
    const SKATT: [i64; 4] = [0, 6_300, 9_999, 10_000];
    let skatt = SKATT[t.neste(4) as usize];
    // Overkurs i noen av forløpene: den kan ikke deles ut.
    let overkurs = [0, 200_000][t.neste(2) as usize];
    // Børsnoterte aksjer, noen skrevet ned, og penger hos megleren i noen av forløpene.
    let (marked, marked_ned, megler) = [(0, 0, 0), (1_000_000, 0, 500_000), (1_000_000, 105_000, 12_345)][t.neste(3) as usize];
    // Utbytte selskapet har til gode fra før, i noen av forløpene.
    let fordring = [0, 100_000][t.neste(2) as usize];
    // Salgssum selskapet har til gode fra før, i noen av forløpene.
    let salgssum = [0, 250_000][t.neste(2) as usize];
    // Lån til et datterselskap fra før, i noen av forløpene.
    let utlaan_datter = [0, 300_000][t.neste(2) as usize];
    // Aksjer i et annet selskap som er skrevet ned fra før, i noen av forløpene.
    let ned_andre = [0, 250_000][t.neste(2) as usize];
    // Lån i banken fra før, med og uten påløpte renter, i noen av forløpene.
    let (banklaan, paalopt) = [(0, 0), (800_000, 0), (800_000, 5_000)][t.neste(3) as usize];
    // Underskudd til fremføring fra før, med og uten utsatt skattefordel, i noen av forløpene.
    let (fremfoert, skattefordel) = [(0, 0), (2_000_000, 0), (2_000_000, 440_000), (2_000_000, 100_000)][t.neste(4) as usize];
    let a = Aapning { marked, marked_ned, megler, fordring, salgssum, utlaan_datter, skattefordel, tilknyttet: 500_000, andre: 1_000_000, ned_andre, aksjekapital: 3_000_000, overkurs, annen_ek: 500_000 + t.belop(), laan: 500_000, andre_laan: 700_000, banklaan, paalopt, skatt, fremfoert, ..Default::default() };
    let a = Aapning { bank: a.aksjekapital + a.overkurs + a.annen_ek + a.laan + a.andre_laan + a.banklaan + a.paalopt + a.skatt - a.skattefordel - a.tilknyttet - (a.andre - a.ned_andre) - (a.marked - a.marked_ned) - a.megler - a.fordring - a.salgssum - a.utlaan_datter, ..a };
    let (mut spor, mut tilstander, mut proever) = (Vec::new(), vec![Tilstand::ny(&a)], Vec::new());
    while spor.len() < lengde {
        let naa = tilstander.last().unwrap().clone();
        let h = t.hendelse();
        let mut prover: Vec<(Hendelse, bool)> = (0..per_steg).map(|_| t.hendelse()).map(|p| (naa.utfoer(&p).is_some(), p)).map(|(ok, p)| (p, ok)).collect();
        match naa.utfoer(&h) {
            Some((neste, _)) => {
                proever.push(prover);
                spor.push(h);
                tilstander.push(neste);
            }
            None => {
                // Den nektede hendelsen prøves også av TLC, i neste runde.
                prover.clear();
            }
        }
    }
    let siste = tilstander.last().unwrap().clone();
    proever.push((0..per_steg).map(|_| t.hendelse()).map(|p| (siste.utfoer(&p).is_some(), p)).map(|(ok, p)| (p, ok)).collect());
    (a, spor, tilstander, proever)
}

#[cfg(test)]
mod tester {
    use super::*;

    #[test]
    fn forloepet_er_lovlig_og_likt_for_samme_froe() {
        let (a, spor, tilstander, proever) = tilfeldig_forloep(7, 200, 5);
        assert_eq!((spor.len(), tilstander.len(), proever.len()), (200, 201, 201));
        assert!(tilstander.iter().all(|t| t.brutt_invariant().is_none()));
        assert!(spor.iter().any(|h| matches!(h, Hendelse::Aarsslutt { .. })), "forløpet skal krysse et årsskifte");
        // Skatt som ikke kreves inn skal prøves både der modellen tillater den og der den nekter.
        let ikke_krevd: Vec<bool> = (1..=10).flat_map(|f| tilfeldig_forloep(f, 40, 6).3.into_iter().flatten()).filter(|(h, _)| matches!(h, Hendelse::SkattIkkeKrevd { .. })).map(|(_, ok)| ok).collect();
        assert!(ikke_krevd.contains(&true) && ikke_krevd.contains(&false), "{ikke_krevd:?}");
        let (nektet, tillatt) = proever.iter().flatten().fold((0, 0), |(n, t), (_, ok)| if *ok { (n, t + 1) } else { (n + 1, t) });
        assert!(nektet > 100 && tillatt > 100, "begge utfall skal prøves: {nektet} nektet, {tillatt} tillatt");
        assert_eq!(modul(&a, &spor, &tilstander, &proever), { let (a, s, t, p) = tilfeldig_forloep(7, 200, 5); modul(&a, &s, &t, &p) });
    }

    #[test]
    fn hendelsene_for_boersnoterte_aksjer_proeves_begge_veier() {
        let proevd: Vec<(&'static str, bool)> = (1..=20).flat_map(|f| tilfeldig_forloep(f, 40, 6).3.into_iter().flatten()).map(|(h, ok)| (h.navn(), ok)).collect();
        for navn in ["til_megler", "fra_megler", "kjop_marked", "salg_marked", "utbytte_marked", "kildeskatt_marked", "rente_megler", "kostnad_megler", "nedskrivning_marked", "reversering_marked", "utbytte_til_gode", "fordring_innbetalt", "laan_gitt", "utlaan_nedbetalt", "renter_utlaan", "renter_lagt_til_utlaan", "salg_paa_kreditt", "salg_delvis_betalt", "salgssum_innbetalt", "nedskrivning_eierpost", "reversering_eierpost", "kapitalforhoyelse", "overkurs_tilbakebetalt", "banklaan_betalt", "renter_banklaan", "renter_paaloept", "utsatt_skattefordel", "fordring_motregnet", "salgssum_motregnet"] {
            for utfall in [true, false] {
                assert!(proevd.contains(&(navn, utfall)), "{navn} ble aldri {}", if utfall { "tillatt" } else { "nektet" });
            }
        }
        // Skatt til gode: betalingen nektes når selskapet skylder skatt, og tilbakebetalingen
        // når den er større enn det selskapet har til gode. Rentene på den nektes aldri.
        for navn in ["skatt_for_mye", "skatt_tilbake"] {
            for utfall in [true, false] {
                assert!(proevd.contains(&(navn, utfall)), "{navn} ble aldri {}", if utfall { "tillatt" } else { "nektet" });
            }
        }
        assert!(proevd.contains(&("rente_skatt_tilbake", true)));
        // Fjorårets skatt fastsatt annerledes enn avsatt: hver av de tre prøves begge veier.
        for navn in ["skatt_fastsatt_hoyere", "skatt_fastsatt_tilbake", "skatt_fastsatt_lavere"] {
            for utfall in [true, false] {
                assert!(proevd.contains(&(navn, utfall)), "{navn} ble aldri {}", if utfall { "tillatt" } else { "nektet" });
            }
        }
        // Fastsatt høyere mot skatt til gode krever at skatten er gjort opp og forskuddsskatten
        // var for stor, så den tillates sjelden: flere forløp til.
        let mot_til_gode: Vec<bool> = (1..=300).flat_map(|f| tilfeldig_forloep(f, 40, 6).3.into_iter().flatten()).filter(|(h, _)| matches!(h, Hendelse::SkattFastsattMotTilGode { .. })).map(|(_, ok)| ok).collect();
        assert!(mot_til_gode.contains(&true) && mot_til_gode.contains(&false), "{} prøvd, {} tillatt", mot_til_gode.len(), mot_til_gode.iter().filter(|ok| **ok).count());
        // Avsatt 100 kr eller mer: skatten kreves ikke inn først når resten er under 100 kr.
        let over_100 = (1..=300).any(|f| {
            let (_, _, tilstander, proever) = tilfeldig_forloep(f, 40, 6);
            tilstander.iter().zip(&proever).any(|(t, p)| t.skatt_ib >= 100 * KRONE && p.iter().any(|(h, ok)| *ok && matches!(h, Hendelse::SkattIkkeKrevd { .. })))
        });
        assert!(over_100);
        // Et salg av nedskrevne aksjer skal også ha gått gjennom, ikke bare salg uten nedskrivning.
        let nedskrevet_solgt = (1..=12).flat_map(|f| tilfeldig_forloep(f, 40, 6).3.into_iter().flatten()).any(|(h, ok)| ok && matches!(h, Hendelse::SalgMarked { nedskrevet, .. } if nedskrevet > 0));
        assert!(nedskrevet_solgt);
    }

    #[test]
    fn hendelser_skrives_som_i_ekorn_tla() {
        assert_eq!(hendelse(&Hendelse::Salg { belop: 5, kost: 3, kategori: Kategori::Tilknyttet }), "[type |-> \"salg\", belop |-> 5, kost |-> 3, kategori |-> \"tilknyttet\"]");
        assert_eq!(hendelse(&Hendelse::Aarsslutt { ubetalt: 0, avsetning: 7 }), "[type |-> \"aarsslutt\", ubetalt |-> 0, avsetning |-> 7]");
        assert_eq!(hendelse(&Hendelse::SalgMarked { belop: 5, kost: 3, nedskrevet: 1 }), "[type |-> \"salg_marked\", belop |-> 5, kost |-> 3, nedskrevet |-> 1]");
        assert_eq!(hendelse(&Hendelse::NedskrivningMarked { belop: 4 }), "[type |-> \"nedskrivning_marked\", belop |-> 4]");
        assert_eq!(hendelse(&Hendelse::SkattIkkeKrevd { belop: 6300 }), "[type |-> \"skatt_ikke_krevd\", belop |-> 6300]");
        assert_eq!(hendelse(&Hendelse::BanklaanBetalt { belop: 40 }), "[type |-> \"banklaan_betalt\", belop |-> 40]");
        assert_eq!(hendelse(&Hendelse::RenterBanklaan { belop: 0 }), "[type |-> \"renter_banklaan\", belop |-> 0]");
        assert_eq!(hendelse(&Hendelse::RenterPaaloept { belop: 45 }), "[type |-> \"renter_paaloept\", belop |-> 45]");
        assert_eq!(hendelse(&Hendelse::UtsattSkattefordel { belop: 0 }), "[type |-> \"utsatt_skattefordel\", belop |-> 0]");
    }
}
