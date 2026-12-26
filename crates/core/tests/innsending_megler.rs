//! Innsendingen for et år med børsnoterte aksjer på konto hos megler: tallgrunnlaget,
//! skattemeldingen med næringsspesifikasjonen og årsregnskapet. Året føres med veiviseren,
//! som i megler_veiviser.rs, og tallene er syntetiske.

use ekorn_core::dokumenter::{self as d, ConfigInn};
use ekorn_core::innsending::config::{self, Resultatregnskap, SkattemeldingKonfig};
use ekorn_core::innsending::skattemelding::{self as sm, Skjema};
use ekorn_core::innsending::{aarsregnskap, skatt};
use ekorn_core::megler::les_megler;
use ekorn_core::spor::Selskap;
use ekorn_core::veiviser::{self as v, Grunnlag, Svar, Svarliste};

mod brreg_skjema;
mod innsending_felles;

use innsending_felles::{kontroller, post, rot, sum, underskjema};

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

fn foer(aar: i32, bank: &str, megler: &str, fjor: Option<&str>, svar: Svarene) -> String {
    let mut g = Grunnlag { aar, selskap: Selskap::les(SELSKAP).unwrap(), bank: v::les_bankeksport(bank, aar).unwrap(), fjor_md: fjor.map(str::to_string), svar: Svarliste::default(), megler: Some(les_megler(megler, aar).unwrap()) };
    loop {
        let vv = v::kjor(&g).unwrap();
        assert!(vv.utenfor.is_none(), "{:?}", vv.utenfor);
        let Some(s) = vv.neste.as_ref() else { return vv.regnskap_md.expect("regnskapet er skrevet") };
        assert!(s.feil.is_none(), "{}: {:?}", s.id, s.feil);
        let (_, valg, felt) = svar.iter().find(|(id, _, _)| s.id == *id).unwrap_or_else(|| panic!("mangler svar på {}", s.id));
        g.svar.legg_til(Svar::ny(s, valg, felt));
    }
}

/// 2026: 100 Equinor kjøpes, 40 selges med gevinst, og de 60 som står igjen er verdt 15 000 kr,
/// 3 017,40 kr under kostpris.
fn md_2026() -> String {
    foer(
        2026,
        BANK,
        MEGLER,
        None,
        &[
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
        ],
    )
}

/// 2027: resten selges for 20 000 kr. Gevinsten er 1 982,60 kr, og nedskrivningen går ut.
fn md_2027(fjor: &str) -> String {
    let megler = "dato;type;verdipapir;isin;antall;belop\n2027-03-01;salg;Equinor;NO0010096985;60;20000\n";
    foer(2027, "dato,beskrivelse,belop\n2027-03-31,Gebyr nettbank,-300\n", megler, Some(fjor), &[("kontoer", "nei", &[]), ("utenfor_ekorn", "nei", &[]), ("verdifall", "ja", &[]), ("megler_papirer", "ja", &[]), ("megler_saldo", "oppgi", &[("belop", "48272")]), ("saldo", "oppgi", &[("belop", "54400")]), ("ubetalte", "ingen", &[]), ("utbytte", "ingen", &[])])
}

fn config_for(md: &str) -> String {
    d::config(md, SELSKAP, &ConfigInn { formuesverdi_aksjer: Some(0), ..Default::default() }).unwrap()
}

const CONFIG_2026: &str = include_str!("../../../tests/fixtures/config.megler.yaml");

