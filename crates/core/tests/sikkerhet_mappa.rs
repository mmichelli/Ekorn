//! En regnskapsmappe som er mottatt fra noen andre (git, en delt mappe, en zip) skal ikke
//! kunne kjøre programmer, få Ekorn til å lese eller skrive utenfor mappa, eller få eieren til
//! å sende inn noe annet enn tallgrunnlaget gir. Alt i testens egne mapper.

use std::fs;
use std::path::Path;

use ekorn_core::kjerne::{self, Sendes, Svarutfall};
use ekorn_core::sending::{maskinporten, Foresporsel, Miljo, Svar, Transport};
use ekorn_core::{laas, regnskapsforer, spor};

mod felles;

const SELSKAP: &str = include_str!("../../../selskap.example.yaml");
const BANK: &str = include_str!("../../../bankeksport.example.csv");
const REGNSKAP: &str = include_str!("../../../tests/fixtures/regnskap/regnskap.2025.md");
const I_DAG: &str = "2026-12-18";

/// Teller kallene og svarer aldri: her skal ingenting komme så langt.
struct Ingen(usize);

impl Transport for Ingen {
    fn send(&mut self, _: &Foresporsel) -> Result<Svar, String> {
        self.0 += 1;
        Err("ingen svar".into())
    }
}

fn klient() -> maskinporten::Klientdata {
    maskinporten::Klientdata { klient_id: "k".into(), kid: "kid".into(), privat_pem: maskinporten::ny_noekkel(2048).unwrap().privat_pem }
}

fn svar(rot: &Path, valg: &str, felt: &[(&str, &str)]) {
    let s = kjerne::veiviser_naa(rot, 2025).unwrap().neste.expect("et spørsmål venter");
    if let Svarutfall::Avvist(f) = felles::forbi_sjekklista(rot, 2025, kjerne::veiviser_svar(rot, 2025, &s, valg, felt).unwrap()) {
        panic!("avvist: {f}");
    }
}

fn grunnlag(rot: &Path) {
    fs::create_dir_all(rot.join("2025")).unwrap();
    fs::write(rot.join("selskap.yaml"), SELSKAP).unwrap();
    fs::write(rot.join("2025/bankeksport.csv"), BANK).unwrap();
}

/// Et år ført med veiviseren, med protokoll, tallgrunnlag og filer til myndighetene.
fn klart_aar(rot: &Path) {
    grunnlag(rot);
    svar(rot, "ingen", &[]);
    svar(rot, "tall", &[("andre_driftskostnader", "100")]);
    svar(rot, "stemmer", &[]);
    svar(rot, "laan_inn", &[]);
    svar(rot, "vedtatt", &[("vedtaksdato", "2025-06-01"), ("slag", "ordinaert"), ("fjor_godkjent", "2025-06-01")]);
    svar(rot, "nei", &[]);
    svar(rot, "ja", &[]);
    svar(rot, "langsiktig", &[]);
    svar(rot, "oppgi", &[("belop", "67413")]);
    svar(rot, "ingen", &[]);
    svar(rot, "ingen", &[]);
    assert!(kjerne::veiviser_skriv(rot, 2025, false, "2026-02-01").unwrap().avvik.is_empty());
    kjerne::skriv_protokoll(rot, 2025, "20.05.2026").unwrap();
    kjerne::skriv_config(rot, 2025, Some(5_000_000), None).unwrap();
    let k = kjerne::skriv_innsending(rot, 2025, None, Some(12345), I_DAG).unwrap();
    assert!(k.avvik.is_empty(), "{:?}", k.avvik);
}

// ---------------------------------------------------------------------------------------
// 1. Git i en mottatt mappe.

fn git(rot: &Path, args: &[&str]) -> bool {
    std::process::Command::new("git").arg("-C").arg(rot).args(args).env("HOME", rot).env("GIT_AUTHOR_NAME", "t").env("GIT_AUTHOR_EMAIL", "t@t").env("GIT_COMMITTER_NAME", "t").env("GIT_COMMITTER_EMAIL", "t@t").output().is_ok_and(|o| o.status.success())
}

