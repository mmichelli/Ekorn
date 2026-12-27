//! Én samlet oversikt over et regnskapsår, for den som skal se over: regnskapsfører eller
//! en språkmodell. Den skiller det som er maskinelt kontrollert fra det som bygger på
//! eierens svar, og sier hva Ekorn ikke kan kontrollere. Bare lesing: ingenting skrives.

use std::path::Path;

use crate::regnskap::kr;
use crate::sprak::{self, Sprak};
use crate::{kjerne, laas, logg, spor, tr, trygt, veiviser};

pub struct Gjennomgang {
    pub tekst: String,
    /// Funn som den som ser over må ta stilling til (avvik i kontrollen, endret fil).
    pub funn: Vec<String>,
}

/// Linjene for lån selskapet har gitt andre selskaper: (navnet i balansen, feltet i modellen).
const UTLAANSLINJER: [(&str, &str); 3] =
    [("Lån til foretak i samme konsern", "laan_til_foretak_i_samme_konsern"), ("Lån til tilknyttet selskap", "laan_til_tilknyttet_selskap"), ("Andre langsiktige fordringer", "andre_langsiktige_fordringer")];

fn tabell(hode: &str, rader: impl IntoIterator<Item = String>) -> String {
    let kolonner = hode.matches('|').count() - 1;
    format!("{hode}\n|{}\n{}\n", "---|".repeat(kolonner), rader.into_iter().collect::<Vec<_>>().join("\n"))
}

/// Det veiviseren har gjort: eierens svar med spørsmål og valg, og det reglene avgjorde.
fn veiviserdel(vv: &veiviser::Veiviser) -> String {
    let mut ut = String::new();
    let flagg: Vec<String> = vv.ferdige.iter().filter_map(|f| f.flagg.as_ref().map(|m| format!("- {}: {m}", f.tittel))).collect();
    if !flagg.is_empty() {
        ut += &format!("## Merk særlig\n\n{}\n\n", flagg.join("\n"));
    }
    ut += "## Det som bygger på eierens svar\n\n";
    let svar: Vec<&veiviser::Ferdig> = vv.ferdige.iter().filter(|f| !f.automatisk).collect();
    if svar.is_empty() {
        ut += "Ingen. Alt er ført etter regel.\n\n";
    }
    for f in svar {
        ut += &format!("### {}\n\n", f.tittel);
        if vv.assistent.contains(&f.id) {
            ut += "**Foreslått av assistenten, ikke bekreftet av eieren.** Svaret er gitt av en AI-assistent, og eieren har ikke sett over det ennå.\n\n";
        }
        match &f.spoersmaal {
            Some(s) => {
                ut += &format!("Spørsmål: {}\n\n", s.tekst);
                for h in &s.hjelp {
                    ut += &format!("> {h}\n\n");
                }
                let valgt = f.valgt.as_deref().unwrap_or("");
                for v in &s.valg {
                    if v.id == valgt {
                        ut += &format!("- **Svar: {}.** {}\n", v.tekst, v.forklaring);
                    } else if let Some(grunn) = &v.sperret {
                        ut += &format!("- Ikke mulig: {}. {grunn}\n", v.tekst);
                    } else {
                        ut += &format!("- Ikke valgt: {}{}\n", v.tekst, if v.utenfor { " (utenfor modellen)" } else { "" });
                    }
                }
                ut += &format!("\nFørt som: {}.{}\n\n", f.utfall.trim_end_matches('.'), if s.lov.is_empty() { String::new() } else { format!(" Lov: {}.", s.lov.join(", ")) });
            }
            None => ut += &format!("{} ({})\n\n", f.utfall, f.grunn),
        }
    }
    ut += "## Det reglene avgjorde\n\n";
    let auto: Vec<String> = vv.ferdige.iter().filter(|f| f.automatisk).filter_map(|f| f.linje.as_ref().map(|l| format!("| {} | {} | {} | {} | {} |", l.dato, l.beskrivelse, kr(l.belop).trim_end_matches(" kr"), f.utfall, f.grunn))).collect();
    ut += &if auto.is_empty() { "Ingen transaksjoner er ført uten spørsmål.\n\n".to_string() } else { tabell("| Dato | Tekst i banken | Beløp | Ført som | Regel |", auto) + "\n" };
    // Kjøp, salg, utbytte, renter og gebyrer hos megleren står ikke i banken.
    let megler: Vec<String> = vv.ferdige.iter().filter(|f| f.linje.is_none() && f.id.starts_with("megler-")).map(|f| format!("| {} | {} | {} |", f.tittel, f.utfall, f.grunn)).collect();
    if !megler.is_empty() {
        ut += "## Ført fra fila fra megleren\n\n";
        ut += &(tabell("| Linje hos megleren | Ført som | Kilde |", megler) + "\n");
    }
    ut
}

