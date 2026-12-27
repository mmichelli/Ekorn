//! Børsnoterte aksjer og fond hos megleren 31.12.

use super::*;

impl Loep<'_> {
    /// Kontoen hos megleren: hva som er der, innskuddet 31.12 og verdien av aksjene 31.12.
    pub(super) fn hos_megler(&mut self) -> Result<(), Stans> {
        let (g, aar) = (self.g, self.aar);
        let Loep { vv, merknader, aapning, portefolje, tilstand, .. } = self;
        let mut markedsverdier: BTreeMap<String, i64> = BTreeMap::new();
        // Verdipapirene eieren har sagt er andeler i aksjefond.
        let mut fond: BTreeSet<String> = BTreeSet::new();
        let (mut reversert_31_12, mut nedskrevet_31_12) = (0, 0);
        if g.megler.is_some() {
            let papir = |isin: &str, navn: &str| if navn.is_empty() { isin.to_string() } else { format!("{navn} ({isin})") };
            let papirer = portefolje.verdipapirer();
            let norsk = crate::megler::norsk;
            let land = |isin: &str| crate::megler::land(isin).unwrap_or_default();
            if !papirer.is_empty() {
                let utenlandsk = papirer.iter().any(|(isin, _)| !norsk(isin));
                let liste = papirer.iter().map(|(isin, navn)| papir(isin, navn)).collect::<Vec<_>>().join(", ");
                let mut hjelp = vec![
                    tr!("Ekorn fører aksjer i norske selskaper som handles på børs. Gevinst er skattefri og tap gir ikke fradrag (fritaksmetoden, skatteloven § 2-38), og tre prosent av utbyttet er skattepliktig."),
                    tr!("Andeler i norske aksjefond fører Ekorn når aksjeandelen i fondet har vært over 80 prosent ved inngangen til hvert år selskapet har eid andelene. Da gjelder fritaksmetoden hele gevinsten og utdelingen (skatteloven § 10-20). Aksjeandelen står i årsoppgaven fra fondet."),
                ];
                if utenlandsk {
                    hjelp.push(tr!("Aksjer i selskaper som hører hjemme i et annet EØS-land, fører Ekorn som norske aksjer: fritaksmetoden gjelder også for dem (skatteloven § 2-38 annet ledd a). Landkoden i ISIN-nummeret sier hvor verdipapiret er utstedt. Du bekrefter at selskapet hører hjemme i det landet."));
                    hjelp.push(tr!("Et depotbevis på en aksje i et selskap utenfor EØS (for eksempel et svensk depotbevis, SDR), et fond og et børshandlet fond med utenlandsk ISIN-nummer er ikke en aksje i et selskap i landet. Da er svaret nei."));
                    hjelp.push(tr!("Har landet trukket kildeskatt av utbyttet, står utbyttet i fila med hele beløpet og kildeskatten på en egen linje. Kildeskatten gir ikke fradrag i norsk skatt (skatteloven § 16-20 første ledd)."));
                }
                hjelp.push(tr!("Andre fond (kombinasjonsfond, rentefond, børshandlede fond og utenlandske fond), egenkapitalbevis, obligasjoner, tegningsretter og andre verdipapirer fører Ekorn ikke, selv om nummeret (ISIN) begynner på NO. For slike fond gjelder fritaksmetoden bare aksjeandelen."));
                hjelp.push(tr!("Et selskap som er registrert i utlandet, er ikke norsk, selv om aksjen handles i Oslo."));
                let s = Spoersmaal {
                    gjelder: liste.clone(),
                    lov: ["sktl 2-38", "sktl 10-20"].into_iter().chain(utenlandsk.then_some("sktl 16-20")).map(String::from).collect(),
                    ..enkelt(
                        "megler_papirer",
                        tr!("Det selskapet har hatt hos megleren"),
                        if utenlandsk {
                            tr!("Er alt dette aksjer i selskaper som hører hjemme i Norge eller et annet EØS-land, eller andeler i norske aksjefond? {liste}", liste)
                        } else {
                            tr!("Er alt dette aksjer i norske aksjeselskaper og allmennaksjeselskaper, eller andeler i norske aksjefond? {liste}", liste)
                        },
                        hjelp,
                        vec![
                            valg("ja", &tr!("Ja, alt er aksjer i norske selskaper"), &tr!("Da fører Ekorn kjøp, salg og utbytte etter fritaksmetoden.")),
                            Valg {
                                felt: papirer
                                    .iter()
                                    .map(|(isin, navn)| Felt {
                                        id: isin.clone(),
                                        ledetekst: papir(isin, navn),
                                        slag: Feltslag::Valg(if norsk(isin) {
                                            vec![("aksje".into(), tr!("Aksje i norsk selskap")), ("fond".into(), tr!("Andel i norsk aksjefond, med aksjeandel over 80 prosent hvert år selskapet har eid det"))]
                                        } else {
                                            vec![("aksje".into(), tr!("Aksje i et selskap som hører hjemme i {land}", land = land(isin)))]
                                        }),
                                        valgfritt: false,
                                    })
                                    .collect(),
                                ..valg("fond", &if utenlandsk { tr!("Alt er aksjer i selskaper i landet som står ved hvert av dem, eller andeler i norske aksjefond") } else { tr!("Alt er aksjer i norske selskaper eller andeler i norske aksjefond") }, &tr!("Da fører Ekorn andelene som aksjene: gevinst er skattefri, tap gir ikke fradrag, og tre prosent av en utdeling er skattepliktig."))
                            },
                            utenfor("nei", &tr!("Nei, noe av det er andre fond, andre verdipapirer eller aksjer i utenlandske selskaper"), &tr!("Det er utenfor det Ekorn fører i dag. Året stopper, og en regnskapsfører må føre det.")),
                        ],
                    )
                };
                let Some(svar) = gyldig(g, &s, None, merknader) else { spoer!(s) };
                if let Some(v) = s.valg.iter().find(|v| v.id == svar.valg && v.utenfor) {
                    let hva = tr!("Du svarte «{svar}». {forklaring} Ekorn kan derfor ikke føre {aar} for deg.", svar = v.tekst, forklaring = v.forklaring, aar);
                    let videre = tr!("Dette skjer nå:\n- Svarene dine er lagret, og ingenting er gått tapt.\n- Er svaret riktig, må en regnskapsfører føre {aar}. Gi dem det Ekorn har kommet fram til så langt: ekorn gjennomgang {aar}.\n- Var svaret feil, ta det tilbake og svar på nytt.", aar);
                    vv.utenfor = Some(format!("{hva}\n\n{videre}"));
                    vv.utenfor_svar = Some(s.id.clone());
                    return Err(Stans::Utenfor);
                }
                for (isin, navn) in &papirer {
                    match (svar.valg.as_str(), svar.felt.get(isin).map(String::as_str)) {
                        ("fond", Some("fond")) if norsk(isin) => {
                            fond.insert(isin.clone());
                        }
                        ("fond", Some("aksje")) => {}
                        ("ja", _) if norsk(isin) => {}
                        // Et utenlandsk verdipapir føres bare når eieren har bekreftet landet.
                        _ if !norsk(isin) => spoer!(Spoersmaal { feil: Some(tr!("{papir} har et utenlandsk ISIN-nummer ({land}). Velg alternativet under, og bekreft der at selskapet hører hjemme i {land}.", papir = papir(isin, navn), land = land(isin))), ..s }),
                        _ => spoer!(Spoersmaal { feil: Some(tr!("Velg hva {papir} er: aksje i norsk selskap, eller andel i norsk aksjefond.", papir = papir(isin, navn))), ..s }),
                    }
                    // Aksjer handles ikke i deler.
                    if let Some(antall) = portefolje.deler(isin).filter(|_| !fond.contains(isin)) {
                        spoer!(Spoersmaal { feil: Some(tr!("{papir} er kjøpt i deler av en andel ({antall}), og kan ikke være aksjer. Er det andeler i et norsk aksjefond med aksjeandel over 80 prosent, velg det. Ellers er det utenfor det Ekorn fører.", papir = papir(isin, navn), antall = crate::megler::vis_antall(antall))), ..s });
                    }
                }
                vv.besvart(&s, &svar, svartekst(&s, &svar), ditt_svar());
            }

            let mut oppgi = valg("oppgi", &tr!("Oppgi innskuddet"), &tr!("Ekorn sammenligner det med det linjene i fila fra megleren gir. Stemmer de ikke, føres ikke året."));
            oppgi.felt.push(belopsfelt("belop", &tr!("Penger på kontoen hos megleren 31.12.{aar}", aar)));
            let s = enkelt(
                "megler_saldo",
                tr!("Stemmer kontoen hos megleren?"),
                tr!("Hvor mye penger sto på kontoen hos megleren 31.12.{aar}, ifølge årsoppgaven derfra? Verdien av aksjene skal ikke med.", aar),
                vec![tr!("01.01.{aar} sto det {saldo} der. Ekorn regner innskuddet 31.12 fra det og linjene i fila fra megleren. Stemmer det ikke med megleren, mangler en linje i fila, eller en linje står dobbelt.", aar, saldo = kr(aapning.megler))],
                vec![oppgi],
            );
            let Some(svar) = gyldig(g, &s, None, merknader) else { spoer!(s) };
            match svar.belop("belop") {
                Some(b) if b == tilstand.bal.megler => {}
                // Tallet som ville gått gjennom oppgis ikke: da kontrollerte svaret ingenting.
                Some(b) => spoer!(Spoersmaal { feil: Some(tr!("{svar} stemmer ikke med innskuddet 01.01 ({aapning}) og linjene i fila fra megleren. Les tallet en gang til på årsoppgaven fra megleren. Er det riktig, mangler en linje i fila, eller en står dobbelt.", svar = kr(b), aapning = kr(aapning.megler))), ..s }),
                None => spoer!(Spoersmaal { feil: Some(tr!("Skriv innskuddet som et beløp i kroner, for eksempel 67413 eller 67 413,50.")), ..s }),
            }
            vv.besvart(&s, &svar, tr!("Innskuddet hos megleren 31.12 er {saldo}, og stemmer med megleren.", saldo = kr(tilstand.bal.megler)), ditt_svar());

            let eid = portefolje.eid();
            if !eid.is_empty() {
                let mut oppgi = valg("oppgi", &tr!("Oppgi markedsverdien"), &tr!("Er verdien lavere enn kostprisen, skrives aksjene ned til markedsverdien. Er den høyere, står de til kostpris."));
                oppgi.felt = eid.iter().map(|(isin, navn, antall, ..)| Felt { id: isin.clone(), ledetekst: if fond.contains(isin) { tr!("{papir}, {antall} andeler: verdi 31.12.{aar}", papir = papir(isin, navn), antall = crate::megler::vis_antall(*antall), aar) } else { tr!("{papir}, {antall} aksjer: verdi 31.12.{aar}", papir = papir(isin, navn), antall = crate::megler::vis_antall(*antall), aar) }, slag: Feltslag::Belop, valgfritt: false }).collect();
                let s = Spoersmaal {
                    // Endres beholdningen, gjelder ikke svaret lenger.
                    gjelder: eid.iter().map(|(isin, _, antall, ..)| format!("{isin} {}", crate::megler::vis_antall(*antall))).collect::<Vec<_>>().join(", "),
                    lov: vec!["rskl 5-2".into(), "rskl 5-8".into()],
                    ..enkelt(
                        "markedsverdi",
                        tr!("Verdien av aksjene 31.12"),
                        if fond.is_empty() { tr!("Hva var aksjene hos megleren verdt 31.12.{aar}, ifølge oppgaven derfra over beholdningen?", aar) } else { tr!("Hva var aksjene og andelene hos megleren verdt 31.12.{aar}, ifølge oppgaven derfra over beholdningen?", aar) },
                        vec![
                            tr!("Børsnoterte aksjer står i balansen til det laveste av kostprisen og markedsverdien 31.12 (regnskapsloven § 5-2). Ekorn vurderer hvert selskap for seg."),
                            tr!("En nedskrivning er en kostnad i regnskapet, men gir ikke fradrag i skatten. Stiger kursen igjen, føres nedskrivningen tilbake, aldri til mer enn kostprisen."),
                            tr!("Skriv verdien i kroner for alle aksjene i selskapet, slik oppgaven fra megleren viser den 31.12."),
                        ],
                        vec![oppgi],
                    )
                };
                let Some(svar) = gyldig(g, &s, None, merknader) else { spoer!(s) };
                for (isin, navn, ..) in &eid {
                    match svar.belop(isin).filter(|b| *b >= 0) {
                        Some(b) => markedsverdier.insert(isin.clone(), b),
                        None => spoer!(Spoersmaal { feil: Some(tr!("Skriv markedsverdien av {papir} 31.12 som et beløp i kroner, 0 eller mer.", papir = papir(isin, navn))), ..s }),
                    };
                }
                for h in portefolje.verdsett(&markedsverdier)? {
                    let Some((neste, _)) = tilstand.utfoer(&h) else {
                        return Err(tr!("Intern feil: verdsettingen av aksjene hos megleren kan ikke føres ({hendelse}). Ingenting er skrevet.", hendelse = h.navn()).into());
                    };
                    *tilstand = neste;
                    match h {
                        Hendelse::ReverseringMarked { belop } => reversert_31_12 = belop,
                        Hendelse::NedskrivningMarked { belop } => nedskrevet_31_12 = belop,
                        _ => {}
                    }
                }
                let verdi = kr(markedsverdier.values().sum());
                let utfall = match (nedskrevet_31_12, reversert_31_12) {
                    (0, 0) => tr!("Aksjene er verdt {verdi} 31.12. Ingenting skrives ned eller føres tilbake.", verdi),
                    (ned, 0) => tr!("Aksjene er verdt {verdi} 31.12, og skrives ned med {ned}.", verdi, ned = kr(ned)),
                    (0, opp) => tr!("Aksjene er verdt {verdi} 31.12, og {opp} av tidligere nedskrivning føres tilbake.", verdi, opp = kr(opp)),
                    (ned, opp) => tr!("Aksjene er verdt {verdi} 31.12. {ned} skrives ned, og {opp} av tidligere nedskrivning føres tilbake.", verdi, ned = kr(ned), opp = kr(opp)),
                };
                vv.besvart(&s, &svar, utfall, tr!("Ditt svar, og det laveste av kostpris og markedsverdi for hvert selskap."));
            }
            vv.bilag.push(Bilagskrav {
                id: "megler-aaret".into(),
                gjelder: format!("Kontoen hos megleren i {aar}"),
                dokument: tr!("Oversikten fra megleren over alle transaksjonene i {aar}", aar),
                hvorfor: tr!("Kjøp, salg, utbytte og gebyrer hos megleren står ikke i bankeksporten. Oversikten fra megleren dokumenterer dem (bokføringsloven § 10)."),
                paakrevd: true,
            });
            vv.bilag.push(Bilagskrav {
                id: "megler-beholdning".into(),
                gjelder: format!("Innskudd og aksjer hos megleren 31.12.{aar} ({})", kr(tilstand.bal.megler + tilstand.bal.marked - tilstand.bal.marked_ned)),
                dokument: tr!("Oppgaven fra megleren over innskudd og beholdning 31.12.{aar}", aar),
                hvorfor: tr!("Oppgaven viser innskuddet og markedsverdien av aksjene 31.12, som balansen bygger på (bokføringsloven §§ 10 og 11)."),
                paakrevd: true,
            });
        }
        self.markedsverdier = markedsverdier;
        self.fond = fond;
        self.reversert_31_12 = reversert_31_12;
        self.nedskrevet_31_12 = nedskrevet_31_12;
        Ok(())
    }
}
