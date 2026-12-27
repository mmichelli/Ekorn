//! Renter Skatteetaten legger på skatten: rentetillegg på restskatt som ikke er betalt innen
//! 31. mai, og renter når skatten er økt ved en endring. De er rentekostnad i regnskapet og gir
//! ikke fradrag i skattepliktig inntekt (skatteloven § 6-40 femte ledd bokstav b og c).
//! Tallene er syntetiske.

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
    foer_med_grunnlag(bank, svar).0
}

/// Som `foer`, med grunnlaget og svarene slik de står etterpå.
fn foer_med_grunnlag(bank: &str, svar: Svarene) -> (v::Veiviser, Grunnlag) {
    let mut g = Grunnlag { aar: 2026, selskap: Selskap::les(SELSKAP).unwrap(), bank: v::les_bankeksport(bank, 2026).unwrap(), fjor_md: None, svar: Svarliste::default(), megler: None };
    let mut brukt = vec![false; svar.len()];
    loop {
        let vv = v::kjor(&g).unwrap();
        let Some(s) = vv.neste.as_ref().filter(|s| s.feil.is_none()) else { return (vv, g) };
        let Some(i) = svar.iter().enumerate().position(|(i, (id, _, _))| !brukt[i] && (s.id == *id || s.tittel.contains(id) || s.tekst.contains(id))) else { return (vv, g) };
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

/// Renter 5 000 kr, bankgebyr 900 kr, og skatten for 2025 betalt i oktober med 58 kr i
/// rentetillegg.
const BANK: &str = "dato,beskrivelse,belop\n2026-03-31,Gebyr nettbank,-900\n2026-06-30,Kreditrenter,5000\n2026-10-20,Skatteetaten restskatt 2025,-5058\n";
const AARSSLUTT: Svarene = &[("fremfoert", "ingen", &[]), ("fjor", "tall", &[("andre_finansinntekter", "30000"), ("skattekostnad", "5000")]), ("kontoer", "nei", &[]), ("utenfor_ekorn", "nei", &[]), ("verdifall", "ja", &[]), ("saldo", "oppgi", &[("belop", "49042")]), ("ubetalte", "ingen", &[]), ("utbytte", "ingen", &[])];

fn med<'a>(ekstra: Svarene<'a>) -> Vec<(&'a str, &'a str, &'a [(&'a str, &'a str)])> {
    AARSSLUTT.iter().chain(ekstra).copied().collect()
}

const MED_RENTER: Svarene = &[("Skatteetaten restskatt", "skatt_rente", &[("renter", "58")])];

/// Betalingen er større enn skatten i balansen. Spørsmålet har et svar for skatten med renter,
/// sier hvor mye som er hva, og viser til loven.
#[test]
fn betalingen_kan_vaere_skatten_med_renter() {
    let vv = foer(BANK, AARSSLUTT);
    let s = vv.neste.as_ref().expect("spørsmålet om betalingen til Skatteetaten");
    assert!(s.tittel.contains("Skatteetaten") || s.tekst.contains("Skatteetaten"), "{} {}", s.tittel, s.tekst);
    let valg = s.valg.iter().find(|v| v.id == "skatt_rente").unwrap_or_else(|| panic!("{:?}", s.valg.iter().map(|v| &v.id).collect::<Vec<_>>()));
    assert!(valg.forklaring.contains("5 000 kr") && valg.forklaring.contains("58 kr"), "{}", valg.forklaring);
    assert!(valg.felt.iter().any(|f| f.id == "renter" && !f.valgfritt), "{:?}", valg.felt.iter().map(|f| &f.id).collect::<Vec<_>>());
    assert!(s.hjelp.iter().any(|h| h.contains("31. mai") && h.contains("58 kr")), "{:?}", s.hjelp);
    assert!(s.lov.iter().any(|l| l == "sktl 6-40"), "{:?}", s.lov);
    // Renter alene er også et svar, for en betaling som bare er renter.
    assert!(s.valg.iter().any(|v| v.id == "rente_skatt"), "{:?}", s.valg.iter().map(|v| &v.id).collect::<Vec<_>>());
    // Ekorn velger ikke selv: eieren ser i skatteoppgjøret.
    assert!(vv.ferdige.iter().all(|f| !f.utfall.contains("Renter på skatt")), "{:?}", vv.ferdige.iter().map(|f| &f.utfall).collect::<Vec<_>>());
}

/// Skatten gjør opp gjelden, og rentene er rentekostnad uten fradrag: renter 5 000 kr minus
/// bankgebyret på 900 kr er 4 100 kr, og 22 % er 902 kr.
#[test]
fn rentene_er_kostnad_i_regnskapet_uten_fradrag_i_skatten() {
    let vv = foer(BANK, &med(MED_RENTER));
    let md = md(&vv);
    let kontroll = sjekk(md, Some(&Selskap::les(SELSKAP).unwrap())).unwrap();
    assert_eq!(kontroll.avvik, Vec::<String>::new(), "{md}");
    assert!(kontroll.spor.iter().any(|p| matches!(p.hendelse, Hendelse::SkattBetalt { belop: 500_000 })), "{md}");
    assert!(kontroll.spor.iter().any(|p| matches!(p.hendelse, Hendelse::RenteAvSkatt { belop: 5_800 })), "{md}");
    assert!(rad(md, "Rentekostnader").contains("| 58 |"), "{md}");
    assert!(rad(md, "Renter på skatt uten fradrag").contains("| 58 |"), "{md}");
    assert!(rad(md, "Skattepliktig inntekt før fradrag").contains("| 4 100 |"), "{md}");
    assert!(rad(md, "Skattekostnad").contains("| 902 |"), "{md}");
    assert!(rad(md, "Betalbar skatt").contains("| 902 | 5 000 |"), "{md}");
    assert!(rad(md, "**Årsresultat**").contains("3 140"), "{md}");
    let linjer: Vec<&str> = md.lines().filter(|l| l.starts_with("| 2026-10-20 | Skatteetaten restskatt 2025 |")).collect();
    assert_eq!(linjer.len(), 2, "{md}");
    assert!(linjer.iter().any(|l| l.contains("| -5 000 |")) && linjer.iter().any(|l| l.contains("| -58 |") && l.contains("Renter på skatt uten fradrag")), "{linjer:?}");
    fixtur("regnskap.rente-av-skatt.2026.md", md);
}

/// Eieren skriver rentene slik skatteoppgjøret viser dem. Er de ikke det betalingen er større
/// enn skatten i balansen med, krevde Skatteetaten en annen skatt enn regnskapet har, og det
/// fører ikke Ekorn.
#[test]
fn rentene_staar_i_svaret_og_maa_stemme_med_betalingen() {
    for feil in ["", "0", "50", "60"] {
        let felt = [("renter", feil)];
        let svar = [("Skatteetaten restskatt", "skatt_rente", &felt[..])];
        let vv = foer(BANK, &med(&svar));
        let s = vv.neste.as_ref().unwrap_or_else(|| panic!("{feil}: året ble ført"));
        assert!(s.feil.as_ref().is_some_and(|f| f.contains("58 kr") && f.contains("5 000 kr")), "{feil}: {:?}", s.feil);
        assert!(feil.is_empty() || feil == "0" || s.feil.as_ref().is_some_and(|f| f.contains("en annen skatt")), "{feil}: {:?}", s.feil);
        assert!(vv.regnskap_md.is_none());
    }
}

/// Endres skatten i balansen etter at svaret er gitt, deles ikke betalingen på nytt i
/// stillhet: da ville forskjellen bli ført som renter. Spørsmålet stilles igjen.
#[test]
fn et_lagret_svar_deles_ikke_paa_nytt_naar_skatten_i_balansen_endres() {
    let (vv, mut g) = foer_med_grunnlag(BANK, &med(MED_RENTER));
    assert!(vv.regnskap_md.is_some());
    g.selskap = Selskap::les(&SELSKAP.replace("betalbar_skatt: 5000", "betalbar_skatt: 4900").replace("annen_egenkapital: 35000", "annen_egenkapital: 35100")).unwrap();
    let vv = v::kjor(&g).unwrap();
    assert!(vv.regnskap_md.is_none(), "{:?}", vv.regnskap_md);
    let s = vv.neste.as_ref().expect("spørsmålet om betalingen stilles på nytt");
    assert!(s.tekst.contains("Skatteetaten restskatt 2025"), "{}", s.tekst);
    assert!(s.feil.as_ref().is_some_and(|f| f.contains("158 kr") && f.contains("4 900 kr") && f.contains("58 kr")), "{:?}", s.feil);
}

/// Gjennomgangen viser skatteberegningen for den som ser over året: fradraget er uten rentene
/// på skatt, og de står på sin egen rad, slik de gjør i regnskapet.
#[test]
fn gjennomgangen_holder_rentene_paa_skatt_utenfor_fradraget() {
    let vv = foer(BANK, &med(MED_RENTER));
    let t = tempfile::tempdir().unwrap();
    std::fs::create_dir(t.path().join("2026")).unwrap();
    std::fs::write(t.path().join("selskap.yaml"), SELSKAP).unwrap();
    std::fs::write(t.path().join("2026/regnskap.md"), md(&vv)).unwrap();
    let g = ekorn_core::gjennomgang::bygg(t.path(), 2026, "2027-02-01").unwrap().tekst;
    let rad = |start: &str| g.lines().find(|l| l.starts_with(&format!("| {start}"))).unwrap_or_else(|| panic!("mangler raden {start}:\n{g}")).to_string();
    assert!(rad("Fradrag: driftskostnader og rentekostnader").contains("| 900 kr |"), "{g}");
    assert!(rad("Renter på skatt uten fradrag (rentetillegg), holdt utenfor").contains("| 58 kr |"), "{g}");
    assert!(rad("Skattepliktig inntekt før fremført underskudd").contains("| 4 100 kr |"), "{g}");
}

/// Skatteoppgjøret er bilaget for begge delene.
#[test]
fn skatteoppgjoeret_er_bilaget() {
    let vv = foer(BANK, &med(MED_RENTER));
    let krav: Vec<&v::Bilagskrav> = vv.bilag.iter().filter(|b| b.gjelder.contains("Skatteetaten restskatt 2025")).collect();
    assert!(!krav.is_empty() && krav.iter().all(|b| b.paakrevd && b.dokument.contains("Skatteoppgjøret")), "{:?}", vv.bilag.iter().map(|b| (&b.gjelder, &b.dokument)).collect::<Vec<_>>());
}

/// Står rentene på en egen linje i banken, føres den alene, og skatten gjør opp gjelden som før.
#[test]
fn renter_paa_en_egen_linje() {
    let bank = "dato,beskrivelse,belop\n2026-03-31,Gebyr nettbank,-900\n2026-06-30,Kreditrenter,5000\n2026-10-20,Skatteetaten restskatt 2025,-5000\n2026-10-20,Skatteetaten rentetillegg 2025,-58\n";
    let vv = foer(bank, &med(&[("Skatteetaten rentetillegg", "rente_skatt", &[])]));
    let md = md(&vv);
    assert_eq!(sjekk(md, Some(&Selskap::les(SELSKAP).unwrap())).unwrap().avvik, Vec::<String>::new(), "{md}");
    assert!(rad(md, "Renter på skatt uten fradrag").contains("| 58 |"), "{md}");
    assert!(rad(md, "Skattekostnad").contains("| 902 |"), "{md}");
    assert!(rad(md, "Betalbar skatt").contains("| 902 | 5 000 |"), "{md}");
    // Betalingen av skatten kjenner Ekorn igjen selv.
    assert!(vv.ferdige.iter().any(|f| f.automatisk && f.utfall == "Betalbar skatt"), "{:?}", vv.ferdige.iter().map(|f| &f.utfall).collect::<Vec<_>>());
}

/// En betaling som ikke er større enn skatten i balansen, har ikke svaret med renter.
#[test]
fn uten_mer_enn_skatten_er_alt_som_foer() {
    let bank = "dato,beskrivelse,belop\n2026-03-31,Gebyr nettbank,-900\n2026-06-30,Kreditrenter,5000\n2026-05-20,Skatteetaten restskatt 2025,-5000\n";
    let vv = foer(bank, &[("fremfoert", "ingen", &[]), ("fjor", "tall", &[("andre_finansinntekter", "30000"), ("skattekostnad", "5000")]), ("kontoer", "nei", &[]), ("utenfor_ekorn", "nei", &[]), ("verdifall", "ja", &[]), ("saldo", "oppgi", &[("belop", "49100")]), ("ubetalte", "ingen", &[]), ("utbytte", "ingen", &[])]);
    let md = md(&vv);
    assert!(rad(md, "Rentekostnader").contains("| 0 |"), "{md}");
    assert!(!md.contains("Renter på skatt uten fradrag"), "{md}");
    assert!(vv.ferdige.iter().all(|f| f.spoersmaal.as_ref().is_none_or(|s| s.valg.iter().all(|v| v.id != "skatt_rente"))));
}

/// Tallgrunnlaget sier hvor mye av rentekostnadene som er renter på skatt, og skattemeldingen
/// legger dem til igjen som «rentekostnad på fastsatt skatt» og regner samme skatt som regnskapet.
#[test]
fn skattemeldingen_legger_rentene_til_igjen() {
    let vv = foer(BANK, &med(MED_RENTER));
    let yaml = d::config(md(&vv), SELSKAP, &ConfigInn { formuesverdi_aksjer: Some(20_000), ..Default::default() }).unwrap();
    assert!(yaml.contains("\n  rentekostnad_paa_skatt: 58\n"), "{yaml}");
    let (r, konfig) = config::les_skattemelding(&config::les_raa(&yaml).unwrap()).unwrap();
    let b = skatt::beregn_skatt(&r.resultat, &konfig);
    assert_eq!((b.skattepliktig_inntekt_brutto, b.beregnet_skatt, b.rentekostnad_paa_skatt), (4_100.0, 902.0, 58.0), "{yaml}");
    let bygget = kontroller("rente-av-skatt", &yaml);
    assert!(bygget.naeringsspesifikasjon.contains("<permanentForskjellstype>rentekostnadPaaFastsattSkatt</permanentForskjellstype>"), "{}", bygget.naeringsspesifikasjon);
}

/// Med øre regner regnskapet og skattemeldingen fortsatt samme skatt: linja i resultatet
/// rundes, og så tillegget.
#[test]
fn oere_gir_samme_skatt_i_regnskapet_og_skattemeldingen() {
    let bank = BANK.replace("-5058", "-5058.50").replace("Kreditrenter,5000", "Kreditrenter,5000.40");
    let svar: Vec<_> = med(&[("Skatteetaten restskatt", "skatt_rente", &[("renter", "58,50")])]).into_iter().map(|s| if s.0 == "saldo" { ("saldo", "oppgi", &[("belop", "49041,90")][..]) } else { s }).collect();
    let vv = foer(&bank, &svar);
    let md = md(&vv);
    assert_eq!(sjekk(md, Some(&Selskap::les(SELSKAP).unwrap())).unwrap().avvik, Vec::<String>::new(), "{md}");
    let yaml = d::config(md, SELSKAP, &ConfigInn { formuesverdi_aksjer: Some(20_000), ..Default::default() }).unwrap();
    let (r, konfig) = config::les_skattemelding(&config::les_raa(&yaml).unwrap()).unwrap();
    let b = skatt::beregn_skatt(&r.resultat.i_hele_kroner(), &konfig);
    // Renteinntektene er 5 000 kr, gebyret 900 kr, og rentekostnadene på 58,50 kr er alle renter på skatt.
    assert_eq!(b.skattepliktig_inntekt_brutto, 4_100.0, "{yaml}");
    assert!(rad(md, "Skattekostnad").contains(&format!("| {} |", b.beregnet_skatt as i64)), "{md}");
    kontroller("rente-av-skatt-oere", &yaml);
}

/// Tallgrunnlaget kan ikke ha mer i renter på skatt enn det er rentekostnader.
#[test]
fn tallgrunnlaget_kan_ikke_ha_mer_renter_paa_skatt_enn_rentekostnader() {
    let vv = foer(BANK, &med(MED_RENTER));
    let yaml = d::config(md(&vv), SELSKAP, &ConfigInn { formuesverdi_aksjer: Some(20_000), ..Default::default() }).unwrap();
    for galt in ["59", "-1"] {
        let endret = yaml.replace("rentekostnad_paa_skatt: 58", &format!("rentekostnad_paa_skatt: {galt}"));
        let feil = config::les_skattemelding(&config::les_raa(&endret).unwrap()).err().unwrap_or_else(|| panic!("{galt} ble godtatt"));
        assert_eq!(feil.felt, "skattemelding.rentekostnad_paa_skatt", "{}", feil.melding);
    }
}

/// Kontrollen fanger et regnskap der rentene er flyttet til vanlige rentekostnader for hånd.
#[test]
fn kontrollen_fanger_renter_som_er_flyttet() {
    let vv = foer(BANK, &med(MED_RENTER));
    let raden = "| Renter på skatt uten fradrag (rentetillegg), holdt utenfor | 58 |";
    let endret = md(&vv).replace(raden, &raden.replace("| 58 |", "| 0 |"));
    assert_ne!(endret, md(&vv));
    let avvik = sjekk(&endret, Some(&Selskap::les(SELSKAP).unwrap())).unwrap().avvik;
    assert!(!avvik.is_empty(), "{endret}");
}

// --- Forsinkelsesrenter ----------------------------------------------------------------
//
// Betales skatten etter forfall, kommer forsinkelsesrenter i tillegg (skattebetalingsloven
// § 11-1). De er ikke blant unntakene i skatteloven § 6-40 femte ledd, og gir fradrag som
// andre renter av gjeld (første ledd).

fn med_saldo<'a>(saldo: &'a [(&'a str, &'a str)], ekstra: Svarene<'a>) -> Vec<(&'a str, &'a str, &'a [(&'a str, &'a str)])> {
    AARSSLUTT.iter().map(|s| if s.0 == "saldo" { (s.0, s.1, saldo) } else { *s }).chain(ekstra.iter().copied()).collect()
}

