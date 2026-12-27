//! Tekst slik et vindu viser den: uten fødselsnummer, uten kommandoene fra terminalen, og
//! med stier slik folk kjenner dem igjen.

use std::path::Path;

use crate::sprak::{self, Sprak, ENGELSKE_NAVN};

/// Elleve sifre på rad kan være et fødselsnummer, og vises aldri på skjermen.
pub fn uten_fnr(tekst: &str) -> String {
    let tegn: Vec<char> = tekst.chars().collect();
    let mut ut = String::with_capacity(tekst.len());
    let mut i = 0;
    while i < tegn.len() {
        let lengde = tegn[i..].iter().take_while(|c| c.is_ascii_digit()).count();
        if lengde == 11 {
            ut.push_str("[fødselsnummer skjult]");
        } else {
            ut.extend(&tegn[i..i + lengde.max(1)]);
        }
        i += lengde.max(1);
    }
    ut
}

/// Teksten uten kommandoene fra terminalen: i et vindu er det knapper. En kommando i parentes
/// tas bort, og ellers står navnet på knappen som gjør det samme i stedet for kommandoen.
pub fn uten_kommandoer(tekst: &str) -> String {
    let mut ut = tekst.replace(", eller knappen i appen", "");
    while let Some(start) = ut.find(" (ekorn ") {
        match ut[start..].find(')') {
            Some(slutt) => ut.replace_range(start..start + slutt + 1, ""),
            None => break,
        }
    }
    let mut fra = 0;
    while let Some(start) = ut[fra..].find("ekorn ").map(|i| fra + i) {
        fra = start + "ekorn ".len();
        if let Some((lengde, knapp)) = knapp_for(&ut[start..]) {
            ut.replace_range(start..start + lengde, &knapp);
            fra = start + knapp.len();
        }
    }
    ut
}

/// Knappen som gjør det samme som kommandoen `tekst` begynner med, og hvor lang kommandoen
/// er. `None` når ingen knapp gjør det, som `ekorn lager signering ny`: da står kommandoen.
fn knapp_for(tekst: &str) -> Option<(usize, String)> {
    let ordene: Vec<&str> = tekst.split_inclusive(' ').collect();
    // Tegnsettingen etter kommandoen hører til setningen.
    let rent = |ord: &str| ord.trim_end().trim_end_matches(['.', ',', ';', ':', ')', '»', '`']).to_string();
    let navn = rent(ordene.get(1)?);
    let kommando = ENGELSKE_NAVN.iter().find(|(en, _)| *en == navn).map_or(navn.as_str(), |(_, nb)| nb);
    let mut lengde = ordene[0].len() + navn.len();
    let mut foer = ordene[0].len() + ordene[1].len();
    let mut valg: Vec<String> = Vec::new();
    // Etter kommandoen: året, dokumentet, og valgene med verdiene sine.
    for ord in &ordene[2..] {
        let r = rent(ord);
        let hoerer_til = foer == lengde + 1
            && (r.starts_with("--")
                || r.starts_with(['<', '"'])
                || r.len() == 4 && r.bytes().all(|b| b.is_ascii_digit())
                || ["aksjonaerregister", "aarsregnskap", "skattemelding"].contains(&r.as_str())
                || valg.last().is_some_and(|v| ["--dato", "--vedtaksdato", "--angre", "--bank", "--megler", "--formuesverdi"].contains(&v.as_str()))
                || ["eller", "or"].contains(&r.as_str()) && tekst[foer + ord.len()..].starts_with("--"));
        if !hoerer_til {
            break;
        }
        lengde = foer + r.len();
        foer += ord.len();
        valg.push(r);
    }
    let har = |v: &str| valg.iter().any(|x| x == v);
    let id = match kommando {
        "start" => "oversikt.lag_selskap",
        "foer" if har("--angre") => "veiviser.ta_tilbake",
        "foer" if har("--bank") => "veiviser.bank.velg",
        "foer" if har("--megler") => "veiviser.megler.velg",
        "foer" if har("--skriv") => "veiviser.skriv",
        "foer" if !har("--svar") => return Some((lengde, crate::tr!("veiviseren"))),
        "sjekk" => "kort.kontroller",
        "bilag" => "kort.bilag",
        "gjennomgang" => "kort.gjennomgang",
        "protokoll" => "kort.protokoll",
        // Datoen for vedtaket kan bare oppgis i terminalen.
        "config" if !har("--vedtaksdato") => "kort.tallgrunnlag",
        "innsending" => "kort.filer",
        "send" => "kort.send",
        "laas" => "kort.laas",
        "sikre" => "kort.sikre",
        "regnskapsforer" => return Some((lengde, sitert(&super::regnskapsforer::pakkeknapp()))),
        _ => return None,
    };
    let knapp = super::t(&crate::utseende::Utseende::default(), id);
    Some((lengde, sitert(knapp.trim_end_matches(" …"))))
}

/// Navnet på en knapp i anførselstegn, slik språket skriver dem.
fn sitert(navn: &str) -> String {
    match sprak::naa() {
        Sprak::Nb => format!("«{navn}»"),
        Sprak::En => format!("\"{navn}\""),
    }
}

/// En tekst fra kjernen slik et vindu viser den: uten fødselsnummer og uten kommandoer.
pub fn vist(tekst: &str) -> String {
    uten_kommandoer_linjer(&uten_fnr(tekst))
}

/// Som [`uten_kommandoer`], linje for linje.
pub fn uten_kommandoer_linjer(tekst: &str) -> String {
    tekst.lines().map(uten_kommandoer).collect::<Vec<_>>().join("\n")
}

