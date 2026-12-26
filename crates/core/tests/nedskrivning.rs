//! Aksjer i andre selskaper som har falt i verdi: de skrives ned til virkelig verdi når fallet
//! ikke ventes å gå over, og nedskrivningen føres tilbake når grunnen til den er borte
//! (regnskapsloven § 5-3). Ingen av delene virker på skatten. Tallene er syntetiske.

use ekorn_core::spor::{sjekk, Selskap};
use ekorn_core::veiviser::{self as v, Grunnlag, Svar, Svarliste};

/// Selskapet eier 10 % av Fjordheim Teknologi AS (kostpris 50 000 kr) og 60 % av Nordlys
/// Drift AS (kostpris 40 000 kr).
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
  annen_egenkapital: 110000
eierposter:
  - selskap: "Fjordheim Teknologi AS"
    org_nummer: "987654321"
    eierandel_prosent: 10
    kostpris: 50000
  - selskap: "Nordlys Drift AS"
    org_nummer: "912345678"
    eierandel_prosent: 60
    kostpris: 40000
"#;

const BANK_2026: &str = "dato,beskrivelse,belop\n2026-03-31,Gebyr nettbank,-900\n";
const BANK_2027: &str = "dato,beskrivelse,belop\n2027-03-31,Gebyr nettbank,-900\n";

