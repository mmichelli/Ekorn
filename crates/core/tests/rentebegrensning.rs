//! Rentene i konsernet. Et selskap i konsern skal gi opplysninger om rentene i den norske
//! delen av konsernet i skattemeldingen, også når rentene er små (skatteloven § 6-41). Ett
//! selskap gir oversikten for alle, og de andre viser til det. Tallene er syntetiske.

use ekorn_core::dokumenter::{self as d, ConfigInn};
use ekorn_core::innsending::skattemelding::{self as sm, Skjema};
use ekorn_core::spor::{self, Konsernselskap, Renteoversikt, Selskap};
use ekorn_core::veiviser::{self as v, Grunnlag, Svar, Svarliste, Veiviser};

mod brreg_skjema;
mod innsending_felles;

use innsending_felles::kontroller;

const HODE: &str = r#"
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
"#;

const KARI: &str = r#"
aksjonaerer:
  - navn: "Kari Nordmann"
    fodselsnummer: "24847799354"
    antall_aksjer: 1000
    aksjeklasse: "ordinære"
    innbetalt_kapital_per_aksje: 30
"#;

/// Eid av et selskap med alle aksjene.
const MOR: &str = r#"
aksjonaerer:
  - navn: "Topp Invest AS"
    org_nummer: "920000010"
    antall_aksjer: 1000
    aksjeklasse: "ordinære"
    innbetalt_kapital_per_aksje: 30
"#;

fn yaml(eiere: &str, resten: &str) -> String {
    format!("{HODE}{eiere}{resten}")
}

fn selskap(eiere: &str, resten: &str) -> Selskap {
    Selskap::les(&yaml(eiere, resten)).unwrap()
}

const DATTER: &str = r#"
aapningsbalanse:
  bankinnskudd: 20000
  annen_egenkapital: 990000
eierposter:
  - selskap: "Datter Drift AS"
    org_nummer: "911111128"
    eierandel_prosent: 100
    kostpris: 1000000
"#;

/// Eier hele Datter Drift AS, og har lånt 1 000 000 kr av det.
const LAAN: &str = r#"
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

fn eierpost(linjer: &str) -> String {
    format!("\naapningsbalanse:\n  bankinnskudd: 20000\n  annen_egenkapital: 990000\neierposter:\n  - selskap: \"Datter Drift AS\"\n    org_nummer: \"911111128\"\n    kostpris: 1000000\n{linjer}")
}

fn ks(navn: &str, org: &str) -> Konsernselskap {
    Konsernselskap { navn: navn.into(), org_nummer: org.into() }
}

/// Måletidspunktet er utgangen av året før inntektsåret (skatteloven § 6-41 femte ledd).
#[test]
fn et_datterselskap_ved_inngangen_til_aaret_gjoer_selskapet_til_selskap_i_konsern() {
    let i = |s: &Selskap, aar| s.i_konsern_ved_inngangen(aar).unwrap();
    assert!(i(&selskap(KARI, DATTER), 2025));
    assert!(!i(&selskap(KARI, &eierpost("    eierandel_prosent: 25\n")), 2025));
    // Kontroll uten flertallet av aksjene, og flertallet av aksjene uten kontroll.
    assert!(i(&selskap(KARI, &eierpost("    eierandel_prosent: 40\n    datterselskap: true\n")), 2025));
    assert!(!i(&selskap(KARI, &eierpost("    eierandel_prosent: 60\n    datterselskap: false\n")), 2025));
    // Kjøpt i året: ikke i konsern det året, men året etter.
    let kjopt = selskap(KARI, &eierpost("    eierandel_prosent: 100\n    kjopt_aar: 2025\n"));
    assert_eq!((i(&kjopt, 2025), i(&kjopt, 2026)), (false, true));
    // Solgt i året: i konsern det året, men ikke året etter.
    let solgt = selskap(KARI, &eierpost("    eierandel_prosent: 100\n    solgt_aar: 2025\n"));
    assert_eq!((i(&solgt, 2025), i(&solgt, 2026)), (true, false));
    // Et utenlandsk datterselskap gir også et konsern.
    assert!(i(&selskap(KARI, &eierpost("    eierandel_prosent: 100\n    utenlandsk: true\n")), 2025));
}

