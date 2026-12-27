//! `ekorn foer <år>`: veiviseren i terminalen. All logikk ligger i kjernen
//! (`ekorn_core::veiviser`). Her vises ett spørsmål om gangen, og svaret leses.

use std::io::{IsTerminal, Write};
use std::path::Path;

use ekorn_core::kjerne::{self, Kontroll};
use ekorn_core::regnskap::kr;
use ekorn_core::tr;
use ekorn_core::veiviser::{self, Feltslag, Spoersmaal, Veiviser};

/// Det som skal vises og føres i loggen når kommandoen er ferdig.
pub struct Utfall {
    pub kode: i32,
    pub linjer: Vec<String>,
    pub avvik: Vec<String>,
    pub filer: Vec<std::path::PathBuf>,
}

/// Ordene i en tekst, til linjebryting. Et mellomrom mellom to siffer bryter ikke: «1 250,50»
/// og «-2 000 kr» skal stå på samme linje.
pub(crate) fn ord(tekst: &str) -> Vec<String> {
    let tegn: Vec<char> = tekst.chars().collect();
    let mut ut: Vec<String> = Vec::new();
    let mut naa = String::new();
    let mut i = 0;
    while i < tegn.len() {
        let c = tegn[i];
        if !c.is_whitespace() {
            naa.push(c);
            i += 1;
            continue;
        }
        let tall_rundt = i > 0 && tegn[i - 1].is_ascii_digit() && tegn.get(i + 1).is_some_and(char::is_ascii_digit) && !naa.is_empty() && c != '\n';
        if tall_rundt {
            naa.push(c);
        } else if !naa.is_empty() {
            ut.push(std::mem::take(&mut naa));
        }
        i += 1;
    }
    if !naa.is_empty() {
        ut.push(naa);
    }
    ut
}

pub(crate) fn brekk(tekst: &str, innrykk: &str) -> String {
    let mut ut = String::new();
    let mut lengde = 0;
    for ord in ord(tekst) {
        let ord = ord.as_str();
        if lengde > 0 && lengde + ord.chars().count() + 1 > 78 {
            ut.push('\n');
            lengde = 0;
        }
        ut += if lengde == 0 { innrykk } else { " " };
        ut += ord;
        lengde += ord.chars().count() + 1;
    }
    ut
}

const LOVER: [(&str, &str); 6] = [("asl", "aksjeloven"), ("rskl", "regnskapsloven"), ("sktl", "skatteloven"), ("bokfl", "bokføringsloven"), ("bokff", "bokføringsforskriften"), ("sktfvl", "skatteforvaltningsloven")];

/// «asl 8-1» som «aksjeloven § 8-1».
fn lovnavn(henvisning: &str) -> String {
    match henvisning.split_once(' ') {
        Some((lov, paragraf)) => format!("{} § {paragraf}", LOVER.iter().find(|(k, _)| *k == lov).map(|(_, n)| *n).unwrap_or(lov)),
        None => henvisning.to_string(),
    }
}

/// Det første ordet i et valg, uten tegn etter: «Ja, …» gir «ja».
fn foerste_ord(tekst: &str) -> String {
    tekst.split(|c: char| !c.is_alphanumeric()).next().unwrap_or_default().to_lowercase()
}

/// Ja og nei som svar: «ja» velger valget som begynner med Ja (eller Yes), «nei» det som
/// begynner med Nei (eller No), når nettopp ett valg gjør det.
fn ja_nei(s: &Spoersmaal) -> (Option<usize>, Option<usize>) {
    let eneste = |ord: [&str; 2]| {
        let treff: Vec<usize> = s.valg.iter().enumerate().filter(|(_, v)| ord.contains(&foerste_ord(&v.tekst).as_str())).map(|(i, _)| i).collect();
        (treff.len() == 1).then(|| treff[0])
    };
    (eneste(["ja", "yes"]), eneste(["nei", "no"]))
}

