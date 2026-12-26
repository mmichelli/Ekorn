//! Funn fra femte runde med brukertester: status, kontroll, frister, gjennomgang og protokoll.

use std::fs;
use std::path::Path;

use ekorn_core::kjerne::{self, Svarutfall};
use ekorn_core::{gjennomgang, logg, spor};

mod felles;

const SELSKAP: &str = include_str!("../../../selskap.example.yaml");
const BANK: &str = include_str!("../../../bankeksport.example.csv");

fn svar(rot: &Path, valg: &str, felt: &[(&str, &str)]) {
    let s = kjerne::veiviser_naa(rot, 2025).unwrap().neste.expect("et spørsmål venter");
    if let Svarutfall::Avvist(f) = felles::forbi_sjekklista(rot, 2025, kjerne::veiviser_svar(rot, 2025, &s, valg, felt).unwrap()) {
        panic!("avvist: {f}");
    }
}

fn mappe(selskap: &str) -> tempfile::TempDir {
    let t = tempfile::tempdir().unwrap();
    fs::create_dir(t.path().join("2025")).unwrap();
    fs::write(t.path().join("selskap.yaml"), selskap).unwrap();
    fs::write(t.path().join("2025/bankeksport.csv"), BANK).unwrap();
    t
}

fn foert_med(selskap: &str) -> tempfile::TempDir {
    let t = mappe(selskap);
    let rot = t.path();
    svar(rot, "ingen", &[]);
    svar(rot, "tall", &[("andre_driftskostnader", "100")]);
    svar(rot, "stemmer", &[]);
    svar(rot, "laan_inn", &[]);
    svar(rot, "vedtatt", &[("vedtaksdato", "2025-06-01"), ("slag", "ordinaert"), ("fjor_godkjent", "2025-06-01")]);
    svar(rot, "nei", &[]);
    svar(rot, "ja", &[]);
    svar(rot, "langsiktig", &[]);
    svar(rot, "oppgi", &[("belop", "67413")]);
    svar(rot, "ingen", &[]);
    svar(rot, "ingen", &[]);
    assert!(kjerne::veiviser_skriv(rot, 2025, false, "2026-02-01").unwrap().avvik.is_empty());
    t
}

fn foert() -> tempfile::TempDir {
    foert_med(SELSKAP)
}

/// Året helt fram til innsendingen: protokoll, tallgrunnlag og alle filene.
fn klart() -> tempfile::TempDir {
    let t = foert();
    let rot = t.path();
    kjerne::skriv_protokoll(rot, 2025, "20.05.2026").unwrap();
    kjerne::skriv_config(rot, 2025, Some(5_000_000), None).unwrap();
    let k = kjerne::skriv_innsending(rot, 2025, None, Some(1234567), "2026-12-18").unwrap();
    assert!(k.avvik.is_empty(), "{:?}", k.linjer);
    t
}

fn ferdig(s: &kjerne::Aar, navn: &str) -> bool {
    s.steg.iter().find(|s| s.navn == navn).unwrap_or_else(|| panic!("{navn}")).ferdig
}

/// 1. Navnet var byttet, men advarselen nevnte fortsatt «Eksempel Holding AS».
#[test]
fn eksempeldata_nevner_bare_det_som_faktisk_er_igjen() {
    let s = spor::Selskap::les(&SELSKAP.replace("Eksempel Holding AS", "Nordlys Holding AS")).unwrap();
    let m = kjerne::eksempeldata(&s).expect("org.nr. er fortsatt eksempelet");
    assert!(m.contains("123456789") && !m.contains("Eksempel Holding AS"), "{m}");
    let s = spor::Selskap::les(&SELSKAP.replace("123456789", "999999999")).unwrap();
    let m = kjerne::eksempeldata(&s).expect("navnet er fortsatt eksempelet");
    assert!(m.contains("Eksempel Holding AS") && !m.contains("123456789"), "{m}");
}

