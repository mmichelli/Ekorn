//! Lån i banken (gjeld til kredittinstitusjoner), med renter og påløpte renter: i modellen, i
//! regnskap.md og i veiviseren. Tallene er syntetiske.

use ekorn_core::modell::{Aapning, Hendelse as H, Tilstand};

/// Et holdingselskap som har lånt 1 000 000 kr i banken til å kjøpe aksjer. Ved inngangen til
/// året var 5 000 kr i renter påløpt og ikke forfalt.
fn aapning() -> Aapning {
    Aapning { bank: 20_000_000, andre: 100_000_000, aksjekapital: 3_000_000, annen_ek: 16_500_000, banklaan: 100_000_000, paalopt: 500_000, ..Default::default() }
}

fn steg(t: &Tilstand, h: H) -> Tilstand {
    let (neste, bilag) = t.utfoer(&h).unwrap_or_else(|| panic!("nektet: {h:?}"));
    for b in &bilag {
        assert_eq!(b.iter().map(|(_, v)| v).sum::<i64>(), 0, "bilaget går ikke i null: {b:?}");
    }
    assert_eq!(neste.brutt_invariant(), None, "etter {h:?}");
    neste
}

fn tall(t: &Tilstand, felt: &str) -> i64 {
    t.beregnet().into_iter().find(|(k, _)| *k == felt).unwrap_or_else(|| panic!("mangler {felt}")).1
}

const SLUTT: H = H::Aarsslutt { ubetalt: 0, avsetning: 0 };

#[test]
fn aapningsbalansen_med_banklaan_gaar_opp() {
    let t = Tilstand::ny(&aapning());
    assert_eq!(t.brutt_invariant(), None);
    assert_eq!((t.saldo[&2220], t.saldo[&2950], t.saldo[&1580]), (-100_000_000, -500_000, 0));
    assert_eq!(t.gjeld(), 100_500_000);
    assert_eq!(t.eiendeler(), t.egenkapital() + t.gjeld());
}

#[test]
fn nytt_laan_roerer_verken_resultat_eller_egenkapital() {
    let foer = Tilstand::ny(&aapning());
    let (t, bilag) = foer.utfoer(&H::BanklaanOpptatt { belop: 50_000_000 }).unwrap();
    assert_eq!(bilag, vec![vec![(1920, 50_000_000), (2220, -50_000_000)]]);
    assert_eq!((t.bal.bank, t.bal.banklaan), (70_000_000, 150_000_000));
    assert_eq!((t.egenkapital(), &t.res), (foer.egenkapital(), &foer.res));
    assert_eq!(t.brutt_invariant(), None);
    assert!(foer.utfoer(&H::BanklaanOpptatt { belop: 0 }).is_none());
}

/// Et terminbeløp er avdrag, renter og gebyrer i ett beløp. Til årsoppgaven fra banken viser
/// fordelingen, står betalingen for seg, og verken lånet eller resultatet er rørt.
#[test]
fn betalinger_paa_laanet_staar_for_seg_til_de_er_fordelt() {
    let foer = Tilstand::ny(&aapning());
    let (t, bilag) = foer.utfoer(&H::BanklaanBetalt { belop: 1_200_000 }).unwrap();
    assert_eq!(bilag, vec![vec![(1580, 1_200_000), (1920, -1_200_000)]]);
    assert_eq!((t.bal.bank, t.bal.terminer, t.bal.banklaan), (18_800_000, 1_200_000, 100_000_000));
    assert_eq!((t.egenkapital(), &t.res), (foer.egenkapital(), &foer.res));
    assert_eq!(t.brutt_invariant(), None);
    // Året avsluttes ikke før betalingene er fordelt.
    assert!(t.utfoer(&SLUTT).is_none());
    assert!(foer.utfoer(&H::BanklaanBetalt { belop: 0 }).is_none());
    // Uten lån i banken er det ikke noe å betale på.
    let uten = Tilstand::ny(&Aapning { banklaan: 0, paalopt: 0, annen_ek: 117_000_000, ..aapning() });
    assert_eq!(uten.brutt_invariant(), None);
    assert!(uten.utfoer(&H::BanklaanBetalt { belop: 100 }).is_none());
}

