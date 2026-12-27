//! Funn fra tredje runde med brukertester.

use std::fs;
use std::path::Path;

use ekorn_core::kjerne::{self, Svarutfall};

mod felles;

const SELSKAP: &str = include_str!("../../../selskap.example.yaml");
const BANK: &str = include_str!("../../../bankeksport.example.csv");

fn svar(rot: &Path, valg: &str, felt: &[(&str, &str)]) -> Svarutfall {
    let s = kjerne::veiviser_naa(rot, 2025).unwrap().neste.expect("et spørsmål venter");
    felles::forbi_sjekklista(rot, 2025, kjerne::veiviser_svar(rot, 2025, &s, valg, felt).unwrap())
}

fn ok(u: Svarutfall) {
    if let Svarutfall::Avvist(f) = u {
        panic!("avvist: {f}");
    }
}

fn mappe(bank: &str) -> tempfile::TempDir {
    let t = tempfile::tempdir().unwrap();
    fs::create_dir(t.path().join("2025")).unwrap();
    fs::write(t.path().join("selskap.yaml"), SELSKAP).unwrap();
    fs::write(t.path().join("2025/bankeksport.csv"), bank).unwrap();
    t
}

/// Testeren: «Forsinkelsesgebyr Regnskapsregisteret 300» ble ført som bankgebyr uten
/// spørsmål og uten merke, fordi teksten inneholder «gebyr».
#[test]
fn gebyr_til_det_offentlige_er_ikke_et_bankgebyr() {
    let t = mappe(&(BANK.to_string() + "2025-08-20,Forsinkelsesgebyr Regnskapsregisteret,-300\n"));
    let rot = t.path();
    ok(svar(rot, "ingen", &[]));
    ok(svar(rot, "tall", &[("andre_driftskostnader", "100")]));
    ok(svar(rot, "stemmer", &[]));
    ok(svar(rot, "laan_inn", &[]));
    ok(svar(rot, "vedtatt", &[("vedtaksdato", "2025-06-01"), ("slag", "ordinaert"), ("fjor_godkjent", "2025-06-01")]));
    let s = kjerne::veiviser_naa(rot, 2025).unwrap().neste.unwrap();
    assert!(s.tittel.contains("Forsinkelsesgebyr") || s.id.starts_with("linje"), "spørsmålet skal gjelde gebyret: {} {}", s.id, s.tittel);
    assert!(s.hjelp.iter().any(|h| h.contains("det offentlige")), "{:?}", s.hjelp);
    ok(svar(rot, "kostnad", &[]));
    let vv = kjerne::veiviser_naa(rot, 2025).unwrap();
    assert!(vv.ferdige.iter().any(|f| f.flagg.as_deref().is_some_and(|x| x.contains("fradrag"))));
    // Det vanlige bankgebyret føres fortsatt uten spørsmål.
    assert!(vv.ferdige.iter().any(|f| f.grunn.contains("Gebyr fra banken")));
}

const FNR: &str = "24847799354";

fn gyldig() -> String {
    SELSKAP.replace("01010112345", FNR)
}

fn foert(selskap: &str) -> tempfile::TempDir {
    let t = mappe(BANK);
    let rot = t.path();
    fs::write(rot.join("selskap.yaml"), selskap).unwrap();
    ok(svar(rot, "ingen", &[]));
    ok(svar(rot, "tall", &[("andre_driftskostnader", "100")]));
    ok(svar(rot, "stemmer", &[]));
    ok(svar(rot, "laan_inn", &[]));
    ok(svar(rot, "vedtatt", &[("vedtaksdato", "2025-06-01"), ("slag", "ordinaert"), ("fjor_godkjent", "2025-06-01")]));
    ok(svar(rot, "nei", &[]));
    ok(svar(rot, "ja", &[]));
    ok(svar(rot, "langsiktig", &[]));
    ok(svar(rot, "oppgi", &[("belop", "67413")]));
    ok(svar(rot, "ingen", &[]));
    ok(svar(rot, "ingen", &[]));
    assert!(kjerne::veiviser_skriv(rot, 2025, false, "2026-02-01").unwrap().avvik.is_empty());
    t
}

