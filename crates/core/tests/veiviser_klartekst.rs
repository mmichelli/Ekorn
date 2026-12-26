//! Brukertest 5: veiviserens tekster skal kunne leses av en som ikke er regnskapskyndig,
//! på bokmål og engelsk. Regnskapet som skrives er det samme som før.

use ekorn_core::spor::Selskap;
use ekorn_core::sprak::{self, Sprak};
use ekorn_core::veiviser::{self as v, Grunnlag, Svar, Svarliste, Veiviser};

const SELSKAP: &str = include_str!("../../../selskap.example.yaml");
const BANK: &str = include_str!("../../../bankeksport.example.csv");

type Svarsett<'a> = (&'a str, &'a str, &'a [(&'a str, &'a str)]);

fn grunnlag(selskap: &str, bank: &str) -> Grunnlag {
    Grunnlag { aar: 2025, selskap: Selskap::les(selskap).unwrap(), bank: v::les_bankeksport(bank, 2025).unwrap(), fjor_md: None, svar: Svarliste::default(), megler: None }
}

fn kjor(g: &mut Grunnlag, svar: &[Svarsett]) -> Veiviser {
    for (id, valg, felt) in svar {
        let vv = v::kjor(g).unwrap();
        let s = vv.neste.unwrap_or_else(|| panic!("ventet {id}"));
        assert_eq!(s.id, v::los_id(&g.bank, id));
        g.svar.legg_til(Svar::ny(&s, valg, felt));
    }
    v::kjor(g).unwrap()
}

const FJOR: &[Svarsett] = &[("fremfoert", "ingen", &[]), ("fjor", "tall", &[("andre_driftskostnader", "100")]), ("fremfoert_kontroll", "stemmer", &[]), ("linje-3", "laan_inn", &[])];

/// Id-en spørsmålet om en linje i eksempelfila har («linje-4» er linje 4).
fn lid(linje: &str) -> String {
    v::los_id(&v::les_bankeksport(BANK, 2025).unwrap(), linje)
}

#[test]
fn stegene_forklares_i_klartekst() {
    let vv = v::kjor(&grunnlag(SELSKAP, BANK)).unwrap();
    assert_eq!(vv.steg_i_alt, 16);
    let nb = v::steg_forklaring(&vv);
    assert!(nb.contains("16 steg") && nb.contains("2 spørsmål om fjoråret") && nb.contains("7 linjene i bankeksporten") && nb.contains("7 til slutt") && nb.contains("andre bankkontoer, det Ekorn ikke fører, verdien av aksjene, lånet fra deg"), "{nb}");
    let en = sprak::med(Sprak::En, || v::steg_forklaring(&vv));
    assert!(en.contains("16 steps") && en.contains("2 questions about last year") && en.contains("7 lines in the bank export") && en.contains("7 at the end"), "{en}");
    // Et nystiftet selskap får ingen spørsmål om fjoråret.
    let nystiftet = SELSKAP.replace("stiftelsesaar: 2022", "stiftelsesaar: 2025");
    let vv = v::kjor(&grunnlag(&nystiftet, "dato,beskrivelse,belop\n2025-01-15,Gebyr kontohold,-50\n")).unwrap();
    let nb = v::steg_forklaring(&vv);
    assert!(nb.contains("8 steg") && nb.contains("1 linje i bankeksporten") && !nb.contains("fjoråret"), "{nb}");
}

#[test]
fn fjoraarets_resultat_sier_hvor_tallene_staar() {
    let mut g = grunnlag(SELSKAP, BANK);
    let vv = kjor(&mut g, &FJOR[..1]);
    let s = vv.neste.unwrap();
    assert_eq!(s.id, "fjor");
    let hjelp = s.hjelp.join(" ");
    assert!(hjelp.contains("Regnskapsregisteret") && hjelp.contains("Brønnøysundregistrene") && hjelp.contains("stiftelsesaar: 2025"), "{hjelp}");
    let en = sprak::med(Sprak::En, || v::kjor(&g)).unwrap().neste.unwrap().hjelp.join(" ");
    assert!(en.contains("Register of Company Accounts") && en.contains("annual accounts"), "{en}");
}

