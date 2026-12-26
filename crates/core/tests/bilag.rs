//! Bilag: hva som må dokumenteres følger av det som er ført, og filene ligger i
//! `<år>/bilag/` med en liste i `<år>/bilag.yaml` som låsen dekker.

use std::fs;
use std::path::Path;

use ekorn_core::kjerne::{self, Svarutfall};

mod felles;

const SELSKAP: &str = include_str!("../../../selskap.example.yaml");
const BANK: &str = include_str!("../../../bankeksport.example.csv");

fn svar(rot: &Path, valg: &str, felt: &[(&str, &str)]) {
    let s = kjerne::veiviser_naa(rot, 2025).unwrap().neste.expect("et spørsmål venter");
    match felles::forbi_sjekklista(rot, 2025, kjerne::veiviser_svar(rot, 2025, &s, valg, felt).unwrap()) {
        Svarutfall::Lagret(_) => {}
        Svarutfall::Avvist(f) => panic!("avvist: {f}"),
    }
}

fn foert() -> tempfile::TempDir {
    let t = tempfile::tempdir().unwrap();
    let rot = t.path();
    fs::create_dir(rot.join("2025")).unwrap();
    fs::write(rot.join("selskap.yaml"), SELSKAP).unwrap();
    fs::write(rot.join("2025/bankeksport.csv"), BANK.to_string() + "2025-11-03,Faktura 1042 Regnskapshjelp AS,-2500\n").unwrap();
    svar(rot, "ingen", &[]);
    svar(rot, "tall", &[("andre_driftskostnader", "100")]);
    svar(rot, "stemmer", &[]);
    svar(rot, "laan_inn", &[]);
    svar(rot, "vedtatt", &[("vedtaksdato", "2025-06-01"), ("slag", "ordinaert"), ("fjor_godkjent", "2025-06-01")]);
    svar(rot, "kostnad", &[]);
    svar(rot, "nei", &[]);
    svar(rot, "ja", &[]);
    svar(rot, "langsiktig", &[]);
    svar(rot, "oppgi", &[("belop", "64913")]);
    svar(rot, "legg_til", &[("leverandoer", "Revisor AS"), ("fakturadato", "2025-12-15"), ("belop", "6250")]);
    svar(rot, "ferdig", &[]);
    svar(rot, "ingen", &[]);
    assert!(kjerne::veiviser_skriv(rot, 2025, false, "2026-02-01").unwrap().avvik.is_empty());
    t
}

fn krav(rot: &Path) -> Vec<kjerne::Bilagsrad> {
    kjerne::bilag(rot, 2025).unwrap()
}

#[test]
fn kravene_foelger_av_det_som_er_foert() {
    let t = foert();
    let k = krav(t.path());
    let finn = |del: &str| k.iter().find(|r| r.krav.gjelder.contains(del)).unwrap_or_else(|| panic!("mangler {del}: {k:#?}"));
    // Bankgebyrer og renter er dokumentert av bankens egne utskrifter.
    assert!(!k.iter().any(|r| r.krav.gjelder.contains("Gebyr")), "{k:#?}");
    assert!(!k.iter().any(|r| r.krav.gjelder.contains("Renter")), "{k:#?}");
    // En regning som er betalt, og en som står ubetalt, trenger fakturaen.
    let f = finn("Regnskapshjelp");
    assert!(f.krav.paakrevd && f.krav.dokument.contains("Faktura") && f.krav.hvorfor.contains("§ 10"), "{f:#?}");
    let u = finn("Revisor AS");
    assert!(u.krav.paakrevd && u.krav.dokument.contains("Faktura"));
    // Utbytte vedtatt i året trenger protokollen fra den generalforsamlingen.
    let v = finn("Utbytte til aksjonaer");
    assert!(v.krav.paakrevd && v.krav.dokument.contains("Protokoll") && v.krav.dokument.contains("01.06.2025") && v.krav.hvorfor.contains("§ 5-16"), "{v:#?}");
    // Balansen: årsoppgaven fra banken.
    let s = k.iter().find(|r| r.krav.id == "saldo").unwrap();
    assert!(s.krav.paakrevd && s.krav.dokument.contains("Årsoppgave") && s.krav.hvorfor.contains("§ 11"));
    // Lån fra eier: låneavtalen er bilaget for at pengene er gjeld og ikke egenkapital (bokføringsloven § 10).
    let l = finn("Innskudd fra eier");
    assert!(l.krav.paakrevd && l.krav.dokument.contains("Låneavtale") && l.krav.hvorfor.contains("§ 10"), "{l:#?}");
    // Mottatt utbytte: anbefalt, ikke påkrevd.
    assert!(!finn("Fjordheim").krav.paakrevd);
    assert!(k.iter().all(|r| r.filer.is_empty()));
    // Nummereringen er stabil og begynner på 1.
    assert_eq!(k.iter().map(|r| r.nr).collect::<Vec<_>>(), (1..=k.len()).collect::<Vec<_>>());
}

