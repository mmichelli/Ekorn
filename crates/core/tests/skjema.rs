//! Selskapsskjemaet i vinduet: Jonas bruker ikke terminalen og har ikke et tekstprogram
//! for YAML. Skjemaet fyller malen, sjekker tallene før noe skrives, og rører aldri en
//! selskap.yaml med selskapets egne opplysninger.

use std::fs;

use ekorn_core::kjerne;
use ekorn_core::skjema::{self, Aksjonaer, Eierpost, Skjema};
use ekorn_core::spor::Selskap;

/// Syntetiske numre: org.nr. med riktig kontrollsiffer, og testfødselsnummeret fra malen.
const ORGNR: &str = "915429882";
const FNR: &str = "24847799354";

fn jonas() -> Skjema {
    Skjema {
        navn: "Fjellbekk Invest AS".into(),
        org_nummer: ORGNR.into(),
        leder: "Jonas Fjell".into(),
        adresse: "Bekkveien 2, 0450 Oslo".into(),
        epost: "jonas@example.no".into(),
        stiftelsesdato: "14.03.2025".into(),
        aksjekapital: 30_000,
        antall_aksjer: 300,
        aksjonaerer: vec![Aksjonaer { navn: "Jonas Fjell".into(), fodselsnummer: FNR.into(), antall_aksjer: 300 }],
        bankinnskudd: 30_000,
        annen_egenkapital: 0,
        laan_fra_aksjonaer: 0,
        avsatt_utbytte: 0,
        betalbar_skatt: 0,
        leverandoergjeld: 0,
        eierposter: Vec::new(),
        ..Default::default()
    }
}

#[test]
fn laan_fra_et_annet_selskap_krever_laangiveren_og_lagres_med_den() {
    let t = tempfile::tempdir().unwrap();
    let mut s = Skjema { bankinnskudd: 20_000, annen_egenkapital: -10_000, andre_langsiktige_laan: 1_000_000, ..jonas() };
    s.eierposter.push(Eierpost { selskap: "Bekk Design AS".into(), org_nummer: "920000010".into(), eierandel_prosent: "10".into(), kostpris: 1_000_000, nedskrevet: 0, kjopt_aar: None, solgt_aar: None });
    let ids: Vec<String> = skjema::feil(&s).into_iter().map(|(id, _)| id).collect();
    assert!(ids.contains(&"laangiver".to_string()) && ids.contains(&"laangiver_org_nummer".to_string()), "{ids:?}");
    s.laangiver = "Långiver Eiendom AS".into();
    s.laangiver_org_nummer = "911111128".into();
    assert!(skjema::feil(&s).is_empty(), "{:?}", skjema::feil(&s));
    assert_eq!(skjema::aapning_sider(&s), (102_000_000, 102_000_000));
    skjema::skriv(t.path(), &s).unwrap();
    let yaml = fs::read_to_string(t.path().join("selskap.yaml")).unwrap();
    let selskap = Selskap::les(&yaml).unwrap();
    assert_eq!(selskap.laangivere, vec![("Långiver Eiendom AS".to_string(), "911111128".to_string())]);
    assert_eq!(selskap.aapning.andre_laan, 1_000_000 * 100);
    let lest = skjema::les_fil(t.path()).unwrap();
    assert_eq!((lest.andre_langsiktige_laan, lest.laangiver.as_str(), lest.laangiver_org_nummer.as_str()), (1_000_000, "Långiver Eiendom AS", "911111128"));

    // Eieren har selv skrevet at långiveren er i samme konsern, mens åpningsbalansen ennå
    // ikke går opp og skjemaet kan lagres på nytt. Det står igjen når långiveren er den
    // samme, og faller bort når långiveren byttes.
    let t = tempfile::tempdir().unwrap();
    let aapen = Skjema { bankinnskudd: 25_000, ..s };
    skjema::skriv(t.path(), &aapen).unwrap();
    let yaml = fs::read_to_string(t.path().join("selskap.yaml")).unwrap();
    let org = "    org_nummer: \"911111128\"\n";
    assert!(yaml.contains(org), "{yaml}");
    fs::write(t.path().join("selskap.yaml"), yaml.replacen(org, &format!("{org}    samme_konsern: true\n"), 1)).unwrap();
    assert!(Selskap::les(&fs::read_to_string(t.path().join("selskap.yaml")).unwrap()).unwrap().laan_fra_konsern(2025).unwrap());
    skjema::skriv(t.path(), &aapen).unwrap();
    let paa_nytt = fs::read_to_string(t.path().join("selskap.yaml")).unwrap();
    assert!(Selskap::les(&paa_nytt).unwrap().laan_fra_konsern(2025).unwrap(), "{paa_nytt}");
    let byttet = Skjema { laangiver: "En Annen Långiver AS".into(), laangiver_org_nummer: "922222223".into(), ..aapen };
    skjema::skriv(t.path(), &byttet).unwrap();
    let byttet = fs::read_to_string(t.path().join("selskap.yaml")).unwrap();
    assert!(!byttet.contains("\n    samme_konsern:"), "{byttet}");
    assert!(!Selskap::les(&byttet).unwrap().laan_fra_konsern(2025).unwrap());
}

/// Skjemaet har felt for én långiver. Har eieren selv skrevet flere i fila, står de andre
/// igjen når skjemaet lagres på nytt, også når den første byttes. Med flere i fila tar ikke
/// et tomt felt bort noen av dem: det gjøres i fila.
#[test]
fn laangivere_skjemaet_ikke_viser_staar_igjen() {
    let t = tempfile::tempdir().unwrap();
    let mut s = Skjema { bankinnskudd: 25_000, annen_egenkapital: -10_000, andre_langsiktige_laan: 1_000_000, laangiver: "Långiver Eiendom AS".into(), laangiver_org_nummer: "911111128".into(), ..jonas() };
    s.eierposter.push(Eierpost { selskap: "Bekk Design AS".into(), org_nummer: "920000010".into(), eierandel_prosent: "10".into(), kostpris: 1_000_000, nedskrevet: 0, kjopt_aar: None, solgt_aar: None });
    skjema::skriv(t.path(), &s).unwrap();
    let fil = t.path().join("selskap.yaml");
    let yaml = fs::read_to_string(&fil).unwrap();
    let org = "    org_nummer: \"911111128\"\n";
    assert!(yaml.contains(org), "{yaml}");
    let to = "  - selskap: \"Fjord Finans AS\"\n    org_nummer: \"922222223\"\n    samme_konsern: false\n";
    fs::write(&fil, yaml.replacen(org, &format!("{org}{to}"), 1)).unwrap();
    let begge = vec![("Långiver Eiendom AS".to_string(), "911111128".to_string()), ("Fjord Finans AS".to_string(), "922222223".to_string())];
    assert_eq!(Selskap::les(&fs::read_to_string(&fil).unwrap()).unwrap().laangivere, begge);

    // Lagret på nytt uten endring: begge står, med det eieren skrev på den andre.
    assert_eq!(skjema::les_fil(t.path()).unwrap().laangiver, "Långiver Eiendom AS");
    skjema::skriv(t.path(), &s).unwrap();
    let paa_nytt = fs::read_to_string(&fil).unwrap();
    assert_eq!(Selskap::les(&paa_nytt).unwrap().laangivere, begge, "{paa_nytt}");
    assert!(paa_nytt.contains(to), "{paa_nytt}");

    // Den første byttes: den andre står.
    let byttet = Skjema { laangiver: "En Annen Långiver AS".into(), laangiver_org_nummer: "920000010".into(), ..s.clone() };
    skjema::skriv(t.path(), &byttet).unwrap();
    let etter = fs::read_to_string(&fil).unwrap();
    assert_eq!(Selskap::les(&etter).unwrap().laangivere, vec![("En Annen Långiver AS".to_string(), "920000010".to_string()), begge[1].clone()], "{etter}");

    // Feltet tømmes, og lånet med det: lista står som den var, også når skjemaet lagres to
    // ganger uten å bli lest på nytt.
    let uten = Skjema { laangiver: String::new(), laangiver_org_nummer: String::new(), andre_langsiktige_laan: 0, ..s };
    let foer = Selskap::les(&etter).unwrap().laangivere;
    for _ in 0..2 {
        skjema::skriv(t.path(), &uten).unwrap();
        let naa = fs::read_to_string(&fil).unwrap();
        assert_eq!(Selskap::les(&naa).unwrap().laangivere, foer, "{naa}");
        assert!(naa.contains(to), "{naa}");
    }
}

