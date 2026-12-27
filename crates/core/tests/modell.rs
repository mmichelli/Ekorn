//! Bokføringsmodellen i Rust. Forventningene er de samme som tla/Ekorn.tla gir.
//! Ingen av testene trenger Java: TLC kjøres for seg (se docs/tla.md).

use ekorn_core::modell::{Aapning, Hendelse as H, Kategori, Tilstand};
use ekorn_core::spor::{self, klassifiser, sjekk, Selskap};

const FIXTURE: &str = include_str!("../../../tests/fixtures/regnskap/regnskap.2025.md");
const SELSKAP: &str = include_str!("../../../selskap.example.yaml");

fn aapning() -> Aapning {
    Aapning { bank: 4_500_000, andre: 5_000_000, aksjekapital: 3_000_000, annen_ek: 1_500_000, laan: 5_000_000, ..Default::default() }
}

fn kjor(hendelser: &[H]) -> Tilstand {
    let mut t = Tilstand::ny(&aapning());
    for h in hendelser {
        let (neste, bilag) = t.utfoer(h).unwrap_or_else(|| panic!("nektet: {h:?}"));
        for b in &bilag {
            assert_eq!(b.iter().map(|(_, v)| v).sum::<i64>(), 0, "bilaget går ikke i null: {b:?}");
        }
        t = neste;
        assert_eq!(t.brutt_invariant(), None, "etter {h:?}");
    }
    t
}

fn tall(t: &Tilstand, felt: &str) -> i64 {
    t.beregnet().into_iter().find(|(k, _)| *k == felt).unwrap_or_else(|| panic!("mangler {felt}")).1
}

fn med(endringer: &[(&str, &str)]) -> spor::Sjekk {
    let mut tekst = FIXTURE.to_string();
    for (gammel, ny) in endringer {
        assert!(tekst.contains(gammel), "fixturet har ikke lenger: {gammel}");
        tekst = tekst.replace(gammel, ny);
    }
    sjekk(&tekst, None).unwrap()
}

fn har(s: &spor::Sjekk, deler: &[&str]) -> bool {
    s.avvik.iter().any(|a| deler.iter().all(|d| a.contains(d)))
}

// --- Modellen -----------------------------------------------------------------

#[test]
fn aapningsbalansen_gaar_opp() {
    let t = Tilstand::ny(&aapning());
    assert_eq!(t.brutt_invariant(), None);
    assert_eq!(t.saldo[&1920], 4_500_000);
    assert_eq!(t.saldo[&2250], -5_000_000);
    assert_eq!(t.fri_ek_sist, 1_500_000);
}

#[test]
fn ubalansert_aapning_bryter_proevebalansen() {
    let t = Tilstand::ny(&Aapning { bank: 4_400_000, ..aapning() });
    assert_eq!(t.brutt_invariant(), Some("Proevebalanse"));
}

#[test]
fn fixtureaaret_haand_for_haand() {
    let t = kjor(&[
        H::Driftskostnad { belop: 5_000 },
        H::UtbytteMottatt { belop: 1_250_000, andel: 2500 },
        H::InnskuddEier { belop: 2_000_000 },
        H::UtbytteVedtatt { belop: 1_000_000 },
        H::Driftskostnad { belop: 2_500 },
        H::Driftskostnad { belop: 5_000 },
        H::Renteinntekt { belop: 3_800 },
        H::Aarsslutt { ubetalt: 0, avsetning: 0 },
    ]);
    for (felt, verdi) in [
        ("bankinnskudd", 6_741_300),
        ("annen_egenkapital", 1_735_000),
        ("laan_fra_aksjonaer", 7_000_000),
        ("betalbar_skatt", 6_300),
        ("skattekostnad", 6_300),
        ("skattepliktig_utbytte", 37_500),
        ("skattepliktig_inntekt_foer_fradrag", 28_800),
        ("aarsresultat", 1_235_000),
        ("sum_eiendeler", 11_741_300),
        ("sum_egenkapital_og_gjeld", 11_741_300),
        ("utbytte_vedtatt_i_aaret", 1_000_000),
        ("utbytte_utbetalt", 1_000_000),
    ] {
        assert_eq!(tall(&t, felt), verdi, "{felt}");
    }
    assert_eq!(t.aar_nr, 1);
    assert!(t.ub.iter().filter(|(k, _)| **k >= 3000).map(|(_, v)| v).sum::<i64>() == 0, "resultatkontoene er disponert");
    assert_eq!(t.ub[&8300], 6_300);
    assert!(t.saldo.iter().all(|(k, v)| *k < 3000 || *v == 0), "resultatkontoene starter neste år på null");
}

#[test]
fn vaktene_nekter() {
    let t = Tilstand::ny(&aapning());
    let nektes = |t: &Tilstand, h: H| assert!(t.utfoer(&h).is_none(), "skulle vært nektet: {h:?}");
    nektes(&t, H::NedbetalingLaan { belop: 5_000_001 });
    assert!(t.utfoer(&H::NedbetalingLaan { belop: 5_000_000 }).is_some());
    nektes(&t, H::UtbetalingAvsetning { belop: 1 });
    nektes(&t, H::UtbytteVedtatt { belop: 1_500_001 });
    assert!(t.utfoer(&H::UtbytteVedtatt { belop: 1_500_000 }).is_some());
    nektes(&t, H::SkattBetalt { belop: 1 });
    nektes(&t, H::LeverandorBetalt { belop: 1 });
    nektes(&t, H::Salg { belop: 100, kost: 100, kategori: Kategori::Datter });
    nektes(&t, H::Salg { belop: 100, kost: 5_000_001, kategori: Kategori::Andre });
    nektes(&t, H::Driftskostnad { belop: 0 });
    nektes(&t, H::Renteinntekt { belop: -5 });
    nektes(&t, H::UtbytteMottatt { belop: 100, andel: 0 });
    nektes(&t, H::UtbytteMottatt { belop: 100, andel: 10_001 });
    nektes(&t, H::Aarsslutt { ubetalt: -1, avsetning: 0 });
    // Avsetning uten dekning: fri egenkapital er 15 000.
    nektes(&t, H::Aarsslutt { ubetalt: 0, avsetning: 1_500_001 });
    assert!(t.utfoer(&H::Aarsslutt { ubetalt: 0, avsetning: 1_500_000 }).is_some());
}

#[test]
fn vedtatt_utbytte_summeres_mot_samme_grunnlag() {
    let t = kjor(&[H::UtbytteVedtatt { belop: 1_000_000 }]);
    assert!(t.utfoer(&H::UtbytteVedtatt { belop: 500_001 }).is_none());
    assert!(t.utfoer(&H::UtbytteVedtatt { belop: 500_000 }).is_some());
}

/// Hvert utbytte følger eierandelen i selskapet det kom fra: over 90 % er helt fritatt, og
/// nøyaktig 90 % og nedover gir sjablonen, også når året har begge.
#[test]
fn utbytte_over_og_under_90_prosent_i_samme_aar_foeres_hver_for_seg() {
    let over = kjor(&[H::UtbytteMottatt { belop: 100_000, andel: 9001 }]);
    let begge = steg(&over, H::UtbytteMottatt { belop: 200_000, andel: 9000 });
    assert_eq!((begge.res.utb_fritatt, begge.res.utb_datter_sjablon, begge.res.utb_andre), (100_000, 200_000, 0));
    let med_andre = steg(&begge, H::UtbytteMottatt { belop: 300_000, andel: 1999 });
    assert_eq!((med_andre.res.utb_fritatt, med_andre.res.utb_datter_sjablon, med_andre.res.utb_andre), (100_000, 200_000, 300_000));
    let slutt = steg(&med_andre, H::Aarsslutt { ubetalt: 0, avsetning: 0 });
    // Tre prosent av 2 000 kr og 3 000 kr. De 1 000 kr fra datterselskapet er helt fritatt.
    assert_eq!((tall(&slutt, "utbytte_fra_datterselskap"), tall(&slutt, "utbytte_fra_andre_aksjer"), tall(&slutt, "skattepliktig_utbytte")), (300_000, 300_000, 15_000));
    let under = kjor(&[H::UtbytteMottatt { belop: 100, andel: 2000 }]);
    assert!(under.utfoer(&H::UtbytteMottatt { belop: 100, andel: 9001 }).is_some());
}

#[test]
fn sjablonen_rundes_opp_og_skatten_ned_til_hel_krone() {
    // 3 % av 1,00 kr er 3 øre: sjablonen rundes opp til 1 kr. 22 % av 1 kr er 22 øre, og
    // skatten rundes ned til nærmeste hele krone (skattebetalingsforskriften § 10-4-4): 0 kr.
    let t = kjor(&[H::UtbytteMottatt { belop: 100, andel: 1000 }, H::Aarsslutt { ubetalt: 0, avsetning: 0 }]);
    assert_eq!(tall(&t, "skattepliktig_utbytte"), 100);
    assert_eq!(tall(&t, "skattekostnad"), 0);
    // 288 kr skattepliktig gir 63,36 kr: 63 kr. 1 000 kr gir nøyaktig 220 kr.
    let t = kjor(&[H::Renteinntekt { belop: 28_800 }, H::Aarsslutt { ubetalt: 0, avsetning: 0 }]);
    assert_eq!(tall(&t, "skattekostnad"), 6_300);
    let t = kjor(&[H::Renteinntekt { belop: 100_000 }, H::Aarsslutt { ubetalt: 0, avsetning: 0 }]);
    assert_eq!(tall(&t, "skattekostnad"), 22_000);
    // 4 kr gir 88 øre: 0 kr.
    let t = kjor(&[H::Renteinntekt { belop: 400 }, H::Aarsslutt { ubetalt: 0, avsetning: 0 }]);
    assert_eq!(tall(&t, "skattekostnad"), 0);
    // Over 90 %: fullt fritatt.
    let t = kjor(&[H::UtbytteMottatt { belop: 1_000_000, andel: 10_000 }, H::Aarsslutt { ubetalt: 0, avsetning: 0 }]);
    assert_eq!(tall(&t, "skattepliktig_utbytte"), 0);
    assert_eq!(tall(&t, "skattekostnad"), 0);
}

/// Skattemeldingen føres i hele kroner, og Skatteetaten regner skatten av de tallene. Bøkene
/// skal gi den samme skatten, ikke en krone mer eller mindre.
#[test]
fn skatten_regnes_av_hele_kroner_som_i_skattemeldingen() {
    // 24 645 - 10 472 = 14 173 kr, og 22 % er 3 118,06. I øre ble det 3 117,99.
    let t = kjor(&[H::Renteinntekt { belop: 2_464_491 }, H::Driftskostnad { belop: 1_047_238 }, H::Aarsslutt { ubetalt: 0, avsetning: 0 }]);
    assert_eq!(tall(&t, "skattepliktig_inntekt_foer_fradrag"), 1_417_300);
    assert_eq!(tall(&t, "skattekostnad"), 311_800);
    // Regnskapet selv er fortsatt i øre.
    assert_eq!(tall(&t, "aarsresultat"), 2_464_491 - 1_047_238 - 311_800);
    // Hver post rundes for seg, og en halv krone til nærmeste partall: 0,50 er 0 og 1,50 er 2.
    let t = kjor(&[H::Renteinntekt { belop: 150 }, H::Driftskostnad { belop: 50 }, H::Aarsslutt { ubetalt: 0, avsetning: 0 }]);
    assert_eq!(tall(&t, "skattepliktig_inntekt_foer_fradrag"), 200);
}

#[test]
fn underskudd_til_fremfoering_er_i_hele_kroner() {
    let t = kjor(&[H::Driftskostnad { belop: 12_345 }, H::Aarsslutt { ubetalt: 0, avsetning: 0 }]);
    assert_eq!(t.fremfoert, 12_300);
    // Øre i et underskudd fra før telles ikke: skattemeldingen har dem ikke.
    let mut t = Tilstand::ny(&Aapning { fremfoert: 10_099, ..aapning() });
    for h in [H::Renteinntekt { belop: 20_000 }, H::Aarsslutt { ubetalt: 0, avsetning: 0 }] {
        t = t.utfoer(&h).unwrap().0;
        assert_eq!(t.brutt_invariant(), None);
    }
    assert_eq!((tall(&t, "anvendt_fremfoert_underskudd"), tall(&t, "skattekostnad"), t.fremfoert), (10_000, 2_200, 0));
}

/// Fixturet med et gebyr på 26,60 i stedet for 25, og skatten regnet i øre slik Ekorn gjorde før:
/// 22 % av 286,40 er 63 kr. I hele kroner er inntekten 286 kr, og skatten 62 kr.
const GAMMEL_AVRUNDING: [(&str, &str); 7] = [
    ("| Andre driftskostnader | 125 |", "| Andre driftskostnader | 126,60 |"),
    ("| **Årsresultat** | 12 350 |", "| **Årsresultat** | 12 348,40 |"),
    ("| Annen egenkapital | 17 350 |", "| Annen egenkapital | 17 348,40 |"),
    ("| Bankinnskudd | 67 413 |", "| Bankinnskudd | 67 411,40 |"),
    ("| 117 413 |", "| 117 411,40 |"),
    ("| Gebyr betaling | -25 |", "| Gebyr betaling | -26,60 |"),
    ("| 288 |", "| INNTEKT |"),
];