/// Testeren rettet selskap.yaml etter at protokollen og filene var laget. Status viste
/// fortsatt ✓, kontrollen sa OK, og låsen tok med den gamle protokollen.
#[test]
fn protokoll_og_filer_laget_foer_selskapet_ble_rettet_er_utdaterte() {
    let t = foert(&gyldig());
    let rot = t.path();
    kjerne::skriv_protokoll(rot, 2025, "20.05.2026").unwrap();
    kjerne::skriv_config(rot, 2025, Some(5_000_000), None).unwrap();
    kjerne::skriv_innsending(rot, 2025, None, None, "2026-12-18").unwrap();
    assert!(kjerne::kontroller_aar(rot, 2025, "2026-12-18").unwrap().avvik.is_empty());
    assert!(kjerne::status(rot, 2025).neste.unwrap().contains("påkrevde bilag mangler"));

    fs::write(rot.join("selskap.yaml"), gyldig().replace("styreleder: \"Kari Nordmann\"", "styreleder: \"Nora Nordlys\"")).unwrap();
    let avvik = kjerne::kontroller_aar(rot, 2025, "2026-12-18").unwrap().avvik;
    assert!(avvik.iter().any(|a| a.contains("protokoll.md") && a.contains("ekorn protokoll 2025")), "{avvik:?}");
    assert!(kjerne::status(rot, 2025).neste.unwrap().contains("protokoll"));
    assert!(kjerne::foer_laas(rot, 2025, "2026-12-18").is_err());

    // En urørt protokoll lages på nytt uten at fila må slettes.
    let k = kjerne::skriv_protokoll(rot, 2025, "20.05.2026").unwrap();
    assert!(k.linjer[0].contains("erstatter"), "{:?}", k.linjer);
    assert!(fs::read_to_string(rot.join("2025/protokoll.md")).unwrap().contains("Nora Nordlys"));
    kjerne::skriv_config(rot, 2025, Some(5_000_000), None).unwrap();
    // Filene til myndighetene er laget fra den gamle configen.
    let avvik = kjerne::kontroller_aar(rot, 2025, "2026-12-18").unwrap().avvik;
    assert!(avvik.iter().any(|a| a.contains("innsending") && a.contains("ekorn innsending 2025")), "{avvik:?}");
    assert!(kjerne::status(rot, 2025).neste.unwrap().contains("ekorn innsending 2025"));
    kjerne::skriv_innsending(rot, 2025, None, None, "2026-12-18").unwrap();
    let k = kjerne::kontroller_aar(rot, 2025, "2026-12-18").unwrap();
    assert!(k.avvik.is_empty(), "{:?}", k.avvik);
    // Ny møtedato i protokollen gjør også filene utdaterte (fastsettelsesdatoen).
    kjerne::skriv_protokoll(rot, 2025, "21.05.2026").unwrap();
    assert!(kjerne::kontroller_aar(rot, 2025, "2026-12-18").unwrap().avvik.iter().any(|a| a.contains("innsending")));
}

/// En protokoll eieren har rettet for hånd skal verken skrives over eller meldes som avvik.
#[test]
fn haandrettet_protokoll_er_eierens_og_gir_ikke_avvik() {
    let t = foert(&gyldig());
    let rot = t.path();
    kjerne::skriv_protokoll(rot, 2025, "20.05.2026").unwrap();
    let sti = rot.join("2025/protokoll.md");
    let rettet = fs::read_to_string(&sti).unwrap().replace("Kari Nordmann", "Kari N. Nordmann");
    fs::write(&sti, &rettet).unwrap();
    assert!(kjerne::kontroller_aar(rot, 2025, "2026-12-18").unwrap().avvik.is_empty());
    assert!(kjerne::skriv_protokoll(rot, 2025, "21.05.2026").unwrap_err().contains("rettet for hånd"));
    assert_eq!(fs::read_to_string(&sti).unwrap(), rettet);
}

