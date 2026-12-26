//! Funn fra andre runde med brukertester. Hver test er noe en tester fikk til.

use std::fs;
use std::path::Path;

use ekorn_core::kjerne::{self, Svarutfall};

mod felles;

const SELSKAP: &str = include_str!("../../../selskap.example.yaml");
const BANK: &str = include_str!("../../../bankeksport.example.csv");
const FNR: &str = "24847799354";

fn svar(rot: &Path, valg: &str, felt: &[(&str, &str)]) -> Svarutfall {
    let s = kjerne::veiviser_naa(rot, 2025).unwrap().neste.expect("et spørsmål venter");
    felles::forbi_sjekklista(rot, 2025, kjerne::veiviser_svar(rot, 2025, &s, valg, felt).unwrap())
}

fn ok(u: Svarutfall) {
    if let Svarutfall::Avvist(f) = u {
        panic!("avvist: {f}");
    }
}

fn avvist(u: Svarutfall) -> String {
    match u {
        Svarutfall::Avvist(f) => f,
        Svarutfall::Lagret(_) => panic!("skulle vært avvist"),
    }
}

fn mappe(selskap: &str, bank: &str) -> tempfile::TempDir {
    let t = tempfile::tempdir().unwrap();
    fs::create_dir(t.path().join("2025")).unwrap();
    fs::write(t.path().join("selskap.yaml"), selskap).unwrap();
    fs::write(t.path().join("2025/bankeksport.csv"), bank).unwrap();
    t
}