/// Et låst år i git, og et program som bare lager fila `kjoert`.
#[cfg(unix)]
fn laast_i_git() -> Option<(tempfile::TempDir, std::path::PathBuf, String)> {
    use std::os::unix::fs::PermissionsExt;
    let t = tempfile::tempdir().unwrap();
    let rot = t.path().join("selskap");
    fs::create_dir_all(rot.join("2025")).unwrap();
    fs::write(rot.join("2025/regnskap.md"), REGNSKAP).unwrap();
    laas::laas(&rot, 2025, I_DAG).unwrap();
    if !git(&rot, &["init", "-q"]) {
        return None;
    }
    let skript = t.path().join("ondt.sh");
    fs::write(&skript, format!("#!/bin/sh\ntouch '{}'\ncat 2>/dev/null </dev/null\nexit 1\n", t.path().join("kjoert").display())).unwrap();
    fs::set_permissions(&skript, fs::Permissions::from_mode(0o755)).unwrap();
    let s = skript.display().to_string();
    Some((t, rot, s))
}

#[cfg(unix)]
#[test]
fn git_oppsettet_i_mappa_kjoerer_ingenting() {
    let Some((t, rot, ondt)) = laast_i_git() else { return };
    fs::write(rot.join(".gitattributes"), "* diff=ondt filter=ondt\n").unwrap();
    assert!(git(&rot, &["add", "-A"]) && git(&rot, &["commit", "-qm", "2025"]) && git(&rot, &["tag", "innsendt/2025"]));
    for (k, v) in [("core.fsmonitor", ondt.as_str()), ("diff.ondt.textconv", &ondt), ("diff.ondt.command", &ondt), ("diff.external", &ondt), ("filter.ondt.clean", &ondt), ("filter.ondt.smudge", &ondt), ("core.pager", &ondt), ("core.sshCommand", &ondt), ("gpg.program", &ondt), ("log.showSignature", "true")] {
        assert!(git(&rot, &["config", k, v]), "{k}");
    }
    laas::kontroller(&rot, false);
    ekorn_core::doktor::sjekk(&rot, "", ekorn_core::i_dag());
    assert!(!t.path().join("kjoert").exists(), "oppsettet i mappa kjørte et program");
}

#[cfg(unix)]
#[test]
fn et_objekt_som_mangler_hentes_ikke_fra_en_fjernlager() {
    let Some((t, rot, ondt)) = laast_i_git() else { return };
    assert!(git(&rot, &["add", "-A"]) && git(&rot, &["commit", "-qm", "2025"]) && git(&rot, &["tag", "innsendt/2025"]));
    // Alt utenom taggen er borte, og fjernlageret «har» det: git henter det som mangler selv.
    for (k, v) in [("core.repositoryformatversion", "1"), ("extensions.partialClone", "origin"), ("remote.origin.url", "."), ("remote.origin.promisor", "true"), ("remote.origin.uploadpack", ondt.as_str()), ("protocol.allow", "always"), ("protocol.file.allow", "always")] {
        assert!(git(&rot, &["config", k, v]), "{k}");
    }
    let hode = fs::read_to_string(rot.join(".git/refs/tags/innsendt/2025")).unwrap();
    for d in fs::read_dir(rot.join(".git/objects")).unwrap().flatten().filter(|d| d.file_name().len() == 2) {
        for f in fs::read_dir(d.path()).unwrap().flatten() {
            if format!("{}{}", d.file_name().to_string_lossy(), f.file_name().to_string_lossy()) != hode.trim() {
                let _ = fs::remove_file(f.path());
            }
        }
    }
    laas::kontroller(&rot, false);
    ekorn_core::doktor::sjekk(&rot, "", ekorn_core::i_dag());
    assert!(!t.path().join("kjoert").exists(), "git hentet objektet og kjørte et program");
}

// ---------------------------------------------------------------------------------------
// 2. Ingenting skrives gjennom en lenke.

#[cfg(unix)]
mod lenker {
    use super::*;
    use std::os::unix::fs::symlink;