/// Bygger oversikten for året. `Err` når det ikke finnes noe regnskap å se over.
///
/// Teksten er til regnskapsføreren, og er alltid på bokmål. Funnene og feilmeldingen
/// vises på skjermen, og følger språket.
pub fn bygg(rot: &Path, aar: i32, i_dag: &str) -> Result<Gjennomgang, String> {
    let paa_bokmaal = sprak::med(Sprak::Nb, || bygg_her(rot, aar, i_dag));
    if sprak::naa() == Sprak::Nb {
        return paa_bokmaal;
    }
    // Bare lesing, så den kan bygges en gang til for det som vises på skjermen.
    let her = bygg_her(rot, aar, i_dag)?;
    paa_bokmaal.map(|g| Gjennomgang { tekst: g.tekst, funn: her.funn })
}

fn bygg_her(rot: &Path, aar: i32, i_dag: &str) -> Result<Gjennomgang, String> {
    let mappe = rot.join(aar.to_string());
    let Ok(md) = trygt::les(rot, mappe.join("regnskap.md")) else {
        return uferdig(rot, aar, i_dag);
    };
    let selskap = trygt::les(rot, "selskap.yaml").ok().map(|t| spor::Selskap::les(&t)).transpose()?;
    let sjekk = kjerne::sjekk_aar(rot, aar, &md, selskap.as_ref())?;
    let mut funn: Vec<String> = sjekk.avvik.clone();
    funn.extend(eierandelfunn(&sjekk, selskap.as_ref()));
    funn.extend(konsernfunn(&sjekk, selskap.as_ref()));
    funn.extend(rentebegrensningsfunn(&sjekk, selskap.as_ref()));
    let laast = laas::er_laast(rot, aar);
    let mut ut = format!("# Gjennomgang {aar}, {}\n\nLaget {i_dag} av Ekorn {}. Org.nr. {}.{}\n\n", sjekk.navn, env!("CARGO_PKG_VERSION"), selskap.as_ref().map(|s| s.org_nummer.as_str()).unwrap_or("ukjent"), if laast { format!(" {aar} er låst: året er sendt inn, og filene kan ikke endres.") } else { String::new() });

    ut += "## Til deg som ser over\n\n\
Dette er regnskapet for et passivt holdingselskap, ført etter en låst modell: selskapet eier aksjer, og har ellers bare bankgebyrer, bankrenter, mottatt utbytte og transaksjoner med eieren. Alt annet stopper Ekorn på.\n\n\
- **Maskinelt kontrollert:** at hver transaksjon er ført etter modellen, at tallene i regnskapet er de modellen gir, at balansen går opp, og at utbytte har dekning i fri egenkapital (aksjeloven § 8-1). Se «Kontroller Ekorn har kjørt».\n\
- **Bygger på eierens svar:** alt under «Det som bygger på eierens svar». Det er her feil kan ligge: Ekorn vet ikke om en utbetaling til eier var utbytte eller nedbetaling av lån, bare hva eieren svarte.\n\
- **Ikke kontrollert:** se «Det Ekorn ikke kan kontrollere».\n\n\
Se særlig etter: klassifiseringen av penger til og fra eier, at det finnes vedtak for utbytte, skatteberegningen, og at åpningsbalansen er lik fjorårets godkjente årsregnskap. Lovtekst står på lovdata.no (med Ekorn: `ekorn lov <lov> <paragraf>`). Endre ingenting i et låst år.\n\n";

    // Veiviserens spor, når året er ført med den.
    let vv = kjerne::veiviser_les(rot, aar).and_then(|g| veiviser::kjor(&g));
    match &vv {
        Ok(vv) => {
            ut += &veiviserdel(vv);
            match (&vv.regnskap_md, &vv.neste, &vv.utenfor) {
                (Some(ny), _, _) if *ny == md => ut += "regnskap.md er identisk med det bankeksporten og svarene gir.\n\n",
                (Some(_), _, _) => {
                    ut += "**regnskap.md er endret etter at veiviseren skrev den**, eller bankeksporten eller svarene er endret etterpå. Tallene under er fra fila slik den står.\n\n";
                    funn.push(tr!("regnskap.md er endret etter at veiviseren skrev den."));
                }
                _ => {
                    let grunn = kjerne::veiviser_avvik(rot, aar, &md).unwrap_or_else(|| tr!("regnskap.md følger ikke av bankeksporten og svarene."));
                    ut += &format!("**{grunn}** Tallene under er fra fila slik den står.\n\n");
                    funn.push(grunn);
                }
            }
        }
        Err(grunn) => {
            ut += &format!("## Det som bygger på eierens svar\n\nSvarene fra veiviseren finnes ikke for dette året ({grunn}) Året er ikke ført med veiviseren, eller grunnlaget er flyttet. Klassifiseringen under er da den som står i regnskap.md, og hver linje bør ses over.\n\n");
        }
    }

    ut += "## Transaksjonene\n\n";
    ut += &tabell("| Dato | Tekst | Beløp | Hendelse i modellen | Dokumentasjon |", sjekk.spor.iter().filter(|p| p.hendelse.belop().is_some()).map(|p| format!("| {} | {} | {} | {} | {} |", p.dato, p.beskrivelse, kr(p.hendelse.belop().unwrap_or(0)), p.hendelse.navn(), p.bilag)));

    let bilag = crate::kjerne::bilag(rot, aar).unwrap_or_default();
    if !bilag.is_empty() {
        ut += "\n## Bilag\n\nDet Ekorn mener året trenger av dokumentasjon, og det eieren har lagt ved. Ekorn har ikke lest bilagene: at en fil er lagt ved, sier ikke at den er riktig eller fullstendig. Bankgebyrer og bankrenter er dokumentert av bankens utskrifter og står ikke her.\n\n";
        ut += "Nr. er nummeret i `ekorn bilag`-lista, ikke nummeret i bankeksporten eller bilagsnummeret i spesifikasjonene.\n\n";
        ut += &tabell("| Nr. i ekorn bilag | Gjelder | Dokument | Krav | Lagt ved |", bilag.iter().map(|b| format!("| {} | {} | {} | {} | {} |", b.nr, b.krav.gjelder, b.krav.dokument, if b.krav.paakrevd { "påkrevd" } else { "anbefalt" }, if b.filer.is_empty() { "**mangler**".to_string() } else { b.filer.join(", ") })));
    }

    let a = &sjekk.aapning;
    ut += &format!(
        "\n## Åpningsbalansen\n\nHentet fra {}. Den skal være lik utgående balanse i fjorårets godkjente årsregnskap.\n\n",
        if sjekk.merknader.iter().any(|m| m.contains("selskap.yaml")) || !rot.join((aar - 1).to_string()).join("regnskap.md").exists() { "selskap.yaml (første år i Ekorn)" } else { "fjorårskolonnen i regnskap.md, som er utgående balanse i fjorårets regnskap i Ekorn" }
    );
    ut += &tabell(
        "| Post | 01.01 |",
        [("Bankinnskudd", a.bank), ("Aksjer i datterselskap", a.datter), ("Investeringer i tilknyttet selskap", a.tilknyttet), ("Andre aksjer", a.andre), ("Aksjekapital", a.aksjekapital), ("Overkursfond", a.overkurs), ("Annen egenkapital", a.annen_ek), ("Lån fra aksjonær", a.laan), ("Andre langsiktige lån", a.andre_laan), ("Leverandørgjeld", a.lev), ("Betalbar skatt", a.skatt), ("Avsatt utbytte", a.avsatt), ("Fremførbart underskudd", a.fremfoert)].into_iter().chain((a.fordring != 0).then_some(("Kortsiktige fordringer (utbytte til gode)", a.fordring))).chain((a.salgssum != 0).then_some(("Kortsiktige fordringer (salgssum til gode)", a.salgssum))).chain((a.banklaan != 0).then_some(("Gjeld til kredittinstitusjoner", a.banklaan))).chain((a.paalopt != 0).then_some(("Påløpte renter", a.paalopt))).chain(UTLAANSLINJER.into_iter().zip([a.utlaan_datter, a.utlaan_tilknyttet, a.utlaan_andre]).filter(|(_, v)| *v != 0).map(|((navn, _), v)| (navn, v))).map(|(n, v)| format!("| {n} | {} |", kr(v))),
    );

    let tall = |k: &str| sjekk.beregnet.iter().find(|(n, _)| *n == k).map(|(_, v)| *v).unwrap_or(0);
    let kroner = |k: &str| crate::modell::hele_kroner(tall(k));
    ut += "\n## Årets tall\n\n";
    if sjekk.beregnet.is_empty() {
        ut += "Modellen kom ikke gjennom året, se avvikene under. Tallene i regnskap.md er derfor ikke bekreftet.\n";
    } else {
        ut += &tabell(
            "| Post | 31.12 |",
            [
                ("Andre driftskostnader", "andre_driftskostnader"),
                ("Utbytte fra datterselskap", "utbytte_fra_datterselskap"),
                ("Utbytte fra andre aksjer", "utbytte_fra_andre_aksjer"),
                ("Gevinst ved realisasjon av aksjer", "gevinst_ved_realisasjon_av_aksjer"),
                ("Andre finansinntekter", "andre_finansinntekter"),
                ("Rentekostnader", "rentekostnader"),
                ("Tap ved realisasjon av aksjer", "tap_ved_realisasjon_av_aksjer"),
            ]
            .into_iter()
            // Aksjer som er skrevet ned eller ført tilbake, og renter til et selskap i samme
            // konsern, når det finnes noen.
            .chain([("Reversering av nedskrivning av finansielle eiendeler", "reversering_av_nedskrivning"), ("Nedskrivning av finansielle eiendeler", "nedskrivning_av_finansielle_eiendeler"), ("Rentekostnad til foretak i samme konsern", spor::KONSERNRENTE)].into_iter().filter(|(_, k)| tall(k) != 0))
            .chain([
                ("Skattekostnad", "skattekostnad"),
                ("Årsresultat", "aarsresultat"),
                ("Bankinnskudd", "bankinnskudd"),
                ("Aksjer i datterselskap", "aksjer_i_datterselskap"),
                ("Investeringer i tilknyttet selskap", "investeringer_i_tilknyttet_selskap"),
                ("Andre aksjer", "andre_aksjer"),
            ])
            // Lånene selskapet har gitt, og rentene fra datterselskapet, når det finnes noen.
            .chain(UTLAANSLINJER.into_iter().chain([("Renteinntekt fra foretak i samme konsern", "renteinntekt_fra_foretak_i_samme_konsern")]).filter(|(_, k)| tall(k) != 0))
            .chain([
                ("Sum eiendeler", "sum_eiendeler"),
                ("Aksjekapital", "aksjekapital"),
                ("Overkursfond", "overkursfond"),
                ("Annen egenkapital", "annen_egenkapital"),
                // Lånene heter det de heter i balansen, etter om de er langsiktige eller kortsiktige.
                (if sjekk.laan_kortsiktig { crate::regnskap::LAAN_KORTSIKTIG_RAD } else { "Lån fra aksjonær" }, "laan_fra_aksjonaer"),
                (if sjekk.selskapslaan_kortsiktig { crate::regnskap::SELSKAPSLAAN_KORTSIKTIG_RAD } else { "Andre langsiktige lån" }, "andre_langsiktige_laan"),
            ])
            // Lånet i banken og de påløpte rentene, når det finnes noe.
            .chain([("Gjeld til kredittinstitusjoner", "gjeld_til_kredittinstitusjoner"), ("Påløpte renter", "paaloepte_renter")].into_iter().filter(|(_, k)| tall(k) != 0))
            .chain([
                ("Leverandørgjeld", "leverandoergjeld"),
                ("Betalbar skatt", "betalbar_skatt"),
                ("Avsatt utbytte", "avsatt_utbytte"),
                ("Sum egenkapital og gjeld", "sum_egenkapital_og_gjeld"),
            ])
            .map(|(n, k)| format!("| {n} | {} |", kr(tall(k)))),
        );
        ut += "\n## Skatteberegningen\n\nRegnet i hele kroner, hver post rundet for seg, som i skattemeldingen.\n\n";
        ut += &tabell(
            "| Steg | Beløp |",
            [
                ("Fremførbart underskudd 01.01", a.fremfoert),
                ("Mottatt utbytte", kroner("utbytte_fra_datterselskap") + kroner("utbytte_fra_andre_aksjer")),
                ("Skattepliktig del av utbyttet (3 %, 0 ved eierandel over 90 %)", tall("skattepliktig_utbytte")),
                ("Renteinntekter (fullt skattepliktige)", kroner("andre_finansinntekter") - kroner("renter_paa_tilbakebetalt_skatt") + kroner("renteinntekt_fra_foretak_i_samme_konsern")),
                ("Fradrag: driftskostnader og rentekostnader", kroner("andre_driftskostnader") - kroner("kostnader_uten_fradrag") + kroner("rentekostnader") - kroner("renter_paa_skatt") + kroner(spor::KONSERNRENTE)),
                ("Skattepliktig inntekt før fremført underskudd", tall("skattepliktig_inntekt_foer_fradrag")),
                ("Anvendt fremført underskudd", tall("anvendt_fremfoert_underskudd")),
                ("Beregnet skatt (22 %, rundet ned til hele kroner etter skattebetalingsforskriften § 10-4-4)", tall("skattekostnad") + tall("skatt_ikke_krevd") - tall("skatt_fastsatt_endring") - tall("kildeskatt") - tall("endring_utsatt_skatt")),
            ]
            .into_iter()
            // Driftskostnader som ikke gir fradrag, står i resultatet og er ikke med i fradraget over.
            .chain((tall("kostnader_uten_fradrag") != 0).then(|| ("Driftskostnader uten fradrag (tvangsmulkt, gebyr, gave), holdt utenfor", tall("kostnader_uten_fradrag"))))
            // Renter på skatt står i rentekostnadene og er heller ikke med i fradraget.
            .chain((tall("renter_paa_skatt") != 0).then(|| ("Renter på skatt uten fradrag (rentetillegg), holdt utenfor", tall("renter_paa_skatt"))))
            // Renter på tilbakebetalt skatt står i finansinntektene og er ikke med i renteinntektene over.
            .chain((tall("renter_paa_tilbakebetalt_skatt") != 0).then(|| ("Renter på tilbakebetalt skatt, skattefrie (skatteloven § 5-60), holdt utenfor", tall("renter_paa_tilbakebetalt_skatt"))))
            // Fjorårets skatt under 100 kr som ikke kreves inn, går ut mot skattekostnaden.
            .chain((tall("skatt_ikke_krevd") != 0).then(|| ("Avsatt skatt for fjoråret som ikke kreves inn (skattebetalingsforskriften § 10-4-1), trukket fra", -tall("skatt_ikke_krevd"))))
            // Fjorårets skatt fastsatt annerledes enn avsatt er skattekostnad i år.
            .chain((tall("skatt_fastsatt_endring") != 0).then(|| ("Skatt for fjoråret fastsatt annerledes enn avsatt (høyere +, lavere −), lagt til", tall("skatt_fastsatt_endring"))))
            // Kildeskatt trukket i utlandet på utbytte kommer i tillegg til den norske skatten.
            .chain((tall("kildeskatt") != 0).then(|| ("Kildeskatt trukket i utlandet på utbytte, uten fradrag i norsk skatt (skatteloven § 16-20), lagt til", tall("kildeskatt"))))
            // Endringen i utsatt skattefordel er skattekostnad uten å være skatt for året.
            .chain((tall("endring_utsatt_skatt") != 0).then(|| ("Endring i utsatt skattefordel (nedgang +, økning −), lagt til", tall("endring_utsatt_skatt"))))
            .chain((tall("skatt_ikke_krevd") != 0 || tall("skatt_fastsatt_endring") != 0 || tall("kildeskatt") != 0 || tall("endring_utsatt_skatt") != 0).then(|| ("Skattekostnad i resultatregnskapet", tall("skattekostnad"))))
            .chain((tall("utsatt_skattefordel") != 0).then(|| ("Utsatt skattefordel 31.12 (høyst 22 % av underskuddet til fremføring)", tall("utsatt_skattefordel"))))
            .chain([
                ("Underskudd til fremføring neste år", tall("underskudd_til_fremfoering_neste_aar")),
                ("Utbytte utbetalt til eier i året", tall("utbytte_utbetalt")),
            ])
            .chain((tall("utbytte_vedtatt_ubetalt") != 0).then(|| ("Utbytte vedtatt i året, ikke betalt per 31.12", tall("utbytte_vedtatt_ubetalt"))))
            .map(|(n, v)| format!("| {n} | {} |", kr(v))),
        );
        ut += "\nGevinst og tap på aksjer er holdt utenfor (fritaksmetoden, skatteloven § 2-38). Beregningen dekker ikke utsatt skatt, utenlandske aksjer eller aksjer utenfor fritaksmetoden.\n";
        if tall("utsatt_skattefordel") != 0 || tall("endring_utsatt_skatt") != 0 {
            ut += "\nUtsatt skattefordel gjelder bare underskuddet til fremføring, og er kontrollert mot 22 % av det. At selskapet venter skattepliktig overskudd å bruke underskuddet mot, er eierens vurdering og ikke kontrollert.\n";
        }
    }

    ut += "\n## Kontroller Ekorn har kjørt\n\n";
    ut += &format!("- {} hendelser er kjørt gjennom bokføringsmodellen, den samme som er modellsjekket formelt (TLA+) i Ekorns kildekode.\n", sjekk.spor.len());
    ut += "- Etter hver hendelse: balansen går opp, hovedboken stemmer med balansen, ingen gjeldspost er negativ, utbytte har dekning.\n";
    ut += "- Hvert tall i regnskap.md er sammenlignet med det modellen gir.\n";
    for m in &sjekk.merknader {
        ut += &format!("- Merk: {m}\n");
    }
    if let Some(d) = trygt::les(rot, mappe.join("protokoll.md")).ok().and_then(|p| crate::dokumenter::moetedato_i(&p)).and_then(|d| chrono::NaiveDate::parse_from_str(&d, "%Y-%m-%d").ok()) {
        if d > kjerne::generalforsamlingsfrist(aar) {
            ut += &format!("- Merk: den ordinære generalforsamlingen ble holdt {}, etter fristen {} (aksjeloven § 5-5).\n", d.format("%d.%m.%Y"), kjerne::generalforsamlingsfrist(aar).format("%d.%m.%Y"));
        }
    }
    let (laasfunn, _) = laas::kontroller(rot, false);
    funn.extend(laasfunn.iter().map(|f| tr!("Et låst år er endret: {f}", f)));
    if funn.is_empty() {
        ut += "\n**Ingen avvik.**\n";
    } else {
        ut += &format!("\n**{} funn som må avklares:**\n\n", funn.len());
        for f in &funn {
            ut += &format!("- {f}\n");
        }
    }

    ut += &ikke_kontrollert(rot, aar);

    ut += "\n## Logg\n\nKommandoene eieren har kjørt for året, med filene som ble skrevet. Stiene er relative til regnskapsmappa.\n\n```\n";
    ut += &logg::vis_for_gjennomgang(rot, aar, 30);
    ut += "```\n";
    Ok(Gjennomgang { tekst: ut, funn })
}