fn foert(selskap: &str) -> tempfile::TempDir {
    let t = mappe(selskap, BANK);
    let rot = t.path();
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

fn gyldig() -> String {
    SELSKAP.replace("01010112345", FNR)
}

#[test]
fn aarsregnskapet_fastsettes_paa_moetedatoen_ikke_dagen_filene_lages() {
    let t = foert(&gyldig());
    let rot = t.path();
    kjerne::skriv_protokoll(rot, 2025, "20.05.2026").unwrap();
    kjerne::skriv_config(rot, 2025, Some(5_000_000), None).unwrap();
    let k = kjerne::skriv_innsending(rot, 2025, None, None, "2026-12-18").unwrap();
    assert!(k.avvik.is_empty(), "{:?}", k.linjer);
    let hoved = fs::read_dir(rot.join("2025/innsending")).unwrap().flatten().find(|f| { let n = f.file_name().to_string_lossy().into_owned(); n.starts_with("aarsregnskap") && n.contains("hovedskjema") }).unwrap();
    let xml = fs::read_to_string(hoved.path()).unwrap();
    assert!(xml.contains(">2026-05-20</fastsettelsedato>"), "fastsettelsesdatoen skal være møtedatoen");
    // Uten protokoll sies det fra.
    fs::remove_file(rot.join("2025/protokoll.md")).unwrap();
    let k = kjerne::skriv_innsending(rot, 2025, None, None, "2026-12-18").unwrap();
    assert!(k.linjer.iter().any(|l| l.contains("fastsettelsesdatoen") && l.contains("ekorn protokoll 2025")), "{:?}", k.linjer);
}

#[test]
fn ugyldig_foedselsnummer_stopper_ved_config_ikke_foerst_ved_innsending() {
    let t = foert(SELSKAP);
    fs::write(t.path().join("selskap.yaml"), SELSKAP.replace(FNR, "24847799355")).unwrap();
    let e = kjerne::skriv_config(t.path(), 2025, Some(0), None).unwrap_err();
    assert!(e.contains("kontrollsifre") && e.contains("selskap.yaml"), "{e}");
    assert!(!e.contains("24847799355"), "fødselsnummeret skal ikke stå i feilmeldingen");
    assert!(!t.path().join("2025/config.yaml").exists());
}

#[test]
fn config_som_er_rettet_for_haand_eller_er_utdatert_stopper_innsendingen() {
    let t = foert(&gyldig());
    let rot = t.path();
    kjerne::skriv_config(rot, 2025, Some(5_000_000), None).unwrap();
    assert_eq!(kjerne::config_avvik(rot, 2025), None);
    let sti = rot.join("2025/config.yaml");
    let original = fs::read_to_string(&sti).unwrap();
    // Et tall rettet for hånd.
    fs::write(&sti, original.replace("67413", "69413")).unwrap();
    assert!(original.contains("67413"));
    let e = kjerne::skriv_innsending(rot, 2025, None, None, "2026-06-01").unwrap_err();
    assert!(e.contains("ekorn config 2025") && e.contains("Ingen filer er skrevet"), "{e}");
    assert!(kjerne::kontroller_aar(rot, 2025, "2026-06-01").unwrap().avvik.iter().any(|a| a.contains("config.yaml")));
    assert!(kjerne::foer_laas(rot, 2025, "2026-06-01").is_err());
    // Stamdata endret etter at fila ble laget.
    fs::write(&sti, &original).unwrap();
    fs::write(rot.join("selskap.yaml"), gyldig().replace("Kari Nordmann", "Kari Nordkvinne")).unwrap();
    assert!(kjerne::config_avvik(rot, 2025).is_some());
    kjerne::skriv_config(rot, 2025, Some(5_000_000), None).unwrap();
    assert_eq!(kjerne::config_avvik(rot, 2025), None);
}

#[test]
fn datoer_i_feil_aar_avvises() {
    let t = mappe(SELSKAP, BANK);
    let rot = t.path();
    ok(svar(rot, "ingen", &[]));
    ok(svar(rot, "tall", &[("andre_driftskostnader", "100")]));
    ok(svar(rot, "stemmer", &[]));
    ok(svar(rot, "laan_inn", &[]));
    let f = avvist(svar(rot, "vedtatt", &[("vedtaksdato", "1999-12-01"), ("slag", "ordinaert"), ("fjor_godkjent", "1999-12-01")]));
    assert!(f.contains("ikke er i 2025"), "{f}");
    ok(svar(rot, "vedtatt", &[("vedtaksdato", "1. juni 2025"), ("slag", "ordinaert"), ("fjor_godkjent", "1. juni 2025")]));
    ok(svar(rot, "nei", &[]));
    ok(svar(rot, "ja", &[]));
    ok(svar(rot, "langsiktig", &[]));
    ok(svar(rot, "oppgi", &[("belop", "67413")]));
    for dato in ["1999-03-05", "2027-01-10", "2024-12-31"] {
        let f = avvist(svar(rot, "legg_til", &[("leverandoer", "A AS"), ("fakturadato", dato), ("belop", "100")]));
        assert!(f.contains("Fakturadato"), "{dato}: {f}");
    }
    ok(svar(rot, "legg_til", &[("leverandoer", "A AS"), ("fakturadato", "2026-01-10"), ("belop", "100")]));
}

#[test]
fn ukjente_felt_og_negative_beloep_avvises_med_en_gang() {
    let t = mappe(SELSKAP, BANK);
    let rot = t.path();
    assert!(avvist(svar(rot, "ingen", &[("tull", "1")])).contains("tull"));
    ok(svar(rot, "ingen", &[]));
    let f = avvist(svar(rot, "tall", &[("andre_driftskostnader", "5000"), ("andre_driftkostnader", "99")]));
    assert!(f.contains("andre_driftkostnader") && f.contains("andre_driftskostnader"), "{f}");
    let s = kjerne::veiviser_naa(rot, 2025).unwrap().neste.unwrap();
    let felt = &s.valg.iter().find(|v| v.id == "tall").unwrap().felt[0];
    assert!(ekorn_core::veiviser::kontroller_felt(felt, "-100").unwrap_err().contains("negativt"));
}

#[test]
fn betaling_til_det_offentlige_foert_som_kostnad_flagges() {
    let t = mappe(SELSKAP, &(BANK.to_string() + "2025-08-20,Skatteetaten,-300\n"));
    let rot = t.path();
    ok(svar(rot, "ingen", &[]));
    ok(svar(rot, "tall", &[("andre_driftskostnader", "100")]));
    ok(svar(rot, "stemmer", &[]));
    ok(svar(rot, "laan_inn", &[]));
    ok(svar(rot, "vedtatt", &[("vedtaksdato", "2025-06-01"), ("slag", "ordinaert"), ("fjor_godkjent", "2025-06-01")]));
    let s = kjerne::veiviser_naa(rot, 2025).unwrap().neste.unwrap();
    assert!(s.hjelp.iter().any(|h| h.contains("det offentlige")), "{:?}", s.hjelp);
    ok(svar(rot, "kostnad", &[]));
    let vv = kjerne::veiviser_naa(rot, 2025).unwrap();
    let flagg = vv.ferdige.iter().filter_map(|f| f.flagg.clone()).find(|f| f.contains("fradrag")).expect("flagget");
    assert!(flagg.contains("fradrag") && flagg.contains("regnskapsfører"), "{flagg}");
    assert_eq!(vv.neste.as_ref().unwrap().id, "kontoer");
    ok(svar(rot, "nei", &[]));
    ok(svar(rot, "ja", &[]));
    ok(svar(rot, "langsiktig", &[]));
    let vv = kjerne::veiviser_naa(rot, 2025).unwrap();
    // Saldospørsmålet viser åpningssaldoen og hvor den kommer fra.
    assert!(vv.neste.unwrap().hjelp.iter().any(|h| h.contains("Åpningssaldoen 01.01.2025 er 45 000 kr") && h.contains("selskap.yaml")));
}

#[test]
fn eierpost_kjoept_foer_aaret_er_med_i_aapningsbalansen() {
    let selskap = SELSKAP.replace("    kostpris: 50000", "    kostpris: 50000\n    kjopt_aar: 2023");
    assert_ne!(selskap, SELSKAP);
    let t = mappe(&selskap, BANK);
    assert!(kjerne::veiviser_naa(t.path(), 2025).is_ok(), "{:?}", kjerne::veiviser_naa(t.path(), 2025).err());
    // Kjøpt i året: ikke med, og da går ikke eksempelbalansen opp.
    let t = mappe(&SELSKAP.replace("    kostpris: 50000", "    kostpris: 50000\n    kjopt_aar: 2025"), BANK);
    assert!(kjerne::veiviser_naa(t.path(), 2025).unwrap_err().contains("Åpningsbalansen går ikke opp"));
}

#[test]
fn tom_selskapsfil_stopper_foer_aaret_foeres_og_sier_alt_som_mangler() {
    let t = mappe("selskap:\n  navn: \"\"\n", BANK);
    let e = kjerne::veiviser_naa(t.path(), 2025).unwrap_err();
    assert!(e.contains("selskap.navn") && e.contains("org_nummer") && e.contains("aksjonaerer") && e.contains("ekorn start"), "{e}");
}

#[test]
fn start_lager_malen_og_roerer_ikke_det_som_finnes() {
    let t = tempfile::tempdir().unwrap();
    let k = kjerne::start(t.path()).unwrap();
    assert_eq!(k.filer.len(), 2);
    assert_eq!(fs::read_to_string(t.path().join("selskap.yaml")).unwrap(), SELSKAP);
    assert!(fs::read_to_string(t.path().join(".gitignore")).unwrap().contains("selskap.yaml"));
    fs::write(t.path().join("selskap.yaml"), "mitt").unwrap();
    assert!(kjerne::start(t.path()).unwrap().filer.is_empty());
    assert_eq!(fs::read_to_string(t.path().join("selskap.yaml")).unwrap(), "mitt");
}

#[test]
fn protokollen_dateres_ikke_fram_i_tid_og_haandrettinger_skrives_ikke_over() {
    let t = foert(&gyldig());
    let rot = t.path();
    assert!(kjerne::skriv_protokoll(rot, 2025, "01.07.2099").unwrap_err().contains("fram i tid"));
    assert!(kjerne::skriv_protokoll(rot, 2025, "1.6.26").is_err(), "tosifret årstall er ikke en dato");
    kjerne::skriv_protokoll(rot, 2025, "15. mai 2026").unwrap();
    // Feil dato rettes ved å kjøre på nytt, så lenge fila er urørt.
    let k = kjerne::skriv_protokoll(rot, 2025, "20.05.2026").unwrap();
    assert!(k.linjer[0].contains("erstatter"), "{:?}", k.linjer);
    let sti = rot.join("2025/protokoll.md");
    let rettet = fs::read_to_string(&sti).unwrap() + "\nTilføyd for hånd.\n";
    fs::write(&sti, &rettet).unwrap();
    let e = kjerne::skriv_protokoll(rot, 2025, "21.05.2026").unwrap_err();
    assert!(e.contains("rettet for hånd"), "{e}");
    assert_eq!(fs::read_to_string(&sti).unwrap(), rettet);
}

#[test]
fn bilag_feil_fil_kan_tas_ut_og_egne_filer_legges_aldri_ved() {
    let t = foert(&gyldig());
    let rot = t.path();
    let e = kjerne::legg_ved_bilag(rot, 2025, "1", &rot.join("selskap.yaml")).unwrap_err();
    assert!(e.contains("fødselsnummer"), "{e}");
    assert!(!rot.join("2025/bilag").exists() || fs::read_dir(rot.join("2025/bilag")).unwrap().next().is_none());
    fs::write(rot.join("a.pdf"), b"a").unwrap();
    kjerne::legg_ved_bilag(rot, 2025, "1", &rot.join("a.pdf")).unwrap();
    // Samme fil på et annet krav: lov, men det sies fra.
    let k = kjerne::legg_ved_bilag(rot, 2025, "2", &rot.join("a.pdf")).unwrap();
    assert!(k.linjer.iter().any(|l| l.contains("samme fil")), "{:?}", k.linjer);
    let navn = kjerne::bilag(rot, 2025).unwrap()[0].filer[0].clone();
    // Slettet kopi: teller ikke som lagt ved, og kan legges ved på nytt.
    fs::remove_file(rot.join("2025/bilag").join(&navn)).unwrap();
    assert!(kjerne::bilag(rot, 2025).unwrap()[0].filer.is_empty());
    kjerne::fjern_bilag(rot, 2025, &navn).unwrap();
    assert!(kjerne::bilag(rot, 2025).unwrap()[0].feil.is_none());
    let k = kjerne::legg_ved_bilag(rot, 2025, "1", &rot.join("a.pdf")).unwrap();
    assert!(k.linjer[0].contains("Lagt ved"), "{:?}", k.linjer);
    assert!(kjerne::fjern_bilag(rot, 2025, "finnes-ikke.pdf").is_err());
}

#[test]
fn bilagslista_vises_ogsaa_etter_at_aaret_er_laast() {
    let t = foert(&gyldig());
    let rot = t.path();
    let foer = kjerne::bilag(rot, 2025).unwrap().len();
    assert!(foer > 0);
    ekorn_core::laas::laas(rot, 2025, "2026-07-01").unwrap();
    assert_eq!(kjerne::bilag(rot, 2025).unwrap().len(), foer);
}

#[test]
fn laasen_sier_fra_om_filene_til_myndighetene_mangler() {
    let t = foert(&gyldig());
    let m = kjerne::foer_laas(t.path(), 2025, "2026-07-01").unwrap();
    assert!(m.iter().any(|l| l.contains("Filene til myndighetene er ikke laget")), "{m:?}");
    assert!(m.iter().any(|l| l.contains("eksempeldataene")), "{m:?}");
}

/// Svein la inn skatten for 2024 som gjeld, og fikk bare vite at balansen ikke gikk opp.
#[test]
fn aapningsbalanse_som_ikke_gaar_opp_sier_hvilket_felt_det_trolig_gjelder() {
    let selskap = SELSKAP.replacen("betalbar_skatt: 0 ", "betalbar_skatt: 1820 ", 1);
    assert_ne!(selskap, SELSKAP);
    let t = mappe(&selskap, BANK);
    let feil = kjerne::veiviser_naa(t.path(), 2025).unwrap_err();
    assert!(feil.contains("Åpningsbalansen går ikke opp") && feil.contains("1 820 kr"), "{feil}");
    assert!(feil.contains("betalbar_skatt") && feil.contains("annen_egenkapital"), "{feil}");
    // Uten et felt som passer, sier den hvilke sider tallene står på.
    let t = mappe(&SELSKAP.replacen("bankinnskudd: 45000", "bankinnskudd: 45123", 1), BANK);
    let feil = kjerne::veiviser_naa(t.path(), 2025).unwrap_err();
    assert!(feil.contains("123 kr") && feil.contains("årsregnskapet for 2024"), "{feil}");
}

/// Per (runde 11): regnskapsføreren foreslo et svar som stopper året. Kortet sa likevel
/// «Fortsett veiviseren», og veiviseren sa at året ikke kan føres. Nå sier kortet at
/// veiviseren stopper, og hva som må til.
#[test]
fn et_svar_som_stopper_aaret_etter_at_det_er_skrevet_sies_rett_ut() {
    let t = foert(&gyldig());
    let rot = t.path();
    let vv = kjerne::veiviser_naa(rot, 2025).unwrap();
    let id = vv.ferdige.iter().find(|f| f.utfall.contains("Lån") || f.utfall.contains("lån")).map(|f| f.id.clone()).expect("lånet fra eier");
    kjerne::veiviser_angre(rot, 2025, Some(&id)).unwrap();
    ok(svar(rot, "kapitalforhoyelse", &[]));
    assert!(kjerne::veiviser_naa(rot, 2025).unwrap().utenfor.is_some());
    let neste = kjerne::status(rot, 2025).neste.unwrap_or_default();
    assert!(!neste.contains("Fortsett veiviseren"), "{neste}");
    assert!(neste.contains("stopper ved svaret på «") && neste.contains("Ta tilbake") && neste.contains(&format!("--angre {id}")), "{neste}");
}