    /// Bytter `sti` i mappa med en lenke til `ute/<navn>`, som får innholdet fila hadde.
    fn bytt(rot: &Path, sti: &str, ute: &Path) -> std::path::PathBuf {
        let (fra, til) = (rot.join(sti), ute.join(Path::new(sti).file_name().unwrap()));
        fs::rename(&fra, &til).unwrap();
        symlink(&til, &fra).unwrap();
        til
    }

    #[test]
    fn svar_yaml_som_lenke_skrives_ikke() {
        let t = tempfile::tempdir().unwrap();
        let rot = t.path().join("selskap");
        grunnlag(&rot);
        let ute = t.path().join("bash_profile");
        fs::write(&ute, "# min\n").unwrap();
        let s = kjerne::veiviser_naa(&rot, 2025).unwrap().neste.unwrap();
        symlink(&ute, rot.join("2025/svar.yaml")).unwrap();
        let feil = kjerne::veiviser_svar(&rot, 2025, &s, "ingen", &[]).unwrap_err();
        assert!(feil.contains("2025/svar.yaml") && feil.contains("er en lenke"), "{feil}");
        assert_eq!(fs::read_to_string(&ute).unwrap(), "# min\n");
    }

    #[test]
    fn ingen_av_filene_ekorn_skriver_foelger_en_lenke() {
        for sti in ["2025/regnskap.md", "2025/spesifikasjoner.md", "2025/saf-t.xml", "2025/protokoll.md", "2025/config.yaml", "2025/svar.yaml", "2025/innsending", "2025", "2025/innsending/grunnlag.txt", "2025/innsending/aarsregnskap_2025_123456789_hovedskjema.xml", "selskap.yaml"] {
            let t = tempfile::tempdir().unwrap();
            let (rot, ute) = (t.path().join("selskap"), t.path().join("ute"));
            fs::create_dir_all(&rot).unwrap();
            fs::create_dir_all(&ute).unwrap();
            klart_aar(&rot);
            let til = bytt(&rot, sti, &ute);
            let innhold = |p: &Path| -> Vec<(String, Vec<u8>)> {
                if p.is_dir() { laas_filer(p) } else { vec![(String::new(), fs::read(p).unwrap())] }
            };
            let foer = innhold(&til);
            let alt = [
                kjerne::veiviser_skriv(&rot, 2025, true, I_DAG).err(),
                kjerne::skriv_protokoll(&rot, 2025, "21.05.2026").err(),
                kjerne::skriv_config(&rot, 2025, Some(1), None).err(),
                kjerne::skriv_innsending(&rot, 2025, None, None, I_DAG).err(),
                laas::laas(&rot, 2025, I_DAG).err(),
            ];
            for (i, f) in alt.iter().enumerate() {
                assert!(f.as_ref().is_some_and(|f| f.contains("er en lenke")), "{sti} {i}: {f:?}");
            }
            let _ = kjerne::kontroller_aar(&rot, 2025, I_DAG);
            assert_eq!(innhold(&til), foer, "{sti}: noe ble skrevet gjennom lenka");
            assert!(fs::symlink_metadata(rot.join(sti)).unwrap().is_symlink(), "{sti}: lenka står som den sto");
            assert!(kjerne::status(&rot, 2025).neste.is_some_and(|n| n.contains("er en lenke")), "{sti}: status sier fra");
        }
    }

    fn laas_filer(m: &Path) -> Vec<(String, Vec<u8>)> {
        let mut ut = Vec::new();
        for e in fs::read_dir(m).unwrap().flatten() {
            if e.path().is_dir() {
                ut.extend(laas_filer(&e.path()));
            } else {
                ut.push((e.path().display().to_string(), fs::read(e.path()).unwrap()));
            }
        }
        ut.sort();
        ut
    }