/// Viser spørsmålet. Passer noen av svarene bedre enn de andre, vises bare de, til eieren ber om alle.
fn vis_spoersmaal(s: &Spoersmaal, nr: usize, i_alt: usize) {
    println!("\n{}", tr!("Steg {nr} av {i_alt}: {tittel}", nr, i_alt, tittel = s.tittel));
    println!("{}", brekk(&s.tekst, ""));
    for h in &s.hjelp {
        println!("\n{}", brekk(h, "  "));
    }
    println!();
    let faerre = har_flere_svar(s);
    vis_valg(s, 0..if faerre { s.vanlige } else { s.valg.len() });
    if faerre {
        println!("  v) {}", tr!("Vis alle svarene ({antall} til)", antall = s.valg.len() - s.vanlige));
    }
    if !s.lov.is_empty() {
        let navn: Vec<String> = s.lov.iter().map(|l| lovnavn(l)).collect();
        println!("\n  {}", tr!("Loven: {lover}. Slå opp teksten med for eksempel ekorn lov {forste}", lover = navn.join(", "), forste = s.lov[0]));
    }
}

/// Om noen av svarene holdes tilbake til eieren ber om dem.
fn har_flere_svar(s: &Spoersmaal) -> bool {
    (1..s.valg.len()).contains(&s.vanlige)
}

fn vis_valg(s: &Spoersmaal, hvilke: std::ops::Range<usize>) {
    for (i, v) in s.valg.iter().enumerate().take(hvilke.end).skip(hvilke.start) {
        if s.valg.len() == 1 && !v.felt.is_empty() && v.sperret.is_none() {
            continue;
        }
        println!("  {}) {}", i + 1, v.tekst);
        println!("{}", brekk(&v.forklaring, "       "));
        if let Some(grunn) = &v.sperret {
            println!("{}", brekk(&tr!("Kan ikke velges: {grunn}", grunn), "       "));
        }
    }
}

fn vis_nye_ferdige(vv: &Veiviser, vist: &mut usize) {
    for f in &vv.ferdige[(*vist).min(vv.ferdige.len())..] {
        println!("  ✓ {} → {}", f.tittel, f.utfall);
        if f.automatisk {
            println!("{}", brekk(&tr!("Ført etter regel. {grunn}", grunn = f.grunn), "      "));
        }
        if let Some(flagg) = &f.flagg {
            println!("{}", brekk(&tr!("Merk: {m}", m = flagg), "      "));
        }
    }
    *vist = vv.ferdige.len();
}

