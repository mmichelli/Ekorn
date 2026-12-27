//! Utbytte til eierne: flere vedtak i samme år, og utbytte som er vedtatt og ikke betalt.
//! Tallene er syntetiske.

use ekorn_core::modell::{Aapning, Hendelse as H, Tilstand};

fn aapning() -> Aapning {
    Aapning { bank: 10_000_000, aksjekapital: 3_000_000, annen_ek: 4_000_000, avsatt: 3_000_000, ..Default::default() }
}

fn steg(t: &Tilstand, h: H) -> Tilstand {
    let (neste, bilag) = t.utfoer(&h).unwrap_or_else(|| panic!("nektet: {h:?}"));
    for b in &bilag {
        assert_eq!(b.iter().map(|(_, v)| v).sum::<i64>(), 0, "bilaget går ikke i null: {b:?}");
    }
    assert_eq!(neste.brutt_invariant(), None, "etter {h:?}");
    neste
}

fn tall(t: &Tilstand, felt: &str) -> i64 {
    t.beregnet().into_iter().find(|(k, _)| *k == felt).unwrap_or_else(|| panic!("mangler {felt}")).1
}

#[test]
fn vedtatt_og_ubetalt_utbytte_er_gjeld_og_roerer_ikke_banken() {
    let t = Tilstand::ny(&aapning());
    let h = H::UtbytteVedtattUbetalt { belop: 1_000_000 };
    assert_eq!((h.belop(), h.belop_utenfor_bank()), (None, Some(1_000_000)));
    let (neste, bilag) = t.utfoer(&h).unwrap();
    assert_eq!(bilag, vec![vec![(2050, 1_000_000), (2800, -1_000_000)]]);
    assert_eq!(neste.bal.bank, t.bal.bank);
    assert_eq!(neste.bal.avsatt, 4_000_000);
    assert_eq!(neste.egenkapital(), t.egenkapital() - 1_000_000);
    assert_eq!(neste.brutt_invariant(), None);
}

#[test]
fn betalt_og_ubetalt_deler_samme_grunnlag() {
    // Fri egenkapital i sist godkjente årsregnskap er 40 000 kr, uansett om utbyttet er betalt.
    let t = steg(&Tilstand::ny(&aapning()), H::UtbytteVedtatt { belop: 3_000_000 });
    assert!(t.utfoer(&H::UtbytteVedtattUbetalt { belop: 1_000_001 }).is_none());
    assert!(t.utfoer(&H::UtbytteVedtattUbetalt { belop: 1_000_000 }).is_some());
    for belop in [0, -1] {
        assert!(t.utfoer(&H::UtbytteVedtattUbetalt { belop }).is_none());
    }
}

#[test]
fn aaret_skiller_vedtatt_betalt_og_ubetalt() {
    let mut t = Tilstand::ny(&aapning());
    t = steg(&t, H::UtbetalingAvsetning { belop: 3_000_000 });
    t = steg(&t, H::UtbytteVedtatt { belop: 500_000 });
    t = steg(&t, H::UtbytteVedtattUbetalt { belop: 1_000_000 });
    t = steg(&t, H::Aarsslutt { ubetalt: 0, avsetning: 700_000 });
    assert_eq!(tall(&t, "utbytte_utbetalt"), 3_500_000);
    assert_eq!(tall(&t, "utbytte_vedtatt_i_aaret"), 1_500_000);
    assert_eq!(tall(&t, "utbytte_vedtatt_ubetalt"), 1_000_000);
    assert_eq!(tall(&t, "avsatt_utbytte"), 1_700_000);
    // Året etter gjør betalingen opp gjelden, og rører ikke egenkapitalen.
    let ek = t.egenkapital();
    let t = steg(&t, H::UtbetalingAvsetning { belop: 1_700_000 });
    assert_eq!((t.bal.avsatt, t.egenkapital()), (0, ek));
}

// --- Fra veiviseren til filene som sendes ---------------------------------------

use ekorn_core::innsending::{aksjonaerregister as ar, config, skattemelding as sm};
use ekorn_core::kjerne;
use ekorn_core::spor;
use std::{fs, path::Path, process::Command};

type Felt<'a> = &'a [(&'a str, &'a str)];
type SvarRad<'a> = (&'a str, &'a str, Felt<'a>);

/// To eiere med 600 og 400 aksjer, uten lån, og uten aksjer i andre selskaper.
/// 100 000 kr i banken, 30 000 kr i aksjekapital og resten fri egenkapital.
const SELSKAP: &str = r#"selskap:
  navn: "Eikenøtt Holding AS"
  org_nummer: "123456789"
  daglig_leder: "Kari Nordmann"
  styreleder: "Kari Nordmann"
  forretningsadresse: "Storgata 1, 0155 Oslo"
  stiftelsesaar: 2020
  aksjekapital: 30000
  kontakt_epost: "post@example.com"
aksjonaerer:
  - navn: "Kari Nordmann"
    fodselsnummer: "24847799354"
    antall_aksjer: 600
    aksjeklasse: "ordinære"
    innbetalt_kapital_per_aksje: 30
  - navn: "Ola Nordmann"
    fodselsnummer: "01819010001"
    antall_aksjer: 400
    aksjeklasse: "ordinære"
    innbetalt_kapital_per_aksje: 30
aapningsbalanse:
  bankinnskudd: 100000
  aksjekapital: 30000
  annen_egenkapital: 70000
"#;

struct Mappe(tempfile::TempDir);

impl Mappe {
    fn ny(selskap: &str) -> Self {
        let t = tempfile::tempdir().unwrap();
        fs::write(t.path().join("selskap.yaml"), selskap).unwrap();
        Self(t)
    }

    fn rot(&self) -> &Path {
        self.0.path()
    }