#[test]
fn en_eier_som_er_et_selskap_med_over_halvparten_av_aksjene_gir_et_konsern() {
    let uten_aksjer = "\naapningsbalanse:\n  bankinnskudd: 30000\n";
    assert!(selskap(MOR, uten_aksjer).i_konsern_ved_inngangen(2025).unwrap());
    assert!(!selskap(KARI, uten_aksjer).i_konsern_ved_inngangen(2025).unwrap());
    let halvparten = r#"
aksjonaerer:
  - navn: "Topp Invest AS"
    org_nummer: "920000010"
    antall_aksjer: 500
  - navn: "Kari Nordmann"
    fodselsnummer: "24847799354"
    antall_aksjer: 500
"#;
    assert!(!selskap(halvparten, uten_aksjer).i_konsern_ved_inngangen(2025).unwrap());
}

/// Den norske delen av konsernet ved utgangen av året, uten selskapet selv.
#[test]
fn den_norske_delen_av_konsernet_er_dem_selskapet_kjenner() {
    assert_eq!(selskap(KARI, DATTER).norsk_konsern(2025).unwrap(), vec![ks("Datter Drift AS", "911111128")]);
    // Datterselskapet er også långiver: ett selskap, ikke to.
    assert_eq!(selskap(KARI, LAAN).norsk_konsern(2025).unwrap(), vec![ks("Datter Drift AS", "911111128")]);
    // Morselskapet, og selskaper eieren selv har ført opp under `konsern`.
    let soester = format!("{DATTER}konsern:\n  - selskap: \"Søster Eiendom AS\"\n    org_nummer: \"922 222 223\"\n  - selskap: \"Datter Drift AS\"\n    org_nummer: \"911111128\"\n");
    assert_eq!(
        selskap(MOR, &soester).norsk_konsern(2025).unwrap(),
        vec![ks("Datter Drift AS", "911111128"), ks("Topp Invest AS", "920000010"), ks("Søster Eiendom AS", "922222223")]
    );
    // Solgt i året: ikke lenger med 31.12. Kjøpt i året: med.
    assert_eq!(selskap(KARI, &eierpost("    eierandel_prosent: 100\n    solgt_aar: 2025\n")).norsk_konsern(2025).unwrap(), vec![]);
    assert_eq!(selskap(KARI, &eierpost("    eierandel_prosent: 100\n    kjopt_aar: 2025\n")).norsk_konsern(2025).unwrap().len(), 1);
    // Et utenlandsk datterselskap hører ikke til den norske delen.
    assert_eq!(selskap(KARI, &eierpost("    eierandel_prosent: 100\n    utenlandsk: true\n")).norsk_konsern(2025).unwrap(), vec![]);
}