/// Det som gjenstår etter at regnskapet er skrevet, med fristene.
fn gjenstaar(rot: &Path, aar: i32, vv: &Veiviser) -> String {
    // En frist som har gått ut, sier det: datoen alene ser ut som en frist som kommer.
    let frist = |navn: &str| {
        kjerne::frister_for(aar)
            .into_iter()
            .find(|(_, n)| n.contains(navn))
            .map(|(d, _)| {
                let dato = d.format("%d.%m.%Y").to_string();
                match (ekorn_core::i_dag() - d).num_days() {
                    n if n <= 0 => dato,
                    1 => format!("{dato}, {}", tr!("gikk ut for 1 dag siden")),
                    n => format!("{dato}, {}", tr!("gikk ut for {n} dager siden", n)),
                }
            })
            .unwrap_or_default()
    };
    let mut ut = format!("\n{}\n", tr!("Dette gjenstår for {aar}:", aar));
    let paakrevd = vv.bilag.iter().filter(|b| b.paakrevd).count();
    // Kjøres --skriv på nytt, kan bilagene allerede være lagt ved.
    let mangler = kjerne::bilag(rot, aar).map(|r| r.iter().filter(|r| r.krav.paakrevd && r.filer.is_empty()).count()).unwrap_or(paakrevd);
    if vv.bilag.is_empty() {
        ut += &format!("  1. {}\n", tr!("Bilag: året trenger ingen utover bankens egne utskrifter."));
    } else if mangler == 0 {
        ut += &format!("  1. {}\n", tr!("Bilagene: alle påkrevde er lagt ved (ekorn bilag {aar} viser lista).", aar));
    } else {
        let anbefalte = vv.bilag.len() - paakrevd;
        ut += &format!("  1. {}\n", tr!("Legg ved bilagene ({mangler}, {anbefalte} anbefalte): ekorn bilag {aar}", mangler = kjerne::bilag_mangler(mangler), anbefalte, aar));
    }
    let flagg: Vec<&str> = vv.ferdige.iter().filter_map(|f| f.flagg.as_deref()).collect();
    if !flagg.is_empty() {
        ut = format!("\n{}\n{}\n{ut}", tr!("Merk, og ta det med regnskapsføreren:"), flagg.iter().map(|f| brekk(&format!("- {f}"), "  ")).collect::<Vec<_>>().join("\n"));
    }
    ut += &format!("  2. {}\n", tr!("La gjerne regnskapsføreren se over: ekorn gjennomgang {aar} --til gjennomgang-{aar}.md", aar));
    ut += &format!("  3. {}\n", tr!("Protokoll for generalforsamlingen (frist {frist}): ekorn protokoll {aar}", frist = frist("generalforsamling"), aar));
    ut += &format!("  4. {}\n", tr!("Tallgrunnlag og filer til myndighetene: ekorn config {aar}, så ekorn innsending {aar}", aar));
    ut += &format!("       {}\n", tr!("Aksjonærregisteroppgaven: frist {frist}", frist = frist("Aksjonærregister")));
    ut += &format!("       {}\n", tr!("Skattemeldingen: frist {frist}", frist = frist("Skattemeldingen")));
    ut += &format!("       {}\n", tr!("Årsregnskapet til Regnskapsregisteret: frist {frist}", frist = frist("Årsregnskapet")));
    ut += &format!("  5. {}\n", tr!("Send inn, ett dokument om gangen: ekorn send {aar} <dokument> (første gang: docs/maskinporten.md)", aar));
    ut += &format!("  6. {}\n", tr!("Lås året når alt er sendt inn og bekreftet: ekorn laas {aar}", aar));
    // Navnet på nøkkeltallet kan være oversatt; skatten står uansett på samme plass i lista.
    let skattekostnad = ["Skattekostnad", "Tax expense"].map(String::from).into_iter().chain([ekorn_core::sprak::tr("Skattekostnad")]).collect::<Vec<_>>();
    if let Some((_, skatt)) = vv.noekkeltall.iter().find(|(n, v)| skattekostnad.contains(n) && *v > 0) {
        let skatt = kr(*skatt);
        ut += &format!("\n{}\n", tr!("Betalbar skatt for {aar} er {skatt}. Den står som gjeld i balansen til den er betalt til Skatteetaten.", aar, skatt));
    }
    ut += &format!("\n{}", tr!("ekorn (uten noe mer) viser når som helst hvor du står."));
    ut
}

/// Regnskapet er skrevet fra svarene som står: si det, og hva som er neste steg.
fn allerede_skrevet(rot: &Path, aar: i32) -> String {
    let linje = tr!("Regnskapet for {aar} er allerede skrevet fra disse svarene. Ingenting er endret.", aar);
    println!("{linje}");
    println!("{}", tr!("Vil du endre et svar: ekorn foer {aar} --angre <id> (id-ene står i {fil}).", aar, fil = format!("{aar}/{}", kjerne::SVARFIL)));
    if let Some(neste) = kjerne::status(rot, aar).neste {
        println!("\n{}", tr!("Neste: {neste}", neste));
    }
    println!("{}", tr!("ekorn (uten noe mer) viser når som helst hvor du står."));
    linje
}

/// Svar fra en assistent bekreftes av eieren ved tastaturet før regnskapet skrives: med
/// standard inn fra et skript eller en annen prosess skrives ingenting.
fn bekreft_ved_tastaturet(rot: &Path, aar: i32) -> Result<(), String> {
    let Some(b) = ekorn_core::vindu::steg::bekreft_svarene(rot, aar) else { return Ok(()) };
    let grunn = kjerne::ubekreftet_feil(rot, aar).unwrap_or_default();
    if !std::io::stdin().is_terminal() {
        return Err(format!("{grunn}\n{}", tr!("Bekreftelsen skrives av eieren ved tastaturet: standard inn er ikke en terminal, så ingenting er bekreftet.")));
    }
    println!("{}\n\n{}\n", b.tittel, brekk(&b.tekst, ""));
    print!("{}: ", b.felt);
    std::io::stdout().flush().ok();
    let mut linje = String::new();
    std::io::stdin().read_line(&mut linje).map_err(|e| e.to_string())?;
    if !b.godtar(&linje) {
        return Err(tr!("Svarene er ikke bekreftet, og regnskapet er ikke skrevet."));
    }
    let n = kjerne::bekreft_svar(rot, aar, &b.avtrykk)?;
    let _ = ekorn_core::logg::foer_svar(rot, "bekreft", Some(aar), &Ok(tr!("Eieren bekreftet {n} svar fra assistenten.", n)));
    Ok(())
}

