//! Lån selskapet gir til et annet selskap: en fordring og ikke en kostnad, på linjen som følger
//! forholdet til låntakeren. Rentene er inntekt. Tallene er syntetiske.

use ekorn_core::spor::{sjekk, Selskap};
use ekorn_core::veiviser::{self as v, Grunnlag, Svar, Svarliste};

/// Selskapet eier hele Fjordheim Teknologi AS, til kostpris 50 000 kr, og kan låne det penger.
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
  bankinnskudd: 300000
  annen_egenkapital: 320000
laantakere:
  - selskap: "Fjordheim Teknologi AS"
    org_nummer: "987654321"
eierposter:
  - selskap: "Fjordheim Teknologi AS"
    org_nummer: "987654321"
    eierandel_prosent: 100
    kostpris: 50000
"#;

/// Lånet på 200 000 kr går ut i februar. Fjordheim betaler 4 000 kr i renter og 20 000 kr i
/// avdrag, og 6 000 kr i renter legges til lånet ved årets slutt.
const BANK_2026: &str = "dato,beskrivelse,belop\n2026-02-01,Overføring Fjordheim Teknologi AS,-200000\n2026-03-31,Gebyr nettbank,-900\n2026-09-30,Renter Fjordheim Teknologi AS,4000\n2026-11-30,Avdrag Fjordheim Teknologi AS,20000\n";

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

const LINJER_2026: Svarene = &[("Overføring Fjordheim", "utlaan:0", &[]), ("Renter Fjordheim", "utlaan_rente:0", &[]), ("Avdrag Fjordheim", "utlaan_ned:0", &[])];

const SVAR_2026: Svarene = &[
    ("fremfoert", "ingen", &[]),
    ("fjor", "ingen", &[]),
    ("kontoer", "nei", &[]),
    ("utenfor_ekorn", "nei", &[]), ("verdifall", "ja", &[]),
    ("utlaan", "oppgi", &[("renter_datter", "6000"), ("saldo_datter", "186000")]),
    ("saldo", "oppgi", &[("belop", "123100")]),
    ("ubetalte", "ingen", &[]),
    ("utbytte", "ingen", &[]),
];

fn med<'a>(svar: Svarene<'a>, id: &'a str, valg: &'a str, felt: &'a [(&'a str, &'a str)]) -> Vec<(&'a str, &'a str, &'a [(&'a str, &'a str)])> {
    svar.iter().map(|s| if s.0 == id { (id, valg, felt) } else { *s }).collect()
}

fn aaret_2026() -> String {
    let mut g = grunnlag(2026, SELSKAP, BANK_2026, None);
    let vv = kjor(&mut g, SVAR_2026, LINJER_2026);
    ferdig(&vv).to_string()
}

#[test]
fn laan_til_datterselskap_er_en_fordring_og_rentene_er_inntekt() {
    let md = aaret_2026();
    let selskap = Selskap::les(SELSKAP).unwrap();
    assert_eq!(sjekk(&md, Some(&selskap)).unwrap().avvik, Vec::<String>::new(), "{md}");
    assert!(rad(&md, "Lån til foretak i samme konsern").contains("186 000"), "{md}");
    assert!(rad(&md, "Bankinnskudd").contains("123 100"), "{md}");
    assert!(rad(&md, "Renteinntekt fra foretak i samme konsern").contains("10 000"), "{md}");
    assert!(rad(&md, "Andre driftskostnader").contains("900"), "{md}");
    // Rentene er fullt skattepliktige: 22 % av 10 000 - 900.
    assert!(rad(&md, "Skattekostnad").contains("2 002"), "{md}");
    assert!(rad(&md, "Betalbar skatt").contains("2 002"), "{md}");
    assert!(md.contains("## Lån til selskap"), "{md}");
    assert!(rad(&md, "Lån til datterselskap 01.01").contains("| 0 |"), "{md}");
    assert!(rad(&md, "Lånt ut til datterselskap i året").contains("200 000"), "{md}");
    assert!(rad(&md, "Nedbetalt av datterselskap i året").contains("20 000"), "{md}");
    assert!(rad(&md, "Renter lagt til lånet til datterselskap").contains("6 000"), "{md}");
    assert!(rad(&md, "**Lån til datterselskap 31.12**").contains("186 000"), "{md}");
    // Loggen viser lånet, rentene og avdraget med forholdet til låntakeren.
    assert!(md.contains("Lån til datterselskap (utbetaling)") && md.contains("Lån til datterselskap (nedbetaling)") && md.contains("Renter på lån til datterselskap"), "{md}");
    // Noten sier hvor mye av fordringene som forfaller senere enn ett år (rskl. § 7-40).
    assert!(md.contains("Fjordheim Teknologi AS") && md.contains("forfaller senere enn ett år"), "{md}");
    // Linjen som bare gjelder når Ekorn ikke fører lån, står ikke ved siden av lånet.
    assert!(!md.contains("| Langsiktige fordringer |"), "{md}");
}

