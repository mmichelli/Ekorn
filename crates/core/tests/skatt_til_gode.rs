//! Forskuddsskatt som er større enn skatten. Et selskap betaler forskuddsskatt 15. februar og
//! 15. april året etter inntektsåret, og den settes lik skatten ved siste skattefastsetting
//! (skattebetalingsloven §§ 6-5 og 10-20). Var fjorårets skatt lavere, har selskapet betalt for
//! mye: det har pengene til gode hos Skatteetaten til skatteoppgjøret, og får dem tilbake med
//! renter. Rentene er ikke skattepliktig inntekt (skatteloven § 5-60). Tallene er syntetiske.

use ekorn_core::dokumenter::{self as d, ConfigInn};
use ekorn_core::innsending::{config, skatt};
use ekorn_core::modell::Hendelse;
use ekorn_core::spor::{sjekk, Selskap};
use ekorn_core::veiviser::{self as v, Grunnlag, Svar, Svarliste};

mod brreg_skjema;
mod innsending_felles;

use innsending_felles::kontroller;

/// Selskapet skyldte 5 000 kr i skatt for 2025 ved inngangen til 2026.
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
  bankinnskudd: 50000
  annen_egenkapital: 35000
  betalbar_skatt: 5000
eierposter:
  - selskap: "Alfa AS"
    org_nummer: "912345678"
    eierandel_prosent: 10
    kostpris: 20000
"#;

type Svarene<'a> = &'a [(&'a str, &'a str, &'a [(&'a str, &'a str)])];

/// Svarer på hvert spørsmål etter id-en, eller etter en del av tittelen (banklinjene). Hvert
/// svar brukes én gang.
fn foer(bank: &str, svar: Svarene) -> v::Veiviser {
    foer_i(SELSKAP, bank, svar)
}

/// Som `foer`, for et annet selskap enn `SELSKAP`.
fn foer_i(selskap: &str, bank: &str, svar: Svarene) -> v::Veiviser {
    let mut g = Grunnlag { aar: 2026, selskap: Selskap::les(selskap).unwrap(), bank: v::les_bankeksport(bank, 2026).unwrap(), fjor_md: None, svar: Svarliste::default(), megler: None };
    let mut brukt = vec![false; svar.len()];
    loop {
        let vv = v::kjor(&g).unwrap();
        let Some(s) = vv.neste.as_ref().filter(|s| s.feil.is_none()) else { return vv };
        let Some(i) = svar.iter().enumerate().position(|(i, (id, _, _))| !brukt[i] && (s.id == *id || s.tittel.contains(id) || s.tekst.contains(id))) else { return vv };
        brukt[i] = true;
        g.svar.legg_til(Svar::ny(s, svar[i].1, svar[i].2));
    }
}

fn md(vv: &v::Veiviser) -> &str {
    assert!(vv.utenfor.is_none(), "{:?}", vv.utenfor);
    vv.regnskap_md.as_deref().unwrap_or_else(|| panic!("venter på {:?}", vv.neste.as_ref().map(|s| (&s.id, &s.tittel, &s.tekst, &s.feil))))
}

fn rad(md: &str, start: &str) -> String {
    md.lines().find(|l| l.starts_with(&format!("| {start}"))).unwrap_or_else(|| panic!("mangler raden {start}:\n{md}")).to_string()
}

/// Regnskapet er også fixturet Python-utgaven av kontrollen kjører gjennom TLC.
fn fixtur(navn: &str, md: &str) {
    let fil = format!("{}/../../tests/fixtures/regnskap/{navn}", env!("CARGO_MANIFEST_DIR"));
    if std::env::var("EKORN_SKRIV_FIXTUR").is_ok() {
        std::fs::write(&fil, md).unwrap();
    }
    assert!(std::fs::read_to_string(&fil).is_ok_and(|f| f == md), "tests/fixtures/regnskap/{navn} er ikke lenger det veiviseren skriver. Skriv det på nytt med EKORN_SKRIV_FIXTUR=1.");
}

/// Renter 5 000 kr, bankgebyr 900 kr. Forskuddsskatten for 2025 er to terminer på 4 000 kr,
/// 3 000 kr mer enn skatten på 5 000 kr, og i oktober kommer de 3 000 tilbake med 34 kr i renter.
const BANK: &str = "dato,beskrivelse,belop\n2026-02-15,Skatteetaten forskuddsskatt 1. termin,-4000\n2026-03-31,Gebyr nettbank,-900\n2026-04-15,Skatteetaten forskuddsskatt 2. termin,-4000\n2026-06-30,Kreditrenter,5000\n2026-10-20,Skatteetaten tilbakebetaling,3034\n";
const AARSSLUTT: Svarene = &[("fremfoert", "ingen", &[]), ("fjor", "tall", &[("andre_finansinntekter", "30000"), ("skattekostnad", "5000")]), ("kontoer", "nei", &[]), ("utenfor_ekorn", "nei", &[]), ("verdifall", "ja", &[]), ("saldo", "oppgi", &[("belop", "49134")]), ("ubetalte", "ingen", &[]), ("utbytte", "ingen", &[])];
const FORSKUDD: (&str, &str, &[(&str, &str)]) = ("forskuddsskatt 2. termin", "skatt_forskudd", &[]);
const TILBAKE: (&str, &str, &[(&str, &str)]) = ("Skatteetaten tilbakebetaling", "skatt_tilbake", &[("renter", "34")]);

fn med<'a>(ekstra: Svarene<'a>) -> Vec<(&'a str, &'a str, &'a [(&'a str, &'a str)])> {
    AARSSLUTT.iter().chain(ekstra).copied().collect()
}

fn med_saldo<'a>(saldo: &'a [(&'a str, &'a str)], ekstra: Svarene<'a>) -> Vec<(&'a str, &'a str, &'a [(&'a str, &'a str)])> {
    AARSSLUTT.iter().map(|s| if s.0 == "saldo" { (s.0, s.1, saldo) } else { *s }).chain(ekstra.iter().copied()).collect()
}