/// 2. Et org.nr. med feil kontrollsiffer ble godtatt.
#[test]
fn org_nummer_kontrolleres_med_modulus_11() {
    assert!(kjerne::orgnr_ok("999999999"));
    assert!(kjerne::orgnr_ok("923609016"));
    assert!(!kjerne::orgnr_ok("912345678"));
    assert!(!kjerne::orgnr_ok("12345678"));
    let t = mappe(&SELSKAP.replace("123456789", "912345678"));
    let Err(e) = kjerne::veiviser_naa(t.path(), 2025) else { panic!("kontrollsifferet stemmer ikke") };
    assert!(e.contains("912345678") && e.contains("kontrollsifferet"), "{e}");
    assert!(kjerne::status(t.path(), 2025).neste.is_some());
    // Eksempelet fra ekorn start kan fortsatt prøves, med en advarsel om eksempeldata.
    let t = mappe(SELSKAP);
    assert!(kjerne::veiviser_naa(t.path(), 2025).is_ok());
}

/// 3. «Klar til innsending» mens et påkrevd bilag manglet, og neste steg var å låse.
#[test]
fn aaret_er_ikke_klart_til_innsending_naar_et_paakrevd_bilag_mangler() {
    let t = klart();
    let rot = t.path();
    let s = kjerne::status(rot, 2025);
    assert!(!ferdig(&s, "Klar til innsending"));
    let neste = s.neste.unwrap();
    assert!(neste.contains("påkrevd") && neste.contains("ekorn bilag 2025"), "{neste}");
    for r in kjerne::bilag(rot, 2025).unwrap().iter().filter(|r| r.krav.paakrevd) {
        let fil = rot.join(format!("dok-{}.pdf", r.nr));
        fs::write(&fil, format!("%PDF-{}", r.nr)).unwrap();
        kjerne::legg_ved_bilag(rot, 2025, &r.nr.to_string(), &fil).unwrap();
    }
    let s = kjerne::status(rot, 2025);
    assert!(ferdig(&s, "Klar til innsending"));
    let neste = s.neste.unwrap();
    assert!(neste.starts_with("Send Aksjonærregisteroppgaven (ekorn send 2025 aksjonaerregister)") && neste.contains("Altinn") && !neste.contains("Wenche"), "{neste}");
}

/// 4. Etter et angret svar sto Protokoll og Klar til innsending fortsatt som ferdige.
#[test]
fn et_angret_svar_gjoer_stegene_etter_foert_uferdige_og_sier_det_rett_ut() {
    let t = klart();
    let rot = t.path();
    std::thread::sleep(std::time::Duration::from_millis(20));
    kjerne::veiviser_angre(rot, 2025, None).unwrap().expect("et svar er angret");
    let s = kjerne::status(rot, 2025);
    for navn in ["Kontrollert", "Protokoll", "Klar til innsending"] {
        assert!(!ferdig(&s, navn), "{navn}");
    }
    let neste = s.neste.unwrap();
    assert!(neste.contains("Svarene i veiviseren er endret etter at regnskapet ble skrevet") && neste.ends_with("(ekorn foer 2025)."), "{neste}");
    assert!(!neste.contains("for hånd"), "{neste}");
}

/// 5. «hendelser» og «modellen» sa ikke eieren noe.
#[test]
fn kontrollen_sier_at_posteringene_er_kontrollert() {
    let t = foert();
    let k = kjerne::kontroller_aar(t.path(), 2025, "2026-02-01").unwrap();
    assert!(k.linjer.iter().any(|l| l.starts_with("OK: Alle ") && l.contains("posteringene for 2025 er kontrollert")), "{:?}", k.linjer);
}

/// 7. «Start årsoppgjøret» sto blant lovfristene.
#[test]
fn starten_paa_aarsoppgjoeret_er_en_paaminnelse() {
    let f = kjerne::frister(chrono::NaiveDate::from_ymd_opt(2026, 12, 19).unwrap());
    assert!(f[0].navn.contains("påminnelse, ingen frist"), "{}", f[0].navn);
}