#[test]
fn laaneavtalen_og_renteberegningen_er_paakrevde_bilag() {
    let mut g = grunnlag(2026, SELSKAP, BANK_2026, None);
    let vv = kjor(&mut g, SVAR_2026, LINJER_2026);
    ferdig(&vv);
    let avtale = vv.bilag.iter().find(|b| b.id == "utlaan-avtale").expect("låneavtalen");
    assert!(avtale.paakrevd && avtale.gjelder.contains("Fjordheim Teknologi AS"), "{avtale:?}");
    let renter = vv.bilag.iter().find(|b| b.id == "utlaan-renter").expect("renteberegningen");
    assert!(renter.paakrevd, "{renter:?}");
    // Rentene som kom inn på kontoen, har sitt eget bilag.
    assert!(vv.bilag.iter().any(|b| b.dokument.contains("Renteberegningen eller fakturaen")), "{:?}", vv.bilag.iter().map(|b| &b.dokument).collect::<Vec<_>>());
}

#[test]
fn saldoen_paa_laanet_maa_stemme() {
    let svar = med(SVAR_2026, "utlaan", "oppgi", &[("renter_datter", "6000"), ("saldo_datter", "190000")]);
    let mut g = grunnlag(2026, SELSKAP, BANK_2026, None);
    let vv = kjor(&mut g, &svar, LINJER_2026);
    let s = vv.neste.as_ref().expect("Ekorn spør på nytt");
    assert_eq!(s.id, "utlaan");
    let feil = s.feil.as_deref().expect("svaret avvises");
    assert!(feil.contains("190 000") && !feil.contains("186 000"), "{feil}");
    assert!(vv.regnskap_md.is_none());
}

#[test]
fn et_laan_som_skal_tilbake_innen_ett_aar_stopper_aaret() {
    for valg in ["kortsiktig", "naerstaaende", "tap", "motregning", "annet"] {
        let svar = med(SVAR_2026, "utlaan", valg, &[]);
        let mut g = grunnlag(2026, SELSKAP, BANK_2026, None);
        let vv = kjor(&mut g, &svar, LINJER_2026);
        assert!(vv.utenfor.is_some(), "{valg} skal stoppe året");
        assert!(vv.regnskap_md.is_none(), "{valg}");
    }
}

#[test]
fn en_nedbetaling_stoerre_enn_laanet_er_sperret() {
    let bank = BANK_2026.replace("Avdrag Fjordheim Teknologi AS,20000", "Avdrag Fjordheim Teknologi AS,250000");
    let mut g = grunnlag(2026, SELSKAP, &bank, None);
    let vv = kjor(&mut g, SVAR_2026, &LINJER_2026[..2]);
    let s = vv.neste.as_ref().expect("Ekorn spør om avdraget");
    let sperret = s.valg.iter().find(|v| v.id == "utlaan_ned:0").and_then(|v| v.sperret.clone()).expect("valget er sperret");
    assert!(sperret.contains("200 000") && sperret.contains("250 000"), "{sperret}");
}

/// Én innbetaling kan være både avdrag og renter. Da deles den.
#[test]
fn en_innbetaling_med_baade_avdrag_og_renter_deles() {
    let bank = BANK_2026.replace("2026-09-30,Renter Fjordheim Teknologi AS,4000\n2026-11-30,Avdrag Fjordheim Teknologi AS,20000\n", "2026-11-30,Termin Fjordheim Teknologi AS,24000\n");
    let linjer: Svarene = &[("Overføring Fjordheim", "utlaan:0", &[]), ("Termin Fjordheim", "utlaan_delt:0", &[("renter", "4000")])];
    let mut g = grunnlag(2026, SELSKAP, &bank, None);
    let vv = kjor(&mut g, SVAR_2026, linjer);
    let md = ferdig(&vv);
    assert_eq!(sjekk(md, Some(&Selskap::les(SELSKAP).unwrap())).unwrap().avvik, Vec::<String>::new(), "{md}");
    assert!(rad(md, "Lån til foretak i samme konsern").contains("186 000"), "{md}");
    assert!(rad(md, "Renteinntekt fra foretak i samme konsern").contains("10 000"), "{md}");
    // Rentene kan ikke være større enn innbetalingen.
    let linjer: Svarene = &[("Overføring Fjordheim", "utlaan:0", &[]), ("Termin Fjordheim", "utlaan_delt:0", &[("renter", "30000")])];
    let mut g = grunnlag(2026, SELSKAP, &bank, None);
    let vv = kjor(&mut g, SVAR_2026, linjer);
    assert!(vv.neste.as_ref().is_some_and(|s| s.feil.is_some()), "{:?}", vv.neste.as_ref().map(|s| &s.id));
}

