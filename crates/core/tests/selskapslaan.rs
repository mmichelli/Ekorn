//! Lån fra et annet selskap, med renter: i modellen, i regnskap.md og i veiviseren.
//! Tallene er syntetiske.

use ekorn_core::modell::{Aapning, Hendelse as H, Tilstand, KRONE};
use ekorn_core::spor::{klassifiser, sjekk};

/// Et holdingselskap som har lånt 1 000 000 kr av et annet selskap til å kjøpe aksjer.
fn aapning() -> Aapning {
    Aapning { bank: 2_000_000, andre: 100_000_000, aksjekapital: 3_000_000, annen_ek: -1_000_000, andre_laan: 100_000_000, ..Default::default() }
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

#[test]
fn aapningsbalansen_med_selskapslaan_gaar_opp() {
    let t = Tilstand::ny(&aapning());
    assert_eq!(t.brutt_invariant(), None);
    assert_eq!(t.saldo[&2290], -100_000_000);
    assert_eq!(t.gjeld(), 100_000_000);
}

#[test]
fn renter_lagt_til_laanet_er_rentekostnad_uten_bank() {
    let t = Tilstand::ny(&aapning());
    let h = H::RenterLagtTilLaan { belop: 2_500_000, konsern: false };
    assert_eq!(h.belop(), None);
    assert_eq!(h.belop_utenfor_bank(), Some(2_500_000));
    let (neste, bilag) = t.utfoer(&h).unwrap();
    assert_eq!(bilag, vec![vec![(8150, 2_500_000), (2290, -2_500_000)]]);
    assert_eq!(neste.bal.bank, t.bal.bank);
    assert_eq!(neste.bal.andre_laan, 102_500_000);
    assert_eq!(neste.res.rente, 2_500_000);
    assert_eq!(neste.brutt_invariant(), None);
}

#[test]
fn innbetaling_nedbetaling_og_betalte_renter() {
    let mut t = Tilstand::ny(&aapning());
    t = steg(&t, H::LaanFraSelskap { belop: 500_000 });
    assert_eq!((t.bal.bank, t.bal.andre_laan), (2_500_000, 100_500_000));
    t = steg(&t, H::NedbetalingSelskapslaan { belop: 300_000 });
    assert_eq!((t.bal.bank, t.bal.andre_laan), (2_200_000, 100_200_000));
    t = steg(&t, H::RenterSelskapslaan { belop: 100_000, konsern: false });
    assert_eq!((t.bal.bank, t.bal.andre_laan, t.res.rente), (2_100_000, 100_200_000, 100_000));
    // Lån og nedbetaling rører verken resultat eller egenkapital.
    let foer = Tilstand::ny(&aapning());
    let etter = steg(&foer, H::LaanFraSelskap { belop: 500_000 });
    assert_eq!((etter.egenkapital(), &etter.res), (foer.egenkapital(), &foer.res));
}

#[test]
fn nedbetaling_kan_ikke_vaere_stoerre_enn_laanet() {
    let t = Tilstand::ny(&aapning());
    assert!(t.utfoer(&H::NedbetalingSelskapslaan { belop: 100_000_001 }).is_none());
    assert!(t.utfoer(&H::NedbetalingSelskapslaan { belop: 100_000_000 }).is_some());
    // Lån fra aksjonær og lån fra selskap er to ting: det ene betaler ikke ned det andre.
    assert!(t.utfoer(&H::NedbetalingLaan { belop: 100 }).is_none());
    for h in [H::LaanFraSelskap { belop: 0 }, H::RenterSelskapslaan { belop: 0, konsern: false }, H::RenterLagtTilLaan { belop: 0, konsern: false }, H::RenterLagtTilLaan { belop: -1, konsern: false }] {
        assert!(t.utfoer(&h).is_none(), "{h:?}");
    }
}

#[test]
fn renter_gir_fradrag_og_underskuddet_fremfoeres() {
    let mut t = Tilstand::ny(&aapning());
    t = steg(&t, H::Driftskostnad { belop: 60_000 });
    t = steg(&t, H::RenterLagtTilLaan { belop: 2_750_000, konsern: false });
    t = steg(&t, H::Aarsslutt { ubetalt: 0, avsetning: 0 });
    assert_eq!(tall(&t, "rentekostnader"), 2_750_000);
    assert_eq!(tall(&t, "skattepliktig_inntekt_foer_fradrag"), -2_810_000);
    assert_eq!(tall(&t, "skattekostnad"), 0);
    assert_eq!(tall(&t, "aarsresultat"), -2_810_000);
    assert_eq!(tall(&t, "underskudd_til_fremfoering_neste_aar"), 2_810_000);
    assert_eq!(tall(&t, "andre_langsiktige_laan"), 102_750_000);
    assert_eq!(t.eiendeler(), t.egenkapital() + t.gjeld());
}

#[test]
fn netto_rentekostnader_over_terskelen_i_skatteloven_6_41_stopper_aaret() {
    let stort = Aapning { andre: 30_000_000_000, andre_laan: 30_000_000_000, ..aapning() };
    let mut t = Tilstand::ny(&stort);
    t = steg(&t, H::RenterLagtTilLaan { belop: 5_000_000 * KRONE, konsern: false });
    assert!(t.utfoer(&H::Aarsslutt { ubetalt: 0, avsetning: 0 }).is_some(), "5 millioner er ikke over terskelen");
    t = steg(&t, H::RenterLagtTilLaan { belop: 1, konsern: false });
    assert!(t.utfoer(&H::Aarsslutt { ubetalt: 0, avsetning: 0 }).is_none());
    // Renteinntekter trekkes fra: det er netto rentekostnader som teller.
    t = steg(&t, H::Renteinntekt { belop: 1 });
    assert!(t.utfoer(&H::Aarsslutt { ubetalt: 0, avsetning: 0 }).is_some());
}

#[test]
fn klassifisering_av_selskapslaan() {
    let k = |b, klass| klassifiser(b, klass, "x", None).unwrap();
    assert_eq!(k(500_000, "Lån fra selskap (innbetaling)"), H::LaanFraSelskap { belop: 500_000 });
    assert_eq!(k(-500_000, "Lån fra selskap (nedbetaling)"), H::NedbetalingSelskapslaan { belop: 500_000 });
    assert_eq!(k(-100, "Renter på lån fra selskap"), H::RenterSelskapslaan { belop: 100, konsern: false });
    assert!(klassifiser(100, "Renter på lån fra selskap", "x", None).is_err());
}

const FIXTURE: &str = include_str!("../../../tests/fixtures/regnskap/selskapslaan.2025.md");

#[test]
fn regnskap_med_selskapslaan_gaar_gjennom_kontrollen() {
    let s = sjekk(FIXTURE, None).unwrap();
    assert!(s.avvik.is_empty(), "{:?}", s.avvik);
    let renter = &s.spor[s.spor.len() - 2];
    assert_eq!(renter.hendelse, H::RenterLagtTilLaan { belop: 2_500_000, konsern: false });
    assert_eq!(renter.dato, "2025-12-31");
    let b = |k: &str| s.beregnet.iter().find(|(f, _)| *f == k).unwrap().1;
    assert_eq!(b("andre_langsiktige_laan"), 102_500_000);
    assert_eq!(b("rentekostnader"), 2_500_000);
}

#[test]
fn renter_som_mangler_i_regnskapet_fanges() {
    let uten = FIXTURE.replace("| Renter lagt til lånet | 25 000 |", "| Renter lagt til lånet | 0 |");
    let s = sjekk(&uten, None).unwrap();
    assert!(s.avvik.iter().any(|a| a.contains("Andre langsiktige lån")), "{:?}", s.avvik);
}

// --- Veiviseren ---------------------------------------------------------------

use ekorn_core::spor::Selskap;
use ekorn_core::veiviser::{self as v, Grunnlag, Svar, Svarliste};

const SELSKAP: &str = r#"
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
  bankinnskudd: 20000
  annen_egenkapital: -10000
  andre_langsiktige_laan: 1000000
eierposter:
  - selskap: "Fjordheim Teknologi AS"
    org_nummer: "987654321"
    eierandel_prosent: 10
    kostpris: 1000000
laangivere:
  - selskap: "Långiver Eiendom AS"
    org_nummer: "911111128"
"#;

const BANK: &str = "dato,beskrivelse,belop\n2025-03-31,Gebyr nettbank,-300\n2025-06-30,Långiver Eiendom AS,-5000\n";

fn grunnlag() -> Grunnlag {
    Grunnlag { aar: 2025, selskap: Selskap::les(SELSKAP).unwrap(), bank: v::les_bankeksport(BANK, 2025).unwrap(), fjor_md: None, svar: Svarliste::default(), megler: None }
}

/// Svarer på spørsmålene i tur og orden: (begynnelsen av id-en, valget, feltene).
fn svar(g: &mut Grunnlag, svar: &[(&str, &str, &[(&str, &str)])]) -> v::Veiviser {
    for (id, valg, felt) in svar {
        let vv = v::kjor(g).unwrap();
        let s = vv.neste.as_ref().unwrap_or_else(|| panic!("ventet {id}, men veiviseren er ferdig: {:?}", vv.utenfor));
        assert!(s.id.starts_with(id), "ventet {id}, fikk {} ({})", s.id, s.tittel);
        assert!(s.feil.is_none(), "{id}: {:?}", s.feil);
        g.svar.legg_til(Svar::ny(s, valg, felt));
    }
    v::kjor(g).unwrap()
}

const FOER_LINJA: &[(&str, &str, &[(&str, &str)])] = &[("fremfoert", "ingen", &[]), ("fjor", "ingen", &[])];

#[test]
fn en_linje_som_navngir_laangiveren_avgjoeres_ikke_av_ekorn() {
    let mut g = grunnlag();
    let vv = svar(&mut g, FOER_LINJA);
    let s = vv.neste.unwrap();
    assert!(s.gjelder.contains("Långiver Eiendom AS"), "{}", s.gjelder);
    let valg: Vec<&str> = s.valg.iter().map(|v| v.id.as_str()).collect();
    assert!(valg.contains(&"selskapslaan_ned") && valg.contains(&"selskapslaan_rente"), "{valg:?}");
    assert!(s.hjelp.iter().any(|h| h.contains("Långiver Eiendom AS")), "{:?}", s.hjelp);
    // Lånet er 1 000 000 kr: en nedbetaling på 5 000 kr er mulig, og ingenting er valgt på forhånd.
    assert!(s.valg.iter().find(|v| v.id == "selskapslaan_ned").unwrap().sperret.is_none());
}

#[test]
fn aaret_med_renter_betalt_og_renter_lagt_til_laanet() {
    let mut g = grunnlag();
    let mut alle = FOER_LINJA.to_vec();
    alle.extend_from_slice(&[("linje", "selskapslaan_rente", &[][..]), ("kontoer", "nei", &[]), ("utenfor_ekorn", "nei", &[]), ("verdifall", "ja", &[]), ("selskapslaan", "oppgi", &[("renter", "25000"), ("saldo", "1025000")]), ("selskapslaan_vilkaar", "langsiktig", &[]), ("saldo", "oppgi", &[("belop", "14700")]), ("ubetalte", "ingen", &[]), ("utbytte", "ingen", &[])]);
    let vv = svar(&mut g, &alle);
    assert!(vv.neste.is_none() && vv.utenfor.is_none(), "{:?} {:?}", vv.neste.map(|s| s.id), vv.utenfor);
    let md = vv.regnskap_md.expect("regnskap.md");
    let sjekk = sjekk(&md, Some(&g.selskap)).unwrap();
    assert!(sjekk.avvik.is_empty(), "{:?}", sjekk.avvik);
    let r = ekorn_core::spor::rapportert(&ekorn_core::spor::les_regnskap(&md).unwrap());
    let f = |k: &str| r.iter().find(|(n, _)| *n == k).map(|(_, v)| *v);
    assert_eq!(f("rentekostnader"), Some(30_000 * KRONE));
    assert_eq!(f("andre_langsiktige_laan"), Some(1_025_000 * KRONE));
    assert_eq!(f("underskudd_til_fremfoering_neste_aar"), Some(30_300 * KRONE));
    for b in ["selskapslaan", "selskapslaan-avtale"] {
        assert!(vv.bilag.iter().any(|k| k.id == b && k.paakrevd), "mangler bilaget {b}");
    }
}

#[test]
fn saldoen_fra_laangiveren_maa_stemme() {
    let mut g = grunnlag();
    let mut alle = FOER_LINJA.to_vec();
    alle.extend_from_slice(&[("linje", "selskapslaan_rente", &[][..]), ("kontoer", "nei", &[]), ("utenfor_ekorn", "nei", &[]), ("verdifall", "ja", &[])]);
    svar(&mut g, &alle);
    let s = v::kjor(&g).unwrap().neste.unwrap();
    assert_eq!(s.id, "selskapslaan");
    g.svar.legg_til(Svar::ny(&s, "oppgi", &[("renter", "25000"), ("saldo", "1020000")]));
    let s = v::kjor(&g).unwrap().neste.unwrap();
    assert_eq!(s.id, "selskapslaan");
    assert!(s.feil.as_deref().is_some_and(|f| f.contains("stemmer ikke")), "{:?}", s.feil);
}

/// Et lån som er ettergitt, gjort om til aksjer, eller gjort opp mot noe annet enn utbytte
/// eller salgssum selskapet har til gode, står ikke i banken. Det fører ikke Ekorn: svaret
/// stopper året. Motregning mot utbytte eller salgssum til gode føres (tests/motregning.rs).
#[test]
fn oppgjoer_mot_laanet_uten_bank_stopper_aaret() {
    let mut g = grunnlag();
    let mut alle = FOER_LINJA.to_vec();
    alle.extend_from_slice(&[("linje", "selskapslaan_rente", &[][..]), ("kontoer", "nei", &[]), ("utenfor_ekorn", "nei", &[]), ("verdifall", "ja", &[]), ("selskapslaan", "motregning", &[])]);
    let vv = svar(&mut g, &alle);
    assert!(vv.neste.is_none() && vv.regnskap_md.is_none());
    assert!(vv.utenfor.as_deref().is_some_and(|u| u.contains("motregning")), "{:?}", vv.utenfor);
}

/// Penger inn fra långiveren kan være et salg av aksjer til långiveren, betalt over kontoen.
/// Da er det et vanlig salg: Ekorn spør, og tilbyr salget ved siden av et nytt lån.
#[test]
fn penger_inn_fra_laangiveren_kan_vaere_salg_av_aksjer() {
    let bank = "dato,beskrivelse,belop\n2025-05-15,Långiver Eiendom AS kjøp aksjer,1100000\n";
    let mut g = Grunnlag { bank: v::les_bankeksport(bank, 2025).unwrap(), ..grunnlag() };
    let vv = svar(&mut g, FOER_LINJA);
    let s = vv.neste.unwrap();
    assert!(vv.ferdige.iter().all(|f| f.linje.is_none()), "linja er ført uten spørsmål");
    let valg: Vec<&str> = s.valg.iter().filter(|v| v.sperret.is_none()).map(|v| v.id.as_str()).collect();
    assert!(valg.contains(&"salg") && valg.contains(&"selskapslaan_inn"), "{valg:?}");
    let mut alle = vec![("linje", "salg", &[("slag", "andre"), ("kostpris", "1000000")][..])];
    alle.extend_from_slice(&[("kontoer", "nei", &[][..]), ("utenfor_ekorn", "nei", &[]), ("selskapslaan", "oppgi", &[("renter", "0"), ("saldo", "1000000")]), ("selskapslaan_vilkaar", "langsiktig", &[]), ("saldo", "oppgi", &[("belop", "1120000")]), ("ubetalte", "ingen", &[]), ("utbytte", "ingen", &[])]);
    let vv = svar(&mut g, &alle);
    let md = vv.regnskap_md.unwrap_or_else(|| panic!("{:?} {:?}", vv.neste.map(|s| (s.id, s.feil)), vv.utenfor));
    let r = ekorn_core::spor::rapportert(&ekorn_core::spor::les_regnskap(&md).unwrap());
    let f = |k: &str| r.iter().find(|(n, _)| *n == k).map(|(_, v)| *v);
    assert_eq!(f("gevinst_ved_realisasjon_av_aksjer"), Some(100_000 * KRONE));
    assert_eq!(f("andre_langsiktige_laan"), Some(1_000_000 * KRONE));
    assert_eq!(f("andre_aksjer"), Some(0));
}
