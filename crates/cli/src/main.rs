//! Ekorn på kommandolinja. Samme kjerne som appen.
//!
//!     ekorn status | sjekk <år> | kontroller | laas <år> | ny-nokkel
//!     ekorn sikre <år> --til <mappe> | les-kopi <fil>
//!     ekorn innsending <år> [--til <mappe>] [--partsnummer <n>]
//!     ekorn logg [<år>]
//!     ekorn gjennomgang <år> [--til <fil>]
//!     ekorn regnskapsforer <år> [--til <mappe>|--zip <fil>] [--med-fodselsnummer] [--merknader] [--legg-inn <fil>]
//!     ekorn foer <år> [--skriv] [--overskriv] [--angre <id>]
//!     ekorn sprak [nb|en|system]
//!     ekorn doktor
//!
//! Alt som kontrollerer eller skriver noe, føres i loggen (`logg/ekorn.jsonl`).

mod foer;
mod lager;

use ekorn_core::logg::{self, Utfall};
use ekorn_core::sprak::{self, Sprak};
use ekorn_core::utseende::{self, Utseende};
use ekorn_core::{doktor, gjennomgang, i_dag, kjerne, laas, mapper, n_, regnskapsforer, sikre, tr, veiviser};
use std::path::{Path, PathBuf};

