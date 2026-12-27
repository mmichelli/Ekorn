//! Veiviseren: fra bankeksport til `regnskap.md` uten språkmodell. Den låste modellen
//! avgjør det den kan etter regel, og stiller ett spørsmål om gangen der CLAUDE.md sier
//! «flagg og spør». Svarene er en liste som kan lagres, så samme grunnlag og samme svar
//! alltid gir samme regnskap.

use ekorn_core::spor::{self, Selskap};
use ekorn_core::veiviser::{self as v, Grunnlag, Svar, Svarliste, Veiviser};

const SELSKAP: &str = include_str!("../../../selskap.example.yaml");
const BANK: &str = include_str!("../../../bankeksport.example.csv");
const FASIT: &str = include_str!("../../../tests/fixtures/regnskap/regnskap.2025.md");

fn grunnlag(aar: i32, selskap: &str, bank: &str, fjor: Option<&str>) -> Grunnlag {
    Grunnlag { aar, selskap: Selskap::les(selskap).unwrap(), bank: v::les_bankeksport(bank, aar).unwrap(), fjor_md: fjor.map(str::to_string), svar: Svarliste::default(), megler: None }
}

/// Svarer på spørsmålene i tur og orden. Hvert svar er (id, valg, felt).
/// Ett svar: spørsmålets id, valget og feltene.
type Svarsett<'a> = (&'a str, &'a str, &'a [(&'a str, &'a str)]);

fn kjor(g: Grunnlag, svar: &[Svarsett]) -> (Veiviser, Grunnlag) {
    kjor_med(g, svar, true)
}

/// Spørsmålene som kom til i runde 6 (kontroll av fremført underskudd, innskuddet fra eier,
/// andre bankkontoer og vilkårene for lånet), med svaret eksempelåret har. `kjor` svarer
/// dem selv når en test ikke nevner dem, så eldre tester tester det de alltid har testet.
/// `kjor_med(.., false)` svarer bare det testen sier.
fn selvsvar(s: &v::Spoersmaal) -> Option<&'static str> {
    match s.id.as_str() {
        "fremfoert_kontroll" => Some("stemmer"),
        "kontoer" => Some("nei"),
        "utenfor_ekorn" => Some("nei"),
        "verdifall" => Some("ja"),
        "laan" => Some("langsiktig"),
        _ if s.gjelder.ends_with("Innskudd fra eier") => Some("laan_inn"),
        _ => None,
    }
}

fn kjor_med(mut g: Grunnlag, svar: &[Svarsett], selv: bool) -> (Veiviser, Grunnlag) {
    let svar_selv = |g: &mut Grunnlag, unntatt: Option<&str>| loop {
        let vv = v::kjor(g).unwrap();
        let Some(s) = vv.neste.as_ref() else { return };
        let Some(valg) = selvsvar(s).filter(|_| selv && unntatt.is_none_or(|u| v::los_id(&g.bank, u) != s.id)) else { return };
        g.svar.legg_til(Svar::ny(s, valg, &[]));
    };
    for (id, valg, felt) in svar {
        svar_selv(&mut g, Some(id));
        let vv = v::kjor(&g).unwrap();
        let s = vv.neste.as_ref().unwrap_or_else(|| panic!("ventet spørsmålet {id}, men veiviseren er ferdig eller stoppet: {:?}", vv.utenfor));
        // «linje-N» er linje N i bankeksporten; id-en spørsmålet har er et avtrykk av linja.
        assert_eq!(s.id, v::los_id(&g.bank, id), "feil spørsmål ({id}): {} / {}", s.tittel, s.tekst);
        let valgt = s.valg.iter().find(|x| x.id == *valg).unwrap_or_else(|| panic!("{id}: valget {valg} finnes ikke blant {:?}", s.valg.iter().map(|x| &x.id).collect::<Vec<_>>()));
        assert!(valgt.sperret.is_none(), "{id}: {valg} er sperret: {:?}", valgt.sperret);
        g.svar.legg_til(Svar::ny(s, valg, felt));
    }
    svar_selv(&mut g, None);
    (v::kjor(&g).unwrap(), g)
}

/// Svarene som gir eksempelåret: selskapet er eldre enn Ekorn, så fjoråret må oppgis.
const EKSEMPEL: &[Svarsett] = &[
    ("fremfoert", "ingen", &[]),
    ("fjor", "tall", &[("andre_driftskostnader", "100")]),
    ("linje-4", "vedtatt", VEDTATT),
    ("saldo", "oppgi", &[("belop", "67413")]),
    ("ubetalte", "ingen", &[]),
    ("utbytte", "ingen", &[]),
];

/// Utbyttet i eksempelåret: ordinært utbytte for 2024, vedtatt da 2024 ble godkjent.
const VEDTATT: &[(&str, &str)] = &[("vedtaksdato", "2025-06-01"), ("slag", "ordinaert"), ("fjor_godkjent", "2025-06-01")];

/// Id-en spørsmålet om linje `nr` i bankeksporten har.
fn id(g: &Grunnlag, nr: usize) -> String {
    v::los_id(&g.bank, &format!("linje-{nr}"))
}

fn tall(md: &str) -> Vec<(&'static str, i64)> {
    spor::rapportert(&spor::les_regnskap(md).unwrap())
}

#[test]
fn eksempelaaret_gir_samme_tall_som_fasiten() {
    let (vv, g) = kjor(grunnlag(2025, SELSKAP, BANK, None), EKSEMPEL);
    assert!(vv.neste.is_none() && vv.utenfor.is_none(), "{:?}", vv.neste.map(|s| s.id));
    let md = vv.regnskap_md.expect("regnskapet skal være ferdig");
    // Fasiten har Fjordheim Teknologi AS (25 %) under andre aksjer. Veiviseren fører den
    // på linjen for tilknyttet selskap (rskl. § 1-4).
    let fasit = FASIT.replace("| Andre aksjer | 50 000 | 50 000 |", "| Investeringer i tilknyttet selskap | 50 000 | 50 000 |\n| Andre aksjer | 0 | 0 |");
    assert_eq!(tall(&md), tall(&fasit));
    // Fjorårskolonnen også: resultat fra svaret, balanse fra selskap.yaml.
    let fjor = |t: &str| spor::les_regnskap(t).unwrap();
    assert_eq!(fjor(&md).balanse.iter().map(|r| r.get(2).cloned()).collect::<Vec<_>>(), fjor(&fasit).balanse.iter().map(|r| r.get(2).cloned()).collect::<Vec<_>>());
    assert!(md.contains("| Andre driftskostnader | 125 | 100 |"), "{md}");
    assert!(md.contains("| **Årsresultat** | 12 350 | -100 |"), "{md}");
    // Det ferdige regnskapet går gjennom den samme kontrollen som `ekorn sjekk`.
    let sjekk = spor::sjekk(&md, Some(&g.selskap)).unwrap();
    assert!(sjekk.avvik.is_empty(), "{:?}", sjekk.avvik);
    assert!(!md.contains("01010112345"), "fødselsnummer skal aldri i regnskap.md");
}

#[test]
fn det_modellen_kan_avgjoere_spoer_den_ikke_om() {
    let (vv, _g) = kjor(grunnlag(2025, SELSKAP, BANK, None), &EKSEMPEL[..2]);
    let auto: Vec<(&str, &str)> = vv.ferdige.iter().filter(|f| f.automatisk).map(|f| (f.id.as_str(), f.utfall.as_str())).collect();
    assert_eq!(auto, [(id(&_g, 1).as_str(), "Andre driftskostnader"), (id(&_g, 2).as_str(), "Utbytte fra Fjordheim Teknologi AS (du eier 25 %)")]);
    // «Innskudd fra eier» kan være lån eller egenkapital: det spør veiviseren om.
    assert!(vv.ferdige.iter().any(|f| f.id == id(&_g, 3) && !f.automatisk && f.utfall == "Lån fra aksjonær (innskudd)"));
    // Hver automatisk føring sier hvilken regel som avgjorde den.
    assert!(vv.ferdige.iter().all(|f| !f.grunn.is_empty()));
    assert_eq!(vv.neste.unwrap().id, id(&_g, 4));
}

#[test]
fn utbetaling_til_eier_uten_avsetning_gir_de_fire_svarene() {
    let (vv, _) = kjor(grunnlag(2025, SELSKAP, BANK, None), &EKSEMPEL[..2]);
    let s = vv.neste.unwrap();
    assert!(s.tekst.contains("10 000 kr") && s.tekst.contains("15.06.2025"), "{}", s.tekst);
    let valg: Vec<&str> = s.valg.iter().map(|x| x.id.as_str()).collect();
    assert_eq!(valg, ["nedbetaling", "vedtatt", "vedtak_ukjent", "laan_til_eier", "overkurs_tilbake", "kapital_tilbake", "kostnad", "loenn"]);
    assert!(s.lov.contains(&"asl 8-1".to_string()), "{:?}", s.lov);
    // Et vedtak som ikke finnes, utlån til eier og annen tilbakebetaling av kapital er utenfor modellen.
    assert!(s.valg[2].utenfor && s.valg[3].utenfor && s.valg[5].utenfor);
    // Selskapet har ingen overkurs, så den kan ikke betales tilbake.
    assert!(!s.valg[4].utenfor && s.valg[4].sperret.as_deref().is_some_and(|g| g.contains("ingen overkurs")), "{:?}", s.valg[4].sperret);
    assert!(s.valg[2].forklaring.contains("Skriv ikke en protokoll nå med en tidligere dato"), "{}", s.valg[2].forklaring);
    assert!(s.valg.iter().all(|x| !x.tekst.is_empty() && !x.forklaring.is_empty()));
}

#[test]
fn et_svar_utenfor_modellen_stopper_uten_regnskap() {
    let mut svar = EKSEMPEL[..2].to_vec();
    svar.push(("linje-4", "laan_til_eier", &[]));
    let (vv, _) = kjor(grunnlag(2025, SELSKAP, BANK, None), &svar);
    assert!(vv.neste.is_none() && vv.regnskap_md.is_none());
    let grunn = vv.utenfor.unwrap();
    assert!(grunn.contains("regnskapsfører") && grunn.contains("Utbytte til aksjonaer"), "{grunn}");
}

#[test]
fn utbytte_vedtatt_i_aaret_krever_dekning_i_fjoraarets_balanse() {
    // Fri egenkapital i åpningsbalansen er 15 000. En utbetaling på 16 000 har ikke dekning.
    let bank = BANK.replace("Utbytte til aksjonaer,-10000", "Utbytte til aksjonaer,-16000");
    let (vv, _) = kjor(grunnlag(2025, SELSKAP, &bank, None), &EKSEMPEL[..2]);
    let s = vv.neste.unwrap();
    let vedtatt = s.valg.iter().find(|x| x.id == "vedtatt").unwrap();
    let grunn = vedtatt.sperret.as_ref().expect("skal være sperret");
    assert!(grunn.contains("15 000 kr") && grunn.contains("§ 8-1"), "{grunn}");
    // Nedbetaling er fortsatt mulig: lånet er 50 000 + 20 000.
    assert!(s.valg.iter().find(|x| x.id == "nedbetaling").unwrap().sperret.is_none());
}

#[test]
fn nedbetaling_kan_ikke_overstige_laanet() {
    let selskap = SELSKAP.replace("laan_fra_aksjonaer: 50000", "laan_fra_aksjonaer: 0").replace("annen_egenkapital: 15000", "annen_egenkapital: 65000");
    let bank = BANK.replace("2025-04-02,Innskudd fra eier,20000\n", "");
    let (vv, _g) = kjor(grunnlag(2025, &selskap, &bank, None), &EKSEMPEL[..2]);
    let s = vv.neste.unwrap();
    assert_eq!(s.id, id(&_g, 3));
    let grunn = s.valg.iter().find(|x| x.id == "nedbetaling").unwrap().sperret.clone().unwrap();
    assert!(grunn.contains("0 kr"), "{grunn}");
}

