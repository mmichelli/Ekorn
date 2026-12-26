//! Et år der aksjer i et annet selskap skrives ned til virkelig verdi: gjennom kommandoene, fra
//! bankfila til filene til myndighetene. Tallene er syntetiske.

use std::fs;
use std::path::Path;
use std::process::Command;

const SELSKAP: &str = r#"
selskap:
  navn: "Test Holding AS"
  org_nummer: "999999999"
  daglig_leder: "Kari Eier"
  styreleder: "Kari Eier"
  forretningsadresse: "Testgata 1, 0001 Oslo"
  kontakt_epost: "kari@example.no"
  stiftelsesaar: 2020
  stiftelsesdato: "2020-03-14"
  aksjekapital: 30000
aksjonaerer:
  - navn: "Kari Eier"
    fodselsnummer: "24847799354"
    antall_aksjer: 100
    aksjeklasse: "ordinære"
    innbetalt_kapital_per_aksje: 300
aapningsbalanse:
  bankinnskudd: 50000
  annen_egenkapital: 70000
eierposter:
  - selskap: "Fjordheim Teknologi AS"
    org_nummer: "987654321"
    eierandel_prosent: 10
    kostpris: 50000
"#;

fn kjor(rot: &Path, args: &[&str]) -> (i32, String) {
    let ut = Command::new(env!("CARGO_BIN_EXE_ekorn")).arg("--mappe").arg(rot).args(args).env("EKORN_LAGER", rot.join(".konfig")).env("EKORN_SPRAK", "nb").output().unwrap();
    (ut.status.code().unwrap(), String::from_utf8_lossy(&ut.stdout).into_owned() + &String::from_utf8_lossy(&ut.stderr))
}

/// Fører 2025 med verdien eieren oppgir for aksjene i Fjordheim 31.12.
fn foer(rot: &Path, verdi: &str) {
    for (navn, innhold) in [("selskap.yaml", SELSKAP), ("b.csv", "dato,beskrivelse,belop\n2025-03-31,Gebyr nettbank,-900\n")] {
        fs::write(rot.join(navn), innhold).unwrap();
    }
    let (kode, ut) = kjor(rot, &["foer", "2025", "--bank", "b.csv", "--neste"]);
    assert_eq!(kode, 0, "{ut}");
    let verdi = format!("post0={verdi}");
    let svar: [&[&str]; 8] = [
        &["fremfoert", "ingen"],
        &["fjor", "ingen"],
        &["kontoer", "nei"],
        &["utenfor_ekorn", "nei"],
        &["verdifall", "verdi", &verdi],
        &["saldo", "oppgi", "belop=49100"],
        &["ubetalte", "ingen"],
        &["utbytte", "ingen"],
    ];
    for s in svar {
        let mut a = vec!["foer", "2025", "--svar"];
        a.extend(s);
        let (kode, ut) = kjor(rot, &a);
        assert_eq!(kode, 0, "{s:?}: {ut}");
    }
    ekorn_core::kjerne::bekreft_svar(rot, 2025, &ekorn_core::kjerne::svaravtrykk(rot, 2025).unwrap()).unwrap();
    let (kode, ut) = kjor(rot, &["foer", "2025", "--skriv"]);
    assert_eq!(kode, 0, "{ut}");
}

