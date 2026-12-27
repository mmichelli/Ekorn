//! Feil som ga et galt regnskap uten et ord, funnet da hele løpet ble gått gjennom før 2.0.0.

use ekorn_core::spor::Selskap;
use ekorn_core::veiviser::{self as v, Grunnlag, Spoersmaal, Svar, Svarliste, Veiviser};

const SELSKAP: &str = include_str!("../../../selskap.example.yaml");
/// Fjordheim er kjøpt i 2025, og selskapet hadde 95 000 i banken 01.01.
fn kjopt_i_aar() -> String {
    let s = bytt(SELSKAP, "kostpris: 50000", "kostpris: 50000\n    kjopt_aar: 2025");
    bytt(&s, "bankinnskudd: 45000 ", "bankinnskudd: 95000 ")
}

fn bytt(s: &str, fra: &str, til: &str) -> String {
    assert_eq!(s.matches(fra).count(), 1, "{fra}");
    s.replace(fra, til)
}

fn grunnlag(selskap: &str, linjer: &[(&str, i64)]) -> Grunnlag {
    let bank = linjer.iter().enumerate().fold("dato,beskrivelse,belop\n".to_string(), |b, (i, (t, belop))| b + &format!("2025-06-{:02},{t},{belop}\n", i + 1));
    Grunnlag { aar: 2025, selskap: Selskap::les(selskap).unwrap(), bank: v::les_bankeksport(&bank, 2025).unwrap(), fjor_md: None, svar: Svarliste::default(), megler: None }
}

/// Svarer til spørsmålet `stopp` gjelder, eller til veiviseren er ferdig. `svar` går foran.
fn til(g: &mut Grunnlag, stopp: impl Fn(&Spoersmaal) -> bool, svar: &[(&str, &str, &[(&str, &str)])]) -> Veiviser {
    for _ in 0..25 {
        let vv = v::kjor(g).unwrap();
        let Some(s) = vv.neste.clone() else { return vv };
        if stopp(&s) || s.feil.is_some() {
            return vv;
        }
        let (valg, felt): (&str, &[(&str, &str)]) = match svar.iter().find(|(id, _, _)| s.id == *id || s.tekst.contains(id)) {
            Some((_, valg, felt)) => (valg, felt),
            None => match s.id.as_str() {
                "fremfoert_kontroll" => ("stemmer", &[]),
                "kontoer" | "utenfor_ekorn" => ("nei", &[]),
                "verdifall" => ("ja", &[]),
                "laan" => ("langsiktig", &[]),
                _ => ("ingen", &[]),
            },
        };
        g.svar.legg_til(Svar::ny(&s, valg, felt));
    }
    panic!("veiviseren ble ikke ferdig");
}

fn linja(tekst: &'static str) -> impl Fn(&Spoersmaal) -> bool {
    move |s| s.tekst.contains(tekst)
}

fn flagg(g: &Grunnlag, tekst: &str) -> String {
    v::kjor(g).unwrap().ferdige.iter().find(|f| f.tittel.contains(tekst) || f.linje.as_ref().is_some_and(|l| l.beskrivelse.contains(tekst))).and_then(|f| f.flagg.clone()).unwrap_or_default()
}

/// Aksjer ført som en kostnad gir et skattemessig underskudd selskapet ikke har.
#[test]
fn et_aksjekjoep_kan_ikke_foeres_som_en_kostnad() {
    let mut g = grunnlag(&kjopt_i_aar(), &[("Kjøp av aksjer Fjordheim Teknologi AS", -50_000)]);
    let s = til(&mut g, linja("Kjøp av aksjer"), &[]).neste.unwrap();
    assert_eq!(s.valg[0].id, "kjop", "{:?}", s.valg.iter().map(|v| &v.id).collect::<Vec<_>>());
    for id in ["kostnad", "kostnad_uten_fradrag"] {
        let sperret = s.valg.iter().find(|v| v.id == id).unwrap().sperret.clone().unwrap_or_default();
        assert!(sperret.contains("Fjordheim Teknologi AS") && sperret.contains("50 000 kr"), "{id}: {sperret}");
    }
    // Uten eierposten i selskap.yaml vet ikke Ekorn sikkert, men sier fra.
    let mut g = grunnlag(SELSKAP, &[("Aksjekjøp Nordlys AS", -20_000)]);
    let s = til(&mut g, linja("Aksjekjøp"), &[]).neste.unwrap();
    assert_eq!(s.valg[0].id, "kjop");
    g.svar.legg_til(Svar::ny(&s, "kostnad", &[]));
    let f = flagg(&g, "Aksjekjøp");
    assert!(f.contains("kjøp av aksjer"), "{f}");
}