/// Lånet fra et annet selskap er ført som gjeld til foretak i samme konsern, eller ikke. Sier
/// selskap.yaml noe annet om långiveren, er det et funn: rentene står da på feil linje i
/// resultatet (regnskapsloven § 6-1), og gjelden har feil kode hos Skatteetaten.
pub fn konsernfunn(sjekk: &spor::Sjekk, selskap: Option<&spor::Selskap>) -> Vec<String> {
    use crate::modell::Hendelse::{LaanFraSelskap, NedbetalingSelskapslaan, RenterLagtTilLaan, RenterSelskapslaan};
    let Some(Ok(etter_yaml)) = selskap.map(|s| s.laan_fra_konsern(sjekk.aar)) else { return Vec::new() };
    let har_laan = sjekk.aapning.andre_laan != 0 || sjekk.spor.iter().any(|p| matches!(p.hendelse, LaanFraSelskap { .. } | NedbetalingSelskapslaan { .. } | RenterSelskapslaan { .. } | RenterLagtTilLaan { .. }));
    let foert = sjekk.selskapslaan_konsern || sjekk.spor.iter().any(|p| matches!(p.hendelse, RenterSelskapslaan { konsern: true, .. } | RenterLagtTilLaan { konsern: true, .. }));
    match (har_laan, foert, etter_yaml) {
        (true, true, false) => vec![tr!("Lånet fra selskap er ført som gjeld til foretak i samme konsern, men etter selskap.yaml er långiveren ikke i samme konsern som selskapet. Rentene skal da stå som andre rentekostnader.")],
        (true, false, true) => vec![tr!("Etter selskap.yaml er långiveren i samme konsern som selskapet, men lånet er ført som gjeld til andre. Rentene skal da stå på linjen «Rentekostnad til foretak i samme konsern» (regnskapsloven § 6-1).")],
        _ => Vec::new(),
    }
}