/// Den andre terminen er større enn det som er igjen av skatten i balansen. Spørsmålet har et
/// svar for forskuddsskatt, som sier hvor mye som gjør opp skatten og hvor mye selskapet får
/// til gode, og viser til loven.
#[test]
fn forskuddsskatten_kan_vaere_stoerre_enn_skatten() {
    let vv = foer(BANK, AARSSLUTT);
    let s = vv.neste.as_ref().expect("spørsmålet om den andre terminen");
    assert!(s.tekst.contains("forskuddsskatt 2. termin"), "{}", s.tekst);
    let ider: Vec<&String> = s.valg.iter().map(|v| &v.id).collect();
    let valg = s.valg.iter().find(|v| v.id == "skatt_forskudd").unwrap_or_else(|| panic!("{ider:?}"));
    assert!(valg.forklaring.contains("1 000 kr") && valg.forklaring.contains("3 000 kr") && valg.sperret.is_none(), "{} {:?}", valg.forklaring, valg.sperret);
    assert!(s.hjelp.iter().any(|h| h.contains("15. februar") && h.contains("15. april")), "{:?}", s.hjelp);
    // Den første terminen var innenfor skatten i balansen, og ble ført uten spørsmål.
    assert!(vv.ferdige.iter().any(|f| f.automatisk && f.utfall.contains("Betalbar skatt")), "{:?}", vv.ferdige.iter().map(|f| &f.utfall).collect::<Vec<_>>());
}

