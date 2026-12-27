//! Listene over det modellen skal oppfylle, står i mange filer: hvert oppsett i tla/MC*.cfg, sporet
//! av et virkelig år og sammenligningen mellom Rust og TLA+. Mangler en egenskap i én av dem, blir
//! den stille ikke sjekket der. Her sammenlignes alle med tla/Ekorn.tla. Trenger ikke Java.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use ekorn_core::tla;

fn rot() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn les(fil: &str) -> String {
    fs::read_to_string(rot().join(fil)).unwrap_or_else(|e| panic!("{fil}: {e}"))
}

/// (invariantene, egenskapene ved et steg) under «Egenskaper» i tla/Ekorn.tla.
fn i_modellen() -> (Vec<String>, Vec<String>) {
    let tekst = les("tla/Ekorn.tla");
    let (_, del) = tekst.split_once("(* Egenskaper.").expect("overskriften «Egenskaper»");
    let linjer: Vec<&str> = del.lines().collect();
    let (mut inv, mut steg) = (Vec::new(), Vec::new());
    for (i, l) in linjer.iter().enumerate() {
        let Some((navn, resten)) = l.split_once(" ==").filter(|(n, _)| n.chars().all(|c| c.is_ascii_alphanumeric()) && n.starts_with(|c: char| c.is_ascii_uppercase())) else { continue };
        let start = if resten.trim().is_empty() { linjer[i + 1] } else { resten };
        if start.trim().starts_with("[][") { &mut steg } else { &mut inv }.push(navn.to_string());
    }
    (inv, steg)
}

/// Oppsettene som sjekker bokføringsmodellen. De to andre hører til Innsending.tla og Lager.tla.
fn oppsett() -> Vec<String> {
    let mut ut: Vec<String> = fs::read_dir(rot().join("tla")).unwrap().flatten().map(|f| f.file_name().to_string_lossy().into_owned()).filter(|n| n.starts_with("MC") && n.ends_with(".cfg") && !["MCInnsending.cfg", "MCLager.cfg"].contains(&n.as_str())).collect();
    ut.sort();
    ut
}

#[test]
fn alle_oppsett_sjekker_alt_modellen_lover() {
    let (inv, steg) = i_modellen();
    assert!(inv.len() >= 19 && steg.len() >= 26, "leste for lite av Ekorn.tla: {inv:?} {steg:?}");
    assert_eq!(tla::INVARIANTER.to_vec(), inv, "INVARIANTER i crates/core/src/tla.rs");
    assert_eq!(tla::EGENSKAPER.to_vec(), steg, "EGENSKAPER i crates/core/src/tla.rs");
    let filer = oppsett();
    assert!(filer.len() >= 17, "{filer:?}");
    for fil in filer {
        let tekst = les(&format!("tla/{fil}"));
        let (_, lister) = tekst.split_once("INVARIANTS\n").unwrap_or_else(|| panic!("{fil} har ingen INVARIANTS"));
        let (i, s) = lister.split_once("PROPERTIES\n").unwrap_or_else(|| panic!("{fil} har ingen PROPERTIES"));
        let navn = |t: &str| t.lines().map(|l| l.trim().to_string()).collect::<Vec<_>>();
        assert_eq!(navn(i), inv, "INVARIANTS i tla/{fil}");
        assert_eq!(navn(s), steg, "PROPERTIES i tla/{fil}");
    }
}

#[test]
fn rust_har_de_samme_invariantene() {
    let kilde = les("crates/core/src/modell.rs");
    let (_, del) = kilde.split_once("pub fn brutt_invariant").unwrap();
    let del = del.split_once(".find(|(_, holder)|").unwrap().0;
    let i_rust: BTreeSet<&str> = del.lines().filter_map(|l| l.trim().strip_prefix("(\"")?.split('"').next()).collect();
    assert_eq!(i_rust, tla::INVARIANTER.into_iter().collect());
}

#[test]
fn hvert_oppsett_kjoeres_paa_github_og_staar_i_dokumentasjonen() {
    let (arbeid, dok) = (les(".github/workflows/tla.yml"), les("docs/tla.md"));
    for fil in oppsett() {
        let navn = fil.trim_end_matches(".cfg");
        assert!(arbeid.lines().any(|l| l.split(|c: char| !c.is_ascii_alphanumeric()).any(|o| o == navn)), "{navn} kjøres ikke i .github/workflows/tla.yml");
        assert!(dok.contains(&format!("`{navn}`")), "{navn} står ikke i docs/tla.md");
    }
}
