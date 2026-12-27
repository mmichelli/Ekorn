//! `regnskap.md`: regnskapet, notene og merknadene. Alltid på bokmål.

use super::*;

/// Raden under «Skattemessig» som viser at verdiendringen på børsnoterte aksjer ikke er med i skatten.
/// Raden under «Skattemessig» for driftskostnader som ikke gir fradrag (spor::UTEN_FRADRAG_RAD).
pub(super) const UTEN_FRADRAG_SKATT: &str = "Driftskostnader uten fradrag (tvangsmulkt, gebyr, gave), holdt utenfor";
/// Raden under «Skattemessig» for renter på skatt, som ikke gir fradrag (spor::RENTE_AV_SKATT_RAD).
pub(super) const RENTE_AV_SKATT_SKATT: &str = "Renter på skatt uten fradrag (rentetillegg), holdt utenfor";
/// Raden under «Skattemessig» for renter på tilbakebetalt skatt, som ikke er skattepliktig
/// inntekt (spor::RENTE_SKATTEFRI_RAD).
pub(super) const RENTE_SKATTEFRI_SKATT: &str = "Renter på tilbakebetalt skatt, skattefrie (skatteloven § 5-60), holdt utenfor";
pub(super) const NEDSKRIVNING_SKATT: &str = "Nedskrivning (−) / reversering (+) av børsnoterte aksjer, uten virkning for skatten";

#[allow(clippy::too_many_arguments)]
/// Det noten om lånet sier om forholdet til långiverne. Notene skal angi hvor mye av gjelden
/// som gjelder foretak i samme konsern og tilknyttet selskap (regnskapsloven § 7-36 femte
/// ledd). Lånene fra flere selskaper føres samlet, så er ikke alle långiverne av samme slag,
/// må eieren skrive inn beløpet selv. Setningen begynner med et mellomrom, eller er tom.
pub(super) fn om_forholdet(forhold: &[Laangiver]) -> String {
    use Laangiverslag::*;
    let navn = |slag: &[Laangiverslag]| forhold.iter().filter(|l| slag.contains(&l.slag)).map(|l| l.navn.as_str()).collect::<Vec<_>>().join(", ");
    let alle = |slag: &[Laangiverslag]| !forhold.is_empty() && forhold.iter().all(|l| slag.contains(&l.slag));
    let (en, alle_navn) = (forhold.len() == 1, navn(&[Datter, Konsern, Tilknyttet, Andre]));
    if alle(&[Datter]) {
        format!(" {alle_navn} er {}, så hele beløpet er gjeld til foretak i samme konsern.", if en { "et datterselskap" } else { "datterselskaper" })
    } else if alle(&[Datter, Konsern]) {
        format!(" {alle_navn} er i samme konsern som selskapet, så hele beløpet er gjeld til foretak i samme konsern.")
    } else if alle(&[Tilknyttet]) {
        format!(" {alle_navn} er {}, så hele beløpet er gjeld til tilknyttet selskap.", if en { "et tilknyttet selskap" } else { "tilknyttede selskaper" })
    } else {
        let naere = navn(&[Datter, Konsern, Tilknyttet]);
        if naere.is_empty() {
            String::new()
        } else {
            format!(" Av långiverne er {naere} i samme konsern som selskapet eller et tilknyttet selskap. Hvor mye av gjelden som gjelder {naere}, skal stå her (regnskapsloven § 7-36 femte ledd): skriv inn beløpet.")
        }
    }
}

/// Det første året i Ekorn finnes ikke fjorårets regnskap, så Ekorn vet ikke om et lån sto under
/// langsiktig eller kortsiktig gjeld i fjor. Fjorårets tall vises da på samme linje som årets.
pub(super) fn om_fjoraarets_linje() -> String {
    tr!("Ekorn har ikke fjorårets regnskap, og viser fjorårets tall for lånet på samme linje som årets. Sto lånet på en annen linje i fjorårets årsregnskap, avviker sammenligningstallene fra det som ble sendt inn i fjor. Avklar det med regnskapsføreren.")
}

/// Hvilke lån som står under kortsiktig gjeld: i år, og i fjorårets regnskap.
#[derive(Clone, Copy, Default)]
pub(super) struct Kortsiktig {
    pub(super) eier: bool,
    pub(super) selskap: bool,
    pub(super) eier_fjor: bool,
    pub(super) selskap_fjor: bool,
}