    /// Fører et år. `svar` er (id eller tekst i banklinja, valg, felt), resten er det vanlige.
    fn foer(&self, aar: i32, bank: &str, saldo: &str, svar: &[SvarRad]) {
        fs::create_dir_all(self.rot().join(aar.to_string())).unwrap();
        fs::write(self.rot().join(format!("{aar}/bankeksport.csv")), format!("dato,beskrivelse,belop\n{bank}")).unwrap();
        for _ in 0..40 {
            let vv = kjerne::veiviser_naa(self.rot(), aar).unwrap();
            let Some(s) = vv.neste else {
                assert_eq!(vv.utenfor, None);
                let k = kjerne::veiviser_skriv(self.rot(), aar, false, &format!("{}-01-10", aar + 1)).unwrap();
                assert!(k.avvik.is_empty(), "{:?}", k.avvik);
                return;
            };
            let mitt = svar.iter().find(|(id, _, _)| s.id == *id || s.tekst.contains(&format!("«{id}»")));
            let (valg, felt): (&str, Vec<(&str, &str)>) = match (mitt, s.id.as_str()) {
                (Some((_, valg, felt)), _) => (valg, felt.to_vec()),
                (None, "fremfoert" | "fjor" | "ubetalte" | "utbytte") => ("ingen", vec![]),
                (None, "fremfoert_kontroll") => ("stemmer", vec![]),
                (None, "kontoer" | "utenfor_ekorn") => ("nei", vec![]),
            (None, "verdifall") => ("ja", vec![]),
                (None, "utbytte_forfall") => ("forfalt", vec![]),
                (None, "saldo") => ("oppgi", vec![("belop", saldo)]),
                (None, "rentebegrensning") => ("annet", vec![("navn", "Konsernregnskap AS"), ("org_nummer", "911111128")]),
                (None, _) => panic!("ubesvart: {} {}", s.id, s.tekst),
            };
            match kjerne::veiviser_svar(self.rot(), aar, &s, valg, &felt).unwrap() {
                kjerne::Svarutfall::Lagret(_) => {}
                kjerne::Svarutfall::Avvist(grunn) => panic!("{}: {grunn}", s.id),
            }
        }
        panic!("veiviseren ble ikke ferdig");
    }

    /// Svaret på «Det Ekorn ikke fører», og grunnen når det avvises.
    fn avvist(&self, aar: i32, felt: Felt) -> String {
        let vv = kjerne::veiviser_naa(self.rot(), aar).unwrap();
        let s = vv.neste.unwrap();
        assert_eq!(s.id, "utenfor_ekorn");
        match kjerne::veiviser_svar(self.rot(), aar, &s, "utbytte_ubetalt", felt).unwrap() {
            kjerne::Svarutfall::Avvist(grunn) => grunn,
            kjerne::Svarutfall::Lagret(_) => panic!("skulle vært avvist"),
        }
    }

    fn config(&self, aar: i32) -> String {
        fs::read_to_string(self.rot().join(format!("{aar}/config.yaml"))).unwrap()
    }

    fn les(&self, fil: &str) -> String {
        fs::read_to_string(self.rot().join(fil)).unwrap()
    }
}

/// (beløp, tidspunkt) for hver utdeling i et skjema, i rekkefølge. Kontrollerer skjemaet mot XSD-en.
fn utdelinger(yaml: &str) -> Vec<Vec<(String, String)>> {
    let filer = ar::bygg_filer(&config::les_aksjonaerregisteroppgave(yaml).unwrap()).unwrap();
    let tmp = tempfile::tempdir().unwrap();
    filer
        .iter()
        .enumerate()
        .map(|(i, (_, xml))| {
            let (sum, tid, skjema) = if i == 0 { ("AksjeUtbytteISINAksjetype-datadef-17665", "AksjeUtbytteTidspunkt-datadef-17667", "aksjonaerregisteroppgaveHovedskjema.xsd") } else { ("Aksjeutbytte-datadef-29169", "AksjerUtbytteTidspunkt-datadef-17769", "aksjonaerregisteroppgaveUnderskjema.xsd") };
            let fil = tmp.path().join(format!("{i}.xml"));
            fs::write(&fil, xml).unwrap();
            xsd(&fil, &format!("skjema/rf-1086/{skjema}"));
            let verdier = |tagg: &str| xml.split(&format!("<{tagg} ")).skip(1).map(|d| d.split(['>', '<']).nth(1).unwrap().to_string()).collect::<Vec<_>>();
            verdier(sum).into_iter().zip(verdier(tid)).collect()
        })
        .collect()
}

fn xsd(fil: &Path, skjema: &str) {
    if Command::new("xmllint").arg("--version").output().is_err() {
        assert_ne!(std::env::var("EKORN_XSD").as_deref(), Ok("1"), "xmllint mangler");
        return;
    }
    let skjema = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(skjema);
    let ut = Command::new("xmllint").arg("--noout").arg("--schema").arg(skjema).arg(fil).output().unwrap();
    assert!(ut.status.success(), "{}", String::from_utf8_lossy(&ut.stderr));
}

fn par(liste: &[(&str, &str)]) -> Vec<(String, String)> {
    liste.iter().map(|(b, d)| (b.to_string(), format!("{d}T00:00:00"))).collect()
}

fn verdi<'a>(xml: &'a str, tagg: &str) -> Option<&'a str> {
    xml.split_once(&format!("<{tagg}>"))?.1.split_once(&format!("</{tagg}>")).map(|(v, _)| v)
}

/// Beløpet på en post i egenkapitalavstemmingen.
fn endring(xml: &str, kode: &str) -> Option<i64> {
    let post = xml.split_once(&format!("<id>{kode}</id>"))?.1;
    post.split(['<', '>']).map(str::trim).find(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit() || b == b'.')).and_then(|v| v.parse::<f64>().ok()).map(|v| v as i64)
}

const VEDTATT_JUNI: Felt = &[("vedtaksdato", "2025-06-01"), ("slag", "ordinaert"), ("fjor_godkjent", "2025-06-01")];

#[test]
fn flere_utbytter_i_samme_aar_staar_hver_for_seg_i_oppgaven() {
    let m = Mappe::ny(SELSKAP);
    m.foer(
        2025,
        "2025-06-10,Utbytte Kari,-6000\n2025-06-10,Utbytte Ola,-4000\n2025-10-05,Utbytte oktober,-5000\n",
        "85000",
        &[("Utbytte Kari", "vedtatt", VEDTATT_JUNI), ("Utbytte Ola", "vedtatt", VEDTATT_JUNI), ("Utbytte oktober", "vedtatt", &[("vedtaksdato", "2025-10-01"), ("slag", "tillegg"), ("fjor_godkjent", "2025-06-01")])],
    );
    kjerne::skriv_config(m.rot(), 2025, Some(0), None).unwrap();
    // Post 8 i hovedskjemaet, og post 21 hos hver aksjonær, med samme tidspunkt.
    assert_eq!(
        utdelinger(&m.config(2025)),
        [
            par(&[("10000", "2025-06-01"), ("5000", "2025-10-01")]),
            par(&[("6000", "2025-06-01"), ("3000", "2025-10-01")]),
            par(&[("4000", "2025-06-01"), ("2000", "2025-10-01")]),
        ]
    );
    assert_eq!(kjerne::config_avvik(m.rot(), 2025), None);
}

const UBETALT: Felt = &[("belop", "20000"), ("vedtaksdato", "2025-11-20"), ("slag", "tillegg"), ("fjor_godkjent", "2025-06-01"), ("betalingsdag", "2026-02-01")];