/// Eieren skriver lista over långivere selv, og ikke alltid slik skjemaet gjør: med bredere
/// innrykk, uten innrykk, med en tom linje mellom långiverne, eller med nøklene i en annen
/// rekkefølge. Skjemaet tar ikke bort noe av det uansett, og fila kan fortsatt leses.
#[test]
fn laangivere_staar_igjen_uansett_hvordan_lista_er_skrevet() {
    let s = Skjema { bankinnskudd: 25_000, annen_egenkapital: -10_000, andre_langsiktige_laan: 1_000_000, laangiver: "Långiver Eiendom AS".into(), laangiver_org_nummer: "911111128".into(), ..jonas() };
    let skjemaets = "  - selskap: \"Långiver Eiendom AS\"\n    org_nummer: \"911111128\"\n";
    let utgaver = [
        ("bredere innrykk", "    - selskap: \"Långiver Eiendom AS\"\n      org_nummer: \"911111128\"\n      samme_konsern: true\n    - selskap: \"Fjord Finans AS\"\n      org_nummer: \"922222223\"\n"),
        ("uten innrykk", "- selskap: \"Långiver Eiendom AS\"\n  org_nummer: \"911111128\"\n  samme_konsern: true\n- selskap: \"Fjord Finans AS\"\n  org_nummer: \"922222223\"\n"),
        ("tom linje mellom", "  - selskap: \"Långiver Eiendom AS\"\n    org_nummer: \"911111128\"\n    samme_konsern: true\n\n  - selskap: \"Fjord Finans AS\"\n    org_nummer: \"922222223\"\n"),
        ("annen rekkefølge, uten anførselstegn", "  - org_nummer: \"911111128\"\n    selskap: Långiver Eiendom AS # konsernselskapet\n    samme_konsern: true\n  - selskap: \"Fjord Finans AS\"\n    org_nummer: \"922222223\"\n"),
    ];
    let foerste = ("Långiver Eiendom AS".to_string(), "911111128".to_string());
    let andre = ("Fjord Finans AS".to_string(), "922222223".to_string());
    for (navn, lista) in utgaver {
        let t = tempfile::tempdir().unwrap();
        skjema::skriv(t.path(), &s).unwrap();
        let fil = t.path().join("selskap.yaml");
        let yaml = fs::read_to_string(&fil).unwrap();
        assert!(yaml.contains(skjemaets), "{yaml}");
        fs::write(&fil, yaml.replacen(skjemaets, lista, 1)).unwrap();
        let les = || {
            let tekst = fs::read_to_string(&fil).unwrap();
            let selskap = Selskap::les(&tekst).unwrap_or_else(|f| panic!("{navn}: {f}\n{tekst}"));
            (selskap.laangivere, selskap.laangivere_samme_konsern, tekst)
        };
        assert_eq!((les().0, les().1), (vec![foerste.clone(), andre.clone()], vec![Some(true), None]), "{navn}");

        // Lagret på nytt uten endring: begge står, og den første er fortsatt i samme konsern.
        skjema::skriv(t.path(), &s).unwrap();
        let (laangivere, konsern, tekst) = les();
        assert_eq!((laangivere, konsern), (vec![foerste.clone(), andre.clone()], vec![Some(true), None]), "{navn}: {tekst}");

        // Feltet tømmes: med flere långivere i fila står lista som den var.
        skjema::skriv(t.path(), &Skjema { laangiver: String::new(), laangiver_org_nummer: String::new(), andre_langsiktige_laan: 0, ..s.clone() }).unwrap();
        let (laangivere, konsern, tekst) = les();
        assert_eq!((laangivere, konsern), (vec![foerste.clone(), andre.clone()], vec![Some(true), None]), "{navn}: {tekst}");

        // Den første byttes: den andre står, og den nye er ikke merket som konsernselskap.
        skjema::skriv(t.path(), &Skjema { laangiver: "En Annen Långiver AS".into(), laangiver_org_nummer: "920000010".into(), ..s.clone() }).unwrap();
        let (laangivere, konsern, tekst) = les();
        assert_eq!((laangivere, konsern), (vec![("En Annen Långiver AS".to_string(), "920000010".to_string()), andre.clone()], vec![None, None]), "{navn}: {tekst}");
    }
}

/// Skjemaet har ikke felt for alt en eierpost kan ha. Det eieren selv har skrevet på posten,
/// står igjen når skjemaet lagres på nytt, og faller bort når posten byttes ut.
#[test]
fn det_eieren_har_skrevet_paa_en_eierpost_staar_igjen() {
    let t = tempfile::tempdir().unwrap();
    let mut s = Skjema { bankinnskudd: 25_000, ..jonas() };
    s.eierposter.push(Eierpost { selskap: "Bekk Design AS".into(), org_nummer: "920000010".into(), eierandel_prosent: "40".into(), kostpris: 30_000, nedskrevet: 0, kjopt_aar: None, solgt_aar: None });
    skjema::skriv(t.path(), &s).unwrap();
    let yaml = fs::read_to_string(t.path().join("selskap.yaml")).unwrap();
    let kostpris = "    kostpris: 30000\n";
    assert!(yaml.contains(kostpris), "{yaml}");
    fs::write(t.path().join("selskap.yaml"), yaml.replacen(kostpris, &format!("{kostpris}    datterselskap: true\n    utenlandsk: true\n"), 1)).unwrap();
    skjema::skriv(t.path(), &s).unwrap();
    let paa_nytt = fs::read_to_string(t.path().join("selskap.yaml")).unwrap();
    let post = &Selskap::les(&paa_nytt).unwrap().eierposter[0];
    assert!(post.er_datter().unwrap() && post.utenlandsk, "{paa_nytt}");
    s.eierposter[0].selskap = "Et Annet Selskap AS".into();
    skjema::skriv(t.path(), &s).unwrap();
    let byttet = fs::read_to_string(t.path().join("selskap.yaml")).unwrap();
    assert!(!byttet.contains("\n    datterselskap:") && !byttet.contains("\n    utenlandsk:"), "{byttet}");
}