#[test]
fn med_baade_avsetning_og_laan_spoer_den_alltid() {
    let selskap = SELSKAP.replace("avsatt_utbytte: 0 ", "avsatt_utbytte: 10000 ").replace("annen_egenkapital: 15000", "annen_egenkapital: 5000");
    let (vv, _g) = kjor(grunnlag(2025, &selskap, BANK, None), &EKSEMPEL[..2]);
    let s = vv.neste.unwrap();
    assert_eq!(s.id, id(&_g, 4));
    let valg: Vec<&str> = s.valg.iter().map(|x| x.id.as_str()).collect();
    assert_eq!(&valg[..3], ["avsetning", "nedbetaling", "delt"]);
    assert!(s.tekst.contains("både") || s.hjelp.iter().any(|h| h.contains("både")), "{s:?}");
}

#[test]
fn delt_utbetaling_foeres_som_to_linjer() {
    let selskap = SELSKAP.replace("avsatt_utbytte: 0 ", "avsatt_utbytte: 6000 ").replace("annen_egenkapital: 15000", "annen_egenkapital: 9000");
    let mut svar = EKSEMPEL.to_vec();
    svar[2] = ("linje-4", "delt", &[("belop", "6000")]);
    svar.push(("utbytte_aapning", "foer", &[]));
    let (vv, g) = kjor(grunnlag(2025, &selskap, BANK, None), &svar);
    let md = vv.regnskap_md.unwrap();
    assert!(md.contains("| 2025-06-15 | Utbytte til aksjonaer | -6 000 | Avsatt utbytte (utbetaling) |"), "{md}");
    assert!(md.contains("| 2025-06-15 | Utbytte til aksjonaer | -4 000 | Lån fra aksjonær (nedbetaling) |"), "{md}");
    assert!(md.contains("| Utbetalt i året mot den avsetningen | 6 000 |"));
    assert!(spor::sjekk(&md, Some(&g.selskap)).unwrap().avvik.is_empty());
}

#[test]
fn med_bare_avsetning_gjoer_utbetalingen_opp_avsetningen_uten_spoersmaal() {
    let selskap = SELSKAP.replace("avsatt_utbytte: 0 ", "avsatt_utbytte: 10000 ").replace("annen_egenkapital: 15000", "annen_egenkapital: 55000").replace("laan_fra_aksjonaer: 50000", "laan_fra_aksjonaer: 0");
    let bank = BANK.replace("2025-04-02,Innskudd fra eier,20000\n", "");
    let (vv, _g) = kjor(grunnlag(2025, &selskap, &bank, None), &EKSEMPEL[..2]);
    let f = vv.ferdige.iter().find(|f| f.id == id(&_g, 3)).expect("ført uten spørsmål");
    assert!(f.automatisk);
    assert_eq!(f.utfall, "Avsatt utbytte (utbetaling)");
}

#[test]
fn saldoen_maa_stemme_med_banken() {
    let mut svar = EKSEMPEL[..3].to_vec();
    svar.push(("saldo", "oppgi", &[("belop", "67000")]));
    let (vv, _) = kjor(grunnlag(2025, SELSKAP, BANK, None), &svar);
    let s = vv.neste.expect("spørsmålet stilles på nytt");
    assert_eq!(s.id, "saldo");
    let feil = s.feil.unwrap();
    assert!(feil.contains("67 000 kr") && feil.contains("stemmer ikke") && !feil.contains("67 413"), "{feil}");
    assert!(vv.regnskap_md.is_none());
}

#[test]
fn ubetalte_regninger_blir_kostnad_og_leverandoergjeld() {
    let mut svar = EKSEMPEL[..4].to_vec();
    svar.push(("ubetalte", "legg_til", &[("leverandoer", "Regnskapsfører AS"), ("fakturadato", "2025-12-15"), ("belop", "2500")]));
    svar.push(("ubetalte", "ferdig", &[]));
    svar.push(("utbytte", "ingen", &[]));
    let (vv, g) = kjor(grunnlag(2025, SELSKAP, BANK, None), &svar);
    let md = vv.regnskap_md.unwrap();
    assert!(md.contains("| Regnskapsfører AS | 2025-12-15 | 2 500 |"), "{md}");
    assert!(md.contains("| Andre driftskostnader | 2 625 | 100 |"));
    assert!(md.contains("| Leverandørgjeld | 2 500 | 0 |"));
    assert!(spor::sjekk(&md, Some(&g.selskap)).unwrap().avvik.is_empty());
}

#[test]
fn utbytte_for_aaret_maa_ha_dekning() {
    let mut svar = EKSEMPEL[..5].to_vec();
    svar.push(("utbytte", "belop", &[("belop", "20000")]));
    let (vv, _) = kjor(grunnlag(2025, SELSKAP, BANK, None), &svar);
    let s = vv.neste.expect("spørsmålet stilles på nytt");
    assert_eq!(s.id, "utbytte");
    // Fri egenkapital etter årets resultat er 17 350.
    assert!(s.feil.as_ref().unwrap().contains("17 350 kr"), "{:?}", s.feil);
    let mut svar = EKSEMPEL[..5].to_vec();
    svar.push(("utbytte", "belop", &[("belop", "17350")]));
    let (vv, g) = kjor(grunnlag(2025, SELSKAP, BANK, None), &svar);
    let md = vv.regnskap_md.unwrap();
    assert!(md.contains("| Avsatt utbytte | 17 350 | 0 |") && md.contains("| Annen egenkapital | 0 | 15 000 |"), "{md}");
    assert!(spor::sjekk(&md, Some(&g.selskap)).unwrap().avvik.is_empty());
}

#[test]
fn aar_to_bygger_paa_aar_en() {
    let (vv, _g) = kjor(grunnlag(2025, SELSKAP, BANK, None), EKSEMPEL);
    let aar1 = vv.regnskap_md.unwrap();
    let bank = "dato,beskrivelse,belop\n2026-01-15,Gebyr kontohold,-50\n2026-05-20,Skatteetaten skatt 2025,-63\n2026-12-31,Renter,12.50\n";
    // Fjoråret finnes, så verken fremført underskudd eller fjorårets tall spørres om.
    let (vv, g) = kjor(grunnlag(2026, SELSKAP, bank, Some(&aar1)), &[("saldo", "oppgi", &[("belop", "67312,50")]), ("ubetalte", "ingen", &[]), ("utbytte", "ingen", &[])]);
    let md = vv.regnskap_md.unwrap();
    assert!(vv.ferdige.iter().any(|f| f.id == id(&g, 2) && f.automatisk && f.utfall == "Betalbar skatt"));
    assert!(md.contains("| Bankinnskudd | 67 312,50 | 67 413 |"), "{md}");
    assert!(md.contains("| Betalbar skatt | 0 | 63 |"));
    assert!(md.contains("| **Årsresultat** | -37,50 | 12 350 |"));
    assert!(md.contains("| **Underskudd til fremføring neste år** | 38 |"));
    assert!(spor::sjekk(&md, Some(&g.selskap)).unwrap().avvik.is_empty());
}

#[test]
fn aar_to_flytter_tilknyttet_selskap_fra_andre_aksjer_i_et_fjoraar_uten_linjen() {
    let (vv, _g) = kjor(grunnlag(2025, SELSKAP, BANK, None), EKSEMPEL);
    let ny = vv.regnskap_md.unwrap();
    let rader = "| Investeringer i tilknyttet selskap | 50 000 | 50 000 |\n| Andre aksjer | 0 | 0 |";
    assert!(ny.contains(rader), "{ny}");
    // Et fjorår ført før linjen fantes: Fjordheim Teknologi AS (25 %) står under andre aksjer.
    let gammel = ny.replace(rader, "| Andre aksjer | 50 000 | 50 000 |");
    let bank = "dato,beskrivelse,belop\n2026-01-15,Gebyr kontohold,-50\n2026-05-20,Skatteetaten skatt 2025,-63\n2026-12-31,Renter,12.50\n";
    let svar: &[Svarsett] = &[("saldo", "oppgi", &[("belop", "67312,50")]), ("ubetalte", "ingen", &[]), ("utbytte", "ingen", &[])];
    let (vv, g) = kjor(grunnlag(2026, SELSKAP, bank, Some(&gammel)), svar);
    assert!(vv.merknader.iter().any(|m| m.contains("50 000 kr") && m.contains("§ 6-6") && m.contains("2025")), "{:?}", vv.merknader);
    let md = vv.regnskap_md.unwrap();
    // Sammenligningstallene er omarbeidet (rskl. § 6-6 første ledd), og summen er den samme.
    assert!(md.contains("| Investeringer i tilknyttet selskap | 50 000 | 50 000 |\n| Andre aksjer | 0 | 0 |"), "{md}");
    assert!(md.contains("| **Sum eiendeler** | 117 312,50 | 117 413 |"), "{md}");
    assert!(md.contains("§ 6-6"), "merknaden står i regnskapet");
    assert!(spor::sjekk(&md, Some(&g.selskap)).unwrap().avvik.is_empty());
    // Et fjorår med linjen flyttes ikke på nytt.
    let (vv, _) = kjor(grunnlag(2026, SELSKAP, bank, Some(&ny)), svar);
    assert!(!vv.merknader.iter().any(|m| m.contains("§ 6-6")), "{:?}", vv.merknader);
    let uten = vv.regnskap_md.unwrap();
    assert_eq!(tall(&uten), tall(&md));
    assert!(uten.contains("| Investeringer i tilknyttet selskap | 50 000 | 50 000 |"));
    // Ekorn gjetter ikke: er kostprisen i selskap.yaml høyere enn andre aksjer i fjoråret, stopper det.
    let feil = v::kjor(&grunnlag(2026, &SELSKAP.replace("kostpris: 50000", "kostpris: 60000"), bank, Some(&gammel))).unwrap_err();
    assert!(feil.contains("60 000") && feil.contains("50 000") && feil.contains("regnskapsfører"), "{feil}");
}

#[test]
fn skatt_under_100_kr_som_ikke_kreves_inn_gaar_ut_mot_skattekostnaden() {
    let (vv, _g) = kjor(grunnlag(2025, SELSKAP, BANK, None), EKSEMPEL);
    // Året gir 63 kr i skatt: en merknad sier at Skatteetaten ikke krever inn under 100 kr.
    assert!(vv.merknader.iter().any(|m| m.contains("63 kr") && m.contains("under 100 kr") && m.contains("2026")), "{:?}", vv.merknader);
    let aar1 = vv.regnskap_md.unwrap();
    assert!(aar1.contains("skattebetalingsforskriften § 10-4-1"), "{aar1}");
    // 2026: skatten for 2025 er ikke betalt fra banken. Veiviseren spør hva skatteoppgjøret sa.
    let bank = "dato,beskrivelse,belop\n2026-01-15,Gebyr kontohold,-50\n2026-12-31,Renter,12.50\n";
    let g = grunnlag(2026, SELSKAP, bank, Some(&aar1));
    let vv = v::kjor(&g).unwrap();
    let s = vv.neste.clone().unwrap();
    assert_eq!(s.id, "skatteoppgjoer");
    assert!(s.tekst.contains("63 kr") && s.tekst.contains("2025"), "{}", s.tekst);
    assert!(s.hjelp.iter().any(|h| h.contains("§ 10-4-1")), "{:?}", s.hjelp);
    let valg: Vec<(&str, bool)> = s.valg.iter().map(|x| (x.id.as_str(), x.utenfor)).collect();
    assert_eq!(valg, [("betalt", false), ("under_100", false), ("annet", true)]);
    // «Betalt» uten betalingen i fila: fila fra banken rettes, og ingenting stopper.
    let (vb, _) = kjor(g.clone(), &[("skatteoppgjoer", "betalt", &[])]);
    assert!(vb.utenfor.is_none(), "{:?}", vb.utenfor);
    let igjen = vb.neste.unwrap();
    assert_eq!(igjen.id, "skatteoppgjoer");
    let feil = igjen.feil.unwrap();
    assert!(feil.contains("bankeksport.csv") && feil.contains("Noe annet") && feil.contains("Ingenting er lagret"), "{feil}");
    assert!(v::steg_forklaring(&vv).contains("skatteoppgjøret"), "{}", v::steg_forklaring(&vv));
    let (vv, g) = kjor(g, &[("skatteoppgjoer", "under_100", &[]), ("saldo", "oppgi", &[("belop", "67375,50")]), ("ubetalte", "ingen", &[]), ("utbytte", "ingen", &[])]);
    let md = vv.regnskap_md.unwrap_or_else(|| panic!("{:?} {:?}", vv.neste.map(|s| s.id), vv.utenfor));
    assert!(md.contains("| Avsatt skatt for 2025 som ikke kreves inn (skattebetalingsforskriften § 10-4-1) | -63 |"), "{md}");
    assert!(md.contains("| Beregnet skatt (22 %) | 0 |"), "{md}");
    assert!(md.contains("| Skattekostnad | -63 | 63 |"), "{md}");
    assert!(md.contains("| Betalbar skatt | 0 | 63 |"), "{md}");
    assert!(md.contains("| **Årsresultat** | 25,50 | 12 350 |"), "{md}");
    assert!(md.contains("| **Underskudd til fremføring neste år** | 38 |"), "skattepliktig inntekt endres ikke: {md}");
    let sjekk = spor::sjekk(&md, Some(&g.selskap)).unwrap();
    assert!(sjekk.avvik.is_empty(), "{:?}", sjekk.avvik);
    let krav = vv.bilag.iter().find(|b| b.id == "skatteoppgjoer").expect("skatteoppgjøret er bilaget");
    assert!(krav.paakrevd && krav.dokument.contains("Skatteoppgjøret for 2025"), "{krav:?}");
    assert!(vv.ferdige.iter().any(|f| f.id == "skatteoppgjoer" && f.utfall.contains("63 kr")));
    // Den negative skattekostnaden forklares.
    assert!(vv.merknader.iter().any(|m| m.contains("Skattekostnaden for 2026 er -63 kr") && m.contains("trekkes fra")), "{:?}", vv.merknader);
}