#[test]
fn vedtatt_og_ubetalt_utbytte_oppgis_det_aaret_det_ble_vedtatt() {
    let m = Mappe::ny(SELSKAP);
    m.foer(2025, "2025-03-01,Bankgebyr,-100\n", "99900", &[("utenfor_ekorn", "utbytte_ubetalt", UBETALT), ("verdifall", "ja", &[]), ("utbytte", "belop", &[("belop", "10000")])]);
    let md = m.les("2025/regnskap.md");
    assert!(md.contains("| Utbytte vedtatt i året, ikke betalt per 31.12 | 20 000 |") && md.contains("| **Utestående avsatt utbytte 31.12** | 30 000 |"), "{md}");
    // Protokollen er bilaget.
    assert!(kjerne::veiviser_naa(m.rot(), 2025).unwrap().bilag.iter().any(|b| b.paakrevd && b.dokument.contains("Protokoll") && b.gjelder.contains("20.11.2025")));
    let k = kjerne::skriv_config(m.rot(), 2025, Some(0), None).unwrap();
    assert!(k.linjer.iter().any(|l| l.contains("20.11.2025") && l.contains("20 000 kr")), "{:?}", k.linjer);
    let c = m.config(2025);
    assert_eq!(utdelinger(&c)[..2], [par(&[("20000", "2025-11-20")]), par(&[("12000", "2025-11-20")])]);

    // Skattemeldingen: vedtatt i året, årets forslag, og gjelden i formuen hver for seg.
    let b = sm::bygg(&c, 123_456, None, false).unwrap();
    assert!(b.skattemelding.contains(">true</harYtelseMellomAksjonaerEllerNaerstaaendeOgSelskapEllerSelskapetsDatterselskap>"), "{}", b.skattemelding);
    assert_eq!(verdi(&b.naeringsspesifikasjon, "totaltUtdeltUtbytteVedUtgangAvInntektsaar").and_then(|v| v.split(['<', '>']).find(|v| v.starts_with('2'))), Some("20000"));
    let n = &b.naeringsspesifikasjon;
    assert_eq!((endring(n, "avsattEllerForventetUtbytte"), endring(n, "tilleggsutbytte"), endring(n, "annenNegativEndringIEgenkapital")), (Some(10_000), Some(20_000), None), "{n}");
    let fil = m.rot().join("naering.xml");
    fs::write(&fil, n).unwrap();
    xsd(&fil, "skjema/skattemelding/naeringsspesifikasjon_v6_ekstern.xsd");
    // Verken forslaget eller det som betales etter 31.12, er gjeld i formuen.
    assert_eq!(b.formue, Some((99_900, 0)));

    // Protokollen sier at det er vedtatt og ikke betalt.
    kjerne::skriv_protokoll(m.rot(), 2025, "2026-05-20").unwrap();
    let p = m.les("2025/protokoll.md");
    assert!(p.contains("20.11.2025") && p.contains("20 000 kr") && p.contains("ikke betalt"), "{p}");

    // Året etter betales begge. Bare forslaget, som ble vedtatt i mai, hører til 2026.
    m.foer(2026, "2026-02-01,Utbytte,-20000\n2026-06-01,Utbytte,-10000\n", "69900", &[]);
    kjerne::skriv_config(m.rot(), 2026, Some(0), None).unwrap();
    assert_eq!(utdelinger(&m.config(2026))[..2], [par(&[("10000", "2026-05-20")]), par(&[("6000", "2026-05-20")])]);
}

#[test]
fn utbytte_som_ikke_er_betalt_i_aaret_det_ble_vedtatt_oppgis_likevel() {
    let m = Mappe::ny(SELSKAP);
    m.foer(2024, "2024-03-01,Bankgebyr,-100\n", "99900", &[("utbytte", "belop", &[("belop", "10000")])]);
    kjerne::skriv_protokoll(m.rot(), 2024, "2025-05-20").unwrap();
    // 2025: bare halvparten betales. Hele vedtaket hører til 2025.
    m.foer(2025, "2025-06-01,Utbytte,-5000\n", "94900", &[("Utbytte", "avsetning", &[])]);
    kjerne::skriv_config(m.rot(), 2025, Some(0), None).unwrap();
    assert_eq!(utdelinger(&m.config(2025))[0], par(&[("10000", "2025-05-20")]));
    kjerne::skriv_protokoll(m.rot(), 2025, "2026-05-20").unwrap();
    // 2026: resten betales. Ingen ny utdeling, og ingen dato å spørre om.
    m.foer(2026, "2026-03-01,Utbytte,-5000\n", "89900", &[]);
    let k = kjerne::skriv_config(m.rot(), 2026, Some(0), None).unwrap();
    assert!(k.linjer.iter().any(|l| l.contains("5 000 kr") && l.contains("vedtatt før 2026")), "{:?}", k.linjer);
    let c = m.config(2026);
    assert_eq!(utdelinger(&c), [vec![], vec![], vec![]], "{c}");
    let b = sm::bygg(&c, 123_456, None, false).unwrap();
    assert!(!b.naeringsspesifikasjon.contains("totaltUtdeltUtbytte") && !b.naeringsspesifikasjon.contains("tilleggsutbytte"), "{}", b.naeringsspesifikasjon);
}

#[test]
fn et_forslag_som_vedtas_et_aar_for_sent_oppgis_i_vedtaksaaret() {
    let m = Mappe::ny(SELSKAP);
    m.foer(2024, "2024-03-01,Bankgebyr,-100\n", "99900", &[("utbytte", "belop", &[("belop", "10000")])]);
    kjerne::skriv_protokoll(m.rot(), 2024, "2026-01-15").unwrap();
    m.foer(2025, "2025-03-01,Bankgebyr,-100\n", "99800", &[]);
    let k = kjerne::skriv_config(m.rot(), 2025, Some(0), None).unwrap();
    assert!(k.linjer.iter().any(|l| l.contains("15.01.2026") && l.contains("oppgaven for 2026")), "{:?}", k.linjer);
    assert_eq!(utdelinger(&m.config(2025))[0], []);
    m.foer(2026, "2026-02-01,Utbytte,-10000\n", "89800", &[]);
    kjerne::skriv_config(m.rot(), 2026, Some(0), None).unwrap();
    assert_eq!(utdelinger(&m.config(2026))[0], par(&[("10000", "2026-01-15")]));
}

const AVSATT_10000: (&str, &str) = ("  annen_egenkapital: 70000", "  annen_egenkapital: 60000\n  avsatt_utbytte: 10000");