#[test]
fn tallgrunnlaget_har_postene_fra_megleren() {
    let md = md_2026();
    assert!(md == include_str!("../../../tests/fixtures/regnskap/regnskap.megler.2026.md"), "året er ikke lenger det megler_veiviser.rs fører");
    let config = config_for(&md);
    for linje in ["  nedskrivning_av_finansielle_eiendeler: 3017.40\n", "  reversering_av_nedskrivning: 0\n", "    markedsbaserte_aksjer: 15000\n", "    innskudd_hos_megler: 28272\n", "    bankinnskudd: 54700\n", "  markedsverdi_boersnoterte_aksjer: 15000\n"] {
        assert!(config.contains(linje), "mangler {linje:?} i\n{config}");
    }
    if std::env::var("EKORN_SKRIV_FIXTUR").is_ok() {
        std::fs::write(rot().join("tests/fixtures/config.megler.yaml"), &config).unwrap();
    }
    assert!(config == CONFIG_2026, "tests/fixtures/config.megler.yaml er ikke lenger det Ekorn skriver. Skriv den på nytt med EKORN_SKRIV_FIXTUR=1.");

    // Året etter har fjorårets tall med: aksjene og innskuddet 01.01, og fjorårets nedskrivning.
    let config = config_for(&md_2027(&md));
    let (i_aar, i_fjor) = config.split_once("foregaaende_aar:").unwrap();
    for linje in ["  reversering_av_nedskrivning: 3017.40\n", "  nedskrivning_av_finansielle_eiendeler: 0\n", "    markedsbaserte_aksjer: 0\n", "    innskudd_hos_megler: 48272\n"] {
        assert!(i_aar.contains(linje), "mangler {linje:?} i\n{i_aar}");
    }
    // Aksjene er solgt: markedsverdien 31.12 er 0.
    for linje in ["    nedskrivning_av_finansielle_eiendeler: 3017.40\n", "      markedsbaserte_aksjer: 15000\n", "      innskudd_hos_megler: 28272\n", "  markedsverdi_boersnoterte_aksjer: 0\n"] {
        assert!(i_fjor.contains(linje), "mangler {linje:?} i\n{i_fjor}");
    }
}

#[test]
fn nedskrivning_gir_ikke_fradrag_og_reversering_er_ikke_inntekt() {
    let k = SkattemeldingKonfig::default();
    let uten = Resultatregnskap { andre_driftskostnader: 399.0, utbytte_fra_andre_aksjer: 400.0, gevinst_ved_realisasjon_av_aksjer: 988.0, ..Default::default() };
    let ned = Resultatregnskap { nedskrivning_av_finansielle_eiendeler: 3017.0, ..uten.clone() };
    let opp = Resultatregnskap { reversering_av_nedskrivning: 3017.0, ..uten.clone() };
    // 3 % av utbyttet er skattepliktig, kostnadene gir fradrag, og gevinsten holdes utenfor.
    for r in [&uten, &ned, &opp] {
        let b = skatt::beregn_skatt(r, &k);
        assert_eq!((b.skattepliktig_inntekt_brutto, b.nytt_underskudd, b.beregnet_skatt), (-387.0, 387.0, 0.0));
    }
    // Regnskapet viser forskjellen, skatten gjør det ikke.
    assert_eq!((uten.resultat_foer_skatt(), ned.resultat_foer_skatt(), opp.resultat_foer_skatt()), (989.0, -2028.0, 4006.0));
    assert_eq!((ned.sum_finanskostnader(), opp.sum_finansinntekter()), (3017.0, 400.0 + 988.0 + 3017.0));
}

/// Første beløp under `<tagg>` i næringsspesifikasjonen, 0 når taggen mangler.
#[test]
fn skattemeldingen_for_et_aar_med_nedskrivning() {
    let b = kontroller("2026", CONFIG_2026);
    let ns = &b.naeringsspesifikasjon;
    // Aksjene står på 1810 til det de er bokført til, og innskuddet hos megleren sammen med banken.
    assert_eq!((post(ns, "1810"), post(ns, "1920")), (Some(15000), Some(54700 + 28272)));
    assert_eq!((post(ns, "8115"), post(ns, "8074"), post(ns, "8090"), post(ns, "8079")), (Some(3017), Some(988), Some(400), None));
    assert_eq!(sum(ns, "aarsresultat"), -2028);
    // Nedskrivningen legges til igjen: den gir ikke fradrag.
    assert_eq!(post(ns, "regnskapsmessigNedskrivningPaaFinansielleInstrumenter"), Some(3017));
    assert_eq!(post(ns, "regnskapsmessigGevinstVedRealisasjonAvFinansielleInstrumenter"), Some(988));
    assert_eq!((post(ns, "tilbakefoeringAvInntektsfoertUtbytte"), post(ns, "skattepliktigDelAvUtbytterOgUtdelinger")), (Some(400), Some(12)));
    assert_eq!(sum(ns, "skattemessigResultat"), -387);
    assert_eq!((b.beregning.skattepliktig_inntekt_brutto, b.beregning.nytt_underskudd, b.beregning.beregnet_skatt), (-387.0, 387.0, 0.0));
    // Formuen bak aksjene: markedsverdien 31.12, banken og innskuddet hos megleren. Ingen gjeld.
    assert_eq!((b.formue, b.verdi_bak_aksjene), (Some((15000 + 54700 + 28272, 0)), Some(97972)));
}