#[test]
fn skatt_som_ikke_er_betalt_og_er_100_kr_eller_mer_stopper_aaret() {
    let selskap = SELSKAP.replace("bankinnskudd: 45000", "bankinnskudd: 45150").replace("betalbar_skatt: 0 ", "betalbar_skatt: 150 ");
    let (vv, g) = kjor(grunnlag(2025, &selskap, BANK, None), &[EKSEMPEL[0], ("fjor", "tall", &[("andre_driftskostnader", "100"), ("skattekostnad", "150")]), EKSEMPEL[2]]);
    let s = vv.neste.clone().unwrap();
    assert_eq!(s.id, "skatteoppgjoer");
    // At de 150 kr ikke kreves inn, er ikke et svar her. Ble skatten fastsatt til under 100 kr,
    // har spørsmålet et eget svar for det.
    let valg: Vec<&str> = s.valg.iter().map(|x| x.id.as_str()).collect();
    assert_eq!(valg, ["betalt", "lavere", "annet"]);
    let (vv, _) = kjor(g.clone(), &[("skatteoppgjoer", "betalt", &[])]);
    assert!(vv.utenfor.is_none() && vv.neste.unwrap().feil.is_some(), "betalt rettes i fila fra banken");
    let (vv, _) = kjor(g.clone(), &[("skatteoppgjoer", "annet", &[])]);
    assert!(vv.regnskap_md.is_none());
    assert_eq!(vv.utenfor_svar.as_deref(), Some("skatteoppgjoer"));
    assert!(vv.utenfor.as_ref().unwrap().contains("regnskapsfører"), "{:?}", vv.utenfor);
}

#[test]
fn en_aapningsbalanse_som_ikke_gaar_opp_stopper_alt() {
    let selskap = SELSKAP.replace("laan_fra_aksjonaer: 50000", "laan_fra_aksjonaer: 40000");
    let feil = v::kjor(&grunnlag(2025, &selskap, BANK, None)).err().unwrap();
    assert!(feil.contains("Åpningsbalansen") && feil.contains("95 000 kr") && feil.contains("85 000 kr"), "{feil}");
}

#[test]
fn foerste_aar_for_et_nystiftet_selskap_spoer_ikke_om_fjoraaret() {
    let selskap = SELSKAP.replace("stiftelsesaar: 2022", "stiftelsesaar: 2025");
    let g = grunnlag(2025, &selskap, BANK, None);
    let vv = v::kjor(&g).unwrap();
    // Første spørsmål er innskuddet fra eier: lån eller egenkapital.
    assert_eq!(vv.neste.unwrap().id, id(&g, 3));
}

#[test]
fn kapitalforhoyelse_flagges() {
    let bank = BANK.replace("Innskudd fra eier", "Kapitalforhøyelse fra eier");
    let (vv, _g) = kjor(grunnlag(2025, SELSKAP, &bank, None), &EKSEMPEL[..2]);
    let s = vv.neste.unwrap();
    assert_eq!(s.id, id(&_g, 3));
    assert!(s.hjelp.iter().any(|h| h.contains("kapitalforhøyelse")), "{:?}", s.hjelp);
    let valg: Vec<(&str, bool)> = s.valg.iter().map(|x| (x.id.as_str(), x.utenfor)).collect();
    assert!(valg.contains(&("laan_inn", false)) && valg.contains(&("kapitalforhoyelse", true)), "{valg:?}");
}

#[test]
fn ukjent_innbetaling_spoer_hvem_pengene_kom_fra() {
    let bank = BANK.replace("Innskudd fra eier", "Overføring 1234.56.78901");
    let (vv, _) = kjor(grunnlag(2025, SELSKAP, &bank, None), &EKSEMPEL[..2]);
    let s = vv.neste.unwrap();
    let valg: Vec<&str> = s.valg.iter().map(|x| x.id.as_str()).collect();
    assert_eq!(valg, ["laan_inn", "banklaan_inn", "utbytte:0", "rente_inn", "salg", "aksjeinnskudd", "kapitalforhoyelse", "annet_inn"]);
    // Aksjeinnskudd kan bare velges når kapitalforhøyelsen står i selskap.yaml.
    assert!(s.valg[5].sperret.as_deref().is_some_and(|g| g.contains("kapitalendringer")), "{:?}", s.valg[5].sperret);
    assert!(s.valg[2].tekst.contains("Fjordheim Teknologi AS"));
    // Selskapet eier ingen aksjer i datterselskap, så bare andre aksjer kan selges.
    assert!(s.valg[3].sperret.is_none());
}

#[test]
fn renter_ut_er_ikke_entydige() {
    let bank = BANK.replace("2025-09-30,Gebyr betaling,-25", "2025-09-30,Renter,-25");
    let mut svar = EKSEMPEL[..3].to_vec();
    svar.push(("linje-5", "debetrente", &[]));
    svar.extend_from_slice(&[("saldo", "oppgi", &[("belop", "67413")]), ("ubetalte", "ingen", &[]), ("utbytte", "ingen", &[])]);
    let (vv, _) = kjor(grunnlag(2025, SELSKAP, &bank, None), &svar);
    let md = vv.regnskap_md.unwrap();
    assert!(md.contains("| Rentekostnader | 25 | 0 |") && md.contains("| 2025-09-30 | Renter | -25 | Rentekostnader |"), "{md}");
}

#[test]
fn stor_utbetaling_foeres_ikke_som_kostnad_uten_aa_spoerre() {
    let bank = BANK.replace("2025-09-30,Gebyr betaling,-25", "2025-09-30,Gebyr,-30000");
    let (vv, _g) = kjor(grunnlag(2025, SELSKAP, &bank, None), &EKSEMPEL[..3]);
    let s = vv.neste.unwrap();
    assert_eq!(s.id, id(&_g, 5));
    assert!(s.hjelp.iter().any(|h| h.contains("uvanlig stor")), "{:?}", s.hjelp);
}

#[test]
fn salg_av_eierpost_gir_gevinst() {
    let bank = BANK.replace("2025-09-30,Gebyr betaling,-25", "2025-09-30,Oppgjør salg aksjer Fjordheim,80000");
    let mut svar = EKSEMPEL[..3].to_vec();
    // Fjordheim Teknologi AS (25 %) står på linjen for tilknyttet selskap, ikke under andre aksjer.
    let mut feil = svar.clone();
    feil.push(("linje-5", "salg", &[("slag", "andre"), ("kostpris", "50000")]));
    let (vv, _) = kjor(grunnlag(2025, SELSKAP, &bank, None), &feil);
    let f = vv.neste.unwrap().feil.unwrap_or_default();
    assert!(f.contains("50 000") && f.contains("(0 kr)"), "{f}");
    svar.push(("linje-5", "salg", &[("slag", "tilknyttet"), ("kostpris", "50000")]));
    svar.extend_from_slice(&[("saldo", "oppgi", &[("belop", "147438")]), ("ubetalte", "ingen", &[]), ("utbytte", "ingen", &[])]);
    let (vv, g) = kjor(grunnlag(2025, SELSKAP, &bank, None), &svar);
    let md = vv.regnskap_md.unwrap();
    assert!(md.contains("| Gevinst ved realisasjon av aksjer | 30 000 | 0 |"), "{md}");
    assert!(md.contains("| Investeringer i tilknyttet selskap | 0 | 50 000 |"));
    assert!(md.contains("Salg av eierpost (tilknyttet selskap, kostpris 50000)"));
    assert!(vv.merknader.iter().any(|m| m.contains("selskap.yaml")), "{:?}", vv.merknader);
    assert!(spor::sjekk(&md, Some(&g.selskap)).unwrap().avvik.is_empty());
}

#[test]
fn et_svar_som_ikke_lenger_passer_bankeksporten_forkastes() {
    let (_, mut g) = kjor(grunnlag(2025, SELSKAP, BANK, None), EKSEMPEL);
    // Linje 4 får et annet beløp: svaret gjaldt en annen transaksjon.
    g.bank = v::les_bankeksport(&BANK.replace("-10000", "-9000"), 2025).unwrap();
    let vv = v::kjor(&g).unwrap();
    assert_eq!(vv.neste.unwrap().id, id(&g, 4));
    assert!(vv.merknader.iter().any(|m| m.contains("Utbytte til aksjonaer") && m.contains("ikke lenger står i bankeksporten")), "{:?}", vv.merknader);
}

#[test]
fn svarene_kan_lagres_og_leses() {
    let (_, g) = kjor(grunnlag(2025, SELSKAP, BANK, None), EKSEMPEL);
    let yaml = g.svar.til_yaml(2025);
    assert!(yaml.starts_with('#'), "fila skal forklare seg selv");
    let lest = Svarliste::fra_yaml(&yaml).unwrap();
    assert_eq!(lest, g.svar);
    let mut g2 = grunnlag(2025, SELSKAP, BANK, None);
    g2.svar = lest;
    assert_eq!(v::kjor(&g2).unwrap().regnskap_md, v::kjor(&g).unwrap().regnskap_md);
    // Angre fjerner svaret, og spørsmålet kommer igjen.
    g2.svar.angre(&id(&g, 4));
    assert_eq!(v::kjor(&g2).unwrap().neste.unwrap().id, id(&g, 4));
}