/// Det samme gjelder når eieren har skrevet eierpostene med et annet innrykk, eller skilt dem
/// med en tom linje: skjemaet skriver hver post én gang, og det eieren skrev på den, står.
#[test]
fn eierpostene_skrives_en_gang_uansett_hvordan_lista_er_skrevet() {
    let mut s = Skjema { bankinnskudd: 25_000, ..jonas() };
    s.eierposter.push(Eierpost { selskap: "Bekk Design AS".into(), org_nummer: "920000010".into(), eierandel_prosent: "40".into(), kostpris: 30_000, nedskrevet: 0, kjopt_aar: None, solgt_aar: None });
    s.eierposter.push(Eierpost { selskap: "Fjord Finans AS".into(), org_nummer: "922222223".into(), eierandel_prosent: "10".into(), kostpris: 5_000, nedskrevet: 0, kjopt_aar: None, solgt_aar: None });
    let skjemaets = "  - selskap: \"Bekk Design AS\"\n    org_nummer: \"920000010\"\n    eierandel_prosent: 40\n    kostpris: 30000\n  - selskap: \"Fjord Finans AS\"\n    org_nummer: \"922222223\"\n    eierandel_prosent: 10\n    kostpris: 5000\n";
    let utgaver = [
        ("tom linje mellom", "  - selskap: \"Bekk Design AS\"\n    org_nummer: \"920000010\"\n    eierandel_prosent: 40\n    kostpris: 30000\n    datterselskap: true\n\n  - selskap: \"Fjord Finans AS\"\n    org_nummer: \"922222223\"\n    eierandel_prosent: 10\n    kostpris: 5000\n    utenlandsk: true\n"),
        ("bredere innrykk", "    - selskap: \"Bekk Design AS\"\n      org_nummer: \"920000010\"\n      eierandel_prosent: 40\n      kostpris: 30000\n      datterselskap: true\n    - selskap: \"Fjord Finans AS\"\n      org_nummer: \"922222223\"\n      eierandel_prosent: 10\n      kostpris: 5000\n      utenlandsk: true\n"),
        ("uten innrykk og annen rekkefølge", "- org_nummer: \"920000010\"\n  selskap: Bekk Design AS\n  eierandel_prosent: 40\n  kostpris: 30000\n  datterselskap: true\n- selskap: \"Fjord Finans AS\"\n  org_nummer: \"922222223\"\n  eierandel_prosent: 10\n  kostpris: 5000\n  utenlandsk: true\n"),
    ];
    for (navn, lista) in utgaver {
        let t = tempfile::tempdir().unwrap();
        skjema::skriv(t.path(), &s).unwrap();
        let fil = t.path().join("selskap.yaml");
        let yaml = fs::read_to_string(&fil).unwrap();
        assert!(yaml.contains(skjemaets), "{yaml}");
        fs::write(&fil, yaml.replacen(skjemaets, lista, 1)).unwrap();
        for _ in 0..2 {
            skjema::skriv(t.path(), &s).unwrap();
            let tekst = fs::read_to_string(&fil).unwrap();
            let poster = Selskap::les(&tekst).unwrap_or_else(|f| panic!("{navn}: {f}\n{tekst}")).eierposter;
            assert_eq!(poster.iter().map(|p| p.selskap.as_str()).collect::<Vec<_>>(), ["Bekk Design AS", "Fjord Finans AS"], "{navn}: {tekst}");
            assert!(poster[0].er_datter().unwrap() && !poster[0].utenlandsk && poster[1].utenlandsk, "{navn}: {tekst}");
        }
    }
}

/// To aksjonærer som eieren har skilt med en tom linje, eller skrevet uten innrykk: skjemaet
/// skriver hver av dem én gang. Skjemaet skriver bare over en fil det selv har skrevet, og
/// bare til åpningsbalansen går opp, så den gjør ikke det her.
#[test]
fn aksjonaerene_skrives_en_gang_uansett_hvordan_lista_er_skrevet() {
    let s = Skjema { aksjonaerer: vec![Aksjonaer { navn: "Jonas Fjell".into(), fodselsnummer: FNR.into(), antall_aksjer: 200 }, Aksjonaer { navn: "Mari Fjell".into(), fodselsnummer: "15876510089".into(), antall_aksjer: 100 }], bankinnskudd: 25_000, ..jonas() };
    for navn in ["tom linje mellom", "uten innrykk"] {
        let t = tempfile::tempdir().unwrap();
        skjema::skriv(t.path(), &s).unwrap();
        let fil = t.path().join("selskap.yaml");
        let yaml = fs::read_to_string(&fil).unwrap();
        let start = yaml.find("aksjonaerer:\n").unwrap() + "aksjonaerer:\n".len();
        let slutt = start + yaml[start..].find("\n\n").unwrap() + 1;
        let lista = &yaml[start..slutt];
        assert_eq!(lista.matches("  - navn:").count(), 2, "{lista}");
        let annen = match navn {
            "tom linje mellom" => lista.replacen("\n  - navn: \"Mari", "\n\n  - navn: \"Mari", 1),
            _ => lista.lines().map(|l| l.strip_prefix("  ").unwrap_or(l).to_string() + "\n").collect(),
        };
        assert_ne!(annen, lista);
        fs::write(&fil, format!("{}{annen}{}", &yaml[..start], &yaml[slutt..])).unwrap();
        for _ in 0..2 {
            skjema::skriv(t.path(), &s).unwrap();
            let tekst = fs::read_to_string(&fil).unwrap();
            Selskap::les(&tekst).unwrap_or_else(|f| panic!("{navn}: {f}\n{tekst}"));
            assert_eq!(tekst.matches("- navn:").count(), 2, "{navn}: {tekst}");
            assert_eq!(skjema::les_fil(t.path()).unwrap().aksjonaerer.iter().map(|a| (a.navn.as_str(), a.antall_aksjer)).collect::<Vec<_>>(), [("Jonas Fjell", 200), ("Mari Fjell", 100)], "{navn}: {tekst}");
        }
    }
}

#[test]
fn et_utfylt_skjema_gir_en_selskap_yaml_som_leses_og_ikke_har_eksempeldata() {
    let t = tempfile::tempdir().unwrap();
    assert!(skjema::kan_fylles(t.path()));
    let mut s = jonas();
    // Kjøpt i året som føres nå, så kjøpet ikke hører til åpningsbalansen.
    let i_aar = chrono::Datelike::year(&ekorn_core::i_dag());
    s.eierposter.push(Eierpost { selskap: "Bekk Design AS".into(), org_nummer: "920000010".into(), eierandel_prosent: "100".into(), kostpris: 30_000, nedskrevet: 0, kjopt_aar: Some(i_aar - 1), solgt_aar: Some(i_aar) });
    assert!(skjema::feil(&s).is_empty(), "{:?}", skjema::feil(&s));
    // Født i 1860: gyldig, men ikke et testnummer og ikke en levende person.
    s.aksjonaerer[0].fodselsnummer = "01016050012".into();
    skjema::skriv(t.path(), &s).unwrap();
    let yaml = fs::read_to_string(t.path().join("selskap.yaml")).unwrap();
    let selskap = Selskap::les(&yaml).unwrap();
    assert_eq!(selskap.navn, "Fjellbekk Invest AS");
    assert_eq!(selskap.org_nummer, ORGNR);
    assert_eq!(selskap.stiftelsesaar, Some(2025));
    assert_eq!(selskap.aksjekapital, 3_000_000, "øre");
    assert_eq!(selskap.aapning.bank, 3_000_000);
    assert_eq!(selskap.eierposter.len(), 1);
    assert_eq!(selskap.eierposter[0].kjopt_aar, Some(i_aar - 1));
    assert_eq!(selskap.eierposter[0].solgt_aar, Some(i_aar));
    assert!(kjerne::eksempeldata(&selskap).is_none(), "{:?}", kjerne::eksempeldata(&selskap));
    // Forklaringene i malen står igjen, og ingenting fra eksempelet.
    assert!(yaml.contains("# Åpningsbalanse") && yaml.contains("stiftelsesdato: \"2025-03-14\""), "{yaml}");
    for eksempel in ["Eksempel Holding", "Kari Nordmann", "Fjordheim", "123456789", "Eksempelgata"] {
        assert!(!yaml.contains(&format!("\"{eksempel}")) && !yaml.contains(&format!(": {eksempel}")), "{eksempel} står igjen:\n{yaml}");
    }
    assert!(yaml.contains("innbetalt_kapital_per_aksje: 100"), "{yaml}");
    // .gitignore kommer med, så fødselsnummeret holdes utenfor git.
    assert!(t.path().join(".gitignore").exists());
    // Nå har fila selskapets egne opplysninger, og skjemaet skriver ikke over dem.
    assert!(!skjema::kan_fylles(t.path()));
    let feil = skjema::skriv(t.path(), &jonas()).unwrap_err();
    assert!(feil.contains("selskap.yaml") && feil.contains("Ingenting er endret"), "{feil}");
}