/// Gyldige kontrollsifre og en måned fra 01 til 12, men født i 1860: ingen levende person har det.
const IKKE_TESTNUMMER: &str = "01016050012";

/// Testeren byttet navn og org.nr., men lot styreleder, aksjonær og adresse stå som i malen.
#[test]
fn rester_av_malen_i_selskapsfila_nevnes_felt_for_felt() {
    let s = gyldig().replace("Eksempel Holding AS", "Nordlys Holding AS").replace("123456789", "923456781");
    let merk = kjerne::eksempeldata(&ekorn_core::spor::Selskap::les(&s).unwrap()).expect("merknad");
    for felt in ["forretningsadresse", "aksjonaerer", "daglig_leder"] {
        assert!(merk.contains(felt), "{felt}: {merk}");
    }
    let rett = s.replace("Kari Nordmann", "Nora Nordlys").replace("Eksempelgata 1", "Storgata 5").replace("kari@example.no", "nora@nordlys.no").replace("24847799354", IKKE_TESTNUMMER).replace("Fjordheim Teknologi AS", "Fjordheim Drift AS");
    assert!(kjerne::eksempeldata(&ekorn_core::spor::Selskap::les(&rett).unwrap()).is_none());
}

/// Ugyldig fødselsnummer og aksjer som ikke summerer til aksjekapitalen ble først oppdaget
/// etter hele veiviseren, eller aldri.
#[test]
fn foedselsnummer_og_aksjer_kontrolleres_foer_aaret_foeres() {
    let t = mappe(BANK);
    let rot = t.path();
    fs::write(rot.join("selskap.yaml"), gyldig().replace(FNR, "24847799355")).unwrap();
    let e = kjerne::veiviser_naa(rot, 2025).expect_err("kontrollsifferet stemmer ikke");
    assert!(e.contains("fødselsnummer") && !e.contains("24847799355"), "{e}");
    fs::write(rot.join("selskap.yaml"), gyldig().replace("antall_aksjer: 1000", "antall_aksjer: 30")).unwrap();
    let e = kjerne::veiviser_naa(rot, 2025).expect_err("30 x 30 er ikke 30 000");
    assert!(e.contains("aksjekapital") && e.contains("900"), "{e}");
    fs::write(rot.join("selskap.yaml"), gyldig()).unwrap();
    assert!(kjerne::veiviser_naa(rot, 2025).is_ok());
}

#[test]
fn bilag_tas_ut_med_navnet_eieren_la_ved() {
    let t = foert(&gyldig());
    let rot = t.path();
    fs::write(rot.join("faktura.pdf"), b"a").unwrap();
    kjerne::legg_ved_bilag(rot, 2025, "1", &rot.join("faktura.pdf")).unwrap();
    kjerne::fjern_bilag(rot, 2025, "faktura.pdf").unwrap();
    assert!(kjerne::bilag(rot, 2025).unwrap()[0].filer.is_empty());
}

#[test]
fn beloep_med_rar_tusengruppering_avvises() {
    use ekorn_core::regnskap::til_ore;
    assert_eq!(til_ore("50 000"), Some(5_000_000));
    assert_eq!(til_ore("1 250,50"), Some(125_050));
    assert_eq!(til_ore("50 0000"), None);
    assert_eq!(til_ore("5 00"), None);
    assert_eq!(til_ore("**12 500 kr**"), Some(1_250_000));
}