/// Skatten for 2025 betalt for sent, i januar året etter forfall: 5 000 kr i skatt, 58 kr i
/// rentetillegg og 40 kr i forsinkelsesrenter.
const BANK_SENT: &str = "dato,beskrivelse,belop\n2026-03-31,Gebyr nettbank,-900\n2026-06-30,Kreditrenter,5000\n2026-12-15,Skatteetaten restskatt 2025,-5098\n";

/// Spørsmålet om en betaling som er større enn skatten, har et svar for forsinkelsesrenter,
/// med et felt for hvor mye de er, og et svar for forsinkelsesrenter alene.
#[test]
fn betalingen_kan_ha_forsinkelsesrenter() {
    let vv = foer(BANK_SENT, AARSSLUTT);
    let s = vv.neste.as_ref().expect("spørsmålet om betalingen til Skatteetaten");
    let ider: Vec<&String> = s.valg.iter().map(|v| &v.id).collect();
    let valg = s.valg.iter().find(|v| v.id == "skatt_forsinket").unwrap_or_else(|| panic!("{ider:?}"));
    assert!(valg.felt.iter().any(|f| f.id == "forsinkelsesrenter" && !f.valgfritt) && valg.felt.iter().any(|f| f.id == "rentetillegg" && f.valgfritt), "{:?}", valg.felt.iter().map(|f| &f.id).collect::<Vec<_>>());
    assert!(valg.forklaring.contains("fradrag"), "{}", valg.forklaring);
    let alene = s.valg.iter().find(|v| v.id == "forsinkelsesrente").unwrap_or_else(|| panic!("{ider:?}"));
    assert!(alene.forklaring.contains("fradrag") && !alene.utenfor, "{}", alene.forklaring);
    assert!(s.hjelp.iter().any(|h| h.contains("forsinkelsesrenter") && !h.contains("utenfor det Ekorn fører.") || h.contains("forfall")), "{:?}", s.hjelp);
    // Det som er utenfor, nevner ikke lenger forsinkelsesrenter.
    assert!(s.valg.iter().filter(|v| v.utenfor).all(|v| !v.tekst.contains("forsinkelsesrenter")), "{:?}", s.valg.iter().filter(|v| v.utenfor).map(|v| &v.tekst).collect::<Vec<_>>());
}