/// Det første året i Ekorn finnes ingen protokoll fra Ekorn å hente datoen fra: veiviseren spør.
#[test]
fn foerste_aar_i_ekorn_spoer_om_datoen_for_det_som_sto_avsatt() {
    let selskap = SELSKAP.replace(AVSATT_10000.0, AVSATT_10000.1);
    let foer = |valg, felt| {
        let m = Mappe::ny(&selskap);
        m.foer(2025, "2025-06-01,Utbytte,-10000\n", "90000", &[("utbytte_aapning", valg, felt)]);
        let k = kjerne::skriv_config(m.rot(), 2025, Some(0), None).unwrap();
        assert_eq!(kjerne::config_avvik(m.rot(), 2025), None);
        (utdelinger(&m.config(2025))[0].clone(), k.linjer.join("\n"), m)
    };
    let (u, _, m) = foer("i_aar", &[("vedtaksdato", "20.05.2025")]);
    assert_eq!(u, par(&[("10000", "2025-05-20")]));
    // En annen dato i terminalen motsier svaret.
    let e = kjerne::skriv_config(m.rot(), 2025, Some(0), Some("21.05.2025")).unwrap_err();
    assert!(e.contains("20.05.2025") && e.contains("veiviseren"), "{e}");
    // Vedtatt før året: det hører til en tidligere oppgave, og sies fra om.
    let (u, linjer, _) = foer("foer", &[]);
    assert!(u.is_empty() && linjer.contains("10 000 kr") && linjer.contains("vedtatt før 2025"), "{linjer}");
    // Bare en del i år.
    let (u, linjer, _) = foer("noe", &[("belop", "4000"), ("vedtaksdato", "20.05.2025")]);
    assert_eq!(u, par(&[("4000", "2025-05-20")]));
    assert!(linjer.contains("6 000 kr") && linjer.contains("vedtatt før 2025"), "{linjer}");
}

#[test]
fn datoen_for_det_som_sto_avsatt_kontrolleres_mot_utbetalingene_og_andre_vedtak() {
    let m = Mappe::ny(&SELSKAP.replace(AVSATT_10000.0, AVSATT_10000.1));
    let ekstra: Felt = &[("belop", "0"), ("vedtaksdato", "2025-10-01"), ("slag", "tillegg"), ("fjor_godkjent", "2025-05-20")];
    fs::create_dir_all(m.rot().join("2025")).unwrap();
    fs::write(m.rot().join("2025/bankeksport.csv"), "dato,beskrivelse,belop\n2025-06-01,Utbytte,-5000\n2025-10-05,Tilleggsutbytte,-6000\n").unwrap();
    let mut avvist = Vec::new();
    loop {
        let s = kjerne::veiviser_naa(m.rot(), 2025).unwrap().neste.expect("skulle ha spurt om det avsatte utbyttet");
        let (valg, felt): (&str, Vec<(&str, &str)>) = match s.id.as_str() {
            "fremfoert" | "fjor" => ("ingen", vec![]),
            "fremfoert_kontroll" => ("stemmer", vec![]),
            "kontoer" | "utenfor_ekorn" => ("nei", vec![]),
            "verdifall" => ("ja", vec![]),
            "ubetalte" | "utbytte" => ("ingen", vec![]),
            "saldo" => ("oppgi", vec![("belop", "89000")]),
            "utbytte_aapning" => {
                for dato in ["2025-07-01", "2025-10-01", "2024-05-20"] {
                    match kjerne::veiviser_svar(m.rot(), 2025, &s, "i_aar", &[("vedtaksdato", dato)]).unwrap() {
                        kjerne::Svarutfall::Avvist(grunn) => avvist.push(grunn),
                        kjerne::Svarutfall::Lagret(_) => panic!("{dato} skulle vært avvist"),
                    }
                }
                break;
            }
            _ if s.tekst.contains("«Utbytte»") => ("avsetning", vec![]),
            _ if s.tekst.contains("Tilleggsutbytte") => ("delt_vedtatt", ekstra.to_vec()),
            id => panic!("{id}: {}", s.tekst),
        };
        assert!(matches!(kjerne::veiviser_svar(m.rot(), 2025, &s, valg, &felt).unwrap(), kjerne::Svarutfall::Lagret(_)), "{}", s.id);
    }
    assert!(avvist[0].contains("§ 8-2") && avvist[1].contains("ført to ganger") && avvist[2].contains("ikke er i 2025"), "{avvist:#?}");
}

/// 10 000 kr foreslått for 2024 og vedtatt 20.05.2025.
fn med_forslag(protokoll: &str) -> Mappe {
    let m = Mappe::ny(SELSKAP);
    m.foer(2024, "2024-03-01,Bankgebyr,-100\n", "99900", &[("utbytte", "belop", &[("belop", "10000")])]);
    kjerne::skriv_protokoll(m.rot(), 2024, protokoll).unwrap();
    m
}

/// Styrets forslag for i fjor er det ordinære utbyttet, og står alt avsatt.
#[test]
fn fjoraarets_forslag_kan_ikke_foeres_en_gang_til_som_nytt_utbytte() {
    let ordinaert: Felt = &[("vedtaksdato", "2025-05-20"), ("slag", "ordinaert"), ("fjor_godkjent", "2025-05-20")];
    let svar = |m: &Mappe, tekst: &str, valg: &str, felt: Felt| {
        let s = kjerne::veiviser_naa(m.rot(), 2025).unwrap().neste.unwrap();
        assert!(s.id == tekst || s.tekst.contains(tekst), "{}", s.tekst);
        match kjerne::veiviser_svar(m.rot(), 2025, &s, valg, felt).unwrap() {
            kjerne::Svarutfall::Avvist(grunn) => Some(grunn),
            kjerne::Svarutfall::Lagret(_) => None,
        }
    };
    let bank = |m: &Mappe, linjer: &str| {
        fs::create_dir_all(m.rot().join("2025")).unwrap();
        fs::write(m.rot().join("2025/bankeksport.csv"), format!("dato,beskrivelse,belop\n{linjer}")).unwrap();
    };
    // Ikke betalt, og ført i sjekklista.
    let m = med_forslag("2025-05-20");
    bank(&m, "2025-03-01,Bankgebyr,-100\n");
    assert_eq!(svar(&m, "kontoer", "nei", &[]), None);
    let felt: Vec<(&str, &str)> = ordinaert.iter().copied().chain([("belop", "10000"), ("betalingsdag", "2025-11-01")]).collect();
    let grunn = svar(&m, "utenfor_ekorn", "utbytte_ubetalt", &felt).unwrap();
    assert!(grunn.contains("10 000 kr") && grunn.contains("«Nei»"), "{grunn}");
    // Betalt, og ført som vedtatt i år.
    let m = med_forslag("2025-05-20");
    bank(&m, "2025-06-01,Ekstraordinært utbytte,-10000\n");
    let grunn = svar(&m, "Ekstraordinært utbytte", "vedtatt", ordinaert).unwrap();
    assert!(grunn.contains("en gang til") && grunn.contains("avsatt i fjor"), "{grunn}");
}