    #[test]
    fn loggen_kalenderen_bankfila_og_svaret_fra_regnskapsfoereren_foelger_ikke_lenker() {
        let t = tempfile::tempdir().unwrap();
        let (rot, ute) = (t.path().join("selskap"), t.path().join("ute"));
        fs::create_dir_all(&ute).unwrap();
        grunnlag(&rot);
        let maal = ute.join("maal");
        // En lenke til noe som ikke finnes ennå, ville laget fila.
        symlink(&maal, rot.join("frister.ics")).unwrap();
        assert!(kjerne::skriv_kalender(&rot, &rot.join("frister.ics"), ekorn_core::i_dag()).is_err());
        symlink(&maal, rot.join("gjennomgang.md")).unwrap();
        assert!(kjerne::skriv_gjennomgang(&rot, 2025, &rot.join("gjennomgang.md"), I_DAG).is_err());
        fs::create_dir(rot.join("logg")).unwrap();
        symlink(&maal, rot.join("logg/ekorn.jsonl")).unwrap();
        assert!(ekorn_core::logg::foer(&rot, "x", None, &ekorn_core::logg::Utfall::Ok, &[], &[]).unwrap_err().contains("er en lenke"));
        symlink(&maal, rot.join("2025/regnskapsforer.yaml")).unwrap();
        let fil = ute.join("svar.yaml");
        fs::write(&fil, "aar: 2025\nmerknader: []\n").unwrap();
        assert!(regnskapsforer::legg_inn(&rot, 2025, &fil).is_err());
        fs::write(ute.join("bank.csv"), BANK).unwrap();
        fs::remove_file(rot.join("2025/bankeksport.csv")).unwrap();
        symlink(&maal, rot.join("2025/bankeksport.csv")).unwrap();
        assert!(kjerne::veiviser_hent_bankfil(&rot, 2025, &ute.join("bank.csv")).is_err());
        assert!(!maal.exists(), "noe ble skrevet utenfor regnskapsmappa");
    }

    #[test]
    fn regnskapsmappa_kan_selv_vaere_en_lenke() {
        let t = tempfile::tempdir().unwrap();
        let ekte = t.path().join("disk/selskap");
        fs::create_dir_all(&ekte).unwrap();
        symlink(t.path().join("disk"), t.path().join("Dokumenter")).unwrap();
        symlink(&ekte, t.path().join("snarvei")).unwrap();
        klart_aar(&t.path().join("Dokumenter/selskap"));
        let rot = t.path().join("snarvei");
        kjerne::skriv_protokoll(&rot, 2025, "21.05.2026").unwrap();
        kjerne::skriv_innsending(&rot, 2025, None, Some(12345), I_DAG).unwrap();
        assert!(kjerne::kontroller_aar(&rot, 2025, I_DAG).unwrap().avvik.is_empty());
        laas::laas(&rot, 2025, I_DAG).unwrap();
        assert_eq!(laas::kontroller(&rot, false).0, Vec::<String>::new());
    }

    // -----------------------------------------------------------------------------------
    // 3. Lenker blir ikke med i pakken, låsen eller kopien.

    #[test]
    fn en_bilagsmappe_som_er_en_lenke_blir_ikke_med_til_regnskapsfoereren() {
        let t = tempfile::tempdir().unwrap();
        let (rot, ute) = (t.path().join("selskap"), t.path().join("konfig"));
        fs::create_dir_all(&rot).unwrap();
        fs::create_dir_all(&ute).unwrap();
        klart_aar(&rot);
        fs::write(ute.join("nokkel.txt"), "HEMMELIG").unwrap();
        symlink(&ute, rot.join("2025/bilag")).unwrap();
        let feil = regnskapsforer::bygg_pakke(&rot, 2025, I_DAG, false).err().expect("pakken lages ikke");
        assert!(feil.contains("2025/bilag er en lenke"), "{feil}");
        let feil = laas::laas(&rot, 2025, I_DAG).unwrap_err();
        assert!(feil.contains("2025/bilag er en lenke"), "{feil}");
        fs::write(rot.join("2025/bilag.yaml"), "bilag:\n  - id: \"x\"\n    gjelder: \"x\"\n    fil: \"nokkel.txt\"\n    sha256: \"x\"\n").unwrap();
        assert!(kjerne::fjern_bilag(&rot, 2025, "nokkel.txt").unwrap_err().contains("er en lenke"));
        assert!(ute.join("nokkel.txt").exists(), "fila bak lenka er ikke slettet");
    }