type Felt<'a> = &'a [(&'a str, &'a str)];
type Svarene<'a> = &'a [(&'a str, &'a str, Felt<'a>)];

/// Når veiviseren skal stoppe før året er ferdig.
#[derive(Clone, Copy, PartialEq)]
enum Stopp {
    Aldri,
    /// Ved et spørsmål som har fått en feil.
    VedFeil,
    /// Ved spørsmålet om rentene i konsernet, før det er besvart.
    VedSpoersmaalet,
}

/// Fører året, og svarer det testen sier.
fn kjoer(aar: i32, selskap: &str, linjer: &[(&str, &str, i64)], fjor: Option<&str>, svar: Svarene, stopp: Stopp) -> Veiviser {
    let bank = linjer.iter().fold("dato,beskrivelse,belop\n".to_string(), |b, (dato, tekst, belop)| b + &format!("{aar}-{dato},{tekst},{belop}\n"));
    let mut g = Grunnlag { aar, selskap: Selskap::les(selskap).unwrap(), bank: v::les_bankeksport(&bank, aar).unwrap(), fjor_md: fjor.map(str::to_string), svar: Svarliste::default(), megler: None };
    for _ in 0..60 {
        let vv = v::kjor(&g).unwrap();
        let Some(s) = vv.neste.clone() else { return vv };
        if (stopp == Stopp::VedFeil && s.feil.is_some()) || (stopp == Stopp::VedSpoersmaalet && s.id == "rentebegrensning") {
            return vv;
        }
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

fn foer(selskap: &str, linjer: &[(&str, &str, i64)], svar: Svarene) -> Veiviser {
    kjoer(2025, selskap, linjer, None, svar, Stopp::Aldri)
}

fn md(vv: &Veiviser) -> &str {
    vv.regnskap_md.as_deref().unwrap_or_else(|| panic!("ikke ferdig: {:?}", vv.utenfor))
}

fn feil(selskap: &str, linjer: &[(&str, &str, i64)], svar: Svarene) -> String {
    let vv = kjoer(2025, selskap, linjer, None, svar, Stopp::VedFeil);
    let s = vv.neste.expect("veiviseren ble ferdig uten feil");
    assert_eq!(s.id, "rentebegrensning");
    s.feil.expect("spørsmålet har ingen feil")
}

fn kontrollert(md: &str, selskap: &str) -> spor::Sjekk {
    let s = Selskap::les(selskap).unwrap();
    let sjekk = spor::sjekk(md, Some(&s)).unwrap();
    assert!(sjekk.avvik.is_empty(), "{:?}", sjekk.avvik);
    sjekk
}

fn oversikt(md: &str, selskap: &str) -> Option<Renteoversikt> {
    kontrollert(md, selskap).renteoversikt
}

/// Regnskapet er også et fixtur: Python-utgaven av kontrollen kjører det med oversikten
/// gjennom TLC (`tests/test_tla_sjekk.py`).
fn fixtur(navn: &str, md: &str) {
    let fil = format!("{}/../../tests/fixtures/regnskap/{navn}", env!("CARGO_MANIFEST_DIR"));
    if std::env::var("EKORN_SKRIV_FIXTUR").is_ok() {
        std::fs::write(&fil, md).unwrap();
    }
    assert!(std::fs::read_to_string(&fil).is_ok_and(|f| f == md), "tests/fixtures/regnskap/{navn} er ikke lenger det veiviseren skriver. Skriv det på nytt med EKORN_SKRIV_FIXTUR=1.");
}

const GEBYR: (&str, &str, i64) = ("03-31", "Gebyr nettbank", -300);
const BANKRENTE: (&str, &str, i64) = ("12-31", "Kreditrenter", 120);
const BETALT_RENTE: (&str, &str, i64) = ("06-30", "Renter Datter Drift AS", -5_000);
const RENTE: (&str, &str, Felt) = ("Renter Datter Drift", "selskapslaan_rente", &[]);
const OPPGI: (&str, &str, Felt) = ("selskapslaan", "oppgi", &[("renter", "25000"), ("saldo", "1025000")]);
const LANG: (&str, &str, Felt) = ("selskapslaan_vilkaar", "langsiktig", &[]);
const SALDO_LAAN: (&str, &str, Felt) = ("saldo", "oppgi", &[("belop", "14700")]);
const SALDO: (&str, &str, Felt) = ("saldo", "oppgi", &[("belop", "19820")]);
const ANNET: (&str, &str, Felt) = ("rentebegrensning", "annet", &[("navn", "Datter Drift AS"), ("org_nummer", "911 111 128")]);
const SELV: (&str, &str, Felt) = ("rentebegrensning", "selv", &[("rente1", "-30000")]);

fn spoersmaalet(selskap: &str) -> v::Spoersmaal {
    let vv = kjoer(2025, selskap, &[GEBYR, BANKRENTE], None, &[], Stopp::VedSpoersmaalet);
    vv.neste.filter(|s| s.id == "rentebegrensning").expect("spørsmålet om rentene i konsernet ble ikke stilt")
}

#[test]
fn veiviseren_spoer_bare_selskap_i_konsern_om_rentene_i_konsernet() {
    let utenfor = yaml(KARI, &eierpost("    eierandel_prosent: 25\n"));
    let vv = foer(&utenfor, &[GEBYR, BANKRENTE], &[SALDO]);
    assert!(!md(&vv).contains("Rentebegrensning"), "{}", md(&vv));
    assert!(!vv.rentebegrensningssteg);
    assert_eq!(oversikt(md(&vv), &utenfor), None);

    let i_konsern = yaml(KARI, DATTER);
    let vv = kjoer(2025, &i_konsern, &[GEBYR, BANKRENTE], None, &[], Stopp::VedSpoersmaalet);
    assert!(vv.rentebegrensningssteg);
    let s = vv.neste.unwrap();
    assert_eq!(s.id, "rentebegrensning");
    assert!(s.tekst.contains("Datter Drift AS"), "{}", s.tekst);
    assert_eq!(s.valg.iter().map(|v| v.id.as_str()).collect::<Vec<_>>(), ["annet", "selv", "over"]);
    assert!(s.valg[2].utenfor);
    assert_eq!(s.lov, ["sktl 6-41"]);
    // Feltene til «selv»: ett per annet norsk selskap i konsernet.
    assert_eq!(s.valg[1].felt.iter().map(|f| f.id.as_str()).collect::<Vec<_>>(), ["rente1"]);
    assert!(s.valg[1].felt[0].ledetekst.contains("Datter Drift AS"));
}

#[test]
fn et_annet_selskap_gir_oversikten() {
    let selskap = yaml(KARI, DATTER);
    let vv = foer(&selskap, &[GEBYR, BANKRENTE], &[ANNET, SALDO]);
    let md = md(&vv);
    assert!(md.contains("\n## Rentebegrensning\n"), "{md}");
    assert!(md.contains("| Oversikten gis av | Org.nr. |\n|---|---|\n| Datter Drift AS | 911111128 |\n"), "{md}");
    assert_eq!(oversikt(md, &selskap), Some(Renteoversikt::Annet(ks("Datter Drift AS", "911111128"))));
    fixtur("regnskap.rentebegrensning-annet.2025.md", md);
}

#[test]
fn selskapet_gir_oversikten_selv() {
    let selskap = yaml(KARI, LAAN);
    let vv = foer(&selskap, &[GEBYR, BETALT_RENTE], &[RENTE, OPPGI, LANG, SELV, SALDO_LAAN]);
    let md = md(&vv);
    let tabell = "| Selskap | Org.nr. | Netto rentekostnader 2025 |\n|---|---|--:|\n| Eksempel Holding AS | 123456789 | 30 000 |\n| Datter Drift AS | 911111128 | -30 000 |\n| **Sum** | | 0 |\n";
    assert!(md.contains(tabell), "{md}");
    assert_eq!(oversikt(md, &selskap), Some(Renteoversikt::Selv(vec![(ks("Eksempel Holding AS", "123456789"), 3_000_000), (ks("Datter Drift AS", "911111128"), -3_000_000)])));
    fixtur("regnskap.rentebegrensning-selv.2025.md", md);
}

/// Bankrenter er renteinntekter: selskapets tall er rentekostnadene minus renteinntektene.
#[test]
fn selskapets_eget_tall_er_netto() {
    let selskap = yaml(KARI, DATTER);
    let vv = foer(&selskap, &[GEBYR, BANKRENTE], &[("rentebegrensning", "selv", &[("rente1", "400000")]), SALDO]);
    let md = md(&vv);
    assert!(md.contains("| Eksempel Holding AS | 123456789 | -120 |\n| Datter Drift AS | 911111128 | 400 000 |\n| **Sum** | | 399 880 |\n"), "{md}");
    // Et tomt felt er 0.
    let vv = foer(&selskap, &[GEBYR, BANKRENTE], &[("rentebegrensning", "selv", &[]), SALDO]);
    assert!(self::md(&vv).contains("| Datter Drift AS | 911111128 | 0 |\n| **Sum** | | -120 |\n"));
}

#[test]
fn svaret_kontrolleres() {
    let selskap = yaml(KARI, DATTER);
    let linjer = [GEBYR, BANKRENTE];
    let annet = |navn: &'static str, org: &'static str| -> String { feil(&selskap, &linjer, &[("rentebegrensning", "annet", &[("navn", navn), ("org_nummer", org)])]) };
    assert!(annet("Datter Drift AS", "911111129").contains("organisasjonsnummer"), "ugyldig kontrollsiffer");
    assert!(annet("", "911111128").contains("Navnet"), "uten navn");
    assert!(annet("Eksempel Holding AS", "123456789").contains("et annet selskap"), "selskapet selv");
    assert!(feil(&selskap, &linjer, &[("rentebegrensning", "selv", &[("rente1", "tjuefem")])]).contains("beløp"));
    // Over 25 millioner kroner til sammen: ikke lenger en oversikt, men en beregning.
    assert!(feil(&selskap, &linjer, &[("rentebegrensning", "selv", &[("rente1", "25000121")])]).contains("25 millioner"));
    assert!(foer(&selskap, &linjer, &[("rentebegrensning", "selv", &[("rente1", "25000120")]), SALDO]).regnskap_md.is_some(), "nøyaktig 25 millioner er ikke over");
}

#[test]
fn over_25_millioner_i_konsernet_er_utenfor() {
    let vv = kjoer(2025, &yaml(KARI, DATTER), &[GEBYR, BANKRENTE], None, &[("rentebegrensning", "over", &[])], Stopp::Aldri);
    let utenfor = vv.utenfor.expect("året skulle stoppet");
    assert!(utenfor.contains("25 millioner"), "{utenfor}");
    assert_eq!(vv.utenfor_svar.as_deref(), Some("rentebegrensning"));
}

/// Uten organisasjonsnummer kan selskapet ikke stå i oversikten.
#[test]
fn et_selskap_uten_organisasjonsnummer_sperrer_for_aa_gi_oversikten_selv() {
    let uten = yaml(KARI, &DATTER.replace("    org_nummer: \"911111128\"\n", ""));
    let s = spoersmaalet(&uten);
    let selv = s.valg.iter().find(|v| v.id == "selv").unwrap();
    assert!(selv.sperret.as_deref().is_some_and(|t| t.contains("Datter Drift AS") && t.contains("org_nummer")), "{:?}", selv.sperret);
    assert!(s.valg.iter().find(|v| v.id == "annet").unwrap().sperret.is_none());
}

/// Det eneste datterselskapet er solgt i året: selskapet er i konsern etter regelen, og den
/// norske delen av konsernet 31.12 er selskapet alene.
#[test]
fn solgt_datterselskap_gir_en_oversikt_med_bare_selskapet() {
    let solgt = yaml(KARI, &eierpost("    eierandel_prosent: 100\n    solgt_aar: 2025\n"));
    let salg: (&str, &str, i64) = ("05-02", "Salg aksjer Datter Drift AS", 1_000_000);
    let vv = foer(&solgt, &[GEBYR, salg], &[("Salg aksjer", "salg", &[("slag", "datter"), ("kostpris", "1000000")]), ("rentebegrensning", "selv", &[]), ("saldo", "oppgi", &[("belop", "1019700")])]);
    let md = md(&vv);
    assert!(md.contains("| Eksempel Holding AS | 123456789 | 0 |\n| **Sum** | | 0 |\n"), "{md}");
}

/// Har eieren bare ført opp et selskap under `konsern`, eller merket en långiver med
/// `samme_konsern`, vet ikke Ekorn om selskapet var i konsern alt ved utgangen av året før. Da
/// spør veiviseren, og eieren kan svare at det ikke var det.
#[test]
fn et_oppgitt_konsern_gir_spoersmaalet_med_et_svar_for_ikke_i_konsern() {
    let oppgitt = yaml(KARI, "\naapningsbalanse:\n  bankinnskudd: 20000\n  annen_egenkapital: -10000\nkonsern:\n  - selskap: \"Søster Eiendom AS\"\n    org_nummer: \"922222223\"\n");
    let selskap = Selskap::les(&oppgitt).unwrap();
    assert!(!selskap.i_konsern_ved_inngangen(2025).unwrap());
    assert_eq!(selskap.oppgitt_konsern(2025).unwrap(), vec!["Søster Eiendom AS".to_string()]);
    let s = spoersmaalet(&oppgitt);
    assert_eq!(s.valg.iter().map(|v| v.id.as_str()).collect::<Vec<_>>(), ["annet", "selv", "ikke", "over"]);
    assert!(s.tekst.contains("Søster Eiendom AS") && s.tekst.contains("utgangen av 2024"), "{}", s.tekst);

    let vv = foer(&oppgitt, &[GEBYR, BANKRENTE], &[("rentebegrensning", "ikke", &[]), SALDO]);
    assert!(!md(&vv).contains("## Rentebegrensning"), "{}", md(&vv));
    assert_eq!(oversikt(md(&vv), &oppgitt), None);
    assert!(ekorn_core::gjennomgang::rentebegrensningsfunn(&kontrollert(md(&vv), &oppgitt), Some(&selskap)).is_empty());

    // Var selskapet i konsern, gir det oversikten som ellers.
    let vv = foer(&oppgitt, &[GEBYR, BANKRENTE], &[("rentebegrensning", "selv", &[("rente1", "1000")]), SALDO]);
    assert!(md(&vv).contains("| Eksempel Holding AS | 123456789 | -120 |\n| Søster Eiendom AS | 922222223 | 1 000 |\n| **Sum** | | 880 |\n"), "{}", md(&vv));

    // Uten noe konsern stilles ikke spørsmålet.
    let alene = yaml(KARI, "\naapningsbalanse:\n  bankinnskudd: 20000\n  annen_egenkapital: -10000\n");
    let vv = foer(&alene, &[GEBYR, BANKRENTE], &[SALDO]);
    assert!(!vv.rentebegrensningssteg);
}

/// Tallet for selskapet selv følger av rentene i resultatet, og oversikten gjelder bare et
/// konsern med 25 millioner kroner eller lavere i netto rentekostnader. Kontrollen fanger et
/// regnskap der noen har endret tallene for hånd.
#[test]
fn kontrollen_fanger_en_oversikt_som_ikke_stemmer_med_regnskapet() {
    let selskap = yaml(KARI, LAAN);
    let s = Selskap::les(&selskap).unwrap();
    let vv = foer(&selskap, &[GEBYR, BETALT_RENTE], &[RENTE, OPPGI, LANG, SELV, SALDO_LAAN]);
    let egen = "| Eksempel Holding AS | 123456789 | 30 000 |";
    assert!(md(&vv).contains(egen), "{}", md(&vv));
    let endret = md(&vv).replace(egen, "| Eksempel Holding AS | 123456789 | 3 000 |");
    let avvik = spor::sjekk(&endret, Some(&s)).unwrap().avvik;
    assert!(avvik.len() == 1 && avvik[0].contains("Rentebegrensning") && avvik[0].contains("30 000 kr"), "{avvik:?}");
    let datter = "| Datter Drift AS | 911111128 | -30 000 |";
    let over = md(&vv).replace(datter, "| Datter Drift AS | 911111128 | 25 000 000 |");
    let avvik = spor::sjekk(&over, Some(&s)).unwrap().avvik;
    assert!(avvik.len() == 1 && avvik[0].contains("25 millioner"), "{avvik:?}");
}

fn config(selskap: &str, md: &str) -> String {
    d::config(md, selskap, &ConfigInn { formuesverdi_aksjer: Some(1_000_000), ..Default::default() }).unwrap()
}

fn utdrag<'a>(xml: &'a str, tagg: &str) -> &'a str {
    let start = xml.find(&format!("<{tagg}>")).unwrap_or_else(|| panic!("mangler <{tagg}>: {xml}"));
    let slutt = xml.find(&format!("</{tagg}>")).unwrap() + tagg.len() + 3;
    &xml[start..slutt]
}

const JA: &str = "<boolsk>true</boolsk>";

#[test]
fn skattemeldingen_viser_til_selskapet_som_gir_oversikten() {
    let selskap = yaml(KARI, DATTER);
    let vv = foer(&selskap, &[GEBYR, BANKRENTE], &[ANNET, SALDO]);
    let config = config(&selskap, md(&vv));
    assert!(config.contains("  rentebegrensning:\n    oversikt: annet\n    navn: \"Datter Drift AS\"\n    org_nummer: \"911111128\"\n"), "{config}");
    let filer = kontroller("oversikten gis av et annet selskap", &config);
    let tema = utdrag(&filer.skattemelding, "begrensningAvRentefradragIKonsernOgMellomNaerstaaende");
    let forventet = format!(
        "<begrensningAvRentefradragIKonsernOgMellomNaerstaaende><rentebegrensningFastland>\
<harRentekostnadLavereEnnTerskelbeloepPerNorskDelAvKonsern>{JA}</harRentekostnadLavereEnnTerskelbeloepPerNorskDelAvKonsern>\
<erKonsernIhtRegelverkForRentebegrensning>{JA}</erKonsernIhtRegelverkForRentebegrensning>\
<grunnlagForBeregningAvSelskapetsNettoRentekostnad><totalRentekostnad><beloepSomHeltall>0</beloepSomHeltall></totalRentekostnad><totalRenteinntekt><beloepSomHeltall>120</beloepSomHeltall></totalRenteinntekt></grunnlagForBeregningAvSelskapetsNettoRentekostnad>\
<annetForetakRapportererPaaVegneAvKonsern>{JA}</annetForetakRapportererPaaVegneAvKonsern>\
<annetForetakSomRapportererPaaVegneAvKonsern><navn><organisasjonsnavn>Datter Drift AS</organisasjonsnavn></navn><identifikator><identifikator>911111128</identifikator></identifikator><landkode><landkode>NO</landkode></landkode></annetForetakSomRapportererPaaVegneAvKonsern>\
</rentebegrensningFastland></begrensningAvRentefradragIKonsernOgMellomNaerstaaende>"
    );
    assert_eq!(tema, forventet);
    // Skjemaet for 2025 har et annet navn på delen.
    let v5 = sm::bygg_etter(Skjema::Aar2025, &config, 123456, Some("dok-1"), false).unwrap().skattemelding;
    assert_eq!(utdrag(&v5, "begrensningAvRentefradragIKonsernOgMellomNaerstaaende"), forventet.replace("rentebegrensningFastland>", "rentebegrensning>"));
    // Eid av personer: selskapet har ikke noe morselskap å oppgi.
    assert!(!filer.skattemelding.contains("<eierskap>"));
}

#[test]
fn skattemeldingen_har_oversikten_naar_selskapet_gir_den() {
    let selskap = yaml(KARI, LAAN);
    let vv = foer(&selskap, &[GEBYR, BETALT_RENTE], &[RENTE, OPPGI, LANG, SELV, SALDO_LAAN]);
    let config = config(&selskap, md(&vv));
    assert!(config.contains("  rentebegrensning:\n    oversikt: selv\n    selskaper:\n      - navn: \"Datter Drift AS\"\n        org_nummer: \"911111128\"\n        netto_rentekostnad: -30000\n"), "{config}");
    assert!(config.contains("    konsernrenter:\n      - navn: \"Datter Drift AS\"\n        org_nummer: \"911111128\"\n        rentekostnad: 30000\n"), "{config}");
    let filer = kontroller("selskapet gir oversikten", &config);
    let tema = utdrag(&filer.skattemelding, "rentebegrensningFastland");
    let rad = |id: u32, navn: &str, org: &str, netto: i64| {
        format!("<annetSelskapIKonsern><id>{id}</id><selskapetsNavn><organisasjonsnavn>{navn}</organisasjonsnavn></selskapetsNavn><selskapetsOrganisasjonsnummer><organisasjonsnummer>{org}</organisasjonsnummer></selskapetsOrganisasjonsnummer><nettoRentekostnad><beloepSomHeltall>{netto}</beloepSomHeltall></nettoRentekostnad><nettoFradragsfoertRentekostnad><beloepSomHeltall>{netto}</beloepSomHeltall></nettoFradragsfoertRentekostnad></annetSelskapIKonsern>")
    };
    let forventet = format!(
        "<rentebegrensningFastland>\
<harRentekostnadLavereEnnTerskelbeloepPerNorskDelAvKonsern>{JA}</harRentekostnadLavereEnnTerskelbeloepPerNorskDelAvKonsern>\
<erKonsernIhtRegelverkForRentebegrensning>{JA}</erKonsernIhtRegelverkForRentebegrensning>\
{egen}{datter}\
<grunnlagForBeregningAvSelskapetsNettoRentekostnad><totalRentekostnad><beloepSomHeltall>30000</beloepSomHeltall></totalRentekostnad><totalRenteinntekt><beloepSomHeltall>0</beloepSomHeltall></totalRenteinntekt></grunnlagForBeregningAvSelskapetsNettoRentekostnad>\
<grunnlagForBeregningAvSelskapetsNettoRentekostnadTilNaerstaaendeMv><transaksjonTilEllerFraNaerstaaendeMv><id>1</id><naerstaaendePart><navn><organisasjonsnavn>Datter Drift AS</organisasjonsnavn></navn><identifikator><identifikator>911111128</identifikator></identifikator><landkode><landkode>NO</landkode></landkode></naerstaaendePart><rentekostnadBetaltTilSelskapMvISammeKonsern><beloepSomHeltall>30000</beloepSomHeltall></rentekostnadBetaltTilSelskapMvISammeKonsern></transaksjonTilEllerFraNaerstaaendeMv></grunnlagForBeregningAvSelskapetsNettoRentekostnadTilNaerstaaendeMv>\
<annetForetakRapportererPaaVegneAvKonsern><boolsk>false</boolsk></annetForetakRapportererPaaVegneAvKonsern>\
</rentebegrensningFastland>",
        egen = rad(1, "Eksempel Holding AS", "123456789", 30_000),
        datter = rad(2, "Datter Drift AS", "911111128", -30_000)
    );
    assert_eq!(tema, forventet);
}

/// Morselskapet står under eierskap, ved utgangen av fjoråret og ved utgangen av året.
#[test]
fn morselskapet_staar_i_skattemeldingen() {
    let selskap = yaml(MOR, DATTER);
    let annet: (&str, &str, Felt) = ("rentebegrensning", "annet", &[("navn", "Topp Invest AS"), ("org_nummer", "920000010")]);
    let vv = foer(&selskap, &[GEBYR, BANKRENTE], &[annet, SALDO]);
    let filer = kontroller("eid av et morselskap", &config(&selskap, md(&vv)));
    let foretak = "<navn><organisasjonsnavn>Topp Invest AS</organisasjonsnavn></navn><identifikator><identifikator>920000010</identifikator></identifikator><landkode><landkode>NO</landkode></landkode>";
    assert_eq!(
        utdrag(&filer.skattemelding, "eierskap"),
        format!("<eierskap><ultimatMorforetakVedUtgangAvForrigeInntektsaar>{foretak}</ultimatMorforetakVedUtgangAvForrigeInntektsaar><ultimatMorforetakVedUtgangAvInntektsaaret>{foretak}</ultimatMorforetakVedUtgangAvInntektsaaret></eierskap>")
    );
    // Er morselskapet selv eid av et annet selskap, står det øverste under `konsernspiss`.
    let med_spiss = format!("{selskap}konsernspiss:\n  selskap: \"Aller Øverst AS\"\n  org_nummer: \"922222223\"\n");
    let vv = foer(&med_spiss, &[GEBYR, BANKRENTE], &[annet, SALDO]);
    let filer = kontroller("eid av et morselskap med eget morselskap", &config(&med_spiss, md(&vv)));
    assert!(utdrag(&filer.skattemelding, "eierskap").contains("<organisasjonsnavn>Aller Øverst AS</organisasjonsnavn></navn><identifikator><identifikator>922222223</identifikator>"));
}

/// Et år ført før Ekorn spurte, eller for hånd: gjennomgangen sier fra, og skattemeldingen
/// har ikke delen.
#[test]
fn gjennomgangen_sier_fra_naar_et_selskap_i_konsern_mangler_oversikten() {
    let selskap = yaml(KARI, DATTER);
    let vv = foer(&selskap, &[GEBYR, BANKRENTE], &[ANNET, SALDO]);
    let full = md(&vv);
    let start = full.find("## Rentebegrensning").unwrap();
    let slutt = start + full[start..].find("\n## ").unwrap() + 1;
    let uten = format!("{}{}", &full[..start], &full[slutt..]);
    let s = Selskap::les(&selskap).unwrap();
    let funn = ekorn_core::gjennomgang::rentebegrensningsfunn(&spor::sjekk(&uten, Some(&s)).unwrap(), Some(&s));
    assert_eq!(funn.len(), 1, "{funn:?}");
    assert!(funn[0].contains("Rentebegrensning"), "{funn:?}");
    assert!(ekorn_core::gjennomgang::rentebegrensningsfunn(&spor::sjekk(full, Some(&s)).unwrap(), Some(&s)).is_empty());
    assert!(!kontroller("uten oversikt", &config(&selskap, &uten)).skattemelding.contains("begrensningAvRentefradrag"));
}
