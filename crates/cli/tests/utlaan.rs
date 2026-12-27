//! Et år der selskapet låner penger til et annet selskap: gjennom kommandoene, fra bankfila
//! til filene til myndighetene. Tallene er syntetiske.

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
  bankinnskudd: 300000
  annen_egenkapital: 320000
laantakere:
  - selskap: "LAANTAKER"
    org_nummer: "912345678"
eierposter:
  - selskap: "Fjordheim Teknologi AS"
    org_nummer: "987654321"
    eierandel_prosent: EIERANDEL
    kostpris: 50000
"#;

fn kjor(rot: &Path, args: &[&str]) -> (i32, String) {
    let ut = Command::new(env!("CARGO_BIN_EXE_ekorn")).arg("--mappe").arg(rot).args(args).env("EKORN_LAGER", rot.join(".konfig")).env("EKORN_SPRAK", "nb").output().unwrap();
    (ut.status.code().unwrap(), String::from_utf8_lossy(&ut.stdout).into_owned() + &String::from_utf8_lossy(&ut.stderr))
}

/// Fører 2025: 200 000 kr lånes ut, låntakeren betaler 4 000 kr i renter og 20 000 kr i avdrag,
/// og 6 000 kr i renter legges til lånet. `slag` er forholdet til låntakeren, slik feltene i
/// spørsmålet om lånet heter. Gir mappa med året ført, kontrollert og klart til innsending.
fn foer_aaret(laantaker: &str, eierandel: &str, slag: &str) -> tempfile::TempDir {
    let t = tempfile::tempdir().unwrap();
    let rot = t.path();
    let bank = format!("dato,beskrivelse,belop\n2025-02-01,Overføring {laantaker},-200000\n2025-03-31,Gebyr nettbank,-900\n2025-09-30,Renter {laantaker},4000\n2025-11-30,Avdrag {laantaker},20000\n");
    fs::write(rot.join("selskap.yaml"), SELSKAP.replace("LAANTAKER", laantaker).replace("EIERANDEL", eierandel)).unwrap();
    fs::write(rot.join("b.csv"), &bank).unwrap();
    let (kode, ut) = kjor(rot, &["foer", "2025", "--bank", "b.csv", "--neste"]);
    assert_eq!(kode, 0, "{ut}");
    let linjer = ekorn_core::veiviser::linje_ider(&ekorn_core::veiviser::les_bankeksport(&bank, 2025).unwrap());
    let (renter, saldo) = (format!("renter_{slag}=6000"), format!("saldo_{slag}=186000"));
    // Med et datterselskap ved inngangen til året spør veiviseren også om rentene i konsernet.
    let i_konsern = eierandel == "100";
    let svar: [&[&str]; 13] = [
        &["fremfoert", "ingen"],
        &["fjor", "ingen"],
        &[&linjer[0], "utlaan:0"],
        &[&linjer[2], "utlaan_rente:0"],
        &[&linjer[3], "utlaan_ned:0"],
        &["kontoer", "nei"],
        &["utenfor_ekorn", "nei"],
        &["verdifall", "ja"],
        &["utlaan", "oppgi", &renter, &saldo],
        &["rentebegrensning", "annet", "navn=Konsernregnskap AS", "org_nummer=911111128"],
        &["saldo", "oppgi", "belop=123100"],
        &["ubetalte", "ingen"],
        &["utbytte", "ingen"],
    ];
    for s in svar.into_iter().filter(|s| i_konsern || s[0] != "rentebegrensning") {
        let mut a = vec!["foer", "2025", "--svar"];
        a.extend(s);
        let (kode, ut) = kjor(rot, &a);
        assert_eq!(kode, 0, "{s:?}: {ut}");
    }
    ekorn_core::kjerne::bekreft_svar(rot, 2025, &ekorn_core::kjerne::svaravtrykk(rot, 2025).unwrap()).unwrap();
    let (kode, ut) = kjor(rot, &["foer", "2025", "--skriv"]);
    assert_eq!(kode, 0, "{ut}");
    let (kode, ut) = kjor(rot, &["sjekk", "2025"]);
    assert_eq!(kode, 0, "{ut}");
    let (kode, ut) = kjor(rot, &["config", "2025", "--formuesverdi", "50000"]);
    assert_eq!(kode, 0, "{ut}");
    let (kode, ut) = kjor(rot, &["innsending", "2025", "--partsnummer", "123456"]);
    assert_eq!(kode, 0, "{ut}");
    t
}

fn les(rot: &Path, fil: &str) -> String {
    fs::read_to_string(rot.join(fil)).unwrap_or_else(|e| panic!("{fil}: {e}"))
}

/// Beløpet på en kode i næringsspesifikasjonen.
fn har_post(ns: &str, kode: &str, belop: &str) -> bool {
    ns.match_indices(kode).any(|(i, _)| ns[i.saturating_sub(300)..].chars().take(600).collect::<String>().contains(belop))
}

