//! Utsatt skattefordel av underskudd til fremføring, når selskapet har den i balansen: i
//! modellen, i regnskap.md og i veiviseren. Tallene er syntetiske.

use ekorn_core::modell::{Aapning, Hendelse as H, Tilstand};

/// Et holdingselskap med 200 000 kr i underskudd til fremføring. Den forrige regnskapsføreren
/// har balanseført skattefordelen av det: 22 % av 200 000 kr er 44 000 kr.
fn aapning() -> Aapning {
    Aapning { bank: 10_000_000, skattefordel: 4_400_000, aksjekapital: 3_000_000, annen_ek: 11_400_000, fremfoert: 20_000_000, ..Default::default() }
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
fn aapningsbalansen_med_utsatt_skattefordel_gaar_opp() {
    let t = Tilstand::ny(&aapning());
    assert_eq!(t.brutt_invariant(), None);
    assert_eq!((t.saldo[&1070], t.saldo[&8320]), (4_400_000, 0));
    assert_eq!(t.eiendeler(), 14_400_000);
    assert_eq!(t.eiendeler(), t.egenkapital() + t.gjeld());
}

/// Et år med underskudd øker underskuddet til fremføring, og skattefordelen følger med.
/// Økningen er en negativ skattekostnad. Skattepliktig inntekt er den samme som uten.
#[test]
fn et_underskudd_oeker_skattefordelen_og_gir_negativ_skattekostnad() {
    let mut t = Tilstand::ny(&aapning());
    t = steg(&t, H::Driftskostnad { belop: 1_000_000 });
    let h = H::UtsattSkattefordel { belop: 4_620_000 };
    assert_eq!((h.belop(), h.belop_utenfor_bank()), (None, Some(4_620_000)));
    let (neste, bilag) = t.utfoer(&h).unwrap();
    assert_eq!(bilag, vec![vec![(8320, -220_000), (1070, 220_000)]]);
    assert_eq!((neste.bal.skattefordel, neste.res.utsatt, neste.bal.bank), (4_620_000, -220_000, t.bal.bank));
    assert_eq!(neste.brutt_invariant(), None);
    assert_eq!(neste.eiendeler(), neste.egenkapital() + neste.gjeld());
    let slutt = steg(&neste, SLUTT);
    assert_eq!(tall(&slutt, "utsatt_skattefordel"), 4_620_000);
    assert_eq!((tall(&slutt, "skattekostnad"), tall(&slutt, "endring_utsatt_skatt")), (-220_000, -220_000));
    assert_eq!(tall(&slutt, "aarsresultat"), -780_000);
    assert_eq!((tall(&slutt, "skattepliktig_inntekt_foer_fradrag"), tall(&slutt, "underskudd_til_fremfoering_neste_aar"), tall(&slutt, "betalbar_skatt")), (-1_000_000, 21_000_000, 0));
    assert_eq!(tall(&slutt, "annen_egenkapital"), 11_400_000 - 780_000);
    assert_eq!(tall(&slutt, "sum_eiendeler"), tall(&slutt, "sum_egenkapital_og_gjeld"));
}

/// Skattefordelen er aldri større enn 22 % av underskuddet til fremføring etter året: det
/// er det eneste grunnlaget modellen har for den.
#[test]
fn skattefordelen_er_aldri_stoerre_enn_skatten_av_underskuddet() {
    let mut t = Tilstand::ny(&aapning());
    t = steg(&t, H::Driftskostnad { belop: 1_000_000 });
    let for_mye = t.utfoer(&H::UtsattSkattefordel { belop: 4_620_001 }).unwrap().0;
    assert!(for_mye.utfoer(&SLUTT).is_none());
    assert!(steg(&t, H::UtsattSkattefordel { belop: 4_620_000 }).utfoer(&SLUTT).is_some());
    // Uten endring står 44 000 kr mot 22 % av 210 000 kr, og året kan avsluttes.
    assert!(t.utfoer(&SLUTT).is_some());
    assert!(t.utfoer(&H::UtsattSkattefordel { belop: -1 }).is_none());
    // Samme beløp som før er ingen endring.
    assert!(t.utfoer(&H::UtsattSkattefordel { belop: 4_400_000 }).is_none());
}

/// Et år med overskudd bruker av underskuddet. Da må skattefordelen ned før året avsluttes,
/// og nedgangen er skattekostnad uten at noe skal betales.
#[test]
fn et_overskudd_bruker_av_underskuddet_og_skattefordelen_gaar_ned() {
    let mut t = Tilstand::ny(&aapning());
    t = steg(&t, H::Renteinntekt { belop: 5_000_000 });
    // 44 000 kr er mer enn 22 % av de 150 000 kr som står igjen.
    assert!(t.utfoer(&SLUTT).is_none());
    t = steg(&t, H::UtsattSkattefordel { belop: 3_300_000 });
    assert_eq!(t.res.utsatt, 1_100_000);
    let slutt = steg(&t, SLUTT);
    assert_eq!((tall(&slutt, "skattekostnad"), tall(&slutt, "endring_utsatt_skatt"), tall(&slutt, "betalbar_skatt")), (1_100_000, 1_100_000, 0));
    assert_eq!((tall(&slutt, "anvendt_fremfoert_underskudd"), tall(&slutt, "underskudd_til_fremfoering_neste_aar")), (5_000_000, 15_000_000));
    assert_eq!(tall(&slutt, "aarsresultat"), 3_900_000);
    assert_eq!(tall(&slutt, "utsatt_skattefordel"), 3_300_000);
}

/// Er overskuddet større enn underskuddet, er hele skattefordelen brukt, og resten av
/// inntekten gir betalbar skatt. Skattekostnaden er summen av de to.
#[test]
fn et_overskudd_stoerre_enn_underskuddet_gir_baade_betalbar_og_utsatt_skatt() {
    let mut t = Tilstand::ny(&aapning());
    t = steg(&t, H::Renteinntekt { belop: 30_000_000 });
    assert!(t.utfoer(&H::UtsattSkattefordel { belop: 1 }).unwrap().0.utfoer(&SLUTT).is_none());
    t = steg(&t, H::UtsattSkattefordel { belop: 0 });
    let slutt = steg(&t, SLUTT);
    assert_eq!((tall(&slutt, "betalbar_skatt"), tall(&slutt, "endring_utsatt_skatt"), tall(&slutt, "skattekostnad")), (2_200_000, 4_400_000, 6_600_000));
    assert_eq!((tall(&slutt, "utsatt_skattefordel"), tall(&slutt, "underskudd_til_fremfoering_neste_aar")), (0, 0));
    assert_eq!(tall(&slutt, "aarsresultat"), 30_000_000 - 6_600_000);
    assert_eq!(tall(&slutt, "sum_eiendeler"), tall(&slutt, "sum_egenkapital_og_gjeld"));
}

/// Selskapet kan slutte å balanseføre skattefordelen. Hele beløpet går da ut som
/// skattekostnad (regnskapsloven § 4-3 tredje ledd), og underskuddet til fremføring står som før.
#[test]
fn skattefordelen_kan_foeres_ut_og_underskuddet_staar() {
    let mut t = Tilstand::ny(&aapning());
    t = steg(&t, H::Driftskostnad { belop: 1_000_000 });
    let (neste, bilag) = t.utfoer(&H::UtsattSkattefordel { belop: 0 }).unwrap();
    assert_eq!(bilag, vec![vec![(8320, 4_400_000), (1070, -4_400_000)]]);
    let slutt = steg(&neste, SLUTT);
    assert_eq!((tall(&slutt, "utsatt_skattefordel"), tall(&slutt, "skattekostnad"), tall(&slutt, "betalbar_skatt")), (0, 4_400_000, 0));
    assert_eq!(tall(&slutt, "aarsresultat"), -5_400_000);
    assert_eq!(tall(&slutt, "underskudd_til_fremfoering_neste_aar"), 21_000_000);
    // Året etter står det ingen skattefordel, og et nytt underskudd gir ingen.
    let neste_aar = steg(&steg(&slutt, H::Driftskostnad { belop: 500_000 }), SLUTT);
    assert_eq!((tall(&neste_aar, "utsatt_skattefordel"), tall(&neste_aar, "skattekostnad"), tall(&neste_aar, "endring_utsatt_skatt")), (0, 0, 0));
}

/// Skattefordelen er en eiendel som de andre, og teller med i det selskapet kan dele ut
/// (aksjeloven § 8-1). Føres den ut, er det mindre å dele ut.
#[test]
fn utbytte_dekkes_av_egenkapitalen_slik_den_staar_etter_endringen() {
    let t = Tilstand::ny(&aapning());
    // Fri egenkapital er 114 000 kr. Med skattefordelen ført ut står 70 000 kr igjen.
    assert!(t.utfoer(&H::Aarsslutt { ubetalt: 0, avsetning: 11_400_000 }).is_some());
    let uten = steg(&t, H::UtsattSkattefordel { belop: 0 });
    assert!(uten.utfoer(&H::Aarsslutt { ubetalt: 0, avsetning: 7_000_001 }).is_none());
    assert!(uten.utfoer(&H::Aarsslutt { ubetalt: 0, avsetning: 7_000_000 }).is_some());
}

/// Endringen i skattefordelen rører ikke skattepliktig inntekt eller årets betalbare skatt.
#[test]
fn endringen_er_en_permanent_forskjell() {
    let mut med = Tilstand::ny(&aapning());
    let mut uten = Tilstand::ny(&Aapning { skattefordel: 0, annen_ek: 7_000_000, ..aapning() });
    for h in [H::Renteinntekt { belop: 2_500_000 }, H::Driftskostnad { belop: 700_000 }] {
        med = steg(&med, h.clone());
        uten = steg(&uten, h);
    }
    med = steg(&med, H::UtsattSkattefordel { belop: 4_004_000 });
    let (med, uten) = (steg(&med, SLUTT), steg(&uten, SLUTT));
    for felt in ["skattepliktig_inntekt_foer_fradrag", "anvendt_fremfoert_underskudd", "underskudd_til_fremfoering_neste_aar", "betalbar_skatt", "bankinnskudd"] {
        assert_eq!(tall(&med, felt), tall(&uten, felt), "{felt}");
    }
    assert_eq!(tall(&med, "skattekostnad") - tall(&uten, "skattekostnad"), 396_000);
}

// --- Veiviseren ------------------------------------------------------------------

use ekorn_core::modell::KRONE;
use ekorn_core::spor::{les_regnskap, rapportert, sjekk, Selskap};
use ekorn_core::veiviser::{self as v, Grunnlag, Svar, Svarliste};

/// Selskapet eier aksjer for 1 000 000 kr og har 200 000 kr i banken. Den forrige
/// regnskapsføreren har balanseført 44 000 kr i utsatt skattefordel.
fn selskap(skattefordel: &str) -> String {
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
{skattefordel}
eierposter:
  - selskap: "Fjordheim Teknologi AS"
    org_nummer: "987654321"
    eierandel_prosent: 10
    kostpris: 1000000
"#
    )
}