#[test]
fn malen_med_eksempeldata_kan_fylles_ut_fra_skjemaet() {
    let t = tempfile::tempdir().unwrap();
    kjerne::start(t.path()).unwrap();
    assert!(skjema::kan_fylles(t.path()));
    skjema::skriv(t.path(), &jonas()).unwrap();
    let selskap = Selskap::les(&fs::read_to_string(t.path().join("selskap.yaml")).unwrap()).unwrap();
    assert_eq!(selskap.navn, "Fjellbekk Invest AS");
    assert!(selskap.eierposter.is_empty());
}

#[test]
fn feil_i_skjemaet_sies_ved_feltet_og_ingenting_skrives() {
    let t = tempfile::tempdir().unwrap();
    let mut s = jonas();
    s.org_nummer = "915429883".into();
    s.aksjonaerer[0].fodselsnummer = "24847799355".into();
    s.stiftelsesdato = "31.02.2025".into();
    s.navn = " ".into();
    s.aksjonaerer[0].antall_aksjer = 0;
    s.eierposter.push(Eierpost { selskap: "Bekk Design AS".into(), org_nummer: "12345".into(), eierandel_prosent: "mye".into(), kostpris: 1, nedskrevet: 0, kjopt_aar: Some(2025), solgt_aar: Some(2024) });
    let feil = skjema::feil(&s);
    let felt: Vec<&str> = feil.iter().map(|(f, _)| f.as_str()).collect();
    for f in ["navn", "org_nummer", "aksjonaer.0.fodselsnummer", "stiftelsesdato", "aksjonaer.0.antall_aksjer", "eierpost.org_nummer", "eierpost.eierandel_prosent", "eierpost.solgt_aar"] {
        assert!(felt.contains(&f), "{f} mangler i {feil:?}");
    }
    // Fødselsnummeret står aldri i en melding.
    assert!(feil.iter().all(|(_, m)| !m.contains("24847799355")), "{feil:?}");
    assert!(skjema::skriv(t.path(), &s).is_err());
    assert!(!t.path().join("selskap.yaml").exists());
}

/// Eieren har ikke tallene for åpningsbalansen for hånden. Selskapet lagres likevel, og
/// det som ikke går opp er et åpent punkt ved feltene, ikke en feil som stopper lagringen.
#[test]
fn aapningsbalansen_som_ikke_gaar_opp_stopper_ikke_lagringen() {
    let mut s = jonas();
    s.bankinnskudd = 0;
    assert!(skjema::feil(&s).is_empty(), "{:?}", skjema::feil(&s));
    let m = skjema::aapning_avvik(&s).expect("balansen går ikke opp");
    assert!(m.starts_with("Går ikke opp ennå") && m.contains("0 kr") && m.contains("30 000 kr"), "{m}");
    assert!(m.len() < 120, "kort: {m}");
    // Kjøpt i et år Ekorn fører: ikke med i åpningsbalansen.
    let mut s = jonas();
    s.eierposter.push(Eierpost { selskap: "Bekk Design AS".into(), org_nummer: "920000010".into(), eierandel_prosent: "40".into(), kostpris: 10_000, nedskrevet: 0, kjopt_aar: None, solgt_aar: None });
    assert!(skjema::aapning_avvik(&s).is_some());
    s.bankinnskudd = 20_000;
    assert!(skjema::aapning_avvik(&s).is_none());
}

/// Selskapet lagres med en åpningsbalanse som ikke er ferdig. Oversikten og veiviseren sier
/// det, ingen år føres før den går opp, og skjemaet kan åpnes igjen for å gjøre den ferdig.
#[test]
fn en_uferdig_aapningsbalanse_er_et_aapent_punkt_til_den_gaar_opp() {
    use ekorn_core::utseende::Utseende;
    use ekorn_core::vindu::veiviser::{self as vv, Innhold};
    let t = tempfile::tempdir().unwrap();
    let rot = t.path();
    let mut s = jonas();
    s.bankinnskudd = 0;
    let k = skjema::skriv(rot, &s).unwrap();
    assert!(k.linjer.iter().any(|l| l.contains("Åpningsbalansen er ikke ferdig")), "{:?}", k.linjer);
    // Det første året kan ikke føres, og det sies hvorfor.
    fs::create_dir(rot.join("2025")).unwrap();
    let neste = kjerne::status(rot, 2025).neste.unwrap_or_default();
    assert!(neste.contains("Åpningsbalansen er ikke ferdig") && neste.contains("30 000 kr"), "{neste}");
    assert!(kjerne::aapning_uferdig(rot, 2025).is_some());
    match vv::side(rot, 2025, &Utseende::default()).innhold {
        Innhold::KanIkkeStarte { feil, .. } => assert!(feil.contains("Åpningsbalansen"), "{feil}"),
        annet => panic!("veiviseren starter: {annet:?}"),
    }
    let o = ekorn_core::vindu::oversikt::oversikt(rot, &Utseende::default(), chrono::NaiveDate::from_ymd_opt(2026, 2, 1).unwrap());
    let fyll = o.tilbud.iter().find(|t| t.id == "fyll_inn").expect("knappen som åpner skjemaet");
    assert!(fyll.tekst.contains("Åpningsbalansen"), "{}", fyll.tekst);
    // Skjemaet kan åpnes igjen, med det som er lagret. Fødselsnummeret leses ikke inn.
    assert!(skjema::kan_fylles(rot));
    let lest = skjema::les_fil(rot).expect("skjemaet leses fra fila");
    assert_eq!((lest.navn.as_str(), lest.antall_aksjer, lest.aksjonaerer.len()), ("Fjellbekk Invest AS", 300, 1));
    assert_eq!((lest.aksjonaerer[0].navn.as_str(), lest.aksjonaerer[0].fodselsnummer.as_str()), ("Jonas Fjell", ""));
    assert_eq!(lest.stiftelsesdato, "14.03.2025");
    // Et tomt fødselsnummer for en aksjonær som er lagret fra før, beholder det som står.
    let mut ny = lest.clone();
    ny.bankinnskudd = 30_000;
    skjema::fyll_fra_fil(rot, &mut ny);
    assert_eq!(ny.aksjonaerer[0].fodselsnummer, FNR);
    // Det eieren har lagt til i fila selv, står igjen etter at skjemaet er lagret på nytt.
    let yaml = fs::read_to_string(rot.join("selskap.yaml")).unwrap().replace("tinginnskudd_ved_stiftelse: 0 ", "tinginnskudd_ved_stiftelse: 5000 ");
    assert!(yaml.contains("tinginnskudd_ved_stiftelse: 5000"), "{yaml}");
    fs::write(rot.join("selskap.yaml"), &yaml).unwrap();
    skjema::skriv(rot, &ny).unwrap();
    let yaml = fs::read_to_string(rot.join("selskap.yaml")).unwrap();
    assert!(yaml.contains("tinginnskudd_ved_stiftelse: 5000") && yaml.contains(FNR), "{yaml}");
    assert_eq!(yaml.matches("# Stamdata for selskapet").count(), 1, "{yaml}");
    // Nå går den opp: ingenting mer å gjøre her, og skjemaet åpnes ikke igjen.
    assert!(kjerne::aapning_uferdig(rot, 2025).is_none());
    assert!(!skjema::kan_fylles(rot));
    assert!(!kjerne::status(rot, 2025).neste.unwrap_or_default().contains("Åpningsbalansen"));
}