/// Et lån til et datterselskap står på linjen for lån til foretak i samme konsern, og rentene
/// på linjen for renteinntekt fra foretak i samme konsern, i alt som sendes inn.
#[test]
fn et_laan_til_datterselskapet_fra_bankfila_til_innsendingen() {
    let t = foer_aaret("Fjordheim Teknologi AS", "100", "datter");
    let rot = t.path();
    // Låneavtalen og renteberegningen er påkrevde bilag.
    let (_, ut) = kjor(rot, &["bilag", "2025"]);
    assert!(ut.contains("Låneavtalen med låntakeren") && ut.contains("Renteberegningen for 2025"), "{ut}");
    let spes = les(rot, "2025/spesifikasjoner.md");
    assert!(spes.contains("1320") && spes.contains("8030"), "{spes}");
    let saft = les(rot, "2025/saf-t.xml");
    assert!(saft.contains("<AccountID>1320</AccountID>") && saft.contains("Lån til foretak i samme konsern"), "{saft}");
    assert!(saft.contains("<AccountID>8030</AccountID>"), "{saft}");

    let config = les(rot, "2025/config.yaml");
    assert!(config.contains("    laan_til_foretak_i_samme_konsern: 186000\n"), "{config}");
    assert!(config.contains("  renteinntekt_fra_foretak_i_samme_konsern: 10000\n") && config.contains("  andre_finansinntekter: 0\n"), "{config}");
    assert!(config.contains("    langsiktige_fordringer: 0\n"), "{config}");

    let ns = les(rot, "2025/innsending/skattemelding_2025_999999999_naeringsspesifikasjon.xml");
    assert!(har_post(&ns, "1320", "186000"), "{ns}");
    assert!(har_post(&ns, "8030", "10000"), "{ns}");
    let under = les(rot, "2025/innsending/aarsregnskap_2025_999999999_underskjema.xml");
    assert!(under.contains(r#"<laanForetakSammeKonsern><aarets orid="6500">186000</aarets><fjoraarets orid="7093">0</fjoraarets></laanForetakSammeKonsern>"#), "{under}");
    assert!(under.contains(r#"<renteinntektSammeKonsern><aarets orid="149">10000</aarets><fjoraarets orid="7029">0</fjoraarets></renteinntektSammeKonsern>"#), "{under}");
    // Lånet er med i anleggsmidlene, og rentene i finansinntektene.
    assert!(under.contains(r#"<sumFinansielleAnleggsmidler><aarets orid="5267">236000</aarets>"#), "{under}");
    assert!(under.contains(r#"<sumFinansinntekter><aarets orid="153">10000</aarets>"#), "{under}");
    // Noten om fordringer som forfaller senere enn ett år (regnskapsloven § 7-40).
    assert!(under.contains(r#"<fordringerForfallerMerEnnEttAarEtterRegnskapsaaretsSlutt orid="39938">186000</fordringerForfallerMerEnnEttAarEtterRegnskapsaaretsSlutt>"#), "{under}");
    // Formuen: verdien av aksjene (50 000), banken (123 100) og lånet (186 000). Årets skatt er ikke gjeld.
    let sm = les(rot, "2025/innsending/skattemelding_2025_999999999_skattemelding.xml");
    assert!(sm.contains("359100"), "{sm}");
    // Rentene er skattepliktige fullt ut: 22 % av 10 000 - 900.
    let md = les(rot, "2025/regnskap.md");
    assert!(md.contains("| Betalbar skatt | 2 002 |") && md.contains("| Skattepliktig inntekt | 9 100 |"), "{md}");
}

/// Et lån til et tilknyttet selskap står på sin egen linje. Rentene står sammen med de andre
/// renteinntektene.
#[test]
fn et_laan_til_et_tilknyttet_selskap_staar_paa_sin_linje() {
    let t = foer_aaret("Fjordheim Teknologi AS", "30", "tilknyttet");
    let rot = t.path();
    let config = les(rot, "2025/config.yaml");
    assert!(config.contains("    laan_til_tilknyttet_selskap: 186000\n") && config.contains("  andre_finansinntekter: 10000\n"), "{config}");
    let ns = les(rot, "2025/innsending/skattemelding_2025_999999999_naeringsspesifikasjon.xml");
    assert!(har_post(&ns, "1340", "186000") && har_post(&ns, "8050", "10000"), "{ns}");
    let under = les(rot, "2025/innsending/aarsregnskap_2025_999999999_underskjema.xml");
    assert!(under.contains(r#"<laanTilknyttetSelskapFelleskontrollertVirksomhet><aarets orid="7098">186000</aarets><fjoraarets orid="7099">0</fjoraarets></laanTilknyttetSelskapFelleskontrollertVirksomhet>"#), "{under}");
    assert!(!under.contains("laanForetakSammeKonsern") && !under.contains("renteinntektSammeKonsern"), "{under}");
}

/// Et lån til et selskap uten eierpost står under andre langsiktige fordringer.
#[test]
fn et_laan_til_et_annet_selskap_staar_under_andre_langsiktige_fordringer() {
    let t = foer_aaret("Nabo Eiendom AS", "100", "andre");
    let rot = t.path();
    let config = les(rot, "2025/config.yaml");
    assert!(config.contains("    langsiktige_fordringer: 186000\n") && config.contains("  andre_finansinntekter: 10000\n"), "{config}");
    let ns = les(rot, "2025/innsending/skattemelding_2025_999999999_naeringsspesifikasjon.xml");
    assert!(har_post(&ns, "1390", "186000") && har_post(&ns, "8050", "10000"), "{ns}");
    let under = les(rot, "2025/innsending/aarsregnskap_2025_999999999_underskjema.xml");
    assert!(under.contains(r#"<beskrivelse orid="29025">Andre langsiktige fordringer</beskrivelse><aarets orid="203">186000</aarets>"#), "{under}");
    assert!(under.contains(r#"orid="39938">186000<"#), "{under}");
    let sm = les(rot, "2025/innsending/skattemelding_2025_999999999_skattemelding.xml");
    assert!(sm.contains("359100"), "{sm}");
}