/// Én betaling kan gjøre opp fjorårets forslag og et nytt utbytte.
#[test]
fn en_betaling_kan_deles_mellom_det_avsatte_og_et_nytt_vedtak() {
    let m = med_forslag("2025-05-20");
    let delt: Felt = &[("belop", "10000"), ("vedtaksdato", "2025-11-01"), ("slag", "tillegg"), ("fjor_godkjent", "2025-05-20")];
    fs::create_dir_all(m.rot().join("2025")).unwrap();
    fs::write(m.rot().join("2025/bankeksport.csv"), "dato,beskrivelse,belop\n2025-11-10,Utbytte,-15000\n").unwrap();
    let s = kjerne::veiviser_naa(m.rot(), 2025).unwrap().neste.unwrap();
    assert!(s.valg.iter().any(|v| v.id == "vedtatt" && v.sperret.as_ref().is_some_and(|g| g.contains("10 000 kr"))), "{:?}", s.valg);
    m.foer(2025, "2025-11-10,Utbytte,-15000\n", "84900", &[("Utbytte", "delt_vedtatt", delt)]);
    let k = kjerne::skriv_config(m.rot(), 2025, Some(0), None).unwrap();
    assert_eq!(utdelinger(&m.config(2025))[0], par(&[("10000", "2025-05-20"), ("5000", "2025-11-01")]), "{:?}", k.linjer);
    assert!(kjerne::veiviser_naa(m.rot(), 2025).unwrap().bilag.iter().any(|b| b.paakrevd && b.dokument.contains("01.11.2025")));
}

/// Et forslag som alt er betalt og oppgitt, hører ikke til et senere år, selv om protokollen har en
/// senere dato og tallgrunnlaget fra den gang er borte.
#[test]
fn et_betalt_forslag_oppgis_ikke_paa_nytt_naar_protokollen_er_datert_senere() {
    let m = med_forslag("2026-01-15");
    m.foer(2025, "2025-06-01,Utbytte,-10000\n", "89900", &[]);
    let e = kjerne::skriv_config(m.rot(), 2025, Some(0), None).unwrap_err();
    assert!(e.contains("§ 8-2"), "{e}");
    let k = kjerne::skriv_config(m.rot(), 2025, Some(0), Some("20.05.2025")).unwrap();
    assert!(k.linjer.iter().any(|l| l.contains("15.01.2026") && l.contains("20.05.2025")), "{:?}", k.linjer);
    // Datoen huskes når tallgrunnlaget lages på nytt, som i vinduet.
    kjerne::skriv_config(m.rot(), 2025, Some(100), None).unwrap();
    assert_eq!(utdelinger(&m.config(2025))[0], par(&[("10000", "2025-05-20")]));
    fs::remove_file(m.rot().join("2025/config.yaml")).unwrap();
    m.foer(2026, "2026-03-01,Bankgebyr,-100\n", "89800", &[]);
    kjerne::skriv_config(m.rot(), 2026, Some(0), None).unwrap();
    assert_eq!(utdelinger(&m.config(2026))[0], []);
}

/// Én dato kan ikke flytte fjorårets forslag til dagen et annet utbytte ble vedtatt.
#[test]
fn oppgitt_dato_kan_ikke_slaa_to_utbytter_sammen() {
    let m = med_forslag("2025-05-20");
    let ekstra: Felt = &[("vedtaksdato", "2025-11-01"), ("slag", "tillegg"), ("fjor_godkjent", "2025-05-20")];
    m.foer(2025, "2025-11-10,Tilleggsutbytte,-5000\n", "94900", &[("Tilleggsutbytte", "vedtatt", ekstra)]);
    let e = kjerne::skriv_config(m.rot(), 2025, Some(0), Some("01.11.2025")).unwrap_err();
    assert!(e.contains("samme dato"), "{e}");
    kjerne::skriv_config(m.rot(), 2025, Some(0), None).unwrap();
    assert_eq!(utdelinger(&m.config(2025))[0], par(&[("10000", "2025-05-20"), ("5000", "2025-11-01")]));
}

fn uten_svar(m: &Mappe, aar: i32) {
    let sti = m.rot().join(format!("{aar}/regnskap.md"));
    let md: String = fs::read_to_string(&sti).unwrap().lines().filter(|l| !l.contains(kjerne::VEIVISERMERKE)).map(|l| format!("{l}\n")).collect();
    fs::write(sti, md).unwrap();
    fs::remove_file(m.rot().join(format!("{aar}/svar.yaml"))).unwrap();
}

/// Datoen for et utbytte vedtatt i 2025 er ikke datoen for forslaget for 2024.
#[test]
fn et_sent_vedtak_oppgis_ogsaa_naar_aaret_imellom_er_foert_for_haand() {
    let m = med_forslag("2026-01-15");
    let ekstra: Felt = &[("vedtaksdato", "2025-11-01"), ("slag", "tillegg"), ("fjor_godkjent", "2025-05-20")];
    m.foer(2025, "2025-11-10,Tilleggsutbytte,-5000\n", "94900", &[("Tilleggsutbytte", "vedtatt", ekstra)]);
    uten_svar(&m, 2025);
    kjerne::skriv_config(m.rot(), 2025, Some(0), Some("01.11.2025")).unwrap();
    assert_eq!(utdelinger(&m.config(2025))[0], par(&[("5000", "2025-11-01")]));
    m.foer(2026, "2026-02-01,Utbytte,-10000\n", "84900", &[]);
    kjerne::skriv_config(m.rot(), 2026, Some(0), None).unwrap();
    assert_eq!(utdelinger(&m.config(2026))[0], par(&[("10000", "2026-01-15")]));
}

/// Betalt i juni og vedtatt i oktober går ikke, heller ikke når året er ført for hånd.
#[test]
fn oppgitt_dato_etter_foerste_utbetaling_avvises_i_et_aar_foert_for_haand() {
    let m = Mappe::ny(SELSKAP);
    m.foer(2025, "2025-06-10,Utbytte juni,-10000\n", "90000", &[("Utbytte juni", "vedtatt", VEDTATT_JUNI)]);
    uten_svar(&m, 2025);
    let e = kjerne::skriv_config(m.rot(), 2025, Some(0), Some("01.10.2025")).unwrap_err();
    assert!(e.contains("§ 8-2") && e.contains("datoen du oppga"), "{e}");
}

/// En eier som får sin del året etter, har ikke fått mer enn aksjene gir.
#[test]
fn del_betalt_aaret_etter_gir_ikke_merknad_om_ulik_fordeling() {
    let m = med_forslag("2025-05-20");
    m.foer(2025, "2025-06-01,Utbytte Kari Nordmann,-6000\n", "93900", &[]);
    kjerne::skriv_protokoll(m.rot(), 2025, "2026-05-20").unwrap();
    m.foer(2026, "2026-02-01,Utbytte Ola Nordmann,-4000\n", "89900", &[]);
    let k = kjerne::skriv_config(m.rot(), 2026, Some(0), None).unwrap();
    assert!(!k.linjer.iter().any(|l| l.contains("§ 4-1")), "{:?}", k.linjer);
}