/// Et år ført før skatten ble regnet av hele kroner, er ikke galt ført. Er det låst, er det en
/// merknad, og er det åpent, et avvik: da føres det på nytt.
#[test]
fn et_laast_aar_med_skatten_regnet_i_oere_er_en_merknad() {
    let gammel = |inntekt: &str| {
        let mut s = FIXTURE.to_string();
        for (a, b) in GAMMEL_AVRUNDING {
            assert!(s.contains(a), "fixturet har ikke lenger: {a}");
            s = s.replace(a, &b.replace("INNTEKT", inntekt));
        }
        sjekk(&s, None).unwrap()
    };
    let s = gammel("286,40");
    assert!(!s.avvik.is_empty());
    let laast = s.som_laast();
    assert!(laast.avvik.is_empty(), "{:?}", laast.avvik);
    assert!(laast.merknader.iter().any(|m| m.contains("øre")), "{:?}", laast.merknader);
    // Et tall som er galt på en annen måte, er fortsatt et avvik.
    assert!(!gammel("296,40").som_laast().avvik.is_empty());
}

#[test]
fn underskudd_fremfoeres_og_brukes() {
    let aar1 = kjor(&[H::Driftskostnad { belop: 50_000 }, H::Aarsslutt { ubetalt: 10_000, avsetning: 0 }]);
    assert_eq!(aar1.fremfoert, 60_000);
    assert_eq!(tall(&aar1, "skattekostnad"), 0);
    assert_eq!(tall(&aar1, "leverandoergjeld"), 10_000);
    assert_eq!(tall(&aar1, "andre_driftskostnader"), 60_000);
    // År to: 1 000 kr i renter. 600 kr av underskuddet brukes, skatt av 400 kr er 88 kr.
    let mut t = aar1;
    for h in [H::LeverandorBetalt { belop: 10_000 }, H::Renteinntekt { belop: 100_000 }, H::Aarsslutt { ubetalt: 0, avsetning: 0 }] {
        t = t.utfoer(&h).unwrap().0;
        assert_eq!(t.brutt_invariant(), None);
    }
    assert_eq!(tall(&t, "anvendt_fremfoert_underskudd"), 60_000);
    assert_eq!(tall(&t, "skattekostnad"), 8_800);
    assert_eq!(t.fremfoert, 0);
    assert_eq!(tall(&t, "andre_driftskostnader"), 0, "betaling av fjorårets regning er ikke en ny kostnad");
    assert_eq!(t.aar_nr, 2);
}

#[test]
fn salg_gir_gevinst_eller_tap_utenfor_skatten() {
    let t = kjor(&[H::Salg { belop: 6_000_000, kost: 5_000_000, kategori: Kategori::Andre }, H::Aarsslutt { ubetalt: 0, avsetning: 0 }]);
    assert_eq!(tall(&t, "gevinst_ved_realisasjon_av_aksjer"), 1_000_000);
    assert_eq!(tall(&t, "andre_aksjer"), 0);
    assert_eq!(tall(&t, "skattekostnad"), 0);
    let t = kjor(&[H::Salg { belop: 2_000_000, kost: 2_500_000, kategori: Kategori::Andre }, H::Aarsslutt { ubetalt: 0, avsetning: 0 }]);
    assert_eq!(tall(&t, "tap_ved_realisasjon_av_aksjer"), 500_000);
    assert_eq!(tall(&t, "andre_aksjer"), 2_500_000);
}

#[test]
fn tilknyttet_selskap_har_egen_konto_og_linje_i_balansen() {
    let t = kjor(&[H::Kjop { belop: 1_000_000, kategori: Kategori::Tilknyttet }, H::Aarsslutt { ubetalt: 0, avsetning: 0 }]);
    assert_eq!(tall(&t, "investeringer_i_tilknyttet_selskap"), 1_000_000);
    assert_eq!(tall(&t, "andre_aksjer"), 5_000_000);
    assert_eq!(tall(&t, "sum_eiendeler"), 4_500_000 - 1_000_000 + 5_000_000 + 1_000_000);
    assert_eq!(t.saldo[&1330], 1_000_000);
    assert_eq!(t.saldo[&1350], 5_000_000);
    // Salget tar kostprisen ut av linjen eierposten står på.
    assert!(t.utfoer(&H::Salg { belop: 100, kost: 1_000_001, kategori: Kategori::Tilknyttet }).is_none());
    let (etter, bilag) = t.utfoer(&H::Salg { belop: 1_200_000, kost: 1_000_000, kategori: Kategori::Tilknyttet }).unwrap();
    assert_eq!(etter.bal.tilknyttet, 0);
    assert_eq!(etter.bal.andre, 5_000_000);
    assert!(bilag[0].contains(&(1330, -1_000_000)) && bilag[0].contains(&(8078, -200_000)), "{bilag:?}");
    assert_eq!(etter.brutt_invariant(), None);
}

#[test]
fn eierandelen_avgjoer_linjen_i_balansen() {
    let aapning = |yaml: &str| Selskap::les(yaml).unwrap().aapning;
    // Fjordheim Teknologi AS, 25 %: betydelig innflytelse (rskl. § 1-4).
    let a = aapning(SELSKAP);
    assert_eq!((a.datter, a.tilknyttet, a.andre), (0, 5_000_000, 0));
    let a = aapning(&SELSKAP.replace("eierandel_prosent: 25", "eierandel_prosent: 19.99"));
    assert_eq!((a.datter, a.tilknyttet, a.andre), (0, 0, 5_000_000));
    let a = aapning(&SELSKAP.replace("eierandel_prosent: 25", "eierandel_prosent: 20"));
    assert_eq!((a.datter, a.tilknyttet, a.andre), (0, 5_000_000, 0));
    let a = aapning(&SELSKAP.replace("eierandel_prosent: 25", "eierandel_prosent: 50.01"));
    assert_eq!((a.datter, a.tilknyttet, a.andre), (5_000_000, 0, 0));
    let a = aapning(&SELSKAP.replace("eierandel_prosent: 25", "eierandel_prosent: 25\n    datterselskap: true"));
    assert_eq!((a.datter, a.tilknyttet, a.andre), (5_000_000, 0, 0));
    // Kontroll uten flertall (rskl. § 1-3) er ikke betydelig innflytelse alene, men 60 % uten kontroll er det.
    let a = aapning(&SELSKAP.replace("eierandel_prosent: 25", "eierandel_prosent: 60\n    datterselskap: false"));
    assert_eq!((a.datter, a.tilknyttet, a.andre), (0, 5_000_000, 0));
    // Ekorn gjetter ikke: 50 % uten oppgitt kontroll, eller ingen eierandel, kan ikke plasseres.
    for yaml in [SELSKAP.replace("eierandel_prosent: 25", "eierandel_prosent: 50"), SELSKAP.replace("eierandel_prosent: 25", "datterselskap: false")] {
        let s = Selskap::les(&yaml).unwrap();
        let feil = s.eierposter[0].kategori().unwrap_err();
        assert!(feil.contains("Fjordheim Teknologi AS") && feil.contains("selskap.yaml"), "{feil}");
    }
}

#[test]
fn avsetning_blir_gjeld_og_utbetalingen_roerer_ikke_egenkapitalen() {
    let t = kjor(&[H::Aarsslutt { ubetalt: 0, avsetning: 1_000_000 }]);
    assert_eq!(tall(&t, "avsatt_utbytte"), 1_000_000);
    assert_eq!(tall(&t, "annen_egenkapital"), 500_000);
    let t2 = t.utfoer(&H::UtbetalingAvsetning { belop: 1_000_000 }).unwrap().0;
    assert_eq!(t2.bal.annen_ek, t.bal.annen_ek);
    assert_eq!(t2.bal.avsatt, 0);
    assert_eq!(t2.brutt_invariant(), None);
}

/// Åpningsbalansen med betalbar skatt for fjoråret, og like mye mer i banken.
fn med_skatt(skatt: i64) -> Tilstand {
    let a = aapning();
    Tilstand::ny(&Aapning { bank: a.bank + skatt, skatt, ..a })
}

fn steg(t: &Tilstand, h: H) -> Tilstand {
    let (neste, bilag) = t.utfoer(&h).unwrap_or_else(|| panic!("nektet: {h:?}"));
    for b in &bilag {
        assert_eq!(b.iter().map(|(_, v)| v).sum::<i64>(), 0, "bilaget går ikke i null: {b:?}");
    }
    assert_eq!(neste.brutt_invariant(), None, "etter {h:?}");
    neste
}

#[test]
fn skatt_under_100_kr_som_ikke_kreves_inn_reduserer_aarets_skattekostnad() {
    // Fjorårets skatt var 63 kr. Krav under 100 kr betales ikke (skattebetalingsforskriften
    // § 10-4-1): gjelden går ut mot skattekostnaden.
    let t = med_skatt(6_300);
    assert_eq!(t.skatt_ib, 6_300);
    let (etter, bilag) = t.utfoer(&H::SkattIkkeKrevd { belop: 6_300 }).expect("63 kr som ikke kreves inn");
    assert_eq!(bilag, vec![vec![(2500, 6_300), (8300, -6_300)]]);
    assert_eq!(etter.bal.skatt, 0);
    assert_eq!(etter.bal.bank, t.bal.bank, "ingenting går gjennom banken");
    assert_eq!(etter.egenkapital(), t.egenkapital() + 6_300);
    assert_eq!(etter.brutt_invariant(), None);
    // Et år uten skattepliktig inntekt: skattekostnaden blir negativ, og hele beløpet er en
    // permanent forskjell. Skattepliktig inntekt endres ikke.
    let slutt = steg(&steg(&etter, H::Driftskostnad { belop: 10_000 }), H::Aarsslutt { ubetalt: 0, avsetning: 0 });
    assert_eq!(tall(&slutt, "skattekostnad"), -6_300);
    assert_eq!(tall(&slutt, "skatt_ikke_krevd"), 6_300);
    assert_eq!(tall(&slutt, "aarsresultat"), -10_000 + 6_300);
    assert_eq!(tall(&slutt, "skattepliktig_inntekt_foer_fradrag"), -10_000);
    assert_eq!(tall(&slutt, "betalbar_skatt"), 0);
    assert_eq!(slutt.ub[&8300], -6_300);
    assert_eq!(slutt.skatt_ib, 0);
    // Med skatt for året også: skattekostnaden er årets skatt minus fjorårets som ikke kreves.
    let slutt = steg(&steg(&etter, H::Renteinntekt { belop: 100_000 }), H::Aarsslutt { ubetalt: 0, avsetning: 0 });
    assert_eq!(tall(&slutt, "skattekostnad"), 22_000 - 6_300);
    assert_eq!(tall(&slutt, "betalbar_skatt"), 22_000);
    assert_eq!(slutt.ub[&8300], 22_000 - 6_300);
    assert_eq!(slutt.skatt_ib, 22_000, "neste år åpner med årets skatt");
}