/// 9. Gjennomgangen: åpningsbalansen i første år, og loggen til regnskapsføreren.
#[test]
fn gjennomgangen_har_riktig_kilde_og_en_logg_for_regnskapsfoereren() {
    let t = foert();
    let rot = t.path();
    let ute = tempfile::tempdir().unwrap();
    let utenfor = ute.path().join("gjennomgang.md");
    fs::write(&utenfor, "# Gjennomgang ").unwrap();
    logg::foer(rot, "gjennomgang", Some(2025), &logg::Utfall::Ok, &[format!("Wrote {}", utenfor.display())], std::slice::from_ref(&utenfor)).unwrap();
    for _ in 0..3 {
        logg::foer(rot, "foer", Some(2025), &logg::Utfall::Feil("That date does not exist"), &["That date does not exist".into()], &[]).unwrap();
    }
    logg::foer(rot, "sjekk", Some(2025), &logg::Utfall::Ok, &["Checked".into()], &[rot.join("2025/spesifikasjoner.md")]).unwrap();
    let g = gjennomgang::bygg(rot, 2025, "2026-02-01").unwrap().tekst;
    assert!(g.contains("Hentet fra selskap.yaml (første år i Ekorn)"), "{g}");
    let logg = g.split("## Logg").nth(1).unwrap();
    assert!(logg.contains("sjekk 2025  OK") && logg.contains("fil: 2025/spesifikasjoner.md"), "{logg}");
    assert!(logg.contains("3 forsøk som ikke kunne kjøres, er ikke vist."), "{logg}");
    assert!(!logg.contains("That date") && !logg.contains("Wrote") && !logg.contains("Checked"), "{logg}");
    assert!(!logg.contains(&ute.path().display().to_string()) && logg.contains("gjennomgang.md (utenfor regnskapsmappa)"), "{logg}");
    // 10. Tallet er etter fradraget for driftskostnadene: etiketten sier hva det er før.
    assert!(g.contains("| Skattepliktig inntekt før fremført underskudd |") && !g.contains("Skattepliktig inntekt før fradrag"), "{g}");
    // 14. Nummeret i bilagslista er merket, så det ikke blandes med bankeksportens nummer.
    assert!(g.contains("| Nr. i ekorn bilag | Gjelder |") && g.contains("| Dokumentasjon |"), "{g}");
}

/// 11. En generalforsamling etter 30.06 godtas, med en merknad.
#[test]
fn en_sen_generalforsamling_gir_en_merknad_men_stopper_ikke() {
    let t = foert();
    let rot = t.path();
    let k = kjerne::skriv_protokoll(rot, 2025, "15.09.2026").unwrap();
    let merk = k.linjer.iter().find(|l| l.contains("30.06.2026")).unwrap_or_else(|| panic!("{:?}", k.linjer));
    assert!(merk.contains("15.09.2026") && merk.contains("regnskapsføreren") && merk.contains("§ 5-5"), "{merk}");
    let g = gjennomgang::bygg(rot, 2025, "2026-12-01").unwrap().tekst;
    assert!(g.contains("ble holdt 15.09.2026, etter fristen 30.06.2026"), "{g}");
    let k = kjerne::skriv_protokoll(rot, 2025, "20.05.2026").unwrap();
    assert!(!k.linjer.iter().any(|l| l.contains("30.06.2026")), "{:?}", k.linjer);
}

/// 12. Protokollen skriver datoene slik appen spør etter dem.
#[test]
fn protokollen_har_datoer_som_dd_mm_aaaa() {
    let t = foert();
    let rot = t.path();
    kjerne::skriv_protokoll(rot, 2025, "20.05.2026").unwrap();
    let p = fs::read_to_string(rot.join("2025/protokoll.md")).unwrap();
    assert!(p.contains("**Dato for generalforsamling:** 20.05.2026") && p.contains("vedtatt 01.06.2025"), "{p}");
    assert!(!p.contains("2026-05-20") && !p.contains("2025-06-01"), "{p}");
    // Møtedatoen leses fortsatt, og protokollen regnes som urørt.
    assert_eq!(ekorn_core::dokumenter::moetedato_i(&p).as_deref(), Some("2026-05-20"));
    assert!(kjerne::protokoll_avvik(rot, 2025).is_none());
}