/// Et selskap i konsern skal gi opplysninger om rentene i konsernet i skattemeldingen
/// (skatteloven § 6-41). De kommer fra «Rentebegrensning» i regnskapet: mangler den, er det et
/// funn.
pub fn rentebegrensningsfunn(sjekk: &spor::Sjekk, selskap: Option<&spor::Selskap>) -> Vec<String> {
    let Some(Ok(true)) = selskap.map(|s| s.i_konsern_ved_inngangen(sjekk.aar)) else { return Vec::new() };
    if sjekk.renteoversikt.is_some() {
        return Vec::new();
    }
    vec![tr!(
        "Selskapet var i konsern ved inngangen til {aar}, og regnskapet mangler «Rentebegrensning». Skattemeldingen skal ha opplysninger om rentene i konsernet (skatteloven § 6-41), og får dem ikke slik regnskapet står. Er året ikke sendt inn, før det på nytt med veiviseren: den spør hvem som gir oversikten.",
        aar = sjekk.aar
    )]
}

/// Et mottatt utbytte er ført med en eierandel, som avgjør linja i resultatet og skatten.
/// Står ikke den eierandelen i selskap.yaml, er det et funn: regnskapet bygger da på noe
/// Ekorn ikke har grunnlag for.
pub fn eierandelfunn(sjekk: &spor::Sjekk, selskap: Option<&spor::Selskap>) -> Vec<String> {
    let prosent = |a: i64| if a % 100 == 0 { format!("{}", a / 100) } else { format!("{},{:02}", a / 100, a % 100).trim_end_matches('0').to_string() };
    let mut ut = Vec::new();
    for p in &sjekk.spor {
        let (crate::modell::Hendelse::UtbytteMottatt { andel: fast, .. } | crate::modell::Hendelse::UtbytteTilGode { andel: fast, .. }) = p.hendelse else { continue };
        let (dato, tekst, andel) = (&p.dato, &p.beskrivelse, prosent(fast));
        let Some(s) = selskap else {
            ut.push(tr!("Utbyttet «{tekst}» {dato} er ført med eierandel {andel} %, men selskap.yaml mangler, så eierandelen er ikke kontrollert.", tekst, dato, andel));
            continue;
        };
        let b = crate::regnskap::norm(tekst);
        let navngitt: Vec<&spor::Eierpost> = s.eierposter.iter().filter(|e| !e.selskap.is_empty() && b.contains(&crate::regnskap::norm(&e.selskap))).collect();
        match navngitt.as_slice() {
            [e] if e.eierandel == Some(fast) => {}
            // Solgt ned i året: utbyttet regnes som om eierandelen var 90 %, etter eierandelen 31.12.
            [e] if fast == 9_000 && e.eierandel.is_some_and(|a| a > fast) => {}
            [e] => ut.push(tr!("Utbyttet «{tekst}» {dato} er ført med eierandel {andel} %, men selskap.yaml sier {der} for {selskap}. Eierandelen avgjør linja i resultatet og skatten på utbyttet: avklar hva som er riktig.", tekst, dato, andel, der = e.eierandel.map(|a| format!("{} %", prosent(a))).unwrap_or_else(|| tr!("ingen eierandel")), selskap = e.selskap)),
            _ if s.eierposter.iter().any(|e| e.eierandel == Some(fast)) => {}
            _ => ut.push(tr!("Utbyttet «{tekst}» {dato} er ført med eierandel {andel} %, men ingen eierpost i selskap.yaml har den eierandelen. Eierandelen avgjør linja i resultatet og skatten på utbyttet: avklar hva som er riktig.", tekst, dato, andel)),
        }
    }
    ut
}

