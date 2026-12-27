//! Formuen bak aksjene, lånet fra aksjonæren i skattemeldingen, og eierposter som er solgt:
//! fra bankeksporten til filene som sendes. Tallene er syntetiske.

use ekorn_core::dokumenter::{self as d, ConfigInn};
use ekorn_core::innsending::skattemelding as sm;
use ekorn_core::kjerne;
use ekorn_core::spor::{self, Selskap};
use ekorn_core::veiviser::{self as v, Grunnlag, Svar, Svarliste, Veiviser};

/// Eier 25 % av Fjordheim (kostpris 50 000), 45 000 i banken og 50 000 i lån fra eieren.
const SELSKAP: &str = include_str!("../../../selskap.example.yaml");

type Felt<'a> = &'a [(&'a str, &'a str)];

/// Fører et år. `svar` er (id eller tekst i banklinja, valg, felt); resten svares med det
/// vanlige: ingen fremført underskudd, én konto, langsiktig lån, ingen ubetalte regninger.
fn foer(aar: i32, selskap: &str, linjer: &[(&str, &str, i64)], fjor: Option<&str>, saldo: &str, svar: &[(&str, &str, Felt)]) -> Veiviser {
    let bank = linjer.iter().fold("dato,beskrivelse,belop\n".to_string(), |b, (dato, tekst, belop)| b + &format!("{aar}-{dato},{tekst},{belop}\n"));
    let mut g = Grunnlag { aar, selskap: Selskap::les(selskap).unwrap(), bank: v::les_bankeksport(&bank, aar).unwrap(), fjor_md: fjor.map(str::to_string), svar: Svarliste::default(), megler: None };
    for _ in 0..60 {
        let vv = v::kjor(&g).unwrap();
        let Some(s) = vv.neste.clone() else { return vv };
        assert!(s.feil.is_none(), "{}: {:?}", s.id, s.feil);
        let mitt = svar.iter().find(|(id, _, _)| s.id == *id || s.tekst.contains(&format!("«{id}»")));
        let (valg, felt): (&str, Vec<(&str, &str)>) = match (mitt, s.id.as_str()) {
            (Some((_, valg, felt)), _) => (valg, felt.to_vec()),
            (None, "fremfoert" | "fjor" | "ubetalte" | "utbytte") => ("ingen", vec![]),
            (None, "fremfoert_kontroll") => ("stemmer", vec![]),
            (None, "kontoer" | "utenfor_ekorn") => ("nei", vec![]),
            (None, "verdifall") => ("ja", vec![]),
            (None, "utbytte_aapning") => ("foer", vec![]),
            (None, "laan") => ("langsiktig", vec![]),
            (None, "saldo") => ("oppgi", vec![("belop", saldo)]),
            (None, "rentebegrensning") => ("annet", vec![("navn", "Konsernregnskap AS"), ("org_nummer", "911111128")]),
            (None, _) => panic!("ubesvart: {} {}", s.id, s.tekst),
        };
        g.svar.legg_til(Svar::ny(&s, valg, &felt));
    }
    panic!("veiviseren ble ikke ferdig");
}

fn md(vv: &Veiviser) -> &str {
    vv.regnskap_md.as_deref().unwrap_or_else(|| panic!("ikke ferdig: {:?}", vv.utenfor))
}

fn bygg(md: &str, selskap: &str, formuesverdi: i64) -> sm::Bygg {
    let config = d::config(md, selskap, &ConfigInn { formuesverdi_aksjer: Some(formuesverdi * 100), ..Default::default() }).unwrap();
    sm::bygg(&config, 123_456, None, false).unwrap()
}

/// Verdien i det første `<tagg>`-elementet, uten elementene inni.
fn verdi(xml: &str, tagg: &str) -> Option<String> {
    let inni = xml.split_once(&format!("<{tagg}>"))?.1.split_once(&format!("</{tagg}>"))?.0;
    Some(inni.replace("<erOverstyrt><boolsk>true</boolsk></erOverstyrt>", "").split(['<', '>']).filter(|d| !d.trim().is_empty() && d.trim().bytes().all(|b| b.is_ascii_digit())).collect())
}

const HAR_YTELSE: &str = "<harYtelseMellomAksjonaerEllerNaerstaaendeOgSelskapEllerSelskapetsDatterselskap>true<";
const SALG: (&str, &str, Felt) = ("Oppgjør salg aksjer Fjordheim Teknologi AS", "salg", &[("slag", "tilknyttet"), ("kostpris", "50000")]);

