//! Et år med konto hos megler, ført med veiviseren: fra bankeksporten og fila fra megleren
//! til et regnskap som går gjennom kontrollen. Tallene er syntetiske.

use ekorn_core::megler::les_megler;
use ekorn_core::spor::{sjekk, Selskap};
use ekorn_core::veiviser::{self as v, Grunnlag, Svar, Svarliste};

const SELSKAP: &str = r#"
selskap:
  navn: "Test Holding AS"
  org_nummer: "999999999"
  aksjekapital: 30000
aksjonaerer:
  - navn: "Kari Eier"
    antall_aksjer: 100
aapningsbalanse:
  bankinnskudd: 100000
  annen_egenkapital: 70000
"#;

const BANK: &str = "dato,beskrivelse,belop\n2026-02-01,Til Nordnet,-50000\n2026-03-31,Gebyr nettbank,-300\n2026-11-02,Fra Nordnet,5000\n";
const MEGLER: &str = "dato;type;verdipapir;isin;antall;belop
2026-02-02;innskudd;;;;50000
2026-02-03;kjop;Equinor;NO0010096985;100;30029
2026-05-20;utbytte;Equinor;NO0010096985;;400
2026-06-30;gebyr;;;;99
2026-09-01;salg;Equinor;NO0010096985;40;13000
2026-11-01;uttak;;;;5000
";