/// Holdingselskapet eies av to: begge kommer i fila, og aksjene må gå opp i selskapets antall.
#[test]
fn flere_aksjonaerer_kommer_i_fila_og_aksjene_maa_gaa_opp() {
    let t = tempfile::tempdir().unwrap();
    let mut s = jonas();
    s.aksjonaerer = vec![
        Aksjonaer { navn: "Jonas Fjell".into(), fodselsnummer: FNR.into(), antall_aksjer: 150 },
        Aksjonaer { navn: "Kari Fjell".into(), fodselsnummer: "15876510089".into(), antall_aksjer: 100 },
    ];
    let feil = skjema::feil(&s);
    let (_, m) = feil.iter().find(|(f, _)| f == "antall_aksjer").expect("aksjene går ikke opp");
    assert!(m.contains("250") && m.contains("300"), "{m}");
    s.aksjonaerer[1].antall_aksjer = 150;
    assert!(skjema::feil(&s).is_empty(), "{:?}", skjema::feil(&s));
    skjema::skriv(t.path(), &s).unwrap();
    let yaml = fs::read_to_string(t.path().join("selskap.yaml")).unwrap();
    let selskap = Selskap::les(&yaml).unwrap();
    let navn: Vec<&str> = selskap.eiere.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(navn, ["Jonas Fjell", "Kari Fjell"]);
    assert_eq!(yaml.matches("innbetalt_kapital_per_aksje: 100").count(), 2, "{yaml}");
    kjerne::selskap_klart(t.path()).unwrap();
    // En aksjonær uten navn sies ved den aksjonæren.
    let mut s = jonas();
    s.aksjonaerer.push(Aksjonaer { navn: String::new(), fodselsnummer: String::new(), antall_aksjer: 0 });
    let felt: Vec<String> = skjema::feil(&s).into_iter().map(|(f, _)| f).collect();
    assert!(felt.contains(&"aksjonaer.1.navn".to_string()) && felt.contains(&"aksjonaer.1.fodselsnummer".to_string()), "{felt:?}");
    assert!(!felt.iter().any(|f| f.starts_with("aksjonaer.0")), "{felt:?}");
    // Ingen aksjonærer: det sies.
    s.aksjonaerer.clear();
    assert!(skjema::feil(&s).iter().any(|(f, _)| f == "aksjonaerer"));
}

/// Samme fødselsnummer på to aksjonærer er en skrivefeil: oppgaven ville vist én person to
/// ganger. Meldingen navngir den andre aksjonæren, aldri nummeret.
#[test]
fn to_aksjonaerer_kan_ikke_ha_samme_fodselsnummer() {
    let t = tempfile::tempdir().unwrap();
    let mut s = jonas();
    s.aksjonaerer = vec![
        Aksjonaer { navn: "Jonas Fjell".into(), fodselsnummer: FNR.into(), antall_aksjer: 150 },
        Aksjonaer { navn: "Kari Fjell".into(), fodselsnummer: "248477 99354".into(), antall_aksjer: 150 },
    ];
    let feil = skjema::feil(&s);
    let (_, m) = feil.iter().find(|(f, _)| f == "aksjonaer.1.fodselsnummer").expect("samme nummer to ganger");
    assert!(m.contains("Jonas Fjell") && !m.contains(FNR), "{m}");
    assert!(!feil.iter().any(|(f, _)| f == "aksjonaer.0.fodselsnummer"), "{feil:?}");
    // Skrevet rett i fila stopper det samme før året føres.
    s.aksjonaerer[1].fodselsnummer = "15876510089".into();
    assert!(skjema::feil(&s).is_empty(), "{:?}", skjema::feil(&s));
    skjema::skriv(t.path(), &s).unwrap();
    kjerne::selskap_klart(t.path()).unwrap();
    let fil = t.path().join("selskap.yaml");
    let yaml = fs::read_to_string(&fil).unwrap();
    assert!(yaml.contains("15876510089"), "{yaml}");
    fs::write(&fil, yaml.replace("15876510089", FNR)).unwrap();
    let e = kjerne::selskap_klart(t.path()).unwrap_err();
    assert!(e.contains("Kari Fjell") && e.contains("Jonas Fjell") && !e.contains(FNR), "{e}");
}

#[test]
fn et_nummer_med_feil_lengde_sier_hvor_mange_siffer_som_er_skrevet() {
    let mut s = jonas();
    s.org_nummer = "91542988".into();
    s.aksjonaerer[0].fodselsnummer = "2484779935".into();
    let feil = skjema::feil(&s);
    let org = &feil.iter().find(|(f, _)| f == "org_nummer").unwrap().1;
    assert!(org.contains("skrevet 8 siffer") && org.contains("9 siffer"), "{org}");
    let fnr = &feil.iter().find(|(f, _)| f == "aksjonaer.0.fodselsnummer").unwrap().1;
    assert!(fnr.contains("skrevet 10 siffer") && fnr.contains("11 siffer"), "{fnr}");
    assert!(!fnr.contains("2484779935"), "{fnr}");
    // Mellomrom teller ikke som feil lengde: «915 429 882» er 9 siffer.
    s.org_nummer = "915 429 883".into();
    let org = skjema::feil(&s).into_iter().find(|(f, _)| f == "org_nummer").unwrap().1;
    assert!(org.contains("kontrollsiffer") && !org.contains("du har skrevet"), "{org}");
    // Et tomt felt ber om nummeret, i stedet for å telle 0 siffer.
    s.aksjonaerer[0].fodselsnummer = String::new();
    let fnr = skjema::feil(&s).into_iter().find(|(f, _)| f == "aksjonaer.0.fodselsnummer").unwrap().1;
    assert!(fnr.starts_with("Skriv") && !fnr.contains("0 siffer"), "{fnr}");
}

#[test]
fn eksempelets_egne_kommentarer_kommer_ikke_med_i_fila() {
    let t = tempfile::tempdir().unwrap();
    skjema::skriv(t.path(), &jonas()).unwrap();
    let yaml = fs::read_to_string(t.path().join("selskap.yaml")).unwrap();
    for rest in ["her: brukt til", "Bytt ut eksempeldataene", "kopier den", "syntetisk testnummer"] {
        assert!(!yaml.contains(rest), "«{rest}» står igjen:\n{yaml}");
    }
    assert!(yaml.contains("skal IKKE i git"), "{yaml}");
    // Og på engelsk: setningen om lånet slutter fortsatt pent.
    let en = ekorn_core::sprak::med(ekorn_core::sprak::Sprak::En, || skjema::yaml(kjerne::MAL_SELSKAP[1].1, &jonas()));
    for rest in ["here: used", "Replace the example data", "copy it to", "synthetic test number"] {
        assert!(!en.contains(rest), "«{rest}» står igjen:\n{en}");
    }
    assert!(en.contains("start of the\n") && en.contains("# year.\n"), "{en}");
    assert!(en.contains("filled in from the form"), "{en}");
}

