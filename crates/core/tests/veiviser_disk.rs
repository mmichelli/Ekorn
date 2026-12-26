//! Veiviseren mot disk: det terminalen og appen har felles. Et svar lagres bare når det
//! kan brukes, og et avvist svar endrer ingenting.

use std::fs;

use ekorn_core::kjerne::{self, Svarutfall};
use ekorn_core::veiviser as v;

mod felles;

const SELSKAP: &str = include_str!("../../../selskap.example.yaml");
const BANK: &str = include_str!("../../../bankeksport.example.csv");

fn mappe() -> tempfile::TempDir {
    let t = tempfile::tempdir().unwrap();
    fs::create_dir(t.path().join("2025")).unwrap();
    fs::write(t.path().join("selskap.yaml"), SELSKAP).unwrap();
    fs::write(t.path().join("2025/bankeksport.csv"), BANK).unwrap();
    t
}

fn svar(rot: &std::path::Path, valg: &str, felt: &[(&str, &str)]) -> Svarutfall {
    let vv = kjerne::veiviser_naa(rot, 2025).unwrap();
    let s = vv.neste.expect("et spørsmål venter");
    felles::forbi_sjekklista(rot, 2025, kjerne::veiviser_svar(rot, 2025, &s, valg, felt).unwrap())
}

fn lagret(u: Svarutfall) -> v::Veiviser {
    match u {
        Svarutfall::Lagret(vv) => vv,
        Svarutfall::Avvist(f) => panic!("avvist: {f}"),
    }
}

fn til_saldo(rot: &std::path::Path) {
    lagret(svar(rot, "ingen", &[]));
    lagret(svar(rot, "tall", &[("andre_driftskostnader", "100")]));
    lagret(svar(rot, "stemmer", &[]));
    lagret(svar(rot, "laan_inn", &[]));
    lagret(svar(rot, "vedtatt", &[("vedtaksdato", "2025-06-01"), ("slag", "ordinaert"), ("fjor_godkjent", "2025-06-01")]));
    lagret(svar(rot, "nei", &[]));
    lagret(svar(rot, "ja", &[]));
    let vv = lagret(svar(rot, "langsiktig", &[]));
    assert_eq!(vv.neste.unwrap().id, "saldo");
}

#[test]
fn et_svar_lagres_og_neste_spoersmaal_kommer() {
    let t = mappe();
    let vv = lagret(svar(t.path(), "ingen", &[]));
    assert_eq!(vv.neste.unwrap().id, "fjor");
    assert!(fs::read_to_string(t.path().join("2025/svar.yaml")).unwrap().contains("fremfoert"));
}

#[test]
fn et_svar_som_ikke_kan_brukes_avvises_og_lagres_ikke() {
    let t = mappe();
    til_saldo(t.path());
    let foer = fs::read_to_string(t.path().join("2025/svar.yaml")).unwrap();
    match svar(t.path(), "oppgi", &[("belop", "1")]) {
        Svarutfall::Avvist(f) => assert!(f.contains("stemmer ikke") && !f.contains("67 413"), "{f}"),
        Svarutfall::Lagret(_) => panic!("feil saldo ble godtatt"),
    }
    assert_eq!(fs::read_to_string(t.path().join("2025/svar.yaml")).unwrap(), foer);
    match svar(t.path(), "oppgi", &[("belop", "sekstisju")]) {
        Svarutfall::Avvist(f) => assert!(!f.is_empty()),
        Svarutfall::Lagret(_) => panic!("bokstaver ble godtatt som beløp"),
    }
}

#[test]
fn et_sperret_eller_ukjent_valg_avvises() {
    let t = mappe();
    let vv = kjerne::veiviser_naa(t.path(), 2025).unwrap();
    let s = vv.neste.unwrap();
    assert!(matches!(kjerne::veiviser_svar(t.path(), 2025, &s, "finnes-ikke", &[]).unwrap(), Svarutfall::Avvist(_)));
    assert!(!t.path().join("2025/svar.yaml").exists());
}

#[test]
fn angre_tar_bare_det_siste_svaret() {
    let t = mappe();
    til_saldo(t.path());
    lagret(svar(t.path(), "oppgi", &[("belop", "67413")]));
    lagret(svar(t.path(), "legg_til", &[("leverandoer", "A AS"), ("fakturadato", "2025-12-01"), ("belop", "100")]));
    lagret(svar(t.path(), "legg_til", &[("leverandoer", "B AS"), ("fakturadato", "2025-12-02"), ("belop", "200")]));
    assert_eq!(kjerne::veiviser_angre(t.path(), 2025, None).unwrap().as_deref(), Some("ubetalte"));
    let y = fs::read_to_string(t.path().join("2025/svar.yaml")).unwrap();
    assert!(y.contains("A AS") && !y.contains("B AS"), "{y}");
    // Med id: alle svar på det spørsmålet.
    // «linje-4» er linje 4 i bankeksporten, slik id-ene var før. Id-en nå er et avtrykk av linja.
    let linje4 = v::los_id(&v::les_bankeksport(BANK, 2025).unwrap(), "linje-4");
    assert!(linje4.starts_with("linje-") && linje4 != "linje-4", "{linje4}");
    assert_eq!(kjerne::veiviser_angre(t.path(), 2025, Some("linje-4")).unwrap().as_deref(), Some(linje4.as_str()));
    assert_eq!(kjerne::veiviser_naa(t.path(), 2025).unwrap().neste.unwrap().id, linje4);
    assert_eq!(kjerne::veiviser_angre(t.path(), 2025, Some("tull")).unwrap(), None);
}