#[test]
fn skatt_som_ikke_kreves_har_vakter() {
    let nektes = |t: &Tilstand, h: H| assert!(t.utfoer(&h).is_none(), "skulle vært nektet: {h:?}");
    // 100 kr eller mer kreves inn: utenfor modellen.
    nektes(&med_skatt(10_000), H::SkattIkkeKrevd { belop: 10_000 });
    nektes(&med_skatt(10_000), H::SkattIkkeKrevd { belop: 100 });
    assert!(med_skatt(9_999).utfoer(&H::SkattIkkeKrevd { belop: 9_999 }).is_some());
    // Aldri mer enn det som står igjen, og aldri 0.
    let t = med_skatt(6_300);
    nektes(&t, H::SkattIkkeKrevd { belop: 6_301 });
    nektes(&t, H::SkattIkkeKrevd { belop: 0 });
    nektes(&Tilstand::ny(&aapning()), H::SkattIkkeKrevd { belop: 1 });
    let delvis = steg(&t, H::SkattBetalt { belop: 3_000 });
    nektes(&delvis, H::SkattIkkeKrevd { belop: 3_301 });
    let rest = steg(&delvis, H::SkattIkkeKrevd { belop: 3_300 });
    nektes(&rest, H::SkattIkkeKrevd { belop: 1 });
    // Grensen gjelder det som er igjen å betale, ikke det som var avsatt. Etterpå er skatten
    // gjort opp, og den endres ikke igjen i året.
    let fastsatt = steg(&med_skatt(500_000), H::SkattFastsattLavere { belop: 493_700 });
    nektes(&steg(&med_skatt(500_000), H::SkattFastsattLavere { belop: 490_000 }), H::SkattIkkeKrevd { belop: 10_000 });
    let ute = steg(&fastsatt, H::SkattIkkeKrevd { belop: 6_300 });
    nektes(&ute, H::SkattFastsattTilbake { belop: 100 });
    // Hele resten går ut, og aldri mer enn den fastsatte skatten.
    nektes(&med_skatt(6_300), H::SkattIkkeKrevd { belop: 6_299 });
    nektes(&steg(&med_skatt(6_300), H::SkattIkkeKrevd { belop: 6_300 }), H::SkattFastsattHoyere { belop: 5_000 });
    // Etter en betaling er kravet det som står igjen: restskatt under 100 kr kreves ikke inn.
    let betalt = steg(&med_skatt(500_000), H::SkattBetalt { belop: 495_000 });
    steg(&betalt, H::SkattIkkeKrevd { belop: 5_000 });
    nektes(&steg(&med_skatt(500_000), H::SkattBetalt { belop: 490_000 }), H::SkattIkkeKrevd { belop: 10_000 });
    // Neste år: årets skatt er 63 kr, og kan gå ut året etter.
    let aar1 = steg(&steg(&Tilstand::ny(&aapning()), H::Renteinntekt { belop: 28_800 }), H::Aarsslutt { ubetalt: 0, avsetning: 0 });
    assert_eq!((aar1.bal.skatt, aar1.skatt_ib), (6_300, 6_300));
    steg(&aar1, H::SkattIkkeKrevd { belop: 6_300 });
    // Men ikke årets egen skatt i samme år: den står ikke i balansen før årsavslutningen.
    nektes(&steg(&Tilstand::ny(&aapning()), H::Renteinntekt { belop: 28_800 }), H::SkattIkkeKrevd { belop: 6_300 });
}

// --- Fra regnskap.md til hendelser --------------------------------------------

#[test]
fn klassifisering() {
    let k = |b, klass| klassifiser(b, klass, "x", None).unwrap();
    assert_eq!(k(2_000_000, "Lån fra aksjonær (innskudd)"), H::InnskuddEier { belop: 2_000_000 });
    assert_eq!(k(-500_000, "Reduserer lån fra aksjonær"), H::NedbetalingLaan { belop: 500_000 });
    assert_eq!(k(10_000_000, "Kapitalforhøyelse (aksjekapital 20000, overkurs 80000)"), H::Kapitalforhoyelse { belop: 10_000_000, overkurs: 8_000_000 });
    assert_eq!(k(2_000_000, "Kapitalforhøyelse (aksjekapital 20 000, overkurs 0)"), H::Kapitalforhoyelse { belop: 2_000_000, overkurs: 0 });
    // Delingen skal gå opp med beløpet i banken, og pengene går inn.
    for (belop, klass) in [(10_000_000, "Kapitalforhøyelse (aksjekapital 20000, overkurs 70000)"), (10_000_000, "Kapitalforhøyelse"), (-10_000_000, "Kapitalforhøyelse (aksjekapital 20000, overkurs 80000)")] {
        assert!(klassifiser(belop, klass, "x", None).is_err(), "{klass}");
    }
    assert_eq!(k(-100, "Reduserer avsatt utbytte"), H::UtbetalingAvsetning { belop: 100 });
    assert_eq!(k(-100, "Utbytte vedtatt i året"), H::UtbytteVedtatt { belop: 100 });
    assert_eq!(k(-100, "Betalbar skatt"), H::SkattBetalt { belop: 100 });
    assert_eq!(k(-100, "Reduserer leverandørgjeld"), H::LeverandorBetalt { belop: 100 });
    assert_eq!(k(100, "Utbytte fra andre aksjer (12,5 %)"), H::UtbytteMottatt { belop: 100, andel: 1250 });
    assert_eq!(k(6_000_000, "Salg av eierpost (andre aksjer, kostpris 50 000)"), H::Salg { belop: 6_000_000, kost: 5_000_000, kategori: Kategori::Andre });
    assert_eq!(k(-100, "Kjøp av eierpost (datterselskap)"), H::Kjop { belop: 100, kategori: Kategori::Datter });
    assert_eq!(k(-100, "Kjøp av eierpost (tilknyttet selskap)"), H::Kjop { belop: 100, kategori: Kategori::Tilknyttet });
    assert_eq!(k(100, "Salg av eierpost (tilknyttet selskap, kostpris 1)"), H::Salg { belop: 100, kost: 100, kategori: Kategori::Tilknyttet });
    assert_eq!(k(-100, "Rentekostnader"), H::Debetrente { belop: 100 });
    assert_eq!(k(100, "Andre finansinntekter"), H::Renteinntekt { belop: 100 });
}

/// Fixturet med 63 kr i betalbar skatt for 2024 som ikke kreves inn i 2025.
const IKKE_KREVD: [(&str, &str); 7] = [
    ("| Bankinnskudd | 67 413 | 45 000 |", "| Bankinnskudd | 67 476 | 45 063 |"),
    ("| **Sum eiendeler** | 117 413 | 95 000 |", "| **Sum eiendeler** | 117 476 | 95 063 |"),
    ("| Betalbar skatt | 63 | 0 |", "| Betalbar skatt | 63 | 63 |"),
    ("| **Sum egenkapital og gjeld** | 117 413 | 95 000 |", "| **Sum egenkapital og gjeld** | 117 476 | 95 063 |"),
    ("| Skattekostnad | 63 | 0 |\n| **Årsresultat** | 12 350 | -100 |", "| Skattekostnad | 0 | 0 |\n| **Årsresultat** | 12 413 | -100 |"),
    ("| Annen egenkapital | 17 350 | 15 000 |", "| Annen egenkapital | 17 413 | 15 000 |"),
    ("| Beregnet skatt (22 %) | 63 |\n", "| Beregnet skatt (22 %) | 63 |\n| Avsatt skatt for 2024 som ikke kreves inn (skattebetalingsforskriften § 10-4-1) | -63 |\n"),
];

#[test]
fn skatt_som_ikke_kreves_leses_fra_skattemessig() {
    let s = med(&IKKE_KREVD);
    assert!(s.avvik.is_empty(), "{:?}", s.avvik);
    let siste = &s.spor[s.spor.len() - 2];
    assert_eq!(siste.hendelse, H::SkattIkkeKrevd { belop: 6_300 });
    assert_eq!(siste.dato, "2025-12-31");
    assert_eq!(siste.bilag, "Skatteoppgjøret for 2024");
    assert_eq!(s.beregnet.iter().find(|(k, _)| *k == "skatt_ikke_krevd").unwrap().1, 6_300);
    // Står ikke raden der, er skattekostnaden feil.
    let mut uten = IKKE_KREVD.to_vec();
    uten.pop();
    assert!(har(&med(&uten), &["Skattekostnad", "63"]));
    // Skattekostnaden skal være beregnet skatt minus det som ikke kreves inn.
    let mut feil = IKKE_KREVD.to_vec();
    feil[4].1 = "| Skattekostnad | 63 | 0 |\n| **Årsresultat** | 12 413 | -100 |";
    assert!(har(&med(&feil), &["Beregnet skatt", "ikke kreves inn", "Skattekostnad"]));
    // 100 kr eller mer kreves inn: modellen nekter.
    let mut stor = IKKE_KREVD.to_vec();
    for (_, ny) in stor.iter_mut() {
        *ny = Box::leak(ny.replace("45 063", "45 100").replace("95 063", "95 100").replace("| 63 | 63 |", "| 63 | 100 |").replace("| -63 |", "| -100 |").replace("67 476", "67 513").replace("117 476", "117 513").replace("12 413", "12 450").replace("17 413", "17 450").replace("| Skattekostnad | 0 |", "| Skattekostnad | -37 |").into_boxed_str());
    }
    assert!(har(&med(&stor), &["skatt_ikke_krevd", "100 kr"]));
}

#[test]
fn feil_fortegn_og_ukjent_avvises() {
    for (belop, klass) in [
        (100, "Andre driftskostnader"),
        (-100, "Andre finansinntekter"),
        (-100, "Noe helt annet"),
        (100, "Salg av eierpost (andre aksjer)"),
        (100, "Utbytte fra andre aksjer (25 %)"),
        (100, "Utbytte fra datterselskap (19,99 %)"),
        (100, "Utbytte fra datterselskap"),
    ] {
        assert!(klassifiser(belop, klass, "x", None).is_err(), "skulle vært avvist: {belop} {klass}");
    }
}

#[test]
fn eierandel_fra_selskap_yaml() {
    let selskap = Selskap::les(SELSKAP).unwrap();
    assert_eq!(selskap.navn, "Eksempel Holding AS");
    assert_eq!(selskap.aksjekapital, 3_000_000);
    let h = klassifiser(100, "Utbytte fra datterselskap", "Utbytte fra Fjordheim Teknologi AS", Some(&selskap)).unwrap();
    assert_eq!(h, H::UtbytteMottatt { belop: 100, andel: 2500 });
}

#[test]
fn selskap_yaml_gir_aapningsbalansen_foerste_aar() {
    let selskap = Selskap::les(SELSKAP).unwrap();
    // Uten fjorårskolonne i balansen.
    let tekst: String = FIXTURE
        .lines()
        .map(|l| if l.starts_with('|') && l.matches('|').count() == 4 { format!("{}|", l.trim_end_matches('|').rsplit_once('|').unwrap().0) } else { l.to_string() })
        .collect::<Vec<_>>()
        .join("\n");
    let s = sjekk(&tekst, Some(&selskap)).unwrap();
    assert!(s.avvik.is_empty(), "{:?}", s.avvik);
    assert!(s.merknader.iter().any(|m| m.contains("selskap.yaml")));
    assert!(sjekk(&tekst, None).is_err(), "uten selskap.yaml kan åpningsbalansen ikke fastslås");
}

#[test]
fn spor_fra_fixture() {
    let s = med(&[]);
    let typer: Vec<&str> = s.spor.iter().map(|p| p.hendelse.navn()).collect();
    assert_eq!(typer, ["driftskostnad", "utbytte_mottatt", "innskudd_eier", "utbytte_vedtatt", "driftskostnad", "driftskostnad", "renteinntekt", "aarsslutt"]);
    assert_eq!(s.spor[0].bilag, "Bankeksport 2025 nr. 1");
    assert_eq!(s.spor[7].bilag, "Årsoppgjør 2025");
    assert_eq!(s.aar, 2025);
    assert_eq!(s.navn, "Eksempel Holding AS");
}

#[test]
fn bilag_fra_loggen_brukes() {
    let s = med(&[
        ("| Dato | Beskrivelse | Beløp | Klassifisert som |\n|---|---|--:|---|", "| Dato | Beskrivelse | Beløp | Klassifisert som | Bilag |\n|---|---|--:|---|---|"),
        ("| -50 | Andre driftskostnader |\n| 2025-03-31", "| -50 | Andre driftskostnader | Faktura 17 |\n| 2025-03-31"),
    ]);
    assert_eq!(s.spor[0].bilag, "Faktura 17");
    assert_eq!(s.spor[1].bilag, "Bankeksport 2025 nr. 2");
}

// --- Hele kontrollen ----------------------------------------------------------

#[test]
fn gyldig_aar_gaar_gjennom() {
    let s = med(&[]);
    assert!(s.avvik.is_empty(), "{:?}", s.avvik);
    let b = |felt: &str| s.beregnet.iter().find(|(k, _)| *k == felt).unwrap().1;
    assert_eq!((b("skattekostnad"), b("bankinnskudd"), b("annen_egenkapital")), (6_300, 6_741_300, 1_735_000));
    assert_eq!(s.journal.len(), 7 + 4, "ett bilag per transaksjon og fire ved årsavslutning");
    assert_eq!(s.tilstander.len(), 9, "åpning pluss én tilstand per hendelse");
}

#[test]
fn feil_sluttall_fanges() {
    assert!(har(&med(&[("| Bankinnskudd | 67 413 |", "| Bankinnskudd | 67 400 |")]), &["Bankinnskudd", "67 400 kr", "67 413 kr"]));
}

#[test]
fn feil_skatt_fanges() {
    assert!(har(&med(&[("| Skattekostnad | 63 |", "| Skattekostnad | 64 |")]), &["Skattekostnad"]));
}

#[test]
fn feilklassifisert_transaksjon_fanges() {
    let s = med(&[("| Utbytte vedtatt i året |", "| Lån fra aksjonær (nedbetaling) |")]);
    assert!(har(&s, &["Annen egenkapital"]) && har(&s, &["Lån fra aksjonær"]), "{:?}", s.avvik);
}

#[test]
fn nedbetaling_over_laanet_nektes() {
    let s = med(&[("| Utbytte til aksjonaer | -10 000 | Utbytte vedtatt i året |", "| Utbytte til aksjonaer | -80 000 | Lån fra aksjonær (nedbetaling) |")]);
    assert!(har(&s, &["tillater ikke hendelse 4", "utestående lån"]), "{:?}", s.avvik);
}