/// Skatten gjør opp gjelden, rentetillegget er uten fradrag, og forsinkelsesrentene gir
/// fradrag: renter 5 000 kr minus gebyret på 900 kr og forsinkelsesrentene på 40 kr er
/// 4 060 kr, og 22 % er 893 kr.
#[test]
fn forsinkelsesrentene_gir_fradrag_og_rentetillegget_ikke() {
    let vv = foer(BANK_SENT, &med_saldo(&[("belop", "49002")], &[("Skatteetaten restskatt", "skatt_forsinket", &[("forsinkelsesrenter", "40"), ("rentetillegg", "58")])]));
    let md = md(&vv);
    let kontroll = sjekk(md, Some(&Selskap::les(SELSKAP).unwrap())).unwrap();
    assert_eq!(kontroll.avvik, Vec::<String>::new(), "{md}");
    assert!(kontroll.spor.iter().any(|p| matches!(p.hendelse, Hendelse::SkattBetalt { belop: 500_000 })), "{md}");
    assert!(kontroll.spor.iter().any(|p| matches!(p.hendelse, Hendelse::RenteAvSkatt { belop: 5_800 })), "{md}");
    assert!(kontroll.spor.iter().any(|p| matches!(p.hendelse, Hendelse::Debetrente { belop: 4_000 })), "{md}");
    assert!(rad(md, "Rentekostnader").contains("| 98 |"), "{md}");
    assert!(rad(md, "Renter på skatt uten fradrag").contains("| 58 |"), "{md}");
    assert!(rad(md, "Skattepliktig inntekt før fradrag").contains("| 4 060 |"), "{md}");
    assert!(rad(md, "Skattekostnad").contains("| 893 |"), "{md}");
    let linjer: Vec<&str> = md.lines().filter(|l| l.starts_with("| 2026-12-15 | Skatteetaten restskatt 2025 |")).collect();
    assert_eq!(linjer.len(), 3, "{md}");
    assert!(linjer.iter().any(|l| l.contains("| -40 |") && l.ends_with("| Rentekostnader |")), "{linjer:?}");
    // Kravet fra Skatteetaten er bilaget: skatteoppgjøret alene viser ikke forsinkelsesrentene.
    let krav: Vec<&v::Bilagskrav> = vv.bilag.iter().filter(|b| b.gjelder.contains("Skatteetaten restskatt 2025")).collect();
    assert!(krav.len() == 1 && krav[0].paakrevd && krav[0].dokument.contains("Kravet fra Skatteetaten") && krav[0].dokument.contains("forsinkelsesrentene"), "{:?}", vv.bilag.iter().map(|b| (&b.gjelder, &b.dokument)).collect::<Vec<_>>());
}