#[test]
fn et_laast_aar_tar_verken_svar_eller_angring() {
    let t = mappe();
    let vv = kjerne::veiviser_naa(t.path(), 2025).unwrap();
    let s = vv.neste.unwrap();
    fs::write(t.path().join("2025/laast.json"), "{}").unwrap();
    assert!(kjerne::veiviser_svar(t.path(), 2025, &s, "ingen", &[]).is_err());
    assert!(kjerne::veiviser_angre(t.path(), 2025, None).is_err());
}

// --- Etter at regnskapet er skrevet ---------------------------------------------------

const ALLE: &[(&str, &[(&str, &str)])] = &[
    ("ingen", &[]),
    ("tall", &[("andre_driftskostnader", "100")]),
    ("stemmer", &[]),
    ("laan_inn", &[]),
    ("vedtatt", &[("vedtaksdato", "2025-06-01"), ("slag", "ordinaert"), ("fjor_godkjent", "2025-06-01")]),
    ("nei", &[]),
    ("ja", &[]),
    ("langsiktig", &[]),
    ("oppgi", &[("belop", "67413")]),
    ("ingen", &[]),
    ("ingen", &[]),
];

fn skrevet() -> tempfile::TempDir {
    let t = mappe();
    for (valg, felt) in ALLE {
        lagret(svar(t.path(), valg, felt));
    }
    let k = kjerne::veiviser_skriv(t.path(), 2025, false, "2026-01-10").unwrap();
    assert!(k.avvik.is_empty(), "{:?}", k.avvik);
    t
}

#[test]
fn kontrollen_oppdager_at_bankeksporten_er_endret_etter_at_regnskapet_ble_skrevet() {
    let t = skrevet();
    assert!(kjerne::kontroller_aar(t.path(), 2025, "2026-01-10").unwrap().avvik.is_empty());
    fs::write(t.path().join("2025/bankeksport.csv"), BANK.replace("Gebyr kontohold,-50", "Gebyr kontohold,-150")).unwrap();
    let k = kjerne::kontroller_aar(t.path(), 2025, "2026-01-10").unwrap();
    assert!(k.avvik.iter().any(|a| a.contains("bankfila") && a.contains("ekorn foer 2025")), "{:?}", k.avvik);
    // Status viser ikke lenger året som kontrollert.
    let s = kjerne::status(t.path(), 2025);
    assert!(s.neste.unwrap().contains("stemmer ikke lenger"), "status");
}

#[test]
fn kontrollen_oppdager_at_fjoraaret_er_endret() {
    let t = skrevet();
    fs::create_dir(t.path().join("2026")).unwrap();
    fs::write(t.path().join("2026/bankeksport.csv"), "dato,beskrivelse,belop\n2026-01-15,Gebyr kontohold,-50\n").unwrap();
    // Skatten for 2025 er 63 kr og betales ikke: den er under 100 kr og kreves ikke inn.
    for (valg, felt) in [("under_100", &[][..]), ("nei", &[]), ("nei", &[]), ("ja", &[]), ("langsiktig", &[]), ("oppgi", &[("belop", "67363")]), ("ingen", &[]), ("ingen", &[])] {
        let s = kjerne::veiviser_naa(t.path(), 2026).unwrap().neste.unwrap();
        assert!(matches!(kjerne::veiviser_svar(t.path(), 2026, &s, valg, felt).unwrap(), Svarutfall::Lagret(_)));
    }
    assert!(kjerne::veiviser_skriv(t.path(), 2026, false, "2027-01-10").unwrap().avvik.is_empty());
    // 2025 føres om med et utbytte for året: 2026 bygger da på noe som ikke finnes lenger.
    kjerne::veiviser_angre(t.path(), 2025, Some("utbytte")).unwrap();
    lagret(svar(t.path(), "belop", &[("belop", "3000")]));
    kjerne::veiviser_skriv(t.path(), 2025, false, "2027-01-11").unwrap();
    let k = kjerne::kontroller_aar(t.path(), 2026, "2027-01-11").unwrap();
    assert!(k.avvik.iter().any(|a| a.contains("regnskapet for 2025")), "{:?}", k.avvik);
}

#[test]
fn status_viser_hvor_langt_veiviseren_er_kommet() {
    let t = mappe();
    assert!(kjerne::status(t.path(), 2025).neste.unwrap().contains("ekorn foer 2025"));
    lagret(svar(t.path(), "ingen", &[]));
    let n = kjerne::status(t.path(), 2025).neste.unwrap();
    assert!(n.contains("1 av 16") && n.contains("Fjorårets resultat"), "{n}");
    lagret(svar(t.path(), "ingen", &[]));
    lagret(svar(t.path(), "laan_inn", &[]));
    lagret(svar(t.path(), "laan_til_eier", &[]));
    let n = kjerne::status(t.path(), 2025).neste.unwrap();
    assert!(n.contains("stoppet") && n.contains("regnskapsfører"), "{n}");
}

#[test]
fn et_haandfoert_regnskap_med_kontoen_i_minus_er_et_avvik() {
    let md = include_str!("../../../tests/fixtures/regnskap/regnskap.2025.md");
    let sel = ekorn_core::spor::Selskap::les(SELSKAP).unwrap();
    assert!(ekorn_core::spor::sjekk(md, Some(&sel)).unwrap().avvik.is_empty());
    // Samme år med en stor kostnad som tømmer kontoen: tallene i fila stemmer ikke
    // lenger, men avviket om kontoen i minus skal komme i tillegg.
    let md = md.replace("| 2025-01-15 | Gebyr kontohold | -50 |", "| 2025-01-15 | Gebyr kontohold | -90 050 |");
    let avvik = ekorn_core::spor::sjekk(&md, Some(&sel)).unwrap().avvik;
    assert!(avvik.iter().any(|a| a.contains("i minus")), "{avvik:?}");
}