#[test]
fn utbytte_uten_dekning_nektes() {
    assert!(har(&med(&[("| Utbytte til aksjonaer | -10 000 |", "| Utbytte til aksjonaer | -20 000 |")]), &["§ 8-1"]));
}

#[test]
fn avsetning_uten_dekning_nektes() {
    let s = med(&[("| Avsatt for året (styrets forslag, vedtas i protokollen) | 0 |", "| Avsatt for året (styrets forslag, vedtas i protokollen) | 30 000 |")]);
    assert!(har(&s, &["kan ikke avsluttes"]), "{:?}", s.avvik);
}

#[test]
fn ubalansert_aapningsbalanse_fanges() {
    assert!(har(&med(&[("| Bankinnskudd | 67 413 | 45 000 |", "| Bankinnskudd | 67 413 | 44 000 |")]), &["åpningsbalansen"]));
}

#[test]
fn linjer_utenfor_modellen_skal_vaere_null() {
    assert!(har(&med(&[("| Salgsinntekter | 0 | 0 |", "| Salgsinntekter | 500 | 0 |")]), &["Salgsinntekter", "utenfor"]));
}

#[test]
fn transaksjon_utenfor_aaret_stopper_kontrollen() {
    let tekst = FIXTURE.replace("| 2025-01-15 | Gebyr kontohold", "| 2024-12-30 | Gebyr kontohold");
    assert!(sjekk(&tekst, None).unwrap_err().contains("utenfor 2025"));
}

// --- Overkurs -------------------------------------------------------------------

/// 10 000 kr i opptjent egenkapital og 50 000 kr i overkurs.
fn med_overkurs() -> Tilstand {
    Tilstand::ny(&Aapning { bank: 9_000_000, aksjekapital: 3_000_000, overkurs: 5_000_000, annen_ek: 1_000_000, ..Default::default() })
}

/// Det aksjonærene har skutt inn, er ikke utbytte når det betales tilbake (skatteloven § 10-11).
#[test]
fn utbytte_dekkes_ikke_av_overkursen() {
    let t = med_overkurs();
    assert_eq!(t.fri_ek_sist, 1_000_000);
    for h in [|belop: i64| H::UtbytteVedtatt { belop }, |belop: i64| H::UtbytteVedtattUbetalt { belop }] {
        assert!(t.utfoer(&h(1_000_001)).is_none());
        assert!(t.utfoer(&h(1_000_000)).is_some());
    }
    assert!(t.utfoer(&H::Aarsslutt { ubetalt: 0, avsetning: 1_000_001 }).is_none());
    let (t, _) = t.utfoer(&H::Aarsslutt { ubetalt: 0, avsetning: 1_000_000 }).unwrap();
    assert_eq!((t.bal.annen_ek, t.bal.overkurs, t.brutt_invariant()), (0, 5_000_000, None));
}

/// Et utbytte som hadde dekning da det ble vedtatt, stopper ikke året når kostnadene etterpå
/// gir et udekket tap: overkursen dekker det, så fri egenkapital er ikke negativ.
#[test]
fn tap_etter_et_lovlig_utbytte_kan_staa_mot_overkursen() {
    let (t, _) = med_overkurs().utfoer(&H::UtbytteVedtatt { belop: 1_000_000 }).unwrap();
    let (t, _) = t.utfoer(&H::Driftskostnad { belop: 50_000 }).unwrap();
    assert!(t.utfoer(&H::Aarsslutt { ubetalt: 0, avsetning: 1 }).is_none());
    let (t, _) = t.utfoer(&H::Aarsslutt { ubetalt: 0, avsetning: 0 }).unwrap();
    assert_eq!((t.bal.annen_ek, t.fri_ek_sist, t.brutt_invariant()), (-50_000, -50_000, None));
    assert!(t.utfoer(&H::UtbytteVedtatt { belop: 1 }).is_none());
}

/// Selskapet har flyttet 20 000 kr til kontoen hos megleren.
fn hos_megler() -> Tilstand {
    kjor(&[H::TilMegler { belop: 2_000_000 }])
}

#[test]
fn overfoering_til_megler_er_verken_inntekt_eller_kostnad() {
    let foer = Tilstand::ny(&aapning());
    let t = hos_megler();
    assert_eq!((t.bal.bank, t.bal.megler), (2_500_000, 2_000_000));
    assert_eq!((t.egenkapital(), t.eiendeler(), &t.res), (foer.egenkapital(), foer.eiendeler(), &foer.res));
    assert_eq!((t.saldo[&1920], t.saldo[&1930]), (2_500_000, 2_000_000));
    let t = steg(&t, H::FraMegler { belop: 500_000 });
    assert_eq!((t.bal.bank, t.bal.megler), (3_000_000, 1_500_000));
    // Kontoen hos megleren kan ikke gå i minus: kreditt hos megler er utenfor modellen.
    assert!(t.utfoer(&H::FraMegler { belop: 1_500_001 }).is_none());
    assert!(t.utfoer(&H::KjopMarked { belop: 1_500_001 }).is_none());
    assert!(t.utfoer(&H::KostnadMegler { belop: 1_500_001 }).is_none());
    assert!(t.utfoer(&H::TilMegler { belop: 0 }).is_none());
}

#[test]
fn markedsbaserte_aksjer_kjoepes_til_kost_og_gevinsten_er_utenfor_skatten() {
    let t = kjor(&[H::TilMegler { belop: 2_000_000 }, H::KjopMarked { belop: 1_500_000 }]);
    assert_eq!((t.bal.megler, t.bal.marked, t.bal.marked_ned, t.saldo[&1810]), (500_000, 1_500_000, 0, 1_500_000));
    assert_eq!(t.egenkapital(), Tilstand::ny(&aapning()).egenkapital(), "et kjøp er ikke en kostnad");
    // Kost 5 000 kr selges for 7 000 kr: gevinst 2 000 kr.
    let solgt = steg(&t, H::SalgMarked { belop: 700_000, kost: 500_000, nedskrevet: 0 });
    assert_eq!((solgt.bal.megler, solgt.bal.marked, solgt.res.gevinst, solgt.res.tap), (1_200_000, 1_000_000, 200_000, 0));
    // Kost 5 000 kr selges for 3 000 kr: tap 2 000 kr.
    let tap = steg(&t, H::SalgMarked { belop: 300_000, kost: 500_000, nedskrevet: 0 });
    assert_eq!((tap.res.gevinst, tap.res.tap), (0, 200_000));
    for (navn, s) in [("gevinst", &solgt), ("tap", &tap)] {
        let slutt = steg(s, H::Aarsslutt { ubetalt: 0, avsetning: 0 });
        assert_eq!((tall(&slutt, "skattepliktig_inntekt_foer_fradrag"), tall(&slutt, "skattekostnad")), (0, 0), "{navn}");
    }
    // Mer enn det selskapet eier, kan ikke selges.
    assert!(t.utfoer(&H::SalgMarked { belop: 1, kost: 1_500_001, nedskrevet: 0 }).is_none());
    assert!(t.utfoer(&H::SalgMarked { belop: 1, kost: 0, nedskrevet: 0 }).is_none());
}

#[test]
fn nedskrivning_til_markedsverdi_gir_ikke_fradrag_og_kan_reverseres_opp_til_kost() {
    let t = kjor(&[H::TilMegler { belop: 2_000_000 }, H::KjopMarked { belop: 1_500_000 }, H::Renteinntekt { belop: 100_000 }]);
    // Markedsverdien 31.12 er 11 000 kr: 4 000 kr skrives ned.
    let ned = steg(&t, H::NedskrivningMarked { belop: 400_000 });
    assert_eq!((ned.bal.marked, ned.bal.marked_ned, ned.saldo[&1810], ned.saldo[&8115]), (1_500_000, 400_000, 1_100_000, 400_000));
    assert_eq!(ned.egenkapital(), t.egenkapital() - 400_000);
    // Aldri under null: nedskrivningen kan ikke bli større enn kostprisen.
    assert!(ned.utfoer(&H::NedskrivningMarked { belop: 1_100_001 }).is_none());
    assert!(ned.utfoer(&H::NedskrivningMarked { belop: 0 }).is_none());
    let aar1 = steg(&ned, H::Aarsslutt { ubetalt: 0, avsetning: 0 });
    assert_eq!(tall(&aar1, "markedsbaserte_aksjer"), 1_100_000);
    assert_eq!(tall(&aar1, "nedskrivning_av_finansielle_eiendeler"), 400_000);
    // Skatten er 22 % av rentene på 1 000 kr. Nedskrivningen gir ikke fradrag.
    assert_eq!((tall(&aar1, "skattepliktig_inntekt_foer_fradrag"), tall(&aar1, "skattekostnad")), (100_000, 22_000));
    assert_eq!(tall(&aar1, "aarsresultat"), 100_000 - 400_000 - 22_000);
    assert_eq!(tall(&aar1, "sum_eiendeler"), tall(&aar1, "sum_egenkapital_og_gjeld"));

    // Året etter er kursen oppe igjen: reversering, men aldri over kostprisen.
    assert!(aar1.utfoer(&H::ReverseringMarked { belop: 400_001 }).is_none());
    let opp = steg(&aar1, H::ReverseringMarked { belop: 150_000 });
    assert_eq!((opp.bal.marked_ned, opp.saldo[&1810], opp.saldo[&8079]), (250_000, 1_250_000, -150_000));
    let aar2 = steg(&opp, H::Aarsslutt { ubetalt: 0, avsetning: 0 });
    assert_eq!(tall(&aar2, "reversering_av_nedskrivning"), 150_000);
    assert_eq!((tall(&aar2, "skattepliktig_inntekt_foer_fradrag"), tall(&aar2, "skattekostnad")), (0, 0), "reverseringen er ikke skattepliktig");
    assert_eq!(tall(&aar2, "aarsresultat"), 150_000);
}

#[test]
fn salg_av_nedskrevne_aksjer_loeser_opp_nedskrivningen() {
    let t = kjor(&[H::TilMegler { belop: 2_000_000 }, H::KjopMarked { belop: 1_500_000 }, H::NedskrivningMarked { belop: 400_000 }, H::Aarsslutt { ubetalt: 0, avsetning: 0 }]);
    // En tredel (kost 5 000 kr, nedskrevet 1 000 kr) selges for 3 000 kr.
    let s = steg(&t, H::SalgMarked { belop: 300_000, kost: 500_000, nedskrevet: 100_000 });
    assert_eq!((s.bal.marked, s.bal.marked_ned, s.saldo[&1810]), (1_000_000, 300_000, 700_000));
    // Tapet regnes mot kostprisen, som i skattemeldingen, og nedskrivningen på de solgte går ut.
    assert_eq!((s.res.tap, s.res.gevinst, s.res.reversert), (200_000, 0, 100_000));
    assert_eq!(s.egenkapital(), t.egenkapital() - 100_000, "bokført verdi var 4 000 kr, solgt for 3 000 kr");
    // Nedskrivningen på de solgte kan ikke være større enn kostprisen deres eller enn det som er skrevet ned,
    // og det som står igjen, kan ikke være skrevet ned under null.
    assert!(t.utfoer(&H::SalgMarked { belop: 300_000, kost: 500_000, nedskrevet: 500_001 }).is_none());
    assert!(t.utfoer(&H::SalgMarked { belop: 300_000, kost: 1_500_000, nedskrevet: 400_001 }).is_none());
    assert!(t.utfoer(&H::SalgMarked { belop: 300_000, kost: 1_200_000, nedskrevet: 0 }).is_none());
    assert!(t.utfoer(&H::SalgMarked { belop: 300_000, kost: 500_000, nedskrevet: -1 }).is_none());
}

#[test]
fn utbytte_rente_og_gebyr_hos_megleren() {
    let t = kjor(&[H::TilMegler { belop: 2_000_000 }, H::UtbytteMarked { belop: 100_000 }, H::RenteMegler { belop: 5_000 }, H::KostnadMegler { belop: 9_900 }]);
    assert_eq!((t.bal.megler, t.bal.bank), (2_000_000 + 100_000 + 5_000 - 9_900, 2_500_000));
    assert_eq!((t.res.utb_andre, t.res.fin, t.res.drift), (100_000, 5_000, 9_900));
    let slutt = steg(&t, H::Aarsslutt { ubetalt: 0, avsetning: 0 });
    // 3 % av utbyttet på 1 000 kr er skattepliktig (fritaksmetoden), rentene fullt ut, gebyret gir fradrag.
    assert_eq!(tall(&slutt, "skattepliktig_utbytte"), 3_000);
    assert_eq!(tall(&slutt, "skattepliktig_inntekt_foer_fradrag"), 3_000 + 5_000 - 9_900);
    assert_eq!(tall(&slutt, "innskudd_hos_megler"), t.bal.megler);
}