fn alt_solgt(selskap: &str, svar: &[(&str, &str, Felt)]) -> Veiviser {
    let mut alle = vec![SALG];
    alle.extend_from_slice(svar);
    foer(2025, selskap, &[("06-10", "Oppgjør salg aksjer Fjordheim Teknologi AS", 80_000)], None, "125000", &alle)
}

#[test]
fn formuen_er_med_naar_alle_aksjene_er_solgt() {
    let vv = alt_solgt(SELSKAP, &[]);
    let b = bygg(md(&vv), SELSKAP, 0);
    assert_eq!(b.formue, Some((125_000, 50_000)), "banken og lånet fra eieren");
    assert_eq!(b.verdi_bak_aksjene, Some(75_000));
    assert_eq!(verdi(&b.skattemelding, "samletVerdiFoerEventuellVerdsettingsrabatt").as_deref(), Some("125000"));
    assert_eq!(verdi(&b.skattemelding, "samletVerdiBakAksjeneISelskapet").as_deref(), Some("75000"));
}

#[test]
fn aksjer_uten_verdi_gir_ogsaa_formue() {
    let vv = foer(2025, SELSKAP, &[], None, "45000", &[]);
    assert_eq!(bygg(md(&vv), SELSKAP, 0).formue, Some((45_000, 50_000)));
    assert_eq!(bygg(md(&vv), SELSKAP, 0).verdi_bak_aksjene, Some(0));
}

/// Skatteloven § 4-3 første ledd d: utbytte er ikke gjeld før det er forfalt.
#[test]
fn foreslaatt_utbytte_er_ikke_gjeld_i_formuen() {
    let vv = foer(2025, SELSKAP, &[], None, "45000", &[("utbytte", "belop", &[("belop", "10000")])]);
    assert!(md(&vv).contains("| Avsatt utbytte | 10 000 |"), "{}", md(&vv));
    assert_eq!(bygg(md(&vv), SELSKAP, 60_000).formue, Some((105_000, 50_000)));
}

/// 4 000 av fjorårets utbytte er ikke betalt 31.12, og styret foreslår 10 000 for året.
fn med_ubetalt_utbytte(betalingsdag: &str) -> (String, Veiviser) {
    let selskap = SELSKAP.replace("annen_egenkapital: 15000", "annen_egenkapital: 11000").replace("avsatt_utbytte: 0 ", "avsatt_utbytte: 4000 ");
    let vv = foer(2025, &selskap, &[], None, "45000", &[("utbytte", "belop", &[("belop", "10000")]), ("utbytte_forfall", betalingsdag, &[])]);
    (selskap, vv)
}

/// Et vedtatt utbytte som skulle vært betalt i året, er forfalt og dermed gjeld.
#[test]
fn forfalt_utbytte_som_ikke_er_betalt_er_gjeld_i_formuen() {
    let (selskap, vv) = med_ubetalt_utbytte("forfalt");
    assert!(!md(&vv).contains("betalingsdag etter 31.12"), "{}", md(&vv));
    assert_eq!(bygg(md(&vv), &selskap, 60_000).formue, Some((105_000, 54_000)));
}

/// Skatteloven § 4-3 første ledd d: vedtatt er ikke nok, utbyttet må være forfalt. Regnskapet
/// er det samme: utbyttet er fortsatt gjeld i balansen.
#[test]
fn vedtatt_utbytte_med_betalingsdag_neste_aar_er_ikke_gjeld_i_formuen() {
    let (selskap, vv) = med_ubetalt_utbytte("senere");
    assert!(md(&vv).contains("| Avsatt utbytte | 14 000 | 4 000 |"), "{}", md(&vv));
    assert!(md(&vv).contains("betalingsdag etter 31.12 (ikke gjeld i formuen) | 4 000 |"), "{}", md(&vv));
    assert!(spor::sjekk(md(&vv), Some(&Selskap::les(&selskap).unwrap())).unwrap().avvik.is_empty());
    assert_eq!(bygg(md(&vv), &selskap, 60_000).formue, Some((105_000, 50_000)));
}

/// Et tall rettet for hånd i regnskapet kan ikke trekke fra mer enn det ubetalte utbyttet.
#[test]
fn ikke_forfalt_utbytte_er_aldri_mer_enn_det_som_staar_ubetalt() {
    let (selskap, vv) = med_ubetalt_utbytte("senere");
    let endret = md(&vv).replace("(ikke gjeld i formuen) | 4 000 |", "(ikke gjeld i formuen) | 40 000 |");
    assert_ne!(endret, md(&vv));
    assert_eq!(bygg(&endret, &selskap, 60_000).formue, Some((105_000, 50_000)));
}