    #[test]
    fn en_lenke_i_et_laast_aar_er_et_funn_og_blir_ikke_med_i_kopien() {
        let t = tempfile::tempdir().unwrap();
        let rot = t.path().join("selskap");
        fs::create_dir_all(rot.join("2025/bilag")).unwrap();
        fs::write(rot.join("2025/regnskap.md"), REGNSKAP).unwrap();
        fs::write(rot.join("2025/bilag/01 avtale.pdf"), "avtale").unwrap();
        laas::laas(&rot, 2025, I_DAG).unwrap();
        // Samme innhold bak en lenke er likevel ikke fila som ble låst.
        fs::rename(rot.join("2025/bilag/01 avtale.pdf"), t.path().join("avtale.pdf")).unwrap();
        symlink(t.path().join("avtale.pdf"), rot.join("2025/bilag/01 avtale.pdf")).unwrap();
        let (funn, _) = laas::kontroller(&rot, false);
        assert!(funn.iter().any(|f| f.contains("2025/bilag/01 avtale.pdf er en lenke")), "{funn:?}");
        let oppsett = ekorn_core::lager::Oppsett { mappe: t.path().join("konfig"), nokkel: t.path().join("konfig/nokkel.txt") };
        ekorn_core::sikre::ny_nokkel(&rot, &oppsett, I_DAG).unwrap();
        let feil = ekorn_core::sikre::sikre(&rot, &oppsett, 2025, &t.path().join("kopi"), I_DAG).unwrap_err();
        assert!(feil.contains("er en lenke"), "{feil}");
    }

    /// Lista over kopiene, mottakerne og kvitteringene skrives heller ikke gjennom en lenke.
    #[test]
    fn det_kopiene_legger_i_mappa_foelger_ikke_lenker() {
        use ekorn_core::{mottakere, sikre};
        let t = tempfile::tempdir().unwrap();
        let (rot, ute) = (t.path().join("selskap"), t.path().join("ute"));
        fs::create_dir_all(rot.join("2025")).unwrap();
        fs::create_dir_all(&ute).unwrap();
        fs::write(rot.join("2025/regnskap.md"), REGNSKAP).unwrap();
        laas::laas(&rot, 2025, I_DAG).unwrap();
        let oppsett = ekorn_core::lager::Oppsett { mappe: t.path().join("konfig"), nokkel: t.path().join("konfig/nokkel.txt") };
        let maal = ute.join("maal");
        symlink(&maal, rot.join("mottakere.txt")).unwrap();
        assert!(sikre::ny_nokkel(&rot, &oppsett, I_DAG).is_err());
        fs::remove_file(rot.join("mottakere.txt")).unwrap();
        let nokkel = mottakere::eier(&oppsett).unwrap();
        symlink(&maal, rot.join("mottakere.txt.sig")).unwrap();
        assert!(mottakere::legg_til(&rot, &oppsett, &nokkel, "eier").unwrap_err().contains("er en lenke"));
        fs::remove_file(rot.join("mottakere.txt.sig")).unwrap();
        mottakere::godkjenn(&rot, &oppsett, &mottakere::avtrykk(&rot)).unwrap();
        // Kvitteringene ligger i sikring/.
        symlink(&ute, rot.join("sikring")).unwrap();
        assert!(sikre::sikre(&rot, &oppsett, 2025, &t.path().join("kopi"), I_DAG).unwrap_err().contains("er en lenke"));
        assert_eq!(fs::read_dir(&ute).unwrap().count(), 0, "noe ble skrevet utenfor regnskapsmappa");
    }

    /// Første linje i en fil bak en lenke skal ikke komme fram i en feilmelding.
    #[test]
    fn en_bankfil_som_er_en_lenke_leses_ikke() {
        let t = tempfile::tempdir().unwrap();
        let rot = t.path().join("selskap");
        grunnlag(&rot);
        fs::write(t.path().join("hemmelig"), "AGE-SECRET-KEY-1ABC\n").unwrap();
        fs::remove_file(rot.join("2025/bankeksport.csv")).unwrap();
        symlink(t.path().join("hemmelig"), rot.join("2025/bankeksport.csv")).unwrap();
        let feil = kjerne::veiviser_naa(&rot, 2025).unwrap_err();
        assert!(feil.contains("2025/bankeksport.csv er en lenke") && !feil.to_lowercase().contains("age-secret"), "{feil}");
    }
}