#[test]
fn bankeksporten_leses_strengt() {
    let les = |csv: &str| v::les_bankeksport(csv, 2025);
    assert_eq!(les(BANK).unwrap().len(), 7);
    // Semikolon, norsk dato, desimalkomma, anførselstegn, BOM og folio_id.
    let l = les("\u{feff}Dato;Beskrivelse;Beløp;folio_id\n15.01.2025;\"Gebyr; kontohold\";-1 234,50;abc\n").unwrap();
    assert_eq!((l[0].dato.as_str(), l[0].beskrivelse.as_str(), l[0].belop), ("2025-01-15", "Gebyr; kontohold", -123450));
    for (csv, del) in [
        ("dato,noe,belop\n", "beskrivelse"),
        ("dato,beskrivelse,belop\n2024-12-31,Gebyr,-50\n", "utenfor 2025"),
        ("dato,beskrivelse,belop\n2025-02-30,Gebyr,-50\n", "dato"),
        ("dato,beskrivelse,belop\n2025-02-03,Gebyr,femti\n", "beløp"),
        ("dato,beskrivelse,belop\n2025-02-03,Gebyr,0\n", "0"),
        ("dato,beskrivelse,belop\n2025-02-03,Gebyr\n", "linje 2"),
        ("", "tom"),
    ] {
        let feil = les(csv).err().unwrap_or_else(|| panic!("skulle feilet: {csv}"));
        assert!(feil.contains(del), "{csv:?}: {feil}");
    }
    // Tabellskilletegn i beskrivelsen skal ikke kunne ødelegge regnskap.md.
    assert!(les("dato,beskrivelse,belop\n2025-02-03,a|b\nc,-5\n").is_err());
    assert_eq!(les("dato,beskrivelse,belop\n2025-02-03,a|b,-5\n").unwrap()[0].beskrivelse, "a/b");
}

// --- Tilfeldige år -------------------------------------------------------------------

/// Liten, fast tilfeldighetsgenerator: samme tilfeller hver gang.
struct Terning(u64);

impl Terning {
    fn kast(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 33) as usize) % n
    }
}

const TEKSTER_INN: [&str; 9] = ["Innskudd fra eier", "Utbytte fra Fjordheim Teknologi AS", "Utbytte", "Renter", "Kreditrenter", "Overføring", "Kapitalforhøyelse", "Oppgjør salg aksjer", "Tilgode skatt Skatteetaten"];
const TEKSTER_UT: [&str; 12] = ["Gebyr kontohold", "Gebyr", "Utbytte til aksjonaer", "Til eier", "Renter", "Debetrenter", "Skatteetaten", "Regnskapsfører AS faktura", "Kjøp aksjer Nytt AS", "Overføring", "Nedbetaling lån eier", "Kari Nordmann"];
const BELOP: [&str; 12] = ["1", "0.01", "25", "50", "99.99", "1000", "2500.50", "10000", "15000", "25000", "25000.01", "400000"];

fn tilfeldig_bank(t: &mut Terning, aar: i32) -> String {
    let mut csv = String::from("dato,beskrivelse,belop\n");
    for _ in 0..t.kast(10) {
        let inn = t.kast(3) == 0;
        let tekst = if inn { TEKSTER_INN[t.kast(TEKSTER_INN.len())] } else { TEKSTER_UT[t.kast(TEKSTER_UT.len())] };
        csv += &format!("{aar}-{:02}-{:02},{tekst},{}{}\n", 1 + t.kast(12), 1 + t.kast(28), if inn { "" } else { "-" }, BELOP[t.kast(BELOP.len())]);
    }
    csv
}

/// Svarer tilfeldig på hvert spørsmål til veiviseren er ferdig, stoppet eller gir opp.
/// Egenskapene: den krasjer aldri, et sperret valg tilbys aldri som gyldig svar, den blir
/// alltid ferdig på et endelig antall steg, og et regnskap den skriver går gjennom
/// kontrollen uten avvik og kan brukes som åpning for neste år.
#[test]
fn tilfeldige_aar_gir_alltid_et_kontrollert_regnskap_eller_et_tydelig_stopp() {
    // EKORN_FROE=<tall> prøver et annet frø enn det faste. Kjøres testen alene, trenger den
    // EKORN_SPRAK=nb: den leser åpningssaldoen ut av den norske feilmeldingen.
    let mut t = Terning(std::env::var("EKORN_FROE").ok().and_then(|f| f.parse().ok()).unwrap_or(42));
    let (mut ferdige, mut stoppet, mut spoersmaal, mut toaar) = (0, 0, 0, 0);
    for runde in 0..2000 {
        let mut fjor: Option<String> = None;
        'aar: for aar in [2025, 2026] {
            let mut g = grunnlag(aar, SELSKAP, &tilfeldig_bank(&mut t, aar), fjor.as_deref());
            for steg in 0.. {
                assert!(steg < 200, "runde {runde}: veiviseren blir aldri ferdig");
                let vv = v::kjor(&g).unwrap_or_else(|e| panic!("runde {runde}, {aar}: {e}\n{:?}", g.bank));
                if vv.utenfor.is_some() {
                    assert!(vv.regnskap_md.is_none() && vv.neste.is_none());
                    stoppet += 1;
                    break 'aar;
                }
                if let Some(md) = vv.regnskap_md {
                    let sjekk = spor::sjekk(&md, Some(&g.selskap)).unwrap();
                    assert!(sjekk.avvik.is_empty(), "runde {runde}, {aar}: {:?}\n{md}", sjekk.avvik);
                    // Et år som ender med kontoen i minus skal ha stoppet, ikke blitt ført.
                    assert!(tall(&md).iter().any(|(k, v)| *k == "bankinnskudd" && *v >= 0), "runde {runde}, {aar}: negativt bankinnskudd\n{md}");
                    // Alle banklinjene er med i transaksjonsloggen, med samme sum.
                    let sum_bank: i64 = g.bank.iter().map(|l| l.belop).sum();
                    let sum_logg: i64 = sjekk.spor.iter().filter_map(|p| Some((p, p.hendelse.belop()?))).map(|(p, b)| b * if matches!(p.hendelse.navn(), "innskudd_eier" | "utbytte_mottatt" | "fordring_innbetalt" | "renteinntekt" | "salg" | "salg_delvis_betalt" | "salgssum_innbetalt" | "kapitalforhoyelse" | "banklaan_opptatt" | "laan_fra_selskap" | "utlaan_nedbetalt" | "renter_utlaan") { 1 } else { -1 }).sum();
                    // Skatt som ikke kreves inn eller ble fastsatt annerledes enn avsatt, utbytte til gode, et salg der ingenting er betalt, aksjer som skrives ned eller føres tilbake, rentene på et lån i banken, utsatt skattefordel og årsavslutningen er ikke banklinjer.
                    assert!(sjekk.spor.iter().all(|p| p.hendelse.belop().is_some() || matches!(p.hendelse.navn(), "aarsslutt" | "skatt_ikke_krevd" | "skatt_fastsatt_lavere" | "skatt_fastsatt_mot_til_gode" | "utbytte_vedtatt_ubetalt" | "utbytte_til_gode" | "salg_paa_kreditt" | "nedskrivning_eierpost" | "reversering_eierpost" | "renter_banklaan" | "renter_paaloept" | "utsatt_skattefordel")), "runde {runde}, {aar}: {:?}", sjekk.spor.iter().filter(|p| p.hendelse.belop().is_none()).map(|p| p.hendelse.navn()).collect::<Vec<_>>());
                    assert_eq!(sum_bank, sum_logg, "runde {runde}, {aar}: bankeksporten og transaksjonsloggen har ulik sum");
                    ferdige += 1;
                    if aar == 2026 {
                        toaar += 1;
                    }
                    fjor = Some(md);
                    continue 'aar;
                }
                let s = vv.neste.expect("verken ferdig, stoppet eller spørsmål");
                spoersmaal += 1;
                assert!(!s.valg.is_empty() && !s.tekst.is_empty() && !s.tittel.is_empty(), "{s:?}");
                let aapne: Vec<&v::Valg> = s.valg.iter().filter(|x| x.sperret.is_none()).collect();
                assert!(!aapne.is_empty(), "runde {runde}: {} har bare sperrede valg, brukeren står fast", s.id);
                // Unngå oftest valgene utenfor modellen, så flest mulig år blir ferdige.
                let innenfor: Vec<&&v::Valg> = aapne.iter().filter(|x| !x.utenfor).collect();
                let valgt = if !innenfor.is_empty() && t.kast(12) != 0 { innenfor[t.kast(innenfor.len())] } else { aapne[t.kast(aapne.len())] };
                let felt: Vec<(String, String)> = valgt
                    .felt
                    .iter()
                    .map(|f| {
                        let verdi = match (&f.slag, f.id.as_str()) {
                            (v::Feltslag::Valg(a), _) => a[t.kast(a.len())].0.clone(),
                            (v::Feltslag::Dato, _) => ["2025-12-15", "15.12.2025", "i går", "2025-01-01", "01.01.2026"][t.kast(5)].to_string(),
                            (v::Feltslag::Tekst, _) => ["Regnskapsfører AS", "A | B", ""][t.kast(3)].to_string(),
                            // Riktig saldo annenhver gang, ellers en kantverdi.
                            (v::Feltslag::Belop, _) if s.id == "saldo" && t.kast(2) == 0 => {
                                // Meldingen røper ikke lenger svaret: regn det ut som en som leser årsoppgaven.
                                let aapning = s.feil.as_ref().and_then(|f| f.split("åpningssaldoen (").nth(1)).and_then(|r| r.split(" kr").next()).and_then(|r| r.replace([' ', '\u{a0}'], "").replace('−', "-").parse::<i64>().ok());
                                let sum: i64 = g.bank.iter().map(|l| l.belop).sum();
                                match aapning {
                                    Some(a) => { let ore = a * 100 + sum; format!("{}{},{:02}", if ore < 0 { "-" } else { "" }, ore.abs() / 100, ore.abs() % 100) }
                                    None => "0".into(),
                                }
                            }
                            (v::Feltslag::Belop, _) => ["0", "-5", "1", "0,5", "100", "5000", "50000", "abc", ""][t.kast(9)].to_string(),
                        };
                        (f.id.clone(), verdi)
                    })
                    .collect();
                let felt_ref: Vec<(&str, &str)> = felt.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
                let foer = g.svar.clone();
                g.svar.legg_til(Svar::ny(&s, &valgt.id, &felt_ref));
                // Som skallene: et svar som gir feil på samme spørsmål, lagres ikke.
                let etter = v::kjor(&g).unwrap_or_else(|e| panic!("runde {runde}, {aar}: {e}"));
                if etter.neste.as_ref().is_some_and(|n| n.id == s.id && n.feil.is_some()) {
                    if s.id == "saldo" && t.kast(3) == 0 {
                        // Gi opp som en bruker som ikke finner feilen.
                        break 'aar;
                    }
                    let behold_feil = s.id == "saldo";
                    if !behold_feil {
                        g.svar = foer;
                    }
                }
                // Svarlista tåler alltid en runde gjennom fila.
                assert_eq!(Svarliste::fra_yaml(&g.svar.til_yaml(aar)).unwrap(), g.svar);
            }
        }
    }
    eprintln!("tilfeldige år: {ferdige} ferdige ({toaar} i år to), {stoppet} stoppet utenfor modellen, {spoersmaal} spørsmål");
    // Runde 6 la til spørsmål (andre kontoer, vilkår for lånet) som kan stoppe året, så færre kommer til år to.
    // Spørsmålet om andre kontoer har siden fått et valg til som stopper (konto hos megler uten fila derfra).
    // Antallet som kommer til år to, flytter seg når rekkefølgen på spørsmålene endres: sju frø
    // ga fra 26 til 43. Gulvet skal bare vise at år to blir prøvd.
    assert!(ferdige >= 300 && toaar >= 20 && stoppet >= 100, "{ferdige} {toaar} {stoppet}");
}


// --- Funn fra brukertesting ----------------------------------------------------------

#[test]
fn bankens_egne_kolonnenavn_leses() {
    let l = v::les_bankeksport("Bokført;Forklaring;Ut;Inn\n15.01.2025;Kontohold;50,00;\n31.03.2025;Utbytte;;12 500,00\n", 2025).unwrap();
    assert_eq!((l[0].belop, l[1].belop), (-5000, 1_250_000));
    assert_eq!(l[0].beskrivelse, "Kontohold");
    let l = v::les_bankeksport("Dato,Tekst,Beløp\n2025-01-15,Gebyr,-50\n", 2025).unwrap();
    assert_eq!(l[0].belop, -5000);
    // Ut-kolonnen kan ha minus foran, og en linje med både inn og ut er en feil.
    let l = v::les_bankeksport("Dato;Tekst;Ut av konto;Inn på konto\n15.01.2025;Gebyr;-50,00;\n", 2025).unwrap();
    assert_eq!(l[0].belop, -5000);
    assert!(v::les_bankeksport("Dato;Tekst;Ut;Inn\n15.01.2025;Gebyr;50;60\n", 2025).unwrap_err().contains("både"));
    // Feilmeldingen sier hvilke kolonner som ble funnet.
    let e = v::les_bankeksport("Kol1;Kol2\n1;2\n", 2025).unwrap_err();
    assert!(e.contains("kol1") && e.contains("dato"), "{e}");
}

