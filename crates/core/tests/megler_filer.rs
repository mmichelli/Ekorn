//! Fila fra megleren på disk: hentet inn i årsmappa, lest av veiviseren, med i pakken til
//! regnskapsføreren, og et regnskap som blir utdatert når den endres. Tallene er syntetiske.

use std::fs;
use std::path::Path;

use ekorn_core::kjerne::{self, Svarutfall};
use ekorn_core::regnskapsforer;

const SELSKAP: &str = r#"
selskap:
  navn: "Test Holding AS"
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

fn mappe() -> tempfile::TempDir {
    let t = tempfile::tempdir().unwrap();
    fs::create_dir(t.path().join("2026")).unwrap();
    fs::write(t.path().join("selskap.yaml"), SELSKAP).unwrap();
    fs::write(t.path().join("2026/bankeksport.csv"), BANK).unwrap();
    t
}

/// Svarer på spørsmålene etter id-en til veiviseren er ferdig.
fn svar_alle(rot: &Path) {
    let svar: &[(&str, &str, &[(&str, &str)])] = &[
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
    while let Some(s) = kjerne::veiviser_naa(rot, 2026).unwrap().neste {
        let (_, valg, felt) = svar.iter().find(|(id, _, _)| s.id == *id).unwrap_or_else(|| panic!("uventet spørsmål: {}", s.id));
        if let Svarutfall::Avvist(f) = kjerne::veiviser_svar(rot, 2026, &s, valg, felt).unwrap() {
            panic!("{} avvist: {f}", s.id);
        }
    }
}

#[test]
fn fila_hentes_inn_og_aaret_foeres_fra_den() {
    let t = mappe();
    let rot = t.path();
    let nedlastet = rot.join("fra-megleren.csv");
    fs::write(&nedlastet, MEGLER).unwrap();
    assert_eq!(kjerne::veiviser_hent_megler(rot, 2026, &nedlastet).unwrap(), 6);
    assert_eq!(fs::read_to_string(rot.join("2026/megler.csv")).unwrap(), MEGLER);
    assert_eq!(fs::read_to_string(&nedlastet).unwrap(), MEGLER, "fila fra megleren står urørt");
    // En fil som finnes fra før, skrives aldri over.
    let feil = kjerne::veiviser_hent_megler(rot, 2026, &nedlastet).unwrap_err();
    assert!(feil.contains("finnes fra før"), "{feil}");

    svar_alle(rot);
    let kontroll = kjerne::veiviser_skriv(rot, 2026, false, "2027-02-01").unwrap();
    assert!(kontroll.avvik.is_empty(), "{:?}", kontroll.avvik);
    let md = fs::read_to_string(rot.join("2026/regnskap.md")).unwrap();
    assert!(md.contains("| Markedsbaserte aksjer | 15 000 | 0 |"), "{md}");
    assert!(kjerne::veiviser_avvik(rot, 2026, &md).is_none());
    // Protokollen kan lages: den godkjenner regnskapet slik det står, med årsresultatet.
    let protokoll = ekorn_core::dokumenter::protokoll(&md, SELSKAP, "2027-06-01", &[]).unwrap();
    assert!(protokoll.contains("2 028"), "{protokoll}");

    // Pakken til regnskapsføreren har fila, og en kopi som er trygg i et regneark.
    let pakke = regnskapsforer::bygg_pakke(rot, 2026, "2027-02-01", false).unwrap();
    let navn: Vec<&str> = pakke.filer.iter().map(|(n, _)| n.as_str()).collect();
    assert!(navn.contains(&"megler.csv") && navn.contains(&"megler-regneark.csv"), "{navn:?}");

    // Endres fila fra megleren etterpå, er regnskapet ikke lenger det veiviseren gir.
    fs::write(rot.join("2026/megler.csv"), MEGLER.replace("utbytte;Equinor;NO0010096985;;400", "utbytte;Equinor;NO0010096985;;500")).unwrap();
    let avvik = kjerne::veiviser_avvik(rot, 2026, &md).expect("regnskapet er utdatert");
    assert!(avvik.contains("fila fra megleren"), "{avvik}");
}

#[test]
fn en_fil_som_ikke_kan_brukes_legges_ikke_inn() {
    let t = mappe();
    let rot = t.path();
    let feil = |innhold: &str| {
        let fil = rot.join("nedlastet.csv");
        fs::write(&fil, innhold).unwrap();
        let e = kjerne::veiviser_hent_megler(rot, 2026, &fil).unwrap_err();
        assert!(!rot.join("2026/megler.csv").exists(), "fila er ikke lagt inn");
        assert!(e.contains("er ikke lagt inn"), "{e}");
        e
    };
    // Bankens fil er ikke meglerens.
    feil(BANK);
    // Et annet år.
    feil(&MEGLER.replace("2026-", "2025-"));
    // Et verdipapir som ikke er norsk.
    assert!(feil(&MEGLER.replace("NO0010096985", "US0378331005")).contains("US0378331005"));
    // En fil som ikke finnes.
    assert!(kjerne::veiviser_hent_megler(rot, 2026, &rot.join("finnes-ikke.csv")).is_err());
    // Fila i UTF-16 fra et regneark leses som den er ment.
    let utf16: Vec<u8> = [0xFF, 0xFE].into_iter().chain(MEGLER.encode_utf16().flat_map(u16::to_le_bytes)).collect();
    fs::write(rot.join("u16.csv"), utf16).unwrap();
    assert_eq!(kjerne::veiviser_hent_megler(rot, 2026, &rot.join("u16.csv")).unwrap(), 6);
    assert_eq!(fs::read_to_string(rot.join("2026/megler.csv")).unwrap(), MEGLER);
}

#[test]
fn et_laast_aar_faar_ingen_fil_fra_megleren() {
    let t = mappe();
    let rot = t.path();
    fs::write(rot.join("2026/laast.json"), "{}").unwrap();
    fs::write(rot.join("m.csv"), MEGLER).unwrap();
    let feil = kjerne::veiviser_hent_megler(rot, 2026, &rot.join("m.csv")).unwrap_err();
    assert!(feil.contains("låst"), "{feil}");
    assert!(!rot.join("2026/megler.csv").exists());
}

#[test]
fn gjennomgangen_viser_det_som_er_foert_fra_megleren() {
    let t = mappe();
    let rot = t.path();
    fs::write(rot.join("2026/megler.csv"), MEGLER).unwrap();
    // Før året er ferdig: hele fila fra megleren står i oversikten.
    let s = kjerne::veiviser_naa(rot, 2026).unwrap().neste.unwrap();
    kjerne::veiviser_svar(rot, 2026, &s, "ingen", &[]).unwrap();
    let uferdig = ekorn_core::gjennomgang::bygg(rot, 2026, "2027-02-01").unwrap().tekst;
    assert!(uferdig.contains("## Fila fra megleren") && uferdig.contains("| 2026-02-03 | Kjøp 100 Equinor (NO0010096985) | -30 029 |"), "{uferdig}");
    svar_alle(rot);
    kjerne::veiviser_skriv(rot, 2026, false, "2027-02-01").unwrap();
    let g = ekorn_core::gjennomgang::bygg(rot, 2026, "2027-02-01").unwrap();
    assert!(g.tekst.contains("## Ført fra fila fra megleren"), "{}", g.tekst);
    assert!(g.tekst.contains("Kjøp 100 Equinor (NO0010096985)") && g.tekst.contains("Kjøp av børsnoterte aksjer"), "{}", g.tekst);
    assert!(g.tekst.contains("Markedsverdien 31.12 av hvert verdipapir, som eieren har oppgitt"), "{}", g.tekst);
    let pakke = regnskapsforer::bygg_pakke(rot, 2026, "2027-02-01", false).unwrap();
    let readme = pakke.filer.iter().find(|(n, _)| n == "README.md").map(|(_, i)| String::from_utf8_lossy(i).into_owned()).unwrap();
    assert!(readme.contains("Kontoen hos megleren: innskuddet 31.12") && readme.contains("`megler.csv`"), "{readme}");
}

#[test]
fn aapningsbalansen_gaar_opp_med_det_som_staar_hos_megleren() {
    let t = tempfile::tempdir().unwrap();
    let rot = t.path();
    // 50 000 i banken, 2 000 hos megleren og aksjer bokført til 8 000 mot 30 000 + 30 000.
    let selskap = SELSKAP.replace("bankinnskudd: 100000\n  annen_egenkapital: 70000", "bankinnskudd: 50000\n  innskudd_hos_megler: 2000\n  annen_egenkapital: 30000")
        + "boersnoterte_aksjer:\n  - isin: NO0010096985\n    navn: Equinor\n    kjopt: 2024-05-01\n    antall: 100\n    kostpris: 10000\n    nedskrevet: 2000\n";
    fs::write(rot.join("selskap.yaml"), &selskap).unwrap();
    assert_eq!(kjerne::aapning_uferdig(rot, 2026), None);
    // Uten aksjene går den ikke opp, og meldingen regner med innskuddet hos megleren.
    fs::write(rot.join("selskap.yaml"), selskap.split("boersnoterte_aksjer:").next().unwrap()).unwrap();
    let feil = kjerne::aapning_uferdig(rot, 2026).expect("åpningsbalansen går ikke opp");
    assert!(feil.contains("eiendeler 52 000 kr, egenkapital og gjeld 60 000 kr"), "{feil}");
    // Året starter ikke uten fila fra megleren, og meldingen sier hvordan den hentes inn.
    fs::write(rot.join("selskap.yaml"), &selskap).unwrap();
    fs::create_dir(rot.join("2026")).unwrap();
    fs::write(rot.join("2026/bankeksport.csv"), "dato,beskrivelse,belop\n2026-03-31,Gebyr nettbank,-300\n").unwrap();
    let feil = kjerne::veiviser_naa(rot, 2026).unwrap_err();
    assert!(feil.contains("ekorn foer 2026 --megler"), "{feil}");
}

#[test]
fn laasen_har_fila_fra_megleren_og_det_som_staar_der() {
    let t = mappe();
    let rot = t.path();
    fs::write(rot.join("2026/megler.csv"), MEGLER).unwrap();
    svar_alle(rot);
    kjerne::veiviser_skriv(rot, 2026, false, "2027-02-01").unwrap();
    ekorn_core::laas::laas(rot, 2026, "2027-06-01").unwrap();
    let l: serde_json::Value = serde_json::from_str(&fs::read_to_string(rot.join("2026/laast.json")).unwrap()).unwrap();
    assert_eq!(l["utgaaende_balanse"]["markedsbaserte_aksjer"], 1_500_000);
    assert_eq!(l["utgaaende_balanse"]["innskudd_hos_megler"], 2_827_200);
    assert_eq!(l["filer"]["megler.csv"]["sha256"].as_str().unwrap().len(), 64);
    // Kontrollen av låsen går gjennom med fila fra megleren i mappa.
    let (funn, _) = ekorn_core::laas::kontroller(rot, false);
    assert!(funn.is_empty(), "{funn:?}");
}

#[test]
fn et_stopp_paa_megler_loeses_naar_fila_legges_ved() {
    let t = mappe();
    let rot = t.path();
    // Uten fila fra megleren: eieren sier at pengene gikk til megleren, og året stopper.
    for valg in ["ingen", "ingen", "megler"] {
        let s = kjerne::veiviser_naa(rot, 2026).unwrap().neste.unwrap();
        kjerne::veiviser_svar(rot, 2026, &s, valg, &[]).unwrap();
    }
    let vv = kjerne::veiviser_naa(rot, 2026).unwrap();
    let grunn = vv.utenfor.expect("året stopper");
    assert!(grunn.contains("ekorn foer <år> --megler <fil>"), "{grunn}");
    // Med fila på plass er overføringen ført av Ekorn, og veiviseren går videre.
    fs::write(rot.join("m.csv"), MEGLER).unwrap();
    kjerne::veiviser_hent_megler(rot, 2026, &rot.join("m.csv")).unwrap();
    let vv = kjerne::veiviser_naa(rot, 2026).unwrap();
    assert!(vv.utenfor.is_none(), "{:?}", vv.utenfor);
    assert_eq!(vv.neste.map(|s| s.id).as_deref(), Some("kontoer"));
    assert!(vv.ferdige.iter().any(|f| f.id == "megler-1" && f.automatisk && f.utfall == "Overføring til konto hos megler"));
    svar_alle(rot);
    assert!(kjerne::veiviser_skriv(rot, 2026, false, "2027-02-01").unwrap().avvik.is_empty());
}

// --- Vinduet ---------------------------------------------------------------------------

use ekorn_core::utseende::Utseende;
use ekorn_core::vindu::steg;
use ekorn_core::vindu::veiviser::{self as vv, Innhold};

/// Svarer `valg` på spørsmålet som venter.
fn svar(rot: &Path, valg: &str) {
    let s = kjerne::veiviser_naa(rot, 2026).unwrap().neste.expect("et spørsmål venter");
    assert!(matches!(kjerne::veiviser_svar(rot, 2026, &s, valg, &[]).unwrap(), Svarutfall::Lagret(_)), "{} {valg}", s.id);
}

#[test]
fn vinduet_ber_om_fila_naar_eieren_svarer_megler() {
    let t = mappe();
    let rot = t.path();
    let u = Utseende::default();
    svar(rot, "ingen");
    svar(rot, "ingen");
    // Valget stopper ikke året for godt i vinduet, og sier det. Et fond gjør det.
    match vv::side(rot, 2026, &u).innhold {
        Innhold::Spoersmaal(q) => {
            let advarsel = |id: &str| q.valg.iter().find(|v| v.id == id).and_then(|v| v.utenfor.clone()).unwrap_or_default();
            assert!(advarsel("megler").contains("fila med bevegelsene hos megleren"), "{}", advarsel("megler"));
            assert!(advarsel("fond").contains("regnskapsfører"), "{}", advarsel("fond"));
        }
        annet => panic!("{annet:?}"),
    }
    svar(rot, "megler");
    let naa = kjerne::veiviser_naa(rot, 2026).unwrap();
    assert!(naa.trenger_megler && naa.utenfor.is_some());
    // Oversikten sier at året venter på fila, ikke at det er utenfor det Ekorn fører.
    let neste = kjerne::status(rot, 2026).neste.unwrap_or_default();
    assert!(neste.contains("venter på fila med bevegelsene hos megleren") && neste.contains("--megler"), "{neste}");
    let grunn = naa.utenfor.unwrap();
    assert!(grunn.contains("ekorn foer 2026 --megler <fil>") && !grunn.contains("kan derfor ikke føre"), "{grunn}");
    match vv::side(rot, 2026, &u).innhold {
        Innhold::Megler { tekst, ta_tilbake, .. } => {
            assert!(tekst.contains("docs/megler.md") && !tekst.contains("ekorn foer"), "{tekst}");
            assert!(ta_tilbake.is_some(), "svaret kan tas tilbake");
        }
        annet => panic!("{annet:?}"),
    }
    // En fil som ikke kan brukes, legges ikke inn, og siden står.
    assert!(steg::megler(rot, 2026, &rot.join("2026/bankeksport.csv")).is_err());
    assert!(matches!(vv::side(rot, 2026, &u).innhold, Innhold::Megler { .. }));
    fs::write(rot.join("m.csv"), MEGLER).unwrap();
    let kvittering = steg::megler(rot, 2026, &rot.join("m.csv")).unwrap();
    assert!(kvittering.contains("6 linjer") && kvittering.contains("m.csv"), "{kvittering}");
    match vv::side(rot, 2026, &u).innhold {
        Innhold::Spoersmaal(q) => assert_eq!(q.id, "kontoer"),
        annet => panic!("{annet:?}"),
    }
}

#[test]
fn vinduet_ber_om_fila_naar_det_sto_noe_hos_megleren_ved_inngangen() {
    let t = tempfile::tempdir().unwrap();
    let rot = t.path();
    let u = Utseende::default();
    let selskap = SELSKAP.replace("bankinnskudd: 100000\n  annen_egenkapital: 70000", "bankinnskudd: 50000\n  innskudd_hos_megler: 2000\n  annen_egenkapital: 30000")
        + "boersnoterte_aksjer:\n  - isin: NO0010096985\n    navn: Equinor\n    kjopt: 2024-05-01\n    antall: 100\n    kostpris: 10000\n    nedskrevet: 2000\n";
    fs::write(rot.join("selskap.yaml"), &selskap).unwrap();
    fs::create_dir(rot.join("2026")).unwrap();
    fs::write(rot.join("2026/bankeksport.csv"), "dato,beskrivelse,belop\n2026-03-31,Gebyr nettbank,-300\n").unwrap();
    match vv::side(rot, 2026, &u).innhold {
        Innhold::Megler { tekst, ta_tilbake, .. } => {
            assert!(tekst.contains("10 000 kr hos megler 01.01.2026") && tekst.contains("bare ha overskriften"), "{tekst}");
            assert!(ta_tilbake.is_none());
        }
        annet => panic!("{annet:?}"),
    }
    let neste = kjerne::status(rot, 2026).neste.unwrap_or_default();
    assert!(neste.contains("venter på fila med bevegelsene hos megleren"), "{neste}");
    // Skjedde det ingenting hos megleren i året, har fila bare overskriften.
    fs::write(rot.join("m.csv"), "dato;type;verdipapir;isin;antall;belop\n").unwrap();
    steg::megler(rot, 2026, &rot.join("m.csv")).unwrap();
    assert!(matches!(vv::side(rot, 2026, &u).innhold, Innhold::Spoersmaal(_)));
}

#[test]
fn en_konto_hos_megler_kan_oppgis_paa_spoersmaalet_om_andre_kontoer() {
    let t = mappe();
    let rot = t.path();
    fs::write(rot.join("2026/bankeksport.csv"), "dato,beskrivelse,belop\n2026-03-31,Gebyr nettbank,-300\n").unwrap();
    fs::write(rot.join("m.csv"), "dato;type;verdipapir;isin;antall;belop\n").unwrap();
    svar(rot, "ingen");
    svar(rot, "ingen");
    assert_eq!(kjerne::veiviser_naa(rot, 2026).unwrap().neste.unwrap().id, "kontoer");
    svar(rot, "megler");
    assert!(kjerne::veiviser_naa(rot, 2026).unwrap().trenger_megler);
    assert!(matches!(vv::side(rot, 2026, &Utseende::default()).innhold, Innhold::Megler { ta_tilbake: Some(_), .. }));
    // Med fila på plass gjelder spørsmålet de to kontoene, og stilles på nytt.
    kjerne::veiviser_hent_megler(rot, 2026, &rot.join("m.csv")).unwrap();
    let naa = kjerne::veiviser_naa(rot, 2026).unwrap();
    assert!(!naa.trenger_megler && naa.utenfor.is_none());
    let s = naa.neste.unwrap();
    assert_eq!(s.id, "kontoer");
    assert!(s.valg.iter().all(|v| v.id != "megler") && s.tekst.contains("kontoen hos megleren"), "{}", s.tekst);
}

#[test]
fn et_nei_om_andre_kontoer_gjelder_ikke_etter_at_fila_er_lagt_ved() {
    let t = mappe();
    let rot = t.path();
    fs::write(rot.join("2026/bankeksport.csv"), "dato,beskrivelse,belop\n2026-03-31,Gebyr nettbank,-300\n").unwrap();
    svar(rot, "ingen");
    svar(rot, "ingen");
    svar(rot, "nei");
    assert_ne!(kjerne::veiviser_naa(rot, 2026).unwrap().neste.unwrap().id, "kontoer");
    fs::write(rot.join("m.csv"), "dato;type;verdipapir;isin;antall;belop\n").unwrap();
    kjerne::veiviser_hent_megler(rot, 2026, &rot.join("m.csv")).unwrap();
    let naa = kjerne::veiviser_naa(rot, 2026).unwrap();
    assert_eq!(naa.neste.unwrap().id, "kontoer");
    assert!(naa.merknader.iter().any(|m| m.contains("kontoer")), "{:?}", naa.merknader);
}