#[test]
fn skjemaet_lagres_ogsaa_paa_engelsk() {
    // Den engelske malen har en kommentar på linja `selskap:`. Feltene skal fylles likevel.
    let t = tempfile::tempdir().unwrap();
    ekorn_core::sprak::med(ekorn_core::sprak::Sprak::En, || skjema::skriv(t.path(), &jonas())).unwrap();
    let selskap = Selskap::les(&fs::read_to_string(t.path().join("selskap.yaml")).unwrap()).unwrap();
    assert_eq!(selskap.navn, "Fjellbekk Invest AS");
    assert_eq!(selskap.org_nummer, ORGNR);
}

/// Overkurs fylles inn i skjemaet, teller i åpningsbalansen, og det aksjonærene har betalt inn
/// følger med til aksjonærregisteroppgaven.
#[test]
fn overkurs_i_skjemaet_lagres_og_leses_tilbake() {
    use ekorn_core::vindu::skjema as vs;
    let balanse = vs::grupper().into_iter().find(|g| g.id == "balanse").unwrap();
    let ider: Vec<&str> = balanse.felt.iter().map(|f| f.id).collect();
    assert_eq!(ider[..5], ["bankinnskudd", "utsatt_skattefordel", "overkursfond", "innbetalt_overkurs", "annen_egenkapital"]);
    let t = tempfile::tempdir().unwrap();
    let s = Skjema { bankinnskudd: 100_000, overkursfond: 60_000, innbetalt_overkurs: 65_000, annen_egenkapital: 10_000, ..jonas() };
    assert_eq!(skjema::feil(&s), []);
    assert_eq!(skjema::aapning_sider(&s), (10_000_000, 10_000_000));
    skjema::skriv(t.path(), &s).unwrap();
    let yaml = fs::read_to_string(t.path().join("selskap.yaml")).unwrap();
    assert_eq!(Selskap::les(&yaml).unwrap().aapning.overkurs, 6_000_000);
    assert!(yaml.contains("\n  innbetalt_overkurs: 65000"), "{yaml}");
    let lest = skjema::les_fil(t.path()).unwrap();
    assert_eq!((lest.overkursfond, lest.innbetalt_overkurs), (60_000, 65_000));
    let verdier = vs::feltverdier(&lest);
    assert!(verdier.contains(&("overkursfond", "60000".into())) && verdier.contains(&("innbetalt_overkurs", "65000".into())), "{verdier:?}");
}

/// Uten tallet for innbetalt overkurs lagres skjemaet, men feltet skrives ikke som 0:
/// `ekorn config` spør når det trengs.
#[test]
fn innbetalt_overkurs_som_mangler_blir_ikke_null() {
    let t = tempfile::tempdir().unwrap();
    skjema::skriv(t.path(), &Skjema { bankinnskudd: 90_000, overkursfond: 60_000, ..jonas() }).unwrap();
    let yaml = fs::read_to_string(t.path().join("selskap.yaml")).unwrap();
    assert!(!yaml.lines().any(|l| l.trim_start().starts_with("innbetalt_overkurs:")), "{yaml}");
}

#[test]
fn negativ_overkurs_er_en_feil() {
    for s in [Skjema { overkursfond: -1, ..jonas() }, Skjema { innbetalt_overkurs: -1, ..jonas() }] {
        assert_eq!(skjema::feil(&s).len(), 1, "{:?}", skjema::feil(&s));
    }
}

/// Et feltnavn Ekorn ikke kjenner, ble lest som ingenting. Går balansen ikke opp, sies det
/// hvilket felt det gjelder.
#[test]
fn ukjent_felt_i_aapningsbalansen_nevnes_naar_den_ikke_gaar_opp() {
    let t = tempfile::tempdir().unwrap();
    skjema::skriv(t.path(), &Skjema { bankinnskudd: 90_000, overkursfond: 60_000, ..jonas() }).unwrap();
    let fil = t.path().join("selskap.yaml");
    let yaml = fs::read_to_string(&fil).unwrap();
    assert!(yaml.contains("  overkursfond: 60000"), "{yaml}");
    fs::write(&fil, yaml.replace("  overkursfond: 60000", "  overkurs: 60000")).unwrap();
    let m = kjerne::aapning_uferdig(t.path(), 2025).expect("balansen går ikke opp");
    assert!(m.contains("«overkurs»") && m.contains("overkursfond"), "{m}");
}

/// En fil fra en eldre versjon av skjemaet har ikke linja for overkurs. Åpnes skjemaet igjen,
/// skal overkursen inn i fila likevel.
#[test]
fn overkurs_kommer_med_i_en_fil_fra_en_eldre_versjon() {
    let t = tempfile::tempdir().unwrap();
    let s = Skjema { bankinnskudd: 90_000, ..jonas() };
    skjema::skriv(t.path(), &s).unwrap();
    let fil = t.path().join("selskap.yaml");
    let uten: String = fs::read_to_string(&fil).unwrap().lines().filter(|l| !l.starts_with("  overkursfond:")).map(|l| format!("{l}\n")).collect();
    fs::write(&fil, uten).unwrap();
    skjema::skriv(t.path(), &Skjema { overkursfond: 60_000, innbetalt_overkurs: 60_000, ..s }).unwrap();
    let yaml = fs::read_to_string(&fil).unwrap();
    assert_eq!(Selskap::les(&yaml).unwrap().aapning.overkurs, 6_000_000, "{yaml}");
    assert!(kjerne::aapning_uferdig(t.path(), 2025).is_none());
}

/// Skjemaet har ikke felt for kontoen hos megleren: eieren skriver den i fila. Summen av
/// åpningsbalansen regner den med, og den står igjen når skjemaet lagres på nytt.
#[test]
fn skjemaet_regner_med_det_som_staar_hos_megleren_i_fila() {
    let t = tempfile::tempdir().unwrap();
    let rot = t.path();
    skjema::skriv(rot, &jonas()).unwrap();
    let yaml = fs::read_to_string(rot.join("selskap.yaml")).unwrap();
    assert_eq!(yaml.matches("\n  bankinnskudd:").count(), 1, "{yaml}");
    let yaml = yaml.replace("\n  bankinnskudd:", "\n  innskudd_hos_megler: 2000\n  bankinnskudd:")
        + "boersnoterte_aksjer:\n  - isin: NO0010096985\n    navn: Equinor\n    kjopt: 2024-05-01\n    antall: 100\n    kostpris: 10000.50\n    nedskrevet: 2000\n";
    fs::write(rot.join("selskap.yaml"), &yaml).unwrap();
    // 2 000 i innskudd og aksjer bokført til 8 000,50: med øre, og ikke i hele kroner.
    let mut lest = skjema::les_fil(rot).expect("skjemaet leses fra fila");
    assert_eq!(lest.hos_megler, 1_000_050);
    let avvik = skjema::aapning_avvik(&lest).expect("egenkapitalen mangler det som står hos megleren");
    assert!(avvik.contains("eiendeler 40 000,50 kr"), "{avvik}");
    assert!(kjerne::aapning_uferdig(rot, 2025).is_some());
    // Skjemaet slik vinduet leser det fra feltene, har ikke tallet før fila er lest.
    lest.hos_megler = 0;
    lest.annen_egenkapital = 10_000;
    skjema::fyll_fra_fil(rot, &mut lest);
    assert_eq!(lest.hos_megler, 1_000_050);
    // 50 øre kan ikke skrives i skjemaet: da står avviket, og med hele kroner i fila går den opp.
    assert!(skjema::aapning_avvik(&lest).is_some());
    fs::write(rot.join("selskap.yaml"), yaml.replace("kostpris: 10000.50", "kostpris: 10000")).unwrap();
    skjema::fyll_fra_fil(rot, &mut lest);
    assert_eq!(skjema::aapning_avvik(&lest), None);
    let (tekst, opp) = ekorn_core::vindu::skjema::balanse(&lest);
    assert!(opp && tekst.contains("10 000 kr hos megler"), "{tekst}");
    let k = skjema::skriv(rot, &lest).unwrap();
    assert!(!k.linjer.iter().any(|l| l.contains("ikke ferdig")), "{:?}", k.linjer);
    let yaml = fs::read_to_string(rot.join("selskap.yaml")).unwrap();
    assert!(yaml.contains("innskudd_hos_megler: 2000") && yaml.contains("boersnoterte_aksjer:") && yaml.contains("annen_egenkapital: 10000"), "{yaml}");
    assert_eq!(kjerne::aapning_uferdig(rot, 2025), None);
}