#[test]
fn en_konto_i_minus_ved_aarets_slutt_stopper() {
    let g = grunnlag(2025, SELSKAP, "dato,beskrivelse,belop\n2025-02-01,Gebyr kontohold,-20000\n2025-03-01,Faktura advokat,-24000\n2025-04-01,Gebyr,-2000\n", None);
    let (vv, _) = kjor(g, &[("fremfoert", "ingen", &[]), ("fjor", "ingen", &[]), ("linje-2", "kostnad", &[])]);
    let grunn = vv.utenfor.expect("skal stoppe");
    assert!(grunn.contains("-1 000 kr") && grunn.contains("kassekreditt"), "{grunn}");
    assert!(vv.neste.is_none() && vv.regnskap_md.is_none());
    assert!(vv.utenfor_svar.is_none(), "det er ikke et svar å angre");
}

#[test]
fn utbytte_vedtatt_i_aaret_trenger_datoen_for_vedtaket() {
    let g = grunnlag(2025, SELSKAP, BANK, None);
    let (vv, g) = kjor(g, &[("fremfoert", "ingen", &[]), ("fjor", "ingen", &[])]);
    let s = vv.neste.unwrap();
    let vedtatt = s.valg.iter().find(|x| x.id == "vedtatt").unwrap();
    assert_eq!(vedtatt.felt[0].id, "vedtaksdato");
    assert!(!vedtatt.forklaring.contains("i ettertid"), "{}", vedtatt.forklaring);
    for (dato, feil) in [("", "Oppgi datoen"), ("2025-06-16", "etter utbetalingen"), ("snart", "Oppgi datoen")] {
        let mut g = g.clone();
        g.svar.legg_til(Svar::ny(&s, "vedtatt", &[("vedtaksdato", dato)]));
        let f = v::kjor(&g).unwrap().neste.unwrap().feil.unwrap_or_default();
        assert!(f.contains(feil), "{dato}: {f}");
    }
    let mut g = g;
    g.svar.legg_til(Svar::ny(&s, "vedtatt", &[("vedtaksdato", "01.06.2025"), ("slag", "ordinaert"), ("fjor_godkjent", "01.06.2025")]));
    let vv = v::kjor(&g).unwrap();
    let f = vv.ferdige.iter().find(|f| f.id == id(&g, 4)).unwrap();
    assert!(f.utfall.contains("vedtak datert 01.06.2025"), "{}", f.utfall);
}

#[test]
fn utbytte_for_aaret_er_sperret_uten_fri_egenkapital() {
    let selskap = SELSKAP.replace("annen_egenkapital: 15000 ", "annen_egenkapital: -20000 ").replace("laan_fra_aksjonaer: 50000 ", "laan_fra_aksjonaer: 85000 ");
    let g = grunnlag(2025, &selskap, "dato,beskrivelse,belop\n2025-01-15,Gebyr kontohold,-50\n", None);
    let (vv, _) = kjor(g, &[("fremfoert", "ingen", &[]), ("fjor", "ingen", &[]), ("saldo", "oppgi", &[("belop", "44950")]), ("ubetalte", "ingen", &[])]);
    let s = vv.neste.unwrap();
    assert_eq!(s.id, "utbytte");
    let ja = s.valg.iter().find(|x| x.id == "belop").unwrap();
    assert!(ja.sperret.as_ref().unwrap().contains("-20 050 kr"), "{:?}", ja.sperret);
}

#[test]
fn et_svar_som_strider_mot_teksten_i_banken_flagges() {
    let bank = "dato,beskrivelse,belop\n2025-10-03,Innbetaling emisjon kapitalforhøyelse,40000\n";
    let (vv, _g) = kjor(grunnlag(2025, SELSKAP, bank, None), &[("fremfoert", "ingen", &[]), ("fjor", "ingen", &[]), ("linje-1", "laan_inn", &[])]);
    let f = vv.ferdige.iter().find(|f| f.id == id(&_g, 1)).unwrap();
    assert!(f.flagg.as_ref().unwrap().contains("kapitalforhøyelse"), "{:?}", f.flagg);
    // Et svar som følger teksten flagges ikke.
    // (Utbyttet i eksempelåret flagges for åpningsbalansen, ikke for teksten.)
    let (vv, _g) = kjor(grunnlag(2025, SELSKAP, BANK, None), EKSEMPEL);
    assert!(vv.ferdige.iter().filter(|f| f.id != id(&_g, 4)).all(|f| f.flagg.is_none()));
}

#[test]
fn et_stopp_utenfor_modellen_sier_hva_som_skjer_videre() {
    let bank = "dato,beskrivelse,belop\n2025-10-03,Innbetaling emisjon kapitalforhøyelse,40000\n";
    let (vv, _g) = kjor(grunnlag(2025, SELSKAP, bank, None), &[("fremfoert", "ingen", &[]), ("fjor", "ingen", &[]), ("linje-1", "kapitalforhoyelse", &[])]);
    let grunn = vv.utenfor.unwrap();
    assert!(grunn.contains("Svarene dine er lagret") && grunn.contains("regnskapsfører") && grunn.contains("ekorn gjennomgang 2025"), "{grunn}");
    assert_eq!(vv.utenfor_svar.as_deref(), Some(id(&_g, 1).as_str()));
}

#[test]
fn en_eierpost_kjoept_i_aaret_er_ikke_med_i_aapningsbalansen() {
    let selskap = format!("{SELSKAP}  - selskap: \"Nordlys Invest AS\"\n    org_nummer: \"999999999\"\n    eierandel_prosent: 5\n    kostpris: 15000\n    kjopt_aar: 2025\n");
    let bank = "dato,beskrivelse,belop\n2025-06-17,Kjøp aksjer Nordlys Invest AS,-15000\n";
    let g = grunnlag(2025, &selskap, bank, None);
    let (vv, _) = kjor(g, &[("fremfoert", "ingen", &[]), ("fjor", "ingen", &[]), ("linje-1", "kjop", &[("slag", "andre")]), ("saldo", "oppgi", &[("belop", "30000")]), ("ubetalte", "ingen", &[]), ("utbytte", "ingen", &[])]);
    let md = vv.regnskap_md.expect("ferdig");
    assert!(tall(&md).contains(&("andre_aksjer", 1_500_000)) && tall(&md).contains(&("investeringer_i_tilknyttet_selskap", 5_000_000)), "{md}");
    // Uten eierposten i selskap.yaml sier veiviseren nøyaktig hva som skal inn.
    let (vv, _) = kjor(grunnlag(2025, SELSKAP, bank, None), &[("fremfoert", "ingen", &[]), ("fjor", "ingen", &[]), ("linje-1", "kjop", &[("slag", "andre")]), ("saldo", "oppgi", &[("belop", "30000")]), ("ubetalte", "ingen", &[]), ("utbytte", "ingen", &[])]);
    assert!(vv.merknader.iter().any(|m| m.contains("kjopt_aar: 2025") && m.contains("kostpris: 15000")), "{:?}", vv.merknader);
}

#[test]
fn kjoep_av_tilknyttet_selskap_faar_egen_linje() {
    let selskap = format!("{SELSKAP}  - selskap: \"Nordlys Invest AS\"\n    org_nummer: \"999999999\"\n    eierandel_prosent: 30\n    kostpris: 15000\n    kjopt_aar: 2025\n");
    let bank = "dato,beskrivelse,belop\n2025-06-17,Kjøp aksjer Nordlys Invest AS,-15000\n";
    let g = grunnlag(2025, &selskap, bank, None);
    let (vv, _) = kjor(g.clone(), &[("fremfoert", "ingen", &[]), ("fjor", "ingen", &[])]);
    let s = vv.neste.unwrap();
    let slag = s.valg.iter().find(|x| x.id == "kjop").unwrap().felt.iter().find(|f| f.id == "slag").unwrap().clone();
    let v::Feltslag::Valg(valg) = slag.slag else { panic!("{slag:?}") };
    assert_eq!(valg.iter().map(|(id, _)| id.as_str()).collect::<Vec<_>>(), ["datter", "tilknyttet", "andre"]);
    // Et svar som ikke stemmer med eierandelen i selskap.yaml, sier fra om begge deler.
    let (vv, _) = kjor(g.clone(), &[("fremfoert", "ingen", &[]), ("fjor", "ingen", &[]), ("linje-1", "kjop", &[("slag", "andre")])]);
    let f = vv.neste.unwrap().feil.unwrap_or_default();
    assert!(f.contains("andre aksjer") && f.contains("investeringer i tilknyttet selskap") && f.contains("Nordlys Invest AS") && f.contains("eierandel_prosent"), "{f}");
    let (vv, g) = kjor(g, &[("fremfoert", "ingen", &[]), ("fjor", "ingen", &[]), ("linje-1", "kjop", &[("slag", "tilknyttet")]), ("saldo", "oppgi", &[("belop", "30000")]), ("ubetalte", "ingen", &[]), ("utbytte", "ingen", &[])]);
    let md = vv.regnskap_md.expect("ferdig");
    assert!(md.contains("| Investeringer i tilknyttet selskap | 65 000 | 50 000 |"), "{md}");
    assert!(md.contains("Kjøp av eierpost (tilknyttet selskap)"), "{md}");
    assert!(md.contains("Nordlys Invest AS: eierandel 30 %, kostpris 15 000 kr, tilknyttet selskap (regnskapsloven § 1-4)."), "{md}");
    let s = spor::sjekk(&md, Some(&g.selskap)).unwrap();
    assert!(s.avvik.is_empty(), "{:?}", s.avvik);
    assert!(s.journal.iter().flat_map(|(_, b)| b).any(|(konto, belop)| *konto == 1330 && *belop == 1_500_000), "{:?}", s.journal);
}

#[test]
fn en_ubetalt_regning_med_feil_sier_hvilket_felt() {
    let g = grunnlag(2025, SELSKAP, BANK, None);
    let (vv, g) = kjor(g, &EKSEMPEL[..4]);
    let s = vv.neste.unwrap();
    for (felt, feil) in [([("leverandoer", "A"), ("fakturadato", "15/13/25"), ("belop", "100")], "Fakturadato"), ([("leverandoer", "A"), ("fakturadato", "15.12.2025"), ("belop", "null")], "Beløp"), ([("leverandoer", " "), ("fakturadato", "15.12.2025"), ("belop", "1")], "Leverandør")] {
        let mut g = g.clone();
        g.svar.legg_til(Svar::ny(&s, "legg_til", &felt));
        let f = v::kjor(&g).unwrap().neste.unwrap().feil.unwrap_or_default();
        assert!(f.contains(feil) && !f.contains("Angre"), "{f}");
    }
    // Vanlige skrivemåter godtas.
    let mut g = g;
    g.svar.legg_til(Svar::ny(&s, "legg_til", &[("leverandoer", "A"), ("fakturadato", "15/12/2025"), ("belop", "6.250,-")]));
    let vv = v::kjor(&g).unwrap();
    assert!(vv.neste.unwrap().feil.is_none());
}