/// Kildeskatt trukket i utlandet på et utbytte er skattekostnad. Den gir verken fradrag i
/// inntekten eller i norsk skatt (skatteloven § 16-20 første ledd), og tre prosent regnes av
/// hele utbyttet.
#[test]
fn kildeskatt_paa_utbytte_fra_utlandet_er_skattekostnad() {
    let t = kjor(&[H::TilMegler { belop: 2_000_000 }, H::UtbytteMarked { belop: 100_000 }, H::KildeskattMarked { belop: 15_000 }]);
    assert_eq!((t.bal.megler, t.res.utb_andre, t.res.kildeskatt), (2_085_000, 100_000, 15_000));
    let slutt = steg(&t, H::Aarsslutt { ubetalt: 0, avsetning: 0 });
    assert_eq!(tall(&slutt, "skattepliktig_utbytte"), 3_000);
    assert_eq!(tall(&slutt, "skattepliktig_inntekt_foer_fradrag"), 3_000);
    assert_eq!(tall(&slutt, "kildeskatt"), 15_000);
    // 22 % av 30 kr er 6,60 kr, rundet ned til 6 kr. Bare den er gjeld til Skatteetaten.
    assert_eq!((tall(&slutt, "skattekostnad"), tall(&slutt, "betalbar_skatt")), (600 + 15_000, 600));
    assert_eq!(tall(&slutt, "aarsresultat"), 100_000 - 15_600);
}

#[test]
fn kildeskatt_har_vakter() {
    let t = kjor(&[H::TilMegler { belop: 2_000_000 }, H::UtbytteMarked { belop: 100_000 }]);
    for belop in [0, -1, 100_001] {
        assert!(t.utfoer(&H::KildeskattMarked { belop }).is_none(), "{belop}");
    }
    // Aldri mer enn årets utbytte i alt.
    let trukket = steg(&t, H::KildeskattMarked { belop: 60_000 });
    assert!(trukket.utfoer(&H::KildeskattMarked { belop: 40_001 }).is_none());
    steg(&trukket, H::KildeskattMarked { belop: 40_000 });
    // Uten utbytte er det ingen kildeskatt.
    assert!(kjor(&[H::TilMegler { belop: 2_000_000 }]).utfoer(&H::KildeskattMarked { belop: 100 }).is_none());
}

/// Et fremført underskudd fjerner den norske skatten, men ikke kildeskatten.
#[test]
fn kildeskatt_staar_selv_om_underskuddet_dekker_inntekten() {
    let mut t = Tilstand::ny(&Aapning { fremfoert: 1_000_000, ..aapning() });
    for h in [H::TilMegler { belop: 2_000_000 }, H::UtbytteMarked { belop: 100_000 }, H::KildeskattMarked { belop: 15_000 }, H::Aarsslutt { ubetalt: 0, avsetning: 0 }] {
        t = steg(&t, h);
    }
    assert_eq!((tall(&t, "skattekostnad"), tall(&t, "betalbar_skatt"), tall(&t, "anvendt_fremfoert_underskudd")), (15_000, 0, 3_000));
    assert_eq!(tall(&t, "underskudd_til_fremfoering_neste_aar"), 997_000);
}

/// Utbytte en eierpost har vedtatt i året, men ikke betalt per 31.12, er inntekt i året
/// generalforsamlingen vedtok det (skatteloven § 14-2 første ledd, regnskapsloven § 4-1), og
/// en fordring. Betalingen året etter er ikke en ny inntekt.
#[test]
fn utbytte_til_gode_er_inntekt_i_vedtaksaaret() {
    let t = kjor(&[H::UtbytteTilGode { belop: 1_000_000, andel: 1000 }]);
    assert_eq!((t.bal.bank, t.bal.fordring, t.res.utb_andre), (4_500_000, 1_000_000, 1_000_000));
    let slutt = steg(&t, H::Aarsslutt { ubetalt: 0, avsetning: 0 });
    assert_eq!(tall(&slutt, "kortsiktige_fordringer"), 1_000_000);
    assert_eq!(tall(&slutt, "utbytte_fra_andre_aksjer"), 1_000_000);
    assert_eq!(tall(&slutt, "skattepliktig_utbytte"), 30_000);
    assert_eq!(tall(&slutt, "sum_eiendeler"), tall(&slutt, "sum_egenkapital_og_gjeld"));
    let betalt = steg(&slutt, H::FordringInnbetalt { belop: 1_000_000 });
    assert_eq!((betalt.bal.bank, betalt.bal.fordring, betalt.res.utb_andre), (5_500_000, 0, 0));
    let aaret_etter = steg(&betalt, H::Aarsslutt { ubetalt: 0, avsetning: 0 });
    assert_eq!((tall(&aaret_etter, "kortsiktige_fordringer"), tall(&aaret_etter, "utbytte_fra_andre_aksjer")), (0, 0));
}

/// Utbyttet til gode følger de samme reglene som mottatt utbytte: eierandelen avgjør linjen i
/// resultatet og om tre prosent er skattepliktig.
#[test]
fn utbytte_til_gode_foelger_eierandelen() {
    let datter = kjor(&[H::UtbytteTilGode { belop: 1_000_000, andel: 10_000 }]);
    assert_eq!((datter.res.utb_fritatt, datter.res.utb_datter_sjablon, datter.res.utb_andre), (1_000_000, 0, 0));
    // Hvert utbytte følger eierandelen i selskapet det kom fra, også når året har begge slag.
    let blandet = steg(&steg(&datter, H::UtbytteMottatt { belop: 100_000, andel: 5000 }), H::UtbytteTilGode { belop: 50_000, andel: 9000 });
    assert_eq!((blandet.res.utb_fritatt, blandet.res.utb_datter_sjablon), (1_000_000, 150_000));
    let slutt = steg(&blandet, H::Aarsslutt { ubetalt: 0, avsetning: 0 });
    assert_eq!((tall(&slutt, "utbytte_fra_datterselskap"), tall(&slutt, "skattepliktig_utbytte")), (1_150_000, 4_500));
    let omvendt = kjor(&[H::UtbytteMottatt { belop: 100_000, andel: 5000 }, H::UtbytteMottatt { belop: 1_000_000, andel: 9001 }]);
    assert_eq!((omvendt.res.utb_fritatt, omvendt.res.utb_datter_sjablon), (1_000_000, 100_000));
    let tilknyttet = kjor(&[H::UtbytteTilGode { belop: 1_000_000, andel: 2500 }]);
    assert_eq!(tilknyttet.res.utb_datter_sjablon, 1_000_000);
    let slutt = steg(&datter, H::Aarsslutt { ubetalt: 0, avsetning: 0 });
    assert_eq!((tall(&slutt, "utbytte_fra_datterselskap"), tall(&slutt, "skattepliktig_utbytte")), (1_000_000, 0));
}

#[test]
fn fordring_har_vakter() {
    let ny = Tilstand::ny(&aapning());
    for (belop, andel) in [(0, 1000), (-1, 1000), (100, 0), (100, 10_001)] {
        assert!(ny.utfoer(&H::UtbytteTilGode { belop, andel }).is_none(), "{belop} {andel}");
    }
    // Uten fordring er det ingenting å betale inn.
    assert!(ny.utfoer(&H::FordringInnbetalt { belop: 100 }).is_none());
    let t = kjor(&[H::UtbytteTilGode { belop: 1_000_000, andel: 1000 }]);
    for belop in [0, -1, 1_000_001] {
        assert!(t.utfoer(&H::FordringInnbetalt { belop }).is_none(), "{belop}");
    }
    // En del kan komme først, resten senere.
    let del = steg(&t, H::FordringInnbetalt { belop: 400_000 });
    assert_eq!((del.bal.bank, del.bal.fordring), (4_900_000, 600_000));
    assert!(del.utfoer(&H::FordringInnbetalt { belop: 600_001 }).is_none());
}

/// En fordring fra før står i åpningsbalansen.
#[test]
fn fordring_i_aapningsbalansen() {
    let a = Aapning { fordring: 500_000, annen_ek: 2_000_000, ..aapning() };
    assert_eq!(a.eiendeler(), a.egenkapital_og_gjeld());
    let t = Tilstand::ny(&a);
    assert_eq!(t.brutt_invariant(), None);
    let betalt = steg(&t, H::FordringInnbetalt { belop: 500_000 });
    assert_eq!((betalt.bal.bank, betalt.bal.fordring), (5_000_000, 0));
}

/// Et lån selskapet gir til et annet selskap er ikke en kostnad: pengene blir en fordring.
/// Nedbetalingen er ikke en inntekt.
#[test]
fn laan_til_et_annet_selskap_er_en_fordring_og_ikke_en_kostnad() {
    let t = kjor(&[H::LaanGitt { belop: 2_000_000, kategori: Kategori::Datter }]);
    assert_eq!((t.bal.bank, t.bal.utlaan_datter, t.egenkapital()), (2_500_000, 2_000_000, 4_500_000));
    let t = steg(&t, H::UtlaanNedbetalt { belop: 500_000, kategori: Kategori::Datter });
    assert_eq!((t.bal.bank, t.bal.utlaan_datter, t.egenkapital()), (3_000_000, 1_500_000, 4_500_000));
    let slutt = steg(&t, H::Aarsslutt { ubetalt: 0, avsetning: 0 });
    assert_eq!(tall(&slutt, "laan_til_foretak_i_samme_konsern"), 1_500_000);
    assert_eq!(tall(&slutt, "aarsresultat"), 0);
    assert_eq!(tall(&slutt, "sum_eiendeler"), tall(&slutt, "sum_egenkapital_og_gjeld"));
}

/// Forholdet til låntakeren avgjør linjen i balansen (rskl. § 6-2).
#[test]
fn utlaanet_staar_paa_linjen_for_forholdet_til_laantakeren() {
    let t = kjor(&[
        H::LaanGitt { belop: 300_000, kategori: Kategori::Datter },
        H::LaanGitt { belop: 200_000, kategori: Kategori::Tilknyttet },
        H::LaanGitt { belop: 100_000, kategori: Kategori::Andre },
        H::Aarsslutt { ubetalt: 0, avsetning: 0 },
    ]);
    assert_eq!(tall(&t, "laan_til_foretak_i_samme_konsern"), 300_000);
    assert_eq!(tall(&t, "laan_til_tilknyttet_selskap"), 200_000);
    assert_eq!(tall(&t, "andre_langsiktige_fordringer"), 100_000);
    assert_eq!(tall(&t, "bankinnskudd"), 3_900_000);
    assert_eq!(tall(&t, "sum_eiendeler"), tall(&t, "sum_egenkapital_og_gjeld"));
}

/// Renter på lånet er inntekt, fullt skattepliktig, enten de er betalt inn eller lagt til
/// lånet. Renter fra et datterselskap står på egen linje (rskl. § 6-1).
#[test]
fn renter_paa_utlaan_er_skattepliktig_inntekt() {
    let t = kjor(&[
        H::LaanGitt { belop: 2_000_000, kategori: Kategori::Datter },
        H::RenterUtlaan { belop: 100_000, kategori: Kategori::Datter },
        H::RenterLagtTilUtlaan { belop: 50_000, kategori: Kategori::Datter },
    ]);
    assert_eq!((t.bal.bank, t.bal.utlaan_datter, t.res.rente_konsern, t.res.fin), (2_600_000, 2_050_000, 150_000, 0));
    let slutt = steg(&t, H::Aarsslutt { ubetalt: 0, avsetning: 0 });
    assert_eq!(tall(&slutt, "renteinntekt_fra_foretak_i_samme_konsern"), 150_000);
    assert_eq!(tall(&slutt, "andre_finansinntekter"), 0);
    assert_eq!(tall(&slutt, "skattepliktig_inntekt_foer_fradrag"), 150_000);
    assert_eq!(tall(&slutt, "skattekostnad"), 33_000);
    assert_eq!(tall(&slutt, "aarsresultat"), 117_000);
    assert_eq!(tall(&slutt, "laan_til_foretak_i_samme_konsern"), 2_050_000);
    assert_eq!(tall(&slutt, "sum_eiendeler"), tall(&slutt, "sum_egenkapital_og_gjeld"));

    // Fra andre enn datterselskap står rentene sammen med de andre finansinntektene.
    let t = kjor(&[
        H::LaanGitt { belop: 2_000_000, kategori: Kategori::Tilknyttet },
        H::RenterUtlaan { belop: 100_000, kategori: Kategori::Tilknyttet },
        H::RenterLagtTilUtlaan { belop: 50_000, kategori: Kategori::Andre },
    ]);
    assert_eq!((t.res.rente_konsern, t.res.fin, t.bal.utlaan_tilknyttet, t.bal.utlaan_andre), (0, 150_000, 2_000_000, 50_000));
}

