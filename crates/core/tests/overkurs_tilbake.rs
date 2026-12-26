//! Innbetalt overkurs som betales tilbake til aksjonærene. Selskapsrettslig er det en utdeling
//! etter reglene om utbytte (aksjeloven §§ 3-6 og 8-1), skatterettslig er det ikke utbytte
//! (skatteloven § 10-11 andre ledd). Vedtaket står i selskap.yaml, og utbetalingene i banken
//! føres mot overkursen. Tallene er syntetiske.

use ekorn_core::innsending::{aksjonaerregister as ar, config as ic, naering};
use ekorn_core::spor::{sjekk, Selskap};
use ekorn_core::veiviser::{self as v, Grunnlag, Svar, Svarliste};

/// To aksjonærer med 60 og 40 aksjer à 300 kr, som har betalt inn 100 000 kr i overkurs.
/// Selskapet har tjent 20 000 kr.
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
  innbetalt_overkurs: 100000
aksjonaerer:
  - navn: "Kari Eier"
    fodselsnummer: "24847799354"
    antall_aksjer: 60
    aksjeklasse: "ordinære"
    innbetalt_kapital_per_aksje: 300
  - navn: "Ola Eier"
    fodselsnummer: "24847799354"
    antall_aksjer: 40
    aksjeklasse: "ordinære"
    innbetalt_kapital_per_aksje: 300
aapningsbalanse:
  bankinnskudd: 150000
  overkursfond: 100000
  annen_egenkapital: 20000
"#;

/// Generalforsamlingen vedtok 10. juni 2026 å betale tilbake 60 000 kr av overkursen.
const VEDTAK: &str = r#"kapitalendringer:
  - type: overkurs_tilbakebetalt
    vedtatt: 2026-06-10
    belop: 60000
"#;

fn med_vedtak() -> String {
    format!("{SELSKAP}{VEDTAK}")
}

const BANK_2026: &str = "dato,beskrivelse,belop\n2026-03-31,Gebyr nettbank,-900\n2026-06-15,Tilbakebetaling overkurs Kari Eier,-36000\n2026-06-15,Tilbakebetaling overkurs Ola Eier,-24000\n";
const BANK_2027: &str = "dato,beskrivelse,belop\n2027-03-31,Gebyr nettbank,-900\n";