#[test]
fn aarsoppgaven_fordeler_betalingene_paa_avdrag_og_renter() {
    let mut t = Tilstand::ny(&aapning());
    t = steg(&t, H::BanklaanBetalt { belop: 1_200_000 });
    t = steg(&t, H::BanklaanBetalt { belop: 1_200_000 });
    let h = H::RenterBanklaan { belop: 650_000 };
    assert_eq!((h.belop(), h.belop_utenfor_bank()), (None, Some(650_000)));
    let (neste, bilag) = t.utfoer(&h).unwrap();
    assert_eq!(bilag, vec![vec![(8150, 650_000), (2220, 1_750_000), (1580, -2_400_000)]]);
    assert_eq!((neste.bal.terminer, neste.bal.banklaan, neste.res.rente, neste.bal.bank), (0, 98_250_000, 650_000, t.bal.bank));
    assert_eq!(neste.brutt_invariant(), None);
    assert!(neste.utfoer(&SLUTT).is_some());
    assert!(t.utfoer(&H::RenterBanklaan { belop: -1 }).is_none());
    // Uten renter er alt avdrag.
    let alt_avdrag = steg(&t, H::RenterBanklaan { belop: 0 });
    assert_eq!((alt_avdrag.bal.banklaan, alt_avdrag.res.rente), (97_600_000, 0));
}

/// Renter og gebyrer banken legger til lånet uten at de betales, øker lånet: et
/// etableringsgebyr trukket fra utbetalingen, eller renter i en avdragsfri periode.
#[test]
fn renter_som_ikke_er_betalt_oeker_laanet() {
    let mut t = Tilstand::ny(&aapning());
    let (uten_betaling, bilag) = t.utfoer(&H::RenterBanklaan { belop: 300_000 }).unwrap();
    assert_eq!(bilag, vec![vec![(8150, 300_000), (2220, -300_000), (1580, 0)]]);
    assert_eq!((uten_betaling.bal.banklaan, uten_betaling.res.rente), (100_300_000, 300_000));
    assert_eq!(uten_betaling.brutt_invariant(), None);
    t = steg(&t, H::BanklaanBetalt { belop: 200_000 });
    t = steg(&t, H::RenterBanklaan { belop: 650_000 });
    assert_eq!((t.bal.banklaan, t.bal.terminer, t.res.rente), (100_450_000, 0, 650_000));
    // Uten betalinger og uten renter er det ingenting å føre.
    assert!(Tilstand::ny(&aapning()).utfoer(&H::RenterBanklaan { belop: 0 }).is_none());
}

/// Lånet innfris: den siste betalingen er resten av lånet og rentene fram til innfrielsen.
#[test]
fn laanet_innfris_med_renter_i_siste_betaling() {
    let mut t = Tilstand::ny(&Aapning { bank: 120_000_000, annen_ek: 116_500_000, ..aapning() });
    t = steg(&t, H::BanklaanBetalt { belop: 101_100_000 });
    // Mer avdrag enn det er lån, går ikke.
    assert!(t.utfoer(&H::RenterBanklaan { belop: 1_099_999 }).is_none());
    t = steg(&t, H::RenterBanklaan { belop: 1_100_000 });
    assert_eq!((t.bal.banklaan, t.bal.terminer, t.res.rente), (0, 0, 1_100_000));
    // Rentene som var påløpt ved inngangen til året, er betalt i år og går ut. Uten lån er
    // ingenting påløpt, og året avsluttes ikke før det er ført.
    assert!(t.utfoer(&SLUTT).is_none());
    assert!(t.utfoer(&H::RenterPaaloept { belop: 1 }).is_none());
    t = steg(&t, H::RenterPaaloept { belop: 0 });
    assert_eq!((t.bal.paalopt, t.res.rente), (0, 600_000));
    t = steg(&t, SLUTT);
    assert_eq!(tall(&t, "gjeld_til_kredittinstitusjoner"), 0);
    assert_eq!(tall(&t, "rentekostnader"), 600_000);
}