/// «Utbytte til aksjonaer» besvart som nedbetaling av lån ga ingen merknad.
#[test]
fn svar_som_strider_mot_bankteksten_merkes() {
    let t = mappe(BANK);
    let rot = t.path();
    fs::write(rot.join("selskap.yaml"), gyldig()).unwrap();
    ok(svar(rot, "ingen", &[]));
    ok(svar(rot, "tall", &[("andre_driftskostnader", "100")]));
    ok(svar(rot, "stemmer", &[]));
    ok(svar(rot, "laan_inn", &[]));
    ok(svar(rot, "nedbetaling", &[]));
    let vv = kjerne::veiviser_naa(rot, 2025).unwrap();
    assert!(vv.ferdige.iter().any(|f| f.flagg.as_deref().is_some_and(|x| x.contains("utbytte") && x.contains("nedbetaling"))), "{:?}", vv.ferdige.iter().map(|f| &f.flagg).collect::<Vec<_>>());
}

#[test]
fn gjennomgangen_skriver_ikke_over_andre_filer() {
    let t = foert(&gyldig());
    let rot = t.path();
    for offer in ["selskap.yaml", "2025/regnskap.md", "2025/svar.yaml"] {
        let foer = fs::read_to_string(rot.join(offer)).unwrap();
        let e = kjerne::skriv_gjennomgang(rot, 2025, &rot.join(offer), "2026-12-18").err().expect("skal nektes");
        assert!(e.contains("finnes fra før"), "{e}");
        assert_eq!(fs::read_to_string(rot.join(offer)).unwrap(), foer);
    }
    // En ny fil, og en tidligere gjennomgang, skrives.
    kjerne::skriv_gjennomgang(rot, 2025, &rot.join("til-regnskapsforer.md"), "2026-12-18").unwrap();
    kjerne::skriv_gjennomgang(rot, 2025, &rot.join("til-regnskapsforer.md"), "2026-12-18").unwrap();
}

#[test]
fn slettet_fil_i_et_laast_aar_er_et_avvik_utenfor_git() {
    let t = foert(&gyldig());
    let rot = t.path();
    ekorn_core::laas::laas(rot, 2025, "2026-12-18").unwrap();
    assert!(ekorn_core::laas::kontroller(rot, false).0.is_empty());
    fs::remove_file(rot.join("2025/regnskap.md")).unwrap();
    let (funn, _) = ekorn_core::laas::kontroller(rot, false);
    assert!(funn.iter().any(|f| f.contains("regnskap.md") && f.contains("slettet")), "{funn:?}");
}

#[test]
fn vedtaksdato_til_config_kan_ikke_motsi_svaret_i_veiviseren() {
    let t = foert(&gyldig());
    let rot = t.path();
    let e = kjerne::skriv_config(rot, 2025, Some(0), Some("2025-07-01")).unwrap_err();
    assert!(e.contains("01.06.2025") && e.contains("veiviseren"), "{e}");
    kjerne::skriv_config(rot, 2025, Some(0), Some("01.06.2025")).unwrap();
}

/// Datoen for utbyttevedtaket rettes i veiviseren etter at tallgrunnlaget er laget. Da er
/// config.yaml utdatert: aksjonærregisteroppgaven ville ellers fått den gamle datoen.
#[test]
fn rettet_vedtaksdato_gjoer_tallgrunnlaget_utdatert() {
    let t = foert(&gyldig());
    let rot = t.path();
    kjerne::skriv_config(rot, 2025, Some(0), None).unwrap();
    assert_eq!(kjerne::config_avvik(rot, 2025), None);
    let sti = rot.join("2025/svar.yaml");
    let svar = fs::read_to_string(&sti).unwrap();
    assert!(svar.contains("2025-06-01"), "{svar}");
    fs::write(&sti, svar.replace("2025-06-01", "2025-06-10")).unwrap();
    kjerne::veiviser_skriv(rot, 2025, false, "2026-12-18").unwrap();
    let grunn = kjerne::config_avvik(rot, 2025).expect("datoen i config.yaml er den gamle");
    assert!(grunn.contains("ekorn config 2025"), "{grunn}");
    kjerne::skriv_config(rot, 2025, Some(0), None).unwrap();
    assert_eq!(kjerne::config_avvik(rot, 2025), None);
}