#[test]
fn et_utbytte_som_aldri_ble_vedtatt_stopper_aaret() {
    let (_, vv) = med_ubetalt_utbytte("ikke_vedtatt");
    assert!(vv.regnskap_md.is_none() && vv.utenfor.is_some());
    assert_eq!(vv.utenfor_svar.as_deref(), Some("utbytte_forfall"));
}

/// Uten gammelt utbytte spør ikke Ekorn, heller ikke når styret foreslår nytt utbytte.
#[test]
fn betalingsdagen_spoerres_det_bare_om_naar_et_gammelt_utbytte_staar_ubetalt() {
    let vv = foer(2025, SELSKAP, &[], None, "45000", &[("utbytte", "belop", &[("belop", "10000")])]);
    assert!(vv.ferdige.iter().all(|f| f.id != "utbytte_forfall"));
    let (_, med) = med_ubetalt_utbytte("forfalt");
    assert_eq!(med.ferdige.last().unwrap().id, "utbytte_forfall");
    assert_eq!((med.steg_i_alt, vv.steg_i_alt), (med.ferdige.len(), vv.ferdige.len()));
}

/// Skatteloven § 4-3 første ledd e: årets skatt er ikke fastsatt ved utgangen av året.
#[test]
fn aarets_skatt_er_ikke_gjeld_i_formuen() {
    let vv = foer(2025, SELSKAP, &[("12-31", "Renter", 1_000)], None, "46000", &[]);
    assert!(md(&vv).contains("| Betalbar skatt | 220 |"), "{}", md(&vv));
    assert_eq!(bygg(md(&vv), SELSKAP, 60_000).formue, Some((106_000, 50_000)));
}

#[test]
fn et_kortsiktig_laan_fra_eieren_oppgis() {
    let vv = foer(2025, SELSKAP, &[], None, "45000", &[("laan", "kortsiktig", &[])]);
    let b = bygg(md(&vv), SELSKAP, 60_000);
    assert!(b.skattemelding.contains(HAR_YTELSE), "{}", b.skattemelding);
    assert_eq!(verdi(&b.naeringsspesifikasjon, "laanesaldoVedUtgangAvInntektsaar").as_deref(), Some("50000"));
    assert_eq!(b.formue, Some((105_000, 50_000)));
}

#[test]
fn et_laan_som_er_betalt_tilbake_i_aaret_oppgis_med_saldo_null() {
    let selskap = SELSKAP.replace("bankinnskudd: 45000", "bankinnskudd: 65000").replace("annen_egenkapital: 15000", "annen_egenkapital: 35000");
    let vv = foer(2025, &selskap, &[("05-02", "Overføring til Kari Nordmann", -50_000)], None, "15000", &[("Overføring til Kari Nordmann", "nedbetaling", &[])]);
    let b = bygg(md(&vv), &selskap, 60_000);
    assert!(b.skattemelding.contains(HAR_YTELSE), "{}", b.skattemelding);
    assert_eq!(verdi(&b.naeringsspesifikasjon, "laanesaldoVedUtgangAvInntektsaar").as_deref(), Some("0"));
}

#[test]
fn uten_laan_er_det_ingen_ytelse_aa_oppgi() {
    let selskap = SELSKAP.replace("laan_fra_aksjonaer: 50000", "laan_fra_aksjonaer: 0").replace("annen_egenkapital: 15000", "annen_egenkapital: 65000");
    let b = bygg(md(&foer(2025, &selskap, &[], None, "45000", &[])), &selskap, 60_000);
    assert!(!b.skattemelding.contains(HAR_YTELSE) && !b.naeringsspesifikasjon.contains("andreForhold"), "{}", b.naeringsspesifikasjon);
}

fn noter(md: &str) -> &str {
    md.split_once("## Noter").unwrap().1.split_once("\n## Merknader").unwrap().0
}

#[test]
fn notene_nevner_ikke_en_eierpost_som_er_solgt() {
    let vv = alt_solgt(SELSKAP, &[]);
    assert!(!noter(md(&vv)).contains("Fjordheim") && !noter(md(&vv)).contains("Aksjer i andre selskap"), "{}", noter(md(&vv)));
    assert!(vv.merknader.iter().any(|m| m.contains("solgt_aar: 2025") && m.contains("Fjordheim Teknologi AS")), "{:?}", vv.merknader);
    assert!(kjerne::aksjeposter_31_12(md(&vv), SELSKAP).unwrap().is_empty());
}