#[test]
fn utlaan_har_vakter() {
    let t = kjor(&[H::LaanGitt { belop: 1_000_000, kategori: Kategori::Andre }]);
    // Aldri mer tilbake enn det som er lånt ut, og bare på linjen lånet står på.
    assert!(t.utfoer(&H::UtlaanNedbetalt { belop: 1_000_001, kategori: Kategori::Andre }).is_none());
    assert!(t.utfoer(&H::UtlaanNedbetalt { belop: 100, kategori: Kategori::Datter }).is_none());
    assert!(t.utfoer(&H::UtlaanNedbetalt { belop: 1_000_000, kategori: Kategori::Andre }).is_some());
    for h in [
        H::LaanGitt { belop: 0, kategori: Kategori::Andre },
        H::UtlaanNedbetalt { belop: 0, kategori: Kategori::Andre },
        H::RenterUtlaan { belop: 0, kategori: Kategori::Andre },
        H::RenterLagtTilUtlaan { belop: 0, kategori: Kategori::Andre },
    ] {
        assert!(t.utfoer(&h).is_none(), "{h:?}");
    }
}

#[test]
fn utlaan_i_aapningsbalansen() {
    let a = Aapning { bank: 1_000_000, utlaan_datter: 3_000_000, utlaan_andre: 500_000, aksjekapital: 3_000_000, annen_ek: 1_500_000, ..Default::default() };
    assert_eq!(a.eiendeler(), a.egenkapital_og_gjeld());
    let t = Tilstand::ny(&a);
    assert_eq!(t.brutt_invariant(), None);
    let t = steg(&t, H::UtlaanNedbetalt { belop: 3_000_000, kategori: Kategori::Datter });
    assert_eq!((t.bal.bank, t.bal.utlaan_datter, t.bal.utlaan_andre), (4_000_000, 0, 500_000));
}

/// Renteinntekter på utlån teller mot rentekostnadene når terskelen for avskjæring av
/// rentefradraget prøves (skatteloven § 6-41).
#[test]
fn renter_paa_utlaan_teller_i_netto_rentekostnader() {
    let over = kjor(&[H::InnskuddEier { belop: 600_000_000 }, H::Debetrente { belop: 600_000_000 }]);
    assert!(over.utfoer(&H::Aarsslutt { ubetalt: 0, avsetning: 0 }).is_none());
    let under = steg(&over, H::RenterUtlaan { belop: 200_000_000, kategori: Kategori::Datter });
    assert!(under.utfoer(&H::Aarsslutt { ubetalt: 0, avsetning: 0 }).is_some());
}

/// Aksjer som er solgt uten at salgssummen er betalt per 31.12: salget er gjennomført når
/// eiendomsretten er gått over (skatteloven § 9-2), så kostprisen går ut og gevinsten eller tapet
/// føres i salgsåret. Det kjøperen skylder, er en fordring. Betalingen er ikke en ny inntekt.
#[test]
fn salgssum_til_gode_gir_gevinsten_i_salgsaaret() {
    let t = kjor(&[H::SalgPaaKreditt { belop: 6_000_000, kost: 5_000_000, kategori: Kategori::Andre }]);
    assert_eq!((t.bal.bank, t.bal.salgssum, t.bal.andre, t.res.gevinst, t.res.tap), (4_500_000, 6_000_000, 0, 1_000_000, 0));
    let slutt = steg(&t, H::Aarsslutt { ubetalt: 0, avsetning: 0 });
    assert_eq!(tall(&slutt, "kortsiktige_fordringer"), 6_000_000);
    assert_eq!(tall(&slutt, "gevinst_ved_realisasjon_av_aksjer"), 1_000_000);
    assert_eq!(tall(&slutt, "andre_aksjer"), 0);
    assert_eq!(tall(&slutt, "skattekostnad"), 0);
    assert_eq!(tall(&slutt, "sum_eiendeler"), tall(&slutt, "sum_egenkapital_og_gjeld"));
    let betalt = steg(&slutt, H::SalgssumInnbetalt { belop: 6_000_000 });
    assert_eq!((betalt.bal.bank, betalt.bal.salgssum, betalt.res.gevinst), (10_500_000, 0, 0));
    let aaret_etter = steg(&betalt, H::Aarsslutt { ubetalt: 0, avsetning: 0 });
    assert_eq!((tall(&aaret_etter, "kortsiktige_fordringer"), tall(&aaret_etter, "gevinst_ved_realisasjon_av_aksjer")), (0, 0));
}

/// Et tap føres på samme måte, og en del av posten kan være solgt.
#[test]
fn salgssum_til_gode_kan_gi_tap_og_gjelde_en_del_av_posten() {
    let t = kjor(&[H::SalgPaaKreditt { belop: 2_000_000, kost: 2_500_000, kategori: Kategori::Andre }]);
    assert_eq!((t.bal.salgssum, t.bal.andre, t.res.gevinst, t.res.tap), (2_000_000, 2_500_000, 0, 500_000));
    // Utbytte til gode og salgssum til gode står på hver sin konto, og på samme linje i balansen.
    let begge = steg(&t, H::UtbytteTilGode { belop: 300_000, andel: 1000 });
    assert_eq!((begge.bal.fordring, begge.bal.salgssum), (300_000, 2_000_000));
    let slutt = steg(&begge, H::Aarsslutt { ubetalt: 0, avsetning: 0 });
    assert_eq!(tall(&slutt, "kortsiktige_fordringer"), 2_300_000);
    // Betalingen av det ene reduserer ikke det andre.
    assert!(slutt.utfoer(&H::FordringInnbetalt { belop: 300_001 }).is_none());
    assert!(slutt.utfoer(&H::SalgssumInnbetalt { belop: 2_000_001 }).is_none());
}

#[test]
fn salgssum_til_gode_har_vakter() {
    let ny = Tilstand::ny(&aapning());
    for (belop, kost) in [(0, 1_000_000), (-1, 1_000_000), (1_000_000, 0), (1_000_000, -1), (1_000_000, 5_000_001)] {
        assert!(ny.utfoer(&H::SalgPaaKreditt { belop, kost, kategori: Kategori::Andre }).is_none(), "{belop} {kost}");
    }
    // Selskapet eier ingen aksjer i datterselskap.
    assert!(ny.utfoer(&H::SalgPaaKreditt { belop: 100, kost: 100, kategori: Kategori::Datter }).is_none());
    // Uten salgssum til gode er det ingenting å betale inn.
    assert!(ny.utfoer(&H::SalgssumInnbetalt { belop: 100 }).is_none());
    let t = kjor(&[H::SalgPaaKreditt { belop: 1_000_000, kost: 400_000, kategori: Kategori::Andre }]);
    for belop in [0, -1, 1_000_001] {
        assert!(t.utfoer(&H::SalgssumInnbetalt { belop }).is_none(), "{belop}");
    }
    // En del kan komme først, resten senere.
    let del = steg(&t, H::SalgssumInnbetalt { belop: 400_000 });
    assert_eq!((del.bal.bank, del.bal.salgssum), (4_900_000, 600_000));
    assert!(del.utfoer(&H::SalgssumInnbetalt { belop: 600_001 }).is_none());
}

/// En salgssum til gode fra før står i åpningsbalansen.
#[test]
fn salgssum_til_gode_i_aapningsbalansen() {
    let a = Aapning { salgssum: 500_000, annen_ek: 2_000_000, ..aapning() };
    assert_eq!(a.eiendeler(), a.egenkapital_og_gjeld());
    let t = Tilstand::ny(&a);
    assert_eq!(t.brutt_invariant(), None);
    let betalt = steg(&t, H::SalgssumInnbetalt { belop: 500_000 });
    assert_eq!((betalt.bal.bank, betalt.bal.salgssum), (5_000_000, 0));
}

/// En del av salgssummen er betalt i salgsåret, og resten står til gode: hele gevinsten føres
/// i salgsåret, på én linje.
#[test]
fn salg_der_en_del_er_betalt_foerer_hele_gevinsten_i_salgsaaret() {
    let t = kjor(&[H::SalgDelvisBetalt { belop: 2_000_000, til_gode: 4_000_000, kost: 5_000_000, kategori: Kategori::Andre }]);
    assert_eq!((t.bal.bank, t.bal.salgssum, t.bal.andre, t.res.gevinst, t.res.tap), (6_500_000, 4_000_000, 0, 1_000_000, 0));
    // Det som kommer senere samme år, reduserer det selskapet har til gode.
    let del = steg(&t, H::SalgssumInnbetalt { belop: 1_000_000 });
    let slutt = steg(&del, H::Aarsslutt { ubetalt: 0, avsetning: 0 });
    assert_eq!((tall(&slutt, "kortsiktige_fordringer"), tall(&slutt, "bankinnskudd")), (3_000_000, 7_500_000));
    assert_eq!((tall(&slutt, "gevinst_ved_realisasjon_av_aksjer"), tall(&slutt, "tap_ved_realisasjon_av_aksjer")), (1_000_000, 0));
    assert_eq!(tall(&slutt, "sum_eiendeler"), tall(&slutt, "sum_egenkapital_og_gjeld"));
    // Et tap regnes av hele salgssummen, ikke av det som er betalt.
    let tap = kjor(&[H::SalgDelvisBetalt { belop: 1_000_000, til_gode: 3_000_000, kost: 5_000_000, kategori: Kategori::Andre }]);
    assert_eq!((tap.res.gevinst, tap.res.tap), (0, 1_000_000));
    let ny = Tilstand::ny(&aapning());
    for (belop, til_gode, kost) in [(0, 100, 100), (100, 0, 100), (100, -1, 100), (100, 100, 0), (100, 100, 5_000_001)] {
        assert!(ny.utfoer(&H::SalgDelvisBetalt { belop, til_gode, kost, kategori: Kategori::Andre }).is_none(), "{belop} {til_gode} {kost}");
    }
}

#[test]
fn klassifisering_av_salg_med_salgssum_til_gode() {
    let k = |b, klass| klassifiser(b, klass, "x", None);
    assert_eq!(k(2_000_000, "Salg av eierpost (andre aksjer, kostpris 50000, til gode 40000)").unwrap(), H::SalgDelvisBetalt { belop: 2_000_000, til_gode: 4_000_000, kost: 5_000_000, kategori: Kategori::Andre });
    assert_eq!(k(100, "Salg av eierpost (datterselskap, kostpris 1, til gode 2,50)").unwrap(), H::SalgDelvisBetalt { belop: 100, til_gode: 250, kost: 100, kategori: Kategori::Datter });
    assert_eq!(k(4_000_000, "Salgssum selskapet hadde til gode").unwrap(), H::SalgssumInnbetalt { belop: 4_000_000 });
    // Utbytte selskapet hadde til gode er noe annet.
    assert_eq!(k(100, "Utbytte selskapet hadde til gode").unwrap(), H::FordringInnbetalt { belop: 100 });
    assert!(k(-100, "Salgssum selskapet hadde til gode").is_err());
    assert!(k(100, "Salg av eierpost (andre aksjer, kostpris 50000, til gode)").is_err());
}

// --- Nedskrivning av aksjer i andre selskaper ----------------------------------

#[test]
fn aksjer_skrives_ned_til_virkelig_verdi_og_foeres_tilbake_hoeyst_til_kostpris() {
    let t = kjor(&[H::Renteinntekt { belop: 100_000 }]);
    // Aksjene kostet 50 000 kr og er verdt 20 000 kr: 30 000 kr skrives ned.
    let ned = steg(&t, H::NedskrivningEierpost { belop: 3_000_000, kategori: Kategori::Andre });
    assert_eq!((ned.bal.andre, ned.bal.ned_andre, ned.saldo[&1350], ned.saldo[&8115]), (5_000_000, 3_000_000, 2_000_000, 3_000_000));
    assert_eq!((ned.egenkapital(), ned.eiendeler()), (t.egenkapital() - 3_000_000, t.eiendeler() - 3_000_000));
    // Aldri under null, og bare på en linje som har aksjer.
    assert!(ned.utfoer(&H::NedskrivningEierpost { belop: 2_000_001, kategori: Kategori::Andre }).is_none());
    assert!(ned.utfoer(&H::NedskrivningEierpost { belop: 0, kategori: Kategori::Andre }).is_none());
    assert!(ned.utfoer(&H::NedskrivningEierpost { belop: 1, kategori: Kategori::Datter }).is_none());
    let aar1 = steg(&ned, H::Aarsslutt { ubetalt: 0, avsetning: 0 });
    assert_eq!((tall(&aar1, "andre_aksjer"), tall(&aar1, "nedskrivning_av_finansielle_eiendeler")), (2_000_000, 3_000_000));
    // Nedskrivningen gir ikke fradrag: skatten er 22 % av rentene på 1 000 kr.
    assert_eq!((tall(&aar1, "skattepliktig_inntekt_foer_fradrag"), tall(&aar1, "skattekostnad")), (100_000, 22_000));
    assert_eq!(tall(&aar1, "aarsresultat"), 100_000 - 3_000_000 - 22_000);
    assert_eq!(tall(&aar1, "sum_eiendeler"), tall(&aar1, "sum_egenkapital_og_gjeld"));

    // Året etter er en del av grunnen borte: tilbake, men aldri over kostprisen.
    assert!(aar1.utfoer(&H::ReverseringEierpost { belop: 3_000_001, kategori: Kategori::Andre }).is_none());
    assert!(aar1.utfoer(&H::ReverseringEierpost { belop: 0, kategori: Kategori::Andre }).is_none());
    assert!(aar1.utfoer(&H::ReverseringEierpost { belop: 1, kategori: Kategori::Tilknyttet }).is_none());
    let opp = steg(&aar1, H::ReverseringEierpost { belop: 1_000_000, kategori: Kategori::Andre });
    assert_eq!((opp.bal.andre, opp.bal.ned_andre, opp.saldo[&1350], opp.saldo[&8079]), (5_000_000, 2_000_000, 3_000_000, -1_000_000));
    let aar2 = steg(&opp, H::Aarsslutt { ubetalt: 0, avsetning: 0 });
    assert_eq!((tall(&aar2, "andre_aksjer"), tall(&aar2, "reversering_av_nedskrivning")), (3_000_000, 1_000_000));
    assert_eq!((tall(&aar2, "skattepliktig_inntekt_foer_fradrag"), tall(&aar2, "skattekostnad")), (0, 0), "tilbakeføringen er ikke skattepliktig");
    assert_eq!(tall(&aar2, "aarsresultat"), 1_000_000);
    assert_eq!(tall(&aar2, "sum_eiendeler"), tall(&aar2, "sum_egenkapital_og_gjeld"));
}