/// Regnskapet for året i `l`, der `slutt` er tilstanden etter årsavslutningen.
pub(super) fn skriv_md(l: &Loep, slutt: &Tilstand) -> String {
    let Loep { aapning: aap, tilstand: foer, fjortall, fjor_resultat, logg, ubetalte, etter_svar, banklaansdel: banklaan, til_gode, salgsdel, nedskrivninger, .. } = l;
    let (g, laansdel, ikke_forfalt, renteoversikt, merknader) = (l.g, l.laansdel, l.ikke_forfalt, l.renteoversikt.as_ref(), &l.merknader.md);
    let meglerdel = g.megler.is_some().then_some(Meglerdel { portefolje: &l.portefolje, verdier: &l.markedsverdier, fond: &l.fond, reversert: l.reversert_31_12, nedskrevet: l.nedskrevet_31_12 });
    let megler = meglerdel.as_ref();
    let utlaan = &Utlaansdel { laantakere: &l.laantakere, gitt: l.utlaan_gitt, lagt_til: l.utlaan_lagt_til };
    // Hvor lånene sto i fjorårets regnskap. Uten fjorårets regnskap: som i år.
    let kort_i_fjor = |rad: &str, i_aar: bool| l.fjor.as_ref().map_or(i_aar, |f| crate::regnskap::er_kortsiktig(&f.balanse, 1, rad));
    let kortsiktig = Kortsiktig {
        eier: l.laan_kortsiktig,
        selskap: l.selskapslaan_kortsiktig,
        eier_fjor: kort_i_fjor(LAAN_KORTSIKTIG_RAD, l.laan_kortsiktig),
        selskap_fjor: kort_i_fjor(SELSKAPSLAAN_KORTSIKTIG_RAD, l.selskapslaan_kortsiktig),
    };
    // Alt her står i regnskap.md, og er bokmål uansett språk: ingen tr! i denne funksjonen.
    let (aar, f, b) = (g.aar, &slutt.fjor, &slutt.bal);
    // Fjorårskolonnen: fjorårets regnskap når det finnes, ellers åpningsbalansen og svaret om fjoråret.
    let fjor = |k: &str| -> i64 {
        if let Some(v) = fjortall.get(k) {
            return *v;
        }
        if !fjortall.is_empty() {
            return 0;
        }
        let r = |k: &str| fjor_resultat.get(k).copied().unwrap_or(0);
        match k {
            "utsatt_skattefordel" => aap.skattefordel,
            "bankinnskudd" => aap.bank,
            "aksjer_i_datterselskap" => aap.datter - aap.ned_datter,
            "investeringer_i_tilknyttet_selskap" => aap.tilknyttet - aap.ned_tilknyttet,
            "andre_aksjer" => aap.andre - aap.ned_andre,
            "markedsbaserte_aksjer" => aap.marked - aap.marked_ned,
            "innskudd_hos_megler" => aap.megler,
            "kortsiktige_fordringer" => aap.fordring + aap.salgssum,
            "laan_til_foretak_i_samme_konsern" => aap.utlaan_datter,
            "laan_til_tilknyttet_selskap" => aap.utlaan_tilknyttet,
            "andre_langsiktige_fordringer" => aap.utlaan_andre,
            "sum_eiendeler" => aap.eiendeler(),
            "aksjekapital" => aap.aksjekapital,
            "overkursfond" => aap.overkurs,
            "annen_egenkapital" => aap.annen_ek,
            "laan_fra_aksjonaer" => aap.laan,
            "andre_langsiktige_laan" => aap.andre_laan,
            "gjeld_til_kredittinstitusjoner" => aap.banklaan,
            "paaloepte_renter" => aap.paalopt,
            "leverandoergjeld" => aap.lev,
            "betalbar_skatt" => aap.skatt,
            "avsatt_utbytte" => aap.avsatt,
            "sum_egenkapital_og_gjeld" => aap.egenkapital_og_gjeld(),
            "aarsresultat" => r("utbytte_fra_datterselskap") + r("utbytte_fra_andre_aksjer") + r("gevinst_ved_realisasjon_av_aksjer") + r("andre_finansinntekter") - r("andre_driftskostnader") - r("rentekostnader") - r(spor::KONSERNRENTE) - r("tap_ved_realisasjon_av_aksjer") + r("reversering_av_nedskrivning") - r("nedskrivning_av_finansielle_eiendeler") - r("skattekostnad"),
            annet => r(annet),
        }
    };
    let naa: BTreeMap<&str, i64> = slutt.beregnet().into_iter().collect();
    let kilder = if megler.is_some() { format!("`{aar}/bankeksport.csv` og `{aar}/megler.csv`") } else { format!("`{aar}/bankeksport.csv`") };
    let mut ut = format!("# Regnskap {aar}, {}\n\nFørt med Ekorns veiviser fra {kilder}. Svarene står i `{aar}/svar.yaml`.\n\n", g.selskap.navn);
    // Linjene for kontoen hos megleren står der bare når selskapet har, eller i fjor hadde, noe der.
    const MEGLERLINJER: [&str; 2] = ["markedsbaserte_aksjer", "innskudd_hos_megler"];
    // Linjene for nedskrivning står der med en konto hos megler, og når aksjer i andre selskaper
    // er, eller i fjor var, skrevet ned eller ført tilbake.
    const NEDSKRIVNINGSLINJER: [&str; 2] = ["nedskrivning_av_finansielle_eiendeler", "reversering_av_nedskrivning"];
    let med_megler = megler.is_some() || MEGLERLINJER.iter().any(|k| fjor(k) != 0);
    let med_nedskrivning = med_megler || !nedskrivninger.is_empty() || NEDSKRIVNINGSLINJER.iter().any(|k| fjor(k) != 0);
    // Linjene for lån til andre selskaper står der bare når selskapet har, eller i fjor hadde, slike lån.
    const UTLAANSLINJER: [&str; 4] = ["laan_til_foretak_i_samme_konsern", "laan_til_tilknyttet_selskap", "andre_langsiktige_fordringer", "renteinntekt_fra_foretak_i_samme_konsern"];
    let med_utlaan = UTLAANSLINJER.iter().any(|k| naa.get(k).copied().unwrap_or(0) != 0 || fjor(k) != 0) || utlaan.gitt.iter().any(|g| *g != 0);
    // Linjene for lånet i banken står der bare når selskapet har, eller i fjor hadde, et slikt lån.
    const BANKLAANSLINJER: [&str; 2] = ["gjeld_til_kredittinstitusjoner", "paaloepte_renter"];
    let med_banklaan = BANKLAANSLINJER.iter().any(|k| naa.get(k).copied().unwrap_or(0) != 0 || fjor(k) != 0) || banklaan.betalt != 0;
    // Linjen og avsnittet for utsatt skattefordel står der bare når selskapet har, eller hadde, en.
    let med_skattefordel = aap.skattefordel != 0 || b.skattefordel != 0 || fjor("utsatt_skattefordel") != 0;
    // Linjen for renter til et selskap i samme konsern står der bare når den har et beløp.
    const KONSERNRENTE: &str = spor::KONSERNRENTE;
    let med_konsernrente = naa.get(KONSERNRENTE).copied().unwrap_or(0) != 0 || fjor(KONSERNRENTE) != 0;
    let vises = |k: Option<&str>| (med_konsernrente || k != Some(KONSERNRENTE)) && (med_megler || !k.is_some_and(|k| MEGLERLINJER.contains(&k))) && (med_nedskrivning || !k.is_some_and(|k| NEDSKRIVNINGSLINJER.contains(&k))) && (med_utlaan || !k.is_some_and(|k| UTLAANSLINJER.contains(&k)));
    let rad = |navn: &str, k: Option<&str>| match k {
        Some(k) => format!("| {navn} | {} | {} |\n", t(naa.get(k).copied().unwrap_or(0)), t(fjor(k))),
        None => format!("| {navn} | 0 | 0 |\n"),
    };
    let hode = format!("| Post | {aar} | {} |\n|---|--:|--:|\n", aar - 1);
    ut += &format!("## Resultatregnskap\n{hode}");
    for (navn, k) in [
        ("Salgsinntekter", None),
        ("Andre driftsinntekter", None),
        ("Lønnskostnader", None),
        ("Avskrivninger", None),
        ("Andre driftskostnader", Some("andre_driftskostnader")),
        ("Utbytte fra datterselskap og tilknyttet selskap", Some("utbytte_fra_datterselskap")),
        ("Utbytte fra andre aksjer", Some("utbytte_fra_andre_aksjer")),
        ("Gevinst ved realisasjon av aksjer", Some("gevinst_ved_realisasjon_av_aksjer")),
        ("Renteinntekt fra foretak i samme konsern", Some("renteinntekt_fra_foretak_i_samme_konsern")),
        ("Andre finansinntekter (renteinntekter)", Some("andre_finansinntekter")),
        ("Reversering av nedskrivning av finansielle eiendeler", Some("reversering_av_nedskrivning")),
        ("Rentekostnad til foretak i samme konsern", Some(KONSERNRENTE)),
        ("Rentekostnader", Some("rentekostnader")),
        ("Tap ved realisasjon av aksjer", Some("tap_ved_realisasjon_av_aksjer")),
        ("Nedskrivning av finansielle eiendeler", Some("nedskrivning_av_finansielle_eiendeler")),
        ("Andre finanskostnader", None),
        ("Skattekostnad", Some("skattekostnad")),
        ("**Årsresultat**", Some("aarsresultat")),
    ] {
        if vises(k) {
            ut += &rad(navn, k);
        }
    }
    ut += &format!("\n## Balanse per 31.12\n### Eiendeler\n{hode}");
    if med_skattefordel {
        ut += &rad("Utsatt skattefordel", Some("utsatt_skattefordel"));
    }
    // «Langsiktige fordringer» er linjen for det Ekorn ikke fører. Den viker for linjene for lån.
    for (navn, k) in [("Aksjer i datterselskap", Some("aksjer_i_datterselskap")), ("Lån til foretak i samme konsern", Some("laan_til_foretak_i_samme_konsern")), ("Investeringer i tilknyttet selskap", Some("investeringer_i_tilknyttet_selskap")), ("Lån til tilknyttet selskap", Some("laan_til_tilknyttet_selskap")), ("Andre aksjer", Some("andre_aksjer")), ("Andre langsiktige fordringer", Some("andre_langsiktige_fordringer")), ("Langsiktige fordringer", None), ("Kortsiktige fordringer", Some("kortsiktige_fordringer")), ("Markedsbaserte aksjer", Some("markedsbaserte_aksjer")), ("Bankinnskudd", Some("bankinnskudd")), ("Innskudd hos megler", Some("innskudd_hos_megler")), ("**Sum eiendeler**", Some("sum_eiendeler"))] {
        if vises(k) && !(med_utlaan && navn == "Langsiktige fordringer") {
            ut += &rad(navn, k);
        }
    }
    ut += &format!("\n### Egenkapital og gjeld\n{hode}");
    // Et lån som kan kreves tilbake når som helst eller skal betales innen ett år, står under
    // kortsiktig gjeld. Fjorårets tall står der fjorårets regnskap hadde lånet (regnskapsloven
    // § 6-6), så et lån som har skiftet plass, har to rader det året.
    let laan = |lang: &str, kort: &str, k: &str, kort_i_aar: bool, kort_i_fjor: bool| {
        let (naa, fjor) = (naa.get(k).copied().unwrap_or(0), fjor(k));
        let del = |er_kort: bool| (if kort_i_aar == er_kort { naa } else { 0 }, if kort_i_fjor == er_kort { fjor } else { 0 });
        let (paa_lang, paa_kort) = (del(false), del(true));
        let skriv = |navn: &str, (naa, fjor): (i64, i64)| format!("| {navn} | {} | {} |\n", t(naa), t(fjor));
        // Den langsiktige raden står der også uten lån, som alltid, men ikke ved siden av en kortsiktig.
        ((paa_kort == (0, 0) || paa_lang != (0, 0)).then(|| skriv(lang, paa_lang)), (paa_kort != (0, 0)).then(|| skriv(kort, paa_kort)))
    };
    let (eier_lang, eier_kort) = laan("Lån fra aksjonær", LAAN_KORTSIKTIG_RAD, "laan_fra_aksjonaer", kortsiktig.eier, kortsiktig.eier_fjor);
    let (selskap_lang, selskap_kort) = laan("Andre langsiktige lån", SELSKAPSLAAN_KORTSIKTIG_RAD, "andre_langsiktige_laan", kortsiktig.selskap, kortsiktig.selskap_fjor);
    for linje in [
        Some(rad("Aksjekapital", Some("aksjekapital"))),
        Some(rad("Overkursfond", Some("overkursfond"))),
        Some(rad("Annen egenkapital", Some("annen_egenkapital"))),
        eier_lang,
        selskap_lang,
        med_banklaan.then(|| rad("Gjeld til kredittinstitusjoner", Some("gjeld_til_kredittinstitusjoner"))),
        Some(rad("Leverandørgjeld", Some("leverandoergjeld"))),
        Some(rad("Betalbar skatt", Some("betalbar_skatt"))),
        Some(rad("Skyldige offentlige avgifter", None)),
        Some(rad("Avsatt utbytte", Some("avsatt_utbytte"))),
        eier_kort,
        selskap_kort,
        med_banklaan.then(|| rad("Påløpte renter", Some("paaloepte_renter"))),
        Some(rad("Annen kortsiktig gjeld", None)),
        Some(rad("**Sum egenkapital og gjeld**", Some("sum_egenkapital_og_gjeld"))),
    ]
    .into_iter()
    .flatten()
    {
        ut += &linje;
    }
    let en = |navn: &str, v: i64| format!("| {navn} | {} |\n", t(v));
    let hode1 = format!("| Post | {aar} |\n|---|--:|\n");
    // Skatten regnes av postene i hele kroner, som i skattemeldingen.
    let kroner = crate::modell::hele_kroner;
    ut += &format!("\n## Skattemessig\n{hode1}");
    for (navn, v) in [
        ("Fremførbart underskudd 01.01 (fjorårets «Underskudd til fremføring neste år», eller fjorårets skattemelding)", aap.fremfoert),
        ("Mottatt utbytte (datterselskap og andre aksjer)", kroner(f.utb_datter) + kroner(f.utb_andre)),
        ("Skattepliktig del av utbyttet (3 %-sjablon, 0 ved eierandel over 90 %)", f.skl_utbytte),
        ("Renteinntekter (fullt skattepliktig)", kroner(f.fin) - kroner(f.rente_skattefri) + kroner(f.rente_konsern)),
        (RENTE_SKATTEFRI_SKATT, f.rente_skattefri),
        ("Driftskostnader og rentekostnader (fradrag)", kroner(f.drift) - kroner(f.uten_fradrag) + kroner(f.rente) - kroner(f.rente_av_skatt) + kroner(f.rente_til_konsern)),
        (UTEN_FRADRAG_SKATT, f.uten_fradrag),
        (RENTE_AV_SKATT_SKATT, f.rente_av_skatt),
        ("Gevinst (+) / tap (−) ved realisasjon av aksjer, holdt utenfor (fritaksmetoden)", f.gevinst - f.tap),
        (NEDSKRIVNING_SKATT, f.reversert - f.nedskrevet),
        ("Skattepliktig inntekt før fradrag", f.skl_inntekt),
        ("Anvendt fremført underskudd", f.anvendt),
        ("Skattepliktig inntekt", f.skl_inntekt - f.anvendt),
        ("Beregnet skatt (22 %)", f.skattekostnad + f.skatt_ikke_krevd - f.skatt_fastsatt - f.kildeskatt - f.utsatt),
    ] {
        // Med aksjer i andre selskaper som er skrevet ned, gjelder raden mer enn de børsnoterte.
        if navn == UTEN_FRADRAG_SKATT || navn == RENTE_AV_SKATT_SKATT || navn == RENTE_SKATTEFRI_SKATT {
            // Raden finnes bare når det er noe (spor::UTEN_FRADRAG_RAD, RENTE_AV_SKATT_RAD og
            // RENTE_SKATTEFRI_RAD).
            if v != 0 {
                ut += &en(navn, v);
            }
        } else if navn != NEDSKRIVNING_SKATT {
            ut += &en(navn, v);
        } else if nedskrivninger.iter().any(|n| n.ned != 0 || n.tilbake != 0 || n.salg != 0) {
            ut += &en("Nedskrivning (−) / tilbakeføring (+) av aksjer, uten virkning for skatten", v);
        } else if med_megler {
            ut += &en(navn, v);
        }
    }
    // Fjorårets skatt som ikke kreves inn, trekkes fra skattekostnaden (spor::IKKE_KREVD_RAD).
    if f.skatt_ikke_krevd != 0 {
        ut += &en(&format!("Avsatt skatt for {} som ikke kreves inn (skattebetalingsforskriften § 10-4-1)", aar - 1), -f.skatt_ikke_krevd);
    }
    // Fjorårets skatt fastsatt annerledes enn avsatt er skattekostnad i år, med fortegn
    // (spor::FASTSATT_RAD).
    if f.skatt_fastsatt != 0 {
        ut += &en(&format!("For lite (+) / for mye (−) avsatt skatt for {} (skatteoppgjøret)", aar - 1), f.skatt_fastsatt);
    }
    // Kildeskatt trukket i utlandet legges til skattekostnaden (spor::KILDESKATT_RAD).
    if f.kildeskatt != 0 {
        ut += &en("Kildeskatt på utbytte fra utlandet, uten fradrag i norsk skatt (skatteloven § 16-20)", f.kildeskatt);
    }
    // Endringen i utsatt skattefordel legges til skattekostnaden (spor::ENDRING_UTSATT_RAD).
    if f.utsatt != 0 {
        ut += &en("Endring i utsatt skattefordel (nedgang +, økning −), uten virkning for skattepliktig inntekt", f.utsatt);
    }
    ut += &en("**Underskudd til fremføring neste år**", slutt.fremfoert);
    // Utsatt skattefordel er ikke en banklinje: det den står med 31.12, leses herfra
    // (spor::SKATTEFORDEL_RAD). Neste år starter fra balansen.
    if med_skattefordel {
        ut += &format!("\n## Utsatt skattefordel\n{hode1}");
        for (navn, v) in [
            ("Utsatt skattefordel 01.01", aap.skattefordel),
            ("Underskudd til fremføring etter året", slutt.fremfoert),
            ("22 % av underskuddet, rundet ned til hele kroner", crate::modell::skattefordel_av(slutt.fremfoert)),
            ("Endring i året, ført som skattekostnad (nedgang +, økning −)", f.utsatt),
            ("**Utsatt skattefordel 31.12**", b.skattefordel),
        ] {
            ut += &en(navn, v);
        }
    }
    ut += &format!("\n## Utbytte\n{hode1}");
    let vedtatt_betalt = f.vedtatt - f.vedtatt_ubetalt;
    for (navn, v) in [
        ("Utestående avsatt utbytte 01.01", aap.avsatt),
        ("Utbetalt i året mot den avsetningen", f.utbetalt - vedtatt_betalt),
        ("Utbytte vedtatt og utbetalt i året (uten forutgående avsetning)", vedtatt_betalt),
        ("Avsatt for året (styrets forslag, vedtas i protokollen)", f.avsetning),
        ("**Utestående avsatt utbytte 31.12**", b.avsatt),
    ] {
        ut += &en(navn, v);
    }
    // Ikke en banklinje: hendelsen leses herfra (spor::VEDTATT_UBETALT_RAD).
    if f.vedtatt_ubetalt > 0 {
        ut += &en("Utbytte vedtatt i året, ikke betalt per 31.12", f.vedtatt_ubetalt);
    }
    // Leses av dokumenter::config (spor::IKKE_FORFALT_RAD).
    if ikke_forfalt > 0 {
        ut += &en("Vedtatt tidligere, med betalingsdag etter 31.12 (ikke gjeld i formuen)", ikke_forfalt);
    }
    ut += "\n## Ubetalte regninger per 31.12\n| Leverandør | Fakturadato | Beløp |\n|---|---|--:|\n";
    if ubetalte.is_empty() {
        ut += "| Ingen | | |\n";
    }
    for u in ubetalte {
        ut += &format!("| {} | {} | {} |\n", u.leverandoer, u.fakturadato, t(u.belop));
    }
    let sum_ubetalt: i64 = ubetalte.iter().map(|u| u.belop).sum();
    ut += &format!("\n{hode1}");
    for (navn, v) in [("Leverandørgjeld 01.01", aap.lev), ("Betalt i året", aap.lev - foer.bal.lev), ("Ubetalte regninger per 31.12", sum_ubetalt), ("**Leverandørgjeld 31.12**", b.lev)] {
        ut += &en(navn, v);
    }
    // Renter lagt til lånet og motregning er ikke banklinjer: de står her
    // (spor::RENTER_LAGT_TIL_RAD og spor::MOTREGNET_RADER).
    if aap.andre_laan != 0 || b.andre_laan != 0 || laansdel.motregnet() != 0 {
        // Overskriften sier om långiveren er i samme konsern: kontrollen leser det herfra
        // (spor::KONSERNLAAN_SEKSJON).
        ut += &format!("\n## {}\n", if laansdel.konsern { spor::KONSERNLAAN_SEKSJON } else { "Lån fra selskap" });
        if !g.selskap.laangivere.is_empty() {
            ut += &format!("Långiver: {}.\n\n", g.selskap.laangivere.iter().map(|(n, o)| if o.is_empty() { n.clone() } else { format!("{n} (org.nr. {o})") }).collect::<Vec<_>>().join(", "));
        }
        ut += &hode1;
        for (navn, v) in [("Lån fra selskap 01.01", aap.andre_laan), ("Innbetalt (+) / nedbetalt (−) i året", b.andre_laan - aap.andre_laan - laansdel.renter + laansdel.motregnet()), ("Renter lagt til lånet", laansdel.renter)] {
            ut += &en(navn, v);
        }
        for (navn, v) in [("Motregnet mot utbytte til gode", laansdel.motregnet_utbytte), ("Motregnet mot salgssum til gode", laansdel.motregnet_salgssum)] {
            if v != 0 {
                ut += &en(navn, -v);
            }
        }
        ut += &en("**Lån fra selskap 31.12**", b.andre_laan);
    }
    // Rentene og gebyrene banken har belastet lånet, og de påløpte rentene, er ikke banklinjer:
    // de leses herfra (spor::RENTER_BANKLAAN_RAD og spor::PAALOEPT_RAD). De tre siste radene
    // er tallene i noten om gjelden.
    if med_banklaan {
        ut += &format!("\n## Lån i banken\n{hode1}");
        for (navn, v) in [
            ("Lån i banken 01.01", aap.banklaan),
            ("Nytt lån i året", banklaan.nytt),
            ("Betalt til banken i året (avdrag, renter og gebyrer)", banklaan.betalt),
            ("Renter og gebyrer belastet lånet", banklaan.renter),
            ("**Lån i banken 31.12**", b.banklaan),
            ("Påløpte renter 01.01", aap.paalopt),
            ("Påløpte renter 31.12", b.paalopt),
            ("Forfaller mer enn fem år etter 31.12", banklaan.over_fem),
            ("Sikret med pant i selskapets eiendeler", banklaan.pant),
            ("Balanseført verdi av pantsatte eiendeler", banklaan.pantsatt),
        ] {
            ut += &en(navn, v);
        }
    }
    // Lån selskapet har gitt andre selskaper. Renter lagt til lånet er ikke en banklinje: de
    // leses herfra (spor::RENTER_LAGT_TIL_UTLAAN_RAD), per forhold til låntakeren.
    let laan_i_aaret = |k: Kategori| aap.utlaan(k) != 0 || b.utlaan(k) != 0 || utlaan.gitt[slagnr(k)] != 0;
    if UTLAANSKATEGORIER.into_iter().any(laan_i_aaret) {
        let hvem: Vec<String> = utlaan.laantakere.iter().map(|l| if l.org_nummer.is_empty() { format!("{} ({})", l.navn, sprak::med(Sprak::Nb, || laantakerslag(l.kategori))) } else { format!("{} (org.nr. {}, {})", l.navn, l.org_nummer, sprak::med(Sprak::Nb, || laantakerslag(l.kategori))) }).collect();
        ut += &format!("\n## Lån til selskap\nLån selskapet har gitt andre selskaper. Låntaker: {}.\n\n{hode1}", hvem.join(", "));
        for k in UTLAANSKATEGORIER.into_iter().filter(|k| laan_i_aaret(*k)) {
            let (slag, nr) = (sprak::med(Sprak::Nb, || laantakerslag(k)), slagnr(k));
            let (inn, utg, gitt, lagt_til) = (aap.utlaan(k), b.utlaan(k), utlaan.gitt[nr], utlaan.lagt_til[nr]);
            ut += &en(&format!("Lån til {slag} 01.01"), inn);
            ut += &en(&format!("Lånt ut til {slag} i året"), gitt);
            ut += &en(&format!("Nedbetalt av {slag} i året"), inn + gitt + lagt_til - utg);
            ut += &en(&format!("Renter lagt til lånet til {slag}"), lagt_til);
            ut += &en(&format!("**Lån til {slag} 31.12**"), utg);
        }
    }
    // Utbytte selskapet har til gode. Det som er vedtatt i året og ikke betalt, er ikke en
    // banklinje, og leses herfra (spor::bygg_spor), med eierandelen.
    let (med_utbytte, med_salgssum) = (aap.fordring != 0 || b.fordring != 0 || !til_gode.is_empty(), aap.salgssum != 0 || b.salgssum != 0 || salgsdel.ubetalt.is_some() || salgsdel.delvis != 0);
    if med_utbytte || med_salgssum {
        let om_utbytte = "Utbytte som selskaper selskapet eier aksjer i, har vedtatt, og som ikke er betalt til selskapet. Utbyttet er inntekt det året det ble vedtatt.";
        let om_salgssum = "Salgssum for aksjer selskapet har solgt, som kjøperen ikke har betalt. Gevinsten eller tapet er ført det året aksjene ble solgt.";
        let om = [(med_utbytte, om_utbytte), (med_salgssum, om_salgssum)].into_iter().filter(|(med, _)| *med).map(|(_, om)| om).collect::<Vec<_>>().join(" ");
        ut += &format!("\n## Fordringer\n{om}\n\n{hode1}");
    }
    if med_utbytte {
        ut += &en("Utbytte til gode 01.01", aap.fordring);
        for t in til_gode {
            ut += &en(&format!("Vedtatt og ikke betalt 31.12: {} (eierandel {} %)", t.selskap, prosent(t.andel)), t.belop);
        }
        let nytt: i64 = til_gode.iter().map(|t| t.belop).sum();
        if laansdel.motregnet_utbytte != 0 {
            ut += &en("Gjort opp mot lånet fra selskap (motregning)", laansdel.motregnet_utbytte);
        }
        ut += &en("Betalt inn i året", aap.fordring + nytt - b.fordring - laansdel.motregnet_utbytte);
        ut += &en("**Utbytte til gode 31.12**", b.fordring);
    }
    // Salgssum selskapet har til gode. Et salg der ingenting er betalt, er ikke en banklinje, og
    // leses herfra (spor::bygg_spor), med slaget eierpost og kostprisen.
    if med_salgssum {
        ut += &en("Salgssum til gode 01.01", aap.salgssum);
        let mut nytt = salgsdel.delvis;
        if let Some((rad, belop)) = &salgsdel.ubetalt {
            ut += &en(rad, *belop);
            nytt += belop;
        }
        if salgsdel.delvis != 0 {
            ut += &en("Til gode etter salg der en del er betalt i året", salgsdel.delvis);
        }
        if laansdel.motregnet_salgssum != 0 {
            ut += &en("Salgssum gjort opp mot lånet fra selskap (motregning)", laansdel.motregnet_salgssum);
        }
        ut += &en("Salgssum betalt inn i året", aap.salgssum + nytt - b.salgssum - laansdel.motregnet_salgssum);
        ut += &en("**Salgssum til gode 31.12**", b.salgssum);
    }
    // Aksjer i andre selskaper som er skrevet ned. Nedskrivningen og tilbakeføringen er ikke
    // banklinjer, og leses herfra (spor::nedskrivningsrader). Neste år starter fra siste kolonne.
    if !nedskrivninger.is_empty() {
        ut += "\n## Nedskrivning av aksjer\nAksjer i andre selskaper står til kostpris. De skrives ned til virkelig verdi når verdien har falt og fallet ikke ventes å gå over, og nedskrivningen føres tilbake når grunnen til den er borte (regnskapsloven § 5-3). Selges aksjer som er skrevet ned, går nedskrivningen på dem ut ved salget, og gevinsten eller tapet regnes mot kostprisen. Nedskrivningen gir ikke fradrag i skatten.\n\n| Aksjer | Nedskrevet 01.01 | Nedskrevet i året | Ført tilbake i året | Gått ut ved salg | Nedskrevet 31.12 |\n|---|--:|--:|--:|--:|--:|\n";
        for n in nedskrivninger {
            ut += &format!("| {} ({}) | {} | {} | {} | {} | {} |\n", n.selskap.replace('|', "/"), sprak::med(Sprak::Nb, || eierpostslag(n.kategori)), t(n.inn), t(n.ned), t(n.tilbake), t(n.salg), t(n.ved_slutt()));
        }
        let sum = |f: fn(&Nedskrivning) -> i64| t(nedskrivninger.iter().map(f).sum());
        ut += &format!("| **Sum** | {} | {} | {} | {} | {} |\n", sum(|n| n.inn), sum(|n| n.ned), sum(|n| n.tilbake), sum(|n| n.salg), sum(Nedskrivning::ved_slutt));
    }
    // Kontoen hos megleren. Verdsettingen 31.12 er ikke en linje på en konto, og leses herfra
    // (spor::bygg_spor). Neste år starter fra partiene (spor::beholdning).
    if let Some(m) = megler {
        let fondene: Vec<String> = m.portefolje.verdipapirer().into_iter().filter(|(isin, _)| m.fond.contains(isin)).map(|(isin, navn)| if navn.is_empty() { isin } else { format!("{navn} ({isin})") }).collect();
        let om_fond = if fondene.is_empty() { String::new() } else { format!(" Disse er andeler i aksjefond, og står sammen med aksjene: {}.", fondene.join(", ")) };
        let utland: Vec<String> = m.portefolje.verdipapirer().into_iter().filter(|(isin, _)| !crate::megler::norsk(isin)).map(|(isin, navn)| format!("{} ({isin}, {})", if navn.is_empty() { "Aksje" } else { &navn }, crate::megler::land_nb(&isin).unwrap_or_default())).collect();
        let om_fond = if utland.is_empty() { om_fond } else { format!("{om_fond} Disse er aksjer i selskaper i andre EØS-land: {}.", utland.join(", ")) };
        let hvilke = if utland.is_empty() { "Aksjer i norske børsnoterte selskaper" } else { "Aksjer i børsnoterte selskaper i Norge og andre EØS-land" };
        ut += &format!("\n## Børsnoterte aksjer\n{hvilke} på konto hos megler. De står til det laveste av kostpris og markedsverdi 31.12, hvert selskap for seg (regnskapsloven § 5-2).{om_fond}\n\n{hode1}");
        for (navn, v) in [
            ("Innskudd hos megler 01.01", aap.megler),
            ("Kostpris 01.01", aap.marked),
            ("Nedskrevet 01.01", aap.marked_ned),
            ("Reversering 31.12", m.reversert),
            ("Nedskrivning 31.12", m.nedskrevet),
            ("Kostpris 31.12", b.marked),
            ("Nedskrevet 31.12", b.marked_ned),
            ("**Innskudd hos megler 31.12**", b.megler),
        ] {
            ut += &en(navn, v);
        }
        let navn = |n: &str| if n.is_empty() { "-".to_string() } else { n.replace('|', "/") };
        ut += "\n### Beholdning 31.12\n| ISIN | Verdipapir | Antall | Kostpris | Markedsverdi | Nedskrevet | Bokført verdi |\n|---|---|--:|--:|--:|--:|--:|\n";
        let eid = m.portefolje.eid();
        if eid.is_empty() {
            ut += "| Ingen | | | | | | |\n";
        }
        for (isin, n, antall, kost, ned) in &eid {
            ut += &format!("| {isin} | {} | {} | {} | {} | {} | {} |\n", navn(n), crate::megler::vis_antall(*antall), t(*kost), t(m.verdier.get(isin).copied().unwrap_or(0)), t(*ned), t(kost - ned));
        }
        ut += "\n### Partier 31.12\n| ISIN | Verdipapir | Kjøpt | Antall | Kostpris |\n|---|---|---|--:|--:|\n";
        if eid.is_empty() {
            ut += "| Ingen | | | | |\n";
        }
        for p in m.portefolje.partier() {
            ut += &format!("| {} | {} | {} | {} | {} |\n", p.isin, navn(&p.navn), p.dato, crate::megler::vis_antall(p.antall), t(p.kost));
        }
    }
    // Kontrollen og `ekorn config` leser oversikten herfra (spor::RENTEBEGRENSNING_SEKSJON).
    if let Some(oversikt) = renteoversikt {
        ut += &format!("\n## {}\nSelskapet var i konsern ved inngangen til {aar} (skatteloven § 6-41 femte ledd). ", spor::RENTEBEGRENSNING_SEKSJON);
        match oversikt {
            Renteoversikt::Annet(k) => {
                ut += "Et annet selskap i konsernet gir oversikten over netto rentekostnader i den norske delen av konsernet, og skattemeldingen viser til det.\n\n";
                ut += &format!("| {} | Org.nr. |\n|---|---|\n| {} | {} |\n", spor::OVERSIKTEN_GIS_AV, k.navn, k.org_nummer);
            }
            Renteoversikt::Selv(rader) => {
                ut += "Det gir oversikten over netto rentekostnader i den norske delen av konsernet i skattemeldingen. Tallene for de andre selskapene har eieren oppgitt.\n\n";
                ut += &format!("| Selskap | Org.nr. | Netto rentekostnader {aar} |\n|---|---|--:|\n");
                for (k, netto) in rader {
                    ut += &format!("| {} | {} | {} |\n", k.navn, k.org_nummer, t(*netto));
                }
                ut += &format!("| **Sum** | | {} |\n", t(rader.iter().map(|(_, netto)| netto).sum()));
            }
        }
    }
    ut += "\n## Transaksjonslogg\n| Dato | Beskrivelse | Beløp | Klassifisert som |\n|---|---|--:|---|\n";
    for (dato, beskrivelse, belop, klass) in logg {
        ut += &format!("| {dato} | {beskrivelse} | {} | {klass} |\n", t(*belop));
    }
    ut += &noter(l, slutt, kortsiktig, megler, med_utbytte, med_salgssum, utlaan);
    ut += "\n## Merknader\n- Balansekontroll: sum eiendeler = sum EK og gjeld (✓)\n- Saldoen 31.12 er kontrollert mot banken.\n";
    if megler.is_some() {
        ut += "- Innskuddet hos megleren 31.12 er kontrollert mot megleren. Markedsverdien av aksjene 31.12 er oppgitt av eieren, fra oppgaven over beholdningen.\n";
    }
    for linje in etter_svar {
        ut += &format!("- {linje}\n");
    }
    for m in merknader {
        ut += &format!("- {m}\n");
    }
    ut
}