#[test]
fn beloep_som_ikke_gaar_opp_i_hele_oere_fordeles_uten_at_summen_endres() {
    let selskap = SELSKAP.replace("antall_aksjer: 600", "antall_aksjer: 2").replace("antall_aksjer: 400", "antall_aksjer: 1").replace("per_aksje: 30\n", "per_aksje: 10000\n");
    let m = Mappe::ny(&selskap);
    m.foer(2025, "2025-06-10,Utbytte juni,-10000\n", "90000", &[("Utbytte juni", "vedtatt", VEDTATT_JUNI)]);
    kjerne::skriv_config(m.rot(), 2025, Some(0), None).unwrap();
    let u = utdelinger(&m.config(2025));
    assert_eq!((&u[0][0].0[..], &u[1][0].0[..], &u[2][0].0[..]), ("10000", "6666.67", "3333.33"));
}

#[test]
fn mer_til_en_eier_enn_aksjene_gir_sies_fra_om() {
    let m = Mappe::ny(SELSKAP);
    m.foer(
        2025,
        "2025-06-10,Utbytte Kari Nordmann,-9000\n2025-06-10,Utbytte Ola Nordmann,-1000\n",
        "90000",
        &[("Utbytte Kari Nordmann", "vedtatt", VEDTATT_JUNI), ("Utbytte Ola Nordmann", "vedtatt", VEDTATT_JUNI)],
    );
    let k = kjerne::skriv_config(m.rot(), 2025, Some(0), None).unwrap();
    assert!(k.linjer.iter().any(|l| l.contains("Kari Nordmann") && l.contains("9 000 kr") && l.contains("6 000 kr") && l.contains("§ 4-1")), "{:?}", k.linjer);
}

#[test]
fn svaret_om_ubetalt_utbytte_kontrolleres() {
    let m = Mappe::ny(SELSKAP);
    fs::create_dir(m.rot().join("2025")).unwrap();
    fs::write(m.rot().join("2025/bankeksport.csv"), "dato,beskrivelse,belop\n2025-03-01,Bankgebyr,-100\n").unwrap();
    for _ in 0..10 {
        let s = kjerne::veiviser_naa(m.rot(), 2025).unwrap().neste.unwrap();
        let valg = match s.id.as_str() {
            "utenfor_ekorn" => break,
            "kontoer" => "nei",
            "fremfoert_kontroll" => "stemmer",
            _ => "ingen",
        };
        kjerne::veiviser_svar(m.rot(), 2025, &s, valg, &[]).unwrap();
    }
    let med = |felt: &str, verdi: &'static str| UBETALT.iter().map(|(f, v)| (*f, if *f == felt { verdi } else { *v })).collect::<Vec<_>>();
    for (felt, verdi, ventet) in [
        ("belop", "0", "beløp"),
        ("belop", "70001", "§ 8-1"),
        ("vedtaksdato", "2026-01-05", "2025"),
        ("slag", "ordinaert", "§ 5-5"),
        ("betalingsdag", "2025-11-01", "før"),
        ("betalingsdag", "2026-06-01", "§ 8-3"),
        ("betalingsdag", "snart", "DD.MM.ÅÅÅÅ"),
    ] {
        let e = m.avvist(2025, &med(felt, verdi));
        assert!(e.contains(ventet), "{felt}={verdi}: {e}");
    }
}

/// Et tilleggsutbytte er ikke fjorårets forslag, også når det står nok avsatt.
#[test]
fn tillegg_i_bankteksten_foeres_ikke_mot_fjoraarets_avsetning_uten_aa_spoerre() {
    let selskap = SELSKAP.replace("  annen_egenkapital: 70000", "  annen_egenkapital: 60000\n  avsatt_utbytte: 10000");
    let m = Mappe::ny(&selskap);
    fs::create_dir(m.rot().join("2025")).unwrap();
    fs::write(m.rot().join("2025/bankeksport.csv"), "dato,beskrivelse,belop\n2025-10-05,Tilleggsutbytte Kari,-5000\n").unwrap();
    for _ in 0..4 {
        let s = kjerne::veiviser_naa(m.rot(), 2025).unwrap().neste.unwrap();
        if s.tekst.contains("Tilleggsutbytte") {
            assert!(s.valg.iter().any(|v| v.id == "vedtatt"));
            return;
        }
        kjerne::veiviser_svar(m.rot(), 2025, &s, if s.id == "fremfoert_kontroll" { "stemmer" } else { "ingen" }, &[]).unwrap();
    }
    panic!("linja ble ført uten spørsmål");
}

#[test]
fn regnskapet_med_ubetalt_utbytte_kontrolleres_som_de_andre() {
    let m = Mappe::ny(SELSKAP);
    m.foer(2025, "2025-03-01,Bankgebyr,-100\n", "99900", &[("utenfor_ekorn", "utbytte_ubetalt", UBETALT), ("verdifall", "ja", &[])]);
    let md = m.les("2025/regnskap.md");
    let selskap = spor::Selskap::les(SELSKAP).unwrap();
    assert!(spor::sjekk(&md, Some(&selskap)).unwrap().avvik.is_empty());
    let feil = md.replace("ikke betalt per 31.12 | 20 000 |", "ikke betalt per 31.12 | 15 000 |");
    assert_ne!(feil, md);
    assert!(!spor::sjekk(&feil, Some(&selskap)).unwrap().avvik.is_empty());
}

/// Uten svar fra veiviseren gir protokollen datoen for fjorårets forslag, og eieren den andre.
#[test]
fn et_aar_foert_for_haand_med_to_vedtak_faar_begge_datoene() {
    let m = Mappe::ny(SELSKAP);
    m.foer(2024, "2024-03-01,Bankgebyr,-100\n", "99900", &[("utbytte", "belop", &[("belop", "10000")])]);
    kjerne::skriv_protokoll(m.rot(), 2024, "2025-05-20").unwrap();
    let ekstra: Felt = &[("vedtaksdato", "2025-11-01"), ("slag", "tillegg"), ("fjor_godkjent", "2025-05-20")];
    m.foer(2025, "2025-06-01,Utbytte,-10000\n2025-11-10,Tilleggsutbytte,-5000\n", "84900", &[("Tilleggsutbytte", "vedtatt", ekstra)]);
    uten_svar(&m, 2025);
    let e = kjerne::skriv_config(m.rot(), 2025, Some(0), None).unwrap_err();
    assert!(e.contains("--vedtaksdato") && e.contains("i løpet av 2025"), "{e}");
    kjerne::skriv_config(m.rot(), 2025, Some(0), Some("01.11.2025")).unwrap();
    assert_eq!(utdelinger(&m.config(2025))[0], par(&[("10000", "2025-05-20"), ("5000", "2025-11-01")]));
    assert_eq!(kjerne::config_avvik(m.rot(), 2025), None);
    // Uten protokollen kan én dato ikke gjelde begge.
    fs::remove_file(m.rot().join("2024/protokoll.md")).unwrap();
    let e = kjerne::skriv_config(m.rot(), 2025, Some(0), Some("01.11.2025")).unwrap_err();
    assert!(e.contains("hver sin dato"), "{e}");
}