/// Aksjene i Fjordheim (kostpris 50 000 kr) er verdt 20 000 kr 31.12.2025. Nedskrivningen på
/// 30 000 kr er en kostnad i regnskapet uten fradrag i skattemeldingen, og aksjene står til
/// 20 000 kr i det som sendes inn.
#[test]
fn et_aar_med_nedskrevne_aksjer_fra_bankfila_til_innsendingen() {
    let t = tempfile::tempdir().unwrap();
    let rot = t.path();
    foer(rot, "20000");
    let (kode, ut) = kjor(rot, &["sjekk", "2025"]);
    assert_eq!(kode, 0, "{ut}");
    // Grunnlaget for vurderingen er påkrevd bilag: nedskrivningen står ikke i banken.
    let (_, ut) = kjor(rot, &["bilag", "2025"]);
    assert!(ut.contains("verdien av aksjene"), "{ut}");
    // Nedskrivningen står på aksjekontoen og på sin egen kostnadskonto, i hovedboken og i SAF-T.
    let spes = fs::read_to_string(rot.join("2025/spesifikasjoner.md")).unwrap();
    assert!(spes.contains("8115") && spes.contains("1350"), "{spes}");
    let saft = fs::read_to_string(rot.join("2025/saf-t.xml")).unwrap();
    assert!(saft.contains("<AccountID>8115</AccountID>"), "{saft}");
    // Den som ser over året, ser nedskrivningen.
    let (kode, ut) = kjor(rot, &["gjennomgang", "2025"]);
    assert_eq!(kode, 0, "{ut}");
    assert!(ut.contains("Nedskrivning av finansielle eiendeler | 30 000"), "{ut}");

    // Aksjene er ikke børsnoterte: formuesverdien kreves, som for alle andre aksjer.
    let (kode, ut) = kjor(rot, &["config", "2025"]);
    assert_ne!(kode, 0, "{ut}");
    assert!(ut.contains("--formuesverdi"), "{ut}");
    let (kode, ut) = kjor(rot, &["config", "2025", "--formuesverdi", "20000"]);
    assert_eq!(kode, 0, "{ut}");
    let config = fs::read_to_string(rot.join("2025/config.yaml")).unwrap();
    for linje in ["  nedskrivning_av_finansielle_eiendeler: 30000\n", "      andre_aksjer: 20000\n", "  formuesverdi_aksjer: 20000\n"] {
        assert!(config.contains(linje), "mangler {linje:?} i\n{config}");
    }
    // Ingen konto hos megler: linjene for den er ikke med.
    assert!(!config.contains("markedsbaserte_aksjer") && !config.contains("innskudd_hos_megler") && !config.contains("markedsverdi_boersnoterte_aksjer"), "{config}");

    let (kode, ut) = kjor(rot, &["innsending", "2025", "--partsnummer", "123456"]);
    assert_eq!(kode, 0, "{ut}");
    let les = |navn: &str| fs::read_to_string(rot.join("2025/innsending").join(navn)).unwrap_or_else(|_| panic!("mangler {navn}"));
    let under = les("aarsregnskap_2025_999999999_underskjema.xml");
    assert!(under.contains("Nedskrivning av finansielle eiendeler") && !under.contains("<markedsbaserteAksjer>"), "{under}");
    // Nedskrivningen er en permanent forskjell: ikke fradrag, og resultatet for skatten er
    // bare gebyret på 900 kr.
    let ns = les("skattemelding_2025_999999999_naeringsspesifikasjon.xml");
    assert!(ns.contains("<id>8115</id>") && ns.contains("regnskapsmessigNedskrivningPaaFinansielleInstrumenter") && !ns.contains("<id>1810</id>"), "{ns}");
    let i = ns.find("<id>1350</id>").unwrap_or_else(|| panic!("mangler 1350: {ns}"));
    assert!(ns[i..].chars().take(300).collect::<String>().contains("20000"), "{ns}");
    // Aksjene står i balansen, så aksjenoten sendes med årsregnskapet.
    assert!(rot.join("2025/innsending/aarsregnskap_2025_999999999_aksjenote.pdf").exists());
    let sm = les("skattemelding_2025_999999999_skattemelding.xml");
    assert!(sm.contains("900"), "{sm}");
}

/// Aksjer som er skrevet ned til null, eies fortsatt: formuesverdien kreves. Linjen i balansen
/// er tom, så årsregnskapet sendes uten aksjenoten.
#[test]
fn aksjer_skrevet_ned_til_null_er_fortsatt_eid() {
    let t = tempfile::tempdir().unwrap();
    let rot = t.path();
    foer(rot, "0");
    let (kode, ut) = kjor(rot, &["sjekk", "2025"]);
    assert_eq!(kode, 0, "{ut}");
    let (kode, ut) = kjor(rot, &["config", "2025"]);
    assert_ne!(kode, 0, "{ut}");
    assert!(ut.contains("--formuesverdi"), "{ut}");
    let (kode, ut) = kjor(rot, &["config", "2025", "--formuesverdi", "0"]);
    assert_eq!(kode, 0, "{ut}");
    let config = fs::read_to_string(rot.join("2025/config.yaml")).unwrap();
    assert!(config.contains("  nedskrivning_av_finansielle_eiendeler: 50000\n") && config.contains("      andre_aksjer: 0\n") && config.contains("  formuesverdi_aksjer: 0\n"), "{config}");
    let (kode, ut) = kjor(rot, &["innsending", "2025", "--partsnummer", "123456"]);
    assert_eq!(kode, 0, "{ut}");
    assert!(!rot.join("2025/innsending/aarsregnskap_2025_999999999_aksjenote.pdf").exists());
}

/// Fører et år med svarene gitt, i rekkefølge, og skriver regnskapet.
fn foer_aar(rot: &Path, aar: &str, bank: &str, svar: &[&[&str]]) {
    fs::write(rot.join("b.csv"), bank).unwrap();
    let (kode, ut) = kjor(rot, &["foer", aar, "--bank", "b.csv", "--neste"]);
    assert_eq!(kode, 0, "{ut}");
    for s in svar {
        let mut a = vec!["foer", aar, "--svar"];
        a.extend(*s);
        let (kode, ut) = kjor(rot, &a);
        assert_eq!(kode, 0, "{s:?}: {ut}");
    }
    let aar_tall: i32 = aar.parse().unwrap();
    ekorn_core::kjerne::bekreft_svar(rot, aar_tall, &ekorn_core::kjerne::svaravtrykk(rot, aar_tall).unwrap()).unwrap();
    let (kode, ut) = kjor(rot, &["foer", aar, "--skriv"]);
    assert_eq!(kode, 0, "{ut}");
}

