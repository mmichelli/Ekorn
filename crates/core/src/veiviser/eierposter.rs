//! Aksjene i andre selskaper 31.12: linjen i balansen og verdien.

use super::*;

impl Loep<'_> {
    /// Et datterselskap eller tilknyttet selskap som er solgt ned i året, står bare på samme
    /// linje i balansen når selskapet fortsatt har innflytelsen 31.12 (regnskapsloven §§ 1-3 og
    /// 1-4). selskap.yaml har eierandelen fra før salget, så Ekorn spør.
    pub(super) fn balanselinjene(&mut self) -> Result<(), Stans> {
        let (g, aar) = (self.g, self.aar);
        let Loep { vv, merknader, salg, .. } = self;
        for (p, _) in g.selskap.eierposter_31_12(aar, salg).into_iter().filter(|(p, rest)| *rest > 0 && *rest < p.kostpris) {
            let (Some(i), Ok(kategori)) = (g.selskap.eierposter.iter().position(|e| std::ptr::eq(e, p)), p.kategori()) else { continue };
            let flyttes = tr!("Den flyttingen fører ikke Ekorn. Året stopper, og en regnskapsfører må føre det.");
            let (tekst, hjelp, lov, ja, nei, da) = match kategori {
                Kategori::Datter => (
                    tr!("Selskapet solgte en del av aksjene i {selskap} i {aar}. Er {selskap} fortsatt et datterselskap 31.12.{aar}?", selskap = p.selskap, aar),
                    tr!("Et selskap er et datterselskap når eieren har bestemmende innflytelse over det: flertallet av stemmene, eller rett til å velge eller avsette flertallet i styret (regnskapsloven § 1-3). Da står aksjene på linjen «Aksjer i datterselskap» i balansen."),
                    "rskl 1-3",
                    tr!("Ja, selskapet har fortsatt bestemmende innflytelse"),
                    tr!("Nei, ikke lenger"),
                    tr!("Aksjene skal da stå på en annen linje i balansen: «Investeringer i tilknyttet selskap» fra 20 % av stemmene, ellers «Andre aksjer»."),
                ),
                Kategori::Tilknyttet => (
                    tr!("Selskapet solgte en del av aksjene i {selskap} i {aar}. Eier selskapet fortsatt 20 % eller mer av stemmene i {selskap} 31.12.{aar}?", selskap = p.selskap, aar),
                    tr!("Et selskap regnes som tilknyttet når eieren har betydelig innflytelse, som normalt foreligger ved minst 20 % av stemmene (regnskapsloven § 1-4). Da står aksjene på linjen «Investeringer i tilknyttet selskap» i balansen."),
                    "rskl 1-4",
                    tr!("Ja, 20 % eller mer"),
                    tr!("Nei, under 20 %"),
                    tr!("Aksjene skal da stå på linjen «Andre aksjer» i balansen."),
                ),
                Kategori::Andre => continue,
            };
            vv.steg_i_alt += 1;
            let s = Spoersmaal {
                gjelder: p.selskap.clone(),
                lov: vec![lov.into()],
                ..enkelt(
                    &balanselinje_id(i),
                    tr!("{selskap} etter salget", selskap = p.selskap),
                    tekst,
                    vec![hjelp],
                    vec![valg("ja", &ja, &tr!("Aksjene blir stående på linjen «{linje}».", linje = eierpostlinje(kategori))), utenfor("nei", &nei, &format!("{da} {flyttes}"))],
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
            vv.besvart(&s, &svar, svartekst(&s, &svar), ditt_svar());
        }
        Ok(())
    }

    /// Verdien av aksjene i andre selskaper 31.12. De står til kostpris, og skrives ned når
    /// verdien har falt og fallet ikke ventes å gå over (regnskapsloven § 5-3 tredje ledd).
    /// Aksjer som er skrevet ned fra før, føres tilbake når grunnen til nedskrivningen er borte.
    /// Det hver eierpost er skrevet ned med nå: fra 01.01, minus det som gikk ut ved salg i året.
    pub(super) fn verdifall(&mut self) -> Result<(), Stans> {
        let (g, aar) = (self.g, self.aar);
        let Loep { vv, merknader, ned_eierposter, tilstand, salg, etter_svar, .. } = self;
        let ned_foer = |i: usize| ned_eierposter.naa(i);
        let mut verdiendringer: BTreeMap<usize, (i64, i64)> = BTreeMap::new();
        let eid: Vec<(usize, &spor::Eierpost, i64)> = g.selskap.eierposter_31_12(aar, salg).into_iter().filter(|(_, rest)| *rest > 0).filter_map(|(p, rest)| g.selskap.eierposter.iter().position(|e| std::ptr::eq(e, p)).map(|i| (i, p, rest))).collect();
        // Steget er talt med fra start. Er alle aksjene solgt i året, faller det bort.
        if vv.verdifallsteg && eid.is_empty() {
            vv.verdifallsteg = false;
            vv.steg_i_alt -= 1;
        }
        if !eid.is_empty() {
            let skrevet_ned: Vec<&(usize, &spor::Eierpost, i64)> = eid.iter().filter(|(i, ..)| ned_foer(*i) > 0).collect();
            let mut oppgi = valg("verdi", &tr!("Nei, oppgi hva aksjene er verdt"), &tr!("Aksjene skrives ned til verdien du oppgir. Er aksjer som er skrevet ned fra før, verdt mer igjen, føres nedskrivningen tilbake, aldri til mer enn kostprisen."));
            oppgi.felt = eid.iter().map(|(i, p, rest)| Felt { id: format!("post{i}"), ledetekst: tr!("Aksjene i {selskap}, som står til {bokfoert}: verdien 31.12.{aar} (la stå tomt når de står som de skal)", selskap = p.selskap, bokfoert = kr(rest - ned_foer(*i)), aar), slag: Feltslag::Belop, valgfritt: true }).collect();
            let holder = if skrevet_ned.is_empty() {
                tr!("Ja, ingen av dem har falt i verdi på en måte som ikke ventes å gå over")
            } else {
                tr!("Ja, ingen av dem har falt i verdi på en måte som ikke ventes å gå over, og aksjene som er skrevet ned fra før, er ikke verdt mer enn de står til")
            };
            let mut hjelp = vec![
                tr!("Aksjer i andre selskaper står i balansen til kostpris. Har verdien falt, og fallet ikke ventes å gå over, skal aksjene skrives ned til virkelig verdi (regnskapsloven § 5-3). Et fall som ventes å gå over, endrer ingenting, og aksjer skrives aldri opp over kostpris."),
                tr!("Virkelig verdi er det aksjene kunne vært solgt for. Selskapets siste årsregnskap, prisen i en ny emisjon eller et salg av aksjer i selskapet sier noe om den."),
                tr!("En nedskrivning er en kostnad i regnskapet, men gir ikke fradrag i skatten, og det som føres tilbake senere, er ikke skattepliktig inntekt."),
            ];
            for (i, p, rest) in &skrevet_ned {
                hjelp.push(tr!("Aksjene i {selskap} kostet {kost} og er skrevet ned med {ned}. Er grunnen til nedskrivningen borte, helt eller delvis, skal den føres tilbake.", selskap = p.selskap, kost = kr(*rest), ned = kr(ned_foer(*i))));
            }
            let s = Spoersmaal {
                // Endres aksjene selskapet eier, eller det de står til, gjelder ikke svaret lenger.
                gjelder: eid.iter().map(|(i, _, rest)| format!("{i}: {}", t(rest - ned_foer(*i)).replace(' ', ""))).collect::<Vec<_>>().join(", "),
                lov: vec!["rskl 5-3".into(), "bokfl 11".into()],
                ..enkelt(
                    "verdifall",
                    tr!("Verdien av aksjene"),
                    tr!("Er aksjene selskapet eier i andre selskaper, verdt minst det de står til i balansen 31.12.{aar}?", aar),
                    hjelp,
                    vec![
                        valg("ja", &holder, &tr!("Ingenting skrives ned eller føres tilbake.")),
                        oppgi,
                        utenfor("usikker", &tr!("Jeg vet ikke hva aksjene er verdt"), &tr!("Aksjene skal vurderes når årsregnskapet lages (regnskapsloven § 5-3), og det kan ikke Ekorn gjøre for deg. Året stopper til verdien er avklart, for eksempel med regnskapsfører.")),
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
            let mut utfall = svartekst(&s, &svar);
            if svar.valg == "verdi" {
                // Verdien per selskap regnes fra eierpostene i selskap.yaml. Stemmer de ikke med
                // balansen, vet ikke Ekorn hva aksjene i hvert selskap står til.
                for k in [Kategori::Datter, Kategori::Tilknyttet, Kategori::Andre] {
                    let liste: i64 = eid.iter().filter(|(_, p, _)| p.kategori().ok() == Some(k)).map(|(.., rest)| rest).sum();
                    if liste != tilstand.bal.eierposter(k) {
                        spoer!(Spoersmaal { feil: Some(tr!("Eierpostene i selskap.yaml har kostpris {liste} på linjen «{linje}», men i regnskapet er kostprisen {balanse} der. Da vet ikke Ekorn hva aksjene i hvert selskap står til. Rett eierpostene i selskap.yaml (kjøp, salg og kostpris) før noe skrives ned.", liste = kr(liste), linje = eierpostlinje(k), balanse = kr(tilstand.bal.eierposter(k)))), ..s });
                    }
                }
                let mut ny = tilstand.clone();
                let mut deler: Vec<String> = Vec::new();
                for (i, p, rest) in &eid {
                    let felt = format!("post{i}");
                    if svar.felt.get(&felt).is_none_or(|f| f.trim().is_empty()) {
                        continue;
                    }
                    let Some(verdi) = svar.belop(&felt).filter(|v| *v >= 0) else {
                        spoer!(Spoersmaal { feil: Some(tr!("Skriv verdien av aksjene i {selskap} som et beløp i kroner, 0 eller mer.", selskap = p.selskap)), ..s })
                    };
                    // Nedskrivningen følges fra år til år på navnet, så det må være ett.
                    if g.selskap.eid_i(aar).filter(|(_, e)| norm(&e.selskap) == norm(&p.selskap)).count() > 1 {
                        spoer!(Spoersmaal { feil: Some(tr!("Aksjene i {selskap} står som flere eierposter i selskap.yaml. Da kan ikke Ekorn følge nedskrivningen fra år til år, og fører den ikke. En regnskapsfører må føre {aar}.", selskap = p.selskap, aar)), ..s })
                    }
                    let kategori = p.kategori()?;
                    let (ned, bokfoert) = (ned_foer(*i), rest - ned_foer(*i));
                    let h = match verdi.cmp(&bokfoert) {
                        std::cmp::Ordering::Less => Hendelse::NedskrivningEierpost { belop: bokfoert - verdi, kategori },
                        std::cmp::Ordering::Greater if ned > 0 => Hendelse::ReverseringEierpost { belop: (verdi - bokfoert).min(ned), kategori },
                        std::cmp::Ordering::Greater => spoer!(Spoersmaal { feil: Some(tr!("Aksjene i {selskap} står til kostpris ({bokfoert}), og aksjer skrives ikke opp over kostpris (regnskapsloven § 5-3). La feltet stå tomt.", selskap = p.selskap, bokfoert = kr(bokfoert))), ..s }),
                        std::cmp::Ordering::Equal => spoer!(Spoersmaal { feil: Some(tr!("Aksjene i {selskap} står alt til {bokfoert}. La feltet stå tomt når verdien ikke er endret.", selskap = p.selskap, bokfoert = kr(bokfoert))), ..s }),
                    };
                    let Some((neste, _)) = ny.utfoer(&h) else {
                        spoer!(Spoersmaal { feil: Some(tr!("Ekorn kan ikke føre endringen for aksjene i {selskap}: det som står på linjen i balansen, stemmer ikke med eierpostene i selskap.yaml. Avklar med regnskapsfører.", selskap = p.selskap)), ..s })
                    };
                    ny = neste;
                    match h {
                        Hendelse::NedskrivningEierpost { belop, .. } => {
                            verdiendringer.insert(*i, (belop, 0));
                            deler.push(tr!("Aksjene i {selskap} skrives ned med {belop}, til {verdi}.", selskap = p.selskap, belop = kr(belop), verdi = kr(bokfoert - belop)));
                            etter_svar.push(format!("Aksjene i {}: skrevet ned med {} til {} etter svar i veiviseren.", p.selskap, kr(belop), kr(bokfoert - belop)));
                        }
                        Hendelse::ReverseringEierpost { belop, .. } => {
                            verdiendringer.insert(*i, (0, belop));
                            deler.push(tr!("{belop} av nedskrivningen på aksjene i {selskap} føres tilbake, så de står til {verdi}.", selskap = p.selskap, belop = kr(belop), verdi = kr(bokfoert + belop)));
                            etter_svar.push(format!("Aksjene i {}: {} av nedskrivningen ført tilbake, til {}, etter svar i veiviseren.", p.selskap, kr(belop), kr(bokfoert + belop)));
                        }
                        _ => {}
                    }
                }
                if deler.is_empty() {
                    spoer!(Spoersmaal { feil: Some(tr!("Oppgi verdien for aksjene i minst ett selskap, eller svar at ingen av dem har falt i verdi.")), ..s });
                }
                *tilstand = ny;
                utfall = deler.join(" ");
                vv.bilag.push(Bilagskrav {
                    id: "verdifall-grunnlag".into(),
                    gjelder: format!("Verdien av aksjene i andre selskaper 31.12.{aar}"),
                    dokument: tr!("Grunnlaget for verdien av aksjene, for eksempel selskapets siste årsregnskap, en emisjonskurs eller en verdivurdering"),
                    hvorfor: tr!("Nedskrivningen står ikke i banken. Balansepostene skal være dokumentert når årsregnskapet lages (bokføringsloven § 11), og grunnlaget viser hvorfor aksjene står til den verdien."),
                    paakrevd: true,
                });
            }
            vv.besvart(&s, &svar, utfall, ditt_svar());
        }
        // Radene under «Nedskrivning av aksjer»: alt som var skrevet ned 01.01, og årets endringer.
        let mut nedskrivninger: Vec<Nedskrivning> = Vec::new();
        for (i, p) in g.selskap.eierposter.iter().enumerate() {
            let (inn, salg) = (ned_eierposter.foer.get(&i).copied().unwrap_or(0), ned_eierposter.ut_ved_salg.get(&i).copied().unwrap_or(0));
            let (ned, tilbake) = verdiendringer.get(&i).copied().unwrap_or((0, 0));
            if inn != 0 || ned != 0 || tilbake != 0 {
                nedskrivninger.push(Nedskrivning { selskap: p.selskap.clone(), kategori: p.kategori()?, inn, ned, tilbake, salg });
            }
        }
        self.nedskrivninger = nedskrivninger;
        Ok(())
    }
}