const IKKE_KONTROLLERT: &str = "\n## Det Ekorn ikke kan kontrollere\n\n\
- At bankeksporten er fullstendig. Saldoen 31.12 er oppgitt av eieren og sammenlignet med bankeksporten, men selve kontoutskriften er ikke lest.\n\
- At åpningsbalansen er lik fjorårets godkjente årsregnskap, når den kommer fra selskap.yaml.\n\
- At det finnes bilag: protokoll for utbytte datert før utbetalingen, låneavtale for lån fra aksjonær, fakturaer for ubetalte regninger, avtale for kjøp og salg av aksjer.\n\
- At selskapet har forsvarlig egenkapital og likviditet etter en utdeling. Det er styrets vurdering (aksjeloven § 8-1 fjerde ledd, jf. § 3-4).\n\
- At eierandelene og kostprisene i selskap.yaml er riktige. De styrer balanselinjen og skatten på utbytte.\n\
- Formuesverdien av aksjene i skattemeldingen, som eieren oppgir selv.\n\
- Om noe selskapet har gjort i året aldri gikk over bankkontoen.\n";

/// Det samme for et år med konto hos megler.
const IKKE_KONTROLLERT_MEGLER: &str = "\
- At fila fra megleren er fullstendig. Innskuddet hos megleren 31.12 er oppgitt av eieren og sammenlignet med fila, men oppgaven fra megleren er ikke lest.\n\
- Markedsverdien 31.12 av hvert verdipapir, som eieren har oppgitt. Den avgjør nedskrivningen (regnskapsloven § 5-2).\n\
- At verdipapirene er aksjer i norske aksjeselskaper og allmennaksjeselskaper. Eieren har bekreftet det, og utbytte, gevinst og tap er regnet etter fritaksmetoden.\n";