/// Et varekjøp eller en regning fra et selskap dere eier, er fortsatt en kostnad.
#[test]
fn et_varekjoep_er_ikke_et_aksjekjoep() {
    let mut g = grunnlag(&kjopt_i_aar(), &[("Varekjøp Clas Ohlson", -400), ("Fjordheim Teknologi AS faktura 12", -3_000)]);
    for tekst in ["Varekjøp", "faktura 12"] {
        let s = til(&mut g, |s| s.tekst.contains(tekst), &[]).neste.unwrap();
        assert!(s.valg.iter().find(|v| v.id == "kostnad").unwrap().sperret.is_none(), "{tekst}");
        g.svar.legg_til(Svar::ny(&s, "kostnad", &[]));
        assert_eq!(flagg(&g, tekst), "", "{tekst}");
    }
}

fn med_gjeld(lev: i64) -> String {
    let s = bytt(SELSKAP, "bankinnskudd: 45000 ", &format!("bankinnskudd: {} ", 45_000 + lev));
    let linje = s.lines().find(|l| l.trim_start().starts_with("leverandoergjeld:")).expect("leverandoergjeld i malen").to_string();
    let innrykk = &linje[..linje.len() - linje.trim_start().len()];
    s.replace(&linje, &format!("{innrykk}leverandoergjeld: {lev}"))
}

/// Regningen fra i fjor ble en kostnad i fjor. Føres betalingen som en kostnad, trekkes den fra to ganger.
#[test]
fn fjoraarets_regning_foeres_ikke_som_en_kostnad_igjen() {
    let mut g = grunnlag(&med_gjeld(6_250), &[("Regnskapskontoret AS", -6_250)]);
    let s = til(&mut g, linja("Regnskapskontoret"), &[]).neste.unwrap();
    assert_eq!(s.valg[0].id, "leverandor");
    g.svar.legg_til(Svar::ny(&s, "kostnad", &[]));
    let f = flagg(&g, "Regnskapskontoret");
    assert!(f.contains("ubetalt") && f.contains("i fjor"), "{f}");
    // Gjelden står igjen, så Ekorn spør om den før året er ferdig.
    let s = til(&mut g, |s| s.id == "gammel_leverandoergjeld", &[("saldo", "oppgi", &[("belop", "45000")])]).neste.unwrap();
    assert!(s.tekst.contains("6 250 kr"), "{}", s.tekst);
    let mut betalt = g.clone();
    betalt.svar.legg_til(Svar::ny(&s, "betalt", &[]));
    let igjen = v::kjor(&betalt).unwrap().neste.unwrap();
    assert!(igjen.id == s.id && igjen.feil.unwrap().contains("to ganger"));
    g.svar.legg_til(Svar::ny(&s, "ubetalt", &[]));
    assert!(til(&mut g, |_| false, &[]).regnskap_md.is_some());
}

#[test]
fn uten_gammel_gjeld_spoerres_det_ikke_om_den() {
    let mut g = grunnlag(&med_gjeld(6_250), &[("Regnskapskontoret AS", -6_250)]);
    let vv = til(&mut g, |s| s.id == "gammel_leverandoergjeld", &[("Regnskapskontoret", "leverandor", &[]), ("saldo", "oppgi", &[("belop", "45000")])]);
    assert!(vv.neste.is_none() && vv.regnskap_md.is_some(), "{:?}", vv.neste.map(|s| s.id));
}

fn nystiftet() -> String {
    let s = SELSKAP.lines().filter(|l| !l.trim_start().starts_with("stiftelsesaar:")).collect::<Vec<_>>().join("\n") + "\n";
    let s = bytt(&s, "  aksjekapital: 30000", "  stiftelsesaar: 2025\n  aksjekapital: 30000");
    let s = bytt(&s, "bankinnskudd: 45000 ", "bankinnskudd: 30000 ");
    let s = bytt(&s, "annen_egenkapital: 15000 ", "annen_egenkapital: 0 ");
    let s = bytt(&s, "laan_fra_aksjonaer: 50000 ", "laan_fra_aksjonaer: 0 ");
    bytt(&s, "kostpris: 50000", "kostpris: 50000\n    kjopt_aar: 2026")
}