#[test]
fn solgt_aar_beholder_aapningsbalansen_og_aaret_etter() {
    let selskap = SELSKAP.replace("    kostpris: 50000\n", "    kostpris: 50000\n    solgt_aar: 2025\n");
    assert_ne!(selskap, SELSKAP);
    let (uten, med) = (alt_solgt(SELSKAP, &[]), alt_solgt(&selskap, &[]));
    assert_eq!(md(&uten), md(&med), "å skrive salgsåret endrer ikke et år som er ført");
    // Året etter: posten er ute av notene og av valgene, og balansen går opp.
    let neste = foer(2026, &selskap, &[("12-30", "Renter", 100)], Some(md(&med)), "125100", &[]);
    assert!(!noter(md(&neste)).contains("Fjordheim"), "{}", noter(md(&neste)));
    assert!(spor::sjekk(md(&neste), Some(&Selskap::les(&selskap).unwrap())).unwrap().avvik.is_empty());
}

/// To poster av samme slag: en er solgt, den andre halvveis.
#[test]
fn delsalg_gir_kostprisen_som_er_igjen() {
    let selskap = SELSKAP.replace("annen_egenkapital: 15000", "annen_egenkapital: 45000") + "";
    let selskap = selskap.replace("    kostpris: 50000\n", "    kostpris: 50000\n  - selskap: \"Bekk Design AS\"\n    org_nummer: \"920000010\"\n    eierandel_prosent: 30\n    kostpris: 30000\n");
    let vv = foer(
        2025,
        &selskap,
        &[("06-10", "Oppgjør salg aksjer Fjordheim Teknologi AS", 80_000), ("07-10", "Oppgjør salg aksjer Bekk Design AS", 20_000)],
        None,
        "145000",
        &[SALG, ("Oppgjør salg aksjer Bekk Design AS", "salg", &[("slag", "tilknyttet"), ("kostpris", "12000")]), ("balanselinje-1", "ja", &[])],
    );
    let n = noter(md(&vv));
    assert!(n.contains("Bekk Design AS") && n.contains("18 000 kr") && !n.contains("Fjordheim") && !n.contains("30 000 kr, tilknyttet"), "{n}");
    assert_eq!(kjerne::aksjeposter_31_12(md(&vv), &selskap).unwrap(), ["Bekk Design AS"]);
    assert!(vv.merknader.iter().any(|m| m.contains("Bekk Design AS") && m.contains("18 000 kr") && m.contains("låst")), "{:?}", vv.merknader);
}

#[test]
fn eierposter_som_ikke_stemmer_med_balansen_gir_en_merknad() {
    // Solgt i 2025, men salgsåret er aldri skrevet inn.
    let fjor = alt_solgt(SELSKAP, &[]);
    let neste = foer(2026, SELSKAP, &[], Some(md(&fjor)), "125000", &[]);
    assert!(!noter(md(&neste)).contains("Fjordheim"), "{}", noter(md(&neste)));
    assert!(neste.merknader.iter().any(|m| m.contains("50 000 kr") && m.contains("solgt_aar")), "{:?}", neste.merknader);
    // To like store poster, og en del av den ene er solgt: kostprisen settes først ned når året er låst.
    let to = SELSKAP.replace("eierposter:\n", "eierposter:\n  - selskap: \"Bekk Design AS\"\n    org_nummer: \"987654322\"\n    eierandel_prosent: 25\n    kostpris: 50000\n");
    let s = Selskap::les(&to).unwrap();
    let to = to.replace(&format!("annen_egenkapital: {}", s.aapning.annen_ek / 100), &format!("annen_egenkapital: {}", s.aapning.annen_ek / 100 + 50_000));
    let del = foer(2025, &to, &[("06-10", "Oppgjør DNB Markets", 40_000)], None, "85000", &[("Oppgjør DNB Markets", "salg", &[("slag", "tilknyttet"), ("kostpris", "20000")])]);
    assert!(del.merknader.iter().any(|m| m.contains("setter du ned kostprisen når 2025 er låst, ikke før")), "{:?}", del.merknader);
    // Stemmer de, er det ingenting å si.
    let vanlig = foer(2025, SELSKAP, &[], None, "45000", &[]);
    assert!(noter(md(&vanlig)).contains("Fjordheim") && !vanlig.merknader.iter().any(|m| m.contains("solgt_aar")), "{:?}", vanlig.merknader);
}