/// Er hele resten forsinkelsesrenter, er det ikke noe rentetillegg: 5 000 kr i skatt og 98 kr
/// i forsinkelsesrenter gir fradrag for alle 98.
#[test]
fn hele_resten_kan_vaere_forsinkelsesrenter() {
    let vv = foer(BANK_SENT, &med_saldo(&[("belop", "49002")], &[("Skatteetaten restskatt", "skatt_forsinket", &[("forsinkelsesrenter", "98")])]));
    let md = md(&vv);
    assert_eq!(sjekk(md, Some(&Selskap::les(SELSKAP).unwrap())).unwrap().avvik, Vec::<String>::new(), "{md}");
    assert!(rad(md, "Rentekostnader").contains("| 98 |"), "{md}");
    assert!(!md.contains("Renter på skatt uten fradrag"), "{md}");
    assert!(rad(md, "Skattepliktig inntekt før fradrag").contains("| 4 002 |"), "{md}");
}

/// Forsinkelsesrentene kan ikke være null, og de to rentene skal til sammen være det
/// betalingen er større enn skatten i balansen med. Ellers ville resten bli ført som
/// rentetillegg uten at eieren har sagt det.
#[test]
fn rentene_skal_til_sammen_vaere_resten_av_betalingen() {
    for (forsinket, tillegg) in [("0", ""), ("99", ""), ("", ""), ("40", ""), ("40", "50"), ("40", "60"), ("98", "1")] {
        let felt = [("forsinkelsesrenter", forsinket), ("rentetillegg", tillegg)];
        let svar = [("Skatteetaten restskatt", "skatt_forsinket", &felt[..])];
        let vv = foer(BANK_SENT, &med_saldo(&[("belop", "49002")], &svar));
        let s = vv.neste.as_ref().unwrap_or_else(|| panic!("{forsinket} og {tillegg}: året ble ført"));
        assert!(s.feil.as_ref().is_some_and(|f| f.contains("98 kr")), "{forsinket} og {tillegg}: {:?}", s.feil);
    }
}