/// Uten tastatur kommer svaret fra et skript eller en assistent: det er et forslag eieren
/// bekrefter før regnskapet skrives.
fn lagre_svar(rot: &Path, aar: i32, s: &Spoersmaal, valg: &str, felt: &[(&str, &str)], ved_tastaturet: bool) -> Result<kjerne::Svarutfall, String> {
    if ved_tastaturet { kjerne::veiviser_svar(rot, aar, s, valg, felt) } else { kjerne::veiviser_svar_fra_assistent(rot, aar, s, valg, felt) }
}

fn skriv(rot: &Path, aar: i32, overskriv: bool, dato: &str) -> Result<Utfall, String> {
    bekreft_ved_tastaturet(rot, aar)?;
    let vv = kjerne::veiviser_naa(rot, aar)?;
    let Kontroll { linjer, avvik, filer } = kjerne::veiviser_skriv(rot, aar, overskriv, dato)?;
    linjer.iter().for_each(|l| println!("{l}"));
    if avvik.is_empty() {
        println!("{}", gjenstaar(rot, aar, &vv));
    } else {
        avvik.iter().for_each(|a| println!("  - {a}"));
    }
    Ok(Utfall { kode: i32::from(!avvik.is_empty()), linjer, avvik, filer })
}

pub fn kjor(rot: &Path, aar: i32, args: &[String], dato: &str) -> Result<Utfall, String> {
    let har = |flagg: &str| args.iter().any(|a| a == flagg);
    if dato.get(..4).and_then(|a| a.parse::<i32>().ok()).is_some_and(|i_aar| aar >= i_aar) {
        return Err(tr!("{aar} er ikke over. Et regnskapsår føres når det er slutt, etter 31.12.{aar}. Ingenting er lagret, heller ikke fila fra banken. Last den ned etter nyttår, og kjør da ekorn foer {aar} --bank <fil>. Til da viser ekorn hva som gjenstår for årene før.", aar));
    }
    // En åpningsbalanse som ikke går opp, stopper året før fila fra banken legges inn.
    if let Some(m) = kjerne::aapning_uferdig(rot, aar).filter(|_| !rot.join(aar.to_string()).join("regnskap.md").exists()) {
        return Err(m);
    }
    // Med --neste og --svar er standard ut bare JSON, så det som ellers sies der, går til standard feil.
    let si = |melding: String| if har("--neste") || har("--svar") { eprintln!("{melding}") } else { println!("{melding}") };
    if let Some(i) = args.iter().position(|a| a == "--bank") {
        let fil = args.get(i + 1).ok_or_else(|| tr!("--bank trenger fila fra banken, for eksempel --bank ~/Nedlastinger/transaksjoner.csv. Ingenting er lagret."))?;
        let h = kjerne::veiviser_hent_bankfil(rot, aar, Path::new(fil))?;
        let lagt = if h.antall == 1 { tr!("1 linje er lagt i {aar}/bankeksport.csv. Fila fra banken står urørt.", aar) } else { tr!("{n} linjer er lagt i {aar}/bankeksport.csv. Fila fra banken står urørt.", n = h.antall, aar) };
        si(format!("{lagt}\n{}", h.merknader.iter().map(|m| format!("{}\n", tr!("Merk: {m}", m))).collect::<String>()));
    }
    if let Some(i) = args.iter().position(|a| a == "--megler") {
        let fil = args.get(i + 1).ok_or_else(|| tr!("--megler trenger fila fra megleren, for eksempel --megler ~/Nedlastinger/megler.csv. Ingenting er lagret."))?;
        let n = kjerne::veiviser_hent_megler(rot, aar, Path::new(fil))?;
        si(if n == 1 { tr!("1 linje er lagt i {aar}/megler.csv. Fila fra megleren står urørt.", aar) } else { tr!("{n} linjer er lagt i {aar}/megler.csv. Fila fra megleren står urørt.", n, aar) });
    }
    let g = kjerne::veiviser_grunnlag(rot, aar)?;
    if let Some(i) = args.iter().position(|a| a == "--angre") {
        let id = args.get(i + 1).ok_or_else(|| tr!("--angre trenger id-en til svaret, for eksempel linje-4. Id-ene står i {aar}/svar.yaml. Ingenting er endret.", aar))?;
        return match kjerne::veiviser_angre(rot, aar, Some(id))? {
            Some(_) => {
                println!("{}", tr!("Svaret på {id} er tatt tilbake. Kjør ekorn foer {aar} for å svare på nytt.", id, aar));
                Ok(Utfall { kode: 0, linjer: vec![tr!("Svaret på {id} er tatt tilbake.", id)], avvik: Vec::new(), filer: Vec::new() })
            }
            None => Err(tr!("Det finnes ikke noe svar med id «{id}». Id-ene står i {fil}. Ingenting er endret.", id, fil = format!("{aar}/{}", kjerne::SVARFIL))),
        };
    }
    if har("--neste") {
        let vv = veiviser::kjor(&g)?;
        println!("{:#}", veiviser::til_json(&vv, None));
        return Ok(Utfall { kode: 0, linjer: Vec::new(), avvik: Vec::new(), filer: Vec::new() });
    }
    if let Some(i) = args.iter().position(|a| a == "--svar") {
        let vv = veiviser::kjor(&g)?;
        let avvis = |vv: &Veiviser, grunn: String| {
            println!("{:#}", veiviser::til_json(vv, Some(&grunn)));
            Ok(Utfall { kode: 1, linjer: vec![tr!("Svaret ble avvist: {grunn}", grunn)], avvik: vec![grunn], filer: Vec::new() })
        };
        let (Some(id), Some(valg)) = (args.get(i + 1), args.get(i + 2)) else {
            return avvis(&vv, tr!("--svar trenger spørsmålets id og valgets id: ekorn foer {aar} --svar <id> <valg-id> [felt=verdi ...]", aar));
        };
        // «linje-4» (linje 4 i bankeksporten) virker fortsatt, slik id-ene var før.
        let Some(s) = vv.neste.as_ref().filter(|s| s.id == veiviser::los_id(&g.bank, id)) else {
            let venter = vv.neste.as_ref().map(|s| tr!("Spørsmålet som venter er «{id}».", id = s.id)).unwrap_or_else(|| tr!("Ingen spørsmål venter."));
            return avvis(&vv, tr!("Svaret gjelder «{id}». {venter}", id, venter));
        };
        let mut felt: Vec<(&str, &str)> = Vec::new();
        for a in args[i + 3..].iter().take_while(|a| !a.starts_with("--")) {
            match a.split_once('=') {
                Some((k, v)) => felt.push((k, v)),
                None => return avvis(&vv, tr!("«{a}» er ikke på formen felt=verdi.", a)),
            }
        }
        return match lagre_svar(rot, aar, s, valg, &felt, std::io::stdin().is_terminal())? {
            kjerne::Svarutfall::Avvist(grunn) => avvis(&vv, grunn),
            kjerne::Svarutfall::Lagret(etter) => {
                println!("{:#}", veiviser::til_json(&etter, None));
                let felt = felt.iter().map(|(k, v)| format!(" {k}={v}")).collect::<String>();
                Ok(Utfall { kode: 0, linjer: vec![tr!("Svar på {id}: {valg}{felt}", id, valg, felt)], avvik: Vec::new(), filer: Vec::new() })
            }
        };
    }
    if har("--skriv") {
        return skriv(rot, aar, har("--overskriv"), dato);
    }
    // Er regnskapet alt skrevet fra svarene som står, er det ingenting å gjøre her.
    let foer_start = kjerne::veiviser_naa(rot, aar)?;
    if foer_start.neste.is_none() && foer_start.utenfor.is_none() && foer_start.regnskap_md.is_some() && std::fs::read_to_string(rot.join(aar.to_string()).join("regnskap.md")).ok() == foer_start.regnskap_md {
        return Ok(Utfall { kode: 0, linjer: vec![allerede_skrevet(rot, aar)], avvik: Vec::new(), filer: Vec::new() });
    }
    let navn = &g.selskap.navn;
    println!("{}", tr!("Regnskap {aar} for {navn}", aar, navn));
    println!("{}", brekk(&ekorn_core::veiviser::steg_forklaring(&foer_start), ""));
    if let Some(merk) = kjerne::eksempeldata(&g.selskap) {
        println!("\n{}", brekk(&merk, ""));
    }
    if foer_start.neste.is_some() && foer_start.ferdige.iter().any(|f| !f.automatisk) {
        let (nr, i_alt) = (foer_start.ferdige.len() + 1, foer_start.steg_i_alt.max(foer_start.ferdige.len() + 1));
        println!("\n{}", tr!("Du fortsetter fra steg {nr} av {i_alt}.", nr, i_alt));
    }
    println!();
    // Leses linje for linje, uten å holde på standard inn: bekreftelsen til slutt leser den også.
    let les = |ledetekst: &str| -> Option<String> {
        print!("{ledetekst}");
        std::io::stdout().flush().ok();
        let mut linje = String::new();
        match std::io::stdin().read_line(&mut linje) {
            Ok(n) if n > 0 => Some(linje.trim().to_string()),
            _ => None,
        }
    };
    let mut vist = 0;
    // Det som ble svart i denne økta, til loggen.
    let mut svart: Vec<String> = Vec::new();
    let pause = |svart: Vec<String>, vv: &Veiviser| {
        if vv.ferdige.iter().any(|f| !f.automatisk) {
            println!("\n{}", tr!("Svarene er lagret i {fil}. Kjør ekorn foer {aar} for å fortsette.", fil = format!("{aar}/{}", kjerne::SVARFIL), aar));
        } else {
            println!("\n{}", tr!("Ingen svar er gitt ennå. Kjør ekorn foer {aar} når du vil begynne.", aar));
        }
        let mut linjer = svart;
        linjer.push(tr!("{ferdige} av {i_alt} steg er ferdige.", ferdige = vv.ferdige.len(), i_alt = vv.steg_i_alt.max(vv.ferdige.len())));
        Ok(Utfall { kode: 0, linjer, avvik: Vec::new(), filer: Vec::new() })
    };
    // Tar tilbake det siste svaret, og viser lista på nytt bare fra det steget.
    let angre = |vv: &Veiviser, vist: &mut usize, svart: &mut Vec<String>| -> Result<(), String> {
        match kjerne::veiviser_angre(rot, aar, None)? {
            Some(id) => {
                let tittel = vv.ferdige.iter().find(|f| f.id == id).map(|f| f.tittel.clone()).or_else(|| vv.neste.as_ref().filter(|s| s.id == id).map(|s| s.tittel.clone())).unwrap_or(id.clone());
                println!("{}", tr!("Svaret på «{tittel}» er tatt tilbake.", tittel));
                svart.push(tr!("Angret svaret på «{tittel}».", tittel));
                *vist = vv.ferdige.iter().position(|f| f.id == id).unwrap_or(vv.ferdige.len()).min(*vist);
            }
            None => println!("{}", tr!("Det er ingen svar å angre.")),
        }
        Ok(())
    };
    // En merknad gjelder hele året, og skrives én gang, ikke ved hvert spørsmål.
    let mut merket: Vec<String> = Vec::new();
    loop {
        let vv = kjerne::veiviser_naa(rot, aar)?;
        vis_nye_ferdige(&vv, &mut vist);
        vv.merknader.iter().filter(|m| !merket.contains(m)).for_each(|m| println!("{}", brekk(&tr!("Merk: {m}", m), "  ")));
        merket.clone_from(&vv.merknader);
        if let Some(grunn) = &vv.utenfor {
            println!();
            grunn.lines().for_each(|l| println!("{}", brekk(l, "")));
            if let Some(id) = &vv.utenfor_svar {
                println!("\n{}", tr!("Ta tilbake svaret med: ekorn foer {aar} --angre {id}", aar, id));
            }
            svart.push(grunn.lines().next().unwrap_or_default().to_string());
            return Ok(Utfall { kode: 1, linjer: svart, avvik: vec![grunn.lines().next().unwrap_or_default().to_string()], filer: Vec::new() });
        }
        let Some(s) = &vv.neste else {
            println!("\n{}", tr!("Alt er besvart. Slik blir {aar}:", aar));
            for (navn, verdi) in &vv.noekkeltall {
                println!("  {navn:<38}{:>16}", kr(*verdi));
            }
            if std::fs::read_to_string(rot.join(aar.to_string()).join("regnskap.md")).ok() == vv.regnskap_md {
                println!();
                svart.push(allerede_skrevet(rot, aar));
                return Ok(Utfall { kode: 0, linjer: svart, avvik: Vec::new(), filer: Vec::new() });
            }
            loop {
                match les(&format!("\n{} ", tr!("Skrive regnskapet ({aar}/regnskap.md) og kontrollere det? (j = ja, n = ikke nå, a = angre forrige svar)", aar))).map(|s| s.to_lowercase()).as_deref() {
                    Some("j" | "ja" | "y" | "yes") => {
                        let mut u = skriv(rot, aar, har("--overskriv"), dato)?;
                        svart.append(&mut u.linjer);
                        u.linjer = svart;
                        return Ok(u);
                    }
                    Some("a" | "u") => {
                        angre(&vv, &mut vist, &mut svart)?;
                        break;
                    }
                    Some("n" | "nei" | "no" | "q") | None => {
                        println!("{}", tr!("Ingenting er skrevet. Svarene står i {fil}. Skriv regnskapet senere med: ekorn foer {aar} --skriv", fil = format!("{aar}/{}", kjerne::SVARFIL), aar));
                        svart.push(tr!("Alt er besvart, regnskapet er ikke skrevet."));
                        return Ok(Utfall { kode: 0, linjer: svart, avvik: Vec::new(), filer: Vec::new() });
                    }
                    Some(_) => println!("  {}", tr!("Svar j, n eller a.")),
                }
            }
            continue;
        };
        vis_spoersmaal(s, vv.ferdige.len() + 1, vv.steg_i_alt.max(vv.ferdige.len() + 1));
        // Er det bare ett valg, spørres det rett om feltet.
        let bare_ett = s.valg.len() == 1 && s.valg[0].sperret.is_none() && !s.valg[0].felt.is_empty();
        let ja_nei = ja_nei(s);
        let valgt = loop {
            if bare_ett {
                break Some(&s.valg[0]);
            }
            let antall = s.valg.len();
            let ledetekst = match ja_nei {
                (Some(_), Some(_)) => tr!("Svar med et tall fra 1 til {antall} (eller ja/nei) (a = angre forrige svar, q = avslutt):", antall),
                (Some(_), None) => tr!("Svar med et tall fra 1 til {antall} (eller ja) (a = angre forrige svar, q = avslutt):", antall),
                (None, Some(_)) => tr!("Svar med et tall fra 1 til {antall} (eller nei) (a = angre forrige svar, q = avslutt):", antall),
                (None, None) => tr!("Svar med et tall fra 1 til {antall} (a = angre forrige svar, q = avslutt):", antall),
            };
            let Some(svar) = les(&format!("\n{ledetekst} ")) else {
                return pause(svart, &vv);
            };
            let nr = match (svar.to_lowercase().as_str(), ja_nei) {
                ("q", _) => return pause(svart, &vv),
                ("a" | "u", _) => break None,
                ("v", _) if har_flere_svar(s) => {
                    println!();
                    vis_valg(s, s.vanlige..s.valg.len());
                    continue;
                }
                ("ja" | "j" | "yes" | "y", (Some(ja), _)) => Some(ja),
                ("nei" | "n" | "no", (_, Some(nei))) => Some(nei),
                (tall, _) => tall.parse::<usize>().ok().and_then(|n| n.checked_sub(1)),
            };
            match nr.and_then(|n| s.valg.get(n).map(|v| (n, v))) {
                Some((n, v)) if v.sperret.is_some() => println!("{}", brekk(&tr!("Valg {nr} kan ikke brukes: {grunn}", nr = n + 1, grunn = v.sperret.as_deref().unwrap_or_default()), "  ")),
                Some((_, v)) => break Some(v),
                None if svar.is_empty() => println!("  {}", tr!("Skriv tallet for valget, fra 1 til {antall}.", antall)),
                None => println!("  {}", tr!("«{svar}» er ikke et av valgene.", svar)),
            }
        };
        let Some(valgt) = valgt else {
            angre(&vv, &mut vist, &mut svart)?;
            continue;
        };
        // Feltene, ett om gangen. En skrivefeil spørres om igjen med en gang.
        let mut felt: Vec<(String, String)> = Vec::new();
        let mut avbrutt = false;
        'felt: for f in &valgt.felt {
            let hint = match &f.slag {
                Feltslag::Belop => format!(" {}", tr!("(kroner)")),
                Feltslag::Dato => format!(" {}", tr!("(DD.MM.ÅÅÅÅ)")),
                _ => String::new(),
            };
            if let Feltslag::Valg(alternativer) = &f.slag {
                println!("  {}", f.ledetekst);
                alternativer.iter().enumerate().for_each(|(i, (_, tekst))| println!("    {}) {tekst}", i + 1));
            }
            let verdi = loop {
                // Overalt: a går tilbake, q avslutter. Svarene som er gitt, er lagret.
                let ledetekst = match &f.slag {
                    Feltslag::Valg(a) => format!("  {} ", tr!("Svar med et tall fra 1 til {antall} (a = tilbake, q = avslutt):", antall = a.len())),
                    _ => {
                        let taster = if f.valgfritt { tr!("(a = tilbake, tomt = 0, q = avslutt)") } else { tr!("(a = tilbake, q = avslutt)") };
                        format!("  {}{hint} {taster}: ", f.ledetekst)
                    }
                };
                let Some(svar) = les(&ledetekst) else { return pause(svart, &vv) };
                match svar.to_lowercase().as_str() {
                    "a" | "u" => {
                        avbrutt = true;
                        break 'felt;
                    }
                    "q" => return pause(svart, &vv),
                    _ => {}
                }
                let svar = match &f.slag {
                    Feltslag::Valg(a) => match svar.parse::<usize>().ok().and_then(|n| n.checked_sub(1)).and_then(|n| a.get(n)) {
                        Some((id, _)) => id.clone(),
                        None if svar.is_empty() => {
                            println!("    {}", tr!("Skriv tallet for alternativet, fra 1 til {antall}.", antall = a.len()));
                            continue;
                        }
                        None => {
                            println!("    {}", tr!("«{svar}» er ikke et av alternativene.", svar));
                            continue;
                        }
                    },
                    _ => svar,
                };
                match veiviser::kontroller_felt(f, &svar) {
                    Ok(()) => break svar,
                    Err(feil) => println!("{}", brekk(&feil, "    ")),
                }
            };
            felt.push((f.id.clone(), verdi));
        }
        if avbrutt {
            // Med bare ett valg er «tilbake» det samme som å angre forrige svar.
            if bare_ett {
                angre(&vv, &mut vist, &mut svart)?;
            }
            continue;
        }
        let felt_ref: Vec<(&str, &str)> = felt.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
        match lagre_svar(rot, aar, s, &valgt.id, &felt_ref, std::io::stdin().is_terminal() || crate::proeve())? {
            kjerne::Svarutfall::Avvist(grunn) => println!("\n{}", brekk(&tr!("Svaret kunne ikke brukes: {grunn}", grunn = kjerne::ingenting_lagret(&grunn)), "  ")),
            kjerne::Svarutfall::Lagret(_) => {
                let verdier = felt.iter().filter(|(_, v)| !v.is_empty()).map(|(k, v)| format!(" {k}={v}")).collect::<String>();
                svart.push(tr!("Svar på «{tittel}»: {valg}{verdier}", tittel = s.tittel, valg = valgt.tekst, verdier));
                if s.id == "ubetalte" && valgt.id == "legg_til" {
                    println!("  ✓ {}", tr!("Lagt til: {regning}", regning = felt.iter().map(|(_, v)| v.as_str()).collect::<Vec<_>>().join(", ")));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn et_tall_brekkes_ikke_mellom_sifrene() {
        assert_eq!(ord("Saldo -2 000 kr og 1 250,50 i alt, steg 3 av 5"), ["Saldo", "-2 000", "kr", "og", "1 250,50", "i", "alt,", "steg", "3", "av", "5"]);
        // Uansett hvor linja brekkes, står hvert beløp på én linje.
        for n in 0..40 {
            let tekst = format!("{}betalte 1 250,50 kr og fikk tilbake -2 000 kr, så saldoen ble 12 345 678 kr til slutt.", "x ".repeat(n));
            let linjer = brekk(&tekst, "  ");
            for belop in ["1 250,50", "-2 000", "12 345 678"] {
                assert!(linjer.lines().any(|l| l.contains(belop)), "{belop}:\n{linjer}");
            }
        }
    }
}
