//! Et lån fra et annet selskap som gjøres opp, helt eller delvis, mot noe selskapet har til
//! gode hos långiveren: et utbytte långiveren har vedtatt, eller salgssum for aksjer långiveren
//! har kjøpt. Ingenting går over kontoen. Tallene er syntetiske.

use ekorn_core::modell::{Hendelse, KRONE};
use ekorn_core::spor::{les_regnskap, rapportert, sjekk, Selskap};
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
  annen_egenkapital: 490000
  andre_langsiktige_laan: 1000000
eierposter:
  - selskap: "Fjordheim Teknologi AS"
    org_nummer: "987654321"
    eierandel_prosent: 25
    kostpris: 1000000
  - selskap: "Bakke Invest AS"
    org_nummer: "912345678"
    eierandel_prosent: 10
    kostpris: 500000
laangivere:
  - selskap: "Fjordheim Teknologi AS"
    org_nummer: "987654321"
"#;

const BANK: &str = "dato,beskrivelse,belop\n2025-03-31,Gebyr nettbank,-300\n";

type Svarene<'a> = &'a [(&'a str, &'a str, &'a [(&'a str, &'a str)])];

/// Svarer på hvert spørsmål etter id-en, til veiviseren er ferdig, mangler et svar eller avviser et.
fn kjor(svar: Svarene) -> v::Veiviser {
    let mut g = Grunnlag { aar: 2025, selskap: Selskap::les(SELSKAP).unwrap(), bank: v::les_bankeksport(BANK, 2025).unwrap(), fjor_md: None, svar: Svarliste::default(), megler: None };
    let mut forrige = String::new();
    loop {
        let vv = v::kjor(&g).unwrap();
        let Some(s) = vv.neste.as_ref().filter(|s| s.feil.is_none()) else { return vv };
        let Some((_, valg, felt)) = svar.iter().find(|(id, _, _)| s.id == *id) else { return vv };
        if forrige == s.id {
            return vv;
        }
        forrige.clone_from(&s.id);
        g.svar.legg_til(Svar::ny(s, valg, felt));
    }
}

fn ferdig(vv: &v::Veiviser) -> &str {
    assert!(vv.utenfor.is_none(), "{:?}", vv.utenfor);
    assert!(vv.neste.is_none(), "venter på {:?}", vv.neste.as_ref().map(|s| (&s.id, &s.feil)));
    vv.regnskap_md.as_deref().expect("regnskapet er skrevet")
}

fn tall(md: &str, felt: &str) -> i64 {
    rapportert(&les_regnskap(md).unwrap()).into_iter().find(|(n, _)| *n == felt).unwrap_or_else(|| panic!("mangler {felt}")).1
}

fn rad(md: &str, start: &str) -> String {
    md.lines().find(|l| l.starts_with(&format!("| {start}"))).unwrap_or_else(|| panic!("mangler raden {start}:\n{md}")).to_string()
}

/// Regnskapet er også fixturet Python-utgaven av kontrollen kjører gjennom TLC.
fn fixtur(navn: &str, md: &str) {
    let fil = format!("{}/../../tests/fixtures/regnskap/{navn}", env!("CARGO_MANIFEST_DIR"));
    if std::env::var("EKORN_SKRIV_FIXTUR").is_ok() {
        std::fs::write(&fil, md).unwrap();
    }
    assert!(std::fs::read_to_string(&fil).is_ok_and(|f| f == md), "tests/fixtures/regnskap/{navn} er ikke lenger det veiviseren skriver. Skriv det på nytt med EKORN_SKRIV_FIXTUR=1.");
}

/// Fjordheim vedtok 200 000 kr i utbytte til selskapet i 2025 og gjorde det opp mot lånet.
/// Rentene for året, 25 000 kr, er lagt til lånet: 1 000 000 + 25 000 − 200 000 = 825 000.
const UTBYTTE: Svarene = &[
    ("fremfoert", "ingen", &[]),
    ("fjor", "ingen", &[]),
    ("kontoer", "nei", &[]),
    ("utenfor_ekorn", "utbytte_til_gode", &[("post0", "200000"), ("post1", "0")]),
    ("verdifall", "ja", &[]),
    ("selskapslaan", "oppgi", &[("renter", "25000"), ("motregnet_utbytte", "200000"), ("saldo", "825000")]),
    ("selskapslaan_vilkaar", "langsiktig", &[]),
    ("saldo", "oppgi", &[("belop", "19700")]),
    ("ubetalte", "ingen", &[]),
    ("skattefordel", "nei", &[]),
    ("utbytte", "ingen", &[]),
];

type Ett<'a> = (&'a str, &'a str, &'a [(&'a str, &'a str)]);

fn med<'a>(grunn: &[Ett<'a>], id: &str, valg: &'a str, felt: &'a [(&'a str, &'a str)]) -> Vec<Ett<'a>> {
    grunn.iter().map(|s| if s.0 == id { (s.0, valg, felt) } else { *s }).collect()
}