#[test]
fn et_bilag_kopieres_inn_og_staar_i_lista() {
    let t = foert();
    let rot = t.path();
    let kilde = rot.join("Faktura 1042.pdf");
    fs::write(&kilde, b"%PDF-faktura").unwrap();
    let nr = krav(rot).iter().find(|r| r.krav.gjelder.contains("Regnskapshjelp")).unwrap().nr.to_string();
    let k = kjerne::legg_ved_bilag(rot, 2025, &nr, &kilde).unwrap();
    assert!(k.linjer.iter().any(|l| l.contains("Faktura 1042.pdf") && l.contains("2025/bilag/")), "{:?}", k.linjer);
    assert!(kilde.exists(), "originalen røres ikke");
    let rad = krav(rot).into_iter().find(|r| r.krav.gjelder.contains("Regnskapshjelp")).unwrap();
    assert_eq!(rad.filer.len(), 1);
    assert_eq!(fs::read(rot.join("2025/bilag").join(&rad.filer[0])).unwrap(), b"%PDF-faktura");
    assert!(rad.feil.is_none());
    // Lista versjoneres, filene ikke: lista har navn og sjekksum, ikke innhold.
    let liste = fs::read_to_string(rot.join("2025/bilag.yaml")).unwrap();
    assert!(liste.contains("sha256") && liste.contains(&rad.filer[0]), "{liste}");
    // Samme fil en gang til er ikke en feil og gir ikke to bilag.
    kjerne::legg_ved_bilag(rot, 2025, &nr, &kilde).unwrap();
    assert_eq!(krav(rot).into_iter().find(|r| r.krav.gjelder.contains("Regnskapshjelp")).unwrap().filer.len(), 1);
    // En annen fil med samme navn overskriver ikke den første.
    fs::write(&kilde, b"%PDF-en annen").unwrap();
    kjerne::legg_ved_bilag(rot, 2025, &nr, &kilde).unwrap();
    let rad = krav(rot).into_iter().find(|r| r.krav.gjelder.contains("Regnskapshjelp")).unwrap();
    assert_eq!(rad.filer.len(), 2, "{rad:#?}");
    assert_eq!(fs::read(rot.join("2025/bilag").join(&rad.filer[0])).unwrap(), b"%PDF-faktura");
}

#[test]
fn feil_nummer_manglende_fil_og_mappe_avvises() {
    let t = foert();
    let rot = t.path();
    let fil = rot.join("a.pdf");
    fs::write(&fil, b"a").unwrap();
    let e = kjerne::legg_ved_bilag(rot, 2025, "99", &fil).unwrap_err();
    assert!(e.contains("ekorn bilag 2025"), "{e}");
    let e = kjerne::legg_ved_bilag(rot, 2025, "1", &rot.join("finnes-ikke.pdf")).unwrap_err();
    assert!(e.contains("Fant ikke"), "{e}");
    let e = kjerne::legg_ved_bilag(rot, 2025, "1", rot).unwrap_err();
    assert!(e.contains("er en mappe"), "{e}");
    fs::write(rot.join("tom.pdf"), b"").unwrap();
    assert!(kjerne::legg_ved_bilag(rot, 2025, "1", &rot.join("tom.pdf")).unwrap_err().contains("tom"));
    assert!(!rot.join("2025/bilag.yaml").exists());
}