// --- Tilfeller der oppgaven kunne blitt feil uten at noen fikk vite det ---------------

fn uten_utbytte(aar: i32) -> String {
    format!("{aar}-03-01,Bankgebyr,-100\n")
}

/// En delbetaling som verken er resten av avsetningen eller én eiers del, kan være et nytt utbytte.
#[test]
fn utbetaling_som_ikke_passer_avsetningen_foeres_ikke_uten_aa_spoerre() {
    let spoersmaal = |tekst: &str, belop: &str| {
        let m = med_forslag("2025-05-20");
        fs::create_dir_all(m.rot().join("2025")).unwrap();
        fs::write(m.rot().join("2025/bankeksport.csv"), format!("dato,beskrivelse,belop\n2025-11-10,{tekst},-{belop}\n")).unwrap();
        kjerne::veiviser_naa(m.rot(), 2025).unwrap().neste.filter(|s| s.id != "kontoer").map(|s| s.hjelp.join("\n"))
    };
    for tekst in ["Ekstra utbytte", "Utbytte november", "Overføring Kari Nordmann"] {
        let hjelp = spoersmaal(tekst, "5000").unwrap_or_else(|| panic!("{tekst} ble ført uten å spørre"));
        assert!(hjelp.contains("egen dato"), "{hjelp}");
    }
    assert!(spoersmaal("Ekstrautbytte", "10000").is_some());
    // Alt som står igjen, eller nøyaktig delen til en med 600 eller 400 av 1000 aksjer.
    for (tekst, belop) in [("Utbytte", "10000"), ("Utbytte Kari Nordmann", "6000"), ("Utbytte Ola Nordmann", "4000")] {
        assert!(spoersmaal(tekst, belop).is_none(), "{tekst} {belop}");
    }
}

#[test]
fn flere_vedtak_i_et_aar_foert_for_haand_slaas_ikke_sammen_i_stillhet() {
    let tillegg: Felt = &[("vedtaksdato", "2025-11-01"), ("slag", "tillegg"), ("fjor_godkjent", "2025-05-20")];
    let m = Mappe::ny(SELSKAP);
    m.foer(2025, "2025-06-10,Utbytte juni,-10000\n2025-11-10,Tilleggsutbytte,-5000\n", "85000", &[("Utbytte juni", "vedtatt", VEDTATT_JUNI), ("Tilleggsutbytte", "vedtatt", tillegg)]);
    uten_svar(&m, 2025);
    let e = kjerne::skriv_config(m.rot(), 2025, Some(0), Some("01.06.2025")).unwrap_err();
    assert!(e.contains("flere utbytter"), "{e}");

    // Ett vedtak betalt på to dager er lov, men eieren får vite hva som er antatt.
    let m = Mappe::ny(SELSKAP);
    m.foer(2025, "2025-06-10,Utbytte juni,-10000\n", "90000", &[("Utbytte juni", "vedtatt", VEDTATT_JUNI)]);
    uten_svar(&m, 2025);
    let k = kjerne::skriv_config(m.rot(), 2025, Some(0), Some("01.06.2025")).unwrap();
    assert!(!k.linjer.iter().any(|l| l.contains("ett vedtak")), "{:?}", k.linjer);
    // Datoen huskes for det samme beløpet, og ikke for et annet.
    kjerne::skriv_config(m.rot(), 2025, Some(0), None).unwrap();
    let sti = m.rot().join("2025/config.yaml");
    let gammel = fs::read_to_string(&sti).unwrap();
    let annet = gammel.replace("utbytte_uten_avsetning: 10000", "utbytte_uten_avsetning: 4000");
    assert_ne!(annet, gammel);
    fs::write(&sti, annet).unwrap();
    let e = kjerne::skriv_config(m.rot(), 2025, Some(0), None).unwrap_err();
    assert!(e.contains("--vedtaksdato"), "{e}");
}

/// Møtet er ikke holdt når oppgaven skal leveres: utbyttet hører til året det blir vedtatt.
#[test]
fn moetet_kan_vaere_planlagt_etter_aaret() {
    let m = Mappe::ny(SELSKAP);
    m.foer(2024, &uten_utbytte(2024), "99900", &[("utbytte", "belop", &[("belop", "10000")])]);
    m.foer(2025, &uten_utbytte(2025), "99800", &[]);
    let e = kjerne::skriv_config(m.rot(), 2025, Some(0), None).unwrap_err();
    assert!(e.contains("ikke holdt ennå"), "{e}");
    let k = kjerne::skriv_config(m.rot(), 2025, Some(0), Some("15.01.2026")).unwrap();
    assert_eq!(utdelinger(&m.config(2025))[0], []);
    assert!(k.linjer.iter().any(|l| l.contains("oppgaven for 2026")), "{:?}", k.linjer);
    // Året etter er møtet holdt, en annen dag enn planlagt.
    kjerne::skriv_protokoll(m.rot(), 2024, "2026-01-20").unwrap();
    m.foer(2026, "2026-02-01,Utbytte,-10000\n", "89800", &[]);
    kjerne::skriv_config(m.rot(), 2026, Some(0), None).unwrap();
    assert_eq!(utdelinger(&m.config(2026))[0], par(&[("10000", "2026-01-20")]));
}

#[test]
fn en_oppgitt_dato_som_ikke_brukes_er_en_feil() {
    let m = Mappe::ny(SELSKAP);
    m.foer(2024, &uten_utbytte(2024), "99900", &[("utbytte", "belop", &[("belop", "10000")])]);
    m.foer(2025, &uten_utbytte(2025), "99800", &[]);
    m.foer(2026, "2026-02-01,Utbytte,-10000\n", "89800", &[]);
    let e = kjerne::skriv_config(m.rot(), 2026, Some(0), Some("15.01.2026")).unwrap_err();
    assert!(e.contains("ikke brukt") && e.contains("ekorn protokoll"), "{e}");
    // Uten dato sier Ekorn at den mangler, og ikke at utbyttet er eldre og i orden.
    let k = kjerne::skriv_config(m.rot(), 2026, Some(0), None).unwrap();
    assert!(k.linjer.iter().any(|l| l.contains("2024/protokoll.md mangler")), "{:?}", k.linjer);
    kjerne::skriv_protokoll(m.rot(), 2024, "2026-01-15").unwrap();
    kjerne::skriv_config(m.rot(), 2026, Some(0), None).unwrap();
    assert_eq!(utdelinger(&m.config(2026))[0], par(&[("10000", "2026-01-15")]));
}