/// Skatten gjøres opp, resten står til gode til den kommer tilbake, og rentene på den er
/// finansinntekt uten skatt: renter fra banken 5 000 kr minus gebyret 900 kr er 4 100 kr, og
/// 22 % er 902 kr.
#[test]
fn det_som_er_betalt_for_mye_staar_til_gode_og_rentene_er_skattefrie() {
    let vv = foer(BANK, &med(&[FORSKUDD, TILBAKE]));
    let md = md(&vv);
    let kontroll = sjekk(md, Some(&Selskap::les(SELSKAP).unwrap())).unwrap();
    assert_eq!(kontroll.avvik, Vec::<String>::new(), "{md}");
    let har = |h: Hendelse| kontroll.spor.iter().any(|p| p.hendelse == h);
    assert!(har(Hendelse::SkattBetalt { belop: 400_000 }) && har(Hendelse::SkattBetalt { belop: 100_000 }), "{md}");
    assert!(har(Hendelse::SkattForMye { belop: 300_000 }), "{md}");
    assert!(har(Hendelse::SkattTilbake { belop: 300_000 }), "{md}");
    assert!(har(Hendelse::RenteSkattTilbake { belop: 3_400 }), "{md}");
    assert!(rad(md, "Andre finansinntekter").contains("| 5 034 |"), "{md}");
    assert!(rad(md, "Renter på tilbakebetalt skatt, skattefrie").contains("| 34 |"), "{md}");
    assert!(rad(md, "Skattepliktig inntekt før fradrag").contains("| 4 100 |"), "{md}");
    assert!(rad(md, "Skattekostnad").contains("| 902 |"), "{md}");
    assert!(rad(md, "Betalbar skatt").contains("| 902 | 5 000 |"), "{md}");
    assert!(rad(md, "**Årsresultat**").contains("3 232"), "{md}");
    let linjer: Vec<&str> = md.lines().filter(|l| l.starts_with("| 2026-04-15 | Skatteetaten forskuddsskatt 2. termin |")).collect();
    assert_eq!(linjer.len(), 2, "{md}");
    assert!(linjer.iter().any(|l| l.contains("| -1 000 |") && l.ends_with("| Betalbar skatt |")) && linjer.iter().any(|l| l.contains("| -3 000 |") && l.ends_with("| Skatt til gode |")), "{linjer:?}");
    let inn: Vec<&str> = md.lines().filter(|l| l.starts_with("| 2026-10-20 | Skatteetaten tilbakebetaling |")).collect();
    assert!(inn.len() == 2 && inn.iter().any(|l| l.contains("| 3 000 |") && l.ends_with("| Skatt til gode |")) && inn.iter().any(|l| l.contains("| 34 |") && l.ends_with("| Renter på tilbakebetalt skatt |")), "{inn:?}");
    fixtur("regnskap.skatt-til-gode.2026.md", md);
}

/// Skatteoppgjøret er bilaget for det som kom tilbake, og kravet om forskuddsskatt for det
/// som ble betalt.
#[test]
fn skatteoppgjoeret_er_bilaget_for_tilbakebetalingen() {
    let vv = foer(BANK, &med(&[FORSKUDD, TILBAKE]));
    let krav = |tekst: &str| vv.bilag.iter().filter(|b| b.gjelder.contains(tekst)).collect::<Vec<_>>();
    let tilbake = krav("Skatteetaten tilbakebetaling");
    assert!(tilbake.len() == 1 && tilbake[0].paakrevd && tilbake[0].dokument.contains("Skatteoppgjøret"), "{:?}", vv.bilag.iter().map(|b| (&b.gjelder, &b.dokument)).collect::<Vec<_>>());
    assert!(krav("forskuddsskatt 2. termin").iter().all(|b| b.paakrevd) && !krav("forskuddsskatt 2. termin").is_empty());
}