#[test]
fn utbytte_gjort_opp_mot_laanet_er_inntekt_og_mindre_gjeld() {
    let vv = kjor(UTBYTTE);
    let md = ferdig(&vv);
    let s = sjekk(md, Some(&Selskap::les(SELSKAP).unwrap())).unwrap();
    assert!(s.avvik.is_empty(), "{:?}", s.avvik);
    assert!(s.spor.iter().any(|p| p.hendelse == Hendelse::FordringMotregnet { belop: 200_000 * KRONE }), "{:?}", s.spor.iter().map(|p| &p.hendelse).collect::<Vec<_>>());
    // Utbyttet er inntekt, ingenting står til gode, og lånet er gått ned uten at banken er rørt.
    assert_eq!(tall(md, "utbytte_fra_datterselskap"), 200_000 * KRONE);
    assert_eq!(tall(md, "kortsiktige_fordringer"), 0);
    assert_eq!(tall(md, "andre_langsiktige_laan"), 825_000 * KRONE);
    assert_eq!(tall(md, "bankinnskudd"), 19_700 * KRONE);
    assert_eq!(tall(md, "rentekostnader"), 25_000 * KRONE);
    // Motregningen står både under lånet og under fordringene.
    assert!(rad(md, "Motregnet mot utbytte til gode").contains("-200 000"), "{}", rad(md, "Motregnet mot utbytte til gode"));
    assert!(rad(md, "Gjort opp mot lånet fra selskap (motregning)").contains("200 000"));
    assert!(rad(md, "Betalt inn i året").ends_with("| 0 |"), "{}", rad(md, "Betalt inn i året"));
    assert!(md.contains("gjort opp ved motregning"), "noten om lånet nevner ikke motregningen");
    // Avtalen om motregningen er påkrevd bilag.
    assert!(vv.bilag.iter().any(|k| k.id == "motregning" && k.paakrevd), "{:?}", vv.bilag.iter().map(|k| &k.id).collect::<Vec<_>>());
    fixtur("regnskap.motregning.2025.md", md);
}

/// Bakke Invest-aksjene er solgt til långiveren for 600 000 kr, og hele salgssummen er gjort
/// opp mot lånet. Salget er ført med gevinsten, og lånet er gått ned.
#[test]
fn salg_til_laangiveren_gjort_opp_mot_laanet() {
    let mut svar = med(UTBYTTE, "utenfor_ekorn", "salg_ubetalt", &[("solgt", "1"), ("kostpris", "500000"), ("salgssum", "600000")]);
    svar = med(&svar, "selskapslaan", "oppgi", &[("renter", "0"), ("motregnet_salgssum", "600000"), ("saldo", "400000")]);
    let vv = kjor(&svar);
    // Hele salgssummen er gjort opp, så spørsmålet om salgssum til gode 31.12 stilles ikke.
    assert!(vv.ferdige.iter().all(|f| f.id != "salgssum"));
    // Gjøres bare en del opp, spørres det om resten etter spørsmålet om lånet.
    let del = med(&svar, "selskapslaan", "oppgi", &[("renter", "0"), ("motregnet_salgssum", "400000"), ("saldo", "600000")]);
    let s = kjor(&del).neste.expect("spørsmålet om salgssummen som står igjen");
    assert!(s.id == "salgssum" && s.tekst.contains("200 000"), "{} {}", s.id, s.tekst);
    let md = ferdig(&vv);
    let s = sjekk(md, Some(&Selskap::les(SELSKAP).unwrap())).unwrap();
    assert!(s.avvik.is_empty(), "{:?}", s.avvik);
    assert!(s.spor.iter().any(|p| p.hendelse == Hendelse::SalgssumMotregnet { belop: 600_000 * KRONE }));
    assert_eq!(tall(md, "gevinst_ved_realisasjon_av_aksjer"), 100_000 * KRONE);
    assert_eq!(tall(md, "kortsiktige_fordringer"), 0);
    assert_eq!(tall(md, "andre_langsiktige_laan"), 400_000 * KRONE);
    assert_eq!(tall(md, "andre_aksjer"), 0);
    assert!(rad(md, "Motregnet mot salgssum til gode").contains("-600 000"));
}