type Svarene<'a> = &'a [(&'a str, &'a str, &'a [(&'a str, &'a str)])];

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

fn rad(md: &str, start: &str) -> String {
    md.lines().find(|l| l.starts_with(&format!("| {start}"))).unwrap_or_else(|| panic!("mangler raden {start}:\n{md}")).to_string()
}

fn med<'a>(svar: Svarene<'a>, id: &'a str, valg: &'a str, felt: &'a [(&'a str, &'a str)]) -> Vec<(&'a str, &'a str, &'a [(&'a str, &'a str)])> {
    svar.iter().map(|s| if s.0 == id { (id, valg, felt) } else { *s }).collect()
}

/// Feilen veiviseren svarer med når den ikke tar imot svaret om verdien av aksjene.
fn avvist(vv: &v::Veiviser) -> String {
    let s = vv.neste.as_ref().expect("spørsmålet kommer igjen");
    assert_eq!(s.id, "verdifall", "{:?}", s.tekst);
    s.feil.clone().expect("en feil som sier hva som er galt")
}

/// Aksjene i Fjordheim er verdt 20 000 kr ved utgangen av 2026, og fallet ventes ikke å gå over.
const SVAR_2026: Svarene = &[
    ("fremfoert", "ingen", &[]),
    ("fjor", "ingen", &[]),
    ("kontoer", "nei", &[]),
    ("utenfor_ekorn", "nei", &[]),
    ("verdifall", "verdi", &[("post0", "20000")]),
    ("saldo", "oppgi", &[("belop", "49100")]),
    ("ubetalte", "ingen", &[]),
    ("utbytte", "ingen", &[]),
];

/// I 2027 er aksjene i Fjordheim verdt 35 000 kr igjen.
const SVAR_2027: Svarene = &[
    ("kontoer", "nei", &[]),
    ("utenfor_ekorn", "nei", &[]),
    ("verdifall", "verdi", &[("post0", "35000")]),
    ("saldo", "oppgi", &[("belop", "48200")]),
    ("ubetalte", "ingen", &[]),
    ("utbytte", "ingen", &[]),
];

fn aaret_2026() -> String {
    let mut g = grunnlag(2026, SELSKAP, BANK_2026, None);
    let vv = kjor(&mut g, SVAR_2026, &[]);
    ferdig(&vv).to_string()
}

fn fixtur(navn: &str, md: &str) {
    let fil = format!("{}/../../tests/fixtures/regnskap/{navn}", env!("CARGO_MANIFEST_DIR"));
    if std::env::var("EKORN_SKRIV_FIXTUR").is_ok() {
        std::fs::write(&fil, md).unwrap();
    }
    assert!(std::fs::read_to_string(&fil).is_ok_and(|f| f == md), "tests/fixtures/regnskap/{navn} er ikke lenger det veiviseren skriver. Skriv det på nytt med EKORN_SKRIV_FIXTUR=1.");
}

#[test]
fn aksjer_som_har_falt_i_verdi_skrives_ned() {
    let md = aaret_2026();
    let selskap = Selskap::les(SELSKAP).unwrap();
    assert_eq!(sjekk(&md, Some(&selskap)).unwrap().avvik, Vec::<String>::new(), "{md}");
    // Den formelle modellen kontrollerer det samme året (tests/test_tla_sjekk.py).
    fixtur("regnskap.nedskrivning.2026.md", &md);
    assert!(rad(&md, "Nedskrivning av finansielle eiendeler").contains("| 30 000 | 0 |"), "{md}");
    assert!(rad(&md, "Reversering av nedskrivning av finansielle eiendeler").contains("| 0 | 0 |"), "{md}");
    assert!(rad(&md, "Andre aksjer").contains("| 20 000 | 50 000 |"), "{md}");
    assert!(rad(&md, "Aksjer i datterselskap").contains("| 40 000 | 40 000 |"), "{md}");
    assert!(rad(&md, "**Årsresultat**").contains("-30 900"), "{md}");
    // Nedskrivningen gir ikke fradrag: underskuddet til fremføring er bare gebyret.
    assert!(rad(&md, "Skattepliktig inntekt før fradrag").contains("| -900 |"), "{md}");
    assert!(rad(&md, "Nedskrivning (−) / tilbakeføring (+) av aksjer, uten virkning for skatten").contains("-30 000"), "{md}");
    assert!(md.contains("## Nedskrivning av aksjer"), "{md}");
    assert!(rad(&md, "Fjordheim Teknologi AS (andre aksjer)").contains("| 0 | 30 000 | 0 | 30 000 |"), "{md}");
    assert!(rad(&md, "**Sum**").contains("| 0 | 30 000 | 0 | 30 000 |"), "{md}");
    assert!(!md.contains("| Nordlys Drift AS (datterselskap)"), "{md}");
    // Kontoen hos megleren hører ikke hjemme i et regnskap uten en.
    assert!(!md.contains("Markedsbaserte aksjer") && !md.contains("Innskudd hos megler"), "{md}");
    // Notene sier hva aksjene kostet og hva de står til.
    assert!(md.contains("- Fjordheim Teknologi AS: eierandel 10 %, kostpris 50 000 kr, skrevet ned med 30 000 kr til 20 000 kr, andre aksjer."), "{md}");
    assert!(md.contains("De skrives ned til virkelig verdi når verdien har falt og fallet ikke ventes å gå over"), "{md}");
}

#[test]
fn grunnlaget_for_verdien_er_paakrevd_bilag() {
    let mut g = grunnlag(2026, SELSKAP, BANK_2026, None);
    let vv = kjor(&mut g, SVAR_2026, &[]);
    let krav = vv.bilag.iter().find(|b| b.id == "verdifall-grunnlag").expect("bilagskravet");
    assert!(krav.paakrevd && krav.hvorfor.contains("§ 11"), "{:?}", krav.hvorfor);
    assert!(v::steg_forklaring(&vv).contains("verdien av aksjene"), "{}", v::steg_forklaring(&vv));
    // Uten nedskrivning er det ingenting å dokumentere.
    let svar = med(SVAR_2026, "verdifall", "ja", &[]);
    let mut g = grunnlag(2026, SELSKAP, BANK_2026, None);
    let vv = kjor(&mut g, &svar, &[]);
    let md = ferdig(&vv);
    assert!(vv.bilag.iter().all(|b| b.id != "verdifall-grunnlag"), "{:?}", vv.bilag.iter().map(|b| &b.id).collect::<Vec<_>>());
    assert!(!md.contains("Nedskrivning av") && rad(md, "Andre aksjer").contains("| 50 000 | 50 000 |"), "{md}");
}

#[test]
fn nedskrivningen_foeres_tilbake_naar_verdien_er_tilbake() {
    let fjor = aaret_2026();
    let mut g = grunnlag(2027, SELSKAP, BANK_2027, Some(&fjor));
    let vv = kjor(&mut g, SVAR_2027, &[]);
    let md = ferdig(&vv);
    assert_eq!(sjekk(md, Some(&g.selskap)).unwrap().avvik, Vec::<String>::new(), "{md}");
    fixtur("regnskap.nedskrivning.2027.md", md);
    assert!(rad(md, "Reversering av nedskrivning av finansielle eiendeler").contains("| 15 000 | 0 |"), "{md}");
    assert!(rad(md, "Nedskrivning av finansielle eiendeler").contains("| 0 | 30 000 |"), "{md}");
    assert!(rad(md, "Andre aksjer").contains("| 35 000 | 20 000 |"), "{md}");
    assert!(rad(md, "**Årsresultat**").contains("| 14 100 |"), "{md}");
    // Det som føres tilbake, er ikke skattepliktig inntekt.
    assert!(rad(md, "Skattekostnad").contains("| 0 |"), "{md}");
    assert!(rad(md, "Skattepliktig inntekt før fradrag").contains("| -900 |"), "{md}");
    assert!(rad(md, "Fjordheim Teknologi AS (andre aksjer)").contains("| 30 000 | 0 | 15 000 | 15 000 |"), "{md}");
    assert!(vv.bilag.iter().any(|b| b.id == "verdifall-grunnlag"));
}

#[test]
fn aksjer_skrives_aldri_opp_over_kostpris() {
    let fjor = aaret_2026();
    // Er aksjene verdt mer enn de kostet, føres hele nedskrivningen tilbake, og ikke mer.
    let svar = med(SVAR_2027, "verdifall", "verdi", &[("post0", "80000")]);
    let mut g = grunnlag(2027, SELSKAP, BANK_2027, Some(&fjor));
    let vv = kjor(&mut g, &svar, &[]);
    let md = ferdig(&vv);
    assert_eq!(sjekk(md, Some(&g.selskap)).unwrap().avvik, Vec::<String>::new(), "{md}");
    assert!(rad(md, "Andre aksjer").contains("| 50 000 | 20 000 |"), "{md}");
    assert!(rad(md, "Fjordheim Teknologi AS (andre aksjer)").contains("| 30 000 | 0 | 30 000 | 0 |"), "{md}");
    // Aksjer som står til kostpris, kan ikke skrives opp.
    let svar = med(SVAR_2027, "verdifall", "verdi", &[("post1", "90000")]);
    let mut g = grunnlag(2027, SELSKAP, BANK_2027, Some(&fjor));
    let feil = avvist(&kjor(&mut g, &svar, &[]));
    assert!(feil.contains("Nordlys Drift AS") && feil.contains("skrives ikke opp over kostpris"), "{feil}");
}

#[test]
fn nedskrivningen_staar_til_den_foeres_tilbake() {
    let fjor = aaret_2026();
    let svar = med(SVAR_2027, "verdifall", "ja", &[]);
    let mut g = grunnlag(2027, SELSKAP, BANK_2027, Some(&fjor));
    let vv = kjor(&mut g, &svar, &[]);
    let s = vv.ferdige.iter().find(|f| f.id == "verdifall").and_then(|f| f.spoersmaal.as_ref()).expect("spørsmålet");
    assert!(s.hjelp.iter().any(|h| h.contains("Fjordheim Teknologi AS kostet 50 000 kr og er skrevet ned med 30 000 kr")), "{:?}", s.hjelp);
    let md = ferdig(&vv);
    assert_eq!(sjekk(md, Some(&g.selskap)).unwrap().avvik, Vec::<String>::new(), "{md}");
    assert!(rad(md, "Andre aksjer").contains("| 20 000 | 20 000 |"), "{md}");
    assert!(rad(md, "Nedskrivning av finansielle eiendeler").contains("| 0 | 30 000 |"), "{md}");
    assert!(rad(md, "Fjordheim Teknologi AS (andre aksjer)").contains("| 30 000 | 0 | 0 | 30 000 |"), "{md}");
    assert!(vv.bilag.iter().all(|b| b.id != "verdifall-grunnlag"));
    // Året etter står nedskrivningen der fortsatt, og kan føres tilbake.
    let fjor = md.to_string();
    let bank = "dato,beskrivelse,belop\n2028-03-31,Gebyr nettbank,-900\n";
    let svar = med(SVAR_2027, "verdifall", "verdi", &[("post0", "50000")]);
    let svar = med(&svar, "saldo", "oppgi", &[("belop", "47300")]);
    let mut g = grunnlag(2028, SELSKAP, bank, Some(&fjor));
    let vv = kjor(&mut g, &svar, &[]);
    let md = ferdig(&vv);
    assert_eq!(sjekk(md, Some(&g.selskap)).unwrap().avvik, Vec::<String>::new(), "{md}");
    assert!(rad(md, "Andre aksjer").contains("| 50 000 | 20 000 |"), "{md}");
}

#[test]
fn aksjer_i_et_datterselskap_skrives_ned_paa_sin_linje() {
    // Begge skrives ned, datterselskapet helt til null.
    let svar = med(SVAR_2026, "verdifall", "verdi", &[("post0", "20000"), ("post1", "0")]);
    let mut g = grunnlag(2026, SELSKAP, BANK_2026, None);
    let vv = kjor(&mut g, &svar, &[]);
    let md = ferdig(&vv).to_string();
    assert_eq!(sjekk(&md, Some(&g.selskap)).unwrap().avvik, Vec::<String>::new(), "{md}");
    assert!(rad(&md, "Aksjer i datterselskap").contains("| 0 | 40 000 |"), "{md}");
    assert!(rad(&md, "Andre aksjer").contains("| 20 000 | 50 000 |"), "{md}");
    assert!(rad(&md, "Nedskrivning av finansielle eiendeler").contains("| 70 000 |"), "{md}");
    assert!(rad(&md, "Nordlys Drift AS (datterselskap)").contains("| 0 | 40 000 | 0 | 40 000 |"), "{md}");
    assert!(rad(&md, "**Sum**").contains("| 0 | 70 000 | 0 | 70 000 |"), "{md}");
    // Selskapet eier fortsatt aksjene, og notene sier det.
    assert!(md.contains("- Nordlys Drift AS: eierandel 60 %, kostpris 40 000 kr, skrevet ned med 40 000 kr til 0 kr, datterselskap."), "{md}");
    // Året etter: datterselskapet er verdt 10 000 kr, og Fjordheim faller videre.
    let svar = med(SVAR_2027, "verdifall", "verdi", &[("post0", "5000"), ("post1", "10000")]);
    let mut g = grunnlag(2027, SELSKAP, BANK_2027, Some(&md));
    let vv = kjor(&mut g, &svar, &[]);
    let md = ferdig(&vv);
    assert_eq!(sjekk(md, Some(&g.selskap)).unwrap().avvik, Vec::<String>::new(), "{md}");
    assert!(rad(md, "Aksjer i datterselskap").contains("| 10 000 | 0 |"), "{md}");
    assert!(rad(md, "Andre aksjer").contains("| 5 000 | 20 000 |"), "{md}");
    assert!(rad(md, "Fjordheim Teknologi AS (andre aksjer)").contains("| 30 000 | 15 000 | 0 | 45 000 |"), "{md}");
    assert!(rad(md, "Nordlys Drift AS (datterselskap)").contains("| 40 000 | 0 | 10 000 | 30 000 |"), "{md}");
}

#[test]
fn et_svar_som_ikke_endrer_noe_tas_ikke_imot() {
    for (felt, bit) in [
        (&[][..], "minst ett selskap"),
        (&[("post0", "50000")][..], "står alt til 50 000 kr"),
        (&[("post0", "-5")][..], "0 eller mer"),
        (&[("post0", "mye")][..], "beløp i kroner"),
    ] {
        let svar = med(SVAR_2026, "verdifall", "verdi", felt);
        let mut g = grunnlag(2026, SELSKAP, BANK_2026, None);
        let feil = avvist(&kjor(&mut g, &svar, &[]));
        assert!(feil.contains(bit), "{felt:?}: {feil}");
    }
}

#[test]
fn eieren_som_ikke_vet_verdien_stoppes() {
    let svar = med(SVAR_2026, "verdifall", "usikker", &[]);
    let mut g = grunnlag(2026, SELSKAP, BANK_2026, None);
    let vv = kjor(&mut g, &svar, &[]);
    let hva = vv.utenfor.as_deref().expect("året stopper");
    assert!(hva.contains("§ 5-3") && vv.regnskap_md.is_none(), "{hva}");
    assert_eq!(vv.utenfor_svar.as_deref(), Some("verdifall"));
}

#[test]
fn spoersmaalet_stilles_bare_naar_selskapet_eier_aksjer() {
    let uten = SELSKAP.split("eierposter:").next().unwrap().replace("annen_egenkapital: 110000", "annen_egenkapital: 20000");
    let mut g = grunnlag(2026, &uten, BANK_2026, None);
    let vv = kjor(&mut g, SVAR_2026, &[]);
    let md = ferdig(&vv);
    assert!(vv.ferdige.iter().all(|f| f.id != "verdifall") && !md.contains("Nedskrivning av"), "{md}");
    assert!(!v::steg_forklaring(&vv).contains("verdien av aksjene"));
}

#[test]
fn et_svar_om_verdien_gjelder_ikke_naar_aksjene_staar_til_noe_annet() {
    let fjor = aaret_2026();
    let mut g = grunnlag(2027, SELSKAP, BANK_2027, Some(&fjor));
    let vv = kjor(&mut g, SVAR_2027, &[]);
    ferdig(&vv);
    // Fjoråret føres på nytt uten nedskrivning. Da står aksjene til noe annet enn svaret gjaldt.
    let svar = med(SVAR_2026, "verdifall", "ja", &[]);
    let mut g26 = grunnlag(2026, SELSKAP, BANK_2026, None);
    let fjor = ferdig(&kjor(&mut g26, &svar, &[])).to_string();
    g.fjor_md = Some(fjor);
    let vv = v::kjor(&g).unwrap();
    assert_eq!(vv.neste.as_ref().map(|s| s.id.as_str()), Some("verdifall"), "{:?}", vv.merknader);
}

/// Nedskrivningen følges fra år til år på navnet på selskapet.
#[test]
fn to_eierposter_i_samme_selskap_kan_ikke_skrives_ned() {
    let to = format!("{SELSKAP}  - selskap: \"Fjordheim Teknologi AS\"\n    org_nummer: \"987654321\"\n    eierandel_prosent: 5\n    kostpris: 10000\n").replace("annen_egenkapital: 110000", "annen_egenkapital: 120000");
    let mut g = grunnlag(2026, &to, BANK_2026, None);
    let feil = avvist(&kjor(&mut g, SVAR_2026, &[]));
    assert!(feil.contains("flere eierposter") && feil.contains("regnskapsfører"), "{feil}");
    // Uten nedskrivning føres året som før.
    let svar = med(SVAR_2026, "verdifall", "ja", &[]);
    let mut g = grunnlag(2026, &to, BANK_2026, None);
    ferdig(&kjor(&mut g, &svar, &[]));
}

/// Selger selskapet aksjer fra en linje der noe er skrevet ned, må nedskrivningen på de
/// solgte aksjene ut sammen med kostprisen. Det fører ikke Ekorn ennå.
#[test]
fn salg_fra_en_linje_med_nedskrivning_stopper() {
    let fjor = aaret_2026();
    let bank = "dato,beskrivelse,belop\n2027-03-31,Gebyr nettbank,-900\n2027-06-01,Oppgjør aksjer Fjordheim Teknologi AS,25000\n";
    let linjer: Svarene = &[("Oppgjør aksjer", "salg", &[("slag", "andre"), ("kostpris", "50000")])];
    let mut g = grunnlag(2027, SELSKAP, bank, Some(&fjor));
    let vv = kjor(&mut g, SVAR_2027, linjer);
    let s = vv.neste.as_ref().expect("spørsmålet om linja kommer igjen");
    let feil = s.feil.as_deref().expect("en feil");
    assert!(s.id.starts_with("linje-") && feil.contains("skrevet ned med 30 000 kr") && feil.contains("regnskapsfører"), "{feil}");
    assert!(vv.regnskap_md.is_none());
    // Et salg der ingenting er betalt, stopper på samme måte.
    let svar = med(SVAR_2027, "utenfor_ekorn", "salg_ubetalt", &[("solgt", "0"), ("kostpris", "50000"), ("salgssum", "25000")]);
    let mut g = grunnlag(2027, SELSKAP, BANK_2027, Some(&fjor));
    let vv = kjor(&mut g, &svar, &[]);
    let s = vv.neste.as_ref().expect("spørsmålet kommer igjen");
    assert!(s.id == "utenfor_ekorn" && s.feil.as_deref().is_some_and(|f| f.contains("skrevet ned med 30 000 kr")), "{:?}", s.feil);
    // Aksjer på en annen linje kan selges som før.
    let bank = "dato,beskrivelse,belop\n2027-03-31,Gebyr nettbank,-900\n2027-06-01,Oppgjør aksjer Nordlys Drift AS,45000\n";
    let linjer: Svarene = &[("Oppgjør aksjer", "salg", &[("slag", "datter"), ("kostpris", "40000")])];
    let selskap = SELSKAP.replace("    eierandel_prosent: 60\n    kostpris: 40000\n", "    eierandel_prosent: 60\n    kostpris: 40000\n    solgt_aar: 2027\n");
    let svar = med(SVAR_2027, "verdifall", "ja", &[]);
    let svar = med(&svar, "saldo", "oppgi", &[("belop", "93200")]);
    let mut g = grunnlag(2027, &selskap, bank, Some(&fjor));
    let vv = kjor(&mut g, &svar, linjer);
    let md = ferdig(&vv);
    assert_eq!(sjekk(md, Some(&g.selskap)).unwrap().avvik, Vec::<String>::new(), "{md}");
    assert!(rad(md, "Gevinst ved realisasjon av aksjer").contains("| 5 000 |"), "{md}");
    assert!(rad(md, "Fjordheim Teknologi AS (andre aksjer)").contains("| 30 000 | 0 | 0 | 30 000 |"), "{md}");
}

/// Kontrollen leser nedskrivningen fra «Nedskrivning av aksjer», og godtar ikke en rad som
/// ikke stemmer med balansen eller med seg selv.
#[test]
fn kontrollen_fanger_en_nedskrivning_som_ikke_stemmer() {
    let md = aaret_2026();
    let selskap = Selskap::les(SELSKAP).unwrap();
    let rad_i_md = "| Fjordheim Teknologi AS (andre aksjer) | 0 | 30 000 | 0 | 30 000 |";
    assert!(md.contains(rad_i_md), "{md}");
    // Et annet beløp enn det balansen og resultatet bygger på.
    let feil = md.replace(rad_i_md, "| Fjordheim Teknologi AS (andre aksjer) | 0 | 25 000 | 0 | 25 000 |");
    let avvik = sjekk(&feil, Some(&selskap)).unwrap().avvik;
    assert!(avvik.iter().any(|a| a.contains("Andre aksjer") || a.contains("andre aksjer")), "{avvik:?}");
    // En rad som ikke går opp.
    let feil = md.replace(rad_i_md, "| Fjordheim Teknologi AS (andre aksjer) | 0 | 30 000 | 0 | 20 000 |");
    assert!(sjekk(&feil, Some(&selskap)).is_err_and(|e| e.contains("går ikke opp")), "{:?}", sjekk(&feil, Some(&selskap)).map(|r| r.avvik));
    // En rad uten linjen aksjene står på.
    let feil = md.replace(rad_i_md, "| Fjordheim Teknologi AS | 0 | 30 000 | 0 | 30 000 |");
    assert!(sjekk(&feil, Some(&selskap)).is_err_and(|e| e.contains("mangler linjen")), "{:?}", sjekk(&feil, Some(&selskap)).map(|r| r.avvik));
    // Mer enn aksjene kostet.
    let feil = md.replace(rad_i_md, "| Fjordheim Teknologi AS (andre aksjer) | 0 | 60 000 | 0 | 60 000 |");
    assert!(!sjekk(&feil, Some(&selskap)).is_ok_and(|r| r.avvik.is_empty()));
    // En nedskrivning 01.01 som fjorårskolonnen ikke har.
    let feil = md.replace(rad_i_md, "| Fjordheim Teknologi AS (andre aksjer) | 10 000 | 20 000 | 0 | 30 000 |");
    assert!(!sjekk(&feil, Some(&selskap)).is_ok_and(|r| r.avvik.is_empty()));
    // Uten seksjonen mangler nedskrivningen i sporet, og tallene stemmer ikke.
    let uten: String = md.lines().filter(|l| !l.contains("(andre aksjer) | 0 |") && !l.starts_with("| **Sum** | 0 | 30 000")).map(|l| format!("{l}\n")).collect();
    assert!(!sjekk(&uten, Some(&selskap)).is_ok_and(|r| r.avvik.is_empty()));
}

/// Fjorårets regnskap må henge sammen med eierpostene i selskap.yaml.
#[test]
fn fjoraarets_nedskrivning_maa_finne_eierposten() {
    let fjor = aaret_2026();
    let annet_navn = SELSKAP.replace("Fjordheim Teknologi AS", "Fjordheim Holding AS");
    let g = grunnlag(2027, &annet_navn, BANK_2027, Some(&fjor));
    let feil = v::kjor(&g).err().expect("navnet finnes ikke lenger");
    assert!(feil.contains("Fjordheim Teknologi AS") && feil.contains("selskap.yaml"), "{feil}");
    // Eierandelen er endret slik at aksjene hører hjemme på en annen linje.
    let annen_linje = SELSKAP.replace("    eierandel_prosent: 10\n", "    eierandel_prosent: 30\n");
    let g = grunnlag(2027, &annen_linje, BANK_2027, Some(&fjor));
    assert!(v::kjor(&g).is_err_and(|e| e.contains("annen linje")));
}