const MED_FORDEL: &str = "  utsatt_skattefordel: 44000\n  annen_egenkapital: 1214000";
const BANK_2025: &str = "dato,beskrivelse,belop\n2025-03-31,Gebyr nettbank,-300\n";
const BANK_2026: &str = "dato,beskrivelse,belop\n2026-01-20,Regnskapsbyrået AS,-9700\n2026-12-31,Kreditrenter,60000\n";

fn grunnlag(aar: i32, aapning: &str, bank: &str, fjor_md: Option<String>) -> Grunnlag {
    Grunnlag { aar, selskap: Selskap::les(&selskap(aapning)).unwrap(), bank: v::les_bankeksport(bank, aar).unwrap(), fjor_md, svar: Svarliste::default(), megler: None }
}

/// Det eieren svarer om året: underskuddet fra før, saldoen i banken, en regning som ikke var
/// betalt 31.12, og hva som skal skje med skattefordelen.
struct Aaret<'a> {
    fremfoert: &'a str,
    saldo: &'a str,
    ubetalt: Option<&'a str>,
    skattefordel: &'a str,
}

const AARET_2025: Aaret = Aaret { fremfoert: "200000", saldo: "199700", ubetalt: Some("9700"), skattefordel: "folg" };
const AARET_2026: Aaret = Aaret { fremfoert: "", saldo: "250000", ubetalt: None, skattefordel: "folg" };

