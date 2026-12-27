//! Mappene du har ført regnskap i, nyeste først: ett selskap per mappe. Ligger hos
//! brukeren (`utseende::mappe()`), ikke i noen regnskapsmappe, og forlater aldri maskinen.

use std::path::{Path, PathBuf};

pub const FIL: &str = "mapper.json";
/// Så mange mapper huskes.
pub const ANTALL: usize = 8;

/// Hele stien, slik eieren skriver den. På Windows gir `canonicalize` `\\?\C:\…`, som
/// ingen kjenner igjen i en liste: prefikset tas bort når stien har en stasjonsbokstav.
pub fn kanonisk(mappe: &Path) -> Option<PathBuf> {
    mappe.canonicalize().ok().map(uten_verbatim)
}

pub fn uten_verbatim(sti: PathBuf) -> PathBuf {
    match sti.to_str().and_then(|s| s.strip_prefix(r"\\?\")) {
        Some(rest) if rest.as_bytes().get(1) == Some(&b':') => PathBuf::from(rest),
        _ => sti,
    }
}

/// Er dette en regnskapsmappe (har den `selskap.yaml`)?
pub fn er_selskap(mappe: &Path) -> bool {
    mappe.join("selskap.yaml").is_file()
}

/// Mappene, nyeste først. Bare de som fortsatt er regnskapsmapper.
pub fn siste() -> Vec<PathBuf> {
    siste_i(&crate::utseende::mappe())
}

pub fn siste_i(innst: &Path) -> Vec<PathBuf> {
    let Ok(tekst) = std::fs::read_to_string(innst.join(FIL)) else { return Vec::new() };
    let liste: Vec<String> = serde_json::from_str(&tekst).unwrap_or_default();
    liste.into_iter().map(|m| uten_verbatim(PathBuf::from(m))).filter(|m| er_selskap(m)).collect()
}

/// Husker mappa som den siste som er brukt. En mappe uten `selskap.yaml` huskes ikke.
/// Feiler stille: lista er en snarvei, ikke en del av regnskapet.
pub fn husk(mappe: &Path) {
    husk_i(&crate::utseende::mappe(), mappe)
}

pub fn husk_i(innst: &Path, mappe: &Path) {
    let Some(mappe) = kanonisk(mappe) else { return };
    if !er_selskap(&mappe) {
        return;
    }
    let mut liste = siste_i(innst);
    if liste.first() == Some(&mappe) {
        return;
    }
    liste.retain(|m| *m != mappe);
    liste.insert(0, mappe);
    liste.truncate(ANTALL);
    let tekst = serde_json::to_string_pretty(&liste.iter().map(|m| m.to_string_lossy().into_owned()).collect::<Vec<_>>()).unwrap_or_default();
    if std::fs::create_dir_all(innst).is_ok() {
        let midlertidig = innst.join(format!(".{FIL}.{}.tmp", std::process::id()));
        if std::fs::write(&midlertidig, tekst).is_ok() {
            let _ = std::fs::rename(&midlertidig, innst.join(FIL));
        }
    }
}

/// Mappa vinduet starter i: `EKORN_MAPPE` når den er satt, ellers mappa det startes i
/// når den er en regnskapsmappe, ellers den sist brukte, ellers mappa det startes i. Er det
/// hjemmemappa, får det første selskapet sin egen mappe: se [`foerste_mappe`].
pub fn startmappe(miljo: Option<PathBuf>, her: Option<PathBuf>, dokumenter: Option<&Path>) -> Option<PathBuf> {
    let satt = miljo.as_ref().is_some_and(|m| !m.as_os_str().is_empty());
    let mappe = startmappe_i(&crate::utseende::mappe(), miljo, her)?;
    match std::env::var_os("HOME").and_then(|h| kanonisk(Path::new(&h))) {
        Some(hjem) if !satt => Some(foerste_mappe(&mappe, &hjem, dokumenter)),
        _ => Some(mappe),
    }
}

/// Mappa for det første selskapet når appen startes fra menyen. Da er mappa hjemmemappa
/// (eller rota), og regnskapet legges i `Ekorn` under dokumentene i stedet for løst der.
pub fn foerste_mappe(her: &Path, hjem: &Path, dokumenter: Option<&Path>) -> PathBuf {
    if er_selskap(her) || her != hjem && her.parent().is_some() {
        return her.to_path_buf();
    }
    dokumenter.filter(|d| d.is_dir()).unwrap_or(hjem).join("Ekorn")
}

pub fn startmappe_i(innst: &Path, miljo: Option<PathBuf>, her: Option<PathBuf>) -> Option<PathBuf> {
    if let Some(m) = miljo.filter(|m| !m.as_os_str().is_empty()) {
        return kanonisk(&m);
    }
    let her = her.and_then(|h| kanonisk(&h));
    if her.as_deref().is_some_and(er_selskap) {
        return her;
    }
    siste_i(innst).into_iter().next().or(her)
}