#[test]
fn utbytte_ført_etter_regel_vises_med_navnet_på_selskapet() {
    let mut g = grunnlag(SELSKAP, BANK);
    let vv = kjor(&mut g, FJOR);
    let f = vv.ferdige.iter().find(|f| f.id == lid("linje-2")).unwrap();
    assert!(f.automatisk);
    assert_eq!(f.utfall, "Utbytte fra Fjordheim Teknologi AS (du eier 25 %)");
    assert!(f.grunn.contains("«Utbytte fra datterselskap og tilknyttet selskap»") && f.grunn.chars().count() < 160, "{}", f.grunn);
    let mer = f.forklaring.as_deref().expect("den lange forklaringen skal finnes");
    assert!(mer.contains("Investeringer i tilknyttet selskap") && !mer.contains("Andre aksjer"), "{mer}");
    let en = sprak::med(Sprak::En, || v::kjor(&g)).unwrap();
    let f = en.ferdige.iter().find(|f| f.id == lid("linje-2")).unwrap();
    assert_eq!(f.utfall, "Dividend from Fjordheim Teknologi AS (you own 25 %)");
    // regnskap.md fører den som før.
    let mut g = grunnlag(SELSKAP, BANK);
    let vv = kjor(&mut g, &[FJOR[0], FJOR[1], FJOR[2], FJOR[3], ("linje-4", "vedtatt", &[("vedtaksdato", "2025-06-01"), ("slag", "ordinaert"), ("fjor_godkjent", "2025-06-01")]), ("kontoer", "nei", &[]), ("utenfor_ekorn", "nei", &[]), ("verdifall", "ja", &[]), ("laan", "langsiktig", &[]), ("saldo", "oppgi", &[("belop", "67413")]), ("ubetalte", "ingen", &[]), ("utbytte", "ingen", &[])]);
    assert!(vv.regnskap_md.unwrap().contains("| Utbytte fra datterselskap og tilknyttet selskap (25 %) |"));
}

#[test]
fn utbetaling_til_eier_er_skrevet_til_deg() {
    let mut g = grunnlag(SELSKAP, BANK);
    let s = kjor(&mut g, FJOR).neste.unwrap();
    assert_eq!(s.id, lid("linje-4"));
    assert!(s.hjelp.iter().any(|h| h.starts_with("Pengene gikk til deg, og ikke noe utbytte vedtatt i fjor dekker dem.")), "{:?}", s.hjelp);
    let en = sprak::med(Sprak::En, || v::kjor(&g)).unwrap().neste.unwrap();
    assert!(en.hjelp.iter().any(|h| h.starts_with("The money went to you, and no dividend decided last year covers it.")), "{:?}", en.hjelp);
}

#[test]
fn flagget_for_nedbetaling_sier_hvordan_svaret_tas_tilbake() {
    let mut g = grunnlag(SELSKAP, BANK);
    let vv = kjor(&mut g, &[FJOR[0], FJOR[1], FJOR[2], FJOR[3], ("linje-4", "nedbetaling", &[])]);
    let flagg = vv.ferdige.iter().find(|f| f.id == lid("linje-4")).unwrap().flagg.clone().unwrap();
    assert!(flagg.contains("du svarte") && !flagg.contains("eieren") && flagg.contains(&format!("ekorn foer 2025 --angre {}", lid("linje-4"))) && flagg.contains("«Ta tilbake svaret»"), "{flagg}");
    let en = sprak::med(Sprak::En, || v::kjor(&g)).unwrap();
    let flagg = en.ferdige.iter().find(|f| f.id == lid("linje-4")).unwrap().flagg.clone().unwrap();
    assert!(flagg.contains("you answered") && !flagg.contains("owner") && flagg.contains(&format!("ekorn guide 2025 --angre {}", lid("linje-4"))) && flagg.contains("\"Take back the answer\""), "{flagg}");
}

#[test]
fn sperret_utbytte_forklares_uten_faguttrykk() {
    // Fri egenkapital er -2 000 kr: det er ikke noe å dele ut.
    let selskap = SELSKAP.replace("annen_egenkapital: 15000 ", "annen_egenkapital: -2000 ").replace("laan_fra_aksjonaer: 50000 ", "laan_fra_aksjonaer: 67000 ");
    let mut g = grunnlag(&selskap, BANK);
    let s = kjor(&mut g, FJOR).neste.unwrap();
    let sperret = |s: &v::Spoersmaal| s.valg.iter().find(|x| x.id == "vedtatt").unwrap().sperret.clone().unwrap();
    let nb = sperret(&s);
    assert!(nb.contains("ikke noe overskudd igjen å dele ut") && nb.contains("-2 000 kr") && nb.contains("10 000 kr") && nb.contains("§ 8-1") && nb.contains("regnskapsfører") && nb.contains("nedbetaling"), "{nb}");
    assert!(!nb.contains("sist godkjente balanse"), "{nb}");
    let en = sperret(&sprak::med(Sprak::En, || v::kjor(&g)).unwrap().neste.unwrap());
    assert!(en.contains("no profit left to pay out") && en.contains("-2 000 kr") && en.contains("§ 8-1") && en.contains("accountant"), "{en}");
    // Med noe å dele ut, men for lite: beløpet som var igjen.
    let bank = BANK.replace("Utbytte til aksjonaer,-10000", "Utbytte til aksjonaer,-16000");
    let s = kjor(&mut grunnlag(SELSKAP, &bank), FJOR).neste.unwrap();
    let nb = sperret(&s);
    assert!(nb.contains("bare 15 000 kr igjen å dele ut") && nb.contains("16 000 kr"), "{nb}");
}