/// Svarer på spørsmålene som de kommer, til veiviseren er ferdig, stopper eller spør om igjen
/// med en feil. Spørsmålene som er stilt, kommer med.
fn foer(g: &mut Grunnlag, aaret: &Aaret) -> (v::Veiviser, Vec<v::Spoersmaal>) {
    let (mut stilt, mut lagt_til) = (Vec::new(), false);
    loop {
        let vv = v::kjor(g).unwrap();
        let Some(s) = vv.neste.clone().filter(|s| s.feil.is_none()) else { return (vv, stilt) };
        let har = |id: &str| s.valg.iter().any(|v| v.id == id);
        let (valg, felt): (&str, Vec<(&str, &str)>) = match s.id.as_str() {
            "fremfoert" if aaret.fremfoert == "0" => ("ingen", vec![]),
            "fremfoert" => ("oppgi", vec![("belop", aaret.fremfoert)]),
            "fjor" => ("ingen", vec![]),
            id if id.starts_with("linje") => (if har("leverandor") { "leverandor" } else if har("rente_inn") { "rente_inn" } else { "kostnad" }, vec![]),
            "kontoer" | "utenfor_ekorn" => ("nei", vec![]),
            "verdifall" => ("ja", vec![]),
            "saldo" => ("oppgi", vec![("belop", aaret.saldo)]),
            "ubetalte" => match aaret.ubetalt {
                Some(belop) if !lagt_til => {
                    lagt_til = true;
                    ("legg_til", vec![("leverandoer", "Regnskapsbyrået AS"), ("fakturadato", "15.12.2025"), ("belop", belop)])
                }
                Some(_) => ("ferdig", vec![]),
                None => ("ingen", vec![]),
            },
            "skattefordel" => (aaret.skattefordel, vec![]),
            "utbytte" => ("ingen", vec![]),
            annet => panic!("uventet spørsmål {annet}: {}", s.tittel),
        };
        g.svar.legg_til(Svar::ny(&s, valg, &felt));
        stilt.push(s);
    }
}

