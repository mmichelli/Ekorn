//! Flere selskaper: Ekorn husker mappene du har brukt, og vinduet starter i den siste
//! når det ikke startes i en regnskapsmappe (fra menyen er det hjemmemappa).

use std::fs;
use std::path::{Path, PathBuf};

use ekorn_core::mapper;

fn selskap(rot: &Path, navn: &str) -> PathBuf {
    let m = rot.join(navn);
    fs::create_dir_all(&m).unwrap();
    fs::write(m.join("selskap.yaml"), "navn: x\n").unwrap();
    m.canonicalize().unwrap()
}

#[test]
fn den_sist_brukte_mappa_kommer_foerst_og_bare_en_gang() {
    let t = tempfile::tempdir().unwrap();
    let innst = t.path().join("innst");
    let (a, b) = (selskap(t.path(), "a"), selskap(t.path(), "b"));
    mapper::husk_i(&innst, &a);
    mapper::husk_i(&innst, &b);
    mapper::husk_i(&innst, &a);
    assert_eq!(mapper::siste_i(&innst), vec![a.clone(), b.clone()]);
    // En mappe uten selskap.yaml er ikke et selskap, og huskes ikke.
    let tom = t.path().join("tom");
    fs::create_dir_all(&tom).unwrap();
    mapper::husk_i(&innst, &tom);
    assert_eq!(mapper::siste_i(&innst).len(), 2);
    // En mappe som er flyttet eller slettet, vises ikke.
    fs::remove_file(b.join("selskap.yaml")).unwrap();
    assert_eq!(mapper::siste_i(&innst), vec![a]);
}

#[test]
fn lista_holder_seg_kort() {
    let t = tempfile::tempdir().unwrap();
    let innst = t.path().join("innst");
    for i in 0..20 {
        mapper::husk_i(&innst, &selskap(t.path(), &format!("s{i}")));
    }
    assert_eq!(mapper::siste_i(&innst).len(), mapper::ANTALL);
}

#[test]
fn startmappa_er_miljoet_saa_regnskapsmappa_du_staar_i_saa_den_siste() {
    let t = tempfile::tempdir().unwrap();
    let innst = t.path().join("innst");
    let (a, b) = (selskap(t.path(), "a"), selskap(t.path(), "b"));
    let hjem = t.path().join("hjem");
    fs::create_dir_all(&hjem).unwrap();
    mapper::husk_i(&innst, &a);
    // Satt med EKORN_MAPPE: den, uansett.
    assert_eq!(mapper::startmappe_i(&innst, Some(hjem.clone()), Some(b.clone())), Some(hjem.canonicalize().unwrap()));
    // Startet i en regnskapsmappe: den.
    assert_eq!(mapper::startmappe_i(&innst, None, Some(b.clone())), Some(b.clone()));
    // Startet fra menyen (hjemmemappa): den siste som ble brukt.
    assert_eq!(mapper::startmappe_i(&innst, None, Some(hjem.clone())), Some(a));
    // Aldri brukt: mappa du står i, så vinduet kan lage selskap.yaml der.
    let ny = t.path().join("ny-innst");
    assert_eq!(mapper::startmappe_i(&ny, None, Some(hjem.clone())), Some(hjem.canonicalize().unwrap()));
}

/// Startet fra menyen den første gangen er mappa hjemmemappa. Regnskapet skal ikke ligge løst
/// der: det får sin egen mappe under dokumentene.
#[test]
fn det_foerste_selskapet_faar_sin_egen_mappe_og_ikke_hjemmemappa() {
    let t = tempfile::tempdir().unwrap();
    let hjem = t.path().canonicalize().unwrap().join("hjem");
    let dokumenter = hjem.join("Dokumenter");
    fs::create_dir_all(&dokumenter).unwrap();
    let foerste = |her: &std::path::Path| mapper::foerste_mappe(her, &hjem, Some(&dokumenter));
    assert_eq!(foerste(&hjem), dokumenter.join("Ekorn"));
    assert_eq!(foerste(std::path::Path::new("/")), dokumenter.join("Ekorn"));
    // Uten en dokumentmappe: en egen mappe i hjemmemappa.
    assert_eq!(mapper::foerste_mappe(&hjem, &hjem, None), hjem.join("Ekorn"));
    // Ligger selskapet i hjemmemappa fra før, eller er appen startet i en egen mappe, gjelder den.
    assert_eq!(foerste(&dokumenter), dokumenter);
    fs::write(hjem.join("selskap.yaml"), "").unwrap();
    assert_eq!(foerste(&hjem), hjem);
}

#[test]
fn en_oedelagt_fil_gir_ingen_mapper_og_ingen_feil() {
    let t = tempfile::tempdir().unwrap();
    fs::write(t.path().join(mapper::FIL), "{ikke json").unwrap();
    assert!(mapper::siste_i(t.path()).is_empty());
}

#[test]
fn en_sti_fra_windows_vises_uten_verbatim_prefikset() {
    assert_eq!(mapper::uten_verbatim(PathBuf::from(r"\\?\C:\Regnskap\Holding")), PathBuf::from(r"C:\Regnskap\Holding"));
    // En nettverkssti har ingen stasjonsbokstav, og står som den er.
    assert_eq!(mapper::uten_verbatim(PathBuf::from(r"\\?\UNC\nas\regnskap")), PathBuf::from(r"\\?\UNC\nas\regnskap"));
    assert_eq!(mapper::uten_verbatim(PathBuf::from("/home/kari/Regnskap")), PathBuf::from("/home/kari/Regnskap"));
}