/// Hva veiviseren gjør med én linje inn på kontoen: valget den tar selv, eller None når den spør.
fn tar_selv(tekst: &str) -> Option<String> {
    let bank = format!("dato,beskrivelse,belop\n2025-04-01,{tekst},400000\n");
    let mut g = Grunnlag { aar: 2025, selskap: Selskap::les(SELSKAP).unwrap(), bank: v::les_bankeksport(&bank, 2025).unwrap(), fjor_md: None, svar: Svarliste::default(), megler: None };
    for _ in 0..4 {
        let vv = v::kjor(&g).unwrap();
        if let Some(f) = vv.ferdige.iter().find(|f| f.id.starts_with("linje-")) {
            assert!(f.automatisk);
            return Some(f.utfall.clone());
        }
        let s = vv.neste.unwrap();
        if s.id.starts_with("linje-") {
            return None;
        }
        g.svar.legg_til(Svar::ny(&s, "ingen", &[]));
    }
    panic!("kom aldri til banklinja");
}

/// Et lån fra banken, eller andres tilbakebetaling, er ikke et lån fra eieren.
#[test]
fn et_laan_foeres_bare_uten_spoersmaal_naar_teksten_navngir_eieren() {
    for tekst in ["Lån DNB Bank ASA", "Tilbakebetaling lån fra Nordlys Eiendom", "Tilbakebetaling lån Kari Nordmann", "Utbetaling lån", "Lån fra Nordlys Eiendom AS", "Lån Meieriet Invest", "Lån DnB privatlån", "Lån Storebrand privat", "Nedbetaling lån Kari Nordmann", "Avdrag lån Kari Nordmann", "Innfrielse lån eier"] {
        assert_eq!(tar_selv(tekst), None, "{tekst}");
    }
    for tekst in ["Lån fra Kari Nordmann", "Lån fra eier", "Lån fra aksjonær"] {
        assert_eq!(tar_selv(tekst).as_deref(), Some("Lån fra aksjonær (innskudd)"), "{tekst}");
    }
}

/// Den vanlige bankeksporten har øre. Hver post rundes for seg, og balansen skal likevel gå opp.
#[test]
fn oere_i_tallene_stopper_ikke_skattemeldingen() {
    // Fjordheim (25 %) er tilknyttet selskap, med egen kode i næringsspesifikasjonen.
    let felles = |bank: &str, svar: &[(&str, &str, Felt)]| {
        let bank_oere = format!("dato,beskrivelse,belop\n2025-02-01,Gebyr,{bank}\n");
        let mut g = Grunnlag { aar: 2025, selskap: Selskap::les(SELSKAP).unwrap(), bank: v::les_bankeksport(&bank_oere, 2025).unwrap(), fjor_md: None, svar: Svarliste::default(), megler: None };
        for _ in 0..20 {
            let vv = v::kjor(&g).unwrap();
            let Some(s) = vv.neste.clone() else { return vv };
            assert!(s.feil.is_none(), "{}: {:?}", s.id, s.feil);
            let mitt = svar.iter().find(|(id, _, _)| s.id == *id && !g.svar.0.iter().any(|x| x.id == *id));
            let (valg, felt) = match (mitt, s.id.as_str()) {
                (Some((_, valg, felt)), _) => (*valg, felt.to_vec()),
                (None, "kontoer" | "utenfor_ekorn") => ("nei", vec![]),
            (None, "verdifall") => ("ja", vec![]),
                (None, "laan") => ("langsiktig", vec![]),
                (None, "ubetalte") if g.svar.0.iter().any(|x| x.id == "ubetalte") => ("ferdig", vec![]),
                (None, _) => ("ingen", vec![]),
            };
            g.svar.legg_til(Svar::ny(&s, valg, &felt));
        }
        panic!("veiviseren ble ikke ferdig");
    };
    let vv = felles("-250.40", &[("saldo", "oppgi", &[("belop", "44749.60")]), ("ubetalte", "legg_til", &[("leverandoer", "Tall AS"), ("fakturadato", "15.12.2025"), ("belop", "1000.40")])]);
    let config = d::config(md(&vv), SELSKAP, &ConfigInn { formuesverdi_aksjer: Some(0), ..Default::default() }).unwrap();
    let b = sm::bygg(&config, 123_456, None, false).unwrap();
    assert!(b.naeringsspesifikasjon.contains("<balansepoststype>1332<") || b.naeringsspesifikasjon.contains(">1332<"), "{}", b.naeringsspesifikasjon);

    // Årsregnskapet bygges av de samme tallene: summen er lik på begge sider, og Fjordheim
    // står på linja for tilknyttet selskap.
    let r = ekorn_core::innsending::config::les_aarsregnskap(&config).unwrap();
    let under = &ekorn_core::innsending::aarsregnskap::bygg_filer(&r, "2026-06-15", &mut || "rad".into())[1].1;
    let aarets = |tagg: &str| under.split_once(&format!("<{tagg}>")).and_then(|(_, r)| r.split_once("</aarets>")).and_then(|(v, _)| v.rsplit_once('>')).map(|(_, v)| v.to_string());
    let tall = |tagg: &str| aarets(tagg).unwrap().parse::<i64>().unwrap();
    assert_eq!(tall("sumEiendeler"), 94_750);
    assert_eq!(tall("sumEgenkapitalGjeld"), 94_750);
    assert_eq!(tall("sumEgenkapital") + tall("sumGjeld"), 94_750);
    assert_eq!(aarets("investeringTilknyttetSelskap").as_deref(), Some("50000"));
    assert!(!under.contains("investeringAksjerAndeler"), "{under}");
}