/// Uten skatt i balansen er hele forskuddsskatten til gode.
#[test]
fn uten_skatt_i_balansen_er_hele_betalingen_til_gode() {
    let bank = "dato,beskrivelse,belop\n2026-02-15,Skatteetaten forskuddsskatt,-5000\n2026-03-31,Gebyr nettbank,-900\n2026-04-15,Skatteetaten forskuddsskatt 2. termin,-4000\n2026-06-30,Kreditrenter,5000\n2026-10-20,Skatteetaten tilbakebetaling,4034\n";
    let vv = foer(bank, &med_saldo(&[("belop", "49134")], &[FORSKUDD, ("Skatteetaten tilbakebetaling", "skatt_tilbake", &[("renter", "34")])]));
    let md = md(&vv);
    let kontroll = sjekk(md, Some(&Selskap::les(SELSKAP).unwrap())).unwrap();
    assert_eq!(kontroll.avvik, Vec::<String>::new(), "{md}");
    assert!(kontroll.spor.iter().any(|p| p.hendelse == Hendelse::SkattForMye { belop: 400_000 }), "{md}");
    assert_eq!(md.lines().filter(|l| l.starts_with("| 2026-04-15 |")).count(), 1, "{md}");
}

/// Er begge terminene større enn skatten, gjør den første opp skatten, og resten av den og
/// hele den andre står til gode.
#[test]
fn begge_terminene_kan_vaere_stoerre_enn_skatten() {
    let bank = "dato,beskrivelse,belop\n2026-02-15,Skatteetaten forskuddsskatt 1. termin,-6000\n2026-04-15,Skatteetaten forskuddsskatt 2. termin,-6000\n2026-10-20,Skatteetaten tilbakebetaling,7080\n";
    let svar: Svarene = &[("forskuddsskatt 1. termin", "skatt_forskudd", &[]), FORSKUDD, ("Skatteetaten tilbakebetaling", "skatt_tilbake", &[("renter", "80")])];
    let vv = foer(bank, &med_saldo(&[("belop", "45080")], svar));
    let md = md(&vv);
    let kontroll = sjekk(md, Some(&Selskap::les(SELSKAP).unwrap())).unwrap();
    assert_eq!(kontroll.avvik, Vec::<String>::new(), "{md}");
    let har = |h: Hendelse| kontroll.spor.iter().any(|p| p.hendelse == h);
    assert!(har(Hendelse::SkattBetalt { belop: 500_000 }) && har(Hendelse::SkattForMye { belop: 100_000 }) && har(Hendelse::SkattForMye { belop: 600_000 }), "{md}");
    assert!(har(Hendelse::SkattTilbake { belop: 700_000 }) && har(Hendelse::RenteSkattTilbake { belop: 8_000 }), "{md}");
    // Rentene er eneste inntekt, og de er ikke skattepliktige: ingen skatt for året.
    assert!(rad(md, "Skattepliktig inntekt før fradrag").contains("| 0 |") && rad(md, "Betalbar skatt").contains("| 0 | 5 000 |"), "{md}");
}

/// Sier teksten i banken bare «renter», føres ikke innbetalingen som renter fra banken av
/// seg selv mens selskapet har skatt til gode: da kunne den ikke svares på, og året sto.
#[test]
fn en_innbetaling_med_renter_i_teksten_foeres_ikke_av_seg_selv_mens_skatt_staar_til_gode() {
    let bank = BANK.replace("Skatteetaten tilbakebetaling,3034", "Tilbakebetaling med renter,3034");
    let vv = foer(&bank, &med(&[FORSKUDD]));
    let s = vv.neste.as_ref().expect("spørsmålet om innbetalingen");
    assert!(s.tekst.contains("Tilbakebetaling med renter") && s.valg.iter().any(|v| v.id == "skatt_tilbake"), "{} {:?}", s.tekst, s.valg.iter().map(|v| &v.id).collect::<Vec<_>>());
    assert!(s.hjelp.iter().any(|h| h.contains("3 000 kr") && h.contains("til gode")), "{:?}", s.hjelp);
    let vv = foer(&bank, &med(&[FORSKUDD, ("Tilbakebetaling med renter", "skatt_tilbake", &[("renter", "34")])]));
    assert!(rad(md(&vv), "Renter på tilbakebetalt skatt, skattefrie").contains("| 34 |"));
    // Renter fra banken føres fortsatt av seg selv når ingenting står til gode.
    assert!(foer(BANK, &med(&[FORSKUDD, TILBAKE])).ferdige.iter().any(|f| f.automatisk && f.tittel.contains("5 000") && f.utfall.contains("finansinntekter")));
}