fn ikke_kontrollert(rot: &Path, aar: i32) -> String {
    let megler = rot.join(aar.to_string()).join(kjerne::MEGLERFIL).exists();
    format!("{IKKE_KONTROLLERT}{}", if megler { IKKE_KONTROLLERT_MEGLER } else { "" })
}

/// Oversikten for et år som ikke er ferdig ført: det veiviseren har kommet fram til så
/// langt, og hvorfor den ikke er i mål. Det er dette en regnskapsfører får når året er
/// utenfor det Ekorn fører.
fn uferdig(rot: &Path, aar: i32, i_dag: &str) -> Result<Gjennomgang, String> {
    let mangler = || tr!("Fant ikke {aar}/regnskap.md. Før året først (ekorn foer {aar}).", aar);
    let g = kjerne::veiviser_les(rot, aar).map_err(|e| format!("{} {e}", mangler()))?;
    let vv = veiviser::kjor(&g)?;
    let grunn = match (&vv.utenfor, &vv.neste) {
        (Some(grunn), _) => grunn.clone(),
        (None, Some(s)) if vv.ferdige.iter().any(|f| !f.automatisk) => tr!("Veiviseren er ikke ferdig: «{tittel}» venter på svar ({ferdige} av {i_alt} steg er ferdige). Fortsett med ekorn foer {aar}.", tittel = s.tittel, ferdige = vv.ferdige.len(), i_alt = vv.steg_i_alt.max(vv.ferdige.len() + 1), aar),
        (None, Some(_)) => return Err(mangler()),
        (None, None) => tr!("Alle spørsmål er besvart, men regnskapet er ikke skrevet. Skriv det med ekorn foer {aar} --skriv.", aar),
    };
    let mut ut = format!("# Gjennomgang {aar}, {}: året er ikke ferdig ført\n\nLaget {i_dag} av Ekorn {}. Org.nr. {}.\n\n", g.selskap.navn, env!("CARGO_PKG_VERSION"), g.selskap.org_nummer);
    ut += &format!("## Hvorfor året ikke er ferdig\n\n{grunn}\n\n");
    ut += "## Til deg som ser over\n\nEkorn fører bare passive holdingselskaper etter en låst modell, og stopper på alt annet. Det som står under er det Ekorn har kommet fram til så langt: eierens svar, det reglene avgjorde, og hele bankeksporten. Det finnes ikke noe regnskap, ingen balanse og ingen skatteberegning for året fra Ekorn.\n\n";
    ut += &veiviserdel(&vv);
    ut += "\n## Bankeksporten\n\n";
    ut += &tabell("| Dato | Tekst i banken | Beløp | Ført som |", g.bank.iter().map(|l| format!("| {} | {} | {} | {} |", l.dato, l.beskrivelse, kr(l.belop).trim_end_matches(" kr"), vv.ferdige.iter().find(|f| f.linje.as_ref().is_some_and(|x| x.nr == l.nr)).map(|f| f.utfall.as_str()).unwrap_or("ikke ført"))));
    if let Some(megler) = &g.megler {
        ut += "\n## Fila fra megleren\n\n";
        ut += &tabell("| Dato | Linje hos megleren | Beløp |", megler.iter().map(|m| format!("| {} | {} | {} |", m.dato, m.beskrivelse(), kr(m.fortegn() * m.belop).trim_end_matches(" kr"))));
    }
    let a = &g.selskap.aapning_for(g.aar);
    if g.fjor_md.is_none() {
        ut += &format!("\nÅpningsbalansen i selskap.yaml: bankinnskudd {}, aksjer {}, aksjekapital {}, annen egenkapital {}, lån fra aksjonær {}, andre langsiktige lån {}, avsatt utbytte {}.\n", kr(a.bank), kr(a.datter + a.tilknyttet + a.andre), kr(a.aksjekapital), kr(a.annen_ek), kr(a.laan), kr(a.andre_laan), kr(a.avsatt));
        if a.banklaan != 0 {
            ut += &format!("Den har også lån i banken: {}, med {} i påløpte renter.\n", kr(a.banklaan), kr(a.paalopt));
        }
        let utlaan = a.utlaan_datter + a.utlaan_tilknyttet + a.utlaan_andre;
        if utlaan != 0 {
            ut += &format!("Den har også lån til andre selskaper: {}.\n", kr(utlaan));
        }
    } else {
        ut += &format!("\nÅpningsbalansen er utgående balanse i {}/regnskap.md.\n", aar - 1);
    }
    ut += &ikke_kontrollert(rot, aar);
    ut += "\n## Logg\n\nKommandoene eieren har kjørt for året, med filene som ble skrevet. Stiene er relative til regnskapsmappa.\n\n```\n";
    ut += &logg::vis_for_gjennomgang(rot, aar, 30);
    ut += "```\n";
    Ok(Gjennomgang { tekst: ut, funn: vec![grunn.lines().next().unwrap_or_default().to_string()] })
}
