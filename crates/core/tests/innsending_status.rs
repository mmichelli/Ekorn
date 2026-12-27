//! Hva som teller som sendt, hva som må sies før et år låses, og aksjonærregisteroppgaven som
//! har frist før generalforsamlingen. Ingen test går ut på nettet.

use std::fs;
use std::path::Path;

use chrono::NaiveDate;
use ekorn_core::kjerne::{self, Sendes, Svarutfall};
use ekorn_core::sending::{tilstand, tilstand::Sendestatus, Miljo};
use ekorn_core::vindu;

mod felles;

const SELSKAP: &str = include_str!("../../../selskap.example.yaml");
const BANK: &str = include_str!("../../../bankeksport.example.csv");
const ALLE: [Sendes; 3] = [Sendes::Aksjonaerregister, Sendes::Skattemelding, Sendes::Aarsregnskap];

fn svar(rot: &Path, valg: &str, felt: &[(&str, &str)]) {
    let s = kjerne::veiviser_naa(rot, 2025).unwrap().neste.expect("et spørsmål venter");
    if let Svarutfall::Avvist(f) = felles::forbi_sjekklista(rot, 2025, kjerne::veiviser_svar(rot, 2025, &s, valg, felt).unwrap()) {
        panic!("avvist: {f}");
    }
}