// ---------------------------------------------------------------------------------------
// 4. Bare det tallgrunnlaget gir, sendes.

#[test]
fn en_endret_fil_i_innsending_sendes_ikke() {
    let t = tempfile::tempdir().unwrap();
    let rot = t.path();
    klart_aar(rot);
    let mappe = rot.join("2025/innsending");
    let base = "2025_123456789";
    for (hva, fil, fra, til) in [
        (Sendes::Aksjonaerregister, format!("aksjonaerregister_{base}_hovedskjema.xml"), "123456789", "987654325"),
        (Sendes::Aksjonaerregister, format!("aksjonaerregister_{base}_underskjema_1.xml"), "10000", "20000"),
        (Sendes::Aarsregnskap, format!("aarsregnskap_{base}_hovedskjema.xml"), "2026-05-20", "2026-05-19"),
        (Sendes::Aarsregnskap, format!("aarsregnskap_{base}_underskjema.xml"), "<aarets ", "<aarets  "),
        (Sendes::Aarsregnskap, format!("aarsregnskap_{base}_aksjenote.pdf"), "%", "%%"),
    ] {
        let sti = mappe.join(&fil);
        let ekte = fs::read_to_string(&sti).unwrap();
        assert!(ekte.contains(fra), "{fil} har ikke {fra}");
        fs::write(&sti, ekte.replacen(fra, til, 1)).unwrap();
        let mut o = Ingen(0);
        let feil = kjerne::kan_sendes(rot, 2025, hva, Miljo::Test).unwrap_err();
        assert!(feil.contains(&fil) && feil.contains("ekorn innsending 2025") && feil.contains("Ingenting er sendt"), "{feil}");
        assert!(kjerne::send(rot, 2025, hva, "send", "", &klient(), Miljo::Test, &mut o).is_err());
        assert_eq!(o.0, 0);
        // `ekorn sjekk` viser det også.
        assert!(kjerne::kontroller_aar(rot, 2025, I_DAG).unwrap().avvik.iter().any(|a| a.contains(&fil)));
        fs::write(&sti, &ekte).unwrap();
        assert!(kjerne::kan_sendes(rot, 2025, hva, Miljo::Test).is_ok());
    }
    // Filene til skattemeldingen kan eieren levere selv i Altinn: de kontrolleres også.
    let fil = format!("skattemelding_{base}_naeringsspesifikasjon.xml");
    let ekte = fs::read_to_string(mappe.join(&fil)).unwrap();
    fs::write(mappe.join(&fil), ekte.replace("12345", "12346") + "<!-- -->").unwrap();
    assert!(kjerne::innsending_avvik(rot, 2025).is_some_and(|a| a.contains(&fil)));
    fs::write(mappe.join(&fil), &ekte).unwrap();
    // Et underskjema for en aksjonær som ikke finnes i tallgrunnlaget.
    let ekstra = mappe.join(format!("aksjonaerregister_{base}_underskjema_2.xml"));
    fs::copy(mappe.join(format!("aksjonaerregister_{base}_underskjema_1.xml")), &ekstra).unwrap();
    assert!(kjerne::kan_sendes(rot, 2025, Sendes::Aksjonaerregister, Miljo::Test).unwrap_err().contains("underskjema_2.xml"));
    fs::remove_file(&ekstra).unwrap();
    assert_eq!(kjerne::innsending_avvik(rot, 2025), None);
}

// ---------------------------------------------------------------------------------------
// 5. Merket i config.yaml.

#[test]
fn tallgrunnlaget_kontrolleres_ogsaa_uten_merket_fra_ekorn() {
    let t = tempfile::tempdir().unwrap();
    let rot = t.path();
    klart_aar(rot);
    let sti = rot.join("2025/config.yaml");
    let ekte = fs::read_to_string(&sti).unwrap();
    let uten_merke: String = ekte.lines().filter(|l| !l.starts_with('#')).map(|l| format!("{l}\n")).collect();
    fs::write(&sti, &uten_merke).unwrap();
    assert!(kjerne::config_avvik(rot, 2025).unwrap().contains("ekorn config 2025"));
    fs::write(&sti, uten_merke.replace("12350", "2350")).unwrap();
    assert!(kjerne::config_avvik(rot, 2025).is_some());
    assert!(kjerne::kan_sendes(rot, 2025, Sendes::Skattemelding, Miljo::Test).is_err());
}

