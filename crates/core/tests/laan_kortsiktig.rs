//! Et lån fra et annet selskap som skal betales tilbake innen ett år, eller som långiveren kan
//! kreve tilbake når som helst, står som kortsiktig gjeld. Fjorårets tall står der fjorårets
//! regnskap hadde lånet, også det året vilkårene endres (regnskapsloven § 6-6). Det samme
//! gjelder lånet fra aksjonær. Tallene er syntetiske.

use ekorn_core::dokumenter::{self as d, ConfigInn};
use ekorn_core::modell::KRONE;
use ekorn_core::spor::{self, Selskap};
use ekorn_core::veiviser::{self as v, Grunnlag, Svar, Svarliste, Veiviser};

mod brreg_skjema;
mod innsending_felles;

use innsending_felles::{kontroller, post, sum, underskjema};

/// Har lånt 1 000 000 kr av Långiver Eiendom AS, og eier 10 % av Fjordheim.
const SELSKAP: &str = r#"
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
  - selskap: "Fjordheim Teknologi AS"
    org_nummer: "987654321"
    eierandel_prosent: 10
    kostpris: 1000000
laangivere:
  - selskap: "Långiver Eiendom AS"
    org_nummer: "911111128"
"#;

/// Eier 25 % av Fjordheim (kostpris 50 000), 45 000 i banken og 50 000 i lån fra eieren.
const EKSEMPEL: &str = include_str!("../../../selskap.example.yaml");