/// Innskuddet fra stiftelsen står i åpningsbalansen, og kommer inn på kontoen i den samme fila.
#[test]
fn aksjekapitalen_fra_stiftelsen_foeres_en_gang() {
    let mut g = grunnlag(&nystiftet(), &[("Innskudd aksjekapital", 30_000), ("Gebyr", -100)]);
    let s = til(&mut g, linja("Innskudd aksjekapital"), &[]).neste.unwrap();
    assert_eq!(s.valg[0].id, "stiftelse", "{:?}", s.valg.iter().map(|v| &v.id).collect::<Vec<_>>());
    let vv = til(&mut g, |_| false, &[("Innskudd aksjekapital", "stiftelse", &[]), ("saldo", "oppgi", &[("belop", "29900")])]);
    let md = vv.regnskap_md.unwrap_or_else(|| panic!("{:?} {:?}", vv.neste.map(|s| (s.id, s.feil)), vv.utenfor));
    assert!(md.contains("29 900"), "{md}");
    assert!(md.contains("Innskudd aksjekapital"), "linja er nevnt i regnskapet: {md}");
    let sjekk = ekorn_core::spor::sjekk(&md, Some(&g.selskap)).unwrap();
    assert!(sjekk.avvik.is_empty(), "{:?}", sjekk.avvik);
}

/// Mer enn det som står i åpningsbalansen, kan ikke være innskuddet fra stiftelsen, og et
/// selskap som er stiftet før, får ikke valget.
#[test]
fn stiftelsen_dekker_bare_det_som_staar_i_aapningsbalansen() {
    let mut g = grunnlag(&nystiftet(), &[("Innskudd aksjekapital", 30_000), ("Innskudd aksjekapital 2", 30_000)]);
    let s = til(&mut g, linja("aksjekapital 2"), &[("Innskudd aksjekapital»", "stiftelse", &[])]).neste.unwrap();
    g.svar.legg_til(Svar::ny(&s, "stiftelse", &[]));
    let igjen = v::kjor(&g).unwrap().neste.unwrap();
    assert!(igjen.id == s.id && igjen.feil.as_deref().is_some_and(|f| f.contains("60 000 kr")), "{:?}", igjen.feil);
    let mut g = grunnlag(SELSKAP, &[("Innskudd aksjekapital", 30_000)]);
    let s = til(&mut g, linja("Innskudd aksjekapital"), &[]).neste.unwrap();
    assert!(s.valg.iter().all(|v| v.id != "stiftelse"));
}

fn med_skatt(skatt: i64) -> String {
    let s = bytt(SELSKAP, "bankinnskudd: 45000 ", &format!("bankinnskudd: {} ", 45_000 + skatt));
    let linje = s.lines().find(|l| l.trim_start().starts_with("betalbar_skatt:")).expect("betalbar_skatt i malen").to_string();
    let innrykk = &linje[..linje.len() - linje.trim_start().len()];
    s.replace(&linje, &format!("{innrykk}betalbar_skatt: {skatt}"))
}

/// Et selskap som skylder skatt for i fjor, hadde overskudd, og har brukt opp underskuddet sitt.
#[test]
fn betalbar_skatt_og_underskudd_i_fjor_spoerres_om() {
    let mut g = grunnlag(&med_skatt(2_200), &[("Gebyr", -100)]);
    let underskudd: &[(&str, &str, &[(&str, &str)])] = &[("fremfoert", "oppgi", &[("belop", "12500")])];
    let s = til(&mut g, |s| s.id == "skatt_og_underskudd", underskudd).neste.unwrap();
    assert!(s.tekst.contains("2 200 kr") && s.tekst.contains("12 500 kr"), "{}", s.tekst);
    let mut feil = g.clone();
    feil.svar.legg_til(Svar::ny(&s, "ikke_underskudd", &[]));
    let vv = v::kjor(&feil).unwrap();
    assert!(vv.bilag.iter().any(|b| b.gjelder.contains("Fremførbart underskudd") && b.gjelder.contains("(0 kr)")) || vv.neste.is_some_and(|s| s.id == "fjor"));
    g.svar.legg_til(Svar::ny(&s, "stemmer", &[]));
    assert_ne!(v::kjor(&g).unwrap().neste.unwrap().id, "skatt_og_underskudd");
}

/// Skylder selskapet skatt for i fjor, sto det en skattekostnad i fjorårets resultat.
#[test]
fn betalbar_skatt_uten_skattekostnad_i_fjor_stopper() {
    let mut g = grunnlag(&med_skatt(2_200), &[("Gebyr", -100)]);
    let s = til(&mut g, |s| s.id == "fjor", &[]).neste.unwrap();
    g.svar.legg_til(Svar::ny(&s, "tall", &[("andre_finansinntekter", "10000")]));
    let igjen = v::kjor(&g).unwrap().neste.unwrap();
    assert!(igjen.id == "fjor" && igjen.feil.as_deref().is_some_and(|f| f.contains("2 200 kr") && f.contains("Skattekostnad")), "{:?}", igjen.feil);
    g.svar.legg_til(Svar::ny(&s, "tall", &[("andre_finansinntekter", "10000"), ("skattekostnad", "2200")]));
    assert_ne!(v::kjor(&g).unwrap().neste.unwrap().id, "fjor");
}