fn ferdig(g: &mut Grunnlag, aaret: &Aaret) -> (String, Vec<v::Spoersmaal>) {
    let (vv, stilt) = foer(g, aaret);
    assert!(vv.neste.is_none() && vv.utenfor.is_none(), "{:?} {:?}", vv.neste.as_ref().map(|s| (&s.id, &s.feil)), vv.utenfor);
    let md = vv.regnskap_md.expect("regnskap.md");
    let kontroll = sjekk(&md, Some(&g.selskap)).unwrap();
    assert!(kontroll.avvik.is_empty(), "{:?}", kontroll.avvik);
    (md, stilt)
}

fn tallene(md: &str) -> impl Fn(&str) -> Option<i64> {
    let r = rapportert(&les_regnskap(md).unwrap());
    move |k: &str| r.iter().find(|(n, _)| *n == k).map(|(_, v)| *v)
}

fn spoersmaalet(stilt: &[v::Spoersmaal]) -> &v::Spoersmaal {
    stilt.iter().find(|s| s.id == "skattefordel").expect("spørsmålet om utsatt skattefordel")
}

/// Regnskapet er også fixturet Python-utgaven av kontrollen kjører gjennom TLC.
fn fixtur(navn: &str, md: &str) {
    let fil = format!("{}/../../tests/fixtures/regnskap/{navn}", env!("CARGO_MANIFEST_DIR"));
    if std::env::var("EKORN_SKRIV_FIXTUR").is_ok() {
        std::fs::write(&fil, md).unwrap();
    }
    assert!(std::fs::read_to_string(&fil).is_ok_and(|f| f == md), "tests/fixtures/regnskap/{navn} er ikke lenger det veiviseren skriver. Skriv det på nytt med EKORN_SKRIV_FIXTUR=1.");
}