/// Renter som er påløpt og ikke forfalt 31.12, hører til året de gjelder. Det som var påløpt
/// ved inngangen til året, går ut, så rentene som ble betalt i år for i fjor, ikke teller to
/// ganger.
#[test]
fn paaloepte_renter_hoerer_til_aaret_de_gjelder() {
    let mut t = Tilstand::ny(&aapning());
    t = steg(&t, H::BanklaanBetalt { belop: 6_000_000 });
    t = steg(&t, H::RenterBanklaan { belop: 6_000_000 });
    let h = H::RenterPaaloept { belop: 700_000 };
    assert_eq!((h.belop(), h.belop_utenfor_bank()), (None, Some(700_000)));
    let (neste, bilag) = t.utfoer(&h).unwrap();
    assert_eq!(bilag, vec![vec![(8150, 200_000), (2950, -200_000)]]);
    assert_eq!((neste.bal.paalopt, neste.res.rente, neste.bal.bank), (700_000, 6_200_000, t.bal.bank));
    assert_eq!(neste.brutt_invariant(), None);
    // Mindre påløpt enn ved inngangen til året gir lavere rentekostnad.
    let lavere = steg(&t, H::RenterPaaloept { belop: 100_000 });
    assert_eq!((lavere.bal.paalopt, lavere.res.rente), (100_000, 5_600_000));
    assert!(t.utfoer(&H::RenterPaaloept { belop: -1 }).is_none());
    // Er det påløpte uendret, er det ingenting å føre.
    assert!(t.utfoer(&H::RenterPaaloept { belop: 500_000 }).is_none());
}

/// Rentekostnaden for året blir aldri negativ: da er mer ført ut enn det er betalt.
#[test]
fn det_paaloepte_kan_ikke_gjoere_rentekostnaden_negativ() {
    let t = Tilstand::ny(&aapning());
    assert!(t.utfoer(&H::RenterPaaloept { belop: 0 }).is_none());
    assert!(t.utfoer(&H::RenterPaaloept { belop: 499_999 }).is_none());
    let betalt = steg(&steg(&t, H::BanklaanBetalt { belop: 500_000 }), H::RenterBanklaan { belop: 500_000 });
    assert_eq!(steg(&betalt, H::RenterPaaloept { belop: 0 }).res.rente, 0);
}

/// Lånet i banken, lån fra aksjonær og lån fra selskap er tre ting.
#[test]
fn laanet_i_banken_er_ikke_de_andre_laanene() {
    let t = Tilstand::ny(&aapning());
    assert!(t.utfoer(&H::NedbetalingLaan { belop: 100 }).is_none());
    assert!(t.utfoer(&H::NedbetalingSelskapslaan { belop: 100 }).is_none());
    let med_selskapslaan = Tilstand::ny(&Aapning { banklaan: 0, paalopt: 0, andre_laan: 100_500_000, ..aapning() });
    assert!(med_selskapslaan.utfoer(&H::BanklaanBetalt { belop: 100 }).is_none());
}

#[test]
fn renter_gir_fradrag_og_laanet_staar_i_balansen() {
    let mut t = Tilstand::ny(&aapning());
    t = steg(&t, H::Driftskostnad { belop: 60_000 });
    t = steg(&t, H::BanklaanBetalt { belop: 11_000_000 });
    t = steg(&t, H::RenterBanklaan { belop: 5_500_000 });
    t = steg(&t, H::RenterPaaloept { belop: 450_000 });
    t = steg(&t, SLUTT);
    assert_eq!(tall(&t, "rentekostnader"), 5_450_000);
    assert_eq!(tall(&t, "skattepliktig_inntekt_foer_fradrag"), -5_510_000);
    assert_eq!(tall(&t, "aarsresultat"), -5_510_000);
    assert_eq!(tall(&t, "underskudd_til_fremfoering_neste_aar"), 5_510_000);
    assert_eq!(tall(&t, "gjeld_til_kredittinstitusjoner"), 94_500_000);
    assert_eq!(tall(&t, "paaloepte_renter"), 450_000);
    assert_eq!(tall(&t, "sum_egenkapital_og_gjeld"), tall(&t, "sum_eiendeler"));
    assert_eq!(t.eiendeler(), t.egenkapital() + t.gjeld());
    assert_eq!(t.brutt_invariant(), None);
}

// --- Veiviseren ---------------------------------------------------------------

use ekorn_core::modell::KRONE;
use ekorn_core::spor::{les_regnskap, rapportert, sjekk, Selskap};
use ekorn_core::veiviser::{self as v, Grunnlag, Svar, Svarliste};