/// Overkurs er innskutt av aksjonærene: Ekorn fører ikke utbytte av den, og sier hvorfor.
#[test]
fn overkurs_er_ikke_med_i_det_som_kan_deles_ut() {
    let selskap = SELSKAP.replace("overkursfond: 0 ", "overkursfond: 40000 ").replace("laan_fra_aksjonaer: 50000 ", "laan_fra_aksjonaer: 10000 ");
    let bank = BANK.replace("Utbytte til aksjonaer,-10000", "Utbytte til aksjonaer,-16000");
    let s = kjor(&mut grunnlag(&selskap, &bank), FJOR).neste.unwrap();
    let sperret = s.valg.iter().find(|x| x.id == "vedtatt").unwrap().sperret.clone().unwrap();
    assert!(sperret.contains("bare 15 000 kr igjen å dele ut") && sperret.contains("Overkursen på 40 000 kr") && sperret.contains("§ 10-11"), "{sperret}");
    // Utbytte for året: grensen er opptjent egenkapital, og overkursen nevnes for seg.
    let mut g = grunnlag(&selskap, BANK);
    kjor(&mut g, FJOR);
    let s = loop {
        let s = v::kjor(&g).unwrap().neste.expect("spørsmålet om utbytte for året");
        let (valg, felt): (&str, &[(&str, &str)]) = match s.id.as_str() {
            "utbytte" => break s,
            "kontoer" | "utenfor_ekorn" => ("nei", &[]),
            "verdifall" => ("ja", &[]),
            "ubetalte" => ("ingen", &[]),
            "saldo" => ("oppgi", &[("belop", "67413")]),
            "laan_vilkaar" => ("langsiktig", &[]),
            _ => (s.valg.iter().find(|x| x.sperret.is_none() && !x.utenfor && x.felt.is_empty()).unwrap_or_else(|| panic!("{}: {:?}", s.id, s.valg)).id.as_str(), &[]),
        };
        g.svar.legg_til(Svar::ny(&s, valg, felt));
    };
    let hjelp = s.hjelp.join(" ");
    assert!(hjelp.contains("Overkursen på 40 000 kr") && hjelp.contains("§ 10-11") && !hjelp.contains("lovens øvre grense"), "{hjelp}");
}

#[test]
fn ubetalt_regning_forklares_i_klartekst() {
    let mut g = grunnlag(SELSKAP, BANK);
    let s = kjor(&mut g, &[FJOR[0], FJOR[1], FJOR[2], FJOR[3], ("linje-4", "vedtatt", &[("vedtaksdato", "2025-06-01"), ("slag", "ordinaert"), ("fjor_godkjent", "2025-06-01")]), ("kontoer", "nei", &[]), ("utenfor_ekorn", "nei", &[]), ("verdifall", "ja", &[]), ("laan", "langsiktig", &[]), ("saldo", "oppgi", &[("belop", "67413")])]).neste.unwrap();
    assert_eq!(s.id, "ubetalte");
    let ny = |s: &v::Spoersmaal| s.valg.iter().find(|x| x.id == "legg_til").unwrap().forklaring.clone();
    let nb = ny(&s);
    assert!(nb.contains("kostnad i år") && nb.contains("penger selskapet skylder"), "{nb}");
    let en = ny(&sprak::med(Sprak::En, || v::kjor(&g)).unwrap().neste.unwrap());
    assert!(en.contains("expense this year") && en.contains("money the company owes"), "{en}");
}

#[test]
fn et_beloep_som_kan_leses_to_veier_avvises() {
    let belop = v::Felt { id: "belop".into(), ledetekst: "Beløp".into(), slag: v::Feltslag::Belop, valgfritt: false };
    for tvetydig in ["1.250", "2,000", "50,000", "-1.250", "1.250 kr"] {
        let feil = v::kontroller_felt(&belop, tvetydig).unwrap_err();
        assert!(feil.contains(tvetydig.trim_end_matches(" kr")) && feil.contains("1 250") && feil.contains("to sifre"), "{tvetydig}: {feil}");
        let en = sprak::med(Sprak::En, || v::kontroller_felt(&belop, tvetydig)).unwrap_err();
        assert!(en.contains("1 250") && en.contains("two digits"), "{tvetydig}: {en}");
    }
    for entydig in ["1250", "1 250", "1 250,50", "1250.50", "1.250,50", "12,5", "1.250.000", "250"] {
        assert!(v::kontroller_felt(&belop, entydig).is_ok(), "{entydig}");
    }
}

#[test]
fn engelsk_sier_supporting_document_ikke_receipt() {
    let katalog = include_str!("../sprak/en/veiviser.txt");
    let engelsk: String = katalog.lines().filter(|l| !l.starts_with("nb: ")).collect::<Vec<_>>().join("\n").to_lowercase();
    assert!(!engelsk.contains("receipt for") && !engelsk.contains("are the receipt") && !engelsk.contains("is the receipt"), "veiviser.txt bruker fortsatt receipt for et bilag");
}