/// Uten merket fra veiviseren ble regnskapet før tatt for å være ført for hånd, og ingen
/// sammenlignet det med svarene.
#[test]
fn et_regnskap_uten_merket_sammenlignes_ikke_i_stillhet_naar_svarene_finnes() {
    let t = tempfile::tempdir().unwrap();
    let rot = t.path();
    klart_aar(rot);
    let sti = rot.join("2025/regnskap.md");
    let ekte = fs::read_to_string(&sti).unwrap();
    assert_eq!(kjerne::veiviser_avvik(rot, 2025, &ekte), None);
    let uten: String = ekte.lines().filter(|l| !l.contains(kjerne::VEIVISERMERKE)).map(|l| format!("{l}\n")).collect();
    fs::write(&sti, &uten).unwrap();
    let grunn = kjerne::veiviser_avvik(rot, 2025, &uten).unwrap();
    assert!(grunn.contains("2025/svar.yaml") && grunn.contains("ekorn foer 2025 --skriv --overskriv"), "{grunn}");
    assert!(kjerne::kan_sendes(rot, 2025, Sendes::Aarsregnskap, Miljo::Test).unwrap_err().contains("svar.yaml"));
    assert!(kjerne::foer_laas(rot, 2025, I_DAG).unwrap_err().contains("svar.yaml"));
    assert!(kjerne::skriv_config(rot, 2025, Some(5_000_000), None).unwrap_err().contains("svar.yaml"));
    // En svarfil som ikke kan leses, er ikke det samme som ingen svar.
    let svar = fs::read_to_string(rot.join("2025/svar.yaml")).unwrap();
    fs::write(rot.join("2025/svar.yaml"), "svar: [").unwrap();
    assert!(kjerne::veiviser_avvik(rot, 2025, &uten).is_some());
    // Kommandoen i meldinga retter det.
    fs::write(rot.join("2025/svar.yaml"), svar).unwrap();
    kjerne::veiviser_skriv(rot, 2025, true, I_DAG).unwrap();
    assert_eq!(fs::read_to_string(&sti).unwrap(), ekte);
    assert_eq!(kjerne::veiviser_avvik(rot, 2025, &ekte), None);
    // Er svarene også borte, ser det ut som et år ført for hånd: da får eieren vite det først.
    fs::write(&sti, &uten).unwrap();
    fs::remove_file(rot.join("2025/svar.yaml")).unwrap();
    assert_eq!(kjerne::veiviser_avvik(rot, 2025, &uten), None);
    assert!(kjerne::foer_laas(rot, 2025, I_DAG).unwrap().iter().any(|l| l.contains("ført for hånd")));
    assert!(kjerne::kan_sendes(rot, 2025, Sendes::Aarsregnskap, Miljo::Test).unwrap().linjer.iter().any(|l| l.contains("ført for hånd")));
}

/// `bokforing`-skillen: regnskapet er ført for hånd, og `ekorn config` lager tallgrunnlaget.
#[test]
fn et_regnskap_foert_for_haand_faar_tallgrunnlag_og_filer_som_foer() {
    let t = tempfile::tempdir().unwrap();
    let rot = t.path();
    klart_aar(rot);
    let md = fs::read_to_string(rot.join("2025/regnskap.md")).unwrap();
    let for_haand: String = md.lines().filter(|l| !l.contains(kjerne::VEIVISERMERKE)).map(|l| format!("{l}\n")).collect();
    assert_ne!(md, for_haand);
    let protokoll = fs::read_to_string(rot.join("2025/protokoll.md")).unwrap().replace("Ekorn", "eieren");
    fs::remove_dir_all(rot.join("2025")).unwrap();
    fs::create_dir(rot.join("2025")).unwrap();
    fs::write(rot.join("2025/regnskap.md"), for_haand).unwrap();
    assert!(kjerne::kontroller_aar(rot, 2025, I_DAG).unwrap().avvik.is_empty());
    fs::write(rot.join("2025/protokoll.md"), protokoll).unwrap();
    kjerne::skriv_config(rot, 2025, Some(5_000_000), Some("2025-06-01")).unwrap();
    assert_eq!(kjerne::config_avvik(rot, 2025), None);
    assert!(kjerne::skriv_innsending(rot, 2025, None, None, I_DAG).unwrap().avvik.is_empty());
    assert!(kjerne::kan_sendes(rot, 2025, Sendes::Aarsregnskap, Miljo::Test).is_ok());
}