/// I et konsern står selskapets netto rentekostnader i oversikten over rentene, regnet som i
/// skattemeldingen: finansinntektene i hele kroner minus de skattefrie rentene i hele kroner.
/// Med øre runder de to hver for seg, og oversikten skal følge dem.
#[test]
fn oversikten_over_rentene_i_konsernet_runder_som_skattemeldingen() {
    let selskap = SELSKAP.replace("annen_egenkapital: 35000\n  betalbar_skatt: 5000", "annen_egenkapital: 40000").replace("org_nummer: \"912345678\"\n    eierandel_prosent: 10", "org_nummer: \"911111128\"\n    eierandel_prosent: 100");
    assert!(selskap.contains("eierandel_prosent: 100\n") && !selskap.contains("betalbar_skatt"));
    let bank = "dato,beskrivelse,belop\n2026-02-15,Skatteetaten forskuddsskatt,-1000\n2026-06-30,Kreditrenter,100.50\n2026-10-20,Skatteetaten tilbakebetaling,1035\n";
    let svar: Svarene = &[("Skatteetaten forskuddsskatt", "skatt_forskudd", &[]), ("Skatteetaten tilbakebetaling", "skatt_tilbake", &[("renter", "35")]), ("rentebegrensning", "selv", &[])];
    let vv = foer_i(&selskap, bank, &med_saldo(&[("belop", "50135,50")], svar));
    let md = md(&vv);
    assert_eq!(sjekk(md, Some(&Selskap::les(&selskap).unwrap())).unwrap().avvik, Vec::<String>::new(), "{md}");
    // 135,50 kr i finansinntekter er 136, og 35 av dem er skattefrie: 101 kr i renteinntekter.
    assert!(md.contains("| Test Holding AS | 999999999 | -101 |"), "{md}");
}

/// Det som kommer tilbake, kan ikke være mer enn selskapet har til gode, og rentene står i
/// svaret. Uten noe til gode har spørsmålet ikke svaret.
#[test]
fn tilbakebetalingen_er_ikke_stoerre_enn_det_selskapet_har_til_gode() {
    for (renter, vent) in [("", "3 000 kr"), ("0", "3 000 kr"), ("3034", "3 000 kr"), ("abc", "3 000 kr")] {
        let felt = [("renter", renter)];
        let vv = foer(BANK, &med(&[FORSKUDD, ("Skatteetaten tilbakebetaling", "skatt_tilbake", &felt[..])]));
        let s = vv.neste.as_ref().unwrap_or_else(|| panic!("{renter}: året ble ført"));
        assert!(s.feil.as_ref().is_some_and(|f| f.contains(vent)), "{renter}: {:?}", s.feil);
    }
    // Uten renter: tilbakebetalingen er det selskapet har til gode, og feltet kan stå tomt.
    let bank = BANK.replace("tilbakebetaling,3034", "tilbakebetaling,3000");
    let vv = foer(&bank, &med_saldo(&[("belop", "49100")], &[FORSKUDD, ("Skatteetaten tilbakebetaling", "skatt_tilbake", &[])]));
    assert!(!md(&vv).contains("Renter på tilbakebetalt skatt"), "{}", md(&vv));
    // Ingenting til gode: svaret finnes ikke.
    let bank = "dato,beskrivelse,belop\n2026-02-15,Skatteetaten skatt,-5000\n2026-10-20,Skatteetaten tilbakebetaling,3034\n";
    let vv = foer(bank, AARSSLUTT);
    let s = vv.neste.as_ref().expect("spørsmålet om pengene fra Skatteetaten");
    assert!(s.tekst.contains("Skatteetaten tilbakebetaling") && s.valg.iter().all(|v| v.id != "skatt_tilbake"), "{} {:?}", s.tekst, s.valg.iter().map(|v| &v.id).collect::<Vec<_>>());
}