#[test]
fn nedskrivningen_foelger_linjen_aksjene_staar_paa() {
    let a = Aapning { bank: 1_000_000, datter: 4_000_000, tilknyttet: 3_000_000, andre: 2_000_000, aksjekapital: 3_000_000, annen_ek: 7_000_000, ..Default::default() };
    let mut t = Tilstand::ny(&a);
    for (kategori, konto, belop) in [(Kategori::Datter, 1300, 1_500_000), (Kategori::Tilknyttet, 1330, 1_000_000), (Kategori::Andre, 1350, 500_000)] {
        let foer = t.saldo[&konto];
        t = steg(&t, H::NedskrivningEierpost { belop, kategori });
        assert_eq!(t.saldo[&konto], foer - belop, "{kategori:?}");
    }
    assert_eq!((t.bal.ned_datter, t.bal.ned_tilknyttet, t.bal.ned_andre), (1_500_000, 1_000_000, 500_000));
    let slutt = steg(&t, H::Aarsslutt { ubetalt: 0, avsetning: 0 });
    assert_eq!((tall(&slutt, "aksjer_i_datterselskap"), tall(&slutt, "investeringer_i_tilknyttet_selskap"), tall(&slutt, "andre_aksjer")), (2_500_000, 2_000_000, 1_500_000));
    assert_eq!(tall(&slutt, "nedskrivning_av_finansielle_eiendeler"), 3_000_000);
    assert_eq!(tall(&slutt, "sum_eiendeler"), tall(&slutt, "sum_egenkapital_og_gjeld"));
}

#[test]
fn aapningsbalansen_kan_ha_aksjer_som_er_skrevet_ned() {
    let a = Aapning { ned_andre: 1_000_000, annen_ek: 500_000, ..aapning() };
    let t = Tilstand::ny(&a);
    assert_eq!((t.saldo[&1350], t.bal.andre, t.bal.ned_andre), (4_000_000, 5_000_000, 1_000_000));
    assert_eq!(t.brutt_invariant(), None);
    assert_eq!(t.eiendeler(), t.egenkapital() + t.gjeld());
    assert_eq!(a.eiendeler(), 4_500_000 + 4_000_000);
    // Mer nedskrevet enn kostprisen er ikke en gyldig åpningsbalanse.
    let ugyldig = Tilstand::ny(&Aapning { ned_andre: 5_000_001, ..aapning() });
    assert!(ugyldig.brutt_invariant().is_some());
}

#[test]
fn et_salg_kan_ikke_etterlate_mer_nedskrivning_enn_kostpris() {
    let ned = kjor(&[H::NedskrivningEierpost { belop: 3_000_000, kategori: Kategori::Andre }]);
    // 30 000 kr er skrevet ned. Går det ut mer enn 20 000 kr i kostpris, ville resten stått under null.
    assert!(ned.utfoer(&H::Salg { belop: 100, kost: 2_000_001, kategori: Kategori::Andre }).is_none());
    assert!(ned.utfoer(&H::SalgPaaKreditt { belop: 100, kost: 2_000_001, kategori: Kategori::Andre }).is_none());
    assert!(ned.utfoer(&H::SalgDelvisBetalt { belop: 100, til_gode: 100, kost: 2_000_001, kategori: Kategori::Andre }).is_none());
    // Aksjer som ikke er skrevet ned, kan selges fra samme linje.
    let s = steg(&ned, H::Salg { belop: 2_500_000, kost: 2_000_000, kategori: Kategori::Andre });
    assert_eq!((s.bal.andre, s.bal.ned_andre, s.saldo[&1350], s.res.gevinst), (3_000_000, 3_000_000, 0, 500_000));
}

// --- Kapitalforhøyelse --------------------------------------------------------

/// Aksjeinnskudd ved en kapitalforhøyelse: pengene inn på kontoen, og aksjekapital og overkurs
/// opp med det samme. Det er verken inntekt eller fri egenkapital.
#[test]
fn kapitalforhoyelse_oeker_aksjekapital_og_overkurs() {
    let t = kjor(&[H::Kapitalforhoyelse { belop: 10_000_000, overkurs: 8_000_000 }]);
    assert_eq!((t.bal.bank, t.bal.aksjekapital, t.bal.overkurs, t.bal.annen_ek), (14_500_000, 5_000_000, 8_000_000, 1_500_000));
    assert_eq!((t.saldo[&1920], t.saldo[&2000], t.saldo[&2020]), (14_500_000, -5_000_000, -8_000_000));
    // Overkursen som er betalt inn, gir ikke dekning for utbytte, og de 15 000 kr som kunne
    // deles ut, skal nå også dekke 20 000 kr mer i aksjekapital.
    assert_eq!(t.fri_ek_sist, 0);
    assert!(t.utfoer(&H::UtbytteVedtatt { belop: 1 }).is_none());
    let t = kjor(&[H::Kapitalforhoyelse { belop: 10_000_000, overkurs: 8_000_000 }, H::Aarsslutt { ubetalt: 0, avsetning: 0 }]);
    for (felt, verdi) in [("bankinnskudd", 14_500_000), ("aksjekapital", 5_000_000), ("overkursfond", 8_000_000), ("annen_egenkapital", 1_500_000), ("aarsresultat", 0), ("skattekostnad", 0)] {
        assert_eq!(tall(&t, felt), verdi, "{felt}");
    }
}

/// Et utbytte vedtatt etter forhøyelsen skal også gi dekning for den nye aksjekapitalen
/// (aksjeloven § 8-1 første ledd): det som kunne deles ut etter sist godkjente balanse, går ned
/// med økningen i aksjekapitalen, men aldri under det som alt er vedtatt i året.
#[test]
fn kapitalforhoyelse_krymper_dekningen_for_utbytte_vedtatt_i_aaret() {
    // 15 000 kr kunne deles ut. 5 000 kr mer aksjekapital gir 10 000 kr igjen.
    let t = kjor(&[H::Kapitalforhoyelse { belop: 2_000_000, overkurs: 1_500_000 }]);
    assert_eq!(t.fri_ek_sist, 1_000_000);
    assert!(t.utfoer(&H::UtbytteVedtatt { belop: 1_000_001 }).is_none());
    assert!(t.utfoer(&H::UtbytteVedtatt { belop: 1_000_000 }).is_some());
    // Det som var vedtatt før forhøyelsen, står: 12 000 kr er vedtatt, og mer blir det ikke.
    let t = kjor(&[H::UtbytteVedtatt { belop: 1_200_000 }, H::Kapitalforhoyelse { belop: 2_000_000, overkurs: 1_500_000 }]);
    assert_eq!((t.fri_ek_sist, t.res.vedtatt), (1_200_000, 1_200_000));
    assert!(t.utfoer(&H::UtbytteVedtatt { belop: 1 }).is_none());
    assert!(t.brutt_invariant().is_none());
    // Årsavslutningen setter dekningen på nytt fra den nye balansen.
    let t = kjor(&[H::Kapitalforhoyelse { belop: 10_000_000, overkurs: 8_000_000 }, H::Aarsslutt { ubetalt: 0, avsetning: 0 }]);
    assert_eq!(t.fri_ek_sist, 1_500_000);
}

/// Uten overkurs går hele beløpet til aksjekapitalen. Flere innbetalinger i samme forhøyelse
/// er én hendelse hver.
#[test]
fn kapitalforhoyelse_uten_overkurs_og_i_flere_innbetalinger() {
    let t = kjor(&[H::Kapitalforhoyelse { belop: 1_000_000, overkurs: 0 }, H::Kapitalforhoyelse { belop: 1_000_000, overkurs: 0 }]);
    assert_eq!((t.bal.bank, t.bal.aksjekapital, t.bal.overkurs), (6_500_000, 5_000_000, 0));
}

/// Åpningsbalansen med 20 000 kr i overkurs, og like mye mer i banken.
fn overkurs_20() -> Aapning {
    Aapning { bank: 6_500_000, overkurs: 2_000_000, ..aapning() }
}

fn kjor_fra(a: &Aapning, hendelser: &[H]) -> Tilstand {
    let mut t = Tilstand::ny(a);
    assert_eq!(t.brutt_invariant(), None);
    for h in hendelser {
        let (neste, bilag) = t.utfoer(h).unwrap_or_else(|| panic!("nektet: {h:?}"));
        for b in &bilag {
            assert_eq!(b.iter().map(|(_, v)| v).sum::<i64>(), 0, "bilaget går ikke i null: {b:?}");
        }
        t = neste;
        assert_eq!(t.brutt_invariant(), None, "etter {h:?}");
    }
    t
}

/// Aksjonærene får tilbake overkurs de har betalt inn (skatteloven § 10-11 andre ledd). Pengene
/// går fra banken og overkursen: det er verken utbytte, kostnad eller annen egenkapital.
#[test]
fn tilbakebetalt_overkurs_gaar_fra_banken_og_overkursen() {
    let t = kjor_fra(&overkurs_20(), &[H::OverkursTilbakebetalt { belop: 1_500_000 }]);
    assert_eq!((t.bal.bank, t.bal.overkurs, t.bal.aksjekapital, t.bal.annen_ek), (5_000_000, 500_000, 3_000_000, 1_500_000));
    assert_eq!((t.res.vedtatt, t.res.utbetalt, t.res.drift, t.fri_ek_sist), (0, 0, 0, 1_500_000));
    assert_eq!((t.saldo[&1920], t.saldo[&2020]), (5_000_000, -500_000));
    assert_eq!(t.eiendeler(), t.egenkapital() + t.gjeld());
    // Ikke mer enn overkursen som står igjen, og aldri null eller et negativt beløp.
    for belop in [500_001, 0, -1] {
        assert!(t.utfoer(&H::OverkursTilbakebetalt { belop }).is_none(), "{belop}");
    }
    assert!(t.utfoer(&H::OverkursTilbakebetalt { belop: 500_000 }).is_some());
    // Uten overkurs i balansen er det ingenting å betale tilbake.
    assert!(Tilstand::ny(&aapning()).utfoer(&H::OverkursTilbakebetalt { belop: 1 }).is_none());
    // Utbytte av det selskapet har tjent, står ved siden av: 15 000 kr kan fortsatt vedtas.
    let t = kjor_fra(&overkurs_20(), &[H::OverkursTilbakebetalt { belop: 2_000_000 }, H::UtbytteVedtatt { belop: 1_500_000 }]);
    assert_eq!((t.bal.overkurs, t.res.vedtatt), (0, 1_500_000));
    // Året etter står overkursen som den ble.
    let t = kjor_fra(&overkurs_20(), &[H::OverkursTilbakebetalt { belop: 1_500_000 }, H::Aarsslutt { ubetalt: 0, avsetning: 0 }]);
    assert_eq!((t.bal.overkurs, t.fri_ek_sist), (500_000, 1_500_000));
}

/// En tilbakebetaling er en utdeling, og skal ha dekning i sist godkjente balanse (aksjeloven
/// § 8-1): har selskapet et udekket tap, står så mye av overkursen fast.
#[test]
fn tilbakebetalt_overkurs_maa_ha_dekning_etter_et_udekket_tap() {
    // 20 000 kr i overkurs og 5 000 kr i udekket tap: 15 000 kr kan betales tilbake.
    let a = Aapning { bank: 4_500_000, overkurs: 2_000_000, annen_ek: -500_000, ..aapning() };
    let t = Tilstand::ny(&a);
    assert_eq!(t.brutt_invariant(), None);
    assert!(t.utfoer(&H::OverkursTilbakebetalt { belop: 1_500_001 }).is_none());
    let t = kjor_fra(&a, &[H::OverkursTilbakebetalt { belop: 1_000_000 }]);
    assert!(t.utfoer(&H::OverkursTilbakebetalt { belop: 500_001 }).is_none());
    let t = kjor_fra(&a, &[H::OverkursTilbakebetalt { belop: 1_000_000 }, H::OverkursTilbakebetalt { belop: 500_000 }]);
    assert_eq!((t.bal.overkurs, t.bal.annen_ek), (500_000, -500_000));
}