/// Et utbytte selskapet hadde til gode 01.01 står i fila og har ikke et felt i skjemaet.
/// Skjemaet regner det med i eiendelene, og lar det stå når det lagres.
#[test]
fn skjemaet_regner_med_utbytte_til_gode_i_fila() {
    let t = tempfile::tempdir().unwrap();
    let rot = t.path();
    skjema::skriv(rot, &jonas()).unwrap();
    let yaml = fs::read_to_string(rot.join("selskap.yaml")).unwrap();
    fs::write(rot.join("selskap.yaml"), yaml.replace("\n  bankinnskudd:", "\n  utbytte_til_gode: 5000\n  bankinnskudd:")).unwrap();
    let mut lest = skjema::les_fil(rot).expect("skjemaet leses fra fila");
    assert_eq!(lest.til_gode, 500_000);
    assert!(skjema::aapning_avvik(&lest).is_some(), "egenkapitalen mangler utbyttet til gode");
    lest.til_gode = 0;
    lest.annen_egenkapital += 5_000;
    skjema::fyll_fra_fil(rot, &mut lest);
    assert_eq!(skjema::aapning_avvik(&lest), None);
    let (tekst, opp) = ekorn_core::vindu::skjema::balanse(&lest);
    assert!(opp && tekst.contains("5 000 kr i utbytte til gode"), "{tekst}");
    skjema::skriv(rot, &lest).unwrap();
    let yaml = fs::read_to_string(rot.join("selskap.yaml")).unwrap();
    assert!(yaml.contains("utbytte_til_gode: 5000"), "{yaml}");
    assert_eq!(kjerne::aapning_uferdig(rot, 2025), None);
}

/// En salgssum selskapet hadde til gode 01.01 står i fila og har ikke et felt i skjemaet.
/// Skjemaet regner den med i eiendelene, og lar den stå når det lagres.
#[test]
fn skjemaet_regner_med_salgssum_til_gode_i_fila() {
    let t = tempfile::tempdir().unwrap();
    let rot = t.path();
    skjema::skriv(rot, &jonas()).unwrap();
    let yaml = fs::read_to_string(rot.join("selskap.yaml")).unwrap();
    fs::write(rot.join("selskap.yaml"), yaml.replace("\n  bankinnskudd:", "\n  salgssum_til_gode: 80000\n  bankinnskudd:")).unwrap();
    let mut lest = skjema::les_fil(rot).expect("skjemaet leses fra fila");
    assert_eq!(lest.salgssum, 8_000_000);
    assert!(skjema::aapning_avvik(&lest).is_some(), "egenkapitalen mangler salgssummen");
    lest.salgssum = 0;
    lest.annen_egenkapital += 80_000;
    skjema::fyll_fra_fil(rot, &mut lest);
    assert_eq!(skjema::aapning_avvik(&lest), None);
    let (tekst, opp) = ekorn_core::vindu::skjema::balanse(&lest);
    assert!(opp && tekst.contains("80 000 kr i salgssum til gode"), "{tekst}");
    skjema::skriv(rot, &lest).unwrap();
    let yaml = fs::read_to_string(rot.join("selskap.yaml")).unwrap();
    assert!(yaml.contains("salgssum_til_gode: 80000"), "{yaml}");
    assert_eq!(kjerne::aapning_uferdig(rot, 2025), None);
}

/// Et lån selskapet hadde gitt et annet selskap 01.01 står i fila, med låntakeren, og har
/// ikke felt i skjemaet. Skjemaet regner det med i eiendelene, og lar begge stå når det lagres.
#[test]
fn skjemaet_regner_med_laan_selskapet_har_gitt_i_fila() {
    let t = tempfile::tempdir().unwrap();
    let rot = t.path();
    skjema::skriv(rot, &jonas()).unwrap();
    let yaml = fs::read_to_string(rot.join("selskap.yaml")).unwrap();
    assert!(yaml.contains("\nlaantakere: []\n"), "{yaml}");
    let med_laan = yaml.replace("\n  bankinnskudd:", "\n  andre_langsiktige_fordringer: 40000\n  bankinnskudd:").replace("\nlaantakere: []\n", "\nlaantakere:\n  - selskap: \"Nabo Eiendom AS\"\n    org_nummer: \"912345678\"\n");
    fs::write(rot.join("selskap.yaml"), med_laan).unwrap();
    let mut lest = skjema::les_fil(rot).expect("skjemaet leses fra fila");
    assert_eq!(lest.utlaan, 4_000_000);
    assert!(skjema::aapning_avvik(&lest).is_some(), "egenkapitalen mangler lånet");
    lest.utlaan = 0;
    lest.annen_egenkapital += 40_000;
    skjema::fyll_fra_fil(rot, &mut lest);
    assert_eq!(skjema::aapning_avvik(&lest), None);
    let (tekst, opp) = ekorn_core::vindu::skjema::balanse(&lest);
    assert!(opp && tekst.contains("40 000 kr i lån til andre selskaper"), "{tekst}");
    skjema::skriv(rot, &lest).unwrap();
    let yaml = fs::read_to_string(rot.join("selskap.yaml")).unwrap();
    assert!(yaml.contains("andre_langsiktige_fordringer: 40000") && yaml.contains("laantakere:\n  - selskap: \"Nabo Eiendom AS\""), "{yaml}");
    assert_eq!(kjerne::aapning_uferdig(rot, 2025), None);
}

/// Aksjer som var skrevet ned før det første året i Ekorn: skjemaet tar imot beløpet, balansen
/// regner med det aksjene sto til, og selskap.yaml får det med.
#[test]
fn aksjer_som_var_skrevet_ned_lagres_med_nedskrivningen() {
    let t = tempfile::tempdir().unwrap();
    // Aksjene kostet 50 000 kr og sto til 20 000 kr i balansen.
    let mut s = Skjema { bankinnskudd: 30_000, annen_egenkapital: 20_000, ..jonas() };
    s.eierposter.push(Eierpost { selskap: "Bekk Design AS".into(), org_nummer: "920000010".into(), eierandel_prosent: "10".into(), kostpris: 50_000, nedskrevet: 30_000, kjopt_aar: None, solgt_aar: None });
    assert!(skjema::feil(&s).is_empty(), "{:?}", skjema::feil(&s));
    assert_eq!(skjema::aapning_sider(&s), (5_000_000, 5_000_000));
    skjema::skriv(t.path(), &s).unwrap();
    let yaml = fs::read_to_string(t.path().join("selskap.yaml")).unwrap();
    assert!(yaml.contains("    kostpris: 50000\n    nedskrevet: 30000\n"), "{yaml}");
    let selskap = Selskap::les(&yaml).unwrap();
    assert_eq!((selskap.aapning.andre, selskap.aapning.ned_andre), (5_000_000, 3_000_000));
    assert_eq!(skjema::les_fil(t.path()).unwrap().eierposter[0].nedskrevet, 30_000);
    // Uten nedskrivning står ikke linja i fila.
    s.eierposter[0].nedskrevet = 0;
    s.annen_egenkapital = 50_000;
    let uten = tempfile::tempdir().unwrap();
    skjema::skriv(uten.path(), &s).unwrap();
    assert!(fs::read_to_string(uten.path().join("selskap.yaml")).unwrap().lines().all(|l| !l.starts_with("    nedskrevet:")));
    // Mer enn aksjene kostet, eller på aksjer kjøpt i et år Ekorn fører, sies ved feltet.
    for (nedskrevet, kjopt_aar) in [(60_000, None), (10_000, Some(2025))] {
        s.eierposter[0] = Eierpost { nedskrevet, kjopt_aar, ..s.eierposter[0].clone() };
        let felt: Vec<String> = skjema::feil(&s).into_iter().map(|(f, _)| f).collect();
        assert!(felt.contains(&"eierpost.nedskrevet".to_string()), "{felt:?}");
    }
}