/// Et lån uten renter mellom selskaper med samme eier kan gi skjønnsfastsetting (sktl. § 13-1).
/// Ekorn fører året, og sier fra.
#[test]
fn et_laan_uten_renter_gir_en_merknad() {
    let bank = BANK_2026.replace("2026-09-30,Renter Fjordheim Teknologi AS,4000\n", "");
    let svar = med(SVAR_2026, "utlaan", "oppgi", &[("renter_datter", "0"), ("saldo_datter", "180000")]);
    let svar = svar.iter().map(|s| if s.0 == "saldo" { ("saldo", "oppgi", &[("belop", "119100")][..]) } else { *s }).collect::<Vec<_>>();
    let mut g = grunnlag(2026, SELSKAP, &bank, None);
    let vv = kjor(&mut g, &svar, LINJER_2026);
    ferdig(&vv);
    assert!(vv.merknader.iter().any(|m| m.contains("renter") && m.contains("13-1")), "{:?}", vv.merknader);
    // Med renter står ikke merknaden der.
    let mut g = grunnlag(2026, SELSKAP, BANK_2026, None);
    let vv = kjor(&mut g, SVAR_2026, LINJER_2026);
    assert!(!vv.merknader.iter().any(|m| m.contains("13-1")), "{:?}", vv.merknader);
}

/// Et lån til et selskap som ikke er en eierpost, står under andre langsiktige fordringer, og
/// rentene sammen med de andre finansinntektene.
#[test]
fn laan_til_et_selskap_uten_eierpost_staar_under_andre_langsiktige_fordringer() {
    let selskap = SELSKAP.replace("laantakere:\n  - selskap: \"Fjordheim Teknologi AS\"\n    org_nummer: \"987654321\"", "laantakere:\n  - selskap: \"Nabo Eiendom AS\"\n    org_nummer: \"912345678\"");
    let bank = BANK_2026.replace("Fjordheim Teknologi AS", "Nabo Eiendom AS");
    let linjer: Svarene = &[("Overføring Nabo", "utlaan:0", &[]), ("Renter Nabo", "utlaan_rente:0", &[]), ("Avdrag Nabo", "utlaan_ned:0", &[])];
    let svar = med(SVAR_2026, "utlaan", "oppgi", &[("renter_andre", "6000"), ("saldo_andre", "186000")]);
    let mut g = grunnlag(2026, &selskap, &bank, None);
    let vv = kjor(&mut g, &svar, linjer);
    let md = ferdig(&vv);
    assert_eq!(sjekk(md, Some(&Selskap::les(&selskap).unwrap())).unwrap().avvik, Vec::<String>::new(), "{md}");
    assert!(rad(md, "Andre langsiktige fordringer").contains("186 000"), "{md}");
    assert!(rad(md, "Lån til foretak i samme konsern").contains("| 0 |"), "{md}");
    assert!(rad(md, "Andre finansinntekter").contains("10 000"), "{md}");
    assert!(rad(md, "Renteinntekt fra foretak i samme konsern").contains("| 0 |"), "{md}");
    assert!(rad(md, "**Lån til annet selskap 31.12**").contains("186 000"), "{md}");
}