/// Notene til årsregnskapet, som et utkast eieren leser gjennom. Alltid bokmål. Bare
/// det som følger av regnskapet og selskap.yaml står her: notene skal leses gjennom.
/// Långiverne i selskap.yaml, ved navn, eller `None` når ingen er oppgitt.
pub(super) fn laangivere(s: &Selskap) -> Option<String> {
    (!s.laangivere.is_empty()).then(|| s.laangivere.iter().map(|(navn, _)| navn.as_str()).collect::<Vec<_>>().join(", "))
}

pub(super) fn noter(l: &Loep, slutt: &Tilstand, kortsiktig: Kortsiktig, megler: Option<&Meglerdel>, til_gode_i_aaret: bool, salgssum_til_gode: bool, utlaan: &Utlaansdel) -> String {
    let Loep { banklaansdel: banklaan, salg, nedskrivninger, .. } = l;
    let (g, laansdel) = (l.g, l.laansdel);
    let (aar, b, f) = (g.aar, &slutt.bal, &slutt.fjor);
    let mut ut = String::from("\n## Noter\nTeksten under er et utkast til noter til årsregnskapet. Les den gjennom: den bygger på regnskapet og selskap.yaml, og Ekorn vet ikke alt om selskapet.\n");
    let mut nr = 0;
    let mut note = |tittel: &str, tekst: String| {
        nr += 1;
        ut += &format!("\n**Note {nr} {tittel}**\n{tekst}\n");
    };
    let boers_prinsipp = if megler.is_some() { " Børsnoterte aksjer på konto hos megler er omløpsmidler, og er vurdert til det laveste av kostpris og markedsverdi 31.12, hvert selskap for seg." } else { "" };
    let salgsprinsipp = if salgssum_til_gode { " Salg av aksjer er ført det året aksjene gikk over til kjøperen. Salgssum som ikke er betalt 31.12, står som kortsiktig fordring til pålydende." } else { "" };
    let utbytteprinsipp = if til_gode_i_aaret {
        "Utbytte fra aksjene er inntektsført det året selskapet som deler ut, vedtok det. Utbytte som er vedtatt og ikke betalt 31.12, står som kortsiktig fordring til pålydende."
    } else {
        "Utbytte fra aksjene er inntektsført når det er mottatt."
    };
    let nedskrivningsprinsipp = if nedskrivninger.is_empty() { "" } else { " De skrives ned til virkelig verdi når verdien har falt og fallet ikke ventes å gå over, og nedskrivningen føres tilbake når grunnen til den er borte." };
    let skatteprinsipp = if b.skattefordel > 0 {
        "Skattekostnaden er betalbar skatt for året og endringen i utsatt skattefordel. Utsatt skattefordel er 22 % av underskudd til fremføring, og er balanseført i den grad selskapet venter skattepliktig overskudd å bruke underskuddet mot. Utsatt skatt er ikke regnskapsført."
    } else if slutt.fjor.utsatt != 0 {
        "Skattekostnaden er betalbar skatt for året og utsatt skattefordel som er ført ut av balansen i år. Utsatt skatt og utsatt skattefordel er ikke lenger regnskapsført."
    } else {
        "Skattekostnaden er betalbar skatt for året. Utsatt skatt og utsatt skattefordel er ikke regnskapsført."
    };
    let skatteprinsipp = if slutt.fjor.skatt_fastsatt == 0 && slutt.fjor.skatt_ikke_krevd == 0 { skatteprinsipp.to_string() } else { skatteprinsipp.replacen("betalbar skatt for året", "betalbar skatt for året og for lite eller for mye avsatt skatt for året før", 1) };
    note(
        "Regnskapsprinsipper",
        format!("Årsregnskapet er satt opp etter regnskapsloven og god regnskapsskikk for små foretak, under forutsetning om fortsatt drift. Aksjer i datterselskap, investeringer i tilknyttet selskap og andre aksjer er vurdert til kostpris.{nedskrivningsprinsipp} {utbytteprinsipp}{salgsprinsipp} Gjeld er ført til pålydende. {skatteprinsipp}{boers_prinsipp}"),
    );
    if b.skattefordel > 0 || slutt.fjor.utsatt != 0 {
        let endring = match slutt.fjor.utsatt {
            0 => "Den er uendret fra i fjor.".to_string(),
            e if e > 0 => format!("Den er redusert med {} i {aar}, og nedgangen inngår i skattekostnaden.", kr(e)),
            e => format!("Den er økt med {} i {aar}, og økningen er trukket fra skattekostnaden.", kr(-e)),
        };
        note("Utsatt skattefordel", format!("Selskapet har {} i underskudd til fremføring per 31.12.{aar}. Utsatt skattefordel av underskuddet er balanseført med {}, og 22 % av hele underskuddet er {}. {endring}", kr(slutt.fremfoert), kr(b.skattefordel), kr(crate::modell::skattefordel_av(slutt.fremfoert))));
    }
    note("Ansatte og godtgjørelser", format!("Selskapet har ikke hatt ansatte i {aar}, og har ikke betalt lønn eller annen godtgjørelse til daglig leder eller styret."));
    // Det noten sier om når et lån skal betales tilbake, og hvor det derfor står.
    let vilkaar = |kort: bool| if kort { "kan kreves tilbake når som helst eller skal betales innen ett år, og står som kortsiktig gjeld" } else { "skal ikke betales tilbake innen ett år, og står som langsiktig gjeld" };
    let mut laan = String::from("Selskapet har ikke gitt lån til eller stilt sikkerhet for daglig leder, styremedlemmer eller aksjonærer.");
    if b.laan > 0 {
        laan = format!("Selskapet skylder aksjonær {} per 31.12.{aar}. Lånet er rentefritt, {}. {laan}", kr(b.laan), vilkaar(kortsiktig.eier));
    }
    let om_motregning = if laansdel.motregnet() > 0 {
        let hva = match (laansdel.motregnet_utbytte > 0, laansdel.motregnet_salgssum > 0) {
            (true, true) => "utbytte og salgssum",
            (true, false) => "utbytte",
            _ => "salgssum",
        };
        format!(" {} av lånet er gjort opp ved motregning mot {hva} selskapet hadde til gode hos långiveren.", kr(laansdel.motregnet()))
    } else {
        String::new()
    };
    if b.andre_laan > 0 || laansdel.motregnet() > 0 {
        let laangiver = laangivere(&g.selskap).unwrap_or_else(|| "et annet selskap".to_string());
        // Veiviseren har alt lest forholdet til långiverne uten feil, før året ble ført.
        let forhold = om_forholdet(&g.selskap.laangiverforhold(aar).unwrap_or_default());
        let renter = if laansdel.renter > 0 { format!(" Renter for {aar} på {} er lagt til lånet.", kr(laansdel.renter)) } else { String::new() };
        laan = if b.andre_laan > 0 {
            format!("Selskapet skylder {laangiver} {} per 31.12.{aar}. Lånet {}.{forhold}{renter}{om_motregning} {laan}", kr(b.andre_laan), vilkaar(kortsiktig.selskap))
        } else {
            format!("Lånet fra {laangiver} er gjort opp i {aar}.{renter}{om_motregning} {laan}")
        };
    }
    note("Lån og sikkerhetsstillelse", laan);
    if b.banklaan > 0 {
        let forfall = if banklaan.over_fem > 0 { format!("{} av gjelden forfaller mer enn fem år etter regnskapsårets slutt.", kr(banklaan.over_fem)) } else { "Ingen del av gjelden forfaller mer enn fem år etter regnskapsårets slutt.".to_string() };
        let pant = if banklaan.pant > 0 {
            format!("{} av gjelden er sikret med pant i selskapets eiendeler, og de pantsatte eiendelene står i balansen med {}.", kr(banklaan.pant), kr(banklaan.pantsatt))
        } else {
            "Gjelden er ikke sikret med pant i selskapets eiendeler.".to_string()
        };
        let paalopt = if b.paalopt > 0 { format!(" Renter som er påløpt og ikke forfalt, {}, står som kortsiktig gjeld.", kr(b.paalopt)) } else { String::new() };
        note("Gjeld til kredittinstitusjoner", format!("Selskapet skylder banken {} per 31.12.{aar}. Hele lånet står som langsiktig gjeld, også avdragene som forfaller i {}.{paalopt} {forfall} {pant}", kr(b.banklaan), aar + 1));
    }
    if b.utlaan_i_alt() > 0 {
        let linjer: Vec<String> = UTLAANSKATEGORIER
            .into_iter()
            .filter(|k| b.utlaan(*k) > 0)
            .map(|k| {
                let nr = slagnr(k);
                let renter = if utlaan.lagt_til[nr] > 0 { format!(" Renter for {aar} på {} er lagt til lånet.", kr(utlaan.lagt_til[nr])) } else { String::new() };
                format!("- {} ({}): {}.{renter}", utlaan.navn(k), sprak::med(Sprak::Nb, || laantakerslag(k)), kr(b.utlaan(k)))
            })
            .collect();
        note("Lån til andre selskaper", format!("Selskapet har per 31.12.{aar} lånt ut:
{}

Lånene er ført til pålydende. Hele beløpet forfaller senere enn ett år etter regnskapsårets slutt.", linjer.join("
")));
    }
    let poster: Vec<String> = g
        .selskap
        .eierposter_31_12(aar, salg)
        .into_iter()
        .map(|(p, kostpris)| {
            let andel = p.eierandel.unwrap_or(0);
            let slag = match p.kategori() {
                Ok(Kategori::Datter) => "datterselskap",
                Ok(Kategori::Tilknyttet) => "tilknyttet selskap (regnskapsloven § 1-4)",
                _ => "andre aksjer",
            };
            // Aksjer som er skrevet ned, står til mindre enn kostprisen.
            let ned: i64 = nedskrivninger.iter().filter(|n| n.selskap == p.selskap).map(Nedskrivning::ved_slutt).sum();
            if kostpris < p.kostpris {
                let nedskrevet = if ned != 0 { format!(", skrevet ned med {} til {}", kr(ned), kr(kostpris - ned)) } else { String::new() };
                return format!("- {}: kostpris {} etter at en del av aksjene er solgt i {aar}{nedskrevet}. Eierandelen var {} % før salget.", p.selskap, kr(kostpris), prosent(andel));
            }
            if ned != 0 {
                return format!("- {}: eierandel {} %, kostpris {}, skrevet ned med {} til {}, {slag}.", p.selskap, prosent(andel), kr(kostpris), kr(ned), kr(kostpris - ned));
            }
            format!("- {}: eierandel {} %, kostpris {}, {slag}.", p.selskap, prosent(andel), kr(kostpris))
        })
        .collect();
    if !poster.is_empty() && b.datter + b.tilknyttet + b.andre > 0 {
        note("Aksjer i andre selskap", format!("Selskapet eier per 31.12.{aar}:\n{}", poster.join("\n")));
    }
    if let Some(m) = megler.filter(|_| b.marked > 0) {
        let tekst = format!(
            "Selskapet eier per 31.12.{aar} {} med kostpris {} og markedsverdi {}. De står i balansen til {}. Årets nedskrivning er {}, og {} av tidligere nedskrivning er ført tilbake.",
            if m.portefolje.eid().iter().any(|(isin, ..)| m.fond.contains(isin)) { "børsnoterte aksjer og andeler i aksjefond" } else { "børsnoterte aksjer" },
            kr(b.marked),
            kr(m.verdier.values().sum()),
            kr(b.marked - b.marked_ned),
            kr(f.nedskrevet - nedskrivninger.iter().map(|n| n.ned).sum::<i64>()),
            kr(f.reversert - nedskrivninger.iter().map(|n| n.tilbake + n.salg).sum::<i64>())
        );
        note("Børsnoterte aksjer", tekst);
    }
    if f.kildeskatt != 0 {
        note("Skattekostnad", format!("Skattekostnaden inneholder {} i kildeskatt trukket i utlandet på utbytte. Den gir ikke fradrag i norsk skatt.", kr(f.kildeskatt)));
    }
    let ek_slutt = slutt.egenkapital();
    let utdelt = f.vedtatt + f.avsetning;
    // Det aksjonærene har skutt inn i året: kapitalforhøyelsen som er registrert og betalt inn.
    let kapitalendring = g.selskap.kapitalendring_i(g.aar).ok().flatten();
    let innskutt = kapitalendring.map_or(0, |k| k.aksjekapital + k.overkurs);
    let forhoyelse = match kapitalendring {
        Some(k) => format!(
            " Aksjekapitalen er forhøyet med {}{} ved kapitalforhøyelsen som ble registrert i Foretaksregisteret {}: {} nye aksjer, betalt i penger av aksjonærene.",
            kr(k.aksjekapital),
            if k.overkurs > 0 { format!(" og overkursen med {}", kr(k.overkurs)) } else { String::new() },
            dato_no(&k.registrert),
            k.nye_aksjer.iter().sum::<i64>()
        ),
        None => String::new(),
    };
    // Det aksjonærene har fått tilbake i året: innbetalt overkurs, etter vedtak på generalforsamlingen.
    let tilbakebetalt = match g.selskap.tilbakebetaling_i(g.aar).filter(|_| f.tilbakebetalt > 0) {
        Some(t) => format!(" Innbetalt overkurs på {} er betalt tilbake til aksjonærene etter vedtak på generalforsamlingen {}.", kr(f.tilbakebetalt), dato_no(&t.vedtatt)),
        None => String::new(),
    };
    note(
        "Egenkapital",
        format!(
            "Aksjekapitalen er {}. Egenkapitalen var {} ved inngangen til året.{forhoyelse}{tilbakebetalt} Årsresultatet er {}, og utbytte vedtatt i året og avsatt for året er {}. Egenkapitalen er {} per 31.12.{aar}.",
            kr(b.aksjekapital),
            kr(ek_slutt - f.aarsresultat + utdelt - innskutt + f.tilbakebetalt),
            kr(f.aarsresultat),
            kr(utdelt),
            kr(ek_slutt)
        ),
    );
    ut
}
