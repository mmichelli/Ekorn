//! Kostnader som ikke gir fradrag i skattepliktig inntekt: tvangsmulkt, forsinkelsesgebyr,
//! tilleggsskatt, bøter og gaver. De er kostnader i regnskapet, og legges til igjen i
//! skattemeldingen (permanent forskjell). Tallene er syntetiske.

use ekorn_core::dokumenter::{self as d, ConfigInn};
use ekorn_core::innsending::{config, skatt};
use ekorn_core::modell::Hendelse;
use ekorn_core::spor::{sjekk, Selskap};
use ekorn_core::veiviser::{self as v, Grunnlag, Svar, Svarliste};

mod brreg_skjema;
mod innsending_felles;

use innsending_felles::kontroller;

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
  annen_egenkapital: 40000
eierposter:
  - selskap: "Alfa AS"
    org_nummer: "912345678"
    eierandel_prosent: 100
    kostpris: 20000
"#;

type Svarene<'a> = &'a [(&'a str, &'a str, &'a [(&'a str, &'a str)])];

/// Svarer på hvert spørsmål etter id-en, eller etter en del av tittelen (banklinjene). Hvert
/// svar brukes én gang, så et spørsmål som kommer igjen får det neste svaret med samme id.
fn foer(bank: &str, svar: Svarene) -> v::Veiviser {
    let mut g = Grunnlag { aar: 2026, selskap: Selskap::les(SELSKAP).unwrap(), bank: v::les_bankeksport(bank, 2026).unwrap(), fjor_md: None, svar: Svarliste::default(), megler: None };
    let mut brukt = vec![false; svar.len()];
    loop {
        let vv = v::kjor(&g).unwrap();
        let Some(s) = vv.neste.as_ref().filter(|s| s.feil.is_none()) else { return vv };
        // Et annet selskap i konsernet gir oversikten over rentene: testene her gjelder noe annet.
        if s.id == "rentebegrensning" {
            g.svar.legg_til(Svar::ny(s, "annet", &[("navn", "Konsernregnskap AS"), ("org_nummer", "911111128")]));
            continue;
        }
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

/// Renter 5 000 kr, bankgebyr 900 kr, forsinkelsesgebyr 1 340 kr og tvangsmulkt 668 kr.
const BANK: &str = "dato,beskrivelse,belop\n2026-03-31,Gebyr nettbank,-900\n2026-06-30,Kreditrenter,5000\n2026-08-20,Forsinkelsesgebyr Regnskapsregisteret,-1340\n2026-09-10,Tvangsmulkt Skatteetaten,-668\n";
const AARSSLUTT: Svarene = &[("fremfoert", "ingen", &[]), ("fjor", "ingen", &[]), ("kontoer", "nei", &[]), ("utenfor_ekorn", "nei", &[]), ("verdifall", "ja", &[]), ("saldo", "oppgi", &[("belop", "52092")]), ("ubetalte", "ingen", &[]), ("utbytte", "ingen", &[])];

fn med<'a>(ekstra: Svarene<'a>) -> Vec<(&'a str, &'a str, &'a [(&'a str, &'a str)])> {
    AARSSLUTT.iter().chain(ekstra).copied().collect()
}

const UTEN: Svarene = &[("Forsinkelsesgebyr", "kostnad_uten_fradrag", &[]), ("Tvangsmulkt", "kostnad_uten_fradrag", &[])];

/// Spørsmålet om gebyret har et svar for en kostnad som ikke gir fradrag, og sier hva det betyr.
#[test]
fn gebyret_kan_foeres_uten_fradrag() {
    let vv = foer(BANK, AARSSLUTT);
    let s = vv.neste.as_ref().expect("spørsmålet om gebyret");
    assert!(s.tittel.contains("Forsinkelsesgebyr") || s.tekst.contains("Forsinkelsesgebyr"), "{} {}", s.tittel, s.tekst);
    let valg = s.valg.iter().find(|v| v.id == "kostnad_uten_fradrag").unwrap_or_else(|| panic!("{:?}", s.valg.iter().map(|v| &v.id).collect::<Vec<_>>()));
    assert!(valg.forklaring.contains("skattemeldingen"), "{}", valg.forklaring);
    assert!(s.hjelp.iter().any(|h| h.contains("ikke gir fradrag")), "{:?}", s.hjelp);
}

/// Begge kostnadene står i regnskapet, og ingen av dem er trukket fra i skattepliktig inntekt:
/// renter 5 000 kr minus bankgebyret på 900 kr er 4 100 kr, og 22 % er 902 kr.
#[test]
fn kostnaden_staar_i_regnskapet_uten_fradrag_i_skatten() {
    let vv = foer(BANK, &med(UTEN));
    let md = md(&vv);
    let kontroll = sjekk(md, Some(&Selskap::les(SELSKAP).unwrap())).unwrap();
    assert_eq!(kontroll.avvik, Vec::<String>::new(), "{md}");
    assert_eq!(kontroll.spor.iter().filter(|p| matches!(p.hendelse, Hendelse::KostnadUtenFradrag { .. })).count(), 2);
    assert!(rad(md, "Andre driftskostnader").contains("| 2 908 |"), "{md}");
    assert!(rad(md, "Driftskostnader uten fradrag").contains("| 2 008 |"), "{md}");
    assert!(rad(md, "Skattepliktig inntekt før fradrag").contains("| 4 100 |"), "{md}");
    assert!(rad(md, "Skattekostnad").contains("| 902 |"), "{md}");
    assert!(rad(md, "**Årsresultat**").contains("1 190"), "{md}");
    assert!(md.lines().any(|l| l.contains("Tvangsmulkt Skatteetaten") && l.contains("Andre driftskostnader uten fradrag")), "{md}");
    // Svaret er tatt: linjene er ikke merket som en vanlig kostnad til det offentlige.
    assert!(vv.ferdige.iter().all(|f| f.flagg.is_none()), "{:?}", vv.ferdige.iter().filter_map(|f| f.flagg.clone()).collect::<Vec<_>>());
    fixtur("regnskap.uten-fradrag.2026.md", md);
}

/// Svares det vanlig kostnad på en betaling til det offentlige, blir linja merket som før,
/// og merknaden peker på svaret uten fradrag.
#[test]
fn vanlig_kostnad_til_det_offentlige_merkes_fortsatt() {
    let vv = foer(BANK, &med(&[("Forsinkelsesgebyr", "kostnad", &[]), ("Tvangsmulkt", "kostnad", &[])]));
    let flagg: Vec<String> = vv.ferdige.iter().filter_map(|f| f.flagg.clone()).collect();
    assert_eq!(flagg.len(), 2, "{flagg:?}");
    assert!(flagg.iter().all(|f| f.contains("ikke gir fradrag")), "{flagg:?}");
    assert!(rad(md(&vv), "Skattepliktig inntekt før fradrag").contains("| 2 092 |"));
}

/// Tallgrunnlaget sier hvor mye som ikke gir fradrag, og skattemeldingen legger det til igjen
/// som en permanent forskjell og regner den samme skatten som regnskapet.
#[test]
fn skattemeldingen_legger_kostnaden_til_igjen() {
    let vv = foer(BANK, &med(UTEN));
    let yaml = d::config(md(&vv), SELSKAP, &ConfigInn { formuesverdi_aksjer: Some(20_000), ..Default::default() }).unwrap();
    assert!(yaml.contains("\n  kostnader_uten_fradrag: 2008\n"), "{yaml}");
    let (r, konfig) = config::les_skattemelding(&config::les_raa(&yaml).unwrap()).unwrap();
    let b = skatt::beregn_skatt(&r.resultat, &konfig);
    assert_eq!((b.skattepliktig_inntekt_brutto, b.beregnet_skatt, b.kostnader_uten_fradrag), (4_100.0, 902.0, 2_008.0), "{yaml}");
    let bygg = kontroller("uten-fradrag", &yaml);
    assert!(bygg.naeringsspesifikasjon.contains("<permanentForskjellstype>ikkeFradragsberettigetKostnad</permanentForskjellstype>"), "{}", bygg.naeringsspesifikasjon);
}

/// Et år uten slike kostnader har ikke linja i tallgrunnlaget, og ikke raden i regnskapet.
#[test]
fn uten_slike_kostnader_er_alt_som_foer() {
    let bank = "dato,beskrivelse,belop\n2026-03-31,Gebyr nettbank,-900\n2026-06-30,Kreditrenter,5000\n";
    let mut svar = AARSSLUTT.to_vec();
    svar[5] = ("saldo", "oppgi", &[("belop", "54100")]);
    let vv = foer(bank, &svar);
    let md = md(&vv);
    assert!(!md.contains("uten fradrag"), "{md}");
    let yaml = d::config(md, SELSKAP, &ConfigInn { formuesverdi_aksjer: Some(20_000), ..Default::default() }).unwrap();
    assert!(!yaml.contains("\n  kostnader_uten_fradrag:"), "{yaml}");
}

/// Øre: fradraget er linja i hele kroner minus tillegget i hele kroner, likt i regnskapet og
/// i skattemeldingen.
#[test]
fn oere_gir_samme_skatt_i_regnskapet_og_skattemeldingen() {
    let bank = "dato,beskrivelse,belop\n2026-03-31,Gebyr nettbank,-900.50\n2026-06-30,Kreditrenter,5000\n2026-08-20,Forsinkelsesgebyr Regnskapsregisteret,-1340.50\n";
    let mut svar = med(UTEN);
    svar[5] = ("saldo", "oppgi", &[("belop", "52759")]);
    let vv = foer(bank, &svar);
    let md = md(&vv);
    assert_eq!(sjekk(md, Some(&Selskap::les(SELSKAP).unwrap())).unwrap().avvik, Vec::<String>::new(), "{md}");
    let yaml = d::config(md, SELSKAP, &ConfigInn { formuesverdi_aksjer: Some(20_000), ..Default::default() }).unwrap();
    let (r, konfig) = config::les_skattemelding(&config::les_raa(&yaml).unwrap()).unwrap();
    let b = skatt::beregn_skatt(&r.resultat.i_hele_kroner(), &konfig);
    // Driftskostnadene er 2 241,00 kr, og 1 340,50 kr uten fradrag er 1 340 kr: fradraget er 901 kr.
    assert_eq!(b.skattepliktig_inntekt_brutto, 4_099.0, "{yaml}");
    assert!(rad(md, "Skattepliktig inntekt før fradrag").contains("| 4 099 |"), "{md}");
    assert!(rad(md, "Skattekostnad").contains(&format!("| {} |", b.beregnet_skatt as i64)), "{md}");
}

/// En regning som er ubetalt 31.12 føres alltid med fradrag. Ser den ut til å være et gebyr
/// eller en mulkt til det offentlige, sier Ekorn fra i stedet for å trekke den fra i stillhet.
#[test]
fn ubetalt_regning_til_det_offentlige_merkes() {
    let bank = "dato,beskrivelse,belop\n2026-03-31,Gebyr nettbank,-900\n2026-06-30,Kreditrenter,5000\n";
    let mut svar = AARSSLUTT.to_vec();
    svar[5] = ("saldo", "oppgi", &[("belop", "54100")]);
    svar[6] = ("ubetalte", "legg_til", &[("leverandoer", "Forsinkelsesgebyr Regnskapsregisteret"), ("fakturadato", "2026-12-10"), ("belop", "1340")]);
    svar.push(("ubetalte", "ferdig", &[]));
    let vv = foer(bank, &svar);
    let flagg = vv.ferdige.iter().find(|f| f.id == "ubetalte").and_then(|f| f.flagg.clone()).unwrap_or_else(|| panic!("ubetalte er ikke merket: {:?}", vv.neste.as_ref().map(|s| (&s.id, &s.feil))));
    assert!(flagg.contains("Forsinkelsesgebyr Regnskapsregisteret") && flagg.contains("med fradrag"), "{flagg}");
    // En vanlig regning merkes ikke.
    svar[6] = ("ubetalte", "legg_til", &[("leverandoer", "Regnskapsfører AS"), ("fakturadato", "2026-12-10"), ("belop", "1340")]);
    let vv = foer(bank, &svar);
    assert!(vv.ferdige.iter().find(|f| f.id == "ubetalte").expect("ubetalte").flagg.is_none());
}

/// Kostnadene uten fradrag er en del av andre driftskostnader. Et tallgrunnlag der de er
/// flere enn det, eller negative, blir avvist før noe bygges.
#[test]
fn tallgrunnlaget_kan_ikke_ha_mer_uten_fradrag_enn_det_er_kostnader() {
    let vv = foer(BANK, &med(UTEN));
    let yaml = d::config(md(&vv), SELSKAP, &ConfigInn { formuesverdi_aksjer: Some(20_000), ..Default::default() }).unwrap();
    for galt in ["2909", "-1"] {
        let endret = yaml.replace("kostnader_uten_fradrag: 2008", &format!("kostnader_uten_fradrag: {galt}"));
        let feil = config::les_skattemelding(&config::les_raa(&endret).unwrap()).err().unwrap_or_else(|| panic!("{galt} ble godtatt"));
        assert_eq!(feil.felt, "skattemelding.kostnader_uten_fradrag", "{}", feil.melding);
    }
    assert!(config::les_skattemelding(&config::les_raa(&yaml.replace("kostnader_uten_fradrag: 2008", "kostnader_uten_fradrag: 2908")).unwrap()).is_ok());
}

/// En gave eller en bot ført som en vanlig kostnad får fradrag uten at noen ser det. Sier
/// teksten det, sier Ekorn fra, og et svar som vanlig kostnad blir merket.
#[test]
fn en_gave_eller_en_bot_foert_som_vanlig_kostnad_merkes() {
    for tekst in ["Gave Blomsterbutikken", "Parkering bot Oslo kommune", "Forelegg"] {
        let bank = format!("dato,beskrivelse,belop\n2026-05-02,{tekst},-2000\n");
        let vv = foer(&bank, &[("fremfoert", "ingen", &[]), ("fjor", "ingen", &[])]);
        let s = vv.neste.as_ref().unwrap_or_else(|| panic!("{tekst}: linja ble ikke spurt om"));
        assert!(s.tekst.contains(tekst), "{tekst}: {}", s.tekst);
        let hjelp = s.hjelp.join(" ");
        assert!(hjelp.contains("gave eller en bot") && hjelp.contains("ikke fradrag"), "{tekst}: {hjelp}");
        let vv = foer(&bank, &[("fremfoert", "ingen", &[]), ("fjor", "ingen", &[]), (tekst, "kostnad", &[])]);
        let flagg = vv.ferdige.iter().find(|f| f.linje.is_some()).and_then(|f| f.flagg.clone()).unwrap_or_default();
        assert!(flagg.contains("en gave eller en bot"), "{tekst}: {flagg}");
        // Ført uten fradrag er det ingenting å merke.
        let vv = foer(&bank, &[("fremfoert", "ingen", &[]), ("fjor", "ingen", &[]), (tekst, "kostnad_uten_fradrag", &[])]);
        assert!(vv.ferdige.iter().find(|f| f.linje.is_some()).expect("linja").flagg.is_none(), "{tekst}");
    }
    // «gave» inne i et annet ord er ikke en gave: gebyret føres som før, uten spørsmål.
    let vv = foer("dato,beskrivelse,belop\n2026-05-02,Gebyr årsoppgave,-200\n", &[("fremfoert", "ingen", &[]), ("fjor", "ingen", &[])]);
    let f = vv.ferdige.iter().find(|f| f.linje.is_some()).expect("gebyret er ført uten spørsmål");
    assert!(f.automatisk && f.flagg.is_none(), "{:?}", f.flagg);
}