/// 13. Et år før selskapet ble stiftet ble godtatt.
#[test]
fn et_aar_foer_stiftelsen_avvises() {
    let t = mappe(SELSKAP);
    let rot = t.path();
    fs::create_dir(rot.join("2020")).unwrap();
    fs::write(rot.join("2020/bankeksport.csv"), "dato,beskrivelse,belop\n2020-01-15,Gebyr,-50\n").unwrap();
    let Err(e) = kjerne::veiviser_naa(rot, 2020) else { panic!("stiftet 2022") };
    assert!(e.contains("stiftet i 2022") && e.contains("2020"), "{e}");
    assert!(kjerne::status(rot, 2020).neste.unwrap().contains("stiftet i 2022"));
    assert!(kjerne::bilag(rot, 2020).unwrap().is_empty());
    let fil = rot.join("bank.csv");
    fs::write(&fil, "dato,beskrivelse,belop\n2021-01-15,Gebyr,-50\n").unwrap();
    assert!(kjerne::veiviser_hent_bankfil(rot, 2021, &fil).unwrap_err().contains("stiftet i 2022"));
    assert!(!rot.join("2021").exists());
    // Stiftelsesåret selv kan føres.
    assert!(kjerne::foer_stiftelse(rot, 2022).is_none());
}

// --- Sjette runde: frister som har gått ut, og neste steg når året er klart ---------------

fn dato(s: &str) -> chrono::NaiveDate {
    chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
}

/// Per og Tom: et år uten mappe hadde frister som hadde gått ut, og ingenting sa det.
#[test]
fn et_aar_uten_mappe_med_frister_som_har_gaatt_ut_vises() {
    let t = tempfile::tempdir().unwrap();
    fs::write(t.path().join("selskap.yaml"), SELSKAP).unwrap();
    let f = kjerne::forfalte(t.path(), dato("2026-12-19"));
    assert_eq!(f.len(), 1);
    assert_eq!(f[0].aar, 2025);
    assert!(!f[0].paabegynt);
    assert_eq!(f[0].frister.len(), 4);
    assert_eq!(f[0].frister[0].2, 320);  // 31.01.2026 er en lørdag: fristen var 02.02.2026.
    let linjer = kjerne::forfalt_linjer(&f[0]).join("\n");
    assert!(linjer.contains("Fristene for 2025 har gått ut") && linjer.contains("for 320 dager siden") && linjer.contains("ekorn foer 2025"), "{linjer}");
    assert!(!linjer.contains("ekorn laas"), "en lås skal ikke foreslås før noe er sendt: {linjer}");
}

/// Bare fristene som har gått ut, og bare for år som ikke er låst og der selskapet fantes.
#[test]
fn bare_fristene_som_har_gaatt_ut_vises() {
    let t = mappe(SELSKAP);
    let f = kjerne::forfalte(t.path(), dato("2026-03-01"));
    assert_eq!(f.len(), 1);
    assert!(f[0].paabegynt);
    assert_eq!(f[0].frister.len(), 1, "bare aksjonærregisteroppgaven er forfalt 1. mars");
    let linjer = kjerne::forfalt_linjer(&f[0]).join("\n");
    assert!(linjer.contains("1 frist for 2025 har gått ut") && linjer.contains("02.02.2026"), "{linjer}");
    assert!(kjerne::forfalte(t.path(), dato("2026-01-15")).is_empty());
    // Stiftet i 2026: ingenting for 2025.
    let ny = tempfile::tempdir().unwrap();
    fs::write(ny.path().join("selskap.yaml"), SELSKAP.replace("stiftelsesaar: 2022", "stiftelsesaar: 2026")).unwrap();
    assert!(kjerne::forfalte(ny.path(), dato("2026-12-19")).is_empty());
    // Ført fra 2026 i Ekorn: 2025 ble gjort et annet sted.
    let senere = tempfile::tempdir().unwrap();
    fs::write(senere.path().join("selskap.yaml"), SELSKAP).unwrap();
    fs::create_dir(senere.path().join("2026")).unwrap();
    assert!(kjerne::forfalte(senere.path(), dato("2026-12-19")).is_empty());
    // En mappe uten selskap.yaml er ikke en regnskapsmappe.
    assert!(kjerne::forfalte(tempfile::tempdir().unwrap().path(), dato("2026-12-19")).is_empty());
}

