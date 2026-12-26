//! Feil en eier lett gjør, og det Ekorn sier før de blir til feil i skatten.

use ekorn_core::spor::Selskap;
use ekorn_core::veiviser::{self as v, Grunnlag, Spoersmaal, Svar, Svarliste};

const SELSKAP: &str = include_str!("../../../selskap.example.yaml");

fn grunnlag(tekst: &str, belop: i64) -> Grunnlag {
    let bank = format!("dato,beskrivelse,belop\n2025-06-10,{tekst},{belop}\n");
    Grunnlag { aar: 2025, selskap: Selskap::les(SELSKAP).unwrap(), bank: v::les_bankeksport(&bank, 2025).unwrap(), fjor_md: None, svar: Svarliste::default(), megler: None }
}

/// Spørsmålet om banklinja, og grunnlaget slik det er når det stilles.
fn spoersmaal(tekst: &str, belop: i64) -> (Grunnlag, Spoersmaal) {
    let mut g = grunnlag(tekst, belop);
    for _ in 0..10 {
        let s = v::kjor(&g).unwrap().neste.expect("et spørsmål");
        if s.tekst.contains(tekst) {
            return (g, s);
        }
        let valg = if s.id == "fremfoert_kontroll" { "stemmer" } else { "ingen" };
        g.svar.legg_til(Svar::ny(&s, valg, &[]));
    }
    panic!("linja ble ikke spurt om");
}

/// Flagget linja får når eieren svarer `valg`.
fn flagg(mut g: Grunnlag, s: &Spoersmaal, valg: &str) -> String {
    g.svar.legg_til(Svar::ny(s, valg, &[]));
    let vv = v::kjor(&g).unwrap();
    vv.ferdige.iter().find(|f| f.id == s.id).and_then(|f| f.flagg.clone()).unwrap_or_default()
}

#[test]
fn penger_til_eieren_er_bare_en_kostnad_som_utlegg() {
    let (g, s) = spoersmaal("Overføring til Kari Nordmann", -6_000);
    let kostnad = s.valg.iter().find(|v| v.id == "kostnad").unwrap();
    assert!(kostnad.tekst.contains("kvittering"), "{}", kostnad.tekst);
    assert!(s.valg.iter().any(|v| v.id == "loenn" && v.utenfor));
    let f = flagg(g, &s, "kostnad");
    assert!(f.contains("Pengene gikk til eieren"), "{f}");
}

#[test]
fn en_faktura_er_ikke_utbytte_selv_om_betaleren_staar_paa_lista() {
    let (g, s) = spoersmaal("Fjordheim Teknologi AS faktura 1002", 100_000);
    let hjelp = s.hjelp.join(" ");
    assert!(hjelp.contains("skattepliktig") && !hjelp.contains("tyder på utbytte"), "{hjelp}");
    let utbytte = s.valg.iter().find(|v| v.id.starts_with("utbytte:")).unwrap().id.clone();
    let f = flagg(g, &s, &utbytte);
    assert!(f.contains("arbeid, leie"), "{f}");
}

#[test]
fn utbytte_foeres_fortsatt_uten_spoersmaal() {
    let mut g = grunnlag("Utbytte Fjordheim Teknologi AS", 100_000);
    for _ in 0..4 {
        let s = v::kjor(&g).unwrap().neste.expect("årsslutten gjenstår");
        assert!(!s.tekst.contains("Utbytte Fjordheim"), "{}", s.tekst);
        let valg = match s.id.as_str() { "fremfoert_kontroll" => "stemmer", "kontoer" | "utenfor_ekorn" => "nei", "verdifall" => "ja", "fremfoert" | "fjor" => "ingen", _ => break };
        g.svar.legg_til(Svar::ny(&s, valg, &[]));
    }
}