#[test]
fn skattemeldingen_for_et_aar_med_reversering() {
    let config = config_for(&md_2027(&md_2026()));
    let b = kontroller("2027", &config);
    let ns = &b.naeringsspesifikasjon;
    assert_eq!((post(ns, "1810"), post(ns, "1920")), (None, Some(54400 + 48272)));
    // Reverseringen er annen finansinntekt i regnskapet, og tas ut igjen for skatten.
    assert_eq!((post(ns, "8079"), post(ns, "8074"), post(ns, "8115")), (Some(3017), Some(1983), None));
    assert_eq!(post(ns, "reverseringAvRegnskapsmessigNedskrivningPaaFinansielleInstrumenter"), Some(3017));
    assert_eq!(post(ns, "regnskapsmessigGevinstVedRealisasjonAvFinansielleInstrumenter"), Some(1983));
    assert_eq!((sum(ns, "aarsresultat"), sum(ns, "skattemessigResultat")), (4700, -300));
    // Fjorårets underskudd på 387 kr og årets 300 kr.
    assert_eq!((b.beregning.skattepliktig_inntekt_brutto, b.beregning.nytt_underskudd), (-300.0, 687.0));
    assert_eq!(b.formue, Some((54400 + 48272, 0)));
}

#[test]
fn markedsverdien_maa_vaere_med_naar_selskapet_eier_boersnoterte_aksjer() {
    let uten = CONFIG_2026.replace("  markedsverdi_boersnoterte_aksjer: 15000\n", "");
    assert_ne!(uten, CONFIG_2026);
    let feil = sm::bygg(&uten, 123456, None, false).unwrap_err().join("\n");
    assert!(feil.contains("markedsverdi_boersnoterte_aksjer"), "{feil}");
    // En markedsverdi under det aksjene står til i balansen, kan ikke stemme: de står til det laveste.
    let lav = CONFIG_2026.replace("  markedsverdi_boersnoterte_aksjer: 15000\n", "  markedsverdi_boersnoterte_aksjer: 14000\n");
    let feil = sm::bygg(&lav, 123456, None, false).unwrap_err().join("\n");
    assert!(feil.contains("lavere enn"), "{feil}");
}

#[test]
fn uten_fritaksmetoden_lages_ikke_skattemeldingen_for_boersnoterte_aksjer() {
    let uten = CONFIG_2026.replace("anvend_fritaksmetoden: true", "anvend_fritaksmetoden: false");
    assert_ne!(uten, CONFIG_2026);
    let feil = sm::bygg(&uten, 123456, None, false).unwrap_err().join("\n");
    assert!(feil.contains("fritaksmetoden"), "{feil}");
    // Også et år der alt er solgt og ingenting er skrevet ned: gevinsten og utbyttet ville blitt skattlagt fullt ut.
    let mut solgt = uten.clone();
    for (fra, til) in [("\n    nedskrivning_av_finansielle_eiendeler: 3017.40\n", "\n    nedskrivning_av_finansielle_eiendeler: 0\n"), ("\n      markedsbaserte_aksjer: 15000\n", "\n      markedsbaserte_aksjer: 0\n"), ("\n      innskudd_hos_megler: 28272\n", "\n      innskudd_hos_megler: 46289.40\n"), ("\n      annen_egenkapital: 67972\n", "\n      annen_egenkapital: 70989.40\n"), ("\n  markedsverdi_boersnoterte_aksjer: 15000\n", "\n  markedsverdi_boersnoterte_aksjer: 0\n")] {
        assert_eq!(solgt.matches(fra).count(), 1, "{fra:?}");
        solgt = solgt.replacen(fra, til, 1);
    }
    let feil = sm::bygg(&solgt, 123456, None, false).unwrap_err().join("\n");
    assert!(feil.contains("fritaksmetoden"), "{feil}");
}