/// Eier 95 % av Fjordheim, som deler ut 1 000 000 og så selges.
fn datter_med_utbytte(selskap: &str, svar: &[(&str, &str, Felt)]) -> Veiviser {
    const SALG_DATTER: (&str, &str, Felt) = ("Oppgjør salg aksjer Fjordheim Teknologi AS", "salg", &[("slag", "datter"), ("kostpris", "50000")]);
    let mut alle = vec![SALG_DATTER];
    alle.extend_from_slice(svar);
    foer(2025, selskap, &[("05-02", "Utbytte Fjordheim Teknologi AS", 1_000_000), ("11-10", "Oppgjør salg aksjer Fjordheim Teknologi AS", 80_000)], None, "1125000", &alle)
}

fn datter() -> String {
    let selskap = SELSKAP.replace("eierandel_prosent: 25", "eierandel_prosent: 95");
    assert_ne!(selskap, SELSKAP);
    selskap
}

/// Skatteloven § 2-38 sjette ledd c og § 10-4: mer enn 90 % må eies ved utgangen av året.
#[test]
fn utbytte_fra_en_datter_som_er_solgt_i_aaret_faar_sjablonen() {
    let solgt = datter_med_utbytte(&datter(), &[("konsern-0", "nei", &[])]);
    assert!(md(&solgt).contains("| Betalbar skatt | 6 600 |"), "3 % av 1 000 000, 22 %: {}", md(&solgt));
    assert!(md(&solgt).contains("(90 %, eide ikke mer 31.12)"), "{}", md(&solgt));
    assert!(spor::sjekk(md(&solgt), Some(&Selskap::les(&datter()).unwrap())).unwrap().avvik.is_empty());
    assert_eq!(bygg(md(&solgt), &datter(), 0).beregning.beregnet_skatt, 6_600.0);

    let beholdt = datter_med_utbytte(&datter(), &[("konsern-0", "ja", &[])]);
    assert!(md(&beholdt).contains("| Betalbar skatt | 0 |"), "{}", md(&beholdt));
}

#[test]
fn eierandelen_31_12_spoerres_det_bare_om_naar_den_kan_vaere_endret() {
    // Ingen salg: 95 % hele året, og intet spørsmål. foer() ville stoppet på et ubesvart.
    let vv = foer(2025, &datter(), &[("05-02", "Utbytte Fjordheim Teknologi AS", 1_000_000)], None, "1045000", &[]);
    assert!(md(&vv).contains("| Betalbar skatt | 0 |"));
}

/// Utdeling ved likvidasjon er oppgjør for aksjene (skatteloven § 10-37), ikke vanlig utbytte.
#[test]
fn likvidasjonsutbytte_og_tilbakefoert_utbytte_foeres_ikke_av_seg_selv() {
    for tekst in ["Likvidasjonsutbytte Fjordheim Teknologi AS", "Tilbakeføring utbytte Fjordheim Teknologi AS", "Utbytte ved oppløsning Fjordheim Teknologi AS", "Utbytte oppløst selskap Fjordheim Teknologi AS", "Sluttutbytte Fjordheim Teknologi AS", "Utbytte Fjordheim Teknologi AS u.avvikl.", "Utbytte Fjordheim Teknologi AS under likvid."] {
        assert_eq!(tar_selv(tekst), None, "{tekst}");
    }
    assert!(tar_selv("Utbytte Fjordheim Teknologi AS").is_some());
}