#[test]
fn innsending_lages_ikke_naar_regnskapet_er_ute_av_takt_eller_moetedatoen_er_umulig() {
    let t = foert(&gyldig());
    let rot = t.path();
    kjerne::skriv_protokoll(rot, 2025, "20.05.2026").unwrap();
    kjerne::skriv_config(rot, 2025, Some(0), None).unwrap();
    let sti = rot.join("2025/protokoll.md");
    let p = fs::read_to_string(&sti).unwrap();
    fs::write(&sti, p.replace("20.05.2026", "01.01.2031")).unwrap();
    let e = kjerne::skriv_innsending(rot, 2025, None, None, "2026-12-18").unwrap_err();
    assert!(e.contains("fram i tid"), "{e}");
    fs::write(&sti, p.replace("20.05.2026", "01.01.1999")).unwrap();
    assert!(kjerne::skriv_innsending(rot, 2025, None, None, "2026-12-18").unwrap_err().contains("etter at året er slutt"));
    fs::write(&sti, &p).unwrap();
    // Et svar tas tilbake: regnskapet følger ikke lenger av grunnlaget.
    let svar = fs::read_to_string(rot.join("2025/svar.yaml")).unwrap();
    fs::write(rot.join("2025/svar.yaml"), svar.replace("67413", "67000")).unwrap();
    assert!(kjerne::skriv_innsending(rot, 2025, None, None, "2026-12-18").is_err());
    assert!(!rot.join("2025/innsending").exists());
}

#[test]
fn negativt_beloep_i_inn_kolonnen_gjettes_ikke_paa() {
    let csv = "Dato;Tekst;Inn på konto;Ut fra konto\n01.03.2025;Renter;-10,00;\n";
    let e = ekorn_core::veiviser::les_bankeksport(csv, 2025).unwrap_err();
    assert!(e.contains("negativt") && e.contains("inn"), "{e}");
}

#[test]
fn fil_med_foedselsnummer_i_innholdet_legges_ikke_ved() {
    let t = foert(&gyldig());
    let rot = t.path();
    fs::copy(rot.join("selskap.yaml"), rot.join("kopi.txt")).unwrap();
    let e = kjerne::legg_ved_bilag(rot, 2025, "1", &rot.join("kopi.txt")).unwrap_err();
    assert!(e.contains("fødselsnummer") && !e.contains(FNR), "{e}");
    // Lagt ved, slettet og lagt ved på nytt gir én oppføring, ikke to.
    fs::write(rot.join("a.pdf"), b"a").unwrap();
    kjerne::legg_ved_bilag(rot, 2025, "1", &rot.join("a.pdf")).unwrap();
    let navn = kjerne::bilag(rot, 2025).unwrap()[0].filer[0].clone();
    fs::remove_file(rot.join("2025/bilag").join(&navn)).unwrap();
    kjerne::legg_ved_bilag(rot, 2025, "1", &rot.join("a.pdf")).unwrap();
    assert_eq!(kjerne::bilag(rot, 2025).unwrap()[0].filer.len(), 1);
}

#[test]
fn beloep_som_ikke_faar_plass_i_regnskapet_avvises() {
    // Ett beløp med for mange sifre er ikke et beløp, og summen av mange store går aldri rundt.
    let e = ekorn_core::veiviser::les_bankeksport("dato,beskrivelse,belop\n2025-01-02,x,92233720368547758\n", 2025).unwrap_err();
    assert!(e.contains("ikke et gyldig beløp"), "{e}");
    let mange = "dato,beskrivelse,belop\n".to_string() + &"2025-01-02,x,9999999999999\n".repeat(2);
    let e = ekorn_core::veiviser::les_bankeksport(&mange, 2025).unwrap_err();
    assert!(e.contains("13 sifre"), "{e}");
    assert!(ekorn_core::veiviser::les_bankeksport("dato,beskrivelse,belop\n2025-01-02,x,9999999999999\n", 2025).is_ok());
}