type Svarene<'a> = &'a [(&'a str, &'a str, &'a [(&'a str, &'a str)])];

/// Svarene for 2026: 60 Equinor står igjen, verdt 15 000 kr, og 28 272 kr står på kontoen hos megleren.
const SVAR_2026: Svarene = &[
    ("fremfoert", "ingen", &[]),
    ("fjor", "ingen", &[]),
    ("kontoer", "nei", &[]),
    ("utenfor_ekorn", "nei", &[]), ("verdifall", "ja", &[]),
    ("megler_papirer", "ja", &[]),
    ("megler_saldo", "oppgi", &[("belop", "28272")]),
    ("markedsverdi", "oppgi", &[("NO0010096985", "15000")]),
    ("saldo", "oppgi", &[("belop", "54700")]),
    ("ubetalte", "ingen", &[]),
    ("utbytte", "ingen", &[]),
];

fn grunnlag(aar: i32, selskap: &str, bank: &str, megler: Option<&str>, fjor: Option<&str>) -> Grunnlag {
    Grunnlag { aar, selskap: Selskap::les(selskap).unwrap(), bank: v::les_bankeksport(bank, aar).unwrap(), fjor_md: fjor.map(str::to_string), svar: Svarliste::default(), megler: megler.map(|m| les_megler(m, aar).unwrap()) }
}

/// Svarer på hvert spørsmål etter id-en, til veiviseren er ferdig eller mangler et svar.
fn kjor(g: &mut Grunnlag, svar: Svarene) -> v::Veiviser {
    loop {
        let vv = v::kjor(g).unwrap();
        let Some(s) = vv.neste.as_ref().filter(|s| s.feil.is_none()) else { return vv };
        let Some((_, valg, felt)) = svar.iter().find(|(id, _, _)| s.id == *id) else { return vv };
        g.svar.legg_til(Svar::ny(s, valg, felt));
    }
}

fn ferdig(vv: &v::Veiviser) -> &str {
    assert!(vv.utenfor.is_none(), "{:?}", vv.utenfor);
    assert!(vv.neste.is_none(), "venter på {:?}", vv.neste.as_ref().map(|s| (&s.id, &s.feil)));
    vv.regnskap_md.as_deref().expect("regnskapet er skrevet")
}

fn rad(md: &str, start: &str) -> String {
    md.lines().find(|l| l.starts_with(&format!("| {start}"))).unwrap_or_else(|| panic!("mangler raden {start}:\n{md}")).to_string()
}

#[test]
fn et_aar_med_kjoep_salg_utbytte_og_nedskrivning() {
    let mut g = grunnlag(2026, SELSKAP, BANK, Some(MEGLER), None);
    let vv = kjor(&mut g, SVAR_2026);
    let md = ferdig(&vv);
    // 40 av 100 aksjer solgt: kostpris 12 011,60 kr, gevinst 988,40 kr. De 60 som står igjen
    // kostet 18 017,40 kr og er verdt 15 000 kr: 3 017,40 kr skrives ned.
    assert_eq!(rad(md, "Markedsbaserte aksjer"), "| Markedsbaserte aksjer | 15 000 | 0 |");
    assert_eq!(rad(md, "Innskudd hos megler |"), "| Innskudd hos megler | 28 272 | 0 |");
    assert_eq!(rad(md, "Bankinnskudd"), "| Bankinnskudd | 54 700 | 100 000 |");
    assert_eq!(rad(md, "Gevinst ved realisasjon"), "| Gevinst ved realisasjon av aksjer | 988,40 | 0 |");
    assert_eq!(rad(md, "Nedskrivning av finansielle eiendeler"), "| Nedskrivning av finansielle eiendeler | 3 017,40 | 0 |");
    assert_eq!(rad(md, "Utbytte fra andre aksjer"), "| Utbytte fra andre aksjer | 400 | 0 |");
    assert_eq!(rad(md, "Andre driftskostnader"), "| Andre driftskostnader | 399 | 0 |");
    assert_eq!(rad(md, "**Årsresultat**"), "| **Årsresultat** | -2 028 | 0 |");
    assert_eq!(rad(md, "**Sum eiendeler**"), "| **Sum eiendeler** | 97 972 | 100 000 |");
    assert_eq!(rad(md, "NO0010096985 | Equinor | 2026-02-03"), "| NO0010096985 | Equinor | 2026-02-03 | 60 | 18 017,40 |");
    // Nedskrivningen gir ikke fradrag: underskuddet er gebyrene minus 3 % av utbyttet.
    assert_eq!(rad(md, "**Underskudd til fremføring neste år**"), "| **Underskudd til fremføring neste år** | 387 |");
    // Regnskapet går gjennom den samme kontrollen som `ekorn sjekk`.
    let s = sjekk(md, Some(&g.selskap)).unwrap();
    assert!(s.avvik.is_empty(), "{:?}", s.avvik);
    // Overføringene står én gang, med datoen hos megleren, og linjene fra megleren har egne bilagsnumre.
    assert_eq!(md.matches("Overføring til konto hos megler").count(), 1);
    assert!(md.contains("| 2026-02-02 | Til Nordnet | -50 000 | Overføring til konto hos megler |"), "{md}");
    assert!(s.spor.iter().any(|p| p.bilag == "Megler 2026 nr. 1"));
    // Hver linje fra megleren er et steg Ekorn har ført selv, og oppgaven fra megleren er påkrevd bilag.
    assert_eq!(vv.ferdige.iter().filter(|f| f.id.starts_with("megler-") && f.automatisk).count(), 6);
    assert!(vv.bilag.iter().any(|b| b.paakrevd && b.dokument.contains("megleren") && b.dokument.contains("31.12.2026")), "{:?}", vv.bilag);
}

#[test]
fn neste_aar_starter_fra_beholdningen_i_fjoraarets_regnskap() {
    let mut g = grunnlag(2026, SELSKAP, BANK, Some(MEGLER), None);
    let fjor = ferdig(&kjor(&mut g, SVAR_2026)).to_string();
    // I 2027 selges resten for 20 000 kr. Kostprisen var 18 017,40 kr: gevinst 1 982,60 kr,
    // og nedskrivningen på 3 017,40 kr går ut.
    let megler = "dato;type;verdipapir;isin;antall;belop\n2027-03-01;salg;Equinor;NO0010096985;60;20000\n";
    let mut g = grunnlag(2027, SELSKAP, "dato,beskrivelse,belop\n2027-03-31,Gebyr nettbank,-300\n", Some(megler), Some(&fjor));
    let vv = kjor(&mut g, &[("kontoer", "nei", &[]), ("utenfor_ekorn", "nei", &[]), ("verdifall", "ja", &[]), ("megler_papirer", "ja", &[]), ("megler_saldo", "oppgi", &[("belop", "48272")]), ("saldo", "oppgi", &[("belop", "54400")]), ("ubetalte", "ingen", &[]), ("utbytte", "ingen", &[])]);
    let md = ferdig(&vv);
    assert_eq!(rad(md, "Markedsbaserte aksjer"), "| Markedsbaserte aksjer | 0 | 15 000 |");
    assert_eq!(rad(md, "Innskudd hos megler |"), "| Innskudd hos megler | 48 272 | 28 272 |");
    assert_eq!(rad(md, "Gevinst ved realisasjon"), "| Gevinst ved realisasjon av aksjer | 1 982,60 | 988,40 |");
    assert_eq!(rad(md, "Reversering av nedskrivning"), "| Reversering av nedskrivning av finansielle eiendeler | 3 017,40 | 0 |");
    assert_eq!(rad(md, "**Årsresultat**"), "| **Årsresultat** | 4 700 | -2 028 |");
    assert!(sjekk(md, Some(&g.selskap)).unwrap().avvik.is_empty());
}

#[test]
fn et_aar_uten_megler_er_som_foer() {
    let mut g = grunnlag(2026, SELSKAP, "dato,beskrivelse,belop\n2026-03-31,Gebyr nettbank,-300\n", None, None);
    let vv = kjor(&mut g, &[("fremfoert", "ingen", &[]), ("fjor", "ingen", &[]), ("kontoer", "nei", &[]), ("utenfor_ekorn", "nei", &[]), ("verdifall", "ja", &[]), ("saldo", "oppgi", &[("belop", "99700")]), ("ubetalte", "ingen", &[]), ("utbytte", "ingen", &[])]);
    let md = ferdig(&vv).to_lowercase();
    assert!(!md.contains("megler") && !md.contains("markedsbaserte") && !md.contains("børsnoterte"), "{md}");
}

#[test]
fn et_innskudd_hos_megleren_maa_finnes_i_banken() {
    let g = grunnlag(2026, SELSKAP, "dato,beskrivelse,belop\n2026-03-31,Gebyr nettbank,-300\n", Some(MEGLER), None);
    let feil = v::kjor(&g).unwrap_err();
    assert!(feil.contains("50 000") && feil.contains("bankeksporten"), "{feil}");
    // Mer enn fem dager unna er ikke samme overføring.
    let g = grunnlag(2026, SELSKAP, &BANK.replace("2026-02-01,Til Nordnet", "2026-01-20,Til Nordnet"), Some(MEGLER), None);
    assert!(v::kjor(&g).is_err());
}

#[test]
fn en_overfoering_i_banken_som_ikke_staar_hos_megleren_stopper_aaret() {
    let bank = format!("{BANK}2026-12-30,Til Nordnet,-7000\n");
    let mut g = grunnlag(2026, SELSKAP, &bank, Some(MEGLER), None);
    let vv = kjor(&mut g, &[("fremfoert", "ingen", &[]), ("fjor", "ingen", &[])]);
    let s = vv.neste.expect("linja må besvares");
    let megler = s.valg.iter().find(|v| v.id == "megler").expect("valget megler");
    assert!(megler.utenfor && megler.forklaring.contains("fila fra megleren"), "{}", megler.forklaring);
}

#[test]
fn kjoep_uten_penger_paa_kontoen_hos_megleren_stopper() {
    let megler = MEGLER.replace("2026-02-03;kjop;Equinor;NO0010096985;100;30029", "2026-02-03;kjop;Equinor;NO0010096985;100;50001");
    let mut g = grunnlag(2026, SELSKAP, BANK, Some(&megler), None);
    g.svar.0.clear();
    let feil = loop {
        match v::kjor(&g) {
            Err(feil) => break feil,
            Ok(vv) => {
                let s = vv.neste.expect("skulle stoppet");
                g.svar.legg_til(Svar::ny(&s, "ingen", &[]));
            }
        }
    };
    assert!(feil.contains("50 000") && feil.contains("megleren"), "{feil}");
}

#[test]
fn saldoen_og_markedsverdien_kontrolleres() {
    let mut g = grunnlag(2026, SELSKAP, BANK, Some(MEGLER), None);
    let feil_saldo: Svarene = &[("fremfoert", "ingen", &[]), ("fjor", "ingen", &[]), ("kontoer", "nei", &[]), ("utenfor_ekorn", "nei", &[]), ("verdifall", "ja", &[]), ("megler_papirer", "ja", &[]), ("megler_saldo", "oppgi", &[("belop", "28000")])];
    let vv = kjor(&mut g, feil_saldo);
    let s = vv.neste.unwrap();
    assert_eq!(s.id, "megler_saldo");
    assert!(s.feil.as_deref().is_some_and(|f| !f.contains("28 272")), "feilen skal ikke røpe tallet: {:?}", s.feil);
    // Uten en verdi for det selskapet eier, føres ikke året.
    let mut g = grunnlag(2026, SELSKAP, BANK, Some(MEGLER), None);
    let uten_verdi: Vec<_> = SVAR_2026.iter().map(|s| if s.0 == "markedsverdi" { ("markedsverdi", "oppgi", &[][..]) } else { *s }).collect();
    let vv = kjor(&mut g, &uten_verdi);
    assert_eq!(vv.neste.as_ref().map(|s| (s.id.as_str(), s.feil.is_some())), Some(("markedsverdi", true)));
}

#[test]
fn fond_og_annet_enn_aksjer_stopper_aaret() {
    let mut g = grunnlag(2026, SELSKAP, BANK, Some(MEGLER), None);
    let svar: Vec<_> = SVAR_2026.iter().map(|s| if s.0 == "megler_papirer" { ("megler_papirer", "nei", &[][..]) } else { *s }).collect();
    let vv = kjor(&mut g, &svar);
    assert!(vv.utenfor.is_some_and(|u| u.contains("fond")));
}

const MED_BEHOLDNING: &str = r#"
selskap:
  navn: "Test Holding AS"
  org_nummer: "999999999"
  aksjekapital: 30000
aksjonaerer:
  - navn: "Kari Eier"
    antall_aksjer: 100
aapningsbalanse:
  bankinnskudd: 50000
  innskudd_hos_megler: 2000
  annen_egenkapital: 30000
boersnoterte_aksjer:
  - isin: NO0010096985
    navn: Equinor
    kjopt: 2024-05-01
    antall: 100
    kostpris: 10000
    nedskrevet: 2000
"#;

#[test]
fn beholdningen_det_foerste_aaret_kommer_fra_selskap_yaml() {
    let s = Selskap::les(MED_BEHOLDNING).unwrap();
    assert_eq!((s.aapning.megler, s.aapning.marked, s.aapning.marked_ned), (200_000, 1_000_000, 200_000));
    // Har selskapet noe hos megleren 01.01, må årets fil derfra være med.
    let g = grunnlag(2026, MED_BEHOLDNING, "dato,beskrivelse,belop\n2026-03-31,Gebyr nettbank,-300\n", None, None);
    assert!(v::kjor(&g).unwrap_err().contains("megler"));
    // Kursen er oppe igjen: 500 kr av nedskrivningen reverseres når aksjene er verdt 8 500 kr.
    let mut g = grunnlag(2026, MED_BEHOLDNING, "dato,beskrivelse,belop\n2026-03-31,Gebyr nettbank,-300\n", Some("dato;type;verdipapir;isin;antall;belop\n"), None);
    let vv = kjor(&mut g, &[("fremfoert", "ingen", &[]), ("fjor", "ingen", &[]), ("kontoer", "nei", &[]), ("utenfor_ekorn", "nei", &[]), ("verdifall", "ja", &[]), ("megler_papirer", "ja", &[]), ("megler_saldo", "oppgi", &[("belop", "2000")]), ("markedsverdi", "oppgi", &[("NO0010096985", "8500")]), ("saldo", "oppgi", &[("belop", "49700")]), ("ubetalte", "ingen", &[]), ("utbytte", "ingen", &[])]);
    let md = ferdig(&vv);
    assert_eq!(rad(md, "Markedsbaserte aksjer"), "| Markedsbaserte aksjer | 8 500 | 8 000 |");
    assert_eq!(rad(md, "Reversering av nedskrivning"), "| Reversering av nedskrivning av finansielle eiendeler | 500 | 0 |");
    assert!(sjekk(md, Some(&g.selskap)).unwrap().avvik.is_empty());
    // En beholdning som ikke henger sammen, avvises når fila leses.
    assert!(Selskap::les(&MED_BEHOLDNING.replace("nedskrevet: 2000", "nedskrevet: 12000")).is_err());
    assert!(Selskap::les(&MED_BEHOLDNING.replace("kjopt: 2024-05-01", "kjopt: i fjor")).is_err());
}

#[test]
fn stegene_telles() {
    let mut g = grunnlag(2026, SELSKAP, BANK, Some(MEGLER), None);
    let start = v::kjor(&g).unwrap();
    let vv = kjor(&mut g, SVAR_2026);
    let md = ferdig(&vv);
    // Tre linjer i banken, fire fra megleren som ikke er overføringer, to om fjoråret og åtte til slutt.
    assert_eq!((start.steg_i_alt, vv.steg_i_alt, vv.ferdige.len()), (17, 17, 17));
    assert_eq!((vv.banklinjer, vv.meglerlinjer, vv.meglersteg), (3, 4, 3));
    let forklaring = v::steg_forklaring(&start);
    assert!(forklaring.contains("17 steg: 2 spørsmål om fjoråret, 3 fra bankeksporten, 4 fra megleren, og 8 til slutt"), "{forklaring}");
    if std::env::var("EKORN_VIS_MD").is_ok() {
        println!("{md}");
    }
}

#[test]
fn fjoraarets_nedskrivning_kan_oppgis_det_foerste_aaret() {
    let mut g = grunnlag(2026, MED_BEHOLDNING, "dato,beskrivelse,belop\n2026-03-31,Gebyr nettbank,-300\n", Some("dato;type;verdipapir;isin;antall;belop\n"), None);
    let vv = kjor(&mut g, &[("fremfoert", "ingen", &[]), ("fjor", "tall", &[("nedskrivning_av_finansielle_eiendeler", "2000"), ("andre_driftskostnader", "500")]), ("fremfoert_kontroll", "stemmer", &[]), ("kontoer", "nei", &[]), ("utenfor_ekorn", "nei", &[]), ("verdifall", "ja", &[]), ("megler_papirer", "ja", &[]), ("megler_saldo", "oppgi", &[("belop", "2000")]), ("markedsverdi", "oppgi", &[("NO0010096985", "8000")]), ("saldo", "oppgi", &[("belop", "49700")]), ("ubetalte", "ingen", &[]), ("utbytte", "ingen", &[])]);
    let md = ferdig(&vv);
    assert_eq!(rad(md, "Nedskrivning av finansielle eiendeler"), "| Nedskrivning av finansielle eiendeler | 0 | 2 000 |");
    assert_eq!(rad(md, "**Årsresultat**"), "| **Årsresultat** | -300 | -2 500 |");
    // Uten en konto hos megler spørres det ikke om de linjene.
    let g = grunnlag(2026, SELSKAP, "dato,beskrivelse,belop\n2026-03-31,Gebyr nettbank,-300\n", None, None);
    let mut g2 = g.clone();
    let vv = kjor(&mut g2, &[("fremfoert", "ingen", &[])]);
    let felt: Vec<String> = vv.neste.unwrap().valg.iter().flat_map(|v| v.felt.iter().map(|f| f.id.clone())).collect();
    assert!(!felt.iter().any(|f| f.contains("nedskrivning")), "{felt:?}");
}

#[test]
fn et_svar_om_verdien_gjelder_ikke_naar_beholdningen_endres() {
    let mut g = grunnlag(2026, SELSKAP, BANK, Some(MEGLER), None);
    ferdig(&kjor(&mut g, SVAR_2026));
    // Salget i september var på 30 aksjer, ikke 40: svarene om saldoen og verdien står ikke lenger.
    g.megler = Some(les_megler(&MEGLER.replace("NO0010096985;40;13000", "NO0010096985;30;13000"), 2026).unwrap());
    let vv = v::kjor(&g).unwrap();
    let s = vv.neste.expect("verdien må oppgis på nytt");
    assert_eq!(s.id, "markedsverdi");
    assert!(s.valg[0].felt[0].ledetekst.contains("70 aksjer"), "{}", s.valg[0].felt[0].ledetekst);
    assert!(vv.merknader.iter().any(|m| m.contains("markedsverdi") && m.contains("gjelder ikke lenger")), "{:?}", vv.merknader);
}

/// Regnskapet for 2026 slik veiviseren skriver det. Det samme regnskapet kjøres gjennom
/// TLC i tests/test_tla_sjekk.py, så fila skal være nøyaktig det veiviseren gir.
const FIXTUR: &str = include_str!("../../../tests/fixtures/regnskap/regnskap.megler.2026.md");

#[test]
fn fixturet_er_det_veiviseren_skriver() {
    let mut g = grunnlag(2026, SELSKAP, BANK, Some(MEGLER), None);
    let vv = kjor(&mut g, SVAR_2026);
    let md = ferdig(&vv);
    if std::env::var("EKORN_SKRIV_FIXTUR").is_ok() {
        std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/regnskap/regnskap.megler.2026.md"), md).unwrap();
    }
    assert!(md == FIXTUR, "tests/fixtures/regnskap/regnskap.megler.2026.md er ikke lenger det veiviseren skriver. Skriv det på nytt med EKORN_SKRIV_FIXTUR=1.");
}

#[test]
fn kontrollen_fanger_en_seksjon_som_ikke_henger_sammen() {
    let avvik = |fra: &str, til: &str| {
        assert!(FIXTUR.contains(fra), "fixturet har ikke lenger: {fra}");
        sjekk(&FIXTUR.replace(fra, til), None).unwrap().avvik.join(" ")
    };
    assert_eq!(avvik("Fra Nordnet", "Fra Nordnet"), "");
    // Nedskrivningen 31.12 er en hendelse: et annet beløp gir andre tall enn regnskapet har.
    assert!(avvik("| Nedskrivning 31.12 | 3 017,40 |", "| Nedskrivning 31.12 | 3 000 |").contains("modellen gir"));
    // Partiene er det neste år starter fra, og skal gi kostprisen.
    assert!(avvik("| NO0010096985 | Equinor | 2026-02-03 | 60 | 18 017,40 |", "| NO0010096985 | Equinor | 2026-02-03 | 60 | 19 000 |").contains("Partier 31.12"));
    assert!(avvik("| NO0010096985 | Equinor | 2026-02-03 | 60 |", "| NO0010096985 | Equinor | 2026-02-03 | 50 |").contains("antall og kostpris"));
    // En markedsverdi over det aksjene står til, uten at nedskrivningen er mindre.
    assert!(avvik("| 18 017,40 | 15 000 | 3 017,40 | 15 000 |", "| 18 017,40 | 16 000 | 3 017,40 | 15 000 |").contains("laveste av kostpris"));
    assert!(avvik("| **Innskudd hos megler 31.12** | 28 272 |", "| **Innskudd hos megler 31.12** | 28 000 |").contains("Innskudd hos megler"));
    // Et salg må si hva som går ut av balansen.
    assert!(sjekk(&FIXTUR.replace("(kostpris 12011,60, nedskrevet 0)", ""), None).is_err());
    assert!(avvik("(kostpris 12011,60, nedskrevet 0)", "(kostpris 13011,60, nedskrevet 0)").contains("modellen gir"));
}