/// Solgt i 2024, utbytte i 2025: selskapet eide ingenting 31.12.2025, så fritaket er ikke fullt.
#[test]
fn utbytte_fra_en_datter_som_ble_solgt_et_tidligere_aar_foeres_ikke_av_seg_selv() {
    let solgt = foer(2024, &datter(), &[("11-10", "Oppgjør salg aksjer Fjordheim Teknologi AS", 80_000)], None, "125000", &[("Oppgjør salg aksjer Fjordheim Teknologi AS", "salg", &[("slag", "datter"), ("kostpris", "50000")])]);
    let selskap = datter().replace("    # solgt_aar: 2025", "    solgt_aar: 2024");
    assert_ne!(selskap, datter());
    // foer() stopper på en ubesvart linje, så svaret under er brukt.
    let vv = foer(2025, &selskap, &[("02-10", "Utbytte Fjordheim Teknologi AS", 1_000_000)], Some(md(&solgt)), "1125000", &[("Utbytte Fjordheim Teknologi AS", "utbytte:0", &[])]);
    assert!(vv.ferdige.iter().any(|f| f.id.starts_with("linje-") && !f.automatisk), "eieren er spurt");
    assert!(md(&vv).contains("| Betalbar skatt | 6 600 |"), "3 % av 1 000 000, 22 %: {}", md(&vv));
    assert!(md(&vv).contains("(90 %, eide ikke mer 31.12)"), "{}", md(&vv));
}

/// Salgsåret på en liten post kan ikke endre eierandelen i et annet selskap.
#[test]
fn salgsaaret_paa_en_annen_post_gjoer_ikke_et_ferdig_aar_ugyldig() {
    let to = datter().replace("eierposter:\n", "eierposter:\n  - selskap: \"Bekk Design AS\"\n    org_nummer: \"987654322\"\n    eierandel_prosent: 15\n    kostpris: 0\n");
    assert_ne!(to, datter());
    let linjer = [("05-02", "Utbytte Fjordheim Teknologi AS", 1_000_000)];
    let foer_ = foer(2025, &to, &linjer, None, "1045000", &[]);
    let merket = to.replace("    kostpris: 0\n", "    kostpris: 0\n    solgt_aar: 2025\n");
    let etter = foer(2025, &merket, &linjer, None, "1045000", &[]);
    assert!(md(&foer_).contains("| Betalbar skatt | 0 |") && md(&etter).contains("| Betalbar skatt | 0 |"));
}

/// Et svar om et salg som ikke lenger står i banken, brukes ikke til noe.
#[test]
fn et_salg_som_er_borte_fra_banken_gir_ikke_sjablonen() {
    let selskap = Selskap::les(&datter()).unwrap();
    let hode = "dato,beskrivelse,belop\n2025-05-02,Utbytte Fjordheim Teknologi AS,1000000\n";
    let med = v::les_bankeksport(&format!("{hode}2025-11-10,Oppgjør salg aksjer Fjordheim Teknologi AS,80000\n"), 2025).unwrap();
    let mut g = Grunnlag { aar: 2025, selskap, bank: med, fjor_md: None, svar: Svarliste::default(), megler: None };
    let svar = |g: &mut Grunnlag, saldo: &str| loop {
        let vv = v::kjor(g).unwrap();
        let Some(s) = vv.neste.clone() else { return vv };
        assert!(s.feil.is_none(), "{:?}", s.feil);
        let (valg, felt): (&str, Vec<(&str, &str)>) = match s.id.as_str() {
            "kontoer" | "utenfor_ekorn" | "konsern-0" => ("nei", vec![]),
            "verdifall" => ("ja", vec![]),
            "laan" => ("langsiktig", vec![]),
            "saldo" => ("oppgi", vec![("belop", saldo)]),
            "rentebegrensning" => ("annet", vec![("navn", "Konsernregnskap AS"), ("org_nummer", "911111128")]),
            id if id.starts_with("linje-") => ("salg", vec![("slag", "datter"), ("kostpris", "50000")]),
            _ => ("ingen", vec![]),
        };
        g.svar.legg_til(Svar::ny(&s, valg, &felt));
    };
    assert!(md(&svar(&mut g, "1125000")).contains("| Betalbar skatt | 6 600 |"));
    g.bank = v::les_bankeksport(hode, 2025).unwrap();
    g.svar.0.retain(|s| s.id != "saldo");
    assert!(md(&svar(&mut g, "1045000")).contains("| Betalbar skatt | 0 |"));
}

const UTEN_EIERPOSTER: &str = "selskap:\n  navn: \"Test Holding AS\"\n  org_nummer: \"123456785\"\n  aksjekapital: 30000\n  stiftelsesaar: 2020\naapningsbalanse:\n  bankinnskudd: 100000\n  annen_egenkapital: 70000\n";