/// Et år med underskudd: 300 kr i gebyr og en ubetalt regning på 9 700 kr. Underskuddet til
/// fremføring går fra 200 000 til 210 000 kr, og skattefordelen følger med til 46 200 kr.
#[test]
fn skattefordelen_foelger_underskuddet_naar_eieren_beholder_den() {
    let mut g = grunnlag(2025, MED_FORDEL, BANK_2025, None);
    let (md, stilt) = ferdig(&mut g, &AARET_2025);
    let s = spoersmaalet(&stilt);
    assert!(s.tekst.contains("44 000"), "{}", s.tekst);
    assert_eq!(s.valg.iter().map(|v| v.id.as_str()).collect::<Vec<_>>(), ["folg", "uendret", "ut", "annet"]);
    assert!(s.hjelp.iter().any(|h| h.contains("210 000") && h.contains("46 200")), "{:?}", s.hjelp);
    // Spørsmålet kommer etter de ubetalte regningene, som endrer underskuddet, og før utbyttet.
    let rekkefoelge: Vec<&str> = stilt.iter().map(|s| s.id.as_str()).filter(|id| ["ubetalte", "skattefordel", "utbytte"].contains(id)).collect();
    assert_eq!(rekkefoelge, ["ubetalte", "ubetalte", "skattefordel", "utbytte"]);
    let f = tallene(&md);
    assert_eq!(f("utsatt_skattefordel"), Some(46_200 * KRONE));
    assert_eq!((f("skattekostnad"), f("endring_utsatt_skatt")), (Some(-2_200 * KRONE), Some(-2_200 * KRONE)));
    assert_eq!(f("aarsresultat"), Some(-7_800 * KRONE));
    assert_eq!((f("underskudd_til_fremfoering_neste_aar"), f("betalbar_skatt")), (Some(210_000 * KRONE), Some(0)));
    assert_eq!(f("sum_eiendeler"), Some(1_245_900 * KRONE));
    assert_eq!(f("sum_eiendeler"), f("sum_egenkapital_og_gjeld"));
    let noter = md.split("## Noter").nth(1).expect("notene");
    assert!(noter.contains("Utsatt skattefordel") && noter.contains("46 200") && !noter.contains("utsatt skattefordel er ikke regnskapsført"), "{noter}");
    fixtur("skattefordel.2025.md", &md);
}