/// Én rad i hjelpen.
enum Rad {
    /// En linje tekst for seg.
    Tekst(&'static str),
    /// En kommando og hva den gjør.
    Kommando(&'static str, &'static str),
    /// Et valg til kommandoen over, rykket inn.
    Valg(&'static str, &'static str),
    Tom,
}

const HJELP: &[Rad] = &[
    Rad::Tekst(n_!("Ekorn: regnskap for et passivt holdingselskap. Alt ligger i mappa du står i, og ingenting sendes uten at du ber om det.")),
    Rad::Tom,
    Rad::Tekst(n_!("Virker noe feil? Kjør ekorn doktor: den går gjennom oppsettet og sier hva som må rettes.")),
    Rad::Tom,
    Rad::Tekst(n_!("Slik går et år, i denne rekkefølgen:")),
    Rad::Tom,
    Rad::Kommando("ekorn", n_!("Vis hvor hvert år står, neste steg og fristene.")),
    Rad::Kommando("ekorn start [mappe]", n_!("Sett opp selskapet. Lager selskap.yaml, en mal med forklaring til hvert felt, i mappa du oppgir. Uten mappe brukes mappa du står i.")),
    Rad::Kommando("ekorn foer <år>", n_!("Før året fra bankens transaksjoner, ett spørsmål om gangen. Svarene lagres underveis, så du kan avslutte og fortsette.")),
    Rad::Valg("--bank <fil>", n_!("Hent inn fila fra banken. Den legges i <år>/bankeksport.csv.")),
    Rad::Valg("--megler <fil>", n_!("Hent inn fila med bevegelsene på kontoen hos megleren. Den legges i <år>/megler.csv.")),
    Rad::Valg("--angre <id>", n_!("Ta tilbake et svar. Id-ene står i <år>/svar.yaml.")),
    Rad::Valg("--skriv", n_!("Skriv regnskapet når alt er besvart.")),
    Rad::Valg("--overskriv", n_!("Erstatt et regnskap som ikke er ført med veiviseren.")),
    Rad::Valg("--neste, --svar <id> <valg> [felt=verdi ...]", n_!("Samme veiviser uten tastaturdialog, for en språkmodell eller et skript.")),
    Rad::Kommando("ekorn sjekk <år>", n_!("Kontroller regnskapet på nytt, og skriv spesifikasjoner og SAF-T.")),
    Rad::Kommando("ekorn gjennomgang <år>", n_!("Lag en samlet oversikt til regnskapsføreren (eller en språkmodell).")),
    Rad::Valg("--til <fil>", n_!("Skriv den til en fil i stedet for skjermen.")),
    Rad::Kommando("ekorn regnskapsforer <år>", n_!("Lag en pakke til regnskapsføreren: regnskapet, SAF-T, saldobalanse, hovedbok, bilag, protokoll, innsendingsstatus og et utkast til uttalelse fra styret. Se docs/regnskapsforer.md.")),
    Rad::Valg("--til <mappe> | --zip <fil>", n_!("Hvor pakken skal. Uten valg: mappa regnskapsforer-<år> her.")),
    Rad::Valg("--med-fodselsnummer", n_!("Ta med filene med fødselsnummer, i en egen mappe.")),
    Rad::Valg("--merknader", n_!("Vis merknadene fra regnskapsføreren, og hva du kan gjøre med dem.")),
    Rad::Valg("--legg-inn <fil>", n_!("Legg inn svaret fra regnskapsføreren (regnskapsforer.yaml).")),
    Rad::Kommando("ekorn bilag <år>", n_!("Vis hvilke bilag året trenger, og hva som er lagt ved.")),
    Rad::Kommando("ekorn bilag <år> <nr> <fil>", n_!("Legg ved et bilag. <nr> er nummeret i lista fra kommandoen over. Fila kopieres til <år>/bilag/.")),
    Rad::Kommando("ekorn bilag <år> --finn <sti>", n_!("Les PDF-er (en fil eller en mappe) og foreslå hvilket bilag hver hører til. Legger ikke ved noe.")),
    Rad::Kommando("ekorn bilag <år> --fjern <navn>", n_!("Ta ut et bilag som ble lagt ved ved en feil (før året er låst).")),
    Rad::Kommando("ekorn protokoll <år>", n_!("Lag protokollen for generalforsamlingen. Spør om møtedatoen.")),
    Rad::Valg("--dato <dato>", n_!("Oppgi møtedatoen i stedet for å bli spurt.")),
    Rad::Kommando("ekorn config <år>", n_!("Lag tallgrunnlaget for innsendingen (<år>/config.yaml).")),
    Rad::Valg("--formuesverdi <kr>", n_!("Oppgi formuesverdien av aksjene selskapet eier i stedet for å bli spurt.")),
    Rad::Valg("--vedtaksdato <dato>", n_!("Datoen generalforsamlingen vedtok utbyttet, når Ekorn ikke finner den.")),
    Rad::Kommando("ekorn innsending <år>", n_!("Lag filene til myndighetene i <år>/innsending/. Sender ingenting.")),
    Rad::Valg("--partsnummer <n>", n_!("Skatteetatens nummer for selskapet, fra den forhåndsutfylte skattemeldingen.")),
    Rad::Kommando("ekorn folio <år>", n_!("Hent årets transaksjoner fra banken Folio (bare lesing). Se docs/folio.md.")),
    Rad::Valg("--vis", n_!("Vis hva som ville blitt hentet, uten å skrive noe.")),
    Rad::Valg("--konto <nr eller navn>", n_!("Velg kontoen når selskapet har flere i Folio.")),
    Rad::Kommando("ekorn send <år> <dokument>", n_!("Send aksjonaerregister, aarsregnskap eller skattemelding. Viser hva som sendes, og spør først. Se docs/maskinporten.md.")),
    Rad::Valg("--funnet | --ikke-funnet", n_!("Etter en usikker innsending: si om du fant den i Altinn-innboksen.")),
    Rad::Kommando("ekorn maskinporten nokkel", n_!("Lag nøkkelen for innlogging hos myndighetene (én gang). Se docs/maskinporten.md.")),
    Rad::Kommando("ekorn maskinporten test", n_!("Prøv innloggingen. Sender ingenting til myndighetene.")),
    Rad::Kommando("ekorn laas <år>", n_!("Lås året når alt er sendt inn. Spør først: en lås kan ikke angres.")),
    Rad::Kommando("ekorn sikre <år> --til <mappe>", n_!("Lag en kryptert kopi av det låste året. Krever nøkkelen fra ekorn ny-nokkel.")),
    Rad::Kommando("ekorn ny-nokkel", n_!("Lag nøkkelen (én gang). Mister du den, kan ingen kopier leses.")),
    Rad::Kommando("ekorn les-kopi <fil>", n_!("Kontroller at en kryptert kopi kan leses, og at det er du som har laget den.")),
    Rad::Valg("--til <mappe>", n_!("Pakk ut filene i en ny mappe.")),
    Rad::Valg("--signert-av <nøkkel>", n_!("Kopien er laget av en annen: den offentlige signeringsnøkkelen til eieren (ekorn lager signering).")),
    Rad::Kommando("ekorn kontroller", n_!("Kontroller at ingen låste år er endret.")),
    Rad::Kommando("ekorn lager", n_!("Lagringsstedene kopiene ligger i: vis, legg-til, bli-med, test, sikre <år>, arbeidskopi (det som ikke er låst), kontroller (årskontrollen), hent-tilbake <år>, gjenopprettingsark, regnskapsforer, mottakere, signering, inviter. Se docs/lagring.md.")),
    Rad::Kommando("ekorn logg [<år>]", n_!("Vis hva som er gjort, kontrollert og skrevet.")),
    Rad::Kommando("ekorn frister [--ics <fil>]", n_!("Vis fristene. --ics lager en kalenderfil med varsler, til kalenderen din.")),
    Rad::Kommando("ekorn brev [gebyr|tvangsmulkt]", n_!("Fått brev om forsinkelsesgebyr eller tvangsmulkt? Se hva det betyr, og hva du gjør i dag.")),
    Rad::Kommando("ekorn lov <lov> <paragraf>", n_!("Slå opp gjeldende lovtekst, for eksempel ekorn lov asl 8-1. Henter lovene fra Lovdata første gang (--oppdater henter på nytt, --sok <ord> søker, --liste viser lovene).")),
    Rad::Kommando("ekorn sprak [nb|en|system]", n_!("Vis eller velg språket Ekorn snakker. Det som går til myndighetene og regnskapsføreren er alltid på bokmål.")),
    Rad::Kommando("ekorn doktor", n_!("Gå gjennom oppsettet: programmene, mappa, private filer i git, de låste årene, bilagene, innsendingen, lagringen og språket. Sier hva som må rettes, og endrer ingenting.")),
    Rad::Tom,
    Rad::Kommando("--mappe <mappe>", n_!("Bruk en annen mappe enn den du står i.")),
    Rad::Tom,
    Rad::Tekst(n_!("Ekorn er et hjelpeverktøy, ikke en regnskapsfører.")),
];

/// Plassholderne i kommandoene, som vises på språket som brukes.
const PLASSHOLDERE: [&str; 14] = [n_!("<nøkkel>"), n_!("<år>"), n_!("<fil>"), n_!("<mappe>"), n_!("<sti>"), n_!("<navn>"), n_!("<dato>"), n_!("<kr>"), n_!("<dokument>"), n_!("<lov>"), n_!("<paragraf>"), n_!("<nr eller navn>"), n_!("<valg>"), n_!("[felt=verdi ...]")];

/// Engelske navn på kommandoene: (engelsk, norsk).
const ENGELSKE_NAVN: [(&str, &str); 13] = [
    ("help", "hjelp"),
    ("language", "sprak"),
    ("accountant", "regnskapsforer"),
    ("letter", "brev"),
    ("guide", "foer"),
    ("receipts", "bilag"),
    ("minutes", "protokoll"),
    ("deadlines", "frister"),
    ("check", "sjekk"),
    ("review", "gjennomgang"),
    ("lock", "laas"),
    ("law", "lov"),
    ("doctor", "doktor"),
];

/// Hjelpen, med kolonnene tilpasset den lengste kommandoen på språket som brukes.
fn hjelp() -> String {
    const BREDDE: usize = 110;
    const LENGST: usize = 36;
    let engelsk = sprak::naa() != Sprak::Nb;
    let paa_spraaket = |kommando: &str| {
        let mut k = PLASSHOLDERE.iter().fold(kommando.to_string(), |k, p| k.replace(p, &sprak::tr(p)));
        // På engelsk vises de engelske navnene. De norske virker også.
        if let Some((en, nb)) = ENGELSKE_NAVN.iter().find(|(_, nb)| engelsk && (k == format!("ekorn {nb}") || k.starts_with(&format!("ekorn {nb} ")))) {
            k = k.replacen(&format!("ekorn {nb}"), &format!("ekorn {en}"), 1);
        }
        k
    };
    let rader: Vec<(String, String)> = HJELP
        .iter()
        .map(|r| match r {
            Rad::Tekst(t) => (String::new(), sprak::tr(t)),
            Rad::Kommando(k, t) => (format!("  {}", paa_spraaket(k)), sprak::tr(t)),
            Rad::Valg(k, t) => (format!("      {}", paa_spraaket(k)), sprak::tr(t)),
            Rad::Tom => (String::new(), String::new()),
        })
        .collect();
    // Kolonnen for forklaringen: etter den lengste kommandoen som får plass foran den.
    let kolonne = rader.iter().map(|(k, _)| k.chars().count()).filter(|n| *n <= LENGST).max().unwrap_or(0) + 2;
    let mut ut = String::new();
    if engelsk {
        let navn = ENGELSKE_NAVN.iter().map(|(en, nb)| format!("{en} ({nb})")).collect::<Vec<_>>().join(", ");
        ut += &tr!("Kommandoene har også engelske navn: {navn}.", navn);
        ut += "\n\n";
    }
    for (k, t) in rader {
        if k.is_empty() {
            ut += &t;
            ut.push('\n');
            continue;
        }
        let mut linje = k.clone();
        let mut lengde = k.chars().count();
        if lengde + 2 > kolonne {
            ut += &linje;
            ut.push('\n');
            linje.clear();
            lengde = 0;
        }
        for ord in foer::ord(&t) {
            let ord = ord.as_str();
            let n = ord.chars().count();
            if lengde > kolonne && lengde + 1 + n > BREDDE {
                ut += &linje;
                ut.push('\n');
                linje.clear();
                lengde = 0;
            }
            if lengde < kolonne {
                linje += &" ".repeat(kolonne - lengde);
                lengde = kolonne;
            } else {
                linje.push(' ');
                lengde += 1;
            }
            linje += ord;
            lengde += n;
        }
        ut += &linje;
        ut.push('\n');
    }
    ut
}

const KOMMANDOER: [&str; 26] = ["doktor", "brev", "lager", "regnskapsforer", "folio", "send", "maskinporten", "frister", "lov", "start", "bilag", "protokoll", "config", "status", "foer", "sjekk", "gjennomgang", "innsending", "laas", "sikre", "ny-nokkel", "les-kopi", "kontroller", "logg", "hjelp", "sprak"];

/// Valgene (`--…`) hver kommando tar. Et valg som ikke står her, avvises før noe gjøres:
/// et valg med en skrivefeil skal ikke bare forsvinne.
const VALG: [(&str, &[&str]); 26] = [
    ("doktor", &[]),
    ("brev", &[]),
    ("lager", &["--hent", "--av", "--land", "--navn", "--region", "--nokkel-id", "--endpoint", "--bucket", "--kontakt", "--fjern", "--eldre", "--til", "--standard", "--adresse", "--lytt", "--per-adresse", "--per-dogn", "--i-alt"]),
    ("regnskapsforer", &["--til", "--zip", "--med-fodselsnummer", "--merknader", "--legg-inn"]),
    ("status", &[]),
    ("sprak", &[]),
    ("kontroller", &["--streng"]),
    // Ingen `--ja`: låsingen bekreftes ved tastaturet (se `ved_tastaturet`).
    ("laas", &[]),
    ("ny-nokkel", &[]),
    ("sikre", &["--til"]),
    ("sjekk", &[]),
    ("innsending", &["--til", "--partsnummer"]),
    ("maskinporten", &[]),
    ("folio", &["--vis", "--konto"]),
    ("send", &["--funnet", "--ikke-funnet"]),
    ("les-kopi", &["--signert-av", "--til"]),
    ("start", &[]),
    ("bilag", &["--finn", "--fjern"]),
    ("protokoll", &["--dato"]),
    ("config", &["--formuesverdi", "--vedtaksdato"]),
    ("foer", &["--bank", "--megler", "--angre", "--skriv", "--overskriv", "--neste", "--svar"]),
    ("gjennomgang", &["--til"]),
    ("frister", &["--ics"]),
    ("lov", &["--liste", "--oppdater", "--sok"]),
    ("logg", &[]),
    ("hjelp", &[]),
];

/// Sier fra om et valg kommandoen ikke tar, med det nærmeste den tar.
fn ukjent_valg(kommando: &str, args: &[String]) -> Option<String> {
    let kjente = VALG.iter().find(|(k, _)| *k == kommando)?.1;
    // Testene låser uten spørsmål; det godtas bare i en utviklerbygging (`proeve`).
    let proevevalg = |a: &str| kommando == "laas" && a == "--ja" && proeve();
    // På engelsk heter kommandoen det hjelpen kaller den.
    let kommando = match ENGELSKE_NAVN.iter().find(|(_, nb)| *nb == kommando) {
        Some((en, _)) if sprak::naa() != Sprak::Nb => en,
        _ => kommando,
    };
    let valg = args.iter().skip(1).find(|a| a.starts_with("--") && !kjente.contains(&a.as_str()) && !proevevalg(a))?;
    let naermest = kjente.iter().filter(|k| avstand(k, valg) <= 2 || (valg.len() > 3 && k.starts_with(valg.as_str()))).min_by_key(|k| avstand(k, valg));
    let mut hint = match (naermest, kjente) {
        (Some(k), _) => tr!("Mente du {k}?", k),
        (None, []) => tr!("ekorn {kommando} tar ingen valg.", kommando),
        (None, [en]) => tr!("Valget for ekorn {kommando} er {en}.", kommando, en),
        (None, flere) => tr!("Valgene for ekorn {kommando} er {valgene}.", kommando, valgene = flere.join(", ")),
    };
    if (kommando == "bilag" || kommando == "receipts") && naermest.is_none() {
        let aar = args.get(1).filter(|a| !a.starts_with("--")).cloned().unwrap_or_else(|| sprak::tr(n_!("<år>")));
        hint = format!("{hint} {}", tr!("Lista over bilagene viser du med ekorn bilag {aar}.", aar));
    }
    Some(tr!("«{valg}» er ikke et valg for ekorn {kommando}. {hint} Ingenting er endret.", valg, kommando, hint))
}

/// Er språket valgt (med EKORN_SPRAK eller i innstillingene), eller følger det maskinen?
fn spraaket_er_valgt() -> bool {
    std::env::var(sprak::MILJO).ok().and_then(|v| Sprak::fra_kode(&v)).is_some() || Sprak::fra_kode(&Utseende::les(&utseende::mappe()).0.language).is_some()
}

/// Én linje på engelsk til den som ikke leser norsk, når Ekorn snakker bokmål fordi maskinen
/// ikke er satt til engelsk. Står med vilje ikke i `tr!`: den er engelsk på bokmål.
fn paa_engelsk() -> Option<&'static str> {
    (sprak::naa() == Sprak::Nb && !spraaket_er_valgt()).then_some("In English: ekorn sprak en")
}

/// Språket maskinen er satt til (`LC_ALL`, `LC_MESSAGES`, `LANG`), slik kjernen leser det.
fn maskinens_spraak() -> Sprak {
    ["LC_ALL", "LC_MESSAGES", "LANG"].iter().find_map(|n| std::env::var(n).ok().filter(|v| !v.is_empty())).map_or(Sprak::Nb, |v| if Sprak::fra_kode(&v) == Some(Sprak::En) { Sprak::En } else { Sprak::Nb })
}