#[test]
fn et_bilag_som_er_endret_eller_borte_vises_som_feil() {
    let t = foert();
    let rot = t.path();
    let fil = rot.join("a.pdf");
    fs::write(&fil, b"a").unwrap();
    kjerne::legg_ved_bilag(rot, 2025, "1", &fil).unwrap();
    let navn = krav(rot)[0].filer[0].clone();
    fs::write(rot.join("2025/bilag").join(&navn), b"endret").unwrap();
    assert!(krav(rot)[0].feil.as_deref().unwrap().contains("endret"), "{:?}", krav(rot)[0]);
    fs::remove_file(rot.join("2025/bilag").join(&navn)).unwrap();
    assert!(krav(rot)[0].feil.as_deref().unwrap().contains("finnes ikke"));
    // Kontrollen sier fra: dokumentasjonen skal ikke endres (bokføringsloven § 10).
    let k = kjerne::kontroller_aar(rot, 2025, "2026-02-01").unwrap();
    assert!(k.avvik.iter().any(|a| a.contains("bilag") && a.contains(&navn)), "{:?}", k.avvik);
}

#[test]
fn laasen_advarer_om_paakrevde_bilag_som_mangler_og_dekker_dem_som_finnes() {
    let t = foert();
    let rot = t.path();
    let mangler = kjerne::foer_laas(rot, 2025, "2026-07-01").unwrap();
    assert!(mangler.iter().any(|m| m.contains("bilag") && m.contains("mangler")), "{mangler:?}");
    let fil = rot.join("a.pdf");
    fs::write(&fil, b"a").unwrap();
    for r in krav(rot).iter().filter(|r| r.krav.paakrevd) {
        kjerne::legg_ved_bilag(rot, 2025, &r.nr.to_string(), &fil).unwrap();
    }
    assert!(!kjerne::foer_laas(rot, 2025, "2026-07-01").unwrap().iter().any(|m| m.contains("bilag")));
    ekorn_core::laas::laas(rot, 2025, "2026-07-01").unwrap();
    let laas = fs::read_to_string(rot.join("2025/laast.json")).unwrap();
    assert!(laas.contains("bilag.yaml") && laas.contains("bilag/"), "{laas}");
    assert!(kjerne::legg_ved_bilag(rot, 2025, "1", &fil).unwrap_err().contains("låst"));
}

#[test]
fn gjennomgangen_viser_bilagene_uten_innholdet() {
    let t = foert();
    let rot = t.path();
    let fil = rot.join("arsoppgave.pdf");
    fs::write(&fil, b"hemmelig innhold").unwrap();
    let nr = krav(rot).iter().find(|r| r.krav.id == "saldo").unwrap().nr.to_string();
    kjerne::legg_ved_bilag(rot, 2025, &nr, &fil).unwrap();
    let g = ekorn_core::gjennomgang::bygg(rot, 2025, "2026-02-01").unwrap().tekst;
    assert!(g.contains("## Bilag") && g.contains("arsoppgave.pdf") && g.contains("mangler"), "{g}");
    assert!(!g.contains("hemmelig innhold"));
}

#[test]
fn et_navn_i_lista_som_peker_ut_av_bilagsmappa_godtas_aldri() {
    let t = foert();
    let rot = t.path();
    fs::write(rot.join("hemmelig.txt"), b"ikke et bilag").unwrap();
    for fil in ["../../hemmelig.txt", "../selskap.yaml", "/etc/passwd", "a/b.pdf", "a\\\\b.pdf", "C:x.pdf", "..", "."] {
        fs::write(rot.join("2025/bilag.yaml"), format!("bilag:\n  - id: \"saldo\"\n    gjelder: \"x\"\n    fil: \"{fil}\"\n    sha256: \"0\"\n")).unwrap();
        let e = kjerne::bilag(rot, 2025).unwrap_err();
        assert!(e.contains("ikke er et filnavn"), "{fil}: {e}");
        assert!(kjerne::fjern_bilag(rot, 2025, fil).is_err(), "{fil}");
        assert!(kjerne::bilag_avvik(rot, 2025).is_err(), "{fil}");
    }
    assert!(rot.join("hemmelig.txt").exists() && rot.join("selskap.yaml").exists());
}

#[test]
fn ankre_og_alias_i_lista_avvises() {
    let t = foert();
    let rot = t.path();
    fs::write(rot.join("2025/bilag.yaml"), "x: &a [1, 2]\nbilag: *a\n").unwrap();
    assert!(kjerne::bilag(rot, 2025).unwrap_err().contains("alias"));
}