/// 10 000 kr foreslått for 2023, og generalforsamlingen holdt først i 2026.
#[test]
fn moete_holdt_to_aar_for_sent() {
    let m = Mappe::ny(SELSKAP);
    m.foer(2023, &uten_utbytte(2023), "99900", &[("utbytte", "belop", &[("belop", "10000")])]);
    kjerne::skriv_protokoll(m.rot(), 2023, "2026-01-15").unwrap();
    m.foer(2024, &uten_utbytte(2024), "99800", &[]);
    let betalt_foer = |linjer: &str, saldo: &str| {
        m.foer(2025, linjer, saldo, &[]);
        let k = kjerne::skriv_config(m.rot(), 2025, Some(0), None);
        fs::remove_file(m.rot().join("2025/regnskap.md")).unwrap();
        fs::remove_file(m.rot().join("2025/svar.yaml")).unwrap();
        k
    };
    let e = betalt_foer("2025-06-01,Utbytte,-10000\n", "89800").unwrap_err();
    assert!(e.contains("§ 8-2"), "{e}");
    let k = betalt_foer(&uten_utbytte(2025), "99700").unwrap();
    assert!(k.linjer.iter().any(|l| l.contains("oppgaven for 2026")) && !k.linjer.iter().any(|l| l.contains("vedtatt før 2025")), "{:?}", k.linjer);
}

/// Et utbytte som alt er oppgitt, får ikke et nytt år fordi protokollen er skrevet om.
#[test]
fn protokoll_skrevet_om_med_senere_dato_gir_ikke_utbyttet_to_ganger() {
    let m = med_forslag("2025-05-20");
    m.foer(2025, &uten_utbytte(2025), "99800", &[]);
    kjerne::skriv_config(m.rot(), 2025, Some(0), None).unwrap();
    kjerne::skriv_protokoll(m.rot(), 2024, "2026-01-15").unwrap();
    m.foer(2026, "2026-02-01,Utbytte,-10000\n", "89800", &[]);
    let e = kjerne::skriv_config(m.rot(), 2026, Some(0), None).unwrap_err();
    assert!(e.contains("2025/config.yaml") && e.contains("20.05.2025"), "{e}");
    // Er den nye datoen riktig, lages 2025 på nytt, og utbyttet flytter til 2026.
    kjerne::skriv_config(m.rot(), 2025, Some(0), None).unwrap();
    assert_eq!(utdelinger(&m.config(2025))[0], []);
    kjerne::skriv_config(m.rot(), 2026, Some(0), None).unwrap();
    assert_eq!(utdelinger(&m.config(2026))[0], par(&[("10000", "2026-01-15")]));
}

/// To like store forslag er to utbytter: at det ene er oppgitt, stopper ikke det andre.
#[test]
fn to_like_store_forslag_forveksles_ikke() {
    let m = Mappe::ny(SELSKAP);
    let forslag: Felt = &[("belop", "10000")];
    m.foer(2023, &uten_utbytte(2023), "99900", &[("utbytte", "belop", forslag)]);
    m.foer(2024, &uten_utbytte(2024), "99800", &[("utbytte", "belop", forslag)]);
    kjerne::skriv_protokoll(m.rot(), 2023, "2026-01-15").unwrap();
    kjerne::skriv_protokoll(m.rot(), 2024, "2025-05-20").unwrap();
    m.foer(2025, &uten_utbytte(2025), "99700", &[]);
    kjerne::skriv_config(m.rot(), 2025, Some(0), None).unwrap();
    assert_eq!(utdelinger(&m.config(2025))[0], par(&[("10000", "2025-05-20")]));
    m.foer(2026, &uten_utbytte(2026), "99600", &[]);
    kjerne::skriv_config(m.rot(), 2026, Some(0), None).unwrap();
    assert_eq!(utdelinger(&m.config(2026))[0], par(&[("10000", "2026-01-15")]));
}

/// Vinduet oppgir aldri en dato, så en husket dato kan ikke stoppe et rettet år.
#[test]
fn en_husket_dato_stopper_ikke_et_aar_som_er_rettet() {
    let m = Mappe::ny(SELSKAP);
    m.foer(2024, &uten_utbytte(2024), "99900", &[("utbytte", "belop", &[("belop", "10000")])]);
    m.foer(2025, "2025-06-10,Utbytte,-10000\n", "89900", &[]);
    kjerne::skriv_config(m.rot(), 2025, Some(0), Some("20.05.2025")).unwrap();
    kjerne::veiviser_angre(m.rot(), 2024, Some("utbytte")).unwrap();
    for aar in [2024, 2025] {
        fs::remove_file(m.rot().join(format!("{aar}/regnskap.md"))).unwrap();
    }
    // Det gamle tallgrunnlaget ligger der ennå når året er rettet.
    let config = m.config(2025);
    fs::remove_file(m.rot().join("2025/config.yaml")).unwrap();
    m.foer(2024, &uten_utbytte(2024), "99900", &[]);
    m.foer(2025, "2025-06-10,Utbytte,-10000\n", "89900", &[("Utbytte", "vedtatt", VEDTATT_JUNI)]);
    fs::write(m.rot().join("2025/config.yaml"), config).unwrap();
    kjerne::skriv_config(m.rot(), 2025, Some(0), None).unwrap();
    assert_eq!(utdelinger(&m.config(2025))[0], par(&[("10000", "2025-06-01")]));
    assert_eq!(kjerne::config_avvik(m.rot(), 2025), None);
}

#[test]
fn fjoraarets_forslag_maa_stemme_med_avsetningen() {
    let m = med_forslag("2025-05-20");
    m.foer(2025, &uten_utbytte(2025), "99800", &[]);
    uten_svar(&m, 2025);
    let sti = m.rot().join("2024/regnskap.md");
    let md = fs::read_to_string(&sti).unwrap();
    let endret: String = md.lines().map(|l| if l.to_lowercase().contains("avsatt for året") { l.replace("10 000", "15 000") } else { l.to_string() } + "\n").collect();
    assert_ne!(endret, md);
    fs::write(&sti, endret).unwrap();
    let e = kjerne::skriv_config(m.rot(), 2025, Some(0), None).unwrap_err();
    assert!(e.contains("15 000 kr") && e.contains("10 000 kr"), "{e}");
}