/// Uten noe til gode finnes ikke feltene, og spørsmålet om lånet sier hvor en motregning
/// føres. Det som stoppet året før, stopper det fortsatt når oppgjøret var noe annet.
#[test]
fn uten_noe_til_gode_er_det_ingenting_aa_motregne() {
    let svar: Vec<_> = med(UTBYTTE, "utenfor_ekorn", "nei", &[]).into_iter().filter(|s| s.0 != "selskapslaan").collect();
    let s = kjor(&svar).neste.expect("spørsmålet om lånet");
    assert_eq!(s.id, "selskapslaan");
    let felt: Vec<&str> = s.valg.iter().find(|v| v.id == "oppgi").unwrap().felt.iter().map(|f| f.id.as_str()).collect();
    assert_eq!(felt, ["renter", "saldo"]);
    assert!(s.hjelp.iter().any(|h| h.contains("motregning") && h.contains("Det Ekorn ikke fører")), "{:?}", s.hjelp);
    let stopp = s.valg.iter().find(|v| v.id == "motregning").expect("valget som stopper året");
    assert!(stopp.utenfor && stopp.tekst.contains("ettergivelse"), "{}", stopp.tekst);
}

/// Med noe til gode kan en del gjøres opp mot lånet, men ikke mer enn det som står til gode.
#[test]
fn ikke_mer_enn_det_selskapet_har_til_gode() {
    // Sjekklista sier at en motregning føres, og hvilket svar som fører dit.
    let s = kjor(&UTBYTTE[..3]).neste.expect("sjekklista");
    assert!(s.id == "utenfor_ekorn" && s.hjelp.iter().any(|h| h.contains("motregning") && h.contains("Fjordheim Teknologi AS")), "{:?}", s.hjelp);
    let uten: Vec<_> = UTBYTTE.iter().copied().filter(|s| s.0 != "selskapslaan").collect();
    let s = kjor(&uten).neste.expect("spørsmålet om lånet");
    let felt: Vec<&str> = s.valg.iter().find(|v| v.id == "oppgi").unwrap().felt.iter().map(|f| f.id.as_str()).collect();
    assert_eq!(felt, ["renter", "motregnet_utbytte", "saldo"]);
    assert!(s.hjelp.iter().any(|h| h.contains("motregning") && h.contains("200 000")), "{:?}", s.hjelp);
    let vv = kjor(&med(UTBYTTE, "selskapslaan", "oppgi", &[("renter", "25000"), ("motregnet_utbytte", "200001"), ("saldo", "824999")]));
    let s = vv.neste.expect("svaret er avvist");
    assert!(s.id == "selskapslaan" && s.feil.as_deref().is_some_and(|f| f.contains("til gode")), "{:?}", s.feil);
    // En del: resten står til gode 31.12.
    let vv = kjor(&med(UTBYTTE, "selskapslaan", "oppgi", &[("renter", "25000"), ("motregnet_utbytte", "150000"), ("saldo", "875000")]));
    let md = ferdig(&vv);
    assert_eq!(tall(md, "kortsiktige_fordringer"), 50_000 * KRONE);
    assert_eq!(tall(md, "andre_langsiktige_laan"), 875_000 * KRONE);
    // Et tomt felt er ingen motregning: da stemmer ikke saldoen fra långiveren, og feilen sier hvor den oppgis.
    let vv = kjor(&med(UTBYTTE, "selskapslaan", "oppgi", &[("renter", "25000"), ("motregnet_utbytte", ""), ("saldo", "825000")]));
    let feil = vv.neste.and_then(|s| s.feil).expect("saldoen stemmer ikke");
    assert!(feil.contains("stemmer ikke") && feil.contains("motregning"), "{feil}");
}

/// Hele lånet kan gjøres opp, også rentene som er lagt til i året, men ikke mer enn det.
#[test]
fn hele_laanet_med_aarets_renter_kan_gjoeres_opp() {
    let svar = med(UTBYTTE, "utenfor_ekorn", "utbytte_til_gode", &[("post0", "1200000"), ("post1", "0")]);
    let vv = kjor(&med(&svar, "selskapslaan", "oppgi", &[("renter", "25000"), ("motregnet_utbytte", "1025001"), ("saldo", "0")]));
    let s = vv.neste.expect("svaret er avvist");
    assert!(s.id == "selskapslaan" && s.feil.as_deref().is_some_and(|f| f.contains("lånet er bare 1 025 000")), "{:?}", s.feil);
    let vv = kjor(&med(&svar, "selskapslaan", "oppgi", &[("renter", "25000"), ("motregnet_utbytte", "1025000"), ("saldo", "0")]));
    let md = ferdig(&vv);
    let s = sjekk(md, Some(&Selskap::les(SELSKAP).unwrap())).unwrap();
    assert!(s.avvik.is_empty(), "{:?}", s.avvik);
    assert_eq!(tall(md, "andre_langsiktige_laan"), 0);
    assert_eq!(tall(md, "kortsiktige_fordringer"), 175_000 * KRONE);
    assert_eq!(tall(md, "rentekostnader"), 25_000 * KRONE);
    assert!(rad(md, "**Lån fra selskap 31.12**").ends_with("| 0 |"));
    assert!(md.contains("Lånet fra Fjordheim Teknologi AS er gjort opp i 2025."), "noten om lånet");
}
