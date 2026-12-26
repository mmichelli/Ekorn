//! Andeler i norske aksjefond på konto hos megler: deler av en andel, eierens bekreftelse av
//! aksjeandelen, og et år ført med veiviseren. Fondet og tallene er syntetiske.

use ekorn_core::megler::{les_antall, les_megler, vis_antall, Portefolje, ANDEL};
use ekorn_core::spor::{sjekk, Selskap};
use ekorn_core::veiviser::{self as v, Grunnlag, Svar, Svarliste};

const FOND: &str = "NO0010999998";
const EQNR: &str = "NO0010096985";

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

const BANK: &str = "dato,beskrivelse,belop\n2026-02-01,Til megler,-50000\n2026-03-31,Gebyr nettbank,-300\n";
/// 12,3456 andeler kjøpes for 20 000 kr, fondet deler ut 100 kr, og 10 Equinor kjøpes for 3 000 kr.
const MEGLER: &str = "dato;type;verdipapir;isin;antall;belop
2026-02-02;innskudd;;;;50000
2026-02-03;kjop;Testfond Aksje Norge;NO0010999998;12,3456;20000
2026-02-04;kjop;Equinor;NO0010096985;10;3000
2026-06-15;utbytte;Testfond Aksje Norge;NO0010999998;;100
";