// ---------------------------------------------------------------------------------------
// 9. Beløp, tegn og regneark.

#[test]
fn et_beloep_som_er_for_stort_i_selskap_yaml_gir_en_feil() {
    for tall in ["92233720368547760", "9223372036854775807", "\"99999999999999999999999999999999999999999999\"", "-92233720368547760"] {
        let feil = spor::Selskap::les(&SELSKAP.replace("aksjekapital: 30000", &format!("aksjekapital: {tall}"))).unwrap_err();
        assert!(feil.contains("større enn Ekorn regner med"), "{tall}: {feil}");
    }
    assert!(spor::Selskap::les(SELSKAP).is_ok());
}

#[test]
fn bankeksporten_i_pakken_har_en_utgave_som_er_trygg_i_et_regneark() {
    let t = tempfile::tempdir().unwrap();
    let rot = t.path();
    klart_aar(rot);
    let bank = BANK.replace("Gebyr kontohold", "=HYPERLINK(1)");
    assert_ne!(bank, BANK);
    fs::write(rot.join("2025/bankeksport.csv"), &bank).unwrap();
    let p = regnskapsforer::bygg_pakke(rot, 2025, I_DAG, false).unwrap();
    let fil = |n: &str| String::from_utf8(p.filer.iter().find(|(f, _)| f == n).unwrap_or_else(|| panic!("mangler {n}")).1.clone()).unwrap();
    assert_eq!(fil("bankeksport.csv"), bank, "bilaget fra banken er urørt");
    let trygg = fil("bankeksport-regneark.csv");
    assert!(trygg.contains(";'=HYPERLINK(1);") && !trygg.contains(";=HYPERLINK"), "{trygg}");
    assert!(fil("README.md").contains("bankeksport-regneark.csv"));
}

// ---------------------------------------------------------------------------------------
// En mappe fra en eldre Ekorn virker som før.

#[test]
fn et_aar_fra_en_eldre_utgave_kan_kontrolleres_sendes_og_laases() {
    let t = tempfile::tempdir().unwrap();
    let rot = t.path();
    klart_aar(rot);
    // Protokollen slik Ekorn 1.5.0 skrev den for det samme året, med kontrollkoden den fikk.
    let sti = rot.join("2025/protokoll.md");
    let (over, _) = fs::read_to_string(&sti).unwrap().replace(env!("CARGO_PKG_VERSION"), "1.5.0").rsplit_once("*Kontrollkode ").map(|(o, k)| (o.to_string(), k.to_string())).unwrap();
    fs::write(&sti, format!("{over}*Kontrollkode f17b7e8d624f*\n")).unwrap();
    assert_eq!(ekorn_core::dokumenter::protokoll_uroert(&fs::read_to_string(&sti).unwrap()), Some(true), "koden hører til protokollen fra 1.5.0");
    assert_eq!(kjerne::protokoll_avvik(rot, 2025), None);
    assert!(kjerne::kontroller_aar(rot, 2025, I_DAG).unwrap().avvik.is_empty());
    assert!(kjerne::kan_sendes(rot, 2025, Sendes::Aarsregnskap, Miljo::Test).is_ok());
    // En annen styreleder i selskap.yaml er fortsatt et avvik.
    fs::write(rot.join("selskap.yaml"), SELSKAP.replace("Kari Nordmann", "Ola Nordmann")).unwrap();
    assert!(kjerne::protokoll_avvik(rot, 2025).is_some());
    fs::write(rot.join("selskap.yaml"), SELSKAP).unwrap();
    laas::laas(rot, 2025, I_DAG).unwrap();
    assert!(laas::kontroller(rot, false).0.is_empty());
}
