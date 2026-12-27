//! Det vinduene viser av tekstene fra kjernen: navn på knapper, ikke kommandoer i terminalen.

use ekorn_core::sprak::{med, Sprak};
use ekorn_core::vindu::tekst::uten_kommandoer;

/// Det ingen knapp gjør helt det samme som. Der står kommandoen i vinduet også.
const UTEN_KNAPP: [&str; 13] = ["lager", "ny-nokkel", "les-kopi", "kontroller", "lov", "law", "brev", "letter", "doktor", "doctor", "maskinporten", "mcp", "hva"];

/// Tekstene i katalogen for et språk, utenom hjelpen i terminalen.
fn tekstene(kode: &str) -> Vec<String> {
    let mut ut: Vec<String> = Vec::new();
    for fil in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/sprak/en")).unwrap().flatten().filter(|f| f.file_name() != "terminal.txt") {
        let mut med = false;
        for linje in std::fs::read_to_string(fil.path()).unwrap().lines() {
            if linje.starts_with("nb: ") || linje.starts_with("en: ") {
                med = linje.starts_with(kode);
                if med {
                    ut.push(linje[4..].into());
                }
            } else if let Some(t) = ut.last_mut().filter(|_| med) {
                t.push('\n');
                t.push_str(linje.trim());
            }
        }
    }
    ut
}

#[test]
fn ingen_tekst_ber_om_en_kommando_naar_det_finnes_en_knapp() {
    for (spraak, kode) in [(Sprak::Nb, "nb"), (Sprak::En, "en")] {
        let tekster = tekstene(kode);
        assert!(tekster.len() > 1000);
        for t in tekster {
            // Verdiene slik de står når teksten vises.
            let t = [("{aar}", "2025"), ("{fjor}", "2024"), ("{id}", "utbytte-2"), ("{hva}", "skattemelding"), ("{navn}", "skattemelding"), ("{dato}", "2026-06-15")].iter().fold(t, |t, (fra, til)| t.replace(fra, til));
            let vist = med(spraak, || uten_kommandoer(&t));
            for rest in vist.split("ekorn ").skip(1) {
                let kommando = rest.split([' ', '.', ',', ':', '`', '\n', ')']).next().unwrap();
                let kjent = ekorn_core::sprak::ENGELSKE_NAVN.iter().any(|(en, _)| *en == kommando) || ["start", "foer", "sjekk", "bilag", "gjennomgang", "protokoll", "config", "innsending", "send", "laas", "sikre", "regnskapsforer"].contains(&kommando);
                assert!(!kjent || UTEN_KNAPP.contains(&kommando) || rest.contains("--vedtaksdato") || rest.contains("--svar"), "«ekorn {kommando}» står igjen i: {vist}");
            }
        }
    }
}