#[test]
fn utbytte_som_er_betalt_i_aaret_nevnes_naar_styret_spoerres_om_et_nytt() {
    let svar: &[(&str, &str, Felt)] = &[("Utbytte til eier", "vedtatt", &[("vedtaksdato", "2025-05-20"), ("slag", "ordinaert"), ("fjor_godkjent", "2025-05-20")])];
    let vv = foer(2025, UTEN_EIERPOSTER, &[("06-10", "Utbytte til eier", -20_000)], None, "80000", svar);
    let s = vv.ferdige.iter().find(|f| f.id == "utbytte").and_then(|f| f.spoersmaal.clone()).unwrap();
    assert!(s.hjelp.iter().any(|h| h.contains("alt ført") && h.contains("20 000")), "{:?}", s.hjelp);
    let uten = foer(2025, UTEN_EIERPOSTER, &[("06-10", "Gebyr", -100)], None, "99900", &[]);
    let s = uten.ferdige.iter().find(|f| f.id == "utbytte").and_then(|f| f.spoersmaal.clone()).unwrap();
    assert!(!s.hjelp.iter().any(|h| h.contains("alt ført")), "{:?}", s.hjelp);
}

#[test]
fn et_forslag_banken_ikke_dekker_gir_en_merknad() {
    let foreslaa = |belop: &'static str| -> String {
        let felt: Felt = match belop { "1000" => &[("belop", "1000")], _ => &[("belop", "70000")] };
        foer(2025, UTEN_EIERPOSTER, &[("06-10", "Kjøp av aksjer i Nord AS", -60_000)], None, "40000", &[("Kjøp av aksjer i Nord AS", "kjop", &[("slag", "andre")]), ("utbytte", "belop", felt)]).merknader.join("\n")
    };
    assert!(foreslaa("70000").contains("Hvordan skal det betales"), "{}", foreslaa("70000"));
    assert!(!foreslaa("1000").contains("Hvordan skal det betales"));
}

#[test]
fn negativ_egenkapital_gir_beskjed_om_styrets_plikt() {
    let selskap = UTEN_EIERPOSTER.replace("annen_egenkapital: 70000", "annen_egenkapital: -50000\n  laan_fra_aksjonaer: 120000");
    let vv = foer(2025, &selskap, &[("06-10", "Gebyr", -100)], None, "99900", &[]);
    assert!(vv.merknader.iter().any(|m| m.contains("§ 3-5")), "{:?}", vv.merknader);
    let frisk = foer(2025, UTEN_EIERPOSTER, &[("06-10", "Gebyr", -100)], None, "99900", &[]);
    assert!(!frisk.merknader.iter().any(|m| m.contains("§ 3-5")), "{:?}", frisk.merknader);
}

#[test]
fn fondsandeler_og_penger_til_en_megler_er_ikke_kjoep_av_aksjer() {
    for (tekst, valg, grunn) in [("Kjøp KLP Obligasjon fond", "fond", "§ 10-20"), ("Overføring Nordnet", "megler", "megler")] {
        let vv = foer(2025, UTEN_EIERPOSTER, &[("06-10", tekst, -60_000)], None, "40000", &[(tekst, valg, &[])]);
        let u = vv.utenfor.unwrap_or_else(|| panic!("{valg} skal stoppe året"));
        assert!(u.contains(grunn), "{u}");
        assert!(vv.regnskap_md.is_none());
    }
}

#[test]
fn teksten_om_et_fond_gir_beskjed_baade_inn_og_ut() {
    for (linje, belop) in [("Innløsning KLP Obligasjon fond", 60_000), ("Kjøp KLP Obligasjon fond", -60_000)] {
        let bank = format!("dato,beskrivelse,belop\n2025-06-10,{linje},{belop}\n");
        let mut g = Grunnlag { aar: 2025, selskap: Selskap::les(UTEN_EIERPOSTER).unwrap(), bank: v::les_bankeksport(&bank, 2025).unwrap(), fjor_md: None, svar: Svarliste::default(), megler: None };
        let s = loop {
            let s = v::kjor(&g).unwrap().neste.unwrap();
            if s.tekst.contains(linje) {
                break s;
            }
            let (valg, felt): (&str, &[(&str, &str)]) = if s.id == "fremfoert_kontroll" { ("stemmer", &[]) } else { ("ingen", &[]) };
            g.svar.legg_til(v::Svar::ny(&s, valg, felt));
        };
        assert!(s.hjelp.iter().any(|h| h.contains("fond")), "{linje}: {:?}", s.hjelp);
    }
}