/// Aksjene i Fjordheim (kostpris 50 000 kr) skrives ned til 20 000 kr i 2024 og selges for
/// 25 000 kr i 2025. Nedskrivningen går ut ved salget, tapet regnes mot kostprisen, og ingen
/// av delene virker på skatten.
#[test]
fn nedskrevne_aksjer_selges_aaret_etter() {
    let t = tempfile::tempdir().unwrap();
    let rot = t.path();
    fs::write(rot.join("selskap.yaml"), SELSKAP).unwrap();
    foer_aar(rot, "2024", "dato,beskrivelse,belop\n2024-03-31,Gebyr nettbank,-900\n", &[
        &["fremfoert", "ingen"],
        &["fjor", "ingen"],
        &["kontoer", "nei"],
        &["utenfor_ekorn", "nei"],
        &["verdifall", "verdi", "post0=20000"],
        &["saldo", "oppgi", "belop=49100"],
        &["ubetalte", "ingen"],
        &["utbytte", "ingen"],
    ]);
    let (kode, ut) = kjor(rot, &["sjekk", "2024"]);
    assert_eq!(kode, 0, "{ut}");

    fs::write(rot.join("selskap.yaml"), SELSKAP.replace("    kostpris: 50000\n", "    kostpris: 50000\n    solgt_aar: 2025\n")).unwrap();
    let bank = "dato,beskrivelse,belop\n2025-03-31,Gebyr nettbank,-900\n2025-06-01,Oppgjør aksjer Fjordheim Teknologi AS,25000\n";
    let salget = ekorn_core::veiviser::los_id(&ekorn_core::veiviser::les_bankeksport(bank, 2025).unwrap(), "linje-2");
    foer_aar(rot, "2025", bank, &[
        &[&salget, "salg", "slag=andre", "kostpris=50000"],
        &["kontoer", "nei"],
        &["utenfor_ekorn", "nei"],
        &["saldo", "oppgi", "belop=73200"],
        &["ubetalte", "ingen"],
        &["utbytte", "ingen"],
    ]);
    let (kode, ut) = kjor(rot, &["sjekk", "2025"]);
    assert_eq!(kode, 0, "{ut}");
    let md = fs::read_to_string(rot.join("2025/regnskap.md")).unwrap();
    assert!(md.contains("| Fjordheim Teknologi AS (andre aksjer) | 30 000 | 0 | 0 | 30 000 | 0 |"), "{md}");
    // Tilbakeføringen står i hovedboken rett før salget, mot aksjekontoen.
    let spes = fs::read_to_string(rot.join("2025/spesifikasjoner.md")).unwrap();
    assert!(spes.contains("8079") && spes.contains("Nedskrivningen på de solgte aksjene i Fjordheim Teknologi AS ført tilbake"), "{spes}");
    let (kode, ut) = kjor(rot, &["gjennomgang", "2025"]);
    assert_eq!(kode, 0, "{ut}");
    assert!(ut.contains("Reversering av nedskrivning av finansielle eiendeler | 30 000"), "{ut}");

    // Aksjene er solgt: ingen formuesverdi å oppgi.
    let (kode, ut) = kjor(rot, &["config", "2025"]);
    assert_eq!(kode, 0, "{ut}");
    let config = fs::read_to_string(rot.join("2025/config.yaml")).unwrap();
    for linje in ["  reversering_av_nedskrivning: 30000\n", "  tap_ved_realisasjon_av_aksjer: 25000\n", "      andre_aksjer: 0\n"] {
        assert!(config.contains(linje), "mangler {linje:?} i\n{config}");
    }
    let (kode, ut) = kjor(rot, &["innsending", "2025", "--partsnummer", "123456"]);
    assert_eq!(kode, 0, "{ut}");
    let les = |navn: &str| fs::read_to_string(rot.join("2025/innsending").join(navn)).unwrap_or_else(|_| panic!("mangler {navn}"));
    // Verken tapet eller tilbakeføringen er med i resultatet for skatten: bare gebyret.
    let ns = les("skattemelding_2025_999999999_naeringsspesifikasjon.xml");
    assert!(ns.contains("<id>8079</id>") && ns.contains("reverseringAvRegnskapsmessigNedskrivningPaaFinansielleInstrumenter") && ns.contains("regnskapsmessigTapVedRealisasjonAvFinansielleInstrumenter"), "{ns}");
    assert!(ns.contains("<aarsresultat><beloep><beloep>4100.00</beloep></beloep></aarsresultat>") && ns.contains("<skattemessigResultat><beloep><beloep>-900.00</beloep></beloep></skattemessigResultat>"), "{ns}");
    // Aksjene er ute av balansen, så årsregnskapet sendes uten aksjenoten.
    assert!(!rot.join("2025/innsending/aarsregnskap_2025_999999999_aksjenote.pdf").exists());
}