/// Et beløp i selskap.yaml skrevet med mellomrom, «kr», komma eller punktum som tusenskille ble
/// lest som 0 eller som en tusendel, uten et ord. Nå stopper Ekorn og navngir feltet.
#[test]
fn et_tall_i_selskap_yaml_som_ikke_kan_leses_stopper_med_feltets_navn() {
    for (fra, til, felt) in [
        ("bankinnskudd: 45000 ", "bankinnskudd: 45 000 ", "aapningsbalanse.bankinnskudd"),
        ("bankinnskudd: 45000 ", "bankinnskudd: 45000 kr ", "aapningsbalanse.bankinnskudd"),
        ("bankinnskudd: 45000 ", "bankinnskudd: 45000,50 ", "aapningsbalanse.bankinnskudd"),
        ("bankinnskudd: 45000 ", "bankinnskudd: 45.000 ", "aapningsbalanse.bankinnskudd"),
        ("aksjekapital: 30000 ", "aksjekapital: 30.000 ", "selskap.aksjekapital"),
        ("kostpris: 50000", "kostpris: 50 000", "kostpris"),
        ("eierandel_prosent: 25", "eierandel_prosent: 25 %", "eierandel_prosent"),
        ("eierandel_prosent: 25", "eierandel_prosent: 25,0", "eierandel_prosent"),
    ] {
        assert!(SELSKAP.contains(fra), "{fra}");
        let e = Selskap::les(&SELSKAP.replace(fra, til)).expect_err(til);
        assert!(e.contains(felt), "{til}: {e}");
        assert!(e.contains("Fjordheim Teknologi AS") || !felt.contains("pris") && !felt.contains("prosent"), "{til}: {e}");
    }
    // Øre med punktum, negative tall og en prosent med desimaler leses som før.
    let s = Selskap::les(&SELSKAP.replace("bankinnskudd: 45000 ", "bankinnskudd: 45000.50 ").replace("annen_egenkapital: 15000 ", "annen_egenkapital: -15000 ").replace("eierandel_prosent: 25", "eierandel_prosent: 33.333")).unwrap();
    assert_eq!((s.aapning.bank, s.aapning.annen_ek), (4_500_050, -1_500_000));
}

/// Feil innrykk i selskap.yaml: meldingen sier hvilken linje, ikke bare det YAML-leseren sier.
#[test]
fn en_selskap_yaml_med_feil_innrykk_sier_hvilken_linje() {
    let e = Selskap::les(&SELSKAP.replace("  aksjekapital: 30000", "      aksjekapital: 30000")).unwrap_err();
    assert!(e.contains("linje 21"), "{e}");
}

/// Et konsernbidrag er skattepliktig fullt ut for mottakeren, og er ikke utbytte
/// (skatteloven § 10-3). Ekorn fører det ikke, og sier fra når det blir svart som utbytte.
#[test]
fn et_konsernbidrag_er_ikke_utbytte() {
    let (g, s) = spoersmaal("Konsernbidrag Fjordheim Teknologi AS", 1_000_000);
    let hjelp = s.hjelp.join(" ");
    assert!(hjelp.contains("konsernbidrag") && hjelp.contains("skattepliktig") && !hjelp.contains("tyder på utbytte"), "{hjelp}");
    assert!(s.lov.iter().any(|l| l == "sktl 10-3"), "{:?}", s.lov);
    let utbytte = s.valg.iter().find(|v| v.id.starts_with("utbytte:")).unwrap().id.clone();
    let f = flagg(g, &s, &utbytte);
    assert!(f.contains("et konsernbidrag"), "{f}");
}

/// Penger tilbake av innbetalt kapital fra et selskap dere eier aksjer i, er ikke utbytte
/// (skatteloven § 10-11 annet ledd). Ekorn fører det ikke.
#[test]
fn tilbakebetalt_kapital_fra_en_eierpost_er_ikke_utbytte() {
    for tekst in ["Kapitalnedsettelse Fjordheim Teknologi AS", "Tilbakebetaling overkurs Fjordheim Teknologi AS", "Fjordheim Teknologi AS tilbakebetaling av innbetalt kapital"] {
        let (g, s) = spoersmaal(tekst, 100_000);
        let hjelp = s.hjelp.join(" ");
        assert!(hjelp.contains("innbetalt kapital") && hjelp.contains("ikke utbytte") && !hjelp.contains("tyder på utbytte") && !hjelp.contains("kapitalforhøyelse"), "{tekst}: {hjelp}");
        assert!(s.lov.iter().any(|l| l == "sktl 10-11"), "{:?}", s.lov);
        let utbytte = s.valg.iter().find(|v| v.id.starts_with("utbytte:")).unwrap().id.clone();
        let f = flagg(g, &s, &utbytte);
        assert!(f.contains("innbetalt kapital"), "{tekst}: {f}");
    }
}

/// Et honorar eller lønn til en annen enn eieren er utenfor et passivt holdingselskap:
/// valget som stopper året, finnes også da.
#[test]
fn styrehonorar_til_en_annen_enn_eieren_kan_stoppe_aaret() {
    let (g, s) = spoersmaal("Styrehonorar Per Hansen", -20_000);
    assert!(s.valg.iter().any(|v| v.id == "loenn_annen" && v.utenfor), "{:?}", s.valg.iter().map(|v| &v.id).collect::<Vec<_>>());
    let hjelp = s.hjelp.join(" ");
    assert!(hjelp.contains("lønn eller honorar"), "{hjelp}");
    let f = flagg(g, &s, "kostnad");
    assert!(f.contains("lønn eller honorar"), "{f}");
}