fn selskap(aapning: &str) -> String {
    format!(
        r#"
selskap:
  navn: "Eksempel Holding AS"
  org_nummer: "123456789"
  daglig_leder: "Kari Nordmann"
  styreleder: "Kari Nordmann"
  forretningsadresse: "Eksempelgata 1, 0001 Oslo"
  kontakt_epost: "kari@example.no"
  stiftelsesaar: 2022
  aksjekapital: 30000
aksjonaerer:
  - navn: "Kari Nordmann"
    antall_aksjer: 1000
aapningsbalanse:
  bankinnskudd: 200000
{aapning}
eierposter:
  - selskap: "Fjordheim Teknologi AS"
    org_nummer: "987654321"
    eierandel_prosent: 10
    kostpris: 1000000
"#
    )
}

/// Selskapet har lånt 1 000 000 kr i banken, og 5 000 kr i renter var påløpt 01.01.
const MED_LAAN: &str = "  annen_egenkapital: 165000\n  gjeld_til_kredittinstitusjoner: 1000000\n  paaloepte_renter: 5000";
const UTEN_LAAN: &str = "  annen_egenkapital: 1170000";

const BANK: &str = "dato,beskrivelse,belop\n2025-03-31,Gebyr nettbank,-300\n2025-06-30,Terminbeløp lån 12345,-40000\n2025-12-30,Terminbeløp lån 12345,-40000\n";

fn grunnlag(aar: i32, aapning: &str, bank: &str, fjor_md: Option<String>) -> Grunnlag {
    Grunnlag { aar, selskap: Selskap::les(&selskap(aapning)).unwrap(), bank: v::les_bankeksport(bank, aar).unwrap(), fjor_md, svar: Svarliste::default(), megler: None }
}

