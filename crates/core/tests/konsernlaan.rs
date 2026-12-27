//! Lån fra et selskap i samme konsern, normalt et datterselskap. Rentene er «rentekostnad til
//! foretak i samme konsern», som har sin egen linje i resultatet (regnskapsloven § 6-1), og
//! gjelden har egne koder hos Skatteetaten. Notene sier hvor mye av gjelden som gjelder foretak
//! i samme konsern og tilknyttet selskap (regnskapsloven § 7-36 femte ledd). Tallene er
//! syntetiske.

use ekorn_core::dokumenter::{self as d, ConfigInn};
use ekorn_core::modell::{Aapning, Hendelse as H, Tilstand, KRONE};
use ekorn_core::spor::{self, klassifiser, Selskap};
use ekorn_core::veiviser::{self as v, Grunnlag, Svar, Svarliste, Veiviser};

mod brreg_skjema;
mod innsending_felles;

use innsending_felles::{kontroller, post, sum, underskjema};

fn aapning() -> Aapning {
    Aapning { bank: 2_000_000, datter: 100_000_000, aksjekapital: 3_000_000, annen_ek: -1_000_000, andre_laan: 100_000_000, ..Default::default() }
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
fn modellen_foerer_renter_til_et_konsernselskap_paa_egen_konto() {
    let t = Tilstand::ny(&aapning());
    let (betalt, bilag) = t.utfoer(&H::RenterSelskapslaan { belop: 100_000, konsern: true }).unwrap();
    assert_eq!(bilag, vec![vec![(8130, 100_000), (1920, -100_000)]]);
    assert_eq!((betalt.res.rente_til_konsern, betalt.res.rente, betalt.bal.bank), (100_000, 0, 1_900_000));
    let (lagt_til, bilag) = betalt.utfoer(&H::RenterLagtTilLaan { belop: 2_500_000, konsern: true }).unwrap();
    assert_eq!(bilag, vec![vec![(8130, 2_500_000), (2290, -2_500_000)]]);
    assert_eq!((lagt_til.res.rente_til_konsern, lagt_til.res.rente, lagt_til.bal.andre_laan), (2_600_000, 0, 102_500_000));
    assert_eq!(lagt_til.brutt_invariant(), None);
    // Til et selskap utenfor konsernet: som før.
    let (annet, bilag) = t.utfoer(&H::RenterSelskapslaan { belop: 100_000, konsern: false }).unwrap();
    assert_eq!(bilag, vec![vec![(8150, 100_000), (1920, -100_000)]]);
    assert_eq!((annet.res.rente_til_konsern, annet.res.rente), (0, 100_000));
}

/// Rentene gir samme fradrag hvem långiveren enn er: bare linjen er en annen.
#[test]
fn renter_til_konsernselskap_gir_samme_resultat_og_skatt() {
    let aaret = |konsern: bool| {
        let mut t = Tilstand::ny(&aapning());
        t = steg(&t, H::Driftskostnad { belop: 60_000 });
        t = steg(&t, H::Renteinntekt { belop: 40_050 });
        t = steg(&t, H::RenterSelskapslaan { belop: 10_049, konsern });
        t = steg(&t, H::RenterLagtTilLaan { belop: 2_750_000, konsern });
        steg(&t, H::Aarsslutt { ubetalt: 0, avsetning: 0 })
    };
    let (med, uten) = (aaret(true), aaret(false));
    assert_eq!((tall(&med, "rentekostnad_til_foretak_i_samme_konsern"), tall(&med, "rentekostnader")), (2_760_049, 0));
    assert_eq!((tall(&uten, "rentekostnad_til_foretak_i_samme_konsern"), tall(&uten, "rentekostnader")), (0, 2_760_049));
    for felt in ["aarsresultat", "skattepliktig_inntekt_foer_fradrag", "skattekostnad", "underskudd_til_fremfoering_neste_aar", "andre_langsiktige_laan", "annen_egenkapital"] {
        assert_eq!(tall(&med, felt), tall(&uten, felt), "{felt}");
    }
    assert_eq!(med.eiendeler(), med.egenkapital() + med.gjeld());
    // Fjorårets tall følger med til neste år.
    assert_eq!(med.fjor.rente_til_konsern, 2_760_049);
}

#[test]
fn renter_til_konsernselskap_teller_mot_terskelen_i_skatteloven_6_41() {
    let stort = Aapning { datter: 30_000_000_000, andre_laan: 30_000_000_000, ..aapning() };
    let mut t = Tilstand::ny(&stort);
    t = steg(&t, H::RenterLagtTilLaan { belop: 5_000_000 * KRONE, konsern: true });
    assert!(t.utfoer(&H::Aarsslutt { ubetalt: 0, avsetning: 0 }).is_some(), "5 millioner er ikke over terskelen");
    t = steg(&t, H::Debetrente { belop: 1 });
    assert!(t.utfoer(&H::Aarsslutt { ubetalt: 0, avsetning: 0 }).is_none());
}

#[test]
fn loggen_sier_om_rentene_gikk_til_et_konsernselskap() {
    let k = |b, klass| klassifiser(b, klass, "x", None).unwrap();
    assert_eq!(k(-100, "Renter på lån fra selskap i samme konsern"), H::RenterSelskapslaan { belop: 100, konsern: true });
    assert_eq!(k(-100, "Renter på lån fra selskap"), H::RenterSelskapslaan { belop: 100, konsern: false });
}

/// Eier hele Datter Drift AS, og har lånt 1 000 000 kr av det.
const KONSERN: &str = r#"
selskap:
  navn: "Eksempel Holding AS"
  org_nummer: "123456789"
  daglig_leder: "Kari Nordmann"
  styreleder: "Kari Nordmann"
  forretningsadresse: "Eksempelgata 1, 0001 Oslo"
  kontakt_epost: "kari@example.no"
  stiftelsesaar: 2022
  stiftelsesdato: "2022-03-14"
  aksjekapital: 30000
aksjonaerer:
  - navn: "Kari Nordmann"
    fodselsnummer: "24847799354"
    antall_aksjer: 1000
    aksjeklasse: "ordinære"
    innbetalt_kapital_per_aksje: 30
aapningsbalanse:
  bankinnskudd: 20000
  annen_egenkapital: -10000
  andre_langsiktige_laan: 1000000
eierposter:
  - selskap: "Datter Drift AS"
    org_nummer: "911111128"
    eierandel_prosent: 100
    kostpris: 1000000
laangivere:
  - selskap: "Datter Drift AS"
    org_nummer: "911111128"
"#;

type Felt<'a> = &'a [(&'a str, &'a str)];
type Svarene<'a> = &'a [(&'a str, &'a str, Felt<'a>)];

fn foer(aar: i32, selskap: &str, linjer: &[(&str, &str, i64)], fjor: Option<&str>, svar: Svarene) -> Veiviser {
    let bank = linjer.iter().fold("dato,beskrivelse,belop\n".to_string(), |b, (dato, tekst, belop)| b + &format!("{aar}-{dato},{tekst},{belop}\n"));
    let mut g = Grunnlag { aar, selskap: Selskap::les(selskap).unwrap(), bank: v::les_bankeksport(&bank, aar).unwrap(), fjor_md: fjor.map(str::to_string), svar: Svarliste::default(), megler: None };
    for _ in 0..60 {
        let vv = v::kjor(&g).unwrap();
        let Some(s) = vv.neste.clone() else { return vv };
        assert!(s.feil.is_none(), "{}: {:?}", s.id, s.feil);
        let mitt = svar.iter().find(|(id, _, _)| s.id == *id || s.gjelder.contains(id));
        let (valg, felt): (&str, Vec<(&str, &str)>) = match (mitt, s.id.as_str()) {
            (Some((_, valg, felt)), _) => (valg, felt.to_vec()),
            (None, "fremfoert" | "fjor" | "ubetalte" | "utbytte") => ("ingen", vec![]),
            (None, "fremfoert_kontroll") => ("stemmer", vec![]),
            (None, "kontoer" | "utenfor_ekorn" | "skattefordel") => ("nei", vec![]),
            (None, "verdifall") => ("ja", vec![]),
            (None, "utbytte_aapning") => ("foer", vec![]),
            (None, _) => panic!("ubesvart: {} {}", s.id, s.tekst),
        };
        g.svar.legg_til(Svar::ny(&s, valg, &felt));
    }
    panic!("veiviseren ble ikke ferdig");
}

fn md(vv: &Veiviser) -> &str {
    vv.regnskap_md.as_deref().unwrap_or_else(|| panic!("ikke ferdig: {:?}", vv.utenfor))
}

/// Raden som begynner med `navn`, i år, i kroner.
fn rad(md: &str, navn: &str) -> Option<i64> {
    let linje = md.lines().find(|l| l.starts_with(&format!("| {navn} |")))?;
    linje.split('|').nth(2).map(|c| c.replace([' ', '\u{a0}'], "").replace('−', "-").parse().unwrap())
}

fn kontrollert(md: &str, selskap: &str) -> spor::Sjekk {
    let s = Selskap::les(selskap).unwrap();
    let sjekk = spor::sjekk(md, Some(&s)).unwrap();
    assert!(sjekk.avvik.is_empty(), "{:?}", sjekk.avvik);
    sjekk
}

/// (kategori, kode) for kontoen i SAF-T-fila.
fn saft_konto(md: &str, selskap: &str, konto: &str) -> (String, String) {
    let s = Selskap::les(selskap).unwrap();
    let xml = ekorn_core::saft::bygg(&spor::sjekk(md, Some(&s)).unwrap(), &s, "1.30", "2026-01-15").unwrap();
    let i = xml.find(&format!("<AccountID>{konto}</AccountID>")).unwrap_or_else(|| panic!("konto {konto}"));
    let blokk = &xml[i..i + xml[i..].find("</Account>").unwrap()];
    let hent = |tag: &str| blokk.split(&format!("<{tag}>")).nth(1).unwrap().split('<').next().unwrap().to_string();
    (hent("GroupingCategory"), hent("GroupingCode"))
}

/// Regnskapet er også fixturet Python-utgaven av kontrollen kjører gjennom TLC.
fn fixtur(navn: &str, md: &str) {
    let fil = format!("{}/../../tests/fixtures/regnskap/{navn}", env!("CARGO_MANIFEST_DIR"));
    if std::env::var("EKORN_SKRIV_FIXTUR").is_ok() {
        std::fs::write(&fil, md).unwrap();
    }
    assert!(std::fs::read_to_string(&fil).is_ok_and(|f| f == md), "tests/fixtures/regnskap/{navn} er ikke lenger det veiviseren skriver. Skriv det på nytt med EKORN_SKRIV_FIXTUR=1.");
}

const GEBYR: (&str, &str, i64) = ("03-31", "Gebyr nettbank", -300);
const BETALT_RENTE: (&str, &str, i64) = ("06-30", "Renter Datter Drift AS", -5_000);
const RENTE: (&str, &str, Felt) = ("Renter Datter Drift", "selskapslaan_rente", &[]);
const OPPGI: (&str, &str, Felt) = ("selskapslaan", "oppgi", &[("renter", "25000"), ("saldo", "1025000")]);
const LANG: (&str, &str, Felt) = ("selskapslaan_vilkaar", "langsiktig", &[]);
const KORT: (&str, &str, Felt) = ("selskapslaan_vilkaar", "kortsiktig", &[]);
const SALDO: (&str, &str, Felt) = ("saldo", "oppgi", &[("belop", "14700")]);
const SVAR: Svarene = &[RENTE, OPPGI, LANG, SALDO];

#[test]
fn renter_til_et_datterselskap_staar_paa_egen_linje_i_resultatet() {
    let vv = foer(2025, KONSERN, &[GEBYR, BETALT_RENTE], None, SVAR);
    let md = md(&vv);
    assert_eq!(rad(md, "Rentekostnad til foretak i samme konsern"), Some(30_000), "{md}");
    assert_eq!(rad(md, "Rentekostnader"), Some(0), "{md}");
    assert_eq!(rad(md, "Andre langsiktige lån"), Some(1_025_000));
    assert!(md.contains("\n## Lån fra selskap i samme konsern\n"), "{md}");
    assert!(md.contains("| Renter på lån fra selskap i samme konsern |"), "{md}");
    let sjekk = kontrollert(md, KONSERN);
    assert!(sjekk.selskapslaan_konsern);
    let b = |k: &str| sjekk.beregnet.iter().find(|(f, _)| *f == k).unwrap().1;
    assert_eq!((b("rentekostnad_til_foretak_i_samme_konsern"), b("rentekostnader")), (3_000_000, 0));
    fixtur("regnskap.konsernlaan.2025.md", md);
}

/// Uten renter i året er det ingen linje i resultatet, men gjelden er fortsatt konserngjeld.
#[test]
fn linjen_i_resultatet_staar_bare_naar_det_er_renter_til_konsernselskap() {
    let uten_renter: Svarene = &[("selskapslaan", "oppgi", &[("renter", "0"), ("saldo", "1000000")]), LANG, ("saldo", "oppgi", &[("belop", "19700")])];
    let vv = foer(2025, KONSERN, &[GEBYR], None, uten_renter);
    let md = md(&vv);
    assert_eq!(rad(md, "Rentekostnad til foretak i samme konsern"), None, "{md}");
    assert!(kontrollert(md, KONSERN).selskapslaan_konsern);
    assert_eq!(saft_konto(md, KONSERN, "2290"), ("langsiktigGjeld".into(), "2260".into()));
}

#[test]
fn saf_t_har_kodene_for_gjeld_og_renter_til_selskap_i_samme_konsern() {
    let vv = foer(2025, KONSERN, &[GEBYR, BETALT_RENTE], None, SVAR);
    assert_eq!(saft_konto(md(&vv), KONSERN, "2290"), ("langsiktigGjeld".into(), "2260".into()));
    assert_eq!(saft_konto(md(&vv), KONSERN, "8130"), ("finanskostnad".into(), "8130".into()));
    let kort = foer(2025, KONSERN, &[GEBYR, BETALT_RENTE], None, &[RENTE, OPPGI, KORT, SALDO]);
    assert_eq!(saft_konto(md(&kort), KONSERN, "2290"), ("kortsiktigGjeld".into(), "2920".into()));
}

#[test]
fn innsendingen_har_renter_og_gjeld_til_konsernselskap_paa_egne_poster() {
    let vv = foer(2025, KONSERN, &[GEBYR, BETALT_RENTE], None, SVAR);
    let config = d::config(md(&vv), KONSERN, &ConfigInn { formuesverdi_aksjer: Some(1_000_000), ..Default::default() }).unwrap();
    assert!(config.contains("  rentekostnad_til_foretak_i_samme_konsern: 30000"), "{config}");
    let filer = kontroller("lån fra datterselskap", &config);
    let ns = &filer.naeringsspesifikasjon;
    assert_eq!((post(ns, "8130"), post(ns, "8150")), (Some(30_000), None));
    assert_eq!((post(ns, "2260"), post(ns, "2290"), post(ns, "2920")), (Some(1_025_000), None, None));
    assert_eq!(sum(ns, "sumFinanskostnad"), 30_000);
    // Årsregnskapet: linjen for rentekostnad til foretak i samme konsern (7037).
    let x = underskjema(&config);
    assert!(x.contains(r#"<rentekostnad><aarets orid="7037">30000</aarets><fjoraarets orid="7038">0</fjoraarets></rentekostnad>"#), "{x}");
    assert!(!x.contains("<annenRentekostnad>"), "{x}");
    // Kortsiktig: gjeld til selskap i samme konsern under kortsiktig gjeld (2920).
    let kort = foer(2025, KONSERN, &[GEBYR, BETALT_RENTE], None, &[RENTE, OPPGI, KORT, SALDO]);
    let config = d::config(md(&kort), KONSERN, &ConfigInn { formuesverdi_aksjer: Some(1_000_000), ..Default::default() }).unwrap();
    let ns = kontroller("kortsiktig lån fra datterselskap", &config).naeringsspesifikasjon;
    assert_eq!((post(&ns, "2260"), post(&ns, "2290"), post(&ns, "2920"), post(&ns, "2990")), (None, None, Some(1_025_000), None));
}

/// Fjorårets tall følger med: året etter står fjorårets renter til konsernselskapet i
/// fjorårskolonnen, også når det ikke er renter i år.
#[test]
fn fjoraarets_renter_til_konsernselskap_staar_i_fjoraarskolonnen() {
    let fjor = foer(2025, KONSERN, &[GEBYR, BETALT_RENTE], None, SVAR);
    let uten_renter: Svarene = &[("selskapslaan", "oppgi", &[("renter", "0"), ("saldo", "1025000")]), LANG, ("saldo", "oppgi", &[("belop", "14400")])];
    let vv = foer(2026, KONSERN, &[GEBYR], Some(md(&fjor)), uten_renter);
    let md = md(&vv);
    assert!(md.contains("| Rentekostnad til foretak i samme konsern | 0 | 30 000 |"), "{md}");
    kontrollert(md, KONSERN);
}

/// Notene sier hvor mye av gjelden som gjelder foretak i samme konsern (rskl. § 7-36 femte ledd).
#[test]
fn noten_sier_at_gjelden_gjelder_foretak_i_samme_konsern() {
    let vv = foer(2025, KONSERN, &[GEBYR, BETALT_RENTE], None, SVAR);
    assert!(md(&vv).contains("Datter Drift AS er et datterselskap, så hele beløpet er gjeld til foretak i samme konsern."), "{}", md(&vv));
}

/// Et tilknyttet selskap er ikke i samme konsern: rentene står som andre rentekostnader, og
/// notene sier at gjelden gjelder et tilknyttet selskap.
#[test]
fn laan_fra_et_tilknyttet_selskap_er_ikke_konserngjeld() {
    let tilknyttet = KONSERN.replace("eierandel_prosent: 100", "eierandel_prosent: 30");
    let vv = foer(2025, &tilknyttet, &[GEBYR, BETALT_RENTE], None, SVAR);
    let md = md(&vv);
    assert_eq!((rad(md, "Rentekostnad til foretak i samme konsern"), rad(md, "Rentekostnader")), (None, Some(30_000)), "{md}");
    assert!(md.contains("\n## Lån fra selskap\n"), "{md}");
    assert!(!kontrollert(md, &tilknyttet).selskapslaan_konsern);
    assert_eq!(saft_konto(md, &tilknyttet, "2290"), ("langsiktigGjeld".into(), "2290".into()));
    assert!(md.contains("Datter Drift AS er et tilknyttet selskap, så hele beløpet er gjeld til tilknyttet selskap."), "{md}");
}

/// Et søsterselskap eller morselskapet står ikke blant eierpostene. Da sier eieren det selv.
#[test]
fn samme_konsern_kan_oppgis_for_en_laangiver_selskapet_ikke_eier() {
    let soester = KONSERN
        .replace("eierandel_prosent: 100", "eierandel_prosent: 10")
        .replace("laangivere:\n  - selskap: \"Datter Drift AS\"\n    org_nummer: \"911111128\"", "laangivere:\n  - selskap: \"Søster Eiendom AS\"\n    org_nummer: \"922222229\"\n    samme_konsern: true");
    assert!(soester.contains("samme_konsern: true"));
    let vv = foer(2025, &soester, &[GEBYR, ("06-30", "Renter Søster Eiendom AS", -5_000)], None, &[("Renter Søster", "selskapslaan_rente", &[]), OPPGI, LANG, SALDO]);
    let md = md(&vv);
    assert_eq!(rad(md, "Rentekostnad til foretak i samme konsern"), Some(30_000), "{md}");
    assert!(kontrollert(md, &soester).selskapslaan_konsern);
    assert!(md.contains("Søster Eiendom AS er i samme konsern som selskapet, så hele beløpet er gjeld til foretak i samme konsern."), "{md}");
    // Og omvendt: et datterselskap som likevel ikke skal regnes med.
    let ikke = KONSERN.replacen("laangivere:\n  - selskap: \"Datter Drift AS\"\n    org_nummer: \"911111128\"", "laangivere:\n  - selskap: \"Datter Drift AS\"\n    org_nummer: \"911111128\"\n    samme_konsern: false", 1);
    let vv = foer(2025, &ikke, &[GEBYR, BETALT_RENTE], None, SVAR);
    assert_eq!(rad(self::md(&vv), "Rentekostnader"), Some(30_000));
}

/// Lånene fra flere selskaper føres samlet. Er bare noen av långiverne i samme konsern, kan
/// Ekorn ikke skille gjelden, og fører alt som gjeld til andre, med en merknad.
#[test]
fn flere_laangivere_der_bare_en_er_i_konsernet_gir_en_merknad() {
    let blandet = format!("{}  - selskap: \"Långiver Eiendom AS\"\n    org_nummer: \"922222229\"\n", KONSERN);
    let vv = foer(2025, &blandet, &[GEBYR, BETALT_RENTE], None, SVAR);
    let md = md(&vv);
    assert_eq!((rad(md, "Rentekostnad til foretak i samme konsern"), rad(md, "Rentekostnader")), (None, Some(30_000)), "{md}");
    assert!(md.contains("Datter Drift AS er i samme konsern som selskapet, men ikke alle långiverne er det."), "{md}");
    assert!(!kontrollert(md, &blandet).selskapslaan_konsern);
}

/// Er aksjene i långiveren solgt i året, er selskapet ikke lenger i konsernet 31.12. Rentene
/// fram til salget skulle stått som rentekostnad til foretak i samme konsern, og det sier
/// Ekorn fra om.
#[test]
fn laangiver_som_er_solgt_i_aaret_er_ikke_konsern_og_gir_en_merknad() {
    use spor::{Laangiver, Laangiverslag};
    let solgt = Selskap::les(&KONSERN.replace("    kostpris: 1000000\n", "    kostpris: 1000000\n    solgt_aar: 2025\n")).unwrap();
    assert_eq!(solgt.laangiverforhold(2025).unwrap(), vec![Laangiver { navn: "Datter Drift AS".into(), slag: Laangiverslag::Andre, solgt_i_aaret: true }]);
    assert!(!solgt.laan_fra_konsern(2025).unwrap());
    // Året før var selskapet fortsatt et datterselskap.
    assert_eq!(solgt.laangiverforhold(2024).unwrap(), vec![Laangiver { navn: "Datter Drift AS".into(), slag: Laangiverslag::Datter, solgt_i_aaret: false }]);
    assert!(Selskap::les(KONSERN).unwrap().laan_fra_konsern(2025).unwrap());
    // Merknaden står i regnskapet. Salget står i banken, og går til gevinst og tap.
    let yaml = KONSERN.replace("    kostpris: 1000000\n", "    kostpris: 1000000\n    solgt_aar: 2025\n");
    let vv = foer(2025, &yaml, &[GEBYR, ("09-01", "Salg aksjer Datter Drift AS", 1_200_000), BETALT_RENTE], None, &[("Salg aksjer", "salg", &[("slag", "datter"), ("kostpris", "1000000")]), RENTE, OPPGI, LANG, ("saldo", "oppgi", &[("belop", "1214700")])]);
    let md = md(&vv);
    assert!(md.contains("Fram til salget var Datter Drift AS et datterselskap."), "{md}");
    assert_eq!((rad(md, "Rentekostnad til foretak i samme konsern"), rad(md, "Rentekostnader")), (None, Some(30_000)), "{md}");
}

/// Gjennomgangen sier fra når regnskapet og selskap.yaml er uenige om långiveren er i
/// konsernet. Det er et funn, og ikke et avvik: et år som er ført før Ekorn skilte mellom
/// dem, skal ikke stoppe i kontrollen.
#[test]
fn gjennomgangen_fanger_at_regnskapet_og_selskap_yaml_er_uenige() {
    use ekorn_core::gjennomgang::konsernfunn;
    let vv = foer(2025, KONSERN, &[GEBYR, BETALT_RENTE], None, SVAR);
    let konsern = Selskap::les(KONSERN).unwrap();
    let tilknyttet = Selskap::les(&KONSERN.replace("eierandel_prosent: 100", "eierandel_prosent: 30")).unwrap();
    let sjekk = spor::sjekk(md(&vv), Some(&tilknyttet)).unwrap();
    assert!(sjekk.avvik.is_empty(), "{:?}", sjekk.avvik);
    assert!(konsernfunn(&sjekk, Some(&konsern)).is_empty());
    let funn = konsernfunn(&sjekk, Some(&tilknyttet));
    assert!(funn.len() == 1 && funn[0].contains("ikke i samme konsern"), "{funn:?}");
    // Og omvendt: ført som gjeld til andre, mens långiveren er et datterselskap.
    let vv = foer(2025, &KONSERN.replace("eierandel_prosent: 100", "eierandel_prosent: 30"), &[GEBYR, BETALT_RENTE], None, SVAR);
    let sjekk = spor::sjekk(md(&vv), Some(&konsern)).unwrap();
    let funn = konsernfunn(&sjekk, Some(&konsern));
    assert!(funn.len() == 1 && funn[0].contains("ført som gjeld til andre"), "{funn:?}");
    assert!(konsernfunn(&sjekk, None).is_empty());
}

/// Grensen for rentefradraget gjelder konsernet samlet når selskapet er i konsern
/// (skatteloven § 6-41 fjerde ledd): 25 millioner kroner for den norske delen. Ekorn ser bare
/// dette selskapets renter, og sier fra når selskapet har netto rentekostnader og er i konsern.
#[test]
fn selskap_i_konsern_med_rentekostnader_faar_merknad_om_grensen_for_konsernet() {
    const MERKNAD: &str = "25 millioner kroner";
    let vv = foer(2025, KONSERN, &[GEBYR, BETALT_RENTE], None, SVAR);
    let md_ = md(&vv);
    assert!(md_.contains(MERKNAD) && md_.contains("i konsern med Datter Drift AS"), "{md_}");
    assert_eq!(Selskap::les(KONSERN).unwrap().konsernselskaper(2025).unwrap(), vec!["Datter Drift AS".to_string()]);

    // Uten datterselskap er selskapet ikke i konsern, og grensen er 5 millioner kroner.
    let tilknyttet = KONSERN.replace("eierandel_prosent: 100", "eierandel_prosent: 30");
    let vv = foer(2025, &tilknyttet, &[GEBYR, BETALT_RENTE], None, SVAR);
    assert!(!md(&vv).contains(MERKNAD), "{}", md(&vv));
    assert!(Selskap::les(&tilknyttet).unwrap().konsernselskaper(2025).unwrap().is_empty());

    // En långiver eieren selv har sagt er i konsernet, teller.
    let soester = tilknyttet.replace("laangivere:\n  - selskap: \"Datter Drift AS\"\n    org_nummer: \"911111128\"", "laangivere:\n  - selskap: \"Datter Drift AS\"\n    org_nummer: \"911111128\"\n    samme_konsern: true");
    assert_eq!(Selskap::les(&soester).unwrap().konsernselskaper(2025).unwrap(), vec!["Datter Drift AS".to_string()]);

    // Det gjør også en eier som er et selskap med over halvparten av aksjene.
    let mor = tilknyttet.replace("  - navn: \"Kari Nordmann\"\n    fodselsnummer: \"24847799354\"", "  - navn: \"Mor Holding AS\"\n    org_nummer: \"920000010\"");
    assert_ne!(mor, tilknyttet);
    assert_eq!(Selskap::les(&mor).unwrap().konsernselskaper(2025).unwrap(), vec!["Mor Holding AS".to_string()]);

    // Uten netto rentekostnader er det ingenting å si fra om.
    let vv = foer(2025, KONSERN, &[GEBYR], None, &[("selskapslaan", "oppgi", &[("renter", "0"), ("saldo", "1000000")]), LANG, ("saldo", "oppgi", &[("belop", "19700")])]);
    assert!(!md(&vv).contains(MERKNAD), "{}", md(&vv));
}