/// Forsinkelsesrenter på en egen linje i banken: rentekostnad med fradrag, og kravet fra
/// Skatteetaten er bilaget.
#[test]
fn forsinkelsesrenter_paa_en_egen_linje() {
    let bank = "dato,beskrivelse,belop\n2026-03-31,Gebyr nettbank,-900\n2026-06-30,Kreditrenter,5000\n2026-10-20,Skatteetaten restskatt 2025,-5000\n2026-12-15,Skatteetaten forsinkelsesrenter,-40\n";
    let vv = foer(bank, &med_saldo(&[("belop", "49060")], &[("Skatteetaten forsinkelsesrenter", "forsinkelsesrente", &[])]));
    let md = md(&vv);
    assert_eq!(sjekk(md, Some(&Selskap::les(SELSKAP).unwrap())).unwrap().avvik, Vec::<String>::new(), "{md}");
    assert!(rad(md, "Rentekostnader").contains("| 40 |"), "{md}");
    assert!(!md.contains("Renter på skatt uten fradrag"), "{md}");
    assert!(rad(md, "Skattekostnad").contains("| 893 |"), "{md}");
    let krav: Vec<&v::Bilagskrav> = vv.bilag.iter().filter(|b| b.gjelder.contains("forsinkelsesrenter")).collect();
    assert!(krav.len() == 1 && krav[0].paakrevd && krav[0].dokument.contains("Skatteetaten"), "{:?}", vv.bilag.iter().map(|b| (&b.gjelder, &b.dokument)).collect::<Vec<_>>());
    // Ekorn velger ikke selv, heller ikke når teksten sier det.
    assert!(vv.ferdige.iter().filter(|f| f.automatisk).all(|f| f.utfall != "Rentekostnader"), "{:?}", vv.ferdige.iter().map(|f| (&f.utfall, f.automatisk)).collect::<Vec<_>>());
}