type Svarrekke<'a> = &'a [(&'a str, &'a str, &'a [(&'a str, &'a str)])];

/// Svarer på spørsmålene i tur og orden: (begynnelsen av id-en, valget, feltene).
fn svar(g: &mut Grunnlag, svar: Svarrekke) -> v::Veiviser {
    for (id, valg, felt) in svar {
        let vv = v::kjor(g).unwrap();
        let s = vv.neste.as_ref().unwrap_or_else(|| panic!("ventet {id}, men veiviseren er ferdig: {:?}", vv.utenfor));
        assert!(s.id.starts_with(id), "ventet {id}, fikk {} ({})", s.id, s.tittel);
        assert!(s.feil.is_none(), "{id}: {:?}", s.feil);
        g.svar.legg_til(Svar::ny(s, valg, felt));
    }
    v::kjor(g).unwrap()
}

const FOER_LINJENE: Svarrekke = &[("fremfoert", "ingen", &[]), ("fjor", "ingen", &[])];
const TERMINER: Svarrekke = &[("linje", "banklaan_betalt", &[]), ("linje", "banklaan_betalt", &[])];
const FOER_LAANET: Svarrekke = &[("kontoer", "nei", &[]), ("utenfor_ekorn", "nei", &[]), ("verdifall", "ja", &[])];
const AARSOPPGAVEN: &[(&str, &str)] = &[("renter", "52000"), ("paalopt", "4500"), ("saldo", "972000"), ("over_fem", "600000"), ("pant", "972000"), ("pantsatt", "1000000")];

fn fram_til_laanet(g: &mut Grunnlag) -> v::Spoersmaal {
    let alle: Vec<_> = FOER_LINJENE.iter().chain(TERMINER).chain(FOER_LAANET).copied().collect();
    let s = svar(g, &alle).neste.expect("spørsmålet om lånet i banken");
    assert_eq!(s.id, "banklaan", "{}", s.tittel);
    s
}

fn tallene(md: &str) -> impl Fn(&str) -> Option<i64> {
    let r = rapportert(&les_regnskap(md).unwrap());
    move |k: &str| r.iter().find(|(n, _)| *n == k).map(|(_, v)| *v)
}

fn aaret_2025() -> (Grunnlag, v::Veiviser) {
    let mut g = grunnlag(2025, MED_LAAN, BANK, None);
    let s = fram_til_laanet(&mut g);
    g.svar.legg_til(Svar::ny(&s, "oppgi", AARSOPPGAVEN));
    let vv = svar(&mut g, &[("saldo", "oppgi", &[("belop", "119700")]), ("ubetalte", "ingen", &[]), ("utbytte", "ingen", &[])]);
    assert!(vv.neste.is_none() && vv.utenfor.is_none(), "{:?} {:?}", vv.neste.as_ref().map(|s| (&s.id, &s.feil)), vv.utenfor);
    (g, vv)
}

/// Regnskapet er også fixturet Python-utgaven av kontrollen kjører gjennom TLC.
fn fixtur(navn: &str, md: &str) {
    let fil = format!("{}/../../tests/fixtures/regnskap/{navn}", env!("CARGO_MANIFEST_DIR"));
    if std::env::var("EKORN_SKRIV_FIXTUR").is_ok() {
        std::fs::write(&fil, md).unwrap();
    }
    assert!(std::fs::read_to_string(&fil).is_ok_and(|f| f == md), "tests/fixtures/regnskap/{navn} er ikke lenger det veiviseren skriver. Skriv det på nytt med EKORN_SKRIV_FIXTUR=1.");
}

#[test]
fn en_betaling_paa_laanet_er_et_eget_svar_naar_selskapet_har_laan_i_banken() {
    let mut g = grunnlag(2025, MED_LAAN, BANK, None);
    let s = svar(&mut g, FOER_LINJENE).neste.unwrap();
    assert!(s.gjelder.contains("Terminbeløp"), "{}", s.gjelder);
    let betaling = s.valg.iter().find(|v| v.id == "banklaan_betalt").expect("svaret for betaling på lånet");
    assert!(betaling.sperret.is_none() && !betaling.utenfor);
    // Ekorn gjetter ikke: en betaling til banken kan være et gebyr.
    assert!(s.hjelp.iter().any(|h| h.contains("lånet i banken")), "{:?}", s.hjelp);
    // Uten lån i banken finnes ikke svaret.
    let mut uten = grunnlag(2025, UTEN_LAAN, BANK, None);
    let s = svar(&mut uten, FOER_LINJENE).neste.unwrap();
    assert!(s.valg.iter().all(|v| v.id != "banklaan_betalt"), "{:?}", s.valg.iter().map(|v| &v.id).collect::<Vec<_>>());
    assert!(s.hjelp.iter().any(|h| h.contains("ikke noe lån i banken")), "{:?}", s.hjelp);
}

#[test]
fn aaret_med_terminbeloep_renter_og_paaloepte_renter() {
    let (g, vv) = aaret_2025();
    let md = vv.regnskap_md.clone().expect("regnskap.md");
    let kontroll = sjekk(&md, Some(&g.selskap)).unwrap();
    assert!(kontroll.avvik.is_empty(), "{:?}", kontroll.avvik);
    let f = tallene(&md);
    // Betalt 80 000: 52 000 er renter og gebyrer, resten avdrag. Påløpt ned fra 5 000 til 4 500.
    assert_eq!(f("rentekostnader"), Some(51_500 * KRONE));
    assert_eq!(f("gjeld_til_kredittinstitusjoner"), Some(972_000 * KRONE));
    assert_eq!(f("paaloepte_renter"), Some(4_500 * KRONE));
    assert_eq!(f("bankinnskudd"), Some(119_700 * KRONE));
    assert_eq!(f("underskudd_til_fremfoering_neste_aar"), Some(51_800 * KRONE));
    assert_eq!(f("sum_eiendeler"), f("sum_egenkapital_og_gjeld"));
    for b in ["banklaan", "banklaan-avtale"] {
        assert!(vv.bilag.iter().any(|k| k.id == b && k.paakrevd), "mangler bilaget {b}");
    }
    // Noten om gjelden (regnskapsloven § 7-40): det som forfaller etter fem år, og pantet.
    for tekst in ["600 000", "pant", "1 000 000"] {
        assert!(md.split("## Noter").nth(1).is_some_and(|noter| noter.contains(tekst)), "noten mangler «{tekst}»");
    }
    fixtur("banklaan.2025.md", &md);
}

#[test]
fn aaret_etter_starter_med_laanet_og_de_paaloepte_rentene() {
    let (_, vv) = aaret_2025();
    let mut g = grunnlag(2026, MED_LAAN, "dato,beskrivelse,belop\n2026-06-30,Terminbeløp lån 12345,-40000\n", vv.regnskap_md);
    let mut vv = v::kjor(&g).unwrap();
    // Spørsmålene før lånet besvares som de kommer.
    while let Some(s) = vv.neste.clone().filter(|s| s.id != "banklaan") {
        let valg = match s.id.as_str() {
            id if id.starts_with("linje") => "banklaan_betalt",
            "verdifall" => "ja",
            "kontoer" | "utenfor_ekorn" => "nei",
            annet => panic!("uventet spørsmål {annet}: {}", s.tittel),
        };
        g.svar.legg_til(Svar::ny(&s, valg, &[]));
        vv = v::kjor(&g).unwrap();
    }
    let s = vv.neste.expect("spørsmålet om lånet i banken");
    assert!(s.tekst.contains("972 000"), "{}", s.tekst);
    g.svar.legg_til(Svar::ny(&s, "oppgi", &[("renter", "25000"), ("paalopt", "4000"), ("saldo", "957000"), ("over_fem", "580000"), ("pant", "957000"), ("pantsatt", "1000000")]));
    let vv = svar(&mut g, &[("saldo", "oppgi", &[("belop", "79700")]), ("ubetalte", "ingen", &[]), ("utbytte", "ingen", &[])]);
    assert!(vv.neste.is_none() && vv.utenfor.is_none(), "{:?} {:?}", vv.neste.as_ref().map(|s| (&s.id, &s.feil)), vv.utenfor);
    let md = vv.regnskap_md.unwrap();
    let kontroll = sjekk(&md, Some(&g.selskap)).unwrap();
    assert!(kontroll.avvik.is_empty(), "{:?}", kontroll.avvik);
    let f = tallene(&md);
    // 25 000 belastet, 4 000 påløpt nå, og de 4 500 fra i fjor går ut.
    assert_eq!(f("rentekostnader"), Some(24_500 * KRONE));
    assert_eq!(f("gjeld_til_kredittinstitusjoner"), Some(957_000 * KRONE));
    assert_eq!(f("paaloepte_renter"), Some(4_000 * KRONE));
}

#[test]
fn saldoen_fra_banken_maa_stemme() {
    let mut g = grunnlag(2025, MED_LAAN, BANK, None);
    let s = fram_til_laanet(&mut g);
    let feil = |g: &mut Grunnlag, felt: &[(&str, &str)]| {
        g.svar.legg_til(Svar::ny(&s, "oppgi", felt));
        let neste = v::kjor(g).unwrap().neste.unwrap();
        assert_eq!(neste.id, "banklaan");
        neste.feil.unwrap_or_else(|| panic!("ingen feil for {felt:?}"))
    };
    let med = |nokkel: &str, verdi: &'static str| AARSOPPGAVEN.iter().map(|(k, v)| if *k == nokkel { (*k, verdi) } else { (*k, *v) }).collect::<Vec<_>>();
    assert!(feil(&mut g, &med("saldo", "970000")).contains("stemmer ikke"));
    // Mer renter enn det er betalt, øker lånet: da stemmer ikke saldoen.
    assert!(feil(&mut g, &med("renter", "90000")).contains("stemmer ikke"));
    assert!(feil(&mut g, &med("over_fem", "980000")).contains("fem år"));
    assert!(feil(&mut g, &med("pant", "980000")).contains("pant"));
    assert!(feil(&mut g, &med("pantsatt", "0")).contains("pantsatt"));
    assert!(feil(&mut g, &med("pant", "0")).contains("pantsatt"));
    assert!(feil(&mut g, &med("paalopt", "")).contains("påløpt"));
}

#[test]
fn et_laan_som_forfaller_innen_ett_aar_stopper_aaret() {
    let mut g = grunnlag(2025, MED_LAAN, BANK, None);
    let s = fram_til_laanet(&mut g);
    for valg in ["kortsiktig", "refinansiert", "annet"] {
        assert!(s.valg.iter().any(|v| v.id == valg && v.utenfor), "{valg}");
    }
    g.svar.legg_til(Svar::ny(&s, "kortsiktig", &[]));
    let vv = v::kjor(&g).unwrap();
    assert!(vv.utenfor.as_deref().is_some_and(|u| u.contains("regnskapsfører")), "{:?}", vv.utenfor);
    assert!(vv.regnskap_md.is_none());
}

/// Et nytt lån: banken trekker etableringsgebyret fra utbetalingen, så lånet er større enn
/// det som kom inn. Gebyret er en del av det banken har belastet lånet.
#[test]
fn et_nytt_laan_med_gebyr_trukket_fra_utbetalingen() {
    let mut g = grunnlag(2025, UTEN_LAAN, "dato,beskrivelse,belop\n2025-10-01,Utbetaling lån Sparebanken,495000\n", None);
    let s = svar(&mut g, FOER_LINJENE).neste.unwrap();
    assert!(s.valg.iter().any(|v| v.id == "banklaan_inn"), "{:?}", s.valg.iter().map(|v| &v.id).collect::<Vec<_>>());
    let mut alle: Vec<_> = vec![("linje", "banklaan_inn", &[][..])];
    alle.extend_from_slice(FOER_LAANET);
    alle.push(("banklaan", "oppgi", &[("renter", "5000"), ("paalopt", "3000"), ("saldo", "500000"), ("over_fem", "0"), ("pant", "0"), ("pantsatt", "0")]));
    alle.extend_from_slice(&[("saldo", "oppgi", &[("belop", "695000")]), ("ubetalte", "ingen", &[]), ("utbytte", "ingen", &[])]);
    let vv = svar(&mut g, &alle);
    assert!(vv.neste.is_none() && vv.utenfor.is_none(), "{:?} {:?}", vv.neste.as_ref().map(|s| (&s.id, &s.feil)), vv.utenfor);
    let md = vv.regnskap_md.unwrap();
    let kontroll = sjekk(&md, Some(&g.selskap)).unwrap();
    assert!(kontroll.avvik.is_empty(), "{:?}", kontroll.avvik);
    let f = tallene(&md);
    assert_eq!(f("gjeld_til_kredittinstitusjoner"), Some(500_000 * KRONE));
    assert_eq!(f("rentekostnader"), Some(8_000 * KRONE));
    assert_eq!(f("paaloepte_renter"), Some(3_000 * KRONE));
}

// --- Kontrollen av regnskap.md -------------------------------------------------

const FIXTURE: &str = include_str!("../../../tests/fixtures/regnskap/banklaan.2025.md");

#[test]
fn regnskap_med_laan_i_banken_gaar_gjennom_kontrollen() {
    let s = sjekk(FIXTURE, None).unwrap();
    assert!(s.avvik.is_empty(), "{:?}", s.avvik);
    let hendelser: Vec<&H> = s.spor.iter().map(|p| &p.hendelse).collect();
    assert!(hendelser.contains(&&H::RenterBanklaan { belop: 5_200_000 }), "{hendelser:?}");
    assert!(hendelser.contains(&&H::RenterPaaloept { belop: 450_000 }), "{hendelser:?}");
}

#[test]
fn renter_som_mangler_i_regnskapet_fanges() {
    let uten = FIXTURE.replace("| Renter og gebyrer belastet lånet | 52 000 |", "| Renter og gebyrer belastet lånet | 0 |");
    assert_ne!(uten, FIXTURE);
    let s = sjekk(&uten, None).unwrap();
    // Uten rentene blir årets rentekostnad negativ når det påløpte fra i fjor går ut: modellen nekter.
    assert!(s.avvik.iter().any(|a| a.contains("renter_paaloept") || a.contains("Gjeld til kredittinstitusjoner")), "{:?}", s.avvik);
}

#[test]
fn betalinger_som_ikke_er_fordelt_stopper_kontrollen() {
    // De påløpte rentene står som 01.01, så ingen annen hendelse kommer i veien for årsavslutningen.
    let uten: String = FIXTURE.replace("| Påløpte renter 31.12 | 4 500 |", "| Påløpte renter 31.12 | 5 000 |").lines().filter(|l| !l.starts_with("| Renter og gebyrer belastet lånet")).map(|l| format!("{l}\n")).collect();
    assert!(!uten.contains("Renter og gebyrer belastet lånet |") && uten.contains("| Påløpte renter 31.12 | 5 000 |"));
    let s = sjekk(&uten, None).unwrap();
    assert!(s.avvik.iter().any(|a| a.contains("årsavslutningen") && a.contains("ikke fordelt på avdrag og renter")), "{:?}", s.avvik);
}

#[test]
fn det_som_staar_under_laan_i_banken_skal_stemme_med_balansen() {
    let feil = FIXTURE.replace("| **Lån i banken 31.12** | 972 000 |", "| **Lån i banken 31.12** | 970 000 |");
    assert_ne!(feil, FIXTURE);
    let s = sjekk(&feil, None).unwrap();
    assert!(s.avvik.iter().any(|a| a.contains("Lån i banken 31.12")), "{:?}", s.avvik);
}