/// Året etter starter fra fjorårets regnskap: lånet står der. Selskapet låner ut mer, får
/// et avdrag og renter, og resten av rentene legges til lånet.
#[test]
fn aaret_etter_fortsetter_laanet() {
    let fjor = aaret_2026();
    let bank = "dato,beskrivelse,belop\n2027-02-15,Overføring Fjordheim Teknologi AS,-50000\n2027-03-31,Gebyr nettbank,-900\n2027-06-30,Avdrag Fjordheim Teknologi AS,100000\n2027-06-30,Renter Fjordheim Teknologi AS,5000\n2027-08-15,Skatteetaten skatt 2026,-2002\n";
    let linjer: Svarene = &[("Overføring Fjordheim", "utlaan:0", &[]), ("Avdrag Fjordheim", "utlaan_ned:0", &[]), ("Renter Fjordheim", "utlaan_rente:0", &[]), ("Skatteetaten", "skatt", &[])];
    let svar: Svarene = &[
        ("kontoer", "nei", &[]),
        ("utenfor_ekorn", "nei", &[]), ("verdifall", "ja", &[]),
        ("skatteoppgjor", "stemmer", &[]),
        ("utlaan", "oppgi", &[("renter_datter", "4000"), ("saldo_datter", "140000")]),
        ("saldo", "oppgi", &[("belop", "175198")]),
        ("ubetalte", "ingen", &[]),
        ("utbytte", "ingen", &[]),
    ];
    let mut g = grunnlag(2027, SELSKAP, bank, Some(&fjor));
    let vv = kjor(&mut g, svar, linjer);
    let md = ferdig(&vv);
    assert_eq!(sjekk(md, Some(&Selskap::les(SELSKAP).unwrap())).unwrap().avvik, Vec::<String>::new(), "{md}");
    assert!(rad(md, "Lån til foretak i samme konsern").contains("| 140 000 | 186 000 |"), "{md}");
    assert!(rad(md, "Renteinntekt fra foretak i samme konsern").contains("| 9 000 | 10 000 |"), "{md}");
    assert!(rad(md, "Lån til datterselskap 01.01").contains("186 000"), "{md}");
    assert!(rad(md, "Lånt ut til datterselskap i året").contains("50 000"), "{md}");
    assert!(rad(md, "Nedbetalt av datterselskap i året").contains("100 000"), "{md}");
    assert!(rad(md, "Renter lagt til lånet til datterselskap").contains("4 000"), "{md}");
    assert!(rad(md, "Skattekostnad").contains("1 782"), "{md}");
    let fixtur = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/regnskap/regnskap.utlaan.2027.md");
    if std::env::var_os("EKORN_SKRIV_FIXTUR").is_some() {
        std::fs::write(&fixtur, md).unwrap();
    }
    assert!(std::fs::read_to_string(&fixtur).is_ok_and(|f| f == md), "tests/fixtures/regnskap/regnskap.utlaan.2027.md er ikke lenger det veiviseren skriver. Skriv det på nytt med EKORN_SKRIV_FIXTUR=1.");
}

/// Et lån som sto der før selskapet tok i bruk Ekorn, kommer fra selskap.yaml.
#[test]
fn laanet_kan_staa_i_aapningsbalansen_i_selskap_yaml() {
    let selskap = SELSKAP.replace("  bankinnskudd: 300000\n  annen_egenkapital: 320000", "  bankinnskudd: 200000\n  laan_til_foretak_i_samme_konsern: 100000\n  annen_egenkapital: 320000");
    let bank = "dato,beskrivelse,belop\n2026-03-31,Gebyr nettbank,-900\n2026-09-30,Renter Fjordheim Teknologi AS,4000\n";
    let svar = med(SVAR_2026, "utlaan", "oppgi", &[("renter_datter", "0"), ("saldo_datter", "100000")]);
    let svar = svar.iter().map(|s| if s.0 == "saldo" { ("saldo", "oppgi", &[("belop", "203100")][..]) } else { *s }).collect::<Vec<_>>();
    let mut g = grunnlag(2026, &selskap, bank, None);
    let vv = kjor(&mut g, &svar, LINJER_2026);
    let md = ferdig(&vv);
    assert_eq!(sjekk(md, Some(&Selskap::les(&selskap).unwrap())).unwrap().avvik, Vec::<String>::new(), "{md}");
    assert!(rad(md, "Lån til foretak i samme konsern").contains("100 000"), "{md}");
    assert!(rad(md, "Lån til datterselskap 01.01").contains("100 000"), "{md}");
}

/// Uten låntakere i selskap.yaml finnes ikke valgene, og året er som før.
#[test]
fn uten_laantakere_finnes_ikke_valgene_for_utlaan() {
    let selskap = SELSKAP.replace("laantakere:\n  - selskap: \"Fjordheim Teknologi AS\"\n    org_nummer: \"987654321\"\n", "");
    let mut g = grunnlag(2026, &selskap, BANK_2026, None);
    let vv = kjor(&mut g, SVAR_2026, &[]);
    let s = vv.neste.as_ref().expect("Ekorn spør om overføringen");
    assert!(!s.valg.iter().any(|v| v.id.starts_with("utlaan")), "{:?}", s.valg.iter().map(|v| &v.id).collect::<Vec<_>>());
}

/// Står det et lån i åpningsbalansen uten at låntakeren er oppgitt, kan ikke Ekorn vite hvem
/// som betaler.
#[test]
fn et_laan_uten_laantaker_i_selskap_yaml_stopper() {
    let selskap = SELSKAP.replace("laantakere:\n  - selskap: \"Fjordheim Teknologi AS\"\n    org_nummer: \"987654321\"\n", "").replace("  bankinnskudd: 300000\n  annen_egenkapital: 320000", "  bankinnskudd: 200000\n  laan_til_foretak_i_samme_konsern: 100000\n  annen_egenkapital: 320000");
    let g = grunnlag(2026, &selskap, BANK_2026, None);
    let feil = v::kjor(&g).err().expect("veiviseren stopper");
    assert!(feil.contains("laantakere"), "{feil}");
}