/// De svarene som passer teksten, står først, og Ekorn sier hvor mange de er.
#[test]
fn svarene_som_passer_staar_foerst() {
    for (tekst, foerst) in [("Ukjent AS", "kostnad"), ("Skatteetaten", "skatt_forskudd"), ("Aksjekjøp Nordlys AS", "kjop")] {
        let mut g = grunnlag(SELSKAP, &[(tekst, -900)]);
        let s = til(&mut g, linja(tekst), &[]).neste.unwrap();
        assert_eq!(s.valg[0].id, foerst, "{tekst}: {:?}", s.valg.iter().map(|v| &v.id).collect::<Vec<_>>());
        assert!((1..=6).contains(&s.vanlige) && s.valg.len() > s.vanlige, "{tekst}: {} av {}", s.vanlige, s.valg.len());
        assert!(!s.hjelp.join(" ").contains("tilleggsutbytte"), "{tekst}: hjelpen om utbytte gjelder ikke denne linja");
    }
}

/// «Noe annet» stopper året. Renter til Skatteetaten har egne svar.
#[test]
fn et_gebyr_til_det_offentlige_viser_til_svarene_som_finnes() {
    let mut g = grunnlag(SELSKAP, &[("Skatteetaten", -900)]);
    let s = til(&mut g, linja("Skatteetaten"), &[]).neste.unwrap();
    g.svar.legg_til(Svar::ny(&s, "kostnad", &[]));
    let f = flagg(&g, "Skatteetaten");
    assert!(f.contains("Forsinkelsesrenter til Skatteetaten") && !f.contains("Noe annet"), "{f}");
}

fn mappe(selskap: &str) -> tempfile::TempDir {
    let t = tempfile::tempdir().unwrap();
    std::fs::write(t.path().join("selskap.yaml"), selskap).unwrap();
    t
}

/// Går ikke åpningsbalansen opp, sier Ekorn hva forskjellen er, og hva den ligner på.
#[test]
fn en_aapningsbalanse_som_ikke_gaar_opp_sier_hva_forskjellen_ligner_paa() {
    // Aksjene er kjøpt i 2025, men står uten kjøpsår: pengene er fortsatt i banken 01.01.
    let t = mappe(&bytt(SELSKAP, "bankinnskudd: 45000 ", "bankinnskudd: 95000 "));
    let m = ekorn_core::kjerne::aapning_uferdig(t.path(), 2025).unwrap();
    assert!(m.contains("50 000 kr") && m.contains("Fjordheim Teknologi AS") && m.contains("kjopt_aar: 2025"), "{m}");
    // Et nystiftet selskap har ikke noe årsregnskap for året før.
    let t = mappe(&bytt(&nystiftet(), "bankinnskudd: 30000 ", "bankinnskudd: 0 "));
    let m = ekorn_core::kjerne::aapning_uferdig(t.path(), 2025).unwrap();
    assert!(m.contains("stiftet i 2025") && !m.contains("årsregnskapet for 2024"), "{m}");
}

/// Malen har et testnummer og en e-postadresse som ikke finnes. De skal ikke bli med til Skatteetaten.
#[test]
fn eksempeldata_som_blir_med_i_filene_sies_fra_om() {
    let egne = |s: &str| bytt(&bytt(s, "navn: \"Eksempel Holding AS\"", "navn: \"Nordlys Holding AS\""), "org_nummer: \"123456789\"", "org_nummer: \"911111128\"").replace("Kari Nordmann", "Anne Vik").replace("Eksempelgata", "Storgata");
    let m = ekorn_core::kjerne::eksempeldata(&Selskap::les(&egne(SELSKAP)).unwrap()).expect("en merknad");
    assert!(m.contains("testnummer") && m.contains("Anne Vik") && m.contains("kari@example.no") && m.contains("Fjordheim Teknologi AS"), "{m}");
    assert!(!m.contains("24847799354"), "fødselsnummer skal aldri i en melding: {m}");
    assert!(ekorn_core::kjerne::er_eksempelet(&Selskap::les(SELSKAP).unwrap()));
    assert!(!ekorn_core::kjerne::er_eksempelet(&Selskap::les(&egne(SELSKAP)).unwrap()), "et eget selskap med rester av malen sikres fortsatt");
}