/// Overkursen fra en kapitalforhøyelse i året står ikke i sist godkjente balanse, og
/// forhøyelsen binder mer aksjekapital. Etter en forhøyelse betales derfor ingen overkurs
/// tilbake før året er avsluttet.
#[test]
fn tilbakebetalt_overkurs_ikke_samme_aar_som_en_kapitalforhoyelse() {
    let forhoyelse = H::Kapitalforhoyelse { belop: 2_000_000, overkurs: 1_500_000 };
    let t = kjor_fra(&overkurs_20(), std::slice::from_ref(&forhoyelse));
    assert_eq!(t.res.forhoyet, 500_000);
    assert!(t.utfoer(&H::OverkursTilbakebetalt { belop: 1 }).is_none());
    // Omvendt rekkefølge går: forhøyelsen kommer etter tilbakebetalingen. Mer betales ikke tilbake.
    let t = kjor_fra(&overkurs_20(), &[H::OverkursTilbakebetalt { belop: 1_000_000 }, forhoyelse.clone()]);
    assert_eq!((t.bal.overkurs, t.bal.aksjekapital), (2_500_000, 3_500_000));
    assert!(t.utfoer(&H::OverkursTilbakebetalt { belop: 1 }).is_none());
    // Året etter står overkursen i en godkjent balanse, og kan betales tilbake.
    let t = kjor_fra(&overkurs_20(), &[forhoyelse, H::Aarsslutt { ubetalt: 0, avsetning: 0 }, H::OverkursTilbakebetalt { belop: 3_500_000 }]);
    assert_eq!((t.bal.overkurs, t.res.forhoyet), (0, 0));
}

/// Et tap etter tilbakebetalingen kan stå mot overkursen som er igjen, men ikke mer: året
/// avsluttes ikke med negativ fri egenkapital etter en utdeling (aksjeloven § 8-1).
#[test]
fn tilbakebetalt_overkurs_og_et_tap_stoerre_enn_det_som_er_igjen() {
    // 20 000 kr i overkurs og 15 000 kr opptjent. 10 000 kr betales tilbake.
    let t = kjor_fra(&overkurs_20(), &[H::OverkursTilbakebetalt { belop: 1_000_000 }, H::Driftskostnad { belop: 2_500_000 }]);
    assert!(t.utfoer(&H::Aarsslutt { ubetalt: 0, avsetning: 0 }).is_some());
    let t = kjor_fra(&overkurs_20(), &[H::OverkursTilbakebetalt { belop: 1_000_000 }, H::Driftskostnad { belop: 2_500_001 }]);
    assert!(t.utfoer(&H::Aarsslutt { ubetalt: 0, avsetning: 0 }).is_none());
    // Uten tilbakebetalingen er det samme tapet bare et udekket tap.
    let t = kjor_fra(&overkurs_20(), &[H::Driftskostnad { belop: 4_000_000 }, H::Aarsslutt { ubetalt: 0, avsetning: 0 }]);
    assert_eq!((t.bal.annen_ek, t.fjor.tilbakebetalt), (-2_500_000, 0));
    let t = kjor_fra(&overkurs_20(), &[H::OverkursTilbakebetalt { belop: 1_000_000 }, H::Aarsslutt { ubetalt: 0, avsetning: 0 }]);
    assert_eq!((t.fjor.tilbakebetalt, t.res.tilbakebetalt), (1_000_000, 0));
}

/// Bilaget: overkursen (konto 2020) debiteres og banken krediteres.
#[test]
fn tilbakebetalt_overkurs_har_bilag_mot_overkursen() {
    let t = Tilstand::ny(&overkurs_20());
    let (_, bilag) = t.utfoer(&H::OverkursTilbakebetalt { belop: 1_500_000 }).unwrap();
    assert_eq!(bilag, vec![vec![(2020, 1_500_000), (1920, -1_500_000)]]);
    assert_eq!(H::OverkursTilbakebetalt { belop: 1 }.navn(), "overkurs_tilbakebetalt");
}

/// En kapitalforhøyelse har alltid aksjekapital i seg, og overkursen er aldri negativ.
#[test]
fn kapitalforhoyelse_uten_aksjekapital_nektes() {
    let t = Tilstand::ny(&aapning());
    for (belop, overkurs) in [(0, 0), (-100, 0), (100, 100), (100, 101), (100, -1)] {
        assert!(t.utfoer(&H::Kapitalforhoyelse { belop, overkurs }).is_none(), "{belop} {overkurs}");
    }
    assert!(t.utfoer(&H::Kapitalforhoyelse { belop: 100, overkurs: 99 }).is_some());
}

/// En kostnad uten fradrag står i resultatet som andre driftskostnader, på sin egen konto, og
/// holdes utenfor skattepliktig inntekt.
#[test]
fn kostnad_uten_fradrag_gir_ikke_fradrag() {
    let t = kjor(&[H::Renteinntekt { belop: 100_000 }, H::Driftskostnad { belop: 10_000 }, H::KostnadUtenFradrag { belop: 30_000 }]);
    assert_eq!((t.saldo[&7790], t.saldo[&7791], t.saldo[&1920]), (10_000, 30_000, 4_500_000 + 100_000 - 40_000));
    assert!(t.utfoer(&H::KostnadUtenFradrag { belop: 0 }).is_none());
    let slutt = steg(&t, H::Aarsslutt { ubetalt: 0, avsetning: 0 });
    // Renter på 1 000 kr minus kostnaden med fradrag på 100 kr er 900 kr, og 22 % er 198 kr.
    assert_eq!((tall(&slutt, "andre_driftskostnader"), tall(&slutt, "kostnader_uten_fradrag")), (40_000, 30_000));
    assert_eq!((tall(&slutt, "skattepliktig_inntekt_foer_fradrag"), tall(&slutt, "skattekostnad")), (90_000, 19_800));
    assert_eq!(tall(&slutt, "aarsresultat"), 100_000 - 40_000 - 19_800);
}

/// Uten annen inntekt gir kostnaden uten fradrag heller ikke underskudd til fremføring.
#[test]
fn kostnad_uten_fradrag_gir_ikke_underskudd_til_fremfoering() {
    let slutt = steg(&kjor(&[H::Driftskostnad { belop: 10_000 }, H::KostnadUtenFradrag { belop: 30_000 }]), H::Aarsslutt { ubetalt: 5_000, avsetning: 0 });
    assert_eq!((tall(&slutt, "andre_driftskostnader"), tall(&slutt, "underskudd_til_fremfoering_neste_aar")), (45_000, 15_000));
}

/// Fradraget er driftskostnadene i hele kroner minus det som ikke gir fradrag i hele kroner,
/// slik skattemeldingen regner: linja i resultatet, og så tillegget for det uten fradrag.
#[test]
fn oere_i_kostnad_uten_fradrag_regnes_som_i_skattemeldingen() {
    let t = kjor(&[H::Renteinntekt { belop: 100_000 }, H::Driftskostnad { belop: 10_050 }, H::KostnadUtenFradrag { belop: 50 }]);
    let slutt = steg(&t, H::Aarsslutt { ubetalt: 0, avsetning: 0 });
    // Driftskostnadene er 101,00 kr. 0,50 kr uten fradrag er 0 kr i skattemeldingen, så fradraget er 101 kr.
    assert_eq!(tall(&slutt, "skattepliktig_inntekt_foer_fradrag"), 100_000 - 10_100);
}

/// Utbytte eller salgssum selskapet har til gode hos långiveren kan gjøres opp mot lånet
/// (motregning). Fordringen og lånet går ned like mye, og verken banken eller resultatet
/// rører seg: inntekten ble ført da utbyttet ble vedtatt eller aksjene solgt.
#[test]
fn motregning_mot_laan_fra_selskap_roerer_verken_bank_eller_resultat() {
    let a = Aapning { andre_laan: 2_000_000, annen_ek: -500_000, ..aapning() };
    assert_eq!(a.eiendeler(), a.egenkapital_og_gjeld());
    let t = steg(&Tilstand::ny(&a), H::UtbytteTilGode { belop: 1_000_000, andel: 2500 });
    let etter = steg(&t, H::FordringMotregnet { belop: 600_000 });
    assert_eq!((etter.bal.fordring, etter.bal.andre_laan, etter.bal.bank), (400_000, 1_400_000, t.bal.bank));
    assert_eq!(etter.res, t.res);
    // Aksjer solgt til långiveren, med hele salgssummen gjort opp mot lånet.
    let solgt = steg(&etter, H::SalgPaaKreditt { belop: 1_200_000, kost: 1_000_000, kategori: Kategori::Andre });
    let oppgjort = steg(&solgt, H::SalgssumMotregnet { belop: 1_200_000 });
    assert_eq!((oppgjort.bal.salgssum, oppgjort.bal.andre_laan, oppgjort.bal.bank), (0, 200_000, t.bal.bank));
    assert_eq!(oppgjort.res, solgt.res);
    assert_eq!(oppgjort.res.gevinst, 200_000);
}

#[test]
fn motregning_har_vakter() {
    let a = Aapning { andre_laan: 500_000, annen_ek: 1_000_000, ..aapning() };
    assert_eq!(a.eiendeler(), a.egenkapital_og_gjeld());
    // Uten noe til gode er det ingenting å motregne.
    let ny = Tilstand::ny(&a);
    assert!(ny.utfoer(&H::FordringMotregnet { belop: 100 }).is_none());
    assert!(ny.utfoer(&H::SalgssumMotregnet { belop: 100 }).is_none());
    // Ikke mer enn fordringen, og ikke mer enn lånet.
    let t = steg(&ny, H::UtbytteTilGode { belop: 800_000, andel: 1000 });
    for belop in [0, -1, 800_001, 500_001] {
        assert!(t.utfoer(&H::FordringMotregnet { belop }).is_none(), "{belop}");
    }
    let t = steg(&ny, H::SalgPaaKreditt { belop: 800_000, kost: 700_000, kategori: Kategori::Andre });
    for belop in [0, -1, 800_001, 500_001] {
        assert!(t.utfoer(&H::SalgssumMotregnet { belop }).is_none(), "{belop}");
    }
    // Uten lån fra et selskap kan ingenting gjøres opp mot det.
    let uten = steg(&Tilstand::ny(&aapning()), H::UtbytteTilGode { belop: 800_000, andel: 1000 });
    assert!(uten.utfoer(&H::FordringMotregnet { belop: 100 }).is_none());
}

/// Penger tilbake på fjorårets skatt forutsetter at mer enn den fastsatte skatten er betalt.
#[test]
fn skatt_kommer_ikke_tilbake_foer_den_er_betalt() {
    let h = H::SkattFastsattTilbake { belop: 60_000 };
    assert!(med_skatt(100_000).utfoer(&h).is_none(), "ingenting er betalt");
    let delvis = steg(&med_skatt(100_000), H::SkattBetalt { belop: 50_000 });
    assert!(delvis.utfoer(&h).is_none(), "50 000 er betalt, og skatten ble fastsatt til 40 000: bare 10 000 kan komme tilbake");
    let betalt = steg(&med_skatt(100_000), H::SkattBetalt { belop: 100_000 });
    let etter = steg(&betalt, h);
    assert_eq!((etter.bal.skatt, etter.brutt_invariant()), (0, None));
    // Var en del betalt, kommer det over den fastsatte skatten tilbake, og resten går ut.
    let etter = steg(&steg(&med_skatt(100_000), H::SkattBetalt { belop: 80_000 }), H::SkattFastsattTilbake { belop: 40_000 });
    assert_eq!(etter.bal.skatt, 20_000);
    assert!(etter.utfoer(&H::SkattFastsattLavere { belop: 20_000 }).is_some());
}

/// En konto i minus 31.12 er gjeld til banken, og det fører ikke modellen.
#[test]
fn aaret_avsluttes_ikke_med_minus_i_banken() {
    let slutt = H::Aarsslutt { ubetalt: 0, avsetning: 0 };
    let bank = Tilstand::ny(&aapning()).bal.bank;
    let minus = steg(&Tilstand::ny(&aapning()), H::Driftskostnad { belop: bank + 1 });
    assert!(minus.utfoer(&slutt).is_none());
    // I minus en dag i året er greit, når pengene er tilbake før årets slutt.
    let dekket = steg(&minus, H::InnskuddEier { belop: 1 });
    assert_eq!(dekket.bal.bank, 0);
    assert!(dekket.utfoer(&slutt).is_some());
}