/// Er datterselskapet solgt i året, er lånet ikke lenger et lån til et konsernselskap 31.12.
#[test]
fn laan_til_et_datterselskap_som_er_solgt_i_aaret_stopper() {
    let selskap = SELSKAP.replace("    kostpris: 50000\n", "    kostpris: 50000\n    solgt_aar: 2026\n");
    let g = grunnlag(2026, &selskap, BANK_2026, None);
    let feil = v::kjor(&g).err().expect("veiviseren stopper");
    assert!(feil.contains("solgt i 2026") && feil.contains("laantakere"), "{feil}");
}

/// Med 25 millioner kroner eller mer til gode hos låntakeren ved årets slutt skal selskapet
/// levere melding om kontrollerte transaksjoner når låntakeren er nærstående
/// (skatteforvaltningsloven § 8-11). Den lager ikke Ekorn, og året stopper.
#[test]
fn et_laan_paa_25_millioner_eller_mer_stopper_aaret() {
    let bank = "dato,beskrivelse,belop\n2026-03-31,Gebyr nettbank,-900\n2026-09-30,Renter Fjordheim Teknologi AS,4000\n";
    for (laan, stopper) in [(25_000_000, true), (24_999_999, false)] {
        let selskap = SELSKAP.replace("  bankinnskudd: 300000\n  annen_egenkapital: 320000", &format!("  bankinnskudd: 200000\n  laan_til_foretak_i_samme_konsern: {laan}\n  annen_egenkapital: {}", 220_000 + laan));
        let saldo = laan.to_string();
        let felt = [("renter_datter", "0"), ("saldo_datter", saldo.as_str())];
        let svar = med(SVAR_2026, "utlaan", "oppgi", &felt);
        let svar = svar.iter().map(|s| if s.0 == "saldo" { ("saldo", "oppgi", &[("belop", "203100")][..]) } else { *s }).collect::<Vec<_>>();
        let mut g = grunnlag(2026, &selskap, bank, None);
        let vv = kjor(&mut g, &svar, LINJER_2026);
        if stopper {
            let hva = vv.utenfor.as_deref().expect("året stopper");
            assert!(hva.contains("25 millioner") && hva.contains("skatteforvaltningsloven § 8-11"), "{hva}");
            assert!(vv.regnskap_md.is_none());
        } else {
            ferdig(&vv);
        }
    }
}

/// Det samme gjelder når det selskapet har lånt ut, fått tilbake og fått i renter i året, er
/// 10 millioner kroner eller mer til sammen.
#[test]
fn laan_og_renter_for_10_millioner_eller_mer_i_aaret_stopper_aaret() {
    let selskap = SELSKAP.replace("  bankinnskudd: 300000\n  annen_egenkapital: 320000", "  bankinnskudd: 20000000\n  annen_egenkapital: 20020000");
    for (laan, stopper) in [(9_996_000, true), (9_995_999, false)] {
        // Med 4 000 kr i renter er bevegelsene i året 10 000 000 kr, eller én krone under.
        let bank = format!("dato,beskrivelse,belop\n2026-02-01,Overføring Fjordheim Teknologi AS,-{laan}\n2026-03-31,Gebyr nettbank,-900\n2026-09-30,Renter Fjordheim Teknologi AS,4000\n");
        let (saldo, paa_konto) = (laan.to_string(), (20_000_000 - laan - 900 + 4_000).to_string());
        let felt = [("renter_datter", "0"), ("saldo_datter", saldo.as_str())];
        let svar = med(SVAR_2026, "utlaan", "oppgi", &felt);
        let belop = [("belop", paa_konto.as_str())];
        let svar = svar.iter().map(|s| if s.0 == "saldo" { ("saldo", "oppgi", &belop[..]) } else { *s }).collect::<Vec<_>>();
        let mut g = grunnlag(2026, &selskap, &bank, None);
        let vv = kjor(&mut g, &svar, LINJER_2026);
        if stopper {
            let hva = vv.utenfor.as_deref().expect("året stopper");
            assert!(hva.contains("10 millioner") && hva.contains("skatteforvaltningsloven § 8-11"), "{hva}");
            assert!(vv.regnskap_md.is_none());
        } else {
            ferdig(&vv);
        }
    }
}