/// Har selskapet fortsatt skatt til gode 31.12, er skatteoppgjøret ikke gjort opp i året, og
/// det fører ikke Ekorn: året stopper med en forklaring.
#[test]
fn skatt_til_gode_31_12_stopper_aaret() {
    let bank = BANK.replace("2026-10-20,Skatteetaten tilbakebetaling,3034\n", "");
    let vv = foer(&bank, &med_saldo(&[("belop", "46100")], &[FORSKUDD, ("skatt_til_gode", "annet", &[])]));
    assert!(vv.regnskap_md.is_none());
    let grunn = vv.utenfor.clone().or_else(|| vv.neste.as_ref().and_then(|s| s.feil.clone())).unwrap_or_else(|| panic!("{:?}", vv.neste.as_ref().map(|s| (&s.id, &s.tekst))));
    assert!(grunn.contains("3 000 kr") && grunn.contains("til gode"), "{grunn}");
}

/// Tallgrunnlaget sier hvor mye av finansinntektene som er renter på tilbakebetalt skatt, og
/// skattemeldingen trekker dem fra og regner samme skatt som regnskapet.
#[test]
fn skattemeldingen_holder_rentene_utenfor() {
    let vv = foer(BANK, &med(&[FORSKUDD, TILBAKE]));
    let yaml = d::config(md(&vv), SELSKAP, &ConfigInn { formuesverdi_aksjer: Some(20_000), ..Default::default() }).unwrap();
    assert!(yaml.contains("\n  renteinntekt_paa_skatt: 34\n"), "{yaml}");
    let (r, konfig) = config::les_skattemelding(&config::les_raa(&yaml).unwrap()).unwrap();
    let b = skatt::beregn_skatt(&r.resultat, &konfig);
    assert_eq!((b.skattepliktig_inntekt_brutto, b.beregnet_skatt, b.renteinntekt_paa_skatt), (4_100.0, 902.0, 34.0), "{yaml}");
    let bygget = kontroller("skatt-til-gode", &yaml);
    assert!(bygget.naeringsspesifikasjon.contains("<permanentForskjellstype>renteinntektPaaTilbakebetaltSkatt</permanentForskjellstype>"), "{}", bygget.naeringsspesifikasjon);
    for galt in ["5035", "-1"] {
        let endret = yaml.replace("renteinntekt_paa_skatt: 34", &format!("renteinntekt_paa_skatt: {galt}"));
        let feil = config::les_skattemelding(&config::les_raa(&endret).unwrap()).err().unwrap_or_else(|| panic!("{galt} ble godtatt"));
        assert_eq!(feil.felt, "skattemelding.renteinntekt_paa_skatt", "{}", feil.melding);
    }
}

/// Med øre regner regnskapet og skattemeldingen fortsatt samme skatt.
#[test]
fn oere_gir_samme_skatt_i_regnskapet_og_skattemeldingen() {
    let bank = BANK.replace("tilbakebetaling,3034", "tilbakebetaling,3034.50").replace("Kreditrenter,5000", "Kreditrenter,5000.40");
    let vv = foer(&bank, &med_saldo(&[("belop", "49134,90")], &[FORSKUDD, ("Skatteetaten tilbakebetaling", "skatt_tilbake", &[("renter", "34,50")])]));
    let md = md(&vv);
    assert_eq!(sjekk(md, Some(&Selskap::les(SELSKAP).unwrap())).unwrap().avvik, Vec::<String>::new(), "{md}");
    let yaml = d::config(md, SELSKAP, &ConfigInn { formuesverdi_aksjer: Some(20_000), ..Default::default() }).unwrap();
    let (r, konfig) = config::les_skattemelding(&config::les_raa(&yaml).unwrap()).unwrap();
    let b = skatt::beregn_skatt(&r.resultat.i_hele_kroner(), &konfig);
    assert!(rad(md, "Skattekostnad").contains(&format!("| {} |", b.beregnet_skatt as i64)), "{md}\n{yaml}");
    kontroller("skatt-til-gode-oere", &yaml);
}