/// Navnet på språket midt i en setning.
fn spraaknavn(s: Sprak) -> String {
    match s {
        Sprak::Nb => tr!("bokmål"),
        Sprak::En => tr!("engelsk"),
    }
}

/// Antall endringer mellom to ord, for å foreslå kommandoen brukeren mente.
fn avstand(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut rad: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut forrige = rad[0];
        rad[0] = i;
        for j in 1..=b.len() {
            let naa = rad[j];
            rad[j] = (rad[j] + 1).min(rad[j - 1] + 1).min(forrige + usize::from(a[i - 1] != b[j - 1]));
            forrige = naa;
        }
    }
    rad[b.len()]
}

fn main() {
    // `ekorn ... | head` skal ikke ende i en feilmelding når mottakeren lukker røret.
    std::panic::set_hook(Box::new(|info| {
        if info.to_string().contains("failed printing to stdout") {
            std::process::exit(0);
        }
        eprintln!("{info}");
    }));
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    // Mappa: --mappe, ellers EKORN_MAPPE (som i vinduet), ellers den du står i.
    let fra_miljo = std::env::var_os("EKORN_MAPPE").filter(|m| !m.is_empty()).map(PathBuf::from);
    let mut rot = match &fra_miljo {
        Some(m) => m.clone(),
        None => std::env::current_dir().unwrap_or_else(|e| avslutt(&tr!("Fant ikke mappa du står i: {e}", e))),
    };
    let med_mappe = args.iter().any(|a| a == "--mappe");
    if let Some(i) = args.iter().position(|a| a == "--mappe") {
        if i + 1 >= args.len() {
            avslutt(&tr!("--mappe trenger en mappe, for eksempel --mappe ~/regnskap. Ingenting er endret."));
        }
        rot = PathBuf::from(args.remove(i + 1));
        args.remove(i);
    }
    let rot = rot.canonicalize().unwrap_or_else(|_| avslutt(&tr!("Fant ikke mappa {sti}. Kontroller stien du ga med --mappe eller EKORN_MAPPE. Ingenting er endret.", sti = rot.display())));
    // Mappene med et selskap huskes, så de kan vises når du står i feil mappe. Doktoren
    // endrer ingenting, heller ikke den lista.
    if !args.first().is_some_and(|a| a == "doktor" || a == "doctor") {
        mapper::husk(&rot);
    }
    // EKORN_MAPPE går foran mappa du står i. Er den et annet selskap, sies det, så du vet hvilket du ser på.
    if fra_miljo.is_some() && !med_mappe {
        if let Ok(her) = std::env::current_dir().and_then(|h| h.canonicalize()) {
            if her != rot && mapper::er_selskap(&her) {
                let (vist, staar) = (kjerne::selskapsnavn(&rot).unwrap_or_default(), kjerne::selskapsnavn(&her).unwrap_or_default());
                eprintln!("{}\n", tr!("EKORN_MAPPE er satt, så Ekorn viser {vist}, ikke {staar} i mappa du står i. Vil du ha det her: ekorn --mappe . (eller fjern EKORN_MAPPE).", vist, staar));
            }
        }
    }
    // De engelske navnene, for en som ikke leser norsk. Hjelpen på engelsk viser dem.
    if let Some(k) = args.first_mut() {
        if let Some((_, norsk)) = ENGELSKE_NAVN.iter().find(|(en, _)| en == k) {
            *k = (*norsk).into();
        }
    }
    // `--help` etter en kommando viser hjelpen, som `ekorn hjelp`.
    if args.len() > 1 && args.iter().skip(1).any(|a| a == "--help" || a == "-h") {
        args = vec!["hjelp".into()];
    }
    if let Some(feil) = ukjent_valg(args.first().map_or("status", String::as_str), &args) {
        avslutt(&feil);
    }
    let dato = i_dag().to_string();
    let aar = |i: usize| -> i32 {
        match args.get(i).filter(|a| !a.starts_with("--")) {
            None => avslutt(&tr!("Oppgi årstallet, for eksempel 2025. Det skal stå rett etter kommandoen. Ingenting er endret.")),
            Some(a) => match a.parse::<i32>() {
                Ok(n) if (1900..3000).contains(&n) => n,
                Ok(_) => avslutt(&tr!("{a} er utenfor årene Ekorn tar: skriv et årstall fra 1900 til 2999, for eksempel 2025. Ingenting er endret.", a)),
                Err(_) => avslutt(&tr!("«{a}» er ikke et årstall. Skriv året med fire siffer, for eksempel 2025. Ingenting er endret.", a)),
            },
        }
    };
    let kommando = args.first().cloned().unwrap_or_else(|| "status".into());
    let aaret: Option<i32> = args.get(1).and_then(|a| a.parse().ok());
    // Det som skal i loggen: linjene som vises, avvikene og filene som ble skrevet.
    let (mut vist, mut avvik, mut filer): (Vec<String>, Vec<String>, Vec<PathBuf>) = (Vec::new(), Vec::new(), Vec::new());
    // Satt når kjernen allerede har ført hendelsen i loggen.
    let mut logget = false;
    let mut si = |linje: String| {
        println!("{linje}");
        vist.push(linje);
    };
    let resultat: Result<i32, String> = match args.first().map(String::as_str).unwrap_or("status") {
        "status" => {
            let aarene = laas::aarsmapper(&rot);
            // Med flere selskaper skal det ikke være tvil om hvilket du ser på.
            if let Some(navn) = kjerne::selskapsnavn(&rot) {
                println!("{}\n", tr!("{navn} · {mappe}", navn, mappe = rot.display()));
            }
            // Det som må rettes i selskap.yaml, før veiviseren stopper på det.
            let mut maa_rettes = false;
            if rot.join("selskap.yaml").exists() {
                match kjerne::selskap_klart(&rot) {
                    Err(feil) => {
                        maa_rettes = true;
                        println!("{feil}\n");
                    }
                    Ok(s) => {
                        if let Some(merk) = kjerne::eksempeldata(&s) {
                            println!("{merk}\n");
                        }
                    }
                }
            }
            // Står du i feil mappe, er det de andre selskapene du leter etter.
            let andre = mapper::siste();
            if !rot.join("selskap.yaml").exists() && !andre.is_empty() {
                println!("{}", tr!("Her er det ikke noe selskap. Selskapene du har brukt:"));
                for m in &andre {
                    let navn = kjerne::selskapsnavn(m).unwrap_or_default();
                    println!("  {navn}  {}", tr!("(ekorn --mappe {mappe})", mappe = m.display()));
                }
                println!("{}\n", tr!("Eller lag et nytt selskap her:"));
            }
            if !rot.join("selskap.yaml").exists() {
                println!("{}\n", tr!("Start her:\n  1. Kjør ekorn start\n     Den lager selskap.yaml, en mal med forklaring til hvert felt. Fyll inn selskapet og åpningsbalansen.\n  2. Last ned fjorårets transaksjoner fra nettbanken som CSV.\n  3. Kjør ekorn foer <år> --bank <fila fra banken>\n     Ekorn fører det reglene avgjør, og spør deg om resten, ett spørsmål om gangen."));
                println!("{}\n", tr!("ekorn hjelp viser alle kommandoene."));
            } else if let Some(m) = kjerne::aapning_uferdig(&rot, kjerne::aapningsaar(&rot)).filter(|_| aarene.is_empty()) {
                // Ingen årskort ennå: det som står i veien, sies her.
                println!("{m}\n");
            } else if aarene.is_empty() && !maa_rettes {
                println!("{}", tr!("Selskapet er på plass. Neste steg: last ned transaksjonene for året fra nettbanken som CSV, og kjør\n  ekorn foer <år> --bank <fila fra banken>"));
                println!();
            }
            // Til den som ikke leser norsk, så lenge ingen år er påbegynt.
            if let Some(l) = paa_engelsk().filter(|_| aarene.is_empty()) {
                println!("{l}\n");
            }
            // Et låst år som er endret skal ikke kunne overses.
            let (funn, _) = laas::kontroller(&rot, false);
            husk_signerte(&rot);
            if !funn.is_empty() {
                println!("{}", tr!("ET LÅST ÅR ER ENDRET:"));
                funn.iter().for_each(|f| println!("  - {f}"));
                println!("{}", tr!("Legg filene tilbake slik de var, fra den sikrede kopien eller git. ekorn kontroller viser detaljene."));
                println!();
            }
            // Frister som har gått ut står først: det er det viktigste på skjermen.
            for f in kjerne::forfalte(&rot, i_dag()) {
                kjerne::forfalt_linjer(&f).iter().for_each(|l| println!("{l}"));
                println!();
            }
            let siste = aarene.last().copied();
            // `ekorn status <år>` viser bare det året.
            let bare: Option<i32> = args.get(1).and_then(|a| a.parse().ok());
            for a in aarene.into_iter().filter(|a| bare.is_none_or(|b| b == *a)) {
                let s = kjerne::status(&rot, a);
                let steg: Vec<String> = s.steg.iter().map(|x| format!("{} {}", if x.ferdig { "✓" } else { "○" }, sprak::tr(x.navn))).collect();
                let neste = s.neste.map(|neste| tr!("Neste: {neste}", neste)).unwrap_or_else(|| tr!("Ferdig."));
                println!("{a}  {}\n      {neste}", steg.join("  "));
                if s.foert && !s.laast {
                    let mangler = kjerne::bilag(&rot, a).unwrap_or_default().iter().filter(|r| r.krav.paakrevd && r.filer.is_empty()).count();
                    if mangler > 0 {
                        println!("      {} (ekorn bilag {a}).", kjerne::bilag_mangler(mangler));
                    }
                }
                regnskapsforer::statuslinjer(&rot, a).iter().for_each(|l| println!("      {l}"));
                println!();
            }
            // Siste år er låst, og et nytt år er over: da er det neste som skal føres.
            if let Some(siste) = siste.filter(|a| laas::er_laast(&rot, *a) && i_dag().format("%Y").to_string().parse::<i32>().is_ok_and(|naa| naa > a + 1)) {
                let aar = siste + 1;
                println!("{}", tr!("{aar} er over og kan føres: last ned transaksjonene fra nettbanken som CSV, og kjør\n  ekorn foer {aar} --bank <fila fra banken>", aar));
                println!();
            }
            if let Some(l) = ekorn_core::lager::Oppsett::fra_miljo().ok().and_then(|o| ekorn_core::lager::statuslinje(&rot, &o, i_dag())) {
                println!("{l}\n");
            }
            println!("{}", tr!("Frister:"));
            for f in kjerne::frister(i_dag()).iter().take(3) {
                let dato = f.dato.format("%d.%m.%Y");
                let n = format!("{:>3}", f.dager);
                let om = if f.dager == 1 { tr!("om {n} dag", n) } else { tr!("om {n} dager", n) };
                let (navn, aar) = (sprak::tr(f.navn), f.for_aar);
                println!("  {}", tr!("{dato}  {om}  {navn} (for {aar})", dato, om, navn, aar));
            }
            Ok(0)
        }
        "sprak" => sprak_kommando(args.get(1).map(String::as_str)),
        "doktor" => {
            let kilde = if med_mappe {
                tr!("valgt med --mappe")
            } else if fra_miljo.is_some() {
                tr!("fra EKORN_MAPPE")
            } else {
                tr!("mappa du står i")
            };
            Ok(doktor(&rot, &kilde))
        }
        "lager" => lager::kjor(&rot, &args[1..], &dato).map(|linjer| {
            linjer.into_iter().for_each(&mut si);
            0
        }),
        "kontroller" => {
            let (funn, merknader) = laas::kontroller(&rot, args.iter().any(|a| a == "--streng"));
            husk_signerte(&rot);
            merknader.iter().for_each(|m| si(tr!("Merk: {m}", m)));
            let ingen_laast = !laas::aarsmapper(&rot).iter().any(|a| laas::er_laast(&rot, *a));
            if funn.is_empty() && ingen_laast {
                si(tr!("Ingen år er låst ennå, så det er ingenting å kontrollere. Et år låses med ekorn laas <år> når innsendingen er bekreftet."));
                Ok(0)
            } else if funn.is_empty() {
                si(tr!("OK: de låste årene er uendret."));
                Ok(0)
            } else {
                si(if funn.len() == 1 { tr!("1 endring i et låst år:") } else { tr!("{n} endringer i låste år:", n = funn.len()) });
                funn.iter().for_each(|f| si(format!("  - {f}")));
                avvik = funn;
                Ok(1)
            }
        }
        "laas" => kjerne::foer_laas(&rot, aar(1), &dato)
            .and_then(|mangler| {
                let a = aar(1);
                mangler.iter().for_each(|m| println!("{}", tr!("Merk: {m}", m)));
                ved_tastaturet(&tr!("Å låse et år kan ikke angres"))?;
                let sett = laas::avtrykk(&rot, a)?;
                if !args.iter().any(|x| x == "--ja") {
                    println!("{}", tr!("Å låse {a} kan ikke angres. Gjør det først når året er sendt inn og bekreftet:\netterpå kan ingen filer i {a}/ endres, og Ekorn kan ikke føre en rettelse av et låst år ennå.", a));
                    print!("{} ", tr!("Skriv {a} for å låse, eller noe annet for å la være:", a));
                    std::io::Write::flush(&mut std::io::stdout()).ok();
                    let mut svar = String::new();
                    std::io::stdin().read_line(&mut svar).ok();
                    if svar.trim() != a.to_string() {
                        return Err(format!("\n{}", tr!("{a} er ikke låst. Ingenting er endret.", a)));
                    }
                }
                laas::laas_bekreftet(&rot, a, &dato, &sett)
            })
            .map(|m| {
                m.iter().for_each(|m| si(tr!("Merk: {m}", m)));
                // Signaturen viser at låsen er eierens. Uten den er året låst likevel.
                if let Err(e) = ekorn_core::lager::Oppsett::fra_miljo().and_then(|o| laas::signer(&rot, aar(1), &o)) {
                    si(tr!("Merk: låsen er ikke signert: {e}", e));
                }
                si(tr!("Låst: {fil}", fil = format!("{}/{}", aar(1), laas::LAASFIL)));
                filer.push(rot.join(aar(1).to_string()).join(laas::LAASFIL));
                0
            }),
        "ny-nokkel" => ekorn_core::lager::Oppsett::fra_miljo().and_then(|o| Ok((sikre::klargjor_nokkel(&rot, &o, &dato)?, o))).map(|((sti, offentlig, laget), o)| {
            si(if laget { tr!("Nøkkelen er laget: {sti}", sti = sti.display()) } else { tr!("Nøkkelen din finnes fra før ({sti}), og brukes nå også for denne regnskapsmappa.", sti = sti.display()) });
            si(tr!("Offentlig del: {offentlig}", offentlig));
            si(tr!("Ta vare på begge nøkkelfilene: den over låser opp kopiene, og {signering} viser at de er dine. Skriv ut arket med begge (ekorn lager gjenopprettingsark), og legg det et trygt sted. Mister du den første, kan ingen sikrede år leses.", signering = o.mappe.join(ekorn_core::signering::FIL).display()));
            0
        }),
        "sikre" => {
            let til = args.iter().position(|a| a == "--til").and_then(|i| args.get(i + 1)).unwrap_or_else(|| avslutt(&tr!("Oppgi mappa kopien skal til: ekorn sikre <år> --til <mappe>. Ingenting er kopiert.")));
            ekorn_core::lager::Oppsett::fra_miljo().and_then(|o| lager::godkjenn_om_noedvendig(&rot, &o).and_then(|_| sikre::sikre(&rot, &o, aar(1), &PathBuf::from(til), &dato))).map(|m| {
                si(m);
                0
            })
        }
        "sjekk" => kjerne::kontroller_aar(&rot, aar(1), &dato).map(|k| {
            k.linjer.into_iter().for_each(&mut si);
            filer = k.filer;
            if k.avvik.is_empty() {
                0
            } else {
                let (n, aar) = (k.avvik.len(), aar(1));
                si(if n == 1 { tr!("1 avvik i {aar}:", aar) } else { tr!("{n} avvik i {aar}:", n, aar) });
                k.avvik.iter().for_each(|f| si(format!("  - {f}")));
                avvik = k.avvik;
                1
            }
        }),
        "innsending" => {
            let til = args.iter().position(|a| a == "--til").map(|i| PathBuf::from(args.get(i + 1).unwrap_or_else(|| avslutt(&tr!("--til trenger en mappe: --til <mappe>. Ingenting er skrevet.")))));
            let partsnummer = args.iter().position(|a| a == "--partsnummer").map(|i| args.get(i + 1).and_then(|p| p.parse::<u64>().ok()).filter(|p| *p > 0).unwrap_or_else(|| avslutt(&tr!("--partsnummer trenger et tall, slik det står i den forhåndsutfylte skattemeldingen. Ingenting er skrevet."))));
            kjerne::skriv_innsending(&rot, aar(1), til.as_deref(), partsnummer, &dato).map(|k| {
                k.linjer.into_iter().for_each(&mut si);
                filer = k.filer;
                avvik = k.avvik;
                i32::from(!avvik.is_empty())
            })
        }
        "maskinporten" => {
            use ekorn_core::sending::{nett::Nett, oppsett};
            let mappe = oppsett::mappe();
            match args.get(1).map(String::as_str) {
                Some("nokkel") => oppsett::ny_noekkel(&mappe).map(|offentlig| {
                    si(tr!("Nøkkelen er laget i {mappe}. Den private delen (maskinporten_privat.pem) skal aldri deles, kopieres til regnskapsmappa eller legges i git.", mappe = mappe.display()));
                    si(tr!("1. Last opp den offentlige delen i Digdirs selvbetjening: {fil}", fil = offentlig.display()));
                    si(tr!("2. Skriv klient-ID-en og nøkkel-ID-en (kid) inn i {fil}", fil = mappe.join(oppsett::OPPSETTFIL).display()));
                    si(tr!("3. Prøv innloggingen: ekorn maskinporten test"));
                    si(tr!("Veiledningen står i docs/maskinporten.md."));
                    0
                }),
                Some("test") => oppsett::les(&mappe).map(|(klient, miljo)| {
                    let k = kjerne::maskinporten_test(&klient, miljo, &mut Nett::default());
                    k.linjer.into_iter().for_each(&mut si);
                    k.avvik.iter().for_each(|a| si(format!("  - {a}")));
                    avvik = k.avvik;
                    i32::from(!avvik.is_empty())
                }),
                _ => avslutt(&tr!("Skriv ekorn maskinporten nokkel for å lage nøkkelen, eller ekorn maskinporten test for å prøve innloggingen.")),
            }
        }
        "folio" => {
            use ekorn_core::{folio, sending::nett::Nett};
            let a = aar(1);
            let konto = args.iter().position(|x| x == "--konto").map(|i| args.get(i + 1).cloned().unwrap_or_else(|| avslutt(&tr!("--konto trenger kontonummeret eller navnet på kontoen. Ingenting er hentet."))));
            folio::les_noekkel(&rot, std::env::var(folio::NOEKKELNAVN).ok()).and_then(|noekkel| kjerne::folio_hent(&rot, a, konto.as_deref(), args.iter().any(|x| x == "--vis"), &noekkel, &mut Nett::default())).map(|k| {
                k.linjer.into_iter().for_each(&mut si);
                filer = k.filer;
                avvik = k.avvik;
                i32::from(!avvik.is_empty())
            })
        }
        "send" => {
            use ekorn_core::sending::{nett::Nett, oppsett};
            let aaret_ = aar(1);
            let hva = args.get(2).and_then(|a| kjerne::Sendes::fra_navn(a)).unwrap_or_else(|| avslutt(&tr!("Oppgi hva som skal sendes: ekorn send {aar} aksjonaerregister, ekorn send {aar} aarsregnskap eller ekorn send {aar} skattemelding.", aar = aaret_)));
            let (funnet, ikke_funnet) = (args.iter().any(|a| a == "--funnet"), args.iter().any(|a| a == "--ikke-funnet"));
            if funnet || ikke_funnet {
                if funnet && ikke_funnet {
                    avslutt(&tr!("Velg én: --funnet eller --ikke-funnet. Ingenting er endret."));
                }
                // Kjernen fører dette i loggen selv.
                logget = true;
                kjerne::avklar_usikker(&rot, aaret_, hva, funnet).map(|k| {
                    k.linjer.into_iter().for_each(&mut si);
                    filer = k.filer;
                    0
                })
            } else {
                ved_tastaturet(&tr!("Å sende inn til myndighetene kan ikke angres")).and_then(|()| oppsett::les(&oppsett::mappe())).and_then(|(klient, miljo)| {
                    let v = kjerne::kan_sendes(&rot, aaret_, hva, miljo)?;
                    v.linjer.iter().cloned().for_each(&mut si);
                    if let Some(a) = &v.advarsel {
                        si(String::new());
                        si(format!("!!! {a} !!!"));
                        si(String::new());
                    }
                    let svar = spoer(&format!("{} ", v.spoersmaal)).unwrap_or_default();
                    // Kjernen avgjør om svaret er en bekreftelse, og fører forsøket i loggen.
                    logget = true;
                    let k = kjerne::send(&rot, aaret_, hva, &svar, &v.avtrykk, &klient, miljo, &mut Nett::default())?;
                    k.linjer.into_iter().for_each(&mut si);
                    k.avvik.iter().for_each(|a| si(format!("  - {a}")));
                    filer = k.filer;
                    avvik = k.avvik;
                    Ok(i32::from(!avvik.is_empty()))
                })
            }
        }
        "les-kopi" => {
            let mut resten: Vec<&String> = args.iter().skip(1).collect();
            let mut valg = |flagg: &str, mangler: String| {
                resten.iter().position(|a| *a == flagg).map(|i| {
                    let v = resten.get(i + 1).map_or_else(|| avslutt(&mangler), |v| v.to_string());
                    resten.drain(i..i + 2);
                    v
                })
            };
            let signert_av = valg("--signert-av", tr!("--signert-av trenger den offentlige signeringsnøkkelen til den som laget kopien. Ingenting er låst opp."));
            let til = valg("--til", tr!("--til trenger en mappe som ikke finnes fra før. Ingenting er låst opp.")).map(PathBuf::from);
            let fil = PathBuf::from(resten.first().unwrap_or_else(|| avslutt(&tr!("Oppgi den krypterte kopien: ekorn les-kopi <fil>"))));
            // En kopi Ekorn ikke kan se at eieren har laget, åpnes bare når eieren vil det likevel.
            let godta = |grunn: &str| {
                ved_tastaturet("").is_ok() && {
                    eprintln!("{grunn}\n{}", tr!("Innholdet kan være laget av noen andre. Åpne kopien bare hvis du vet hvor den kommer fra, og sammenlign tallene med det du sendte inn."));
                    lager::svarer_ja(&tr!("Skriv ja for å åpne kopien likevel, eller noe annet for å la være:"))
                }
            };
            ekorn_core::lager::Oppsett::fra_miljo().and_then(|o| sikre::les(&rot, &o, &fil, signert_av.as_deref(), til.as_deref(), &godta)).map(|l| {
                let aar = l.aar;
                si(match &l.selskap {
                    Some(selskap) => tr!("Kopi av {aar} for {selskap}.", aar, selskap),
                    None => tr!("Kopi av {aar}.", aar),
                });
                if let Some(m) = &til {
                    si(tr!("Filene er pakket ut i {mappe}, som bare du kan lese.", mappe = m.display()));
                }
                if !l.sikkert_opphav {
                    si(tr!("Merk: Ekorn kunne ikke se hvem som har laget kopien."));
                }
                if l.funn.is_empty() {
                    si(tr!("OK: kopien kan leses, og hver fil stemmer med låsen."));
                    0
                } else {
                    l.funn.iter().for_each(|f| si(format!("  - {f}")));
                    avvik = l.funn;
                    1
                }
            })
        }
        "start" => {
            // ekorn start <mappe> lager mappa og legger malen der, ikke i mappa du står i.
            let ny = args.get(1).filter(|a| !a.starts_with("--")).map(|m| if Path::new(m).is_absolute() { PathBuf::from(m) } else { rot.join(m) });
            let maal = ny.clone().unwrap_or_else(|| rot.clone());
            std::fs::create_dir_all(&maal).map_err(|e| tr!("Kunne ikke lage mappa {mappe}: {e}. Ingenting er laget.", mappe = maal.display(), e)).and_then(|_| kjerne::start(&maal)).map(|k| {
            k.linjer.into_iter().for_each(&mut si);
            filer = k.filer;
            mapper::husk(&maal);
            if let Some(m) = &ny {
                si(tr!("Regnskapsmappa er {mappe}. Gå dit før neste kommando: cd {mappe}", mappe = m.display()));
            }
            if let Some(l) = paa_engelsk() {
                println!("{l}");
            }
            0
        })
        }
        "bilag" => {
            let a = aar(1);
            match (args.get(2), args.get(3)) {
                (Some(f), Some(sti)) if f == "--finn" => {
                    let sti = PathBuf::from(sti);
                    let sti = if sti.is_absolute() || sti.exists() { sti } else { rot.join(sti) };
                    kjerne::foreslaa_bilag(&rot, a, &sti).map(|funn| {
                        let lest = if funn.len() == 1 { tr!("Ekorn har lest 1 PDF og sammenlignet beløp og dato med linjene som mangler bilag.") } else { tr!("Ekorn har lest {n} PDF-er og sammenlignet beløp og dato med linjene som mangler bilag.", n = funn.len()) };
                        println!("{lest}\n{}\n", tr!("Ingenting er lagt ved. Se over forslagene, og kjør kommandoen under dem som stemmer."));
                        for f in &funn {
                            println!("{}", f.fil.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
                            for x in &f.forslag {
                                let (nr, gjelder) = (&x.nr, veiviser::vis_gjelder(&x.gjelder));
                                println!("  {}", match x.styrke {
                                    ekorn_core::bilagsforslag::Styrke::Sikkert => tr!("Passer til bilag {nr}: {gjelder}", nr, gjelder),
                                    ekorn_core::bilagsforslag::Styrke::Mulig => tr!("Kan passe til bilag {nr}: {gjelder}", nr, gjelder),
                                    ekorn_core::bilagsforslag::Styrke::DatoPasserIkke => tr!("Samme beløp som bilag {nr}, men datoen passer ikke: {gjelder}", nr, gjelder),
                                });
                                println!("      ekorn bilag {a} {} \"{}\"", x.nr, f.fil.display());
                            }
                            if let Some(m) = &f.merknad {
                                println!("  {m}");
                            }
                        }
                        0
                    })
                }
                (Some(f), Some(navn)) if f == "--fjern" => kjerne::fjern_bilag(&rot, a, navn).map(|k| {
                    k.linjer.into_iter().for_each(&mut si);
                    filer = k.filer;
                    0
                }),
                (Some(nr), Some(fil)) => {
                    let sti = PathBuf::from(fil);
                    let sti = if sti.is_absolute() || sti.exists() { sti } else { rot.join(sti) };
                    kjerne::legg_ved_bilag(&rot, a, nr, &sti).map(|k| {
                        k.linjer.into_iter().for_each(&mut si);
                        filer = k.filer;
                        0
                    })
                }
                (Some(f), None) if f == "--finn" => Err(tr!("--finn trenger en PDF eller en mappe med PDF-er: ekorn bilag {a} --finn <fil eller mappe>. Ingenting er endret.", a)),
                (Some(f), None) if f == "--fjern" => Err(tr!("--fjern trenger navnet på bilaget slik det står i lista: ekorn bilag {a} --fjern <navnet i lista>. Ingenting er endret.", a)),
                (Some(_), None) => Err(tr!("Oppgi både nummeret og fila: ekorn bilag {a} <nr> <fil>. Numrene står i lista fra ekorn bilag {a}. Ingenting er lagt ved.", a)),
                _ => kjerne::bilag(&rot, a).map(|rader| {
                    if rader.is_empty() {
                        println!("{}", tr!("Ingen bilag å vise for {a}: året er ikke ført med veiviseren ennå. Gjør det først: ekorn foer {a}", a));
                        return 0;
                    }
                    println!("{}\n", tr!("Bilag for {a}", a));
                    println!("{}\n", tr!("Det som er bokført skal kunne dokumenteres (bokføringsloven § 10), og bilagene skal\noppbevares i 5 år etter regnskapsårets slutt (§ 13). Bankgebyrer og bankrenter er\ndokumentert av bankens utskrifter og trenger ikke eget bilag."));
                    for r in &rader {
                        let merke = if !r.filer.is_empty() { "✓" } else if r.krav.paakrevd { "✗" } else { "·" };
                        println!("{merke} {:>2}. {}", r.nr, veiviser::vis_gjelder(&r.krav.gjelder));
                        println!("       {} ({})", r.krav.dokument, if r.krav.paakrevd { tr!("påkrevd") } else { tr!("anbefalt") });
                        match r.filer.as_slice() {
                            [] => {
                                let hvorfor = r.krav.hvorfor.trim_start_matches("Anbefalt: ").trim_start_matches("Recommended: ");
                                // Grunnen er en egen setning, og begynner med stor bokstav.
                                let mut t = hvorfor.chars();
                                let hvorfor: String = t.next().map(|c| c.to_uppercase().chain(t).collect()).unwrap_or_default();
                                println!("       {} {hvorfor}", if r.krav.paakrevd { tr!("Mangler.") } else { tr!("Ikke lagt ved.") });
                            }
                            filer => println!("       {}", tr!("lagt ved: {filer}", filer = filer.join(", "))),
                        }
                        if let Some(f) = &r.feil {
                            println!("       ! {f}");
                        }
                    }
                    let mangler = rader.iter().filter(|r| r.krav.paakrevd && r.filer.is_empty()).count();
                    let oppsummert = if mangler == 0 { tr!("Alle påkrevde bilag er lagt ved.") } else { format!("{}.", kjerne::bilag_mangler(mangler)) };
                    println!("\n{oppsummert}\n{}", tr!("Legg ved et bilag: ekorn bilag {a} <nr> <fil>\nLa Ekorn foreslå hvor PDF-ene dine hører hjemme: ekorn bilag {a} --finn <fil eller mappe>\nLa du ved feil fil: ekorn bilag {a} --fjern <navnet i lista>\nFila kopieres til {a}/bilag/. Den mappa ligger ikke i git, men blir med når året låses, og i den krypterte kopien.", a));
                    0
                }),
            }
        }
        "regnskapsforer" => {
            let a = aar(1);
            let verdi = |flagg: &str, mangler: String| args.iter().position(|x| x == flagg).map(|i| args.get(i + 1).filter(|v| !v.starts_with("--")).cloned().unwrap_or_else(|| avslutt(&mangler)));
            let til = verdi("--til", tr!("--til trenger en mappe: --til <mappe>. Ingenting er skrevet."));
            let zip = verdi("--zip", tr!("--zip trenger et filnavn, for eksempel --zip regnskapsforer-{a}.zip.", a));
            let legg_inn = verdi("--legg-inn", tr!("--legg-inn trenger fila fra regnskapsføreren, for eksempel --legg-inn regnskapsforer.yaml."));
            let sti = |s: &str| {
                let p = PathBuf::from(s);
                if p.is_absolute() { p } else { std::env::current_dir().map(|d| d.join(&p)).unwrap_or(p) }
            };
            if til.is_some() && zip.is_some() {
                avslutt(&tr!("Velg én: --til <mappe> eller --zip <fil>. Ingenting er skrevet."));
            }
            if let Some(fil) = legg_inn {
                regnskapsforer::legg_inn(&rot, a, &sti(&fil)).map(|k| {
                    k.linjer.into_iter().for_each(&mut si);
                    filer = k.filer;
                    0
                })
            } else if args.iter().any(|x| x == "--merknader") {
                // Å se på merknadene er ikke en hendelse.
                logget = true;
                regnskapsforer::les(&rot, a).map(|t| {
                    let Some(t) = t else {
                        println!("{}", tr!("Ingen merknader fra regnskapsføreren for {a}: {a}/{fil} finnes ikke. Har du fått svar, legg det inn (ekorn regnskapsforer {a} --legg-inn <fil>). Ellers lag en pakke og send den (ekorn regnskapsforer {a}).", a, fil = regnskapsforer::MERKNADSFIL));
                        return 0;
                    };
                    let aapne: Vec<_> = t.merknader.iter().filter(|m| m.aapen()).collect();
                    if aapne.is_empty() {
                        println!("{}", tr!("Ingen merknader står åpne for {a}.", a));
                    } else {
                        println!("{}
", if aapne.len() == 1 { tr!("1 åpen merknad fra regnskapsføreren for {a}:", a) } else { tr!("{n} åpne merknader fra regnskapsføreren for {a}:", n = aapne.len(), a) });
                        for m in &aapne {
                            let mut l = regnskapsforer::utfyllende(m, a).into_iter();
                            println!("{:>3}. {}", m.nr, l.next().unwrap_or_default());
                            l.for_each(|x| println!("     {x}"));
                            println!();
                        }
                        println!("{}", tr!("Ekorn lager ikke filene til myndighetene og sender ingenting før regnskapsføreren har satt status: ok på hver merknad."));
                    }
                    let ferdige = t.merknader.len() - aapne.len();
                    if ferdige > 0 {
                        println!("{}", if ferdige == 1 { tr!("1 merknad er avklart (status: ok).") } else { tr!("{n} merknader er avklart (status: ok).", n = ferdige) });
                    }
                    if t.gjennomgatt.is_some() {
                        regnskapsforer::statuslinjer(&rot, a).into_iter().rfind(|l| !l.starts_with("  ")).into_iter().for_each(|l| println!("{l}"));
                    }
                    i32::from(!aapne.is_empty())
                })
            } else {
                let med_fnr = args.iter().any(|x| x == "--med-fodselsnummer");
                let maal_sti = zip.as_deref().or(til.as_deref()).map(sti).unwrap_or_else(|| regnskapsforer::standardmappe(&rot, a));
                let maal = if zip.is_some() { regnskapsforer::Maal::Zip(&maal_sti) } else { regnskapsforer::Maal::Mappe(&maal_sti) };
                regnskapsforer::skriv_pakke(&rot, a, maal, &dato, med_fnr).map(|k| {
                    k.linjer.into_iter().for_each(&mut si);
                    filer = k.filer;
                    0
                })
            }
        }
        "protokoll" => {
            let a = aar(1);
            if let Err(e) = kjerne::kan_lage_dokumenter(&rot, a) {
                avslutt(&e);
            }
            let flagg = args.iter().position(|x| x == "--dato").map(|i| args.get(i + 1).cloned().unwrap_or_else(|| avslutt(&tr!("--dato trenger møtedatoen, for eksempel --dato 20.05.{neste}. Protokollen er ikke skrevet.", neste = a + 1))));
            let mut forsoek = flagg.clone();
            let aarsslutt = format!("{a}-12-31");
            loop {
                let dato_gf = match forsoek.take() {
                    Some(d) => d,
                    None => {
                        println!("{}", tr!("Protokollen godkjenner årsregnskapet for {a} og vedtar hva som skjer med resultatet.\nDen bygger på det kontrollerte regnskapet. Det eneste Ekorn ikke vet, er når møtet ble holdt.\nEr det ikke holdt ennå, hold det først. Når ingen aksjeeiere motsetter seg det, trengs det ikke noe fysisk møte (aksjeloven § 5-7).\nSkriv datoen møtet faktisk ble holdt, også når fristen er gått ut.", a));
                        match spoer(&format!("{} ", tr!("Hvilken dato ble generalforsamlingen holdt (DD.MM.ÅÅÅÅ)?"))) {
                            Some(d) => d,
                            None => break Err(tr!("Ingen dato oppgitt. Protokollen er ikke skrevet.")),
                        }
                    }
                };
                // En dato som ikke er en dato, eller som ikke er etter året, spørres om igjen, men bare i dialogen.
                let spoer_igjen = flagg.is_none() && veiviser::iso_dato(&dato_gf).is_none_or(|iso| iso <= aarsslutt);
                match kjerne::skriv_protokoll(&rot, a, &dato_gf) {
                    Err(e) if spoer_igjen => println!("{e}\n"),
                    annet => {
                        break annet.map(|k| {
                            k.linjer.into_iter().for_each(&mut si);
                            filer = k.filer;
                            0
                        })
                    }
                }
            }
        }
        "config" => {
            let a = aar(1);
            if let Err(e) = kjerne::kan_lage_dokumenter(&rot, a) {
                avslutt(&e);
            }
            let vedtak = args.iter().position(|x| x == "--vedtaksdato").map(|i| args.get(i + 1).cloned().unwrap_or_else(|| avslutt(&tr!("--vedtaksdato trenger en dato, for eksempel --vedtaksdato 01.06.{a}. Ingenting er skrevet.", a))));
            let mut uten_formuesverdi = false;
            let formue = match args.iter().position(|x| x == "--formuesverdi") {
                Some(i) => Some(args.get(i + 1).and_then(|v| ekorn_core::regnskap::til_ore(v)).filter(|v| *v >= 0).unwrap_or_else(|| avslutt(&tr!("--formuesverdi trenger et beløp i kroner, 0 eller mer, for eksempel --formuesverdi 50000. Ingenting er skrevet.")))),
                // Uten aksjer per 31.12 er den 0, og ingen spørres.
                None if kjerne::aksjeposter_i_aar(&rot, a).is_ok_and(|p| p.is_empty()) => None,
                None => {
                    let poster = kjerne::aksjeposter_i_aar(&rot, a).unwrap_or_default().join(", ");
                    println!("{}\n", tr!("Tallgrunnlaget for innsendingen lages fra det kontrollerte regnskapet. Ett tall står ikke der:"));
                    println!("{}\n", tr!("Formuesverdien av aksjene selskapet eier per 31.12.{a}: {poster}. Den skal i skattemeldingen.\nVerdien per aksje står i aksjeoppgaven (RF-1088), som Skatteetaten sender aksjonærene. Du kan også spørre selskapet du eier aksjer i. Gang den med antallet aksjer, og legg sammen for alle aksjene selskapet eier.\nKostprisen er ikke formuesverdien. Vet du den ikke ennå, skriv «vet ikke»: aksjonærregisteroppgaven trenger den ikke, og kan sendes først.", a, poster));
                    loop {
                        match spoer(&format!("{} ", tr!("Formuesverdien av aksjene (kroner):"))) {
                            None => break None,
                            Some(v) if kjerne::vet_ikke(&v) => {
                                uten_formuesverdi = true;
                                break None;
                            }
                            Some(v) => match ekorn_core::regnskap::til_ore(&v).filter(|v| *v >= 0) {
                                Some(ore) => break Some(ore),
                                None => println!("  {}", tr!("«{v}» er ikke et beløp. Skriv det i kroner, for eksempel 50000. Vet du det ikke ennå, skriv «vet ikke»: bilag, gjennomgang og protokoll kan gjøres i mellomtiden.", v)),
                            },
                        }
                    }
                }
            };
            match formue {
                None if uten_formuesverdi => kjerne::skriv_config_uten_formuesverdi(&rot, a, vedtak.as_deref()).map(|k| {
                    k.linjer.into_iter().for_each(&mut si);
                    filer = k.filer;
                    0
                }),
                None if !kjerne::aksjeposter_i_aar(&rot, a).is_ok_and(|p| p.is_empty()) => Err(tr!("Ingen formuesverdi oppgitt. config.yaml er ikke skrevet. Når du har tallet: ekorn config {a} --formuesverdi <kroner>", a)),
                f => kjerne::skriv_config(&rot, a, f, vedtak.as_deref()).map(|k| {
                    k.linjer.into_iter().for_each(&mut si);
                    filer = k.filer;
                    0
                }),
            }
        }
        "foer" => foer::kjor(&rot, aar(1), &args[2..], &dato).map(|u| {
            vist.extend(u.linjer);
            avvik = u.avvik;
            filer = u.filer;
            u.kode
        }),
        "gjennomgang" => match args.iter().position(|a| a == "--til").map(|i| args.get(i + 1).unwrap_or_else(|| avslutt(&tr!("--til trenger et filnavn, for eksempel --til gjennomgang.md. Ingenting er skrevet.")))) {
            Some(fil) => kjerne::skriv_gjennomgang(&rot, aar(1), Path::new(fil), &dato).map(|g| {
                println!("{}", tr!("Gjennomgangen er skrevet til {fil}.", fil));
                g.funn.iter().for_each(|f| println!("  - {f}"));
                i32::from(!g.funn.is_empty())
            }),
            None => gjennomgang::bygg(&rot, aar(1), &dato).map(|g| {
                print!("{}", g.tekst);
                i32::from(!g.funn.is_empty())
            }),
        },
        "brev" => kjerne::brev(&rot, args.get(1).map(String::as_str), i_dag()).map(|linjer| {
            linjer.into_iter().for_each(&mut si);
            0
        }),
        "frister" if args.get(1).is_some_and(|a| !a.starts_with("--")) => {
            // Fristene for ett regnskapsår, også de som har gått ut.
            let (a, d) = (aar(1), i_dag());
            println!("{}\n", tr!("Fristene for regnskapsåret {aar}:", aar = a));
            for (frist, navn) in kjerne::frister_for(a) {
                let dager = (frist - d).num_days();
                let naar = match dager {
                    0 => tr!("i dag"),
                    1 => tr!("om {n} dag", n = dager),
                    n if n > 1 => tr!("om {n} dager", n),
                    -1 => tr!("gikk ut for 1 dag siden"),
                    n => tr!("gikk ut for {n} dager siden", n = -n),
                };
                let naar = match kjerne::flyttet_fra(frist, navn) {
                    Some(f) => format!("{naar}, {f}"),
                    None => naar,
                };
                let (dato, navn) = (frist.format("%d.%m.%Y"), sprak::tr(navn));
                println!("  {}", tr!("{dato}  {navn} ({naar})", dato, navn, naar));
            }
            println!("\n{}", kjerne::fristregel());
            if args.iter().any(|x| x == "--ics") {
                println!("{}", tr!("--ics virker ikke sammen med et årstall: kalenderfila har fristene for de neste årene. Kjør ekorn frister --ics. Ingenting er skrevet."));
            }
            Ok(0)
        }
        "frister" => {
            let d = i_dag();
            println!("{}\n", tr!("Frister fra {dato}:", dato = d.format("%d.%m.%Y")));
            for (n, f) in kjerne::frister(d).iter().enumerate() {
                let naar = match f.dager {
                    0 => tr!("i dag"),
                    n @ 1 => tr!("om {n} dag", n),
                    n => tr!("om {n} dager", n),
                };
                let naar = match kjerne::flyttet_fra(f.dato, f.navn) {
                    Some(fl) => format!("{naar}, {fl}"),
                    None => naar,
                };
                let (dato, navn, aar) = (f.dato.format("%d.%m.%Y"), sprak::tr(f.navn), f.for_aar);
                let neste = if n == 0 { format!("  {}", tr!("<- neste")) } else { String::new() };
                println!("  {}{neste}", tr!("{dato}  {navn} for {aar} ({naar})", dato, navn, aar, naar));
            }
            println!("\n{}", kjerne::fristregel());
            match args.iter().position(|a| a == "--ics") {
                None => {
                    println!("{}", tr!("Legg fristene i kalenderen din: ekorn frister --ics lager en kalenderfil med varsler."));
                    Ok(0)
                }
                Some(i) => {
                    let fil = args.get(i + 1).map(String::as_str).unwrap_or("frister.ics");
                    kjerne::skriv_kalender(&rot, Path::new(fil), d).map(|linjer| {
                        println!();
                        linjer.iter().for_each(|l| println!("{l}"));
                        0
                    })
                }
            }
        }
        "lov" => {
            use ekorn_core::lov;
            let rest: Vec<&String> = args.iter().skip(1).collect();
            let flagg = |f: &str| rest.iter().any(|a| *a == f);
            let ord: Vec<&str> = rest.iter().map(|a| a.as_str()).filter(|a| !a.starts_with("--")).collect();
            if flagg("--liste") {
                print!("{}", lov::liste());
                Ok(0)
            } else if !flagg("--oppdater") && !flagg("--sok") && ord.len() < 2 {
                avslutt(&tr!("Skriv ekorn lov <lov> <paragraf>, for eksempel ekorn lov asl 8-1. ekorn lov --liste viser lovene, ekorn lov --sok <ord> søker."))
            } else {
                lov::hent(&rot, flagg("--oppdater"), &dato, |m| eprintln!("{m}"))
                    .and_then(|()| {
                        if flagg("--sok") {
                            let ordet = ord.first().copied().unwrap_or_else(|| avslutt(&tr!("--sok trenger et ord, for eksempel --sok utbytte.")));
                            lov::sok(&rot, ordet, ord.get(1).copied())
                        } else if ord.len() >= 2 {
                            lov::vis(&rot, ord[0], ord[1])
                        } else {
                            Ok(format!("{}\n", tr!("Lovteksten er hentet {dato}.", dato)))
                        }
                    })
                    .map(|ut| {
                        print!("{ut}");
                        println!("\n{}", tr!("Dette er lov og forskrift, ikke en tolkning. Er du i tvil, spør regnskapsføreren."));
                        0
                    })
            }
        }
        "logg" => {
            print!("{}", logg::vis(&rot, aaret, 50));
            Ok(0)
        }
        "hjelp" | "help" | "--help" | "-h" | "--hjelp" => {
            print!("{}", hjelp());
            if let Some(l) = paa_engelsk() {
                println!("\n{l}");
            }
            Ok(0)
        }
        ukjent => {
            // Både de norske og de engelske navnene kan være feilskrevet. Forslaget bruker navnet
            // på språket Ekorn snakker.
            let engelsk = sprak::naa() != Sprak::Nb;
            let navn = KOMMANDOER.iter().copied().chain(ENGELSKE_NAVN.iter().map(|(en, _)| *en));
            let naermest = navn.min_by_key(|k| avstand(k, ukjent)).filter(|k| avstand(k, ukjent) <= 2).map(|k| {
                let norsk = ENGELSKE_NAVN.iter().find(|(en, _)| *en == k).map_or(k, |(_, nb)| *nb);
                if engelsk { ENGELSKE_NAVN.iter().find(|(_, nb)| *nb == norsk).map_or(norsk, |(en, _)| *en) } else { norsk }
            });
            let forslag = naermest.map(|k| format!(" {}", tr!("Mente du ekorn {k}?", k))).unwrap_or_default();
            eprintln!("{}", tr!("Ukjent kommando «{ukjent}».{forslag} ekorn hjelp viser alle kommandoene.", ukjent, forslag));
            Ok(2)
        }
    };
    // Å se på status, loggen eller hjelpen er ikke en hendelse.
    if !logget && (["foer", "start", "bilag", "regnskapsforer", "protokoll", "config", "sjekk", "innsending", "kontroller", "laas", "sikre", "les-kopi", "ny-nokkel", "send", "folio"].contains(&kommando.as_str()) || (kommando == "lager" && args.len() > 1)) {
        let utfall = match &resultat {
            Err(e) => Utfall::Feil(e),
            Ok(_) if !avvik.is_empty() => Utfall::Avvik(&avvik),
            Ok(_) => Utfall::Ok,
        };
        if let Err(e) = logg::foer(&rot, &kommando, aaret, &utfall, &vist, &filer) {
            eprintln!("{}", tr!("Merk: {m}", m = e));
        }
    }
    // Har eieren bedt om arbeidskopien, holdes den oppdatert. Går det ikke, sier «ekorn lager» det.
    if ["foer", "bilag", "protokoll", "config", "innsending", "regnskapsforer"].contains(&kommando.as_str()) {
        if let Some(Ok(linjer)) = ekorn_core::lager::Oppsett::fra_miljo().ok().and_then(|o| ekorn_core::lager::arbeidskopi::ved_behov(&rot, &o, ekorn_core::lager::arbeidskopi::naa())) {
            linjer.iter().for_each(|l| eprintln!("{l}"));
        }
    }
    match resultat {
        Ok(kode) => std::process::exit(kode),
        Err(e) => avslutt(&e),
    }
}

/// «Ekorn snakker bokmål: følger maskinens språk.»: språket, og hvor valget kommer fra.
fn spraaket_og_hvorfor() -> String {
    let mappe = utseende::mappe();
    let u = Utseende::les(&mappe).0;
    let navn = spraaknavn(sprak::naa());
    let hvorfor = if let Some(v) = std::env::var(sprak::MILJO).ok().filter(|v| Sprak::fra_kode(v).is_some()) {
        tr!("valgt med {miljo}={v}", miljo = sprak::MILJO, v)
    } else if let Some(s) = Sprak::fra_kode(&u.language) {
        tr!("valgt i innstillingene ({kode} i {fil})", kode = s.kode(), fil = mappe.join(utseende::FIL).display())
    } else {
        tr!("følger maskinens språk")
    };
    tr!("Ekorn snakker {navn}: {hvorfor}.", navn, hvorfor)
}

/// Programmene: versjonen, hvor dette programmet ligger, og om de andre finnes ved siden
/// av det eller i PATH.
fn programmene() -> Vec<doktor::Linje> {
    let mut ut = Vec::new();
    let her = std::env::current_exe().ok();
    let versjon = env!("CARGO_PKG_VERSION");
    ut.push(doktor::Linje::ok(match &her {
        Some(sti) => tr!("Ekorn {versjon} kjører fra {sti}.", versjon, sti = sti.display()),
        None => tr!("Ekorn {versjon}. Hvor programmet ligger, kunne ikke leses.", versjon),
    }));
    let mut andre = vec![("ekorn-mcp", tr!("for språkmodeller")), ("ekorn-tjeneste", tr!("for appene på Mac og Windows"))];
    if cfg!(target_os = "linux") {
        andre.insert(0, ("ekorn-app", tr!("vinduet")));
    }
    for (navn, hva) in andre {
        let ved_siden = her.as_ref().and_then(|h| h.parent()).map(|m| m.join(format!("{navn}{}", std::env::consts::EXE_SUFFIX))).filter(|p| p.is_file());
        match ved_siden.or_else(|| ekorn_core::trygt::program(navn)) {
            Some(sti) => ut.push(doktor::Linje::ok(tr!("{navn} ({hva}): {sti}", navn, hva, sti = sti.display()))),
            None => ut.push(doktor::Linje::advarsel(tr!("{navn} ({hva}) finnes ikke ved siden av ekorn eller i PATH.", navn, hva), Some(tr!("Den følger med nedlastingen fra GitHub, og bygges med cargo build --release. Trenger du den ikke, kan du se bort fra dette.")))),
        }
    }
    ut
}

/// `ekorn doktor`: går gjennom oppsettet og sier hva som må rettes. Endrer ingenting.
/// Gir 1 når noe er et problem (✗), ellers 0.
fn doktor(rot: &Path, kilde: &str) -> i32 {
    let mut deler = vec![doktor::Del { tittel: tr!("Programmene"), linjer: programmene() }];
    deler.extend(doktor::sjekk(rot, kilde, i_dag()));
    deler.push(doktor::Del { tittel: tr!("Språket"), linjer: vec![doktor::Linje::ok(spraaket_og_hvorfor())] });
    println!("{}
", tr!("Ekorn doktor: går gjennom oppsettet. Ingenting endres, og ingenting sendes."));
    for d in &deler {
        println!("{}", d.tittel);
        for l in &d.linjer {
            let mut linjer = l.tekst.lines();
            println!("  {} {}", l.merke.tegn(), linjer.next().unwrap_or_default());
            linjer.for_each(|x| println!("      {x}"));
            if let Some(r) = &l.rett {
                let mut r = r.lines();
                println!("    {} {}", tr!("Rett:"), r.next().unwrap_or_default());
                r.for_each(|x| println!("      {x}"));
            }
        }
        println!();
    }
    let (problemer, _, linje) = doktor::oppsummering(&deler);
    println!("{linje}");
    i32::from(problemer > 0)
}

/// `ekorn sprak [nb|en|system]`: viser språket og hvorfor, eller lagrer et nytt valg i
/// look.json, slik innstillingene i vinduet gjør.
fn sprak_kommando(valg: Option<&str>) -> Result<i32, String> {
    let mappe = utseende::mappe();
    let fil = mappe.join(utseende::FIL);
    let (u, feil) = Utseende::les(&mappe);
    let miljo = std::env::var(sprak::MILJO).ok().filter(|v| Sprak::fra_kode(v).is_some());
    let Some(valg) = valg else {
        println!("{}", spraaket_og_hvorfor());
        if let Some(f) = feil {
            println!("{}", tr!("Merk: {m}", m = f));
        }
        println!("{}", tr!("Bytt med ekorn sprak nb, ekorn sprak en, eller ekorn sprak system for å følge maskinen. Det som går til myndighetene og regnskapsføreren er alltid på bokmål."));
        // Det samme på det andre språket, til den som ikke leser dette. Med vilje utenfor `tr!`.
        if miljo.is_none() {
            println!();
            println!("{}", match sprak::naa() {
                Sprak::Nb => "In English: Ekorn speaks Norwegian (bokmål) now. Switch to English with: ekorn sprak en",
                Sprak::En => "På norsk: Ekorn snakker engelsk nå. Bytt til bokmål med: ekorn sprak nb",
            });
        }
        return Ok(0);
    };
    let kode = match valg.trim().to_lowercase().as_str() {
        "system" => "system",
        annet => match Sprak::fra_kode(annet) {
            Some(s) => s.kode(),
            None => return Err(tr!("«{valg}» er ikke et språk Ekorn kan. Skriv ekorn sprak nb, ekorn sprak en eller ekorn sprak system. Ingenting er endret.", valg)),
        },
    };
    if let Some(f) = feil {
        return Err(tr!("{fil} kan ikke leses, så språket lagres ikke der: {f} Ingenting er endret.", fil = fil.display(), f));
    }
    if u.language == kode {
        let navn = Sprak::fra_kode(kode).map(spraaknavn).unwrap_or_else(|| tr!("maskinens språk"));
        println!("{}", tr!("Språket er allerede {navn}. Ingenting er endret.", navn));
        return Ok(0);
    }
    // Samme fil og samme lagring som innstillingene i vinduet; koden er alt kontrollert.
    let ny = Utseende { language: kode.to_string(), ..u.clone() };
    ny.lagre(&mappe).map_err(|e| tr!("Kunne ikke skrive {fil}: {e} Ingenting er endret.", fil = fil.display(), e))?;
    // Det som står resten av denne kjøringen, på det nye språket.
    let ny_spraak = Sprak::fra_kode(kode).unwrap_or_else(maskinens_spraak);
    if miljo.is_none() {
        sprak::sett(ny_spraak);
    }
    if let Some(v) = miljo {
        println!("{}", tr!("Valget er lagret i {fil}.", fil = fil.display()));
        println!("{}", tr!("Merk: {miljo}={v} er satt, og bestemmer språket så lenge den står. Fjern den for å bruke valget ditt.", miljo = sprak::MILJO, v));
        return Ok(0);
    }
    if kode == "system" {
        println!("{}", tr!("Ekorn følger nå maskinens språk."));
    }
    println!("{}", match ny_spraak {
        Sprak::Nb => tr!("Ekorn snakker nå bokmål."),
        Sprak::En => tr!("Ekorn snakker nå engelsk."),
    });
    println!("{}", tr!("Valget er lagret i {fil}.", fil = fil.display()));
    Ok(0)
}

/// Testene kjører Ekorn uten terminal. Bare en utviklerbygging (`cargo test`) lar dem
/// late som: en utgave bygget med `--release` ser aldri på `EKORN_PROEVE_TASTATUR`.
fn proeve() -> bool {
    cfg!(debug_assertions) && std::env::var_os("EKORN_PROEVE_TASTATUR").is_some_and(|v| v == "1")
}

/// Å sende og å låse skal bekreftes av eieren selv. Et svar fra et skript, en pipe eller en
/// AI-assistent med skall er ikke en bekreftelse: Ekorn spør bare når både inndata og utdata
/// er en terminal.
fn ved_tastaturet(hva: &str) -> Result<(), String> {
    use std::io::IsTerminal;
    if (std::io::stdin().is_terminal() && std::io::stdout().is_terminal()) || proeve() {
        return Ok(());
    }
    Err(tr!("{hva}, og må bekreftes av eieren ved tastaturet: kjør kommandoen selv i en terminal, eller bruk Ekorn-vinduet. Ingenting er endret.", hva))
}

/// Husker låsene som er signert med eierens nøkkel, så en signatur som blir borte, oppdages.
fn husk_signerte(rot: &Path) {
    if let Ok(o) = ekorn_core::lager::Oppsett::fra_miljo() {
        laas::husk_signerte(rot, &o);
    }
}

/// Stiller et spørsmål i terminalen. `None` når det ikke kommer noe svar.
fn spoer(ledetekst: &str) -> Option<String> {
    use std::io::Write;
    // En tom linje er ikke et svar: spørsmålet stilles igjen. Slutt på inndata avbryter.
    loop {
        print!("{ledetekst}");
        std::io::stdout().flush().ok();
        let mut linje = String::new();
        match std::io::stdin().read_line(&mut linje) {
            Ok(n) if n > 0 && !linje.trim().is_empty() => return Some(linje.trim().to_string()),
            Ok(n) if n > 0 => println!("  {}", tr!("Skriv svaret og trykk Enter. Ctrl+C avbryter uten at noe skrives.")),
            _ => return None,
        }
    }
}

fn avslutt(melding: &str) -> ! {
    eprintln!("{melding}");
    std::process::exit(2)
}