type Svarene<'a> = &'a [(&'a str, &'a str, &'a [(&'a str, &'a str)])];

const SVAR_2026: Svarene = &[("fremfoert", "ingen", &[]), ("fjor", "ingen", &[]), ("kontoer", "nei", &[]), ("utenfor_ekorn", "nei", &[]), ("saldo", "oppgi", &[("belop", "89100")]), ("ubetalte", "ingen", &[]), ("utbytte", "ingen", &[])];
const SVAR_2027: Svarene = &[("kontoer", "nei", &[]), ("utenfor_ekorn", "nei", &[]), ("saldo", "oppgi", &[("belop", "88200")]), ("ubetalte", "ingen", &[]), ("utbytte", "ingen", &[])];
/// Begge utbetalingene er tilbakebetaling av overkurs.
const TILBAKE: Svarene = &[("overkurs Kari", "overkurs_tilbake", &[]), ("overkurs Ola", "overkurs_tilbake", &[])];

fn grunnlag(aar: i32, selskap: &str, bank: &str, fjor: Option<&str>) -> Grunnlag {
    Grunnlag { aar, selskap: Selskap::les(selskap).unwrap(), bank: v::les_bankeksport(bank, aar).unwrap(), fjor_md: fjor.map(str::to_string), svar: Svarliste::default(), megler: None }
}

/// Svarer på hvert spørsmål til veiviseren er ferdig, mangler et svar eller avviser et. Et
/// spørsmål om en banklinje kjennes igjen på en bit av teksten i banken.
fn kjor(g: &mut Grunnlag, svar: Svarene, linjer: Svarene) -> v::Veiviser {
    let mut forrige = String::new();
    loop {
        let vv = v::kjor(g).unwrap();
        let Some(s) = vv.neste.as_ref().filter(|s| s.feil.is_none()) else { return vv };
        let funnet = if s.id.starts_with("linje-") { linjer.iter().find(|(bit, _, _)| s.tekst.contains(bit)) } else { svar.iter().find(|(id, _, _)| s.id == *id) };
        let Some((_, valg, felt)) = funnet else { return vv };
        if forrige == s.id {
            return vv;
        }
        forrige.clone_from(&s.id);
        g.svar.legg_til(Svar::ny(s, valg, felt));
    }
}

fn ferdig(vv: &v::Veiviser) -> &str {
    assert!(vv.utenfor.is_none(), "{:?}", vv.utenfor);
    assert!(vv.neste.is_none(), "venter på {:?}", vv.neste.as_ref().map(|s| (&s.id, &s.tekst, &s.feil)));
    vv.regnskap_md.as_deref().expect("regnskapet er skrevet")
}

/// Spørsmålet veiviseren står på, og det den sier om svaret `valg` på det.
fn sperret(vv: &v::Veiviser, valg: &str) -> String {
    let s = vv.neste.as_ref().unwrap_or_else(|| panic!("veiviseren er ferdig: {:?}", vv.utenfor));
    let v = s.valg.iter().find(|v| v.id == valg).unwrap_or_else(|| panic!("«{valg}» er ikke et svar på {}: {:?}", s.id, s.valg.iter().map(|v| &v.id).collect::<Vec<_>>()));
    v.sperret.clone().unwrap_or_else(|| panic!("«{valg}» er ikke sperret"))
}

/// Regnskapet er også fixturet Python-utgaven av kontrollen kjører gjennom TLC.
fn fixtur(navn: &str, md: &str) {
    let fil = format!("{}/../../tests/fixtures/regnskap/{navn}", env!("CARGO_MANIFEST_DIR"));
    if std::env::var("EKORN_SKRIV_FIXTUR").is_ok() {
        std::fs::write(&fil, md).unwrap();
    }
    assert!(std::fs::read_to_string(&fil).is_ok_and(|f| f == md), "tests/fixtures/regnskap/{navn} er ikke lenger det veiviseren skriver. Skriv det på nytt med EKORN_SKRIV_FIXTUR=1.");
}

fn rad(md: &str, start: &str) -> String {
    md.lines().find(|l| l.starts_with(&format!("| {start}"))).unwrap_or_else(|| panic!("mangler raden {start}:\n{md}")).to_string()
}

fn aaret_2026() -> String {
    let mut g = grunnlag(2026, &med_vedtak(), BANK_2026, None);
    ferdig(&kjor(&mut g, SVAR_2026, TILBAKE)).to_string()
}

#[test]
fn tilbakebetalingen_foeres_mot_overkursen() {
    let mut g = grunnlag(2026, &med_vedtak(), BANK_2026, None);
    let vv = kjor(&mut g, SVAR_2026, TILBAKE);
    let md = ferdig(&vv);
    assert_eq!(sjekk(md, Some(&g.selskap)).unwrap().avvik, Vec::<String>::new(), "{md}");
    fixtur("regnskap.overkurs.2026.md", md);
    assert_eq!(rad(md, "Aksjekapital"), "| Aksjekapital | 30 000 | 30 000 |");
    assert_eq!(rad(md, "Overkursfond"), "| Overkursfond | 40 000 | 100 000 |");
    // Verken resultatet eller den opptjente egenkapitalen merker tilbakebetalingen.
    assert_eq!(rad(md, "Annen egenkapital"), "| Annen egenkapital | 19 100 | 20 000 |");
    assert_eq!(rad(md, "Bankinnskudd"), "| Bankinnskudd | 89 100 | 150 000 |");
    assert!(rad(md, "**Årsresultat**").contains("-900"), "{md}");
    assert_eq!(md.matches("| Tilbakebetaling av innbetalt overkurs |").count(), 2, "{md}");
    // Noten om egenkapitalen sier hva som er betalt tilbake, og når det ble vedtatt.
    assert!(md.contains("Innbetalt overkurs på 60 000 kr er betalt tilbake til aksjonærene etter vedtak på generalforsamlingen 10.06.2026."), "{md}");
    assert!(md.contains("Egenkapitalen var 150 000 kr ved inngangen til året."), "{md}");
    assert!(md.contains("Egenkapitalen er 89 100 kr per 31.12.2026."), "{md}");
    // Det er ikke utbytte: ingenting er vedtatt eller utbetalt som utbytte.
    assert!(!md.contains("Utbytte vedtatt i året"), "{md}");
    // Protokollen fra generalforsamlingen er bilaget.
    let krav: Vec<&v::Bilagskrav> = vv.bilag.iter().filter(|b| b.dokument.contains("betale tilbake overkursen")).collect();
    assert_eq!(krav.len(), 2, "{:?}", vv.bilag.iter().map(|b| &b.dokument).collect::<Vec<_>>());
    assert!(krav.iter().all(|b| b.paakrevd));
}

/// Året etter står overkursen som den ble, og ingenting mer skjer.
#[test]
fn aaret_etter_staar_overkursen_som_den_ble() {
    let fjor = aaret_2026();
    let mut g = grunnlag(2027, &med_vedtak(), BANK_2027, Some(&fjor));
    let vv = kjor(&mut g, SVAR_2027, &[]);
    let md = ferdig(&vv);
    assert_eq!(sjekk(md, Some(&g.selskap)).unwrap().avvik, Vec::<String>::new(), "{md}");
    assert_eq!(rad(md, "Overkursfond"), "| Overkursfond | 40 000 | 40 000 |");
    assert!(!md.contains("betalt tilbake"), "{md}");
}

/// Uten vedtaket i selskap.yaml kan ikke svaret velges: veiviseren sier hva som mangler.
#[test]
fn uten_vedtaket_i_selskapsfila_er_svaret_sperret() {
    let mut g = grunnlag(2026, SELSKAP, BANK_2026, None);
    let vv = kjor(&mut g, SVAR_2026, &[]);
    let hvorfor = sperret(&vv, "overkurs_tilbake");
    assert!(hvorfor.contains("selskap.yaml") && hvorfor.contains("kapitalendringer") && hvorfor.contains("overkurs_tilbakebetalt"), "{hvorfor}");
    // Annen tilbakebetaling av kapital er fortsatt utenfor.
    let s = vv.neste.as_ref().unwrap();
    assert!(s.valg.iter().any(|v| v.id == "kapital_tilbake" && v.utenfor), "{:?}", s.valg.iter().map(|v| &v.id).collect::<Vec<_>>());
}

/// Pengene kan ikke gå ut før generalforsamlingen har vedtatt det.
#[test]
fn utbetaling_foer_vedtaket_er_sperret() {
    let selskap = med_vedtak().replace("vedtatt: 2026-06-10", "vedtatt: 2026-06-16");
    let mut g = grunnlag(2026, &selskap, BANK_2026, None);
    let vv = kjor(&mut g, SVAR_2026, &[]);
    let hvorfor = sperret(&vv, "overkurs_tilbake");
    assert!(hvorfor.contains("16.06.2026") && hvorfor.contains("15.06.2026") && hvorfor.contains("vedtatt"), "{hvorfor}");
}

/// Mer enn vedtaket kan ikke føres som tilbakebetaling, og mindre stopper året.
#[test]
fn utbetalingene_skal_vaere_det_som_ble_vedtatt() {
    // Vedtaket er på 50 000 kr: den andre utbetalingen gir 60 000 kr.
    let selskap = med_vedtak().replace("belop: 60000", "belop: 50000");
    let mut g = grunnlag(2026, &selskap, BANK_2026, None);
    let vv = kjor(&mut g, SVAR_2026, TILBAKE);
    let s = vv.neste.as_ref().expect("stopper på den andre utbetalingen");
    assert!(s.tekst.contains("Ola Eier"), "{}", s.tekst);
    let feil = s.feil.clone().unwrap_or_else(|| sperret(&vv, "overkurs_tilbake"));
    assert!(feil.contains("50 000 kr") && feil.contains("60 000 kr"), "{feil}");
    // Vedtaket er på 80 000 kr, og bare 60 000 kr er betalt i året.
    let selskap = med_vedtak().replace("belop: 60000", "belop: 80000");
    let mut g = grunnlag(2026, &selskap, BANK_2026, None);
    let vv = kjor(&mut g, SVAR_2026, TILBAKE);
    let utenfor = vv.utenfor.as_deref().expect("året stopper");
    assert!(utenfor.contains("80 000 kr") && utenfor.contains("60 000 kr") && utenfor.contains("10.06.2026"), "{utenfor}");
    assert!(vv.regnskap_md.is_none());
}

/// Et udekket tap i sist godkjente balanse binder like mye av overkursen (aksjeloven § 8-1).
#[test]
fn udekket_tap_binder_overkursen() {
    // 100 000 kr i overkurs og 50 000 kr i udekket tap: 50 000 kr kan betales tilbake.
    let selskap = med_vedtak().replace("bankinnskudd: 150000", "bankinnskudd: 80000").replace("annen_egenkapital: 20000", "annen_egenkapital: -50000");
    let mut g = grunnlag(2026, &selskap, BANK_2026, None);
    let vv = kjor(&mut g, SVAR_2026, TILBAKE);
    let s = vv.neste.as_ref().expect("stopper på den andre utbetalingen");
    assert!(s.tekst.contains("Ola Eier"), "{}", s.tekst);
    let hvorfor = sperret(&vv, "overkurs_tilbake");
    assert!(hvorfor.contains("udekket tap") && hvorfor.contains("50 000 kr") && hvorfor.contains("§ 8-1"), "{hvorfor}");
}

/// Uten overkurs i balansen er det ingenting å betale tilbake.
#[test]
fn uten_overkurs_er_svaret_sperret() {
    let selskap = SELSKAP.replace("  innbetalt_overkurs: 100000\n", "").replace("  overkursfond: 100000\n", "").replace("bankinnskudd: 150000", "bankinnskudd: 50000");
    let mut g = grunnlag(2026, &selskap, BANK_2026, None);
    let vv = kjor(&mut g, SVAR_2026, &[]);
    let hvorfor = sperret(&vv, "overkurs_tilbake");
    assert!(hvorfor.contains("ingen overkurs"), "{hvorfor}");
}

/// Det som er betalt inn som overkurs, er taket for det som kan gå skattefritt tilbake. Står
/// det mer i balansen enn aksjonærene har betalt inn, er resten ikke innbetalt kapital.
#[test]
fn ikke_mer_enn_aksjonaerene_har_betalt_inn() {
    let selskap = med_vedtak().replace("innbetalt_overkurs: 100000", "innbetalt_overkurs: 50000");
    let feil = Selskap::les(&selskap).unwrap_err();
    assert!(feil.contains("60 000 kr") && feil.contains("50 000 kr") && feil.contains("innbetalt_overkurs"), "{feil}");
}

/// Kontrollen holder det som er ført, opp mot vedtaket i selskap.yaml.
#[test]
fn kontrollen_holder_loggen_mot_selskapsfila() {
    let md = aaret_2026();
    let har = |selskap: &str, deler: &[&str]| {
        let avvik = sjekk(&md, Some(&Selskap::les(selskap).unwrap())).unwrap().avvik;
        assert!(avvik.iter().any(|a| deler.iter().all(|d| a.contains(d))), "{deler:?} mangler i {avvik:?}");
    };
    har(SELSKAP, &["60 000 kr", "selskap.yaml har ingen tilbakebetaling"]);
    har(&med_vedtak().replace("belop: 60000", "belop: 70000"), &["60 000 kr", "70 000 kr"]);
    har(&med_vedtak().replace("vedtatt: 2026-06-10", "vedtatt: 2026-06-20"), &["15.06.2026", "20.06.2026"]);
    // Et år uten utbetalingene, men med vedtaket.
    let uten = md.lines().filter(|l| !l.contains("Tilbakebetaling overkurs")).map(|l| format!("{l}\n")).collect::<String>();
    let avvik = sjekk(&uten, Some(&Selskap::les(&med_vedtak()).unwrap())).unwrap().avvik;
    assert!(avvik.iter().any(|a| a.contains("10.06.2026") && a.contains("ingen utbetaling")), "{avvik:?}");
}

/// Et vedtak fra før det første året i Ekorn står alt i åpningsbalansen.
#[test]
fn et_vedtak_foer_foerste_aar_tas_ikke_imot() {
    let selskap = med_vedtak().replace("vedtatt: 2026-06-10", "vedtatt: 2025-06-10");
    let mut g = grunnlag(2026, &selskap, BANK_2026, None);
    let feil = v::kjor(&mut g).err().expect("veiviseren tar ikke imot året");
    assert!(feil.contains("10.06.2025") && feil.contains("første året") && feil.contains("innbetalt_overkurs"), "{feil}");
}

/// Selskapsfila sier fra om det den ikke kan lese.
#[test]
fn selskapsfila_kontrolleres() {
    let feil = |selskap: String| Selskap::les(&selskap).unwrap_err();
    let f = feil(med_vedtak().replace("    belop: 60000\n", ""));
    assert!(f.contains("belop"), "{f}");
    let f = feil(med_vedtak().replace("vedtatt: 2026-06-10", "vedtatt: 10.06.2026"));
    assert!(f.contains("vedtatt") && f.contains("ÅÅÅÅ-MM-DD"), "{f}");
    let f = feil(format!("{}  - type: overkurs_tilbakebetalt\n    vedtatt: 2026-09-01\n    belop: 10000\n", med_vedtak()));
    assert!(f.contains("flere") && f.contains("2026"), "{f}");
    // En kapitalforhøyelse og en tilbakebetaling i samme år fører ikke Ekorn.
    let f = feil(format!("{}  - type: nye_aksjer\n    vedtatt: 2026-09-01\n    registrert: 2026-10-01\n    aksjekapital: 30000\n    nye_aksjer:\n      - aksjonaer: \"Kari Eier\"\n        antall: 60\n      - aksjonaer: \"Ola Eier\"\n        antall: 40\n", med_vedtak()));
    assert!(f.contains("samme år") && f.contains("2026"), "{f}");
    // I stiftelsesåret finnes det ikke noe godkjent årsregnskap å dele ut på grunnlag av.
    let f = feil(med_vedtak().replace("stiftelsesaar: 2020", "stiftelsesaar: 2026"));
    assert!(f.contains("stiftet") && f.contains("§ 8-1"), "{f}");
    let f = feil(med_vedtak().replace("type: overkurs_tilbakebetalt", "type: nedsetting"));
    assert!(f.contains("nedsetting") && f.contains("overkurs_tilbakebetalt") && f.contains("nye_aksjer"), "{f}");
}

fn felt(xml: &str, orid: &str) -> Vec<String> {
    let merke = format!("orid=\"{orid}\">");
    xml.match_indices(&merke).map(|(i, _)| xml[i + merke.len()..].split('<').next().unwrap().to_string()).collect()
}

/// Filene er gyldige etter Skatteetatens skjema. Uten xmllint hoppes kontrollen over, med
/// mindre EKORN_XSD=1 (som CI setter).
fn gyldige(filer: &[(String, String)]) {
    use std::process::Command;
    if Command::new("xmllint").arg("--version").output().is_err() {
        assert!(!std::env::var("EKORN_XSD").is_ok_and(|v| v == "1"), "EKORN_XSD=1, men xmllint er ikke installert");
        return;
    }
    let tmp = tempfile::tempdir().unwrap();
    for (i, (navn, innhold)) in filer.iter().enumerate() {
        let fil = tmp.path().join(navn);
        std::fs::write(&fil, innhold).unwrap();
        let skjema = format!("{}/../../skjema/rf-1086/{}", env!("CARGO_MANIFEST_DIR"), if i == 0 { "aksjonaerregisteroppgaveHovedskjema.xsd" } else { "aksjonaerregisteroppgaveUnderskjema.xsd" });
        let ut = Command::new("xmllint").arg("--noout").arg("--schema").arg(&skjema).arg(&fil).output().unwrap();
        assert!(ut.status.success(), "{navn}: {}", String::from_utf8_lossy(&ut.stderr));
    }
}

fn config(md: &str, selskap: &str) -> Result<String, String> {
    let inn = ekorn_core::dokumenter::ConfigInn { formuesverdi_aksjer: Some(0), ..Default::default() };
    ekorn_core::dokumenter::config(md, selskap, &inn)
}

/// Aksjonærregisteroppgaven for året har innbetalt overkurs før og etter (post 6), det som er
/// betalt tilbake i alt med dagen pengene gikk ut (post 13), og hver aksjonærs del av det
/// (post 28). Aksjene er de samme.
#[test]
fn aksjonaerregisteroppgaven_viser_tilbakebetalingen() {
    let config = config(&aaret_2026(), &med_vedtak()).unwrap();
    assert!(config.contains("  innbetalt_overkurs: 40000\n"), "{config}");
    assert!(config.contains("overkurs_tilbakebetalt:\n  betalt: 2026-06-15\n  belop: 60000\n  per_aksjonaer: [36000, 24000]\n"), "{config}");
    let o = ic::les_aksjonaerregisteroppgave(&config).unwrap();
    let filer = ar::bygg_filer(&o).unwrap();
    gyldige(&filer);
    let h = &filer[0].1;
    for (fjor, naa, forventet) in [("7129", "87", ("30000", "30000")), ("29166", "29167", ("100", "100")), ("8020", "5867", ("30000", "30000")), ("17662", "17661", ("100000", "40000"))] {
        assert_eq!((felt(h, fjor).join(","), felt(h, naa).join(",")), (forventet.0.to_string(), forventet.1.to_string()), "felt {fjor} og {naa}");
    }
    assert_eq!((felt(h, "17707"), felt(h, "17708")), (vec!["60000".to_string()], vec!["2026-06-15T00:00:00".to_string()]));
    for (fil, aksjer, del) in [(1, "60", "36000"), (2, "40", "24000")] {
        let u = &filer[fil].1;
        assert_eq!((felt(u, "29168"), felt(u, "17741")), (vec![aksjer.to_string()], vec![aksjer.to_string()]), "aksjonær {fil}");
        assert_eq!((felt(u, "17765"), felt(u, "17766")), (vec![del.to_string()], vec!["2026-06-15T00:00:00".to_string()]), "aksjonær {fil}");
        // Det er ikke utbytte, og ikke en tilbakebetaling av kapital som er gjort om til annen egenkapital (post 22).
        assert!(felt(u, "29169").is_empty() && felt(u, "30396").is_empty(), "aksjonær {fil}");
    }
}

/// Året etter står det som er igjen av innbetalt overkurs både ved inngangen og utgangen.
#[test]
fn aaret_etter_har_oppgaven_overkursen_som_er_igjen() {
    let mut g = grunnlag(2027, &med_vedtak(), BANK_2027, Some(&aaret_2026()));
    let md27 = ferdig(&kjor(&mut g, SVAR_2027, &[])).to_string();
    let config = config(&md27, &med_vedtak()).unwrap();
    assert!(!config.contains("overkurs_tilbakebetalt:"), "{config}");
    let o = ic::les_aksjonaerregisteroppgave(&config).unwrap();
    let filer = ar::bygg_filer(&o).unwrap();
    gyldige(&filer);
    let h = &filer[0].1;
    assert_eq!((felt(h, "17662"), felt(h, "17661")), (vec!["40000".to_string()], vec!["40000".to_string()]));
    assert!(felt(h, "17707").is_empty() && felt(&filer[1].1, "17765").is_empty());
}

/// Oppgaven kontrollerer det configen sier om tilbakebetalingen: dagen ligger i året, hver
/// aksjonær har sin del, delene følger aksjene og er til sammen beløpet.
#[test]
fn oppgaven_kontrollerer_tilbakebetalingen() {
    let config = config(&aaret_2026(), &med_vedtak()).unwrap();
    for (fra, til, venter) in [
        ("  betalt: 2026-06-15\n", "  betalt: 2025-06-15\n", "2026"),
        ("  betalt: 2026-06-15\n", "", "betalt"),
        ("  per_aksjonaer: [36000, 24000]\n", "  per_aksjonaer: [60000]\n", "aksjonær"),
        ("  per_aksjonaer: [36000, 24000]\n", "  per_aksjonaer: [30000, 30000]\n", "aksjer"),
        ("  belop: 60000\n  per_aksjonaer", "  belop: 70000\n  per_aksjonaer", "70,000"),
        ("  belop: 60000\n  per_aksjonaer", "  belop: 0\n  per_aksjonaer", "beløp"),
    ] {
        let endret = config.replace(fra, til);
        assert_ne!(endret, config, "{fra}");
        let feil = match ic::les_aksjonaerregisteroppgave(&endret) {
            Ok(o) => ar::valider(&o),
            Err(e) => vec![e.melding],
        };
        assert!(feil.iter().any(|f| f.contains(venter)), "{til}: {feil:?}");
    }
}

/// Skattemeldingen forklarer nedgangen i egenkapitalen som utdeling av overkurs i kontanter.
#[test]
fn skattemeldingen_har_tilbakebetalingen_i_egenkapitalavstemmingen() {
    let config = config(&aaret_2026(), &med_vedtak()).unwrap();
    let r = ic::les_aarsregnskap(&config).unwrap();
    let (inn, ut, tillegg, fradrag) = naering::egenkapitalavstemming(&r);
    assert_eq!((inn, ut), (150_000, 89_100));
    assert_eq!(tillegg, []);
    assert_eq!(fradrag, [("nedsettelseAvAksjekapitalOgUtdelingAvOverkursKontanter", 60_000), ("aaretsUnderskudd", 900)]);
}

/// Gikk utbetalingene ut på ulike dager, vet ikke Ekorn hvem som fikk hva når. Oppgaven skal ha
/// hver aksjonærs del per utbetaling, så da lages ikke filene.
#[test]
fn utbetalinger_paa_ulike_dager_lages_ikke() {
    let bank = BANK_2026.replace("2026-06-15,Tilbakebetaling overkurs Ola", "2026-06-22,Tilbakebetaling overkurs Ola");
    let mut g = grunnlag(2026, &med_vedtak(), &bank, None);
    let md = ferdig(&kjor(&mut g, SVAR_2026, TILBAKE)).to_string();
    let feil = config(&md, &med_vedtak()).err().expect("lages ikke");
    assert!(feil.contains("15.06.2026") && feil.contains("22.06.2026") && feil.contains("regnskapsfører"), "{feil}");
}

/// Hele veien i en mappe, slik appen gjør det: året føres, tallgrunnlaget skrives og filene til
/// myndighetene bygges og kontrolleres.
#[test]
fn filene_til_myndighetene_bygges_for_aaret_med_tilbakebetalingen() {
    use ekorn_core::kjerne;
    use std::fs;
    let t = tempfile::tempdir().unwrap();
    let rot = t.path();
    // I en mappe kontrolleres det at aksjonærene har hvert sitt (syntetiske) fødselsnummer.
    let selskap = med_vedtak().replacen("24847799354", "15876510089", 1);
    fs::write(rot.join("selskap.yaml"), selskap).unwrap();
    fs::create_dir_all(rot.join("2026")).unwrap();
    fs::write(rot.join("2026/bankeksport.csv"), BANK_2026).unwrap();
    for runde in 0.. {
        assert!(runde < 40, "veiviseren ble ikke ferdig");
        let vv = kjerne::veiviser_naa(rot, 2026).unwrap();
        let Some(s) = vv.neste else {
            assert_eq!(vv.utenfor, None);
            let k = kjerne::veiviser_skriv(rot, 2026, false, "2027-01-10").unwrap();
            assert!(k.avvik.is_empty(), "{:?}", k.avvik);
            break;
        };
        let funnet = if s.id.starts_with("linje-") { TILBAKE.iter().find(|(bit, _, _)| s.tekst.contains(bit)) } else { SVAR_2026.iter().find(|(id, _, _)| s.id == *id) };
        let (_, valg, felt) = funnet.unwrap_or_else(|| panic!("ubesvart: {} {}", s.id, s.tekst));
        match kjerne::veiviser_svar(rot, 2026, &s, valg, felt).unwrap() {
            kjerne::Svarutfall::Lagret(_) => {}
            kjerne::Svarutfall::Avvist(grunn) => panic!("{}: {grunn}", s.id),
        }
    }
    kjerne::skriv_config(rot, 2026, Some(0), None).unwrap();
    assert_eq!(kjerne::config_avvik(rot, 2026), None);
    let k = kjerne::skriv_innsending(rot, 2026, None, Some(123456), "2027-06-01").unwrap();
    assert!(k.avvik.is_empty(), "{:?}", k.linjer);
    let fil = |del: &str| {
        let filer: Vec<_> = fs::read_dir(rot.join("2026/innsending")).unwrap().flatten().map(|f| f.path()).collect();
        let f = filer.iter().find(|f| f.file_name().is_some_and(|n| n.to_string_lossy().contains(del))).unwrap_or_else(|| panic!("fant ikke {del} blant {filer:?}"));
        fs::read_to_string(f).unwrap()
    };
    let hoved = fil("aksjonaerregister_2026_999999999_hovedskjema");
    assert_eq!((felt(&hoved, "17707"), felt(&hoved, "17661")), (vec!["60000".to_string()], vec!["40000".to_string()]));
    let naering = fil("naeringsspesifikasjon");
    assert!(naering.contains("nedsettelseAvAksjekapitalOgUtdelingAvOverkursKontanter") && naering.contains("60000"), "{naering}");
}