#[test]
fn felt_kan_kontrolleres_ett_om_gangen() {
    let belop = v::Felt { id: "b".into(), ledetekst: "Beløp".into(), slag: v::Feltslag::Belop, valgfritt: false };
    let dato = v::Felt { id: "d".into(), ledetekst: "Fakturadato".into(), slag: v::Feltslag::Dato, valgfritt: false };
    assert!(v::kontroller_felt(&belop, "6 250,50 kr").is_ok());
    assert!(v::kontroller_felt(&belop, "hundre").unwrap_err().contains("1 250,50"));
    assert!(v::kontroller_felt(&belop, "").is_err());
    assert!(v::kontroller_felt(&v::Felt { valgfritt: true, ..belop.clone() }, "").is_ok());
    assert!(v::kontroller_felt(&dato, "15.12.2025").is_ok());
    assert!(v::kontroller_felt(&dato, "15/12/25").unwrap_err().contains("DD.MM.ÅÅÅÅ"));
}

#[test]
fn utbytte_fra_tilknyttet_selskap_forklarer_linjen() {
    let (vv, _g) = kjor(grunnlag(2025, SELSKAP, BANK, None), EKSEMPEL);
    let f = vv.ferdige.iter().find(|f| f.id == id(&_g, 2)).unwrap();
    assert!(f.grunn.contains("20 %") && f.grunn.contains("Utbytte fra datterselskap"), "{}", f.grunn);
    let mer = f.forklaring.as_deref().unwrap();
    assert!(mer.contains("20 %") && mer.contains("«Investeringer i tilknyttet selskap» i balansen"), "{mer}");
}

// --- Engelsk --------------------------------------------------------------------------

/// Navn på lover, skjemaer og etater som står på norsk også i engelsk tekst (som i tests/sprak.rs).
const NORSKE_NAVN: [&str; 14] = ["Skatteetaten", "Brønnøysund", "Altinn", "aksjonærregisteroppgave", "Årsregnskap", "årsregnskap", "Regnskapsregisteret", "Lovdata", "bokføringsloven", "regnskapsloven", "aksjeloven", "skatteloven", "fødselsnummer", "Folio"];

/// Fast tekst uten norske bokstaver: verdier som er fylt inn (bankens tekst, navn, det
/// eieren skrev) og det som står i anførselstegn, tas bort først.
fn uten_norsk(tekst: &str, verdier: &[&str], hvor: &str) {
    let mut rest = tekst.to_string();
    for v in verdier.iter().chain(NORSKE_NAVN.iter()) {
        if !v.is_empty() {
            rest = rest.replace(v, "");
        }
    }
    let rest: String = rest.split('"').step_by(2).collect::<Vec<_>>().join(" ");
    assert!(!rest.contains(['æ', 'ø', 'å', 'Æ', 'Ø', 'Å']), "{hvor}: norsk i engelsk tekst: {tekst}");
}

fn sjekk_engelsk(vv: &Veiviser, verdier: &[&str]) {
    if let Some(s) = &vv.neste {
        uten_norsk(&s.tittel, verdier, &s.id);
        uten_norsk(&s.tekst, verdier, &s.id);
        s.hjelp.iter().for_each(|h| uten_norsk(h, verdier, &s.id));
        s.feil.iter().for_each(|f| uten_norsk(f, verdier, &s.id));
        for x in &s.valg {
            uten_norsk(&x.tekst, verdier, &x.id);
            uten_norsk(&x.forklaring, verdier, &x.id);
            x.sperret.iter().for_each(|g| uten_norsk(g, verdier, &x.id));
            for f in &x.felt {
                uten_norsk(&f.ledetekst, verdier, &f.id);
                if let v::Feltslag::Valg(a) = &f.slag {
                    a.iter().for_each(|(_, t)| uten_norsk(t, verdier, &f.id));
                }
            }
        }
    }
    vv.utenfor.iter().for_each(|u| uten_norsk(u, verdier, "utenfor"));
    vv.merknader.iter().for_each(|m| uten_norsk(m, verdier, "merknad"));
    for f in &vv.ferdige {
        uten_norsk(&f.utfall, verdier, &f.id);
        uten_norsk(&f.grunn, verdier, &f.id);
        f.forklaring.iter().for_each(|x| uten_norsk(x, verdier, &f.id));
        f.flagg.iter().for_each(|x| uten_norsk(x, verdier, &f.id));
    }
    for b in &vv.bilag {
        uten_norsk(&b.dokument, verdier, &b.id);
        uten_norsk(&b.hvorfor, verdier, &b.id);
    }
    vv.noekkeltall.iter().for_each(|(n, _)| uten_norsk(n, verdier, "nøkkeltall"));
}

/// Tilfeldige år kjørt på bokmål og engelsk med de samme svarene: veiviseren stiller de
/// samme spørsmålene med de samme valgene, den engelske teksten har ikke norsk utenom
/// verdiene som er fylt inn, og regnskap.md blir byte for byte det samme.
#[test]
fn tilfeldige_aar_paa_engelsk_gir_samme_regnskap_og_engelsk_tekst() {
    use ekorn_core::sprak::{self, Sprak};
    let mut verdier: Vec<&str> = TEKSTER_INN.iter().chain(TEKSTER_UT.iter()).copied().collect();
    verdier.extend(["Regnskapsfører AS", "A | B", "A / B", "Fjordheim Teknologi AS", "i går"]);
    let mut t = Terning(7);
    let (mut ferdige, mut stoppet, mut spoersmaal) = (0, 0, 0);
    for runde in 0..400 {
        let mut fjor: Option<String> = None;
        'aar: for aar in [2025, 2026] {
            let mut g = grunnlag(aar, SELSKAP, &tilfeldig_bank(&mut t, aar), fjor.as_deref());
            for steg in 0.. {
                assert!(steg < 200, "runde {runde}: veiviseren blir aldri ferdig");
                let nb = sprak::med(Sprak::Nb, || v::kjor(&g)).unwrap();
                let en = sprak::med(Sprak::En, || v::kjor(&g)).unwrap();
                sjekk_engelsk(&en, &verdier);
                assert_eq!(nb.regnskap_md, en.regnskap_md, "runde {runde}, {aar}: regnskap.md skal være lik på begge språk");
                assert_eq!(nb.utenfor.is_some(), en.utenfor.is_some());
                assert_eq!(nb.ferdige.len(), en.ferdige.len());
                assert_eq!(nb.bilag.iter().map(|b| (&b.id, &b.gjelder)).collect::<Vec<_>>(), en.bilag.iter().map(|b| (&b.id, &b.gjelder)).collect::<Vec<_>>(), "bilagene lagres under samme nøkkel på begge språk");
                assert_eq!(v::til_json(&nb, None)["tilstand"], v::til_json(&en, None)["tilstand"]);
                if nb.utenfor.is_some() {
                    stoppet += 1;
                    break 'aar;
                }
                if let Some(md) = nb.regnskap_md {
                    ferdige += 1;
                    fjor = Some(md);
                    continue 'aar;
                }
                let (s, s_en) = (nb.neste.unwrap(), en.neste.unwrap());
                spoersmaal += 1;
                assert_eq!((&s.id, &s.gjelder, &s.lov, s.feil.is_some()), (&s_en.id, &s_en.gjelder, &s_en.lov, s_en.feil.is_some()));
                let ids = |s: &v::Spoersmaal| s.valg.iter().map(|x| (x.id.clone(), x.sperret.is_some(), x.utenfor, x.felt.iter().map(|f| f.id.clone()).collect::<Vec<_>>())).collect::<Vec<_>>();
                assert_eq!(ids(&s), ids(&s_en), "{}", s.id);
                let aapne: Vec<&v::Valg> = s.valg.iter().filter(|x| x.sperret.is_none()).collect();
                let innenfor: Vec<&&v::Valg> = aapne.iter().filter(|x| !x.utenfor).collect();
                let valgt = if !innenfor.is_empty() && t.kast(12) != 0 { innenfor[t.kast(innenfor.len())] } else { aapne[t.kast(aapne.len())] };
                // Riktig saldo: åpningssaldoen (fra hjelpeteksten) pluss banklinjene.
                let aapning = s.hjelp.first().and_then(|h| h.split(" er ").nth(1)).and_then(|r| r.split(" kr").next()).and_then(|r| r.replace([' ', '\u{a0}'], "").replace('−', "-").parse::<i64>().ok());
                let felt: Vec<(String, String)> = valgt
                    .felt
                    .iter()
                    .map(|f| {
                        let verdi = match &f.slag {
                            v::Feltslag::Valg(a) => a[t.kast(a.len())].0.clone(),
                            v::Feltslag::Dato => ["2025-12-15", "15.12.2025", "i går", "01.01.2026"][t.kast(4)].to_string(),
                            v::Feltslag::Tekst => ["Regnskapsfører AS", "A | B", ""][t.kast(3)].to_string(),
                            v::Feltslag::Belop if s.id == "saldo" && t.kast(4) != 0 => {
                                let ore = aapning.unwrap_or(0) * 100 + g.bank.iter().map(|l| l.belop).sum::<i64>();
                                format!("{}{},{:02}", if ore < 0 { "-" } else { "" }, ore.abs() / 100, ore.abs() % 100)
                            }
                            v::Feltslag::Belop => ["0", "-5", "1", "100", "5000", "abc", ""][t.kast(7)].to_string(),
                        };
                        (f.id.clone(), verdi)
                    })
                    .collect();
                let felt_ref: Vec<(&str, &str)> = felt.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
                let foer = g.svar.clone();
                g.svar.legg_til(Svar::ny(&s, &valgt.id, &felt_ref));
                let etter = v::kjor(&g).unwrap();
                if etter.neste.as_ref().is_some_and(|n| n.id == s.id && n.feil.is_some()) {
                    // Feilmeldingen på engelsk sjekkes før svaret tas tilbake.
                    sjekk_engelsk(&sprak::med(Sprak::En, || v::kjor(&g)).unwrap(), &verdier);
                    if s.id == "saldo" && t.kast(3) == 0 {
                        break 'aar;
                    }
                    g.svar = foer;
                }
            }
        }
    }
    eprintln!("engelsk: {ferdige} ferdige, {stoppet} stoppet, {spoersmaal} spørsmål");
    assert!(ferdige >= 100 && stoppet >= 20, "{ferdige} {stoppet}");
}

#[test]
fn spoersmaalene_kommer_paa_engelsk() {
    use ekorn_core::sprak::{self, Sprak};
    let g = grunnlag(2025, SELSKAP, BANK, None);
    let vv = sprak::med(Sprak::En, || v::kjor(&g)).unwrap();
    let s = vv.neste.unwrap();
    assert_eq!(s.id, "fremfoert");
    assert_eq!(s.tittel, "Losses from earlier years");
    assert!(s.tekst.contains("tax loss carried forward") && s.tekst.contains("2025"), "{}", s.tekst);
    // Samme svar på begge språk, og svarlista er den samme fila.
    let (nb, g) = kjor(g, &EKSEMPEL[..2]);
    let en = sprak::med(Sprak::En, || v::kjor(&g)).unwrap();
    let (s_nb, s_en) = (nb.neste.unwrap(), en.neste.unwrap());
    assert_eq!(s_nb.id, s_en.id);
    assert!(s_en.tekst.starts_with("On 15.06.2025, 10 000 kr went out of the account"), "{}", s_en.tekst);
    assert!(s_en.valg.iter().any(|x| x.id == "nedbetaling" && x.tekst == "Repayment of the loan the company owes you"));
    // Feltkontrollen svarer på engelsk.
    let dato = v::Felt { id: "d".into(), ledetekst: "Invoice date".into(), slag: v::Feltslag::Dato, valgfritt: false };
    let feil = sprak::med(Sprak::En, || v::kontroller_felt(&dato, "15/12/25")).unwrap_err();
    assert!(feil.contains("not a date") && feil.contains("DD.MM.YYYY"), "{feil}");
    // Feil i bankeksporten også.
    let feil = sprak::med(Sprak::En, || v::les_bankeksport("dato,beskrivelse,belop\n2025-02-03,Gebyr,0\n", 2025)).unwrap_err();
    assert_eq!(feil, "Bank export, line 2: the amount is 0. Remove the line if it is not a transaction.");
}

