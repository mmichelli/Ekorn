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
/// Et annet selskap i konsernet gir oversikten over rentene, når testen ikke sier noe annet.
const RENTEBEGRENSNING: (&str, &str, &[(&str, &str)]) = ("rentebegrensning", "annet", &[("navn", "Konsernregnskap AS"), ("org_nummer", "911111128")]);

fn kjor(g: &mut Grunnlag, svar: Svarene, linjer: Svarene) -> v::Veiviser {
    let mut forrige = String::new();
    loop {
        let vv = v::kjor(g).unwrap();
        let Some(s) = vv.neste.as_ref().filter(|s| s.feil.is_none()) else { return vv };
        let funnet = if s.id.starts_with("linje-") { linjer.iter().find(|(bit, _, _)| s.tekst.contains(bit)) } else { svar.iter().find(|(id, _, _)| s.id == *id) };
        let Some((_, valg, felt)) = funnet.or((s.id == RENTEBEGRENSNING.0).then_some(&RENTEBEGRENSNING)) else { return vv };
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
    assert!(rad(&md, "Fjordheim Teknologi AS (andre aksjer)").contains("| 0 | 30 000 | 0 | 0 | 30 000 |"), "{md}");
    assert!(rad(&md, "**Sum**").contains("| 0 | 30 000 | 0 | 0 | 30 000 |"), "{md}");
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
    assert!(rad(md, "Fjordheim Teknologi AS (andre aksjer)").contains("| 30 000 | 0 | 15 000 | 0 | 15 000 |"), "{md}");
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
    assert!(rad(md, "Fjordheim Teknologi AS (andre aksjer)").contains("| 30 000 | 0 | 30 000 | 0 | 0 |"), "{md}");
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
    assert!(rad(md, "Fjordheim Teknologi AS (andre aksjer)").contains("| 30 000 | 0 | 0 | 0 | 30 000 |"), "{md}");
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
    assert!(rad(&md, "Nordlys Drift AS (datterselskap)").contains("| 0 | 40 000 | 0 | 0 | 40 000 |"), "{md}");
    assert!(rad(&md, "**Sum**").contains("| 0 | 70 000 | 0 | 0 | 70 000 |"), "{md}");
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
    assert!(rad(md, "Fjordheim Teknologi AS (andre aksjer)").contains("| 30 000 | 15 000 | 0 | 0 | 45 000 |"), "{md}");
    assert!(rad(md, "Nordlys Drift AS (datterselskap)").contains("| 40 000 | 0 | 10 000 | 0 | 30 000 |"), "{md}");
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

/// 2027, etter nedskrivningen i 2026: aksjer i Fjordheim (kostpris 50 000 kr, skrevet ned til
/// 20 000 kr) selges, og oppgjøret kommer i banken.
fn bank_med_salg(belop: &str) -> String {
    format!("dato,beskrivelse,belop\n2027-03-31,Gebyr nettbank,-900\n2027-06-01,Oppgjør aksjer Fjordheim Teknologi AS,{belop}\n")
}

fn fjordheim_solgt_i_2027() -> String {
    SELSKAP.replace("    eierandel_prosent: 10\n    kostpris: 50000\n", "    eierandel_prosent: 10\n    kostpris: 50000\n    solgt_aar: 2027\n")
}

/// Selges aksjer som er skrevet ned, går nedskrivningen på dem ut som en tilbakeføring, og
/// gevinsten eller tapet regnes mot kostprisen. Summen er den samme som om salgssummen var
/// målt mot det aksjene sto til.
#[test]
fn solgte_aksjer_tar_nedskrivningen_med_seg() {
    let fjor = aaret_2026();
    let linjer: Svarene = &[("Oppgjør aksjer", "salg", &[("slag", "andre"), ("kostpris", "50000")])];
    let svar = med(SVAR_2027, "verdifall", "ja", &[]);
    let svar = med(&svar, "saldo", "oppgi", &[("belop", "73200")]);
    let mut g = grunnlag(2027, &fjordheim_solgt_i_2027(), &bank_med_salg("25000"), Some(&fjor));
    let vv = kjor(&mut g, &svar, linjer);
    let md = ferdig(&vv);
    assert_eq!(sjekk(md, Some(&g.selskap)).unwrap().avvik, Vec::<String>::new(), "{md}");
    // Tapet mot kostprisen er 25 000 kr, og nedskrivningen på 30 000 kr går ut: året ender
    // 5 000 kr over det aksjene sto til, minus gebyret.
    assert!(rad(md, "Tap ved realisasjon av aksjer").contains("| 25 000 |"), "{md}");
    assert!(rad(md, "Reversering av nedskrivning av finansielle eiendeler").contains("| 30 000 |"), "{md}");
    assert!(rad(md, "**Årsresultat**").contains("| 4 100 |"), "{md}");
    assert!(rad(md, "Andre aksjer").starts_with("| Andre aksjer | 0 |"), "{md}");
    assert!(rad(md, "Fjordheim Teknologi AS (andre aksjer)").contains("| 30 000 | 0 | 0 | 30 000 | 0 |"), "{md}");
    assert!(rad(md, "**Sum**").contains("| 30 000 | 0 | 0 | 30 000 | 0 |"), "{md}");
    fixtur("regnskap.nedskrivning.salg.2027.md", md);
    // Ingen av delene virker på skatten.
    assert!(rad(md, "Nedskrivning (−) / tilbakeføring (+) av aksjer").contains("| 30 000 |"), "{md}");
    assert!(md.contains("Nedskrivningen på aksjene i Fjordheim Teknologi AS som ble solgt (30 000 kr), er ført tilbake"), "{md}");
    // Året etter står ingenting igjen av nedskrivningen.
    let bank = "dato,beskrivelse,belop\n2028-03-31,Gebyr nettbank,-900\n";
    let svar = med(&svar, "saldo", "oppgi", &[("belop", "72300")]);
    let mut g = grunnlag(2028, &fjordheim_solgt_i_2027(), bank, Some(md));
    let vv = kjor(&mut g, &svar, &[]);
    let neste = ferdig(&vv);
    assert_eq!(sjekk(neste, Some(&g.selskap)).unwrap().avvik, Vec::<String>::new(), "{neste}");
    assert!(!neste.contains("## Nedskrivning av aksjer") && !neste.contains("Fjordheim"), "{neste}");
}

/// Selges en del av aksjene, går samme del av nedskrivningen ut, og resten står.
#[test]
fn et_delsalg_tar_sin_del_av_nedskrivningen() {
    let fjor = aaret_2026();
    let linjer: Svarene = &[("Oppgjør aksjer", "salg", &[("slag", "andre"), ("kostpris", "25000")])];
    let uten_verdien: Vec<_> = SVAR_2027.iter().copied().filter(|s| s.0 != "verdifall").collect();
    let mut g = grunnlag(2027, SELSKAP, &bank_med_salg("12000"), Some(&fjor));
    let vv = kjor(&mut g, &uten_verdien, linjer);
    // Det som er igjen, står til halvparten: kostpris 25 000 kr, skrevet ned med 15 000 kr.
    let s = vv.neste.as_ref().expect("spørsmålet om verdien");
    assert_eq!(s.id, "verdifall");
    let felt = &s.valg.iter().find(|v| v.id == "verdi").unwrap().felt;
    assert!(felt[0].ledetekst.contains("Fjordheim Teknologi AS") && felt[0].ledetekst.contains("10 000 kr"), "{:?}", felt[0].ledetekst);
    let svar = med(SVAR_2027, "verdifall", "ja", &[]);
    let svar = med(&svar, "saldo", "oppgi", &[("belop", "60200")]);
    let vv = kjor(&mut g, &svar, linjer);
    let md = ferdig(&vv);
    assert_eq!(sjekk(md, Some(&g.selskap)).unwrap().avvik, Vec::<String>::new(), "{md}");
    assert!(rad(md, "Tap ved realisasjon av aksjer").contains("| 13 000 |"), "{md}");
    assert!(rad(md, "Reversering av nedskrivning av finansielle eiendeler").contains("| 15 000 |"), "{md}");
    assert!(rad(md, "Andre aksjer").starts_with("| Andre aksjer | 10 000 |"), "{md}");
    assert!(rad(md, "Fjordheim Teknologi AS (andre aksjer)").contains("| 30 000 | 0 | 0 | 15 000 | 15 000 |"), "{md}");
    assert!(md.contains("kostpris 25 000 kr etter at en del av aksjene er solgt i 2027, skrevet ned med 15 000 kr til 10 000 kr."), "{md}");
    // Når året er låst, rettes kostprisen i selskap.yaml til det som er igjen. Kontrollen av
    // 2027 er den samme etterpå, og 2028 starter med resten av nedskrivningen.
    let etter_salget = SELSKAP.replace("    eierandel_prosent: 10\n    kostpris: 50000\n", "    eierandel_prosent: 5\n    kostpris: 25000\n");
    assert_eq!(sjekk(md, Some(&Selskap::les(&etter_salget).unwrap())).unwrap().avvik, Vec::<String>::new(), "{md}");
    let neste_svar = med(&svar, "saldo", "oppgi", &[("belop", "59300")]);
    let mut neste_g = grunnlag(2028, &etter_salget, "dato,beskrivelse,belop\n2028-03-31,Gebyr nettbank,-900\n", Some(md));
    let neste_vv = kjor(&mut neste_g, &neste_svar, &[]);
    let neste = ferdig(&neste_vv);
    assert_eq!(sjekk(neste, Some(&neste_g.selskap)).unwrap().avvik, Vec::<String>::new(), "{neste}");
    assert!(rad(neste, "Fjordheim Teknologi AS (andre aksjer)").contains("| 15 000 | 0 | 0 | 0 | 15 000 |"), "{neste}");
    assert!(rad(neste, "Andre aksjer").starts_with("| Andre aksjer | 10 000 | 10 000 |"), "{neste}");
    // Resten kan skrives videre ned samme år: verdien 4 000 kr gir 6 000 kr til.
    let svar = med(&svar, "verdifall", "verdi", &[("post0", "4000")]);
    let mut g = grunnlag(2027, SELSKAP, &bank_med_salg("12000"), Some(&fjor));
    let vv = kjor(&mut g, &svar, linjer);
    let md = ferdig(&vv);
    assert_eq!(sjekk(md, Some(&g.selskap)).unwrap().avvik, Vec::<String>::new(), "{md}");
    assert!(rad(md, "Fjordheim Teknologi AS (andre aksjer)").contains("| 30 000 | 6 000 | 0 | 15 000 | 21 000 |"), "{md}");
    assert!(rad(md, "Andre aksjer").starts_with("| Andre aksjer | 4 000 |"), "{md}");
}

/// Et salg der ingenting er betalt 31.12, tar også nedskrivningen med seg.
#[test]
fn et_ubetalt_salg_tar_nedskrivningen_med_seg() {
    let fjor = aaret_2026();
    let svar = med(SVAR_2027, "utenfor_ekorn", "salg_ubetalt", &[("solgt", "0"), ("kostpris", "50000"), ("salgssum", "25000")]);
    let mut svar = med(&svar, "verdifall", "ja", &[]);
    svar.push(("salgssum", "ok", &[]));
    let mut g = grunnlag(2027, &fjordheim_solgt_i_2027(), BANK_2027, Some(&fjor));
    let vv = kjor(&mut g, &svar, &[]);
    let md = ferdig(&vv);
    assert_eq!(sjekk(md, Some(&g.selskap)).unwrap().avvik, Vec::<String>::new(), "{md}");
    assert!(rad(md, "Tap ved realisasjon av aksjer").contains("| 25 000 |"), "{md}");
    assert!(rad(md, "Reversering av nedskrivning av finansielle eiendeler").contains("| 30 000 |"), "{md}");
    assert!(rad(md, "Kortsiktige fordringer").contains("| 25 000 |"), "{md}");
    assert!(rad(md, "Fjordheim Teknologi AS (andre aksjer)").contains("| 30 000 | 0 | 0 | 30 000 | 0 |"), "{md}");
}

/// Selskapet eier også 5 % av Vestavind Data AS, med samme kostpris som aksjene i Fjordheim.
fn tre_eierposter() -> String {
    format!("{SELSKAP}  - selskap: \"Vestavind Data AS\"\n    org_nummer: \"923456789\"\n    eierandel_prosent: 5\n    kostpris: 50000\n").replace("annen_egenkapital: 110000", "annen_egenkapital: 160000")
}

/// Aksjer som ikke er skrevet ned, selges som før, også fra en linje der andre aksjer er
/// skrevet ned. Kan ikke Ekorn se hvilke aksjer som er solgt, stopper året.
#[test]
fn salget_maa_kunne_plasseres_naar_linjen_har_en_nedskrivning() {
    let tre = tre_eierposter();
    let mut g = grunnlag(2026, &tre, BANK_2026, None);
    let fjor = ferdig(&kjor(&mut g, SVAR_2026, &[])).to_string();
    let linjer: Svarene = &[("Oppgjør", "salg", &[("slag", "andre"), ("kostpris", "50000")])];
    let svar = med(SVAR_2027, "verdifall", "ja", &[]);
    let svar = med(&svar, "saldo", "oppgi", &[("belop", "103200")]);
    // Teksten i banken navngir Vestavind: de aksjene er ikke skrevet ned.
    let bank = "dato,beskrivelse,belop\n2027-03-31,Gebyr nettbank,-900\n2027-06-01,Oppgjør aksjer Vestavind Data AS,55000\n";
    let solgt = tre.replace("    eierandel_prosent: 5\n    kostpris: 50000\n", "    eierandel_prosent: 5\n    kostpris: 50000\n    solgt_aar: 2027\n");
    let mut g = grunnlag(2027, &solgt, bank, Some(&fjor));
    let vv = kjor(&mut g, &svar, linjer);
    let md = ferdig(&vv);
    assert_eq!(sjekk(md, Some(&g.selskap)).unwrap().avvik, Vec::<String>::new(), "{md}");
    assert!(rad(md, "Gevinst ved realisasjon av aksjer").contains("| 5 000 |"), "{md}");
    assert!(rad(md, "Reversering av nedskrivning av finansielle eiendeler").contains("| 0 |"), "{md}");
    assert!(rad(md, "Fjordheim Teknologi AS (andre aksjer)").contains("| 30 000 | 0 | 0 | 0 | 30 000 |"), "{md}");
    // Kontrollen kjenner eierpostene: står Fjordheim som solgt i selskap.yaml, kan ikke
    // nedskrivningen på de aksjene stå igjen.
    let feil = Selskap::les(&tre.replace("    eierandel_prosent: 10\n    kostpris: 50000\n", "    eierandel_prosent: 10\n    kostpris: 50000\n    solgt_aar: 2027\n")).unwrap();
    let avvik = sjekk(md, Some(&feil)).unwrap().avvik;
    assert!(avvik.iter().any(|a| a.contains("Fjordheim Teknologi AS") && a.contains("skrevet ned")), "{avvik:?}");
    // Teksten navngir ingen av dem, og begge har kostprisen: Ekorn kan ikke vite om
    // nedskrivningen skal ut.
    let bank = "dato,beskrivelse,belop\n2027-03-31,Gebyr nettbank,-900\n2027-06-01,Oppgjør salg av aksjer,55000\n";
    let mut g = grunnlag(2027, &tre, bank, Some(&fjor));
    let vv = kjor(&mut g, &svar, linjer);
    let s = vv.neste.as_ref().expect("spørsmålet om linja kommer igjen");
    let feil = s.feil.as_deref().expect("en feil");
    assert!(s.id.starts_with("linje-") && feil.contains("hvilke aksjer") && feil.contains("skrevet ned"), "{feil}");
    assert!(vv.regnskap_md.is_none());
}

/// Kontrollen godtar ikke at nedskrivningen på solgte aksjer føres som noe annet.
#[test]
fn kontrollen_fanger_en_nedskrivning_som_ikke_foelger_salget() {
    let fjor = aaret_2026();
    let linjer: Svarene = &[("Oppgjør aksjer", "salg", &[("slag", "andre"), ("kostpris", "50000")])];
    let svar = med(SVAR_2027, "verdifall", "ja", &[]);
    let svar = med(&svar, "saldo", "oppgi", &[("belop", "73200")]);
    let mut g = grunnlag(2027, &fjordheim_solgt_i_2027(), &bank_med_salg("25000"), Some(&fjor));
    let md = ferdig(&kjor(&mut g, &svar, linjer)).to_string();
    let rad_i_md = "| Fjordheim Teknologi AS (andre aksjer) | 30 000 | 0 | 0 | 30 000 | 0 |";
    assert!(md.contains(rad_i_md), "{md}");
    // Ført tilbake 31.12 i stedet for ved salget: da var aksjene fortsatt skrevet ned da de ble solgt.
    let feil = md.replace(rad_i_md, "| Fjordheim Teknologi AS (andre aksjer) | 30 000 | 0 | 30 000 | 0 | 0 |");
    assert!(!sjekk(&feil, Some(&g.selskap)).is_ok_and(|r| r.avvik.is_empty()));
    // Nedskrivningen står igjen etter at aksjene er solgt.
    let feil = md.replace(rad_i_md, "| Fjordheim Teknologi AS (andre aksjer) | 30 000 | 0 | 0 | 0 | 30 000 |");
    assert!(!sjekk(&feil, Some(&g.selskap)).is_ok_and(|r| r.avvik.is_empty()));
    // Gått ut ved salg et år uten salg fra linjen.
    let uten_salg = {
        let mut g = grunnlag(2027, SELSKAP, BANK_2027, Some(&fjor));
        ferdig(&kjor(&mut g, &med(SVAR_2027, "verdifall", "ja", &[]), &[])).to_string()
    };
    let staar = "| Fjordheim Teknologi AS (andre aksjer) | 30 000 | 0 | 0 | 0 | 30 000 |";
    assert!(uten_salg.contains(staar), "{uten_salg}");
    let feil = uten_salg.replace(staar, "| Fjordheim Teknologi AS (andre aksjer) | 30 000 | 0 | 0 | 30 000 | 0 |");
    assert!(sjekk(&feil, Some(&Selskap::les(SELSKAP).unwrap())).is_err_and(|e| e.contains("ikke noe salg")), "{:?}", sjekk(&feil, Some(&Selskap::les(SELSKAP).unwrap())).map(|r| r.avvik));
}

/// Kontrollen leser nedskrivningen fra «Nedskrivning av aksjer», og godtar ikke en rad som
/// ikke stemmer med balansen eller med seg selv.
#[test]
fn kontrollen_fanger_en_nedskrivning_som_ikke_stemmer() {
    let md = aaret_2026();
    let selskap = Selskap::les(SELSKAP).unwrap();
    let rad_i_md = "| Fjordheim Teknologi AS (andre aksjer) | 0 | 30 000 | 0 | 0 | 30 000 |";
    assert!(md.contains(rad_i_md), "{md}");
    // Et annet beløp enn det balansen og resultatet bygger på.
    let feil = md.replace(rad_i_md, "| Fjordheim Teknologi AS (andre aksjer) | 0 | 25 000 | 0 | 0 | 25 000 |");
    let avvik = sjekk(&feil, Some(&selskap)).unwrap().avvik;
    assert!(avvik.iter().any(|a| a.contains("Andre aksjer") || a.contains("andre aksjer")), "{avvik:?}");
    // En rad som ikke går opp.
    let feil = md.replace(rad_i_md, "| Fjordheim Teknologi AS (andre aksjer) | 0 | 30 000 | 0 | 0 | 20 000 |");
    assert!(sjekk(&feil, Some(&selskap)).is_err_and(|e| e.contains("går ikke opp")), "{:?}", sjekk(&feil, Some(&selskap)).map(|r| r.avvik));
    // En rad uten linjen aksjene står på.
    let feil = md.replace(rad_i_md, "| Fjordheim Teknologi AS | 0 | 30 000 | 0 | 0 | 30 000 |");
    assert!(sjekk(&feil, Some(&selskap)).is_err_and(|e| e.contains("mangler linjen")), "{:?}", sjekk(&feil, Some(&selskap)).map(|r| r.avvik));
    // Mer enn aksjene kostet.
    let feil = md.replace(rad_i_md, "| Fjordheim Teknologi AS (andre aksjer) | 0 | 60 000 | 0 | 0 | 60 000 |");
    assert!(!sjekk(&feil, Some(&selskap)).is_ok_and(|r| r.avvik.is_empty()));
    // En nedskrivning 01.01 som fjorårskolonnen ikke har.
    let feil = md.replace(rad_i_md, "| Fjordheim Teknologi AS (andre aksjer) | 10 000 | 20 000 | 0 | 0 | 30 000 |");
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
    let feil = v::kjor(&g).expect_err("navnet finnes ikke lenger");
    assert!(feil.contains("Fjordheim Teknologi AS") && feil.contains("selskap.yaml"), "{feil}");
    // Eierandelen er endret slik at aksjene hører hjemme på en annen linje.
    let annen_linje = SELSKAP.replace("    eierandel_prosent: 10\n", "    eierandel_prosent: 30\n");
    let g = grunnlag(2027, &annen_linje, BANK_2027, Some(&fjor));
    assert!(v::kjor(&g).is_err_and(|e| e.contains("annen linje")));
}

/// Aksjene i Fjordheim var skrevet ned med 30 000 kr i balansen før det første året i Ekorn.
fn skrevet_ned_fra_foer() -> String {
    SELSKAP.replace("    eierandel_prosent: 10\n    kostpris: 50000\n", "    eierandel_prosent: 10\n    kostpris: 50000\n    nedskrevet: 30000\n").replace("annen_egenkapital: 110000", "annen_egenkapital: 80000")
}

/// Aksjer som var skrevet ned før det første året i Ekorn, står i selskap.yaml med kostprisen
/// og det de var skrevet ned med. Året starter derfra.
#[test]
fn aksjer_skrevet_ned_foer_det_foerste_aaret() {
    let selskap = skrevet_ned_fra_foer();
    // Verdien er den samme: aksjene står til 20 000 kr, og nedskrivningen står.
    let uendret = med(SVAR_2026, "verdifall", "ja", &[]);
    let mut g = grunnlag(2026, &selskap, BANK_2026, None);
    let vv = kjor(&mut g, &uendret, &[]);
    let md = ferdig(&vv).to_string();
    assert_eq!(sjekk(&md, Some(&g.selskap)).unwrap().avvik, Vec::<String>::new(), "{md}");
    assert!(rad(&md, "Andre aksjer").starts_with("| Andre aksjer | 20 000 |"), "{md}");
    assert!(rad(&md, "Fjordheim Teknologi AS (andre aksjer)").contains("| 30 000 | 0 | 0 | 0 | 30 000 |"), "{md}");
    assert!(rad(&md, "**Årsresultat**").contains("| -900 |"), "{md}");
    assert!(md.contains("- Fjordheim Teknologi AS: eierandel 10 %, kostpris 50 000 kr, skrevet ned med 30 000 kr til 20 000 kr, andre aksjer."), "{md}");
    // Spørsmålet om verdien sier hva aksjene står til.
    let uten: Vec<_> = SVAR_2026.iter().copied().filter(|s| s.0 != "verdifall").collect();
    let mut g = grunnlag(2026, &selskap, BANK_2026, None);
    let vv = kjor(&mut g, &uten, &[]);
    let s = vv.neste.as_ref().expect("spørsmålet om verdien");
    let felt = &s.valg.iter().find(|v| v.id == "verdi").unwrap().felt;
    assert!(s.id == "verdifall" && felt[0].ledetekst.contains("20 000 kr"), "{:?}", felt[0].ledetekst);
    // Verdien er tilbake på 35 000 kr: 15 000 kr føres tilbake.
    let tilbake = med(SVAR_2026, "verdifall", "verdi", &[("post0", "35000")]);
    let mut g = grunnlag(2026, &selskap, BANK_2026, None);
    let vv = kjor(&mut g, &tilbake, &[]);
    let md_tilbake = ferdig(&vv);
    assert_eq!(sjekk(md_tilbake, Some(&g.selskap)).unwrap().avvik, Vec::<String>::new(), "{md_tilbake}");
    assert!(rad(md_tilbake, "Reversering av nedskrivning av finansielle eiendeler").contains("| 15 000 |"), "{md_tilbake}");
    assert!(rad(md_tilbake, "Fjordheim Teknologi AS (andre aksjer)").contains("| 30 000 | 0 | 15 000 | 0 | 15 000 |"), "{md_tilbake}");
    // Aldri over kostprisen: er aksjene verdt mer, føres hele nedskrivningen tilbake, og ikke mer.
    let over = med(SVAR_2026, "verdifall", "verdi", &[("post0", "60000")]);
    let mut g = grunnlag(2026, &selskap, BANK_2026, None);
    let vv = kjor(&mut g, &over, &[]);
    let md_over = ferdig(&vv);
    assert_eq!(sjekk(md_over, Some(&g.selskap)).unwrap().avvik, Vec::<String>::new(), "{md_over}");
    assert!(rad(md_over, "Andre aksjer").starts_with("| Andre aksjer | 50 000 | 20 000 |"), "{md_over}");
    assert!(rad(md_over, "Fjordheim Teknologi AS (andre aksjer)").contains("| 30 000 | 0 | 30 000 | 0 | 0 |"), "{md_over}");
    // Året etter starter fra regnskapet for 2026, og selskap.yaml teller ikke en gang til.
    let mut g = grunnlag(2027, &selskap, BANK_2027, Some(&md));
    let vv = kjor(&mut g, &med(SVAR_2027, "verdifall", "ja", &[]), &[]);
    let neste = ferdig(&vv);
    assert_eq!(sjekk(neste, Some(&g.selskap)).unwrap().avvik, Vec::<String>::new(), "{neste}");
    assert!(rad(neste, "Andre aksjer").starts_with("| Andre aksjer | 20 000 | 20 000 |"), "{neste}");
    assert!(rad(neste, "Fjordheim Teknologi AS (andre aksjer)").contains("| 30 000 | 0 | 0 | 0 | 30 000 |"), "{neste}");
}

/// Selges aksjene i det første året, går nedskrivningen fra selskap.yaml ut ved salget.
#[test]
fn aksjer_skrevet_ned_foer_det_foerste_aaret_selges() {
    let selskap = skrevet_ned_fra_foer().replace("    nedskrevet: 30000\n", "    nedskrevet: 30000\n    solgt_aar: 2026\n");
    let bank = "dato,beskrivelse,belop\n2026-03-31,Gebyr nettbank,-900\n2026-06-01,Oppgjør aksjer Fjordheim Teknologi AS,25000\n";
    let linjer: Svarene = &[("Oppgjør aksjer", "salg", &[("slag", "andre"), ("kostpris", "50000")])];
    let svar = med(SVAR_2026, "verdifall", "ja", &[]);
    let svar = med(&svar, "saldo", "oppgi", &[("belop", "74100")]);
    let mut g = grunnlag(2026, &selskap, bank, None);
    let vv = kjor(&mut g, &svar, linjer);
    let md = ferdig(&vv);
    assert_eq!(sjekk(md, Some(&g.selskap)).unwrap().avvik, Vec::<String>::new(), "{md}");
    assert!(rad(md, "Tap ved realisasjon av aksjer").contains("| 25 000 |"), "{md}");
    assert!(rad(md, "Reversering av nedskrivning av finansielle eiendeler").contains("| 30 000 |"), "{md}");
    assert!(rad(md, "**Årsresultat**").contains("| 4 100 |"), "{md}");
    assert!(rad(md, "Fjordheim Teknologi AS (andre aksjer)").contains("| 30 000 | 0 | 0 | 30 000 | 0 |"), "{md}");
}

/// selskap.yaml tar ikke imot en nedskrivning som ikke kan stemme.
#[test]
fn nedskrivningen_i_selskap_yaml_maa_kunne_stemme() {
    let selskap = skrevet_ned_fra_foer();
    for (ny, bit) in [
        ("    nedskrevet: 60000\n", "kostprisen"),
        ("    nedskrevet: -5\n", "nedskrevet"),
        ("    nedskrevet: 30000\n    kjopt_aar: 2026\n", "kjopt_aar"),
    ] {
        let feil = Selskap::les(&selskap.replace("    nedskrevet: 30000\n", ny)).expect_err(ny);
        assert!(feil.contains(bit) && feil.contains("Fjordheim Teknologi AS"), "{feil}");
    }
}

/// Regnskapet uten fjorårstallene i balansen, slik et år ført for hånd kan se ut det første året.
fn uten_fjortall(md: &str) -> String {
    let mut i_balansen = false;
    md.lines()
        .map(|l| {
            if l.starts_with("## ") {
                i_balansen = l.starts_with("## Balanse");
            }
            let celler: Vec<&str> = l.split('|').collect();
            if i_balansen && celler.len() == 5 { format!("{}|\n", celler[..3].join("|")) } else { format!("{l}\n") }
        })
        .collect()
}

/// Har regnskapet ingen fjorårstall, kommer åpningsbalansen fra selskap.yaml. Da holder
/// kontrollen nedskrivningen 01.01 opp mot eierpostene der.
#[test]
fn kontrollen_holder_foerste_aar_mot_selskap_yaml() {
    let selskap = skrevet_ned_fra_foer();
    let mut g = grunnlag(2026, &selskap, BANK_2026, None);
    let med_fjortall = ferdig(&kjor(&mut g, &med(SVAR_2026, "verdifall", "ja", &[]), &[])).to_string();
    assert!(rad(&med_fjortall, "Andre aksjer").starts_with("| Andre aksjer | 20 000 | 20 000 |"), "{med_fjortall}");
    let md = uten_fjortall(&med_fjortall);
    assert!(rad(&md, "Andre aksjer").trim_end() == "| Andre aksjer | 20 000 |", "{md}");
    let kontroll = sjekk(&md, Some(&g.selskap)).unwrap();
    assert_eq!(kontroll.avvik, Vec::<String>::new(), "{md}");
    assert!(kontroll.merknader.iter().any(|m| m.contains("selskap.yaml")), "{:?}", kontroll.merknader);
    fixtur("regnskap.nedskrivning.foerste.2026.md", &md);
    let rad_i_md = "| Fjordheim Teknologi AS (andre aksjer) | 30 000 | 0 | 0 | 0 | 30 000 |";
    assert!(md.contains(rad_i_md), "{md}");
    // Et annet beløp enn selskap.yaml sier.
    let feil = md.replace(rad_i_md, "| Fjordheim Teknologi AS (andre aksjer) | 20 000 | 0 | 0 | 0 | 20 000 |");
    assert!(sjekk(&feil, Some(&g.selskap)).is_err_and(|e| e.contains("Fjordheim Teknologi AS") && e.contains("selskap.yaml")), "{:?}", sjekk(&feil, Some(&g.selskap)).map(|r| r.avvik));
    // selskap.yaml uten nedskrivningen.
    assert!(sjekk(&md, Some(&Selskap::les(SELSKAP).unwrap())).is_err_and(|e| e.contains("Fjordheim Teknologi AS")));
    // Uten selskap.yaml kan ikke åpningsbalansen fastslås.
    assert!(sjekk(&md, None).is_err());
    // Seksjonen er borte: da mangler nedskrivningen fra selskap.yaml.
    let uten: String = md.lines().filter(|l| !l.contains("(andre aksjer) | 30 000 |") && !l.starts_with("| **Sum** | 30 000")).map(|l| format!("{l}\n")).collect();
    assert!(sjekk(&uten, Some(&g.selskap)).is_err_and(|e| e.contains("Fjordheim Teknologi AS")));
}

/// Står aksjene i selskapet som flere eierposter, kan ikke Ekorn følge nedskrivningen fra
/// selskap.yaml videre, og året føres ikke.
#[test]
fn nedskrevet_fra_foer_paa_to_eierposter_i_samme_selskap_foeres_ikke() {
    let to = format!("{}  - selskap: \"Fjordheim Teknologi AS\"\n    org_nummer: \"987654321\"\n    eierandel_prosent: 5\n    kostpris: 10000\n", skrevet_ned_fra_foer()).replace("annen_egenkapital: 80000", "annen_egenkapital: 90000");
    let g = grunnlag(2026, &to, BANK_2026, None);
    let feil = v::kjor(&g).expect_err("året føres ikke");
    assert!(feil.contains("Fjordheim Teknologi AS") && feil.contains("flere eierposter") && feil.contains("regnskapsfører"), "{feil}");
}

#[test]
fn en_verdi_som_ligner_verdien_av_en_aksje_blir_nevnt() {
    let kjoer = |verdi: &str| kjor(&mut grunnlag(2026, SELSKAP, BANK_2026, None), &med(SVAR_2026, "verdifall", "verdi", &[("post0", verdi)]), &[]);
    let vv = kjoer("200");
    assert!(vv.merknader.iter().any(|m| m.contains("verdien per aksje") && m.contains("Fjordheim")), "{:?}", vv.merknader);
    assert!(!ferdig(&vv).contains("verdien per aksje"), "et spørsmål til eieren står ikke i regnskapet");
    // 0 er verdien når aksjene er verdiløse, og en tidel eller mer er et vanlig fall.
    for verdi in ["0", "5000", "20000"] {
        let vv = kjoer(verdi);
        assert!(!vv.merknader.iter().any(|m| m.contains("verdien per aksje")), "{verdi}: {:?}", vv.merknader);
    }
}