#[cfg(unix)]
#[test]
fn en_lenke_i_bilagsmappa_leses_slettes_og_pakkes_aldri() {
    let t = foert();
    let rot = t.path();
    let utenfor = rot.join("utenfor.txt");
    fs::write(&utenfor, b"noe annet").unwrap();
    let fil = rot.join("a.pdf");
    fs::write(&fil, b"a").unwrap();
    kjerne::legg_ved_bilag(rot, 2025, "1", &fil).unwrap();
    let navn = krav(rot)[0].filer[0].clone();
    // Kopien byttes mot en lenke til en fil med samme innhold: den teller ikke som bilaget.
    fs::write(&utenfor, b"a").unwrap();
    fs::remove_file(rot.join("2025/bilag").join(&navn)).unwrap();
    std::os::unix::fs::symlink(&utenfor, rot.join("2025/bilag").join(&navn)).unwrap();
    let rad = &krav(rot)[0];
    assert!(rad.filer.is_empty() && rad.feil.as_deref().unwrap().contains("ikke en vanlig fil"), "{rad:?}");
    assert!(kjerne::fjern_bilag(rot, 2025, &navn).unwrap_err().contains("ikke en vanlig fil"));
    assert!(utenfor.exists());
    let feil = ekorn_core::regnskapsforer::bygg_pakke(rot, 2025, "2026-02-01", false).err().unwrap();
    assert!(feil.contains(&navn) && feil.contains("er en lenke"), "{feil}");
    // En dinglende lenke der et nytt bilag skal skrives, skrives ikke gjennom.
    fs::remove_file(rot.join("2025/bilag").join(&navn)).unwrap();
    kjerne::fjern_bilag(rot, 2025, &navn).unwrap();
    let maal = rot.join("skrevet-gjennom-lenka");
    std::os::unix::fs::symlink(&maal, rot.join("2025/bilag").join(&navn)).unwrap();
    kjerne::legg_ved_bilag(rot, 2025, "1", &fil).unwrap();
    assert!(!maal.exists());
    assert_ne!(krav(rot)[0].filer[0], navn);
}

#[cfg(unix)]
#[test]
fn en_lenke_til_en_noekkel_legges_ikke_ved() {
    let t = foert();
    let rot = t.path();
    let andre = tempfile::tempdir().unwrap();
    for hemmelig in ["nokkel.txt", "lager-signering.txt", "maskinporten_privat.pem", ".env"] {
        let maal = andre.path().join(hemmelig);
        fs::write(&maal, b"AGE-SECRET-KEY-1").unwrap();
        let lenke = rot.join(format!("faktura-{hemmelig}.pdf"));
        std::os::unix::fs::symlink(&maal, &lenke).unwrap();
        let e = kjerne::legg_ved_bilag(rot, 2025, "1", &lenke).unwrap_err();
        assert!(e.contains("nøkkel"), "{hemmelig}: {e}");
    }
    assert!(!rot.join("2025/bilag").exists() || fs::read_dir(rot.join("2025/bilag")).unwrap().next().is_none());
}

#[test]
fn et_bilag_som_byttes_ut_oppdages_ogsaa_naar_det_er_lest_foer() {
    let t = foert();
    let faktura = t.path().join("faktura.pdf");
    fs::write(&faktura, "innhold 1").unwrap();
    let nr = krav(t.path()).iter().find(|r| r.krav.gjelder.contains("Revisor AS")).unwrap().nr;
    kjerne::legg_ved_bilag(t.path(), 2025, &nr.to_string(), &faktura).unwrap();
    let navn = krav(t.path()).into_iter().find(|r| r.nr == nr).unwrap().filer.remove(0);
    let lagt = t.path().join("2025/bilag").join(navn);
    // En fil som har ligget en stund, huskes.
    let gammel = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
    let sett_tid = || fs::File::options().write(true).open(&lagt).unwrap().set_modified(gammel).unwrap();
    sett_tid();
    let feil = |rot: &Path| krav(rot).into_iter().find(|r| r.nr == nr).unwrap().feil;
    assert!(feil(t.path()).is_none() && feil(t.path()).is_none());
    // Like langt innhold, og tidspunktet stilt tilbake. Kontrollen leser alltid på nytt.
    fs::write(&lagt, "innhold 2").unwrap();
    sett_tid();
    #[cfg(unix)]
    assert!(feil(t.path()).is_some());
    assert_eq!(kjerne::bilag_avvik(t.path(), 2025).unwrap().1.len(), 1);
}