#[test]
fn kontoutskrift_paa_engelsk() {
    use ekorn_core::sprak::{self, Sprak};
    let xml = "<Document><BkToCstmrStmt><Stmt><Acct><Id><IBAN>NO0</IBAN></Id></Acct><Ntry><Amt Ccy=\"EUR\">10.00</Amt><CdtDbtInd>CRDT</CdtDbtInd><Sts>BOOK</Sts><BookgDt><Dt>2025-02-01</Dt></BookgDt></Ntry></Stmt></BkToCstmrStmt></Document>";
    let feil = sprak::med(Sprak::En, || v::camt053_til_csv(xml, 2025)).unwrap_err();
    assert_eq!(feil, "Entry 1 (2025-02-01) is in EUR. Ekorn only keeps the books for accounts in Norwegian kroner: a foreign currency account is outside what Ekorn can do.");
    let xml = xml.replace("EUR", "NOK").replace("<Dt>2025-02-01", "<Dt>2024-12-31").replace("</Ntry>", "</Ntry><Ntry><Amt Ccy=\"NOK\">5.00</Amt><CdtDbtInd>DBIT</CdtDbtInd><Sts>PDNG</Sts><BookgDt><Dt>2025-03-01</Dt></BookgDt></Ntry><Ntry><Amt Ccy=\"NOK\">5.00</Amt><CdtDbtInd>DBIT</CdtDbtInd><Sts>BOOK</Sts><BookgDt><Dt>2025-03-01</Dt></BookgDt></Ntry>");
    let (csv, merknader) = sprak::med(Sprak::En, || v::camt053_til_csv(&xml, 2025)).unwrap();
    assert!(merknader.iter().any(|m| m == "1 entry is dated outside 2025, and is left out."), "{merknader:?}");
    assert!(merknader.iter().any(|m| m.starts_with("1 entry in the statement is not yet booked")), "{merknader:?}");
    // Det som skrives i bankeksport.csv er bokmål uansett språk.
    assert!(csv.contains("Uten tekst fra banken"), "{csv}");
}

#[test]
fn datoer_med_maanedsnavn_paa_norsk_og_engelsk() {
    assert_eq!(v::iso_dato("15. juni 2025").as_deref(), Some("2025-06-15"));
    assert_eq!(v::iso_dato("15 June 2025").as_deref(), Some("2025-06-15"));
    assert_eq!(v::iso_dato("1 mars 2025").as_deref(), Some("2025-03-01"));
    assert_eq!(v::iso_dato("1 March 2025").as_deref(), Some("2025-03-01"));
    assert_eq!(v::iso_dato("3 mai 2025"), v::iso_dato("3 May 2025"));
    assert_eq!(v::iso_dato("i går"), None);
    assert_eq!(v::iso_dato("15 Juno 2025"), None);
}

// --- Runde 6: det regnskapsføreren fant ------------------------------------------------

/// Eksempelåret fram til utbetalingen til eier, uten å svare på noe selv.
fn til_utbetalingen() -> (Veiviser, Grunnlag) {
    kjor_med(grunnlag(2025, SELSKAP, BANK, None), &[EKSEMPEL[0], EKSEMPEL[1], ("fremfoert_kontroll", "stemmer", &[]), ("linje-3", "laan_inn", &[])], false)
}

#[test]
fn utbytte_vedtatt_i_aaret_spoer_om_ordinaert_eller_tillegg_og_naar_fjoraaret_ble_godkjent() {
    let (vv, g) = til_utbetalingen();
    let s = vv.neste.unwrap();
    let vedtatt = s.valg.iter().find(|x| x.id == "vedtatt").unwrap();
    let felt: Vec<&str> = vedtatt.felt.iter().map(|f| f.id.as_str()).collect();
    assert_eq!(felt, ["vedtaksdato", "slag", "fjor_godkjent"]);
    assert!(s.lov.contains(&"asl 5-5".to_string()), "{:?}", s.lov);
    let svar = |felt: &[(&str, &str)]| {
        let mut g = g.clone();
        g.svar.legg_til(Svar::ny(&s, "vedtatt", felt));
        v::kjor(&g).unwrap()
    };
    // Et ordinært utbytte vedtas på generalforsamlingen som godkjenner årsregnskapet (asl § 5-5).
    let f = svar(&[("vedtaksdato", "2025-06-01"), ("slag", "ordinaert"), ("fjor_godkjent", "2025-05-20")]).neste.unwrap().feil.unwrap();
    assert!(f.contains("§ 5-5") && f.contains("tilleggsutbytte"), "{f}");
    // Et tilleggsutbytte bygger på et årsregnskap som allerede er godkjent.
    let f = svar(&[("vedtaksdato", "2025-06-01"), ("slag", "tillegg"), ("fjor_godkjent", "2025-06-10")]).neste.unwrap().feil.unwrap();
    assert!(f.contains("§ 8-1") && f.contains("regnskapsfører"), "{f}");
    let f = svar(&[("vedtaksdato", "2025-06-01"), ("slag", "tillegg"), ("fjor_godkjent", "2024-12-20")]).neste.unwrap().feil.unwrap();
    assert!(f.contains("i 2025"), "{f}");
    // Ordinært utbytte uten avsetning i fjor: ført, men flagget, for åpningsbalansen kan være feil.
    let vv = svar(&[("vedtaksdato", "2025-06-01"), ("slag", "ordinaert"), ("fjor_godkjent", "2025-06-01")]);
    let ferdig = vv.ferdige.iter().find(|f| f.id == id(&g, 4)).unwrap();
    assert!(ferdig.utfall.contains("ordinært utbytte for 2024"), "{}", ferdig.utfall);
    assert!(ferdig.flagg.as_ref().unwrap().contains("avsatt_utbytte"), "{:?}", ferdig.flagg);
    let vv = svar(&[("vedtaksdato", "2025-06-01"), ("slag", "tillegg"), ("fjor_godkjent", "2025-05-20")]);
    assert!(vv.ferdige.iter().find(|f| f.id == id(&g, 4)).unwrap().flagg.is_none());
}

#[test]
fn transaksjonsloggen_sier_hva_slags_utbytte_det_var() {
    let (vv, _) = kjor(grunnlag(2025, SELSKAP, BANK, None), EKSEMPEL);
    let md = vv.regnskap_md.unwrap();
    assert!(md.contains("| 2025-06-15 | Utbytte til aksjonaer | -10 000 | Utbytte vedtatt i året (ordinært utbytte for 2024) |"), "{md}");
}

#[test]
fn et_eldre_svar_uten_slag_brukes_men_flagges() {
    let (vv, mut g) = til_utbetalingen();
    let s = vv.neste.unwrap();
    g.svar.legg_til(Svar::ny(&s, "vedtatt", &[("vedtaksdato", "2025-06-01")]));
    let vv = v::kjor(&g).unwrap();
    let f = vv.ferdige.iter().find(|f| f.id == id(&g, 4)).unwrap();
    assert!(f.flagg.as_ref().unwrap().contains("Protokollen sier derfor bare når det ble vedtatt"), "{:?}", f.flagg);
}

#[test]
fn innskudd_fra_eier_spoer_om_laan_eller_egenkapital() {
    let (vv, g) = kjor_med(grunnlag(2025, SELSKAP, BANK, None), &[EKSEMPEL[0], EKSEMPEL[1], ("fremfoert_kontroll", "stemmer", &[])], false);
    let s = vv.neste.unwrap();
    assert_eq!(s.id, id(&g, 3));
    let valg: Vec<&str> = s.valg.iter().map(|x| x.id.as_str()).collect();
    assert!(valg.contains(&"laan_inn") && valg.contains(&"kapitalforhoyelse"), "{valg:?}");
    assert!(s.valg.iter().find(|x| x.id == "kapitalforhoyelse").unwrap().utenfor);
    assert!(s.hjelp.iter().any(|h| h.contains("lån") && h.contains("egenkapital")), "{:?}", s.hjelp);
    // Står det lån i teksten, er det lån.
    let bank = BANK.replace("Innskudd fra eier", "Lån fra eier");
    let (vv, g) = kjor_med(grunnlag(2025, SELSKAP, &bank, None), &[EKSEMPEL[0], EKSEMPEL[1], ("fremfoert_kontroll", "stemmer", &[])], false);
    assert!(vv.ferdige.iter().any(|f| f.id == id(&g, 3) && f.automatisk));
}

#[test]
fn laaneavtalen_er_et_paakrevd_bilag() {
    let (vv, g) = kjor(grunnlag(2025, SELSKAP, BANK, None), EKSEMPEL);
    let k = vv.bilag.iter().find(|b| b.id == id(&g, 3)).unwrap();
    assert!(k.paakrevd && k.dokument.contains("Låneavtale") && k.hvorfor.contains("§ 10"), "{k:?}");
}

#[test]
fn vilkaarene_for_laanet_avgjoer_om_det_er_kortsiktig_gjeld() {
    let mut svar = EKSEMPEL[..3].to_vec();
    svar.extend_from_slice(&[("kontoer", "nei", &[]), ("laan", "kortsiktig", &[]), EKSEMPEL[3], EKSEMPEL[4], EKSEMPEL[5]]);
    let (vv, g) = kjor(grunnlag(2025, SELSKAP, BANK, None), &svar);
    let md = vv.regnskap_md.unwrap();
    assert!(md.contains("| Lån fra aksjonær (kortsiktig) | 70 000 | 50 000 |") && !md.contains("| Lån fra aksjonær | "), "{md}");
    let rader: Vec<&str> = md.lines().filter(|l| l.starts_with("| Avsatt utbytte |") || l.starts_with("| Lån fra aksjonær")).collect();
    assert!(rader[0].starts_with("| Avsatt utbytte"), "kortsiktig: etter avsatt utbytte {rader:?}");
    assert!(md.contains("Lånet er rentefritt, kan kreves tilbake når som helst"), "{md}");
    assert!(spor::sjekk(&md, Some(&g.selskap)).unwrap().avvik.is_empty());
    // Med rente: utenfor modellen.
    let mut svar = EKSEMPEL[..3].to_vec();
    svar.extend_from_slice(&[("kontoer", "nei", &[]), ("laan", "rente", &[])]);
    let (vv, _) = kjor(grunnlag(2025, SELSKAP, BANK, None), &svar);
    assert!(vv.utenfor.unwrap().contains("regnskapsfører"));
}

/// Det Ekorn ikke kan se i bankfila, og som ville gitt feil tall uten et ord: utenlandske
/// aksjer, kostnader ved kjøp og salg av aksjer, revisjon og resten av lista. Eieren spørres,
/// og «ja» stopper året.
#[test]
fn det_ekorn_ikke_foerer_spoerres_det_om_og_ja_stopper_aaret() {
    let mut svar = EKSEMPEL[..3].to_vec();
    svar.push(("utenfor_ekorn", "ja", &[]));
    let (vv, mut g) = kjor(grunnlag(2025, SELSKAP, BANK, None), &svar);
    let stopp = vv.utenfor.expect("ja stopper året");
    assert!(stopp.contains("regnskapsfører") && stopp.contains("ingenting er gått tapt"), "{stopp}");
    assert_eq!(vv.utenfor_svar.as_deref(), Some("utenfor_ekorn"));
    // Uten svaret er det dette spørsmålet som står for tur, med hele lista.
    g.svar.0.pop();
    let vv = v::kjor(&g).unwrap();
    let s = vv.neste.as_ref().expect("spørsmålet om det Ekorn ikke fører");
    assert_eq!(s.id, "utenfor_ekorn");
    let alt = format!("{} {}", s.tekst, s.hjelp.join(" "));
    for ord in ["utenlandsk", "megler", "konkurs", "revisor", "konsernbidrag", "§ 6-24", "§ 7-6"] {
        assert!(alt.contains(ord), "mangler «{ord}»: {alt}");
    }
}