/// Kontrollen fanger et regnskap der de skattefrie rentene er tatt bort for hånd.
#[test]
fn kontrollen_fanger_renter_som_er_flyttet() {
    let vv = foer(BANK, &med(&[FORSKUDD, TILBAKE]));
    let raden = "| Renter på tilbakebetalt skatt, skattefrie (skatteloven § 5-60), holdt utenfor | 34 |";
    let endret = md(&vv).replace(raden, &raden.replace("| 34 |", "| 0 |"));
    assert_ne!(endret, md(&vv));
    assert!(!sjekk(&endret, Some(&Selskap::les(SELSKAP).unwrap())).unwrap().avvik.is_empty(), "{endret}");
}

/// Kontrollen sier hvorfor et regnskap som er ført for hånd, ikke går gjennom: skatt til gode
/// 31.12, en tilbakebetaling som er for stor, og skatt ført til gode mens selskapet skylder skatt.
#[test]
fn kontrollen_sier_hva_som_er_galt_med_skatt_til_gode() {
    let vv = foer(BANK, &med(&[FORSKUDD, TILBAKE]));
    let (md, selskap) = (md(&vv), Selskap::les(SELSKAP).unwrap());
    let avvik = |fra: &str, til: &str| {
        assert!(md.contains(fra), "{fra}");
        sjekk(&md.replace(fra, til), Some(&selskap)).map(|k| k.avvik.join("\n")).unwrap_or_else(|e| e)
    };
    let tilbake = "| 2026-10-20 | Skatteetaten tilbakebetaling | 3 000 | Skatt til gode |";
    let uten = avvik(&format!("{tilbake}\n"), "");
    assert!(uten.contains("skatt til gode 31.12"), "{uten}");
    let for_stor = avvik(tilbake, &tilbake.replace("3 000", "3 500"));
    assert!(for_stor.contains("større enn skatten selskapet har til gode"), "{for_stor}");
    let foerste = "| 2026-02-15 | Skatteetaten forskuddsskatt 1. termin | -4 000 | Betalbar skatt |";
    let skylder = avvik(foerste, &foerste.replace("Betalbar skatt", "Skatt til gode"));
    assert!(skylder.contains("betalbar skatt i balansen"), "{skylder}");
}

/// En termin til Skatteetaten er ikke en termin på et lån: hjelpen om lån i banken hører
/// ikke hjemme på linja.
#[test]
fn en_termin_til_skatteetaten_er_ikke_en_betaling_paa_et_laan() {
    let vv = foer(BANK, AARSSLUTT);
    let s = vv.neste.as_ref().expect("spørsmålet om den andre terminen");
    assert!(s.hjelp.iter().all(|h| !h.contains("lån i banken")), "{:?}", s.hjelp);
}

/// Gjennomgangen viser de skattefrie rentene utenfor renteinntektene i skatteberegningen.
#[test]
fn gjennomgangen_holder_rentene_utenfor_inntekten() {
    let vv = foer(BANK, &med(&[FORSKUDD, TILBAKE]));
    let t = tempfile::tempdir().unwrap();
    std::fs::create_dir(t.path().join("2026")).unwrap();
    std::fs::write(t.path().join("selskap.yaml"), SELSKAP).unwrap();
    std::fs::write(t.path().join("2026/regnskap.md"), md(&vv)).unwrap();
    let g = ekorn_core::gjennomgang::bygg(t.path(), 2026, "2027-02-01").unwrap().tekst;
    let rad = |start: &str| g.lines().find(|l| l.starts_with(&format!("| {start}"))).unwrap_or_else(|| panic!("mangler raden {start}:\n{g}")).to_string();
    assert!(rad("Renteinntekter (fullt skattepliktige)").contains("| 5 000 kr |"), "{g}");
    assert!(rad("Renter på tilbakebetalt skatt, skattefrie").contains("| 34 kr |"), "{g}");
}