/// Gjennomgangen sier fra når eierandelen et utbytte er ført med, ikke finnes i selskap.yaml.
#[test]
fn gjennomgangen_kontrollerer_eierandelen_utbyttet_er_ført_med() {
    use ekorn_core::spor;
    let md = include_str!("../../../tests/fixtures/regnskap/regnskap.2025.md");
    let riktig = spor::Selskap::les(SELSKAP).unwrap();
    let s = spor::sjekk(md, Some(&riktig)).unwrap();
    assert!(gjennomgang::eierandelfunn(&s, Some(&riktig)).is_empty());
    // Står det 15 % i selskap.yaml, stemmer ikke 25 % i regnskapet.
    let feil = spor::Selskap::les(&SELSKAP.replace("eierandel_prosent: 25", "eierandel_prosent: 15")).unwrap();
    let f = gjennomgang::eierandelfunn(&s, Some(&feil));
    assert!(f.len() == 1 && f[0].contains("25 %") && f[0].contains("15 %") && f[0].contains("Fjordheim Teknologi AS"), "{f:?}");
    // Ingen eierpost har navnet: en eierpost med samme eierandel godtas, ellers er det et funn.
    let annen = SELSKAP.replace("Fjordheim Teknologi AS", "Et annet selskap AS");
    assert!(gjennomgang::eierandelfunn(&s, Some(&spor::Selskap::les(&annen).unwrap())).is_empty());
    let ingen = spor::Selskap::les(&annen.replace("eierandel_prosent: 25", "eierandel_prosent: 15")).unwrap();
    let f = gjennomgang::eierandelfunn(&s, Some(&ingen));
    assert!(f.len() == 1 && f[0].contains("selskap.yaml") && f[0].contains("25 %"), "{f:?}");
    // Uten selskap.yaml kan det ikke kontrolleres, og det sies.
    assert!(gjennomgang::eierandelfunn(&s, None)[0].contains("selskap.yaml"));
}

/// Skatten er 22 % av skattepliktig inntekt rundet ned til hele kroner (skattebetalingsforskriften
/// § 10-4-4: 288 kr gir 63,36, ført som 63). Kontrollen regner den selv, så et tall for hånd
/// etter en annen regel er et avvik.
#[test]
fn kontrollen_regner_skatten_selv_og_godtar_ikke_en_annen_avrunding() {
    use ekorn_core::spor;
    let md = include_str!("../../../tests/fixtures/regnskap/regnskap.2025.md");
    let sel = spor::Selskap::les(SELSKAP).unwrap();
    let s = spor::sjekk(md, Some(&sel)).unwrap();
    assert!(s.avvik.is_empty(), "{:?}", s.avvik);
    assert_eq!(s.beregnet.iter().find(|(k, _)| *k == "skattekostnad").unwrap().1, 6300);
    let vanlig = md.replace("| Skattekostnad | 63 | 0 |", "| Skattekostnad | 64 | 0 |").replace("| Betalbar skatt | 63 | 0 |", "| Betalbar skatt | 64 | 0 |");
    assert_ne!(vanlig, md);
    let s = spor::sjekk(&vanlig, Some(&sel)).unwrap();
    assert!(s.avvik.iter().any(|a| a.contains("Skattekostnad") || a.contains("skattekostnad")), "{:?}", s.avvik);
}