/// Året etter gir renter 60 000 kr i skattepliktig inntekt. Den dekkes av underskuddet, så
/// ingenting skal betales, men skattefordelen går ned med 22 % av det som er brukt.
#[test]
fn et_overskudd_aaret_etter_bruker_av_skattefordelen() {
    let mut g = grunnlag(2025, MED_FORDEL, BANK_2025, None);
    let (md_2025, _) = ferdig(&mut g, &AARET_2025);
    let mut g = grunnlag(2026, MED_FORDEL, BANK_2026, Some(md_2025));
    let (md, stilt) = ferdig(&mut g, &AARET_2026);
    let s = spoersmaalet(&stilt);
    assert!(s.tekst.contains("46 200"), "{}", s.tekst);
    // Skattefordelen kan ikke stå uendret: 22 % av det som er igjen av underskuddet, er mindre.
    assert_eq!(s.valg.iter().map(|v| v.id.as_str()).collect::<Vec<_>>(), ["folg", "ut", "annet"]);
    assert!(s.hjelp.iter().any(|h| h.contains("ikke stå med mer enn 33 000")), "{:?}", s.hjelp);
    let f = tallene(&md);
    assert_eq!((f("utsatt_skattefordel"), f("endring_utsatt_skatt")), (Some(33_000 * KRONE), Some(13_200 * KRONE)));
    assert_eq!((f("skattekostnad"), f("betalbar_skatt")), (Some(13_200 * KRONE), Some(0)));
    assert_eq!(f("anvendt_fremfoert_underskudd"), Some(60_000 * KRONE));
    assert_eq!(f("underskudd_til_fremfoering_neste_aar"), Some(150_000 * KRONE));
    assert_eq!(f("aarsresultat"), Some(46_800 * KRONE));
    assert_eq!(f("sum_eiendeler"), f("sum_egenkapital_og_gjeld"));
    fixtur("skattefordel.2026.md", &md);
}

/// Uten å øke den: skattefordelen står med det samme, og året har ingen skattekostnad.
#[test]
fn skattefordelen_kan_staa_uendret() {
    let mut g = grunnlag(2025, MED_FORDEL, BANK_2025, None);
    let (md, _) = ferdig(&mut g, &Aaret { skattefordel: "uendret", ..AARET_2025 });
    let f = tallene(&md);
    assert_eq!((f("utsatt_skattefordel"), f("skattekostnad"), f("endring_utsatt_skatt")), (Some(44_000 * KRONE), Some(0), None));
    assert_eq!(f("aarsresultat"), Some(-10_000 * KRONE));
}

/// Føres den ut, er hele beløpet skattekostnad i år. Året etter er det ingenting å spørre om,
/// og underskuddet står som før.
#[test]
fn skattefordelen_kan_foeres_ut_og_spoersmaalet_kommer_ikke_igjen() {
    let mut g = grunnlag(2025, MED_FORDEL, BANK_2025, None);
    let (md_2025, _) = ferdig(&mut g, &Aaret { skattefordel: "ut", ..AARET_2025 });
    let f = tallene(&md_2025);
    assert_eq!((f("utsatt_skattefordel"), f("skattekostnad"), f("endring_utsatt_skatt")), (Some(0), Some(44_000 * KRONE), Some(44_000 * KRONE)));
    assert_eq!(f("aarsresultat"), Some(-54_000 * KRONE));
    assert_eq!(f("underskudd_til_fremfoering_neste_aar"), Some(210_000 * KRONE));
    assert!(md_2025.split("## Noter").nth(1).is_some_and(|n| n.contains("ført ut av balansen")));
    let mut g = grunnlag(2026, MED_FORDEL, BANK_2026, Some(md_2025));
    let (md, stilt) = ferdig(&mut g, &AARET_2026);
    assert!(stilt.iter().all(|s| s.id != "skattefordel"));
    let f = tallene(&md);
    // Linjen står ikke lenger i balansen: skattefordelen er null både i år og i fjor.
    assert_eq!((f("utsatt_skattefordel"), f("skattekostnad"), f("underskudd_til_fremfoering_neste_aar")), (None, Some(0), Some(150_000 * KRONE)));
    assert!(!md.contains("Utsatt skattefordel"));
}

/// En skattefordel som kommer av andre forskjeller enn underskudd, fører ikke Ekorn.
#[test]
fn en_skattefordel_av_noe_annet_stopper_aaret() {
    let mut g = grunnlag(2025, MED_FORDEL, BANK_2025, None);
    let (vv, _) = foer(&mut g, &Aaret { skattefordel: "annet", ..AARET_2025 });
    assert!(vv.regnskap_md.is_none());
    assert!(vv.utenfor.as_ref().is_some_and(|u| u.contains("underskudd til fremføring")), "{:?}", vv.utenfor);
}