#[test]
fn aarsregnskapet_har_aksjene_som_investering_og_innskuddet_hos_megleren_for_seg() {
    let x = underskjema(CONFIG_2026);
    // Børsnoterte aksjer gir ingen aksjenote: den gjelder aksjer som er anleggsmidler.
    let r = config::les_aarsregnskap(CONFIG_2026).unwrap();
    assert_eq!(aarsregnskap::bygg_filer(&r, "2028-01-02", &mut || "rad".to_string()).len(), 2);
    assert!(x.contains(r#"<markedsbaserteAksjer><aarets orid="7117">15000</aarets><fjoraarets orid="7118">0</fjoraarets></markedsbaserteAksjer>"#), "{x}");
    assert!(x.contains(r#"<sumInvesteringer><aarets orid="6601">15000</aarets><fjoraarets orid="8018">0</fjoraarets></sumInvesteringer>"#), "{x}");
    assert!(x.contains(r#"<beskrivelse orid="29031">Bankinnskudd</beskrivelse><aarets orid="786">54700</aarets><fjoraarets orid="8019">100000</fjoraarets>"#), "{x}");
    assert!(x.contains(r#"<beskrivelse orid="29031">Innskudd hos megler</beskrivelse><aarets orid="786">28272</aarets><fjoraarets orid="8019">0</fjoraarets>"#), "{x}");
    assert!(x.contains(r#"<sumBankinnskuddKontanter><aarets orid="29042">82972</aarets><fjoraarets orid="29043">100000</fjoraarets></sumBankinnskuddKontanter>"#), "{x}");
    assert!(x.contains(r#"<sumOmloepsmidler><aarets orid="194">97972</aarets>"#), "{x}");
    assert!(x.contains(r#"<sumEiendeler><aarets orid="219">97972</aarets>"#), "{x}");
    assert!(x.contains(r#"<beskrivelse orid="29010">Nedskrivning av finansielle eiendeler</beskrivelse><aarets orid="7035">3017</aarets><fjoraarets orid="7036">0</fjoraarets>"#), "{x}");
    assert!(x.contains(r#"<sumFinanskostnader><aarets orid="17130">3017</aarets>"#), "{x}");
    assert!(x.contains(r#"<aarsresultat><aarets orid="172">-2028</aarets>"#), "{x}");
    assert!(!x.contains("Reversering"), "{x}");
}

#[test]
fn aarsregnskapet_har_reverseringen_som_annen_finansinntekt() {
    let x = underskjema(&config_for(&md_2027(&md_2026())));
    assert!(x.contains(r#"<beskrivelse orid="29006">Reversering av nedskrivning av finansielle eiendeler</beskrivelse><aarets orid="152">3017</aarets><fjoraarets orid="7032">0</fjoraarets>"#), "{x}");
    assert!(x.contains(r#"<beskrivelse orid="29006">Gevinst ved realisasjon av aksjer</beskrivelse><aarets orid="152">1983</aarets><fjoraarets orid="7032">988</fjoraarets>"#), "{x}");
    assert!(x.contains(r#"<sumFinansinntekter><aarets orid="153">5000</aarets><fjoraarets orid="7993">1388</fjoraarets>"#), "{x}");
    // Fjorårets nedskrivning står i sammenligningstallene, og aksjene er solgt.
    assert!(x.contains(r#"<beskrivelse orid="29010">Nedskrivning av finansielle eiendeler</beskrivelse><aarets orid="7035">0</aarets><fjoraarets orid="7036">3017</fjoraarets>"#), "{x}");
    assert!(x.contains(r#"<markedsbaserteAksjer><aarets orid="7117">0</aarets><fjoraarets orid="7118">15000</fjoraarets></markedsbaserteAksjer>"#), "{x}");
    assert!(x.contains(r#"<aarsresultat><aarets orid="172">4700</aarets><fjoraarets orid="7054">-2028</fjoraarets>"#), "{x}");
}

#[test]
fn et_aar_uten_megler_har_ingen_av_linjene() {
    let x = underskjema(include_str!("../../../tests/fixtures/config.golden.yaml"));
    for tagg in ["<investering>", "<markedsbaserteAksjer>", "<nedskrivningFinansielleEiendeler", "Innskudd hos megler", "Reversering"] {
        assert!(!x.contains(tagg), "{tagg} står i et år uten megler");
    }
}

/// Hele veien: tallgrunnlaget fra veiviserens regnskap gir filene, og kontrollen av dem finner ingenting.
#[test]
fn filene_til_myndighetene_lages_og_kontrolleres() {
    let t = tempfile::tempdir().unwrap();
    std::fs::create_dir(t.path().join("2026")).unwrap();
    std::fs::write(t.path().join("2026/config.yaml"), config_for(&md_2026())).unwrap();
    let k = ekorn_core::kjerne::skriv_innsending(t.path(), 2026, None, Some(123456), "2027-02-01").unwrap();
    assert!(k.avvik.is_empty(), "{:?}", k.avvik);
    let navn: Vec<String> = k.filer.iter().map(|f| f.file_name().unwrap().to_string_lossy().into_owned()).collect();
    for del in ["aarsregnskap_", "skattemelding_", "aksjonaerregister"] {
        assert!(navn.iter().any(|n| n.contains(del)), "mangler {del} i {navn:?}");
    }
}

/// Øre i postene gir en krone til eller fra når hver post rundes for seg. Den kronen skal ikke
/// tas fra utbyttet: avsetningen står med det generalforsamlingen får foreslått.
#[test]
fn avrundingen_tas_ikke_fra_det_avsatte_utbyttet() {
    let mut yaml = CONFIG_2026.to_string();
    for (fra, til) in [
        ("\n    utbytte_fra_andre_aksjer: 400\n", "\n    utbytte_fra_andre_aksjer: 400.40\n"),
        ("\n    nedskrivning_av_finansielle_eiendeler: 3017.40\n", "\n    nedskrivning_av_finansielle_eiendeler: 0\n"),
        ("\n      markedsbaserte_aksjer: 15000\n", "\n      markedsbaserte_aksjer: 18017.60\n"),
        ("\n      innskudd_hos_megler: 28272\n", "\n      innskudd_hos_megler: 28272.20\n"),
        ("\n      annen_egenkapital: 67972\n", "\n      annen_egenkapital: 60989.80\n"),
        ("\n      avsatt_utbytte: 0\n", "\n      avsatt_utbytte: 10000\n"),
        ("\n  markedsverdi_boersnoterte_aksjer: 15000\n", "\n  markedsverdi_boersnoterte_aksjer: 20000\n"),
        ("\nskattemelding:\n", "\nskattemelding:\n  foreslaatt_utbytte: 10000\n"),
    ] {
        assert_eq!(yaml.matches(fra).count(), 1, "{fra:?}");
        yaml = yaml.replacen(fra, til, 1);
    }
    let ns = sm::bygg_etter(Skjema::Aar2026, &yaml, 123_456, None, false).unwrap().naeringsspesifikasjon;
    // Resultatet er 989,80 kr og egenkapitalen faller 9 010,20 kr: i hele kroner 989 og 9 010.
    assert_eq!((post(&ns, "aaretsOverskudd"), post(&ns, "avsattEllerForventetUtbytte"), post(&ns, "2800")), (Some(989), Some(10000), Some(10000)), "{ns}");
    assert_eq!((post(&ns, "annenPositivEndringIEgenkapital"), post(&ns, "annenNegativEndringIEgenkapital")), (Some(1), None));
}