type Felt<'a> = &'a [(&'a str, &'a str)];
type Svarene<'a> = &'a [(&'a str, &'a str, Felt<'a>)];

/// Fører et år. `svar` er (id eller tekst i banklinja, valg, felt); resten svares med det
/// vanlige. Spørsmålene som ble stilt, kommer tilbake sammen med veiviseren.
fn foer(aar: i32, selskap: &str, linjer: &[(&str, &str, i64)], fjor: Option<&str>, svar: Svarene) -> (Veiviser, Vec<String>) {
    let bank = linjer.iter().fold("dato,beskrivelse,belop\n".to_string(), |b, (dato, tekst, belop)| b + &format!("{aar}-{dato},{tekst},{belop}\n"));
    let mut g = Grunnlag { aar, selskap: Selskap::les(selskap).unwrap(), bank: v::les_bankeksport(&bank, aar).unwrap(), fjor_md: fjor.map(str::to_string), svar: Svarliste::default(), megler: None };
    let mut stilt = Vec::new();
    for _ in 0..60 {
        let vv = v::kjor(&g).unwrap();
        let Some(s) = vv.neste.clone() else { return (vv, stilt) };
        assert!(s.feil.is_none(), "{}: {:?}", s.id, s.feil);
        stilt.push(s.id.clone());
        let mitt = svar.iter().find(|(id, _, _)| s.id == *id || s.gjelder.contains(id));
        let (valg, felt): (&str, Vec<(&str, &str)>) = match (mitt, s.id.as_str()) {
            (Some((_, "stopp", _)), _) => return (vv, stilt),
            (Some((_, valg, felt)), _) => (valg, felt.to_vec()),
            (None, "fremfoert" | "fjor" | "ubetalte" | "utbytte") => ("ingen", vec![]),
            (None, "fremfoert_kontroll") => ("stemmer", vec![]),
            (None, "kontoer" | "utenfor_ekorn" | "skattefordel") => ("nei", vec![]),
            (None, "verdifall") => ("ja", vec![]),
            (None, "utbytte_aapning") => ("foer", vec![]),
            (None, "rentebegrensning") => ("annet", vec![("navn", "Konsernregnskap AS"), ("org_nummer", "911111128")]),
            (None, _) => panic!("ubesvart: {} {}", s.id, s.tekst),
        };
        g.svar.legg_til(Svar::ny(&s, valg, &felt));
    }
    panic!("veiviseren ble ikke ferdig");
}

fn md(vv: &Veiviser) -> &str {
    vv.regnskap_md.as_deref().unwrap_or_else(|| panic!("ikke ferdig: {:?}", vv.utenfor))
}

/// Raden i balansen som begynner med `navn`, som (i år, i fjor) i kroner.
fn rad(md: &str, navn: &str) -> Option<(i64, i64)> {
    let linje = md.lines().find(|l| l.starts_with(&format!("| {navn} |")))?;
    let tall: Vec<i64> = linje.split('|').skip(2).take(2).map(|c| c.replace([' ', '\u{a0}'], "").replace('−', "-").parse().unwrap()).collect();
    Some((tall[0], tall[1]))
}

/// Kontrollen går gjennom, og lånet i `felt` er det samme hvilken linje det står på.
fn kontrollert(md: &str, selskap: &str, felt: &str, kroner: i64) {
    let s = Selskap::les(selskap).unwrap();
    let sjekk = spor::sjekk(md, Some(&s)).unwrap();
    assert!(sjekk.avvik.is_empty(), "{:?}", sjekk.avvik);
    let r = spor::rapportert(&spor::les_regnskap(md).unwrap());
    assert_eq!(r.iter().find(|(n, _)| *n == felt).map(|(_, v)| *v), Some(kroner * KRONE));
}

/// Gjelden i tallgrunnlaget til innsendingen: (langsiktig linje, annen kortsiktig gjeld) for
/// året og for fjoråret.
fn i_config(md: &str, selskap: &str, linje: &str) -> [(i64, i64); 2] {
    let config = d::config(md, selskap, &ConfigInn { formuesverdi_aksjer: Some(0), ..Default::default() }).unwrap();
    let (i_aar, i_fjor) = config.split_once("foregaaende_aar:").unwrap_or((&config, ""));
    let les = |del: &str, felt: &str| del.lines().find_map(|l| l.trim().strip_prefix(&format!("{felt}: "))).map_or(0, |t| t.trim().parse::<f64>().unwrap() as i64);
    [(les(i_aar, linje), les(i_aar, "annen_kortsiktig_gjeld")), (les(i_fjor, linje), les(i_fjor, "annen_kortsiktig_gjeld"))]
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

const GEBYR: (&str, &str, i64) = ("03-31", "Gebyr nettbank", -300);
const OPPGI: (&str, &str, Felt) = ("selskapslaan", "oppgi", &[("renter", "25000"), ("saldo", "1025000")]);
const LANG: (&str, &str, Felt) = ("selskapslaan_vilkaar", "langsiktig", &[]);
const KORT: (&str, &str, Felt) = ("selskapslaan_vilkaar", "kortsiktig", &[]);
const SALDO: (&str, &str, Felt) = ("saldo", "oppgi", &[("belop", "19700")]);

/// Regnskapet er også fixturet Python-utgaven av kontrollen kjører gjennom TLC.
fn fixtur(navn: &str, md: &str) {
    let fil = format!("{}/../../tests/fixtures/regnskap/{navn}", env!("CARGO_MANIFEST_DIR"));
    if std::env::var("EKORN_SKRIV_FIXTUR").is_ok() {
        std::fs::write(&fil, md).unwrap();
    }
    assert!(std::fs::read_to_string(&fil).is_ok_and(|f| f == md), "tests/fixtures/regnskap/{navn} er ikke lenger det veiviseren skriver. Skriv det på nytt med EKORN_SKRIV_FIXTUR=1.");
}

#[test]
fn et_laan_som_kan_kreves_tilbake_staar_som_kortsiktig_gjeld() {
    let (vv, stilt) = foer(2025, SELSKAP, &[GEBYR], None, &[OPPGI, KORT, SALDO]);
    assert!(stilt.iter().any(|s| s == "selskapslaan_vilkaar"), "{stilt:?}");
    let md = md(&vv);
    assert_eq!(rad(md, "Lån fra selskap (kortsiktig)"), Some((1_025_000, 1_000_000)), "{md}");
    assert_eq!(rad(md, "Andre langsiktige lån"), None, "{md}");
    // Under kortsiktig gjeld: etter avsatt utbytte.
    let rader: Vec<&str> = md.lines().skip_while(|l| !l.starts_with("| Avsatt utbytte")).take(2).collect();
    assert!(rader[1].starts_with("| Lån fra selskap (kortsiktig)"), "{rader:?}");
    kontrollert(md, SELSKAP, "andre_langsiktige_laan", 1_025_000);
    assert_eq!(i_config(md, SELSKAP, "andre_langsiktige_laan"), [(0, 1_025_000), (0, 1_000_000)]);
    assert_eq!(saft_konto(md, SELSKAP, "2290"), ("kortsiktigGjeld".into(), "2990".into()));
    assert!(md.contains("kan kreves tilbake når som helst eller skal betales innen ett år, og står som kortsiktig gjeld"), "{md}");
}

/// Gjennomgangen til regnskapsføreren kaller lånet det det er i balansen.
#[test]
fn gjennomgangen_viser_laanet_som_kortsiktig() {
    let (vv, _) = foer(2025, SELSKAP, &[GEBYR], None, &[OPPGI, KORT, SALDO]);
    let mappe = tempfile::tempdir().unwrap();
    std::fs::write(mappe.path().join("selskap.yaml"), SELSKAP).unwrap();
    std::fs::create_dir(mappe.path().join("2025")).unwrap();
    std::fs::write(mappe.path().join("2025/regnskap.md"), md(&vv)).unwrap();
    let tekst = ekorn_core::gjennomgang::bygg(mappe.path(), 2025, "2026-01-15").unwrap().tekst;
    assert!(tekst.contains("| Lån fra selskap (kortsiktig) | 1 025 000 kr |"), "{tekst}");
    assert!(!tekst.contains("| Andre langsiktige lån | 1 025 000 kr |"), "{tekst}");
}

#[test]
fn et_laan_som_loeper_lenger_staar_som_foer() {
    let (vv, _) = foer(2025, SELSKAP, &[GEBYR], None, &[OPPGI, LANG, SALDO]);
    let md = md(&vv);
    assert_eq!(rad(md, "Andre langsiktige lån"), Some((1_025_000, 1_000_000)), "{md}");
    assert_eq!(rad(md, "Lån fra selskap (kortsiktig)"), None);
    assert_eq!(i_config(md, SELSKAP, "andre_langsiktige_laan"), [(1_025_000, 0), (1_000_000, 0)]);
    assert_eq!(saft_konto(md, SELSKAP, "2290"), ("langsiktigGjeld".into(), "2290".into()));
    assert!(md.contains("Lånet skal ikke betales tilbake innen ett år, og står som langsiktig gjeld."), "{md}");
}

/// Året lånet blir kortsiktig, viser fjorårskolonnen lånet der fjorårets regnskap hadde det.
#[test]
fn aaret_laanet_blir_kortsiktig_staar_fjoraarets_tall_der_det_sto() {
    let (ett, _) = foer(2025, SELSKAP, &[GEBYR], None, &[OPPGI, LANG, SALDO]);
    let (to, _) = foer(2026, SELSKAP, &[GEBYR], Some(md(&ett)), &[("selskapslaan", "oppgi", &[("renter", "25000"), ("saldo", "1050000")]), KORT, ("saldo", "oppgi", &[("belop", "19400")])]);
    let md = md(&to);
    assert_eq!(rad(md, "Andre langsiktige lån"), Some((0, 1_025_000)), "{md}");
    assert_eq!(rad(md, "Lån fra selskap (kortsiktig)"), Some((1_050_000, 0)), "{md}");
    kontrollert(md, SELSKAP, "andre_langsiktige_laan", 1_050_000);
    assert_eq!(i_config(md, SELSKAP, "andre_langsiktige_laan"), [(0, 1_050_000), (1_025_000, 0)]);
    assert_eq!(saft_konto(md, SELSKAP, "2290"), ("kortsiktigGjeld".into(), "2990".into()));
    fixtur("regnskap.selskapslaan-kortsiktig.2026.md", md);
}

/// Filene som sendes inn det året lånet blir kortsiktig: lånet er annen kortsiktig gjeld i år,
/// og fjorårets tall står under langsiktig gjeld, som i fjorårets årsregnskap.
#[test]
fn innsendingen_har_laanet_som_annen_kortsiktig_gjeld() {
    let (ett, _) = foer(2025, SELSKAP, &[GEBYR], None, &[OPPGI, LANG, SALDO]);
    let (to, _) = foer(2026, SELSKAP, &[GEBYR], Some(md(&ett)), &[("selskapslaan", "oppgi", &[("renter", "25000"), ("saldo", "1050000")]), KORT, ("saldo", "oppgi", &[("belop", "19400")])]);
    let config = d::config(md(&to), SELSKAP, &ConfigInn { formuesverdi_aksjer: Some(1_000_000), ..Default::default() }).unwrap();
    let b = kontroller("kortsiktig lån fra selskap", &config);
    let ns = &b.naeringsspesifikasjon;
    assert_eq!((post(ns, "2990"), post(ns, "2290")), (Some(1_050_000), None));
    assert_eq!((sum(ns, "sumKortsiktigGjeld"), sum(ns, "sumLangsiktigGjeld")), (1_050_000, 0));
    let x = underskjema(&config);
    assert!(x.contains(r#"<beskrivelse orid="29040">Annen kortsiktig gjeld</beskrivelse><aarets orid="236">1050000</aarets><fjoraarets orid="7182">0</fjoraarets>"#), "{x}");
    assert!(x.contains(r#"<beskrivelse orid="29036">Andre langsiktige lån</beskrivelse><aarets orid="242">0</aarets><fjoraarets orid="7155">1025000</fjoraarets>"#), "{x}");
    assert!(x.contains(r#"<sumKortsiktigGjeld><aarets orid="85">1050000</aarets><fjoraarets orid="7183">0</fjoraarets>"#), "{x}");
    assert!(x.contains(r#"<sumLangsiktigGjeld><aarets orid="86">0</aarets><fjoraarets orid="7156">1025000</fjoraarets>"#), "{x}");
}

/// Og den andre veien: et lån som var kortsiktig, og som nå løper lenger enn ett år.
#[test]
fn aaret_laanet_blir_langsiktig_staar_fjoraarets_tall_som_kortsiktig() {
    let (ett, _) = foer(2025, SELSKAP, &[GEBYR], None, &[OPPGI, KORT, SALDO]);
    let (to, _) = foer(2026, SELSKAP, &[GEBYR], Some(md(&ett)), &[("selskapslaan", "oppgi", &[("renter", "25000"), ("saldo", "1050000")]), LANG, ("saldo", "oppgi", &[("belop", "19400")])]);
    let md = md(&to);
    assert_eq!(rad(md, "Andre langsiktige lån"), Some((1_050_000, 0)), "{md}");
    assert_eq!(rad(md, "Lån fra selskap (kortsiktig)"), Some((0, 1_025_000)), "{md}");
    kontrollert(md, SELSKAP, "andre_langsiktige_laan", 1_050_000);
    assert_eq!(i_config(md, SELSKAP, "andre_langsiktige_laan"), [(1_050_000, 0), (0, 1_025_000)]);
    assert_eq!(saft_konto(md, SELSKAP, "2290"), ("langsiktigGjeld".into(), "2290".into()));
}

/// Lånet fra aksjonær følger samme regel: fjorårets tall står der det sto i fjor.
#[test]
fn laanet_fra_eieren_som_blir_kortsiktig_staar_som_langsiktig_i_fjoraarskolonnen() {
    let saldo: (&str, &str, Felt) = ("saldo", "oppgi", &[("belop", "45000")]);
    let (ett, _) = foer(2025, EKSEMPEL, &[], None, &[("laan", "langsiktig", &[]), saldo]);
    assert_eq!(rad(md(&ett), "Lån fra aksjonær"), Some((50_000, 50_000)));
    let (to, _) = foer(2026, EKSEMPEL, &[], Some(md(&ett)), &[("laan", "kortsiktig", &[]), saldo]);
    let md = md(&to);
    assert_eq!(rad(md, "Lån fra aksjonær"), Some((0, 50_000)), "{md}");
    assert_eq!(rad(md, "Lån fra aksjonær (kortsiktig)"), Some((50_000, 0)), "{md}");
    kontrollert(md, EKSEMPEL, "laan_fra_aksjonaer", 50_000);
    assert_eq!(i_config(md, EKSEMPEL, "laan_fra_aksjonaer"), [(0, 50_000), (50_000, 0)]);
    assert_eq!(saft_konto(md, EKSEMPEL, "2250"), ("kortsiktigGjeld".into(), "2910".into()));
}

/// Er begge lånene kortsiktige, er annen kortsiktig gjeld summen av dem.
#[test]
fn to_kortsiktige_laan_legges_sammen_i_innsendingen() {
    let selskap = SELSKAP.replace("annen_egenkapital: -10000", "annen_egenkapital: -60000\n  laan_fra_aksjonaer: 50000");
    let (vv, _) = foer(2025, &selskap, &[GEBYR], None, &[("laan", "kortsiktig", &[]), OPPGI, KORT, SALDO]);
    let md = md(&vv);
    assert_eq!(rad(md, "Lån fra aksjonær (kortsiktig)"), Some((50_000, 50_000)), "{md}");
    assert_eq!(rad(md, "Lån fra selskap (kortsiktig)"), Some((1_025_000, 1_000_000)), "{md}");
    assert_eq!(i_config(md, &selskap, "andre_langsiktige_laan"), [(0, 1_075_000), (0, 1_050_000)]);
    assert_eq!(i_config(md, &selskap, "laan_fra_aksjonaer")[0].0, 0);
}

/// I næringsspesifikasjonen har gjeld til personlige eiere sin egen kode, også når den er
/// kortsiktig (2910 i Skatteetatens kodeliste), slik SAF-T-fila alt har. Lånet fra et annet
/// selskap er annen kortsiktig gjeld (2990).
#[test]
fn naeringsspesifikasjonen_skiller_laanet_fra_eieren_fra_annen_kortsiktig_gjeld() {
    let selskap = SELSKAP.replace("annen_egenkapital: -10000", "annen_egenkapital: -60000\n  laan_fra_aksjonaer: 50000");
    let (vv, _) = foer(2025, &selskap, &[GEBYR], None, &[("laan", "kortsiktig", &[]), OPPGI, KORT, SALDO]);
    let config = d::config(md(&vv), &selskap, &ConfigInn { formuesverdi_aksjer: Some(1_000_000), ..Default::default() }).unwrap();
    let ns = kontroller("to kortsiktige lån", &config).naeringsspesifikasjon;
    assert_eq!((post(&ns, "2910"), post(&ns, "2990")), (Some(50_000), Some(1_025_000)));
    assert_eq!((post(&ns, "2250"), post(&ns, "2290")), (None, None));
    assert_eq!(sum(&ns, "sumKortsiktigGjeld"), 1_075_000);
    // Bare lånet fra eieren: ingenting står som annen kortsiktig gjeld.
    let (vv, _) = foer(2025, EKSEMPEL, &[], None, &[("laan", "kortsiktig", &[]), ("saldo", "oppgi", &[("belop", "45000")])]);
    let config = d::config(md(&vv), EKSEMPEL, &ConfigInn { formuesverdi_aksjer: Some(60_000), ..Default::default() }).unwrap();
    let ns = kontroller("kortsiktig lån fra eieren", &config).naeringsspesifikasjon;
    assert_eq!((post(&ns, "2910"), post(&ns, "2990"), post(&ns, "2250")), (Some(50_000), None, None));
    // Et langsiktig lån fra eieren står som før.
    let (vv, _) = foer(2025, EKSEMPEL, &[], None, &[("laan", "langsiktig", &[]), ("saldo", "oppgi", &[("belop", "45000")])]);
    let config = d::config(md(&vv), EKSEMPEL, &ConfigInn { formuesverdi_aksjer: Some(60_000), ..Default::default() }).unwrap();
    let ns = kontroller("langsiktig lån fra eieren", &config).naeringsspesifikasjon;
    assert_eq!((post(&ns, "2910"), post(&ns, "2990"), post(&ns, "2250")), (None, None, Some(50_000)));
}

/// Er en av eierne et selskap, er lånet fra aksjonær ikke gjeld til personlige eiere. Da står
/// det som annen gjeld i næringsspesifikasjonen (2290 eller 2990), slik SAF-T-fila har det.
/// Hver kode står bare én gang, så lånet fra et annet selskap legges til samme post.
#[test]
fn laan_fra_en_eier_som_er_et_selskap_er_annen_gjeld_i_naeringsspesifikasjonen() {
    let selskap = SELSKAP
        .replace("annen_egenkapital: -10000", "annen_egenkapital: -60000\n  laan_fra_aksjonaer: 50000")
        .replace("    fodselsnummer: \"24847799354\"\n", "    org_nummer: \"999888777\"\n");
    assert!(selskap.contains("org_nummer: \"999888777\"") && !selskap.contains("fodselsnummer"));
    let ns = |laan: &str, vilkaar: (&str, &str, Felt)| {
        let (vv, _) = foer(2025, &selskap, &[GEBYR], None, &[("laan", laan, &[]), OPPGI, vilkaar, SALDO]);
        let config = d::config(md(&vv), &selskap, &ConfigInn { formuesverdi_aksjer: Some(1_000_000), ..Default::default() }).unwrap();
        (kontroller("eier som er et selskap", &config).naeringsspesifikasjon, saft_konto(md(&vv), &selskap, "2250"))
    };
    let (langt, saft) = ns("langsiktig", LANG);
    assert_eq!((post(&langt, "2250"), post(&langt, "2290"), post(&langt, "2910"), post(&langt, "2990")), (None, Some(1_075_000), None, None));
    assert_eq!(saft, ("langsiktigGjeld".into(), "2290".into()));
    let (kort, saft) = ns("kortsiktig", KORT);
    assert_eq!((post(&kort, "2250"), post(&kort, "2290"), post(&kort, "2910"), post(&kort, "2990")), (None, None, None, Some(1_075_000)));
    assert_eq!(saft, ("kortsiktigGjeld".into(), "2990".into()));
}

/// Er lånet betalt ned til null, er det ingenting å spørre om.
#[test]
fn et_laan_som_er_betalt_ned_faar_ikke_spoersmaalet() {
    let selskap = SELSKAP.replace("bankinnskudd: 20000", "bankinnskudd: 1100000").replace("annen_egenkapital: -10000", "annen_egenkapital: 1070000");
    let (vv, stilt) = foer(2025, &selskap, &[("06-30", "Långiver Eiendom AS", -1_000_000)], None, &[("Långiver Eiendom AS", "selskapslaan_ned", &[]), ("selskapslaan", "oppgi", &[("renter", "0"), ("saldo", "0")]), ("saldo", "oppgi", &[("belop", "100000")])]);
    assert!(!stilt.iter().any(|s| s == "selskapslaan_vilkaar"), "{stilt:?}");
    assert_eq!(rad(md(&vv), "Andre langsiktige lån"), Some((0, 1_000_000)), "{}", md(&vv));
}

/// Svaret som stoppet året for et kortsiktig lån, finnes ikke lenger: vilkårene har sitt eget
/// spørsmål, med hjemmelen for at et lån med avdrag kan stå som langsiktig i sin helhet.
#[test]
fn kortsiktig_stopper_ikke_lenger_aaret() {
    let (vv, _) = foer(2025, SELSKAP, &[GEBYR], None, &[("selskapslaan", "stopp", &[])]);
    let s = vv.neste.unwrap();
    assert!(!s.valg.iter().any(|v| v.id == "kortsiktig"), "{:?}", s.valg.iter().map(|v| &v.id).collect::<Vec<_>>());
    let (vv, _) = foer(2025, SELSKAP, &[GEBYR], None, &[OPPGI, ("selskapslaan_vilkaar", "stopp", &[])]);
    let s = vv.neste.unwrap();
    assert!(s.tekst.contains("Långiver Eiendom AS") && s.tekst.contains("1 025 000"), "{}", s.tekst);
    assert_eq!(s.valg.iter().map(|v| v.id.as_str()).collect::<Vec<_>>(), ["langsiktig", "kortsiktig"]);
    assert!(s.valg.iter().all(|v| !v.utenfor));
    assert!(s.lov.iter().any(|l| l == "rskl 5-13"), "{:?}", s.lov);
    // Ekorn har ikke fjorårets regnskap dette året, og sier hva det betyr for fjorårskolonnen.
    assert!(s.hjelp.iter().any(|h| h.contains("fjorårets")), "{:?}", s.hjelp);
}