/// En kapitalforhøyelse skrives inn i selskap.yaml for hånd: skjemaet har ikke felt for den.
/// Skjemaet skriver ikke over en fil som er fylt ut, så forhøyelsen blir stående.
#[test]
fn skjemaet_skriver_ikke_over_en_kapitalforhoyelse_i_fila() {
    let t = tempfile::tempdir().unwrap();
    let rot = t.path();
    skjema::skriv(rot, &jonas()).unwrap();
    let yaml = fs::read_to_string(rot.join("selskap.yaml")).unwrap();
    let foer = Selskap::les(&yaml).unwrap();
    // Like mange nye aksjer som før, til samme pålydende, og 50 000 kr i overkurs.
    let endring = format!(
        "kapitalendringer:\n  - type: nye_aksjer\n    vedtatt: 2026-04-02\n    registrert: 2026-05-12\n    aksjekapital: {}\n    overkurs: 50000\n    nye_aksjer:\n      - aksjonaer: \"{}\"\n        antall: {}\n",
        foer.aksjekapital / 100,
        foer.eiere[0].0,
        foer.aksjer[0]
    );
    fs::write(rot.join("selskap.yaml"), format!("{yaml}{endring}")).unwrap();
    let lest = skjema::les_fil(rot).expect("skjemaet leses fra fila");
    assert!(skjema::skriv(rot, &lest).is_err());
    let etter = fs::read_to_string(rot.join("selskap.yaml")).unwrap();
    assert_eq!(etter, format!("{yaml}{endring}"));
    let selskap = Selskap::les(&etter).unwrap();
    assert_eq!(selskap.kapitalendringer.len(), 1);
    assert_eq!(selskap.aksjekapital_ved("2026-05-12"), 2 * foer.aksjekapital);
    assert_eq!(selskap.aksjer_ved("2026-12-31")[0], 2 * foer.aksjer[0]);
}

/// Et lån i banken fra før det første året i Ekorn står i åpningsbalansen, sammen med
/// rentene som var påløpt 01.01. Uten lån kan ingenting være påløpt.
#[test]
fn laan_i_banken_i_skjemaet_lagres_og_leses_tilbake() {
    use ekorn_core::vindu::skjema as vs;
    let t = tempfile::tempdir().unwrap();
    let mut s = Skjema { bankinnskudd: 35_000, gjeld_til_kredittinstitusjoner: 1_000_000, paaloepte_renter: 5_000, ..jonas() };
    s.eierposter.push(Eierpost { selskap: "Bekk Design AS".into(), org_nummer: "920000010".into(), eierandel_prosent: "10".into(), kostpris: 1_000_000, nedskrevet: 0, kjopt_aar: None, solgt_aar: None });
    assert_eq!(skjema::feil(&s), []);
    assert_eq!(skjema::aapning_sider(&s), (103_500_000, 103_500_000));
    skjema::skriv(t.path(), &s).unwrap();
    let yaml = fs::read_to_string(t.path().join("selskap.yaml")).unwrap();
    let selskap = Selskap::les(&yaml).unwrap();
    assert_eq!((selskap.aapning.banklaan, selskap.aapning.paalopt), (100_000_000, 500_000));
    let lest = skjema::les_fil(t.path()).unwrap();
    assert_eq!((lest.gjeld_til_kredittinstitusjoner, lest.paaloepte_renter), (1_000_000, 5_000));
    let verdier = vs::feltverdier(&lest);
    assert!(verdier.contains(&("gjeld_til_kredittinstitusjoner", "1000000".into())) && verdier.contains(&("paaloepte_renter", "5000".into())), "{verdier:?}");

    // Uten lån i banken skrives ingen av feltene, og påløpte renter alene er en feil.
    let uten = tempfile::tempdir().unwrap();
    skjema::skriv(uten.path(), &jonas()).unwrap();
    let yaml = fs::read_to_string(uten.path().join("selskap.yaml")).unwrap();
    assert!(!yaml.lines().any(|l| l.trim_start().starts_with("gjeld_til_kredittinstitusjoner:") || l.trim_start().starts_with("paaloepte_renter:")), "{yaml}");
    let ids: Vec<String> = skjema::feil(&Skjema { paaloepte_renter: 5_000, ..jonas() }).into_iter().map(|(id, _)| id).collect();
    assert_eq!(ids, ["paaloepte_renter"]);
    let ids: Vec<String> = skjema::feil(&Skjema { gjeld_til_kredittinstitusjoner: -1, ..jonas() }).into_iter().map(|(id, _)| id).collect();
    assert_eq!(ids, ["gjeld_til_kredittinstitusjoner"]);
}

/// Utsatt skattefordel fra før det første året i Ekorn står i åpningsbalansen, blant
/// eiendelene. Uten en skrives ikke linja.
#[test]
fn utsatt_skattefordel_i_skjemaet_lagres_og_leses_tilbake() {
    use ekorn_core::vindu::skjema as vs;
    let t = tempfile::tempdir().unwrap();
    let s = Skjema { utsatt_skattefordel: 44_000, annen_egenkapital: 44_000, ..jonas() };
    assert_eq!(skjema::feil(&s), []);
    let (eiendeler, ek_gjeld) = skjema::aapning_sider(&s);
    assert_eq!(eiendeler, ek_gjeld);
    assert_eq!(eiendeler - skjema::aapning_sider(&jonas()).0, 4_400_000);
    skjema::skriv(t.path(), &s).unwrap();
    let yaml = fs::read_to_string(t.path().join("selskap.yaml")).unwrap();
    assert_eq!(Selskap::les(&yaml).unwrap().aapning.skattefordel, 4_400_000);
    let lest = skjema::les_fil(t.path()).unwrap();
    assert_eq!(lest.utsatt_skattefordel, 44_000);
    assert!(vs::feltverdier(&lest).contains(&("utsatt_skattefordel", "44000".into())));

    let uten = tempfile::tempdir().unwrap();
    skjema::skriv(uten.path(), &jonas()).unwrap();
    let yaml = fs::read_to_string(uten.path().join("selskap.yaml")).unwrap();
    assert!(!yaml.lines().any(|l| l.trim_start().starts_with("utsatt_skattefordel:")), "{yaml}");
    // Utsatt skatt (gjeld) kan ikke skrives som en negativ skattefordel.
    let ids: Vec<String> = skjema::feil(&Skjema { utsatt_skattefordel: -1, ..jonas() }).into_iter().map(|(id, _)| id).collect();
    assert_eq!(ids, ["utsatt_skattefordel"]);
}