/// Skattefordelen i åpningsbalansen skal komme av underskuddet eieren oppgir: uten underskudd,
/// eller med et for lite, spørres det om igjen.
#[test]
fn skattefordelen_i_aapningsbalansen_krever_underskuddet_den_kommer_av() {
    for fremfoert in ["0", "150000"] {
        let mut g = grunnlag(2025, MED_FORDEL, BANK_2025, None);
        let (vv, _) = foer(&mut g, &Aaret { fremfoert, ..AARET_2025 });
        let s = vv.neste.expect("spørsmålet om underskuddet, om igjen");
        assert_eq!(s.id, "fremfoert");
        assert!(s.feil.as_ref().is_some_and(|f| f.contains("44 000") && f.contains("22 %")), "{:?}", s.feil);
    }
    // 22 % av 200 000 kr er nøyaktig 44 000 kr: det går.
    let mut g = grunnlag(2025, MED_FORDEL, BANK_2025, None);
    assert!(foer(&mut g, &AARET_2025).0.regnskap_md.is_some());
}

/// Uten skattefordel i åpningsbalansen er alt som før: ingen linje, ikke noe avsnitt, ikke noe
/// spørsmål.
#[test]
fn uten_skattefordel_er_regnskapet_som_foer() {
    let mut g = grunnlag(2025, "  annen_egenkapital: 1170000", BANK_2025, None);
    let (md, stilt) = ferdig(&mut g, &AARET_2025);
    assert!(stilt.iter().all(|s| s.id != "skattefordel"));
    assert!(!md.contains("Utsatt skattefordel") && md.contains("Utsatt skatt og utsatt skattefordel er ikke regnskapsført"), "{md}");
}

// --- Kontrollen av regnskap.md -------------------------------------------------

const FIXTURE: &str = include_str!("../../../tests/fixtures/regnskap/skattefordel.2025.md");

#[test]
fn regnskap_med_utsatt_skattefordel_gaar_gjennom_kontrollen() {
    let s = sjekk(FIXTURE, None).unwrap();
    assert!(s.avvik.is_empty(), "{:?}", s.avvik);
    assert!(s.spor.iter().any(|p| p.hendelse == H::UtsattSkattefordel { belop: 4_620_000 }));
}

#[test]
fn en_skattefordel_stoerre_enn_underskuddet_gir_stopper_kontrollen() {
    let for_mye = FIXTURE.replace("| **Utsatt skattefordel 31.12** | 46 200 |", "| **Utsatt skattefordel 31.12** | 50 000 |");
    assert_ne!(for_mye, FIXTURE);
    let s = sjekk(&for_mye, None).unwrap();
    assert!(s.avvik.iter().any(|a| a.contains("årsavslutningen") && a.contains("22 % av underskuddet")), "{:?}", s.avvik);
}

#[test]
fn det_som_staar_under_utsatt_skattefordel_skal_stemme_med_balansen() {
    let feil = FIXTURE.replace("| Utsatt skattefordel | 46 200 | 44 000 |", "| Utsatt skattefordel | 46 000 | 44 000 |");
    assert_ne!(feil, FIXTURE);
    let s = sjekk(&feil, None).unwrap();
    assert!(s.avvik.iter().any(|a| a.contains("«Utsatt skattefordel 31.12»")), "{:?}", s.avvik);
}

#[test]
fn en_endring_som_ikke_er_i_skattekostnaden_fanges() {
    let uten: String = FIXTURE.lines().filter(|l| !l.starts_with("| Endring i utsatt skattefordel")).map(|l| format!("{l}\n")).collect();
    assert_ne!(uten, FIXTURE);
    let s = sjekk(&uten, None).unwrap();
    assert!(s.avvik.iter().any(|a| a.contains("«Beregnet skatt»")), "{:?}", s.avvik);
}