type Svarene<'a> = &'a [(&'a str, &'a str, &'a [(&'a str, &'a str)])];

/// 27 100 kr står igjen hos megleren. Andelene er verdt 19 000 kr og aksjene 3 500 kr 31.12.
const SVAR: Svarene = &[
    ("fremfoert", "ingen", &[]),
    ("fjor", "ingen", &[]),
    ("kontoer", "nei", &[]),
    ("utenfor_ekorn", "nei", &[]), ("verdifall", "ja", &[]),
    ("megler_papirer", "fond", &[(FOND, "fond"), (EQNR, "aksje")]),
    ("megler_saldo", "oppgi", &[("belop", "27100")]),
    ("markedsverdi", "oppgi", &[(FOND, "19000"), (EQNR, "3500")]),
    ("saldo", "oppgi", &[("belop", "49700")]),
    ("ubetalte", "ingen", &[]),
    ("utbytte", "ingen", &[]),
];

fn grunnlag(aar: i32, selskap: &str, bank: &str, megler: &str, fjor: Option<&str>) -> Grunnlag {
    Grunnlag { aar, selskap: Selskap::les(selskap).unwrap(), bank: v::les_bankeksport(bank, aar).unwrap(), fjor_md: fjor.map(str::to_string), svar: Svarliste::default(), megler: Some(les_megler(megler, aar).unwrap()) }
}

/// Svarer på hvert spørsmål etter id-en, til veiviseren er ferdig, mangler et svar eller avviser et.
fn kjor(g: &mut Grunnlag, svar: Svarene) -> v::Veiviser {
    let mut forrige = String::new();
    loop {
        let vv = v::kjor(g).unwrap();
        let Some(s) = vv.neste.as_ref().filter(|s| s.feil.is_none()) else { return vv };
        let Some((_, valg, felt)) = svar.iter().find(|(id, _, _)| s.id == *id) else { return vv };
        // Et svar veiviseren ikke tar imot, stilles på nytt: da er det ikke mer å svare.
        if forrige == s.id {
            return vv;
        }
        forrige.clone_from(&s.id);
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

fn med_svar<'a>(id: &'a str, valg: &'a str, felt: &'a [(&'a str, &'a str)]) -> Vec<(&'a str, &'a str, &'a [(&'a str, &'a str)])> {
    SVAR.iter().map(|s| if s.0 == id { (id, valg, felt) } else { *s }).collect()
}

#[test]
fn antall_leses_og_vises_med_inntil_fire_desimaler() {
    assert_eq!((les_antall("100"), les_antall("12,3456"), les_antall("12.5"), les_antall("1 000,25")), (Some(100 * ANDEL), Some(123_456), Some(125_000), Some(10_002_500)));
    assert_eq!((les_antall("1,23456"), les_antall("0"), les_antall("-1"), les_antall(""), les_antall("ti")), (None, None, None, None, None));
    assert_eq!((vis_antall(100 * ANDEL), vis_antall(123_456), vis_antall(125_000)), ("100".to_string(), "12,3456".to_string(), "12,5".to_string()));
}

#[test]
fn fila_fra_megleren_kan_ha_deler_av_en_andel() {
    let l = les_megler(MEGLER, 2026).unwrap();
    assert_eq!((l[1].antall, l[2].antall), (123_456, 10 * ANDEL));
    assert_eq!(l[1].beskrivelse(), "Kjøp 12,3456 Testfond Aksje Norge (NO0010999998)");
    let feil = les_megler("dato;type;verdipapir;isin;antall;belop\n2026-02-03;kjop;Testfond;NO0010999998;1,23456;20000\n", 2026).unwrap_err();
    assert!(feil.contains("fire desimaler"), "{feil}");
}

#[test]
fn et_delvis_salg_tar_en_forholdsmessig_del_av_kostprisen() {
    let mut p = Portefolje::default();
    for l in les_megler("dato;type;verdipapir;isin;antall;belop\n2026-02-02;innskudd;;;;50000\n2026-02-03;kjop;Testfond;NO0010999998;12,3456;20000\n2026-03-03;salg;Testfond;NO0010999998;2,3456;4000\n", 2026).unwrap() {
        p.foer(&l).unwrap();
    }
    // 2 000 000 øre * 23 456 / 123 456 = 379 989 øre går ut med de solgte andelene.
    assert_eq!((p.antall(FOND), p.kost()), (10 * ANDEL, 2_000_000 - 379_989));
    assert_eq!(p.deler(FOND), Some(123_456));
    let feil = p.foer(&les_megler("dato;type;verdipapir;isin;antall;belop\n2026-04-01;salg;Testfond;NO0010999998;10,0001;4000\n", 2026).unwrap()[0]).unwrap_err();
    assert!(feil.contains("10,0001") && feil.contains("eier 10"), "{feil}");
}

#[test]
fn et_aar_med_andeler_i_et_aksjefond() {
    let mut g = grunnlag(2026, SELSKAP, BANK, MEGLER, None);
    let vv = kjor(&mut g, SVAR);
    let md = ferdig(&vv);
    assert_eq!(sjekk(md, Some(&g.selskap)).unwrap().avvik, Vec::<String>::new(), "{md}");
    // Andelene skrives ned 1 000 kr. Aksjene er verdt mer enn kostprisen og står til den.
    assert!(rad(md, "NO0010999998 | Testfond Aksje Norge | 12,3456 |").contains("| 20 000 | 19 000 | 1 000 | 19 000 |"), "{md}");
    assert!(rad(md, "NO0010999998 | Testfond Aksje Norge | 2026-02-03 | 12,3456 |").contains("20 000"), "{md}");
    assert!(rad(md, "Markedsbaserte aksjer").contains("22 000"), "{md}");
    // Utdelingen fra fondet er utbytte, med tre prosent skattepliktig (skatteloven § 10-20 og § 2-38).
    assert!(rad(md, "Utbytte fra andre aksjer").contains("100"), "{md}");
    // Notene sier hva som er andeler i fond.
    assert!(md.contains("andeler i aksjefond") && md.contains("Testfond Aksje Norge"), "{md}");
    // Spørsmålet står blant de ferdige med det eieren svarte.
    let f = vv.ferdige.iter().find(|f| f.id == "megler_papirer").unwrap();
    assert!(f.utfall.contains("fond"), "{}", f.utfall);
}

#[test]
fn deler_av_en_andel_kan_ikke_vaere_aksjer() {
    for svar in [med_svar("megler_papirer", "ja", &[]), med_svar("megler_papirer", "fond", &[(FOND, "aksje"), (EQNR, "aksje")])] {
        let mut g = grunnlag(2026, SELSKAP, BANK, MEGLER, None);
        let vv = kjor(&mut g, &svar);
        let s = vv.neste.as_ref().expect("spør på nytt");
        assert_eq!(s.id, "megler_papirer");
        let feil = s.feil.as_deref().unwrap_or_default();
        assert!(feil.contains("12,3456") && feil.contains("Testfond Aksje Norge"), "{feil}");
    }
}

#[test]
fn hvert_verdipapir_maa_faa_et_svar() {
    let mut g = grunnlag(2026, SELSKAP, BANK, MEGLER, None);
    let vv = kjor(&mut g, &med_svar("megler_papirer", "fond", &[(FOND, "fond")]));
    assert!(vv.neste.as_ref().is_some_and(|s| s.id == "megler_papirer" && s.feil.is_some()), "{:?}", vv.neste.map(|s| s.feil));
}

#[test]
fn neste_aar_starter_fra_andelene_og_selger_dem() {
    let mut g = grunnlag(2026, SELSKAP, BANK, MEGLER, None);
    let md_2026 = ferdig(&kjor(&mut g, SVAR)).to_string();
    // Alle andelene selges for 21 000 kr: 1 000 kr i gevinst, og nedskrivningen på 1 000 kr føres tilbake.
    let megler = "dato;type;verdipapir;isin;antall;belop\n2027-03-01;salg;Testfond Aksje Norge;NO0010999998;12,3456;21000\n";
    let mut g = grunnlag(2027, SELSKAP, "dato,beskrivelse,belop\n2027-03-31,Gebyr nettbank,-300\n", megler, Some(&md_2026));
    let svar: Svarene = &[
        ("kontoer", "nei", &[]),
        ("utenfor_ekorn", "nei", &[]), ("verdifall", "ja", &[]),
        ("megler_papirer", "fond", &[(FOND, "fond"), (EQNR, "aksje")]),
        ("megler_saldo", "oppgi", &[("belop", "48100")]),
        ("markedsverdi", "oppgi", &[(EQNR, "3500")]),
        ("saldo", "oppgi", &[("belop", "49400")]),
        ("ubetalte", "ingen", &[]),
        ("utbytte", "ingen", &[]),
    ];
    let vv = kjor(&mut g, svar);
    let md = ferdig(&vv);
    assert_eq!(sjekk(md, Some(&g.selskap)).unwrap().avvik, Vec::<String>::new(), "{md}");
    assert!(rad(md, "Gevinst ved realisasjon av aksjer").contains("1 000"), "{md}");
    assert!(rad(md, "Markedsbaserte aksjer").contains("3 000"), "{md}");
    assert!(!md.contains("| NO0010999998 | Testfond Aksje Norge | 2026-02-03 |"), "andelene er solgt:\n{md}");
}

#[test]
fn beholdningen_i_selskap_yaml_kan_ha_deler_av_en_andel() {
    let selskap = SELSKAP.replace("  bankinnskudd: 100000\n", "  bankinnskudd: 80000\n") + "boersnoterte_aksjer:\n  - isin: NO0010999998\n    navn: Testfond Aksje Norge\n    kjopt: 2024-05-01\n    antall: 12.3456\n    kostpris: 20000\n";
    let s = Selskap::les(&selskap).unwrap();
    assert_eq!(s.boers.iter().map(|p| p.antall).collect::<Vec<_>>(), vec![123_456]);
}

/// Innsendingen for et år med andeler i aksjefond: de står sammen med aksjene, utdelingen får
/// tre prosent, og markedsverdien 31.12 teller i formuen bak aksjene i selskapet.
#[test]
fn innsendingen_for_et_aar_med_andeler_i_aksjefond() {
    use ekorn_core::dokumenter::{self as d, ConfigInn};
    use ekorn_core::innsending::skattemelding::{self as sm, Skjema};
    let mut g = grunnlag(2026, SELSKAP, BANK, MEGLER, None);
    let md = ferdig(&kjor(&mut g, SVAR)).to_string();
    let config = d::config(&md, SELSKAP, &ConfigInn { formuesverdi_aksjer: Some(0), ..Default::default() }).unwrap();
    for linje in ["      markedsbaserte_aksjer: 22000\n", "    nedskrivning_av_finansielle_eiendeler: 1000\n", "    utbytte_fra_andre_aksjer: 100\n", "  markedsverdi_boersnoterte_aksjer: 22500\n"] {
        assert!(config.contains(linje), "mangler {linje:?} i\n{config}");
    }
    let b = sm::bygg_etter(Skjema::Aar2026, &config, 123_456, None, false).unwrap_or_else(|e| panic!("{e:?}"));
    // 22 500 i verdipapirer, 49 700 i banken og 27 100 hos megleren.
    assert_eq!(b.formue, Some((99_300, 0)));
    let ns = &b.naeringsspesifikasjon;
    assert!(ns.contains("<id>1810</id>") && ns.contains("<id>8115</id>"), "{ns}");
    // Resultatet er 100 - 300 - 1 000 = -1 200. Skattemessig: -300 i kostnader og 3 kr av utdelingen.
    assert!(ns.contains("regnskapsmessigNedskrivningPaaFinansielleInstrumenter"), "{ns}");
    assert_eq!((b.beregning.skattepliktig_inntekt_brutto, b.beregning.nytt_underskudd, b.beregning.beregnet_skatt), (-297.0, 297.0, 0.0), "{ns}");
}

/// Andeler kjøpt rett fra bankkontoen: pengene går innom kontoen hos forvalteren samme dag, og
/// ingenting står igjen der.
#[test]
fn andeler_kjoept_rett_fra_bankkontoen() {
    let bank = "dato,beskrivelse,belop\n2026-02-01,Kjop Testfond Aksje Norge,-20000\n2026-03-31,Gebyr nettbank,-300\n";
    let megler = "dato;type;verdipapir;isin;antall;belop\n2026-02-01;innskudd;;;;20000\n2026-02-01;kjop;Testfond Aksje Norge;NO0010999998;12,3456;20000\n";
    let mut g = grunnlag(2026, SELSKAP, bank, megler, None);
    let svar: Svarene = &[
        ("fremfoert", "ingen", &[]),
        ("fjor", "ingen", &[]),
        ("kontoer", "nei", &[]),
        ("utenfor_ekorn", "nei", &[]), ("verdifall", "ja", &[]),
        ("megler_papirer", "fond", &[(FOND, "fond")]),
        ("megler_saldo", "oppgi", &[("belop", "0")]),
        ("markedsverdi", "oppgi", &[(FOND, "21000")]),
        ("saldo", "oppgi", &[("belop", "79700")]),
        ("ubetalte", "ingen", &[]),
        ("utbytte", "ingen", &[]),
    ];
    let vv = kjor(&mut g, svar);
    let md = ferdig(&vv);
    assert_eq!(sjekk(md, Some(&g.selskap)).unwrap().avvik, Vec::<String>::new(), "{md}");
    // Verdien er over kostprisen: andelene står til kostpris.
    assert!(rad(md, "Markedsbaserte aksjer").contains("20 000"), "{md}");
    assert!(rad(md, "NO0010999998 | Testfond Aksje Norge | 12,3456 |").contains("| 20 000 | 21 000 | 0 | 20 000 |"), "{md}");
}