/// En merknad som punkt i en liste med overskriften «Merk:»: uten kommandoene fra terminalen,
/// uten et «Merk:» til, og med stor forbokstav. Et filnavn (`selskap.yaml`) står som det er.
pub fn punkt(merknad: &str) -> String {
    let ren = uten_kommandoer_linjer(merknad);
    let merk = crate::tr!("Merk:");
    let ren = ren.strip_prefix(merk.as_str()).map_or(ren.as_str(), str::trim_start);
    if ren.split(' ').next().is_some_and(|ord| ord.trim_end_matches('.').contains('.')) {
        return ren.to_string();
    }
    let mut tegn = ren.chars();
    tegn.next().map(|f| f.to_uppercase().chain(tegn).collect()).unwrap_or_default()
}

/// En sti slik folk kjenner den igjen: hjemmemappa som `~`.
pub fn kort_sti(sti: &Path) -> String {
    let hjem = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(std::path::PathBuf::from).filter(|h| h.as_os_str().len() > 1);
    match hjem.as_ref().and_then(|h| sti.strip_prefix(h).ok()) {
        Some(rest) if rest.as_os_str().is_empty() => "~".into(),
        Some(rest) => format!("~/{}", rest.to_string_lossy().replace('\\', "/")),
        None => sti.display().to_string(),
    }
}

/// Et svar fra kjernen, med avvikene til slutt: `Err` når det er avvik.
pub fn svar_av(k: crate::kjerne::Kontroll) -> Result<String, String> {
    let mut linjer = k.linjer;
    if k.avvik.is_empty() {
        return Ok(linjer.join("\n"));
    }
    linjer.push(crate::tr!("{n} avvik:", n = k.avvik.len()));
    linjer.extend(k.avvik.iter().map(|a| format!("- {a}")));
    Err(linjer.join("\n"))
}

#[cfg(test)]
mod tester {
    use super::*;

    #[test]
    fn et_foedselsnummer_vises_aldri() {
        assert_eq!(uten_fnr("Kari, 24847799354, 1000 aksjer"), "Kari, [fødselsnummer skjult], 1000 aksjer");
        assert_eq!(uten_fnr("24847799354"), "[fødselsnummer skjult]");
        // Org.nr., beløp, datoer og sjekksummer er ikke fødselsnummer.
        for t in ["Org.nr. 123456789", "67 413 kr", "2025-06-15", "sha256 08491f874295", "123456789012", "øre 1234567890"] {
            assert_eq!(uten_fnr(t), t);
        }
    }

    #[test]
    fn neste_steg_vises_uten_kommandoene_fra_terminalen() {
        assert_eq!(uten_kommandoer("Lag protokollen for generalforsamlingen (ekorn protokoll 2025)."), "Lag protokollen for generalforsamlingen.");
        assert_eq!(uten_kommandoer("Før året (ekorn foer 2025 --bank <fil>), eller knappen i appen."), "Før året.");
    }

    #[test]
    fn en_kommando_i_setningen_blir_navnet_paa_knappen() {
        for (inn, ut) in [
            ("Lag den på nytt: ekorn config 2025", "Lag den på nytt: «Lag tallgrunnlag»"),
            ("Oppgi det så med ekorn config 2025 --formuesverdi <kroner>.", "Oppgi det så med «Lag tallgrunnlag»."),
            ("Rett selskap.yaml og kjør ekorn config 2025 på nytt.", "Rett selskap.yaml og kjør «Lag tallgrunnlag» på nytt."),
            ("Lag den på nytt: ekorn protokoll 2025 --dato 2026-06-15", "Lag den på nytt: «Lag protokoll»"),
            ("Skriv det med ekorn foer 2025 --skriv.", "Skriv det med «Skriv regnskapet»."),
            ("ta det tilbake med: ekorn foer 2025 --angre utbytte-2. Ellers", "ta det tilbake med: «Ta tilbake svaret». Ellers"),
            ("Se i Altinn, og si fra: ekorn send 2025 skattemelding --funnet eller --ikke-funnet", "Se i Altinn, og si fra: «Send inn»"),
            ("must do 2025: ekorn review 2025 shows what Ekorn found.", "must do 2025: «Vis gjennomgangen» shows what Ekorn found."),
            ("Fortsett med ekorn foer 2025.", "Fortsett med veiviseren."),
            ("ekorn sjekk 2025 kontrollerer tallene.", "«Kontroller regnskapet» kontrollerer tallene."),
            // Uten en knapp som gjør det samme, står kommandoen.
            ("lag en ny i en terminal: ekorn lager signering ny.", "lag en ny i en terminal: ekorn lager signering ny."),
            ("Oppgi den: ekorn config 2025 --vedtaksdato 15.06.2025", "Oppgi den: ekorn config 2025 --vedtaksdato 15.06.2025"),
            ("regnskapet i ekorn 2025", "regnskapet i ekorn 2025"),
        ] {
            assert_eq!(uten_kommandoer(inn), ut);
        }
    }

    #[test]
    fn en_merknad_blir_et_punkt_uten_kommandoer_og_uten_merk() {
        assert_eq!(super::punkt("Merk: selskap.yaml har fortsatt eksempeldata"), "selskap.yaml har fortsatt eksempeldata");
        assert_eq!(super::punkt("4 bilag mangler (ekorn bilag 2025):\n    - Låneavtale"), "4 bilag mangler:\n    - Låneavtale");
        assert_eq!(super::punkt("årets fil (ekorn innsending 2025 --partsnummer <nummer>). Er den levert, er det i orden."), "Årets fil. Er den levert, er det i orden.");
        assert_eq!(super::punkt(""), "");
    }
}