#[test]
fn andre_bankkontoer_stopper_aaret_og_aarsoppgaven_er_bilaget() {
    let mut svar = EKSEMPEL[..3].to_vec();
    svar.push(("kontoer", "ja", &[]));
    let (vv, _) = kjor(grunnlag(2025, SELSKAP, BANK, None), &svar);
    assert!(vv.utenfor.unwrap().contains("regnskapsfører"));
    assert_eq!(vv.utenfor_svar.as_deref(), Some("kontoer"));
    let (vv, _) = kjor(grunnlag(2025, SELSKAP, BANK, None), EKSEMPEL);
    let k = vv.bilag.iter().find(|b| b.id == "saldo").unwrap();
    assert!(k.paakrevd && k.dokument.contains("Årsoppgaven fra banken for 2025") && k.hvorfor.contains("§ 11"), "{k:?}");
}

#[test]
fn fjoraarets_tall_skrevet_inn_for_haand_krever_regnskapet_og_skattemeldingen() {
    let (vv, _) = kjor(grunnlag(2025, SELSKAP, BANK, None), EKSEMPEL);
    let ider: Vec<&str> = vv.bilag.iter().filter(|b| b.paakrevd).map(|b| b.id.as_str()).collect();
    assert!(ider.contains(&"fjor-aarsregnskap") && ider.contains(&"fjor-skattemelding"), "{ider:?}");
}

#[test]
fn underskudd_i_fjor_og_ingen_fremfoering_spoerres_om() {
    let (vv, _) = kjor_med(grunnlag(2025, SELSKAP, BANK, None), &EKSEMPEL[..2], false);
    let s = vv.neste.unwrap();
    assert_eq!(s.id, "fremfoert_kontroll");
    assert!(s.tekst.contains("-100 kr"), "{}", s.tekst);
    // Svarer eieren med et underskudd, brukes det.
    let mut svar = EKSEMPEL[..2].to_vec();
    svar.push(("fremfoert_kontroll", "oppgi", &[("belop", "1250")]));
    svar.extend_from_slice(&EKSEMPEL[2..]);
    let (vv, _) = kjor(grunnlag(2025, SELSKAP, BANK, None), &svar);
    assert!(vv.regnskap_md.unwrap().contains("| Fremførbart underskudd 01.01 (fjorårets «Underskudd til fremføring neste år», eller fjorårets skattemelding) | 1 250 |"));
    // Uten underskudd i fjor stilles ikke spørsmålet.
    let (vv, _) = kjor_med(grunnlag(2025, SELSKAP, BANK, None), &[EKSEMPEL[0], ("fjor", "ingen", &[])], false);
    assert_ne!(vv.neste.unwrap().id, "fremfoert_kontroll");
}

#[test]
fn id_ene_foelger_linja_og_eldre_svar_virker() {
    let g = grunnlag(2025, SELSKAP, BANK, None);
    let ider = v::linje_ider(&g.bank);
    assert!(ider.iter().all(|i| i.starts_with("linje-") && i.len() == "linje-".len() + 8), "{ider:?}");
    // En ny linje først: de andre beholder id-en.
    let ny = BANK.replacen("\n", "\n2025-01-02,Gebyr nettbank,-10\n", 1);
    let ider2 = v::linje_ider(&v::les_bankeksport(&ny, 2025).unwrap());
    assert_eq!(&ider2[1..], &ider[..]);
    // To like linjer får hver sin id.
    let to = BANK.to_string() + "2025-12-01,Gebyr,-50\n2025-12-01,Gebyr,-50\n";
    let ider3 = v::linje_ider(&v::les_bankeksport(&to, 2025).unwrap());
    assert!(ider3[ider3.len() - 1].ends_with("-2") && ider3[ider3.len() - 1].starts_with(&ider3[ider3.len() - 2]), "{ider3:?}");
    // Svaret sier hvilken linje det gjelder med beløpet i kroner, slik banken skriver det.
    let (_, ferdig) = kjor(g, EKSEMPEL);
    let utbytte = ferdig.svar.0.iter().find(|s| s.id == ider[3]).unwrap();
    assert_eq!(utbytte.gjelder, "2025-06-15 -10000 Utbytte til aksjonaer");
    // Et svar lagret som «linje-4» (før id-ene ble avtrykk, med beløpet i øre) brukes for den samme linja.
    let mut gammel = ferdig.clone();
    for s in &mut gammel.svar.0 {
        if let Some(n) = ider.iter().position(|i| *i == s.id) {
            s.id = format!("linje-{}", n + 1);
            let l = &gammel.bank[n];
            s.gjelder = format!("{} {} {}", l.dato, l.belop, l.beskrivelse);
        }
    }
    assert!(gammel.svar.0.iter().any(|s| s.id == "linje-4" && s.gjelder == "2025-06-15 -1000000 Utbytte til aksjonaer"));
    assert_eq!(v::kjor(&gammel).unwrap().regnskap_md, v::kjor(&ferdig).unwrap().regnskap_md);
    // Og kan angres med begge id-ene.
    let mut a = gammel.svar.clone();
    assert_eq!(a.angre_i(&gammel.bank, "linje-4"), Some(ider[3].clone()));
    assert!(!a.0.iter().any(|s| s.id == "linje-4"));
}

#[test]
fn notene_staar_i_regnskapet_og_kan_limes_inn() {
    let (vv, _) = kjor(grunnlag(2025, SELSKAP, BANK, None), EKSEMPEL);
    let md = vv.regnskap_md.unwrap();
    for del in [
        "## Noter",
        "**Note 1 Regnskapsprinsipper**",
        "god regnskapsskikk for små foretak",
        "vurdert til kostpris",
        "Utsatt skatt og utsatt skattefordel er ikke regnskapsført.",
        "**Note 2 Ansatte og godtgjørelser**",
        "Selskapet har ikke hatt ansatte i 2025",
        "Selskapet skylder aksjonær 70 000 kr per 31.12.2025. Lånet er rentefritt, skal ikke betales tilbake innen ett år",
        "- Fjordheim Teknologi AS: eierandel 25 %, kostpris 50 000 kr, tilknyttet selskap (regnskapsloven § 1-4).",
        "Aksjekapitalen er 30 000 kr. Egenkapitalen var 45 000 kr ved inngangen til året. Årsresultatet er 12 350 kr",
    ] {
        assert!(md.contains(del), "mangler «{del}»:\n{md}");
    }
}

/// SAF-T-koden for lånet følger vilkårene: kortsiktig gjeld til personlige eiere er 2910
/// i Skatteetatens kodeliste (`skjema/saf-t/naeringsspesifikasjon.2025-2026.csv`),
/// langsiktig er 2250. Med et selskap blant eierne brukes «annen» gjeld (2290/2990), fordi
/// Ekorn ikke vet om eieren er i samme konsern.
#[test]
fn saft_koden_for_laanet_foelger_vilkaarene() {
    let konto = |xml: &str| {
        let i = xml.find("<AccountID>2250</AccountID>").expect("konto 2250");
        let blokk = &xml[i..i + xml[i..].find("</Account>").unwrap()];
        let hent = |tag: &str| blokk.split(&format!("<{tag}>")).nth(1).unwrap().split('<').next().unwrap().to_string();
        (hent("GroupingCategory"), hent("GroupingCode"))
    };
    let saft = |md: &str, g: &Grunnlag| ekorn_core::saft::bygg(&spor::sjekk(md, Some(&g.selskap)).unwrap(), &g.selskap, "1.30", "2026-01-15").unwrap();
    let (vv, g) = kjor(grunnlag(2025, SELSKAP, BANK, None), EKSEMPEL);
    assert_eq!(konto(&saft(&vv.regnskap_md.unwrap(), &g)), ("langsiktigGjeld".into(), "2250".into()));
    let mut svar = EKSEMPEL[..3].to_vec();
    svar.extend_from_slice(&[("kontoer", "nei", &[]), ("laan", "kortsiktig", &[]), EKSEMPEL[3], EKSEMPEL[4], EKSEMPEL[5]]);
    let (vv, g) = kjor(grunnlag(2025, SELSKAP, BANK, None), &svar);
    let md = vv.regnskap_md.unwrap();
    assert_eq!(konto(&saft(&md, &g)), ("kortsiktigGjeld".into(), "2910".into()));
    // Et selskap blant eierne.
    let mut g2 = g.clone();
    g2.selskap.eiere.push(("Morselskap Holding AS".into(), "999888777".into()));
    assert_eq!(konto(&saft(&md, &g2)), ("kortsiktigGjeld".into(), "2990".into()));
}

#[test]
fn nøyaktig_50_prosent_og_manglende_eierandel_gir_hver_sin_beskjed() {
    let les = |yaml: &str| spor::Selskap::les(yaml).unwrap().eierposter[0].kategori().unwrap_err();
    let femti = les(&SELSKAP.replace("eierandel_prosent: 25", "eierandel_prosent: 50"));
    assert!(femti.contains("nøyaktig 50 %") && femti.contains("datterselskap: true"), "{femti}");
    let uten = les(&SELSKAP.replace("    eierandel_prosent: 25\n", ""));
    assert!(uten.contains("mangler eierandelen") && uten.contains("eierandel_prosent:"), "{uten}");
}

#[test]
fn ordinaert_utbytte_uten_avsetning_sier_hva_som_sjekkes_og_at_det_kan_vaere_i_orden() {
    let (vv, _) = kjor(grunnlag(2025, SELSKAP, BANK, None), EKSEMPEL);
    let flagg = vv.ferdige.iter().filter_map(|f| f.flagg.clone()).find(|f| f.contains("ordinært utbytte")).expect("flagget");
    // Først hva som sjekkes, så de to utfallene: i orden, eller rett selskap.yaml.
    let (se, orden, rett) = (flagg.find("Se i årsregnskapet for 2024").expect(&flagg), flagg.find("er alt i orden").expect(&flagg), flagg.find("avsatt_utbytte").expect(&flagg));
    assert!(se < orden && orden < rett, "{flagg}");
    assert!(!flagg.contains("styrets forslag"), "uten fagord eieren ikke trenger: {flagg}");
}

#[test]
fn fra_2027_sier_bilagskravet_at_fakturaen_skal_vaere_elektronisk() {
    let (vv, _) = kjor(grunnlag(2025, SELSKAP, BANK, None), EKSEMPEL);
    let aar1 = vv.regnskap_md.unwrap();
    let bank = "dato,beskrivelse,belop\n2026-01-15,Gebyr kontohold,-50\n2026-05-20,Skatteetaten skatt 2025,-63\n2026-12-31,Renter,12.50\n";
    let regning = |dato| -> Vec<Svarsett> { vec![("ubetalte", "legg_til", Box::leak(vec![("leverandoer", "Regnskapsfører AS"), ("fakturadato", dato), ("belop", "2500")].into_boxed_slice())), ("ubetalte", "ferdig", &[]), ("utbytte", "ingen", &[])] };
    let mut svar = vec![("saldo", "oppgi", &[("belop", "67312,50")][..])];
    svar.extend(regning("2026-12-15"));
    let (vv, _) = kjor(grunnlag(2026, SELSKAP, bank, Some(&aar1)), &svar);
    let k = vv.bilag.iter().find(|b| b.id == "ubetalt-1").unwrap();
    assert!(!k.hvorfor.contains("elektronisk"), "før 2027: {k:?}");
    let aar2 = vv.regnskap_md.unwrap();
    let bank = "dato,beskrivelse,belop\n2027-01-15,Regnskapsfører AS,-2500\n2027-12-31,Renter,10\n";
    let mut svar = vec![("linje-1", "leverandor", &[][..]), ("saldo", "oppgi", &[("belop", "64822,50")][..])];
    svar.extend(regning("2027-12-15"));
    let (vv, g) = kjor(grunnlag(2027, SELSKAP, bank, Some(&aar2)), &svar);
    let k = vv.bilag.iter().find(|b| b.id == id(&g, 1)).unwrap();
    assert!(k.hvorfor.contains("elektronisk faktura"), "{k:?}");
    let k = vv.bilag.iter().find(|b| b.id == "ubetalt-1").unwrap_or_else(|| panic!("{:?} {:?}", vv.neste.map(|s| (s.id, s.tittel)), vv.utenfor));
    assert!(k.hvorfor.contains("elektronisk faktura") && k.hvorfor.contains("opprinnelige format") && k.hvorfor.contains("regnskapsfører"), "{k:?}");
}