/// Et år som er ført, uten protokoll og tallgrunnlag.
fn foert_aar() -> tempfile::TempDir {
    let t = tempfile::tempdir().unwrap();
    let rot = t.path();
    fs::create_dir(rot.join("2025")).unwrap();
    fs::write(rot.join("selskap.yaml"), SELSKAP).unwrap();
    fs::write(rot.join("2025/bankeksport.csv"), BANK).unwrap();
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

fn klart_aar() -> tempfile::TempDir {
    let t = foert_aar();
    let rot = t.path();
    kjerne::skriv_protokoll(rot, 2025, "20.05.2026").unwrap();
    kjerne::skriv_config(rot, 2025, Some(5_000_000), None).unwrap();
    kjerne::skriv_innsending(rot, 2025, None, None, "2026-12-18").unwrap();
    t
}

/// Kvitteringen Ekorn skriver når et dokument er sendt.
fn kvittering(rot: &Path, hva: Sendes, miljo: Miljo) {
    let aar = rot.join("2025");
    let g: serde_json::Map<String, serde_json::Value> = tilstand::grunnlag(&aar, hva.navn()).into_iter().map(|(k, v)| (k, v.into())).collect();
    let k = serde_json::json!({"hva": hva.navn(), "aar": 2025, "miljo": miljo.navn(), "tid": "2026-12-18 10:00:00 UTC", "svar": ["ok"], "filer": {}, "grunnlag": g});
    fs::write(tilstand::kvittering_fil(&aar.join("innsending"), hva.navn()), k.to_string()).unwrap();
}

fn bilag(rot: &Path) {
    for r in kjerne::bilag(rot, 2025).unwrap().iter().filter(|r| r.krav.paakrevd && r.filer.is_empty()) {
        let fil = rot.join(format!("bilag_{}.pdf", r.nr));
        fs::write(&fil, format!("%PDF-1.4 syntetisk bilag {}", r.nr)).unwrap();
        kjerne::legg_ved_bilag(rot, 2025, &r.nr.to_string(), &fil).unwrap();
    }
}

#[test]
fn en_proeve_mot_testmiljoeet_teller_ikke_som_sendt() {
    let t = klart_aar();
    let rot = t.path();
    for hva in ALLE {
        kvittering(rot, hva, Miljo::Test);
        assert_eq!(kjerne::sendt_status(rot, 2025, hva), Sendestatus::IkkeSendt, "{hva:?}");
    }
    assert!(!vindu::innsending::sendt_paa_ordentlig(rot, 2025));
    let mangler = kjerne::foer_laas(rot, 2025, "2026-12-18").unwrap().join("\n");
    assert_eq!(mangler.matches("er ikke sendt fra Ekorn").count(), 3, "{mangler}");
    // Prøven hindrer ikke den ekte innsendingen: det som stopper her er noe annet.
    let e = kjerne::kan_sendes(rot, 2025, Sendes::Aarsregnskap, Miljo::Prod).unwrap_err();
    assert!(!e.contains("alt sendt") && !e.contains("lastet opp"), "{e}");
}

#[test]
fn en_proeve_bytter_ikke_ut_kvitteringen_for_det_som_er_sendt() {
    let t = klart_aar();
    let rot = t.path();
    kvittering(rot, Sendes::Aksjonaerregister, Miljo::Prod);
    let e = kjerne::kan_sendes(rot, 2025, Sendes::Aksjonaerregister, Miljo::Test).unwrap_err();
    assert!(e.contains("alt sendt på ordentlig"), "{e}");
}

#[test]
fn skattemeldingen_er_lastet_opp_og_ikke_levert() {
    let t = klart_aar();
    let rot = t.path();
    bilag(rot);
    for hva in ALLE {
        kvittering(rot, hva, Miljo::Prod);
    }
    assert!(vindu::innsending::sendt_paa_ordentlig(rot, 2025));
    let neste = kjerne::status(rot, 2025).neste.unwrap();
    assert!(neste.contains("«Send inn»") && neste.contains("BankID"), "{neste}");
    let mangler = kjerne::foer_laas(rot, 2025, "2026-12-18").unwrap().join("\n");
    assert!(mangler.contains("trykket «Send inn»") && mangler.contains("signert") && !mangler.contains("ikke sendt fra Ekorn"), "{mangler}");
}

#[test]
fn kortet_er_ikke_ferdig_sendt_uten_skattemeldingen_men_aaret_kan_laases() {
    let t = klart_aar();
    let rot = t.path();
    bilag(rot);
    kvittering(rot, Sendes::Aksjonaerregister, Miljo::Prod);
    kvittering(rot, Sendes::Aarsregnskap, Miljo::Prod);
    let a = kjerne::status(rot, 2025);
    assert_eq!(vindu::aarskort::neste_knapp(rot, &a), "send");
    // Regnskapsføreren kan ha levert skattemeldingen: låsen er ikke gjemt.
    let rader = vindu::aarskort::rader(rot, &a, &ekorn_core::utseende::Utseende::default(), NaiveDate::from_ymd_opt(2026, 6, 1).unwrap());
    let laas = rader.iter().find(|r| r.id == "laas").unwrap();
    assert_eq!(laas.knapper.len(), 1);
}

#[test]
fn et_usikkert_svar_maa_avklares_foer_laasen() {
    let t = klart_aar();
    let rot = t.path();
    let aar = rot.join("2025");
    let g = tilstand::grunnlag(&aar, "skattemelding");
    tilstand::skriv_usikker(&aar.join("innsending"), "skattemelding", 2025, "produksjon", &g, "x").unwrap();
    let e = kjerne::foer_laas(rot, 2025, "2026-12-18").unwrap_err();
    assert!(e.contains("vet ikke om") && e.contains("ikke låst"), "{e}");
}

#[test]
fn en_bilagsliste_som_ikke_kan_leses_er_et_avvik() {
    let t = klart_aar();
    let rot = t.path();
    fs::write(rot.join("2025/bilag.yaml"), "bilag: [\n  : {").unwrap();
    assert!(kjerne::foer_laas(rot, 2025, "2026-12-18").is_err());
}

#[test]
fn aksjonaerregisteroppgaven_venter_ikke_paa_protokollen_eller_formuesverdien() {
    let t = foert_aar();
    let rot = t.path();
    let januar = NaiveDate::from_ymd_opt(2026, 1, 20).unwrap();
    assert!(kjerne::registeroppgave_foer_protokoll(rot, 2025, januar));
    assert!(!kjerne::registeroppgave_foer_protokoll(rot, 2025, NaiveDate::from_ymd_opt(2026, 9, 1).unwrap()));

    let k = kjerne::skriv_config_uten_formuesverdi(rot, 2025, None).unwrap();
    assert!(k.linjer.iter().any(|l| l.contains("31. januar")), "{:?}", k.linjer);
    assert!(kjerne::formuesverdi_mangler(rot, 2025));
    assert!(kjerne::config_avvik(rot, 2025).is_none());

    let k = kjerne::skriv_innsending(rot, 2025, None, Some(123), "2026-01-20").unwrap();
    assert!(k.avvik.is_empty(), "{:?}", k.avvik);
    let filer: Vec<String> = k.filer.iter().map(|f| f.file_name().unwrap().to_string_lossy().into_owned()).collect();
    assert!(filer.iter().any(|f| f.starts_with("aksjonaerregister_")) && !filer.iter().any(|f| f.starts_with("skattemelding_")), "{filer:?}");
    kjerne::kan_sendes(rot, 2025, Sendes::Aksjonaerregister, Miljo::Test).unwrap();

    // Porten i produksjon spør ikke etter protokollen for oppgaven, men gjør det for årsregnskapet.
    let register = kjerne::kan_sendes(rot, 2025, Sendes::Aksjonaerregister, Miljo::Prod).unwrap_err();
    let regnskap = kjerne::kan_sendes(rot, 2025, Sendes::Aarsregnskap, Miljo::Prod).unwrap_err();
    assert!(!register.contains("protokoll"), "{register}");
    assert!(regnskap.contains("protokoll"), "{regnskap}");
    // Skattemeldingen sendes aldri uten formuesverdien.
    assert!(kjerne::kan_sendes(rot, 2025, Sendes::Skattemelding, Miljo::Test).unwrap_err().contains("ormuesverdi"));
}

#[test]
fn oppgaven_som_er_sendt_i_januar_er_fortsatt_sendt_naar_resten_kommer() {
    let t = foert_aar();
    let rot = t.path();
    kjerne::skriv_config_uten_formuesverdi(rot, 2025, None).unwrap();
    kjerne::skriv_innsending(rot, 2025, None, None, "2026-01-20").unwrap();
    kvittering(rot, Sendes::Aksjonaerregister, Miljo::Prod);
    kjerne::skriv_protokoll(rot, 2025, "20.05.2026").unwrap();
    kjerne::skriv_config(rot, 2025, Some(5_000_000), None).unwrap();
    kjerne::skriv_innsending(rot, 2025, None, None, "2026-05-25").unwrap();
    assert_eq!(kjerne::sendt_status(rot, 2025, Sendes::Aksjonaerregister), Sendestatus::Sendt);
}

#[test]
fn en_formuesverdi_langt_under_kostprisen_gir_et_spoersmaal() {
    let t = foert_aar();
    let rot = t.path();
    let spoer = |ore: i64| kjerne::skriv_config(rot, 2025, Some(ore), None).unwrap().linjer.iter().any(|l| l.contains("verdien per aksje"));
    assert!(spoer(1_250));
    assert!(!spoer(500_000_000));
    assert!(!spoer(0));
}

/// 0 er et gyldig svar, men sjelden riktig når selskapet eier aksjer: Ekorn sier fra.
#[test]
fn formuesverdi_0_med_aksjer_gir_en_merknad() {
    let t = foert_aar();
    let rot = t.path();
    let merk = |ore: i64| kjerne::skriv_config(rot, 2025, Some(ore), None).unwrap().linjer.iter().any(|l| l.contains("du oppga 0 kr i formuesverdi"));
    assert!(merk(0));
    assert!(!merk(1_250));
    assert!(!merk(500_000_000));
}

#[test]
fn vinduet_godtar_vet_ikke_for_formuesverdien() {
    let t = foert_aar();
    let rot = t.path();
    let vindu::steg::Tallgrunnlag::Ferdig(r) = vindu::steg::tallgrunnlag(rot, 2025, Some("Vet ikke")) else { panic!() };
    r.unwrap();
    assert!(kjerne::formuesverdi_mangler(rot, 2025));
}

/// Et utdatert tallgrunnlag må lages på nytt før filene: ellers peker kortet på en knapp som
/// bare svarer at tallgrunnlaget er utdatert.
#[test]
fn et_utdatert_tallgrunnlag_er_neste_steg() {
    let t = foert_aar();
    let rot = t.path();
    let neste = || vindu::aarskort::neste_knapp(rot, &kjerne::status(rot, 2025));
    let config = rot.join("2025/config.yaml");
    let utdater = || {
        let rett = fs::read_to_string(&config).unwrap();
        assert!(rett.contains("67413"));
        fs::write(&config, rett.replace("67413", "69413")).unwrap();
        assert!(kjerne::config_avvik(rot, 2025).is_some());
    };
    kjerne::skriv_protokoll(rot, 2025, "20.05.2026").unwrap();
    assert_eq!(neste(), "tallgrunnlag");
    kjerne::skriv_config(rot, 2025, Some(5_000_000), None).unwrap();
    assert_eq!(neste(), "filer");
    utdater();
    assert_eq!(neste(), "tallgrunnlag");
    kjerne::skriv_config(rot, 2025, Some(5_000_000), None).unwrap();
    assert_eq!(neste(), "filer");
    // Også når filene alt var laget.
    kjerne::skriv_innsending(rot, 2025, None, None, "2026-12-18").unwrap();
    assert_eq!(neste(), "bilag");
    utdater();
    assert_eq!(neste(), "tallgrunnlag");
}

/// Knappen som er framhevet, gjør det teksten ved siden av sier.
#[test]
fn knappen_og_teksten_paa_kortet_sier_det_samme() {
    let t = foert_aar();
    let rot = t.path();
    let staar = |knapp: &str, ord: &str| {
        let a = kjerne::status(rot, 2025);
        let tekst = a.neste.clone().unwrap();
        assert_eq!(vindu::aarskort::neste_knapp(rot, &a), knapp, "{tekst}");
        assert!(tekst.contains(ord), "{knapp}: {tekst}");
        // Teksten står på raden med knappen.
        let rader = vindu::aarskort::rader(rot, &a, &ekorn_core::utseende::Utseende::default(), NaiveDate::from_ymd_opt(2026, 6, 1).unwrap());
        let rad = rader.iter().find(|r| r.neste.is_some()).unwrap();
        assert_eq!(rad.knapper.iter().filter(|k| k.framhevet).map(|k| k.id).collect::<Vec<_>>(), [knapp]);
        // Og den sier ikke det samme to ganger.
        let under = rad.under.clone().unwrap_or_default();
        assert!(under.is_empty() || !rad.neste.as_ref().unwrap().contains(&under), "{rad:?}");
    };
    // Tallgrunnlaget før protokollen: protokollen er fortsatt neste, også når bilag mangler.
    kjerne::skriv_config(rot, 2025, Some(5_000_000), None).unwrap();
    staar("protokoll", "protokollen");
    kjerne::skriv_protokoll(rot, 2025, "20.05.2026").unwrap();
    staar("filer", "Lag filene");
    kjerne::skriv_innsending(rot, 2025, None, None, "2026-12-18").unwrap();
    staar("bilag", "Legg dem ved");
    bilag(rot);
    staar("send", "Send");
}

/// Svaret på et steg står på raden med knappen som ga det.
#[test]
fn et_svar_hoerer_til_raden_med_knappen() {
    use vindu::aarskort::{meldingsrad, rader};
    let t = klart_aar();
    let rot = t.path();
    let i_dag = NaiveDate::from_ymd_opt(2026, 6, 1).unwrap();
    let u = ekorn_core::utseende::Utseende::default();
    let r = rader(rot, &kjerne::status(rot, 2025), &u, i_dag);
    for (hva, rad) in [("sjekk", "foer"), ("gjennomgang", "regnskapsforer"), ("regnskapsforer", "regnskapsforer"), ("protokoll", "generalforsamling"), ("config", "klar"), ("innsending", "klar"), ("send", "send"), ("laas", "laas")] {
        assert_eq!(meldingsrad(hva, &r), Some(rad), "{hva}");
    }
    // Et åpent år har ingen kopi å svare på, og et ukjent svar har ingen rad: da står det under lista.
    assert_eq!(meldingsrad("sikre", &r), None);
    assert_eq!(meldingsrad("noe annet", &r), None);
    // Når året er låst, er raden med knappen borte.
    let mut laast = kjerne::status(rot, 2025);
    laast.laast = true;
    let r = rader(rot, &laast, &u, i_dag);
    assert_eq!((meldingsrad("laas", &r), meldingsrad("sikre", &r), meldingsrad("ny-nokkel", &r)), (Some("laast"), Some("kopi"), Some("kopi")));
}

#[test]
fn dialogene_godtar_bare_det_steget_kan_bruke() {
    use vindu::steg::{er_formuesverdi, er_moetedato};
    for d in ["20.05.2026", "2026-05-20", " 20.05.2026 "] {
        assert!(er_moetedato(d), "{d}");
    }
    for d in ["", " ", "20.05", "i går", "32.05.2026"] {
        assert!(!er_moetedato(d), "{d}");
    }
    for v in ["0", "50000", "50 000", "vet ikke", "?"] {
        assert!(er_formuesverdi(v), "{v}");
    }
    for v in ["", " ", "-1", "femti tusen"] {
        assert!(!er_formuesverdi(v), "{v}");
    }
}
