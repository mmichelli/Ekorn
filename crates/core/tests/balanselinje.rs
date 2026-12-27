//! En eierpost som krysser grensen for datterselskap (50 %) eller tilknyttet selskap (20 %),
//! skal stå på en annen linje i balansen. Den flyttingen fører ikke Ekorn: året stopper med
//! en klar beskjed, i stedet for at aksjene blir stående på feil linje. Tallene er syntetiske.

use ekorn_core::veiviser::{self as v, Grunnlag, Svar, Svarliste};
use ekorn_core::spor::Selskap;

/// Selskapet eier 95 % av Fjordheim Teknologi AS, til kostpris 200 000 kr.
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
  annen_egenkapital: 270000
eierposter:
  - selskap: "Fjordheim Teknologi AS"
    org_nummer: "987654321"
    eierandel_prosent: 95
    kostpris: 200000
"#;

type Svarene<'a> = &'a [(&'a str, &'a str, &'a [(&'a str, &'a str)])];

fn grunnlag(aar: i32, selskap: &str, bank: &str, fjor: Option<&str>) -> Grunnlag {
    Grunnlag { aar, selskap: Selskap::les(selskap).unwrap(), bank: v::les_bankeksport(bank, aar).unwrap(), fjor_md: fjor.map(str::to_string), svar: Svarliste::default(), megler: None }
}

/// Svarer på hvert spørsmål etter id-en. Banklinjer har id-en «bank».
fn kjor(g: &mut Grunnlag, svar: Svarene) -> v::Veiviser {
    let mut forrige = String::new();
    loop {
        let vv = v::kjor(g).unwrap();
        let Some(s) = vv.neste.as_ref().filter(|s| s.feil.is_none()) else { return vv };
        let id = if s.tekst.contains("med teksten") { "bank" } else { s.id.as_str() };
        let Some((_, valg, felt)) = svar.iter().find(|(i, _, _)| id == *i) else { return vv };
        if forrige == s.id {
            return vv;
        }
        forrige.clone_from(&s.id);
        g.svar.legg_til(Svar::ny(s, valg, felt));
    }
}

const AARSSLUTT: Svarene = &[("fremfoert", "ingen", &[]), ("fjor", "ingen", &[]), ("kontoer", "nei", &[]), ("utenfor_ekorn", "nei", &[]), ("verdifall", "ja", &[]), ("ubetalte", "ingen", &[]), ("utbytte", "ingen", &[]), ("rentebegrensning", "annet", &[("navn", "Konsernregnskap AS"), ("org_nummer", "911111128")])];

fn med<'a>(ekstra: Svarene<'a>) -> Vec<(&'a str, &'a str, &'a [(&'a str, &'a str)])> {
    AARSSLUTT.iter().chain(ekstra).copied().collect()
}

const SALG_2025: &str = "dato,beskrivelse,belop\n2025-06-01,Salg aksjer Fjordheim Teknologi AS,300000\n";
const DELSALG: (&str, &str, &[(&str, &str)]) = ("bank", "salg", &[("slag", "datter"), ("kostpris", "120000")]);

/// Id-en til spørsmålet må ikke kunne forveksles med en banklinje: «linje-N» er den gamle
/// id-en til linje N i bankeksporten, og blir fortsatt oversatt til den linjas spørsmål.
#[test]
fn spoersmaalet_om_linjen_har_en_id_som_ikke_er_en_banklinje() {
    let selskap = SELSKAP.replace("eierposter:\n", "eierposter:\n  - selskap: \"Alfa AS\"\n    org_nummer: \"912345678\"\n    eierandel_prosent: 10\n    kostpris: 70000\n").replace("annen_egenkapital: 270000", "annen_egenkapital: 340000");
    let mut g = grunnlag(2025, &selskap, SALG_2025, None);
    let vv = kjor(&mut g, &med(&[DELSALG]));
    let s = vv.neste.as_ref().expect("spørsmålet om linjen");
    assert!(s.tekst.contains("Fjordheim Teknologi AS"), "{}", s.tekst);
    assert_eq!(s.id, "balanselinje-1");
    assert_eq!(v::los_id(&g.bank, &s.id), s.id);
}

/// Selges en del av et datterselskap, spør Ekorn om selskapet fortsatt er et datterselskap
/// 31.12. Er det det, går året videre.
#[test]
fn etter_et_delsalg_spoer_ekorn_om_linjen_i_balansen() {
    let mut g = grunnlag(2025, SELSKAP, SALG_2025, None);
    let vv = kjor(&mut g, &med(&[DELSALG]));
    let s = vv.neste.as_ref().expect("spørsmålet om linjen");
    assert_eq!(s.id, "balanselinje-0", "{}", s.tekst);
    assert!(s.tekst.contains("Fjordheim Teknologi AS") && s.tekst.contains("datterselskap"), "{}", s.tekst);
    assert!(s.lov.iter().any(|l| l == "rskl 1-3"), "{:?}", s.lov);
    let vv = kjor(&mut g, &med(&[DELSALG, ("balanselinje-0", "ja", &[]), ("saldo", "oppgi", &[("belop", "400000")])]));
    assert!(vv.utenfor.is_none(), "{:?}", vv.utenfor);
    let md = vv.regnskap_md.as_deref().unwrap_or_else(|| panic!("venter på {:?}", vv.neste.as_ref().map(|s| (&s.id, &s.feil))));
    assert!(md.lines().any(|l| l.starts_with("| Aksjer i datterselskap") && l.contains("80 000")), "{md}");
}

/// Er selskapet ikke lenger et datterselskap, stopper året: aksjene skal til en annen linje.
#[test]
fn et_datterselskap_som_ikke_er_det_lenger_stopper_aaret() {
    let mut g = grunnlag(2025, SELSKAP, SALG_2025, None);
    let vv = kjor(&mut g, &med(&[DELSALG, ("balanselinje-0", "nei", &[])]));
    let stopp = vv.utenfor.as_deref().expect("året stopper");
    assert!(stopp.contains("en annen linje i balansen") && stopp.contains("regnskapsfører"), "{stopp}");
    assert!(vv.regnskap_md.is_none());
}

/// Det samme gjelder et tilknyttet selskap som selges ned: spørsmålet er om selskapet
/// fortsatt eier 20 % eller mer.
#[test]
fn et_tilknyttet_selskap_som_selges_ned_faar_spoersmaalet_om_20_prosent() {
    let selskap = SELSKAP.replace("eierandel_prosent: 95", "eierandel_prosent: 30");
    let mut g = grunnlag(2025, &selskap, SALG_2025, None);
    let vv = kjor(&mut g, &med(&[("bank", "salg", &[("slag", "tilknyttet"), ("kostpris", "120000")])]));
    let s = vv.neste.as_ref().expect("spørsmålet om linjen");
    assert_eq!(s.id, "balanselinje-0", "{}", s.tekst);
    assert!(s.tekst.contains("20 %"), "{}", s.tekst);
    assert!(s.lov.iter().any(|l| l == "rskl 1-4"), "{:?}", s.lov);
}

/// Andre aksjer har ingen grense nedover, og et salg av hele posten trenger ikke spørsmålet.
#[test]
fn andre_aksjer_og_salg_av_hele_posten_faar_ikke_spoersmaalet() {
    let selskap = SELSKAP.replace("eierandel_prosent: 95", "eierandel_prosent: 10");
    let mut g = grunnlag(2025, &selskap, SALG_2025, None);
    let vv = kjor(&mut g, &med(&[("bank", "salg", &[("slag", "andre"), ("kostpris", "120000")]), ("saldo", "oppgi", &[("belop", "400000")])]));
    assert!(vv.regnskap_md.is_some(), "venter på {:?}", vv.neste.as_ref().map(|s| (&s.id, &s.feil)));
    let mut g = grunnlag(2025, &SELSKAP.replace("    kostpris: 200000\n", "    kostpris: 200000\n    solgt_aar: 2025\n"), SALG_2025, None);
    let vv = kjor(&mut g, &med(&[("bank", "salg", &[("slag", "datter"), ("kostpris", "200000")]), ("konsern-0", "nei", &[]), ("saldo", "oppgi", &[("belop", "400000")])]));
    assert!(vv.regnskap_md.is_some(), "venter på {:?}", vv.neste.as_ref().map(|s| (&s.id, &s.feil)));
}

fn aaret_2025() -> String {
    let mut g = grunnlag(2025, SELSKAP, SALG_2025, None);
    let vv = kjor(&mut g, &med(&[DELSALG, ("balanselinje-0", "ja", &[]), ("saldo", "oppgi", &[("belop", "400000")])]));
    vv.regnskap_md.expect("2025 er ført")
}

const BANK_2026: &str = "dato,beskrivelse,belop\n2026-03-31,Gebyr nettbank,-900\n";

/// Året etter er selskap.yaml rettet slik Ekorn ba om: kostprisen er satt ned og eierandelen
/// rettet. Står eierposten da på en annen linje enn aksjene gjør i regnskapet, stopper året.
#[test]
fn en_eierpost_paa_en_annen_linje_enn_regnskapet_stopper_aaret() {
    let fjor = aaret_2025();
    let selskap = SELSKAP.replace("eierandel_prosent: 95", "eierandel_prosent: 38").replace("kostpris: 200000", "kostpris: 80000");
    let mut g = grunnlag(2026, &selskap, BANK_2026, Some(&fjor));
    let vv = kjor(&mut g, &med(&[]));
    let stopp = vv.utenfor.as_deref().expect("året stopper");
    assert!(stopp.contains("Aksjer i datterselskap") && stopp.contains("Investeringer i tilknyttet selskap") && stopp.contains("80 000"), "{stopp}");
    assert!(stopp.contains("regnskapsfører"), "{stopp}");
}

/// Med samme linje i selskap.yaml og i regnskapet går året etter som før.
#[test]
fn samme_linje_aaret_etter_gaar_videre() {
    let fjor = aaret_2025();
    let selskap = SELSKAP.replace("eierandel_prosent: 95", "eierandel_prosent: 55").replace("kostpris: 200000", "kostpris: 80000");
    let mut g = grunnlag(2026, &selskap, BANK_2026, Some(&fjor));
    let vv = kjor(&mut g, &med(&[("saldo", "oppgi", &[("belop", "399100")])]));
    assert!(vv.utenfor.is_none(), "{:?}", vv.utenfor);
    assert!(vv.regnskap_md.is_some(), "venter på {:?}", vv.neste.as_ref().map(|s| (&s.id, &s.feil)));
}

/// Kjøpes det mer i et selskap som alt står på en annen linje, blir samme selskap stående på
/// to linjer. Det stopper også.
#[test]
fn et_kjoep_som_loefter_eierposten_til_en_annen_linje_stopper_aaret() {
    let selskap_2025 = SELSKAP.replace("eierandel_prosent: 95", "eierandel_prosent: 15");
    let mut g = grunnlag(2025, &selskap_2025, "dato,beskrivelse,belop\n2025-03-31,Gebyr nettbank,-900\n", None);
    let vv = kjor(&mut g, &med(&[("saldo", "oppgi", &[("belop", "99100")])]));
    let fjor = vv.regnskap_md.expect("2025 er ført");
    let selskap = SELSKAP.replace("eierandel_prosent: 95", "eierandel_prosent: 60").replace("kostpris: 200000", "kostpris: 250000");
    let bank = "dato,beskrivelse,belop\n2026-05-01,Kjøp aksjer Fjordheim Teknologi AS,-50000\n";
    let mut g = grunnlag(2026, &selskap, bank, Some(&fjor));
    let vv = kjor(&mut g, &med(&[("bank", "kjop", &[("slag", "datter")])]));
    let stopp = vv.utenfor.as_deref().unwrap_or_else(|| panic!("året stopper, venter på {:?}", vv.neste.as_ref().map(|s| (&s.id, &s.feil))));
    assert!(stopp.contains("Aksjer i datterselskap") && stopp.contains("Andre aksjer"), "{stopp}");
}
