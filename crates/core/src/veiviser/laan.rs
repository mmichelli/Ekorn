//! Lånene 31.12, begge veier, og salgssummen selskapet har til gode.

use super::*;

impl Loep<'_> {
    /// Lånet fra eier: langsiktig eller kortsiktig gjeld avhenger av vilkårene.
    pub(super) fn laan_fra_eier(&mut self) -> Result<(), Stans> {
        let (g, aar) = (self.g, self.aar);
        let Loep { vv, merknader, fjor, aapning, tilstand, .. } = self;
        let mut laan_kortsiktig = false;
        if tilstand.bal.laan > 0 {
            let mut hjelp = vec![
                tr!("Et lån som ikke skal betales tilbake innen ett år, står som langsiktig gjeld. Kan du kreve pengene tilbake når som helst, står det normalt som kortsiktig gjeld. Låneavtalen sier hva som gjelder. Er du i tvil, spør regnskapsføreren."),
                tr!("Et lån med rente gir rentekostnader i selskapet og renteinntekt for deg. Det fører ikke Ekorn."),
            ];
            if fjor.is_none() && aapning.laan > 0 {
                hjelp.push(om_fjoraarets_linje());
            }
            let s = Spoersmaal {
                lov: vec!["rskl 6-2".into(), "bokfl 10".into()],
                ..enkelt(
                    "laan",
                    tr!("Lånet fra deg"),
                    tr!("Selskapet skylder deg {laan} per 31.12.{aar}. Hva er avtalt om lånet?", laan = kr(tilstand.bal.laan), aar),
                    hjelp,
                    vec![
                        valg("langsiktig", &tr!("Rentefritt, og skal ikke betales tilbake innen ett år"), &tr!("Står som «lån fra aksjonær» under langsiktig gjeld.")),
                        valg("kortsiktig", &tr!("Rentefritt, og kan kreves tilbake når som helst eller skal betales innen ett år"), &tr!("Står som «lån fra aksjonær» under kortsiktig gjeld.")),
                        utenfor("rente", &tr!("Lånet har rente"), &tr!("Renter på lån fra eier er utenfor det Ekorn fører. Året stopper, og en regnskapsfører må føre det.")),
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
            laan_kortsiktig = svar.valg == "kortsiktig";
            vv.besvart(&s, &svar, svartekst(&s, &svar), ditt_svar());
        }
        self.laan_kortsiktig = laan_kortsiktig;
        Ok(())
    }

    /// Lånet fra et annet selskap: rentene som er lagt til, det som er gjort opp mot utbytte
    /// eller salgssum selskapet har til gode hos långiveren (motregning), og saldoen ifølge
    /// långiveren. Alle tre står på oppgaven fra långiveren, og ingen av dem i banken.
    pub(super) fn laan_fra_selskap(&mut self) -> Result<(), Stans> {
        let (g, aar, konsernlaan) = (self.g, self.aar, self.konsernlaan);
        let Loep { vv, merknader, fjor, aapning, tilstand, .. } = self;
        let mut laansdel = Selskapslaansdel { konsern: konsernlaan, ..Default::default() };
        if vv.selskapslaansteg {
            let laangiver = laangivere(&g.selskap).unwrap_or_else(|| tr!("långiveren"));
            let til_gode = [("motregnet_utbytte", tilstand.bal.fordring), ("motregnet_salgssum", tilstand.bal.salgssum)];
            let mut oppgi = valg("oppgi", &tr!("Oppgi rentene og saldoen"), &tr!("Rentene føres som rentekostnad, og lånet øker like mye. Saldoen kontrolleres mot det Ekorn kommer fram til."));
            oppgi.felt = vec![belopsfelt("renter", &tr!("Renter lagt til lånet i {aar} (0 hvis ingen)", aar))];
            if til_gode[0].1 > 0 {
                oppgi.felt.push(Felt { valgfritt: true, ..belopsfelt("motregnet_utbytte", &tr!("Utbytte fra {laangiver} gjort opp mot lånet, av {til_gode} til gode (la stå tomt hvis ikke)", laangiver = laangiver.clone(), til_gode = kr(til_gode[0].1))) });
            }
            if til_gode[1].1 > 0 {
                oppgi.felt.push(Felt { valgfritt: true, ..belopsfelt("motregnet_salgssum", &tr!("Salgssum fra {laangiver} gjort opp mot lånet, av {til_gode} til gode (la stå tomt hvis ikke)", laangiver = laangiver.clone(), til_gode = kr(til_gode[1].1))) });
            }
            oppgi.felt.push(belopsfelt("saldo", &tr!("Saldo på lånet 31.12.{aar} ifølge långiveren", aar)));
            let om_motregning = if til_gode.iter().any(|(_, b)| *b > 0) {
                tr!("Selskapet har {til_gode} til gode i utbytte eller salgssum. Er det {laangiver} som skylder pengene, og er de gjort opp mot lånet i stedet for å bli betalt (motregning), oppgi hvor mye. Da går lånet og det selskapet har til gode ned like mye, og ingenting føres som ny inntekt: utbyttet eller salget er alt ført. Motregning gjelder bare det {laangiver} selv skylder selskapet. Avtalen eller erklæringen om motregning er bilaget, og saldoen fra långiveren skal være etter motregningen.", til_gode = kr(til_gode[0].1 + til_gode[1].1), laangiver = laangiver.clone())
            } else {
                tr!("Har {laangiver} kjøpt aksjer av selskapet, eller vedtatt et utbytte til selskapet, og er det gjort opp mot lånet i stedet for å bli betalt (motregning)? Da står verken salget eller utbyttet i bankeksporten. Ta tilbake svaret på «Det Ekorn ikke fører», og velg der at utbyttet eller salgssummen ikke var kommet inn på kontoen 31.12: da føres inntekten, og motregningen oppgis her.", laangiver = laangiver.clone())
            };
            let s = Spoersmaal {
                lov: vec!["bokfl 10".into(), "sktl 6-41".into()],
                ..enkelt(
                    "selskapslaan",
                    tr!("Lånet fra {laangiver}", laangiver = laangiver.clone()),
                    tr!("Ved inngangen til {aar} skyldte selskapet {laangiver} {laan}. Hvor mye renter ble lagt til lånet i {aar}, og hva er saldoen 31.12.{aar}?", aar, laangiver = laangiver.clone(), laan = kr(aapning.andre_laan)),
                    vec![
                        tr!("Renter som ikke betales fra kontoen, men legges til lånet, står ikke i bankeksporten. Långiveren sender en oppgave over renter og saldo ved årets slutt, og den er bilaget."),
                        tr!("Rentene er en kostnad for selskapet og gir fradrag i skatten. Er netto rentekostnader over 5 millioner kroner, kan fradraget avskjæres (skatteloven § 6-41). Det fører ikke Ekorn."),
                        om_motregning,
                    ],
                    vec![
                        oppgi,
                        utenfor("motregning", &tr!("Lånet er gjort opp, helt eller delvis, på en annen måte uten at pengene gikk over kontoen: ettergivelse, omgjøring til aksjer, eller motregning mot noe annet enn utbytte eller salgssum selskapet hadde til gode"), &tr!("Et slikt oppgjør står ikke i bankeksporten, og det fører ikke Ekorn. Året stopper, og en regnskapsfører må føre det.")),
                        utenfor("annet", &tr!("Noe annet: lånet er i en annen valuta, eller har andre vilkår enn rente og nedbetaling"), &tr!("Det er utenfor det Ekorn fører. Året stopper, og en regnskapsfører må føre det.")),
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
            let Some(renter) = svar.belop("renter").filter(|r| *r >= 0) else {
                spoer!(Spoersmaal { feil: Some(tr!("Skriv rentene som et beløp i kroner, 0 eller mer, for eksempel 12500.")), ..s })
            };
            let Some(saldo) = svar.belop("saldo") else {
                spoer!(Spoersmaal { feil: Some(tr!("Skriv saldoen på lånet som et beløp i kroner, for eksempel 1025000.")), ..s })
            };
            // Et tomt felt er ingen motregning.
            let mut motregnet = [0i64; 2];
            for (i, (felt, kan)) in til_gode.iter().enumerate() {
                if *kan == 0 || svar.felt.get(*felt).is_none_or(|f| f.trim().is_empty()) {
                    continue;
                }
                let Some(belop) = svar.belop(felt).filter(|b| *b >= 0) else {
                    spoer!(Spoersmaal { feil: Some(tr!("Skriv det som er gjort opp mot lånet som et beløp i kroner, eller la feltet stå tomt.")), ..s })
                };
                if belop > *kan {
                    spoer!(Spoersmaal { feil: Some(tr!("Du oppga {belop} gjort opp mot lånet, men selskapet har bare {kan} til gode. Motregningen kan ikke være større enn det som står til gode.", belop = kr(belop), kan = kr(*kan))), ..s })
                }
                motregnet[i] = belop;
            }
            // Rentene legges til før motregningen: da kan hele lånet, med årets renter, gjøres opp.
            let laan_med_renter = tilstand.bal.andre_laan + renter;
            if motregnet[0] + motregnet[1] > laan_med_renter {
                spoer!(Spoersmaal { feil: Some(tr!("Du oppga {belop} gjort opp mot lånet, men lånet er bare {laan} med årets renter. Det selskapet har til gode utover lånet, er ikke gjort opp ved motregning.", belop = kr(motregnet[0] + motregnet[1]), laan = kr(laan_med_renter))), ..s })
            }
            let mut etter = tilstand.clone();
            for (belop, h) in [(renter, Hendelse::RenterLagtTilLaan { belop: renter, konsern: konsernlaan }), (motregnet[0], Hendelse::FordringMotregnet { belop: motregnet[0] }), (motregnet[1], Hendelse::SalgssumMotregnet { belop: motregnet[1] })] {
                if belop > 0 {
                    etter = match etter.utfoer(&h) {
                        Some((neste, _)) => neste,
                        None => spoer!(Spoersmaal { feil: Some(tr!("Ekorn kan ikke føre dette valget slik regnskapet står nå. Velg et annet svar. Er svaret riktig, avklar med regnskapsfører.")), ..s }),
                    };
                }
            }
            if saldo != etter.bal.andre_laan {
                // Tallet som ville gått gjennom oppgis ikke: da kontrollerte svaret ingenting.
                let mut feil = tr!("Saldoen {saldo} stemmer ikke med lånet 01.01 ({aapning}), linjene om lånet i bankeksporten og rentene du har oppgitt ({renter}). Les tallene en gang til på oppgaven fra långiveren. Er de riktige, mangler en linje om lånet i bankeksporten, en linje er ført som noe annet, eller lånet er gjort opp uten at pengene gikk over kontoen (velg det svaret).", saldo = kr(saldo), aapning = kr(aapning.andre_laan), renter = kr(renter));
                if motregnet[0] + motregnet[1] > 0 {
                    feil = format!("{feil} {}", tr!("Motregningen du oppga ({belop}), er regnet med.", belop = kr(motregnet[0] + motregnet[1])));
                } else if til_gode.iter().any(|(_, b)| *b > 0) {
                    feil = format!("{feil} {}", tr!("Er noe av det selskapet har til gode, gjort opp mot lånet (motregning), oppgi beløpet i feltet for det."));
                }
                spoer!(Spoersmaal { feil: Some(feil), ..s })
            }
            *tilstand = etter;
            laansdel = Selskapslaansdel { konsern: konsernlaan, renter, motregnet_utbytte: motregnet[0], motregnet_salgssum: motregnet[1] };
            if laansdel.motregnet() > 0 {
                vv.bilag.push(Bilagskrav {
                    id: "motregning".into(),
                    gjelder: format!("Motregning mot lånet fra {laangiver} ({})", kr(laansdel.motregnet())),
                    dokument: tr!("Avtalen eller erklæringen om motregning"),
                    hvorfor: tr!("Motregningen står ikke i banken. Avtalen eller erklæringen viser hva som er gjort opp mot lånet, og når (bokføringsloven § 10)."),
                    paakrevd: true,
                });
            }
            vv.bilag.push(Bilagskrav {
                id: "selskapslaan".into(),
                gjelder: format!("Lån fra {laangiver} 31.12.{aar} ({}), renter lagt til lånet ({})", kr(saldo), kr(renter)),
                dokument: tr!("Oppgaven fra långiveren over renter og saldo for {aar}", aar),
                hvorfor: tr!("Rentene som er lagt til lånet, står ikke i banken. Oppgaven fra långiveren dokumenterer dem og saldoen 31.12 (bokføringsloven §§ 10 og 11)."),
                paakrevd: true,
            });
            vv.bilag.push(Bilagskrav {
                id: "selskapslaan-avtale".into(),
                gjelder: format!("Lån fra {laangiver}"),
                dokument: tr!("Låneavtalen med långiveren"),
                hvorfor: tr!("Avtalen viser at pengene er et lån, og vilkårene: rente, og når lånet skal betales tilbake (bokføringsloven § 10). Én avtale dekker alle linjene om lånet."),
                paakrevd: true,
            });
            let mut utfall = tr!("Renter lagt til lånet: {renter}. Saldo 31.12: {saldo}, og stemmer med långiveren.", renter = kr(renter), saldo = kr(saldo));
            if laansdel.motregnet() > 0 {
                utfall = format!("{utfall} {}", tr!("Gjort opp mot lånet ved motregning: {belop}.", belop = kr(laansdel.motregnet())));
            }
            vv.besvart(&s, &svar, utfall, tr!("Ditt svar, kontrollert mot lånet."));
        }

        // Vilkårene for lånet fra et annet selskap avgjør hvor det står i balansen: et lån som skal
        // betales tilbake innen ett år, eller som långiveren kan kreve tilbake når som helst, er
        // kortsiktig gjeld.
        let mut selskapslaan_kortsiktig = false;
        if tilstand.bal.andre_laan > 0 {
            vv.laanevilkaarsteg = true;
            vv.steg_i_alt += 1;
            let laangiver = laangivere(&g.selskap).unwrap_or_else(|| tr!("långiveren"));
            let mut hjelp = vec![
                tr!("Låneavtalen sier når lånet skal betales tilbake. Et lån som løper lenger enn ett år, står som langsiktig gjeld. Betales det ned med avdrag, kan hele lånet stå som langsiktig, også avdragene som forfaller det neste året (regnskapsloven § 5-13 tredje ledd). Slik fører Ekorn det."),
                tr!("Et lån uten avtalt forfall, som långiveren kan kreve tilbake når som helst, står normalt som kortsiktig gjeld. Det gjelder ofte et løpende mellomværende med et selskap du selv eier. Er du i tvil, spør regnskapsføreren."),
            ];
            if fjor.is_none() && aapning.andre_laan > 0 {
                hjelp.push(om_fjoraarets_linje());
            }
            let s = Spoersmaal {
                lov: vec!["rskl 6-2".into(), "rskl 5-13".into()],
                ..enkelt(
                    "selskapslaan_vilkaar",
                    tr!("Når lånet fra {laangiver} skal betales tilbake", laangiver = laangiver.clone()),
                    tr!("Selskapet skylder {laangiver} {laan} per 31.12.{aar}. Hva er avtalt om tilbakebetalingen?", laangiver = laangiver.clone(), laan = kr(tilstand.bal.andre_laan), aar),
                    hjelp,
                    vec![
                        valg("langsiktig", &tr!("Lånet løper lenger enn ett år etter 31.12.{aar}", aar), &tr!("Står som «andre langsiktige lån» under langsiktig gjeld.")),
                        valg("kortsiktig", &tr!("Hele lånet skal betales tilbake innen ett år etter 31.12.{aar}, eller långiveren kan kreve det tilbake når som helst", aar), &tr!("Står som «lån fra selskap» under kortsiktig gjeld, og sendes inn som annen kortsiktig gjeld.")),
                    ],
                )
            };
            let Some(svar) = gyldig(g, &s, None, merknader) else { spoer!(s) };
            selskapslaan_kortsiktig = svar.valg == "kortsiktig";
            vv.besvart(&s, &svar, svartekst(&s, &svar), ditt_svar());
        }
        self.selskapslaan_kortsiktig = selskapslaan_kortsiktig;
        self.laansdel = laansdel;
        Ok(())
    }

    /// Salgssum selskapet har til gode 31.12, etter det som er gjort opp mot lånet over. Ekorn
    /// fører den som en kortsiktig fordring til pålydende, og spør om det som gjør at den ikke
    /// kan stå slik.
    pub(super) fn salgssum(&mut self) -> Result<(), Stans> {
        let (g, aar) = (self.g, self.aar);
        let Loep { vv, merknader, tilstand, .. } = self;
        if tilstand.bal.salgssum > 0 {
            vv.salgssumsteg = true;
            vv.steg_i_alt += 1;
            let til_gode = kr(tilstand.bal.salgssum);
            let s = Spoersmaal {
                lov: vec!["asl 8-7".into(), "sktl 10-11".into(), "rskl 5-2".into(), "sktl 9-2".into(), "bokfl 10".into()],
                ..enkelt(
                    "salgssum",
                    tr!("Salgssummen selskapet har til gode"),
                    tr!("Selskapet har {til_gode} til gode 31.12.{aar} for aksjer det har solgt. Gjelder noe av dette?", til_gode = til_gode.clone(), aar),
                    vec![
                        tr!("Ekorn fører salgssummen som en kortsiktig fordring til pålydende: hele beløpet skal betales innen ett år, uten renter. Salget er ført det året aksjene gikk over til kjøperen (skatteloven § 9-2), og gevinsten er skattefri etter fritaksmetoden."),
                        tr!("Kreditt til en aksjonær eller en aksjonærs nærstående er noe annet: selskapet kan bare gi den innenfor det som kan deles ut som utbytte og mot betryggende sikkerhet (aksjeloven § 8-7), og for en personlig aksjonær regnes kreditten som utbytte (skatteloven § 10-11 fjerde ledd)."),
                    ],
                    vec![
                        valg("ok", &tr!("Nei, ingenting av dette: kjøperen er en uavhengig part, og skal betale alt innen ett år uten renter"), &tr!("Da står {til_gode} som «kortsiktige fordringer» per 31.12.{aar}.", til_gode = til_gode.clone(), aar)),
                        utenfor("naerstaaende", &tr!("Kjøperen er en aksjonær i selskapet, noen i en aksjonærs nære familie, et selskap de har bestemmende innflytelse over, eller et selskap i samme konsern"), &tr!("Kreditt til en aksjonær eller en aksjonærs nærstående kan bare gis innenfor det selskapet kan dele ut som utbytte, og mot betryggende sikkerhet (aksjeloven § 8-7). For en personlig aksjonær regnes kreditten som utbytte (skatteloven § 10-11 fjerde ledd). Det avgjør ikke Ekorn. Året stopper, og en regnskapsfører må føre det.")),
                        utenfor("langsiktig", &tr!("Noe av salgssummen forfaller senere enn ett år etter 31.12.{aar}, eller det er avtalt renter på den", aar), &tr!("Da er det et lån til kjøperen, med renter som er inntekt, og det fører ikke Ekorn for en salgssum. Året stopper, og en regnskapsfører må føre det.")),
                        utenfor("betinget", &tr!("Noe av salgssummen avhenger av noe som skjer senere, eller kan bli justert"), &tr!("Da er ikke salgssummen endelig, og det fører ikke Ekorn. Året stopper, og en regnskapsfører må føre det.")),
                        utenfor("tap", &tr!("Det er usikkert om kjøperen betaler hele beløpet"), &tr!("En fordring skal ikke stå høyere enn det selskapet venter å få inn (regnskapsloven § 5-2). Nedskrivning av en fordring fører ikke Ekorn. Året stopper, og en regnskapsfører må føre det.")),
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
            vv.besvart(&s, &svar, svartekst(&s, &svar), ditt_svar());
        }
        Ok(())
    }

    /// Lånet i banken: rentene og gebyrene banken har belastet, de påløpte rentene og
    /// restgjelden, alt fra årsoppgaven. Det som er betalt utover rentene og gebyrene, er avdrag.
    pub(super) fn laan_i_banken(&mut self) -> Result<(), Stans> {
        let (g, aar) = (self.g, self.aar);
        let Loep { vv, merknader, aapning, tilstand, .. } = self;
        let mut banklaansdel = Banklaansdel::default();
        if vv.banklaansteg {
            let (betalt, nytt) = (tilstand.bal.terminer, tilstand.bal.banklaan - aapning.banklaan);
            let mut oppgi = valg("oppgi", &tr!("Oppgi tallene fra årsoppgaven"), &tr!("Rentene og gebyrene føres som rentekostnad, og resten av det som er betalt på lånet, er avdrag. Restgjelden kontrolleres mot det Ekorn kommer fram til."));
            oppgi.felt = vec![
                belopsfelt("renter", &tr!("Renter og gebyrer banken har belastet lånet i {aar} (0 hvis ingen)", aar)),
                belopsfelt("paalopt", &tr!("Påløpte, ikke forfalte renter 31.12.{aar} (0 hvis ingen)", aar)),
                belopsfelt("saldo", &tr!("Restgjeld på lånet 31.12.{aar} ifølge banken", aar)),
                belopsfelt("over_fem", &tr!("Den delen av restgjelden som forfaller mer enn fem år etter 31.12.{aar} (0 hvis ingen)", aar)),
                belopsfelt("pant", &tr!("Den delen av restgjelden som er sikret med pant i selskapets eiendeler (0 hvis ingen)")),
                belopsfelt("pantsatt", &tr!("Balanseført verdi av eiendelene som er pantsatt (0 hvis ingen)")),
            ];
            let s = Spoersmaal {
                lov: vec!["bokfl 10".into(), "sktl 6-40".into(), "sktl 14-2".into(), "sktl 6-41".into(), "rskl 7-40".into()],
                ..enkelt(
                    "banklaan",
                    tr!("Lånet i banken"),
                    tr!("Ved inngangen til {aar} skyldte selskapet banken {laan}. I {aar} er {nytt} lånt og {betalt} betalt på lånet. Hva sier årsoppgaven fra banken for {aar}?", aar, laan = kr(aapning.banklaan), nytt = kr(nytt), betalt = kr(betalt)),
                    vec![
                        tr!("Et terminbeløp er avdrag, renter og gebyrer i ett beløp, og bankeksporten viser ikke fordelingen. Årsoppgaven fra banken viser rentene og gebyrene banken har belastet lånet i året, og restgjelden 31.12. Den er bilaget. Har selskapet flere lån i banker, legg sammen tallene."),
                        tr!("Har banken trukket et etableringsgebyr fra utbetalingen, eller lagt renter til lånet i en avdragsfri periode, er også det belastet lånet: ta det med i rentene og gebyrene."),
                        tr!("Renter som er påløpt og ikke forfalt 31.12, er renter for {aar} som betales i neste termin. De hører til {aar} (regnskapsloven § 4-1 og skatteloven § 14-2), og står i årsoppgaven.", aar),
                        tr!("Rentene er en kostnad for selskapet og gir fradrag i skatten (skatteloven § 6-40). Er netto rentekostnader over 5 millioner kroner, kan fradraget avskjæres (skatteloven § 6-41). Det fører ikke Ekorn."),
                        tr!("De tre siste tallene står i noten om gjelden (regnskapsloven § 7-40). Det som forfaller etter fem år, står i nedbetalingsplanen. Har banken pant i aksjene selskapet eier, er den balanseførte verdien det aksjene står til i balansen."),
                    ],
                    vec![
                        oppgi,
                        utenfor("kortsiktig", &tr!("Hele lånet skal betales tilbake innen ett år, eller det er en kassekreditt eller et byggelån"), &tr!("Et slikt lån står under kortsiktig gjeld, og det fører ikke Ekorn. Året stopper, og en regnskapsfører må føre det.")),
                        utenfor("refinansiert", &tr!("Lånet er innfridd, økt eller flyttet til en annen bank uten at pengene gikk over selskapets konto"), &tr!("Et oppgjør som ikke står i bankeksporten, fører ikke Ekorn. Året stopper, og en regnskapsfører må føre det.")),
                        utenfor("annet", &tr!("Noe annet: lånet er i en annen valuta, har en rentebytteavtale, eller noen har stilt garanti mot betaling"), &tr!("Det er utenfor det Ekorn fører. Året stopper, og en regnskapsfører må føre det.")),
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
            let mut tall = BTreeMap::new();
            for (id, navn) in [("renter", tr!("rentene og gebyrene")), ("paalopt", tr!("de påløpte rentene")), ("saldo", tr!("restgjelden")), ("over_fem", tr!("det som forfaller etter fem år")), ("pant", tr!("det som er sikret med pant")), ("pantsatt", tr!("verdien av det som er pantsatt"))] {
                let Some(v) = svar.belop(id).filter(|v| *v >= 0) else {
                    spoer!(Spoersmaal { feil: Some(tr!("Skriv {navn} som et beløp i kroner, 0 eller mer. Har årsoppgaven ingenting der, skriv 0.", navn)), ..s })
                };
                tall.insert(id, v);
            }
            let (renter, paalopt, saldo, over_fem, pant, pantsatt) = (tall["renter"], tall["paalopt"], tall["saldo"], tall["over_fem"], tall["pant"], tall["pantsatt"]);
            let mut etter = tilstand.clone();
            if renter > 0 || betalt > 0 {
                match etter.utfoer(&Hendelse::RenterBanklaan { belop: renter }) {
                    Some((neste, _)) => etter = neste,
                    None => spoer!(Spoersmaal { feil: Some(tr!("Det er betalt {betalt} på lånet. Med {renter} i renter og gebyrer er resten avdrag, og avdragene blir større enn lånet ({laan}). Les tallene en gang til i årsoppgaven fra banken.", betalt = kr(betalt), renter = kr(renter), laan = kr(tilstand.bal.banklaan))), ..s }),
                }
            }
            if saldo != etter.bal.banklaan {
                // Tallet som ville gått gjennom oppgis ikke: da kontrollerte svaret ingenting.
                spoer!(Spoersmaal { feil: Some(tr!("Restgjelden {saldo} stemmer ikke med lånet 01.01 ({aapning}), det som er lånt ({nytt}) og betalt ({betalt}) ifølge bankeksporten, og rentene og gebyrene du har oppgitt ({renter}). Les tallene en gang til i årsoppgaven fra banken, og husk gebyrene. Er de riktige, mangler en linje om lånet i bankeksporten, en linje er ført som noe annet, eller lånet er endret uten at pengene gikk over kontoen (velg det svaret).", saldo = kr(saldo), aapning = kr(aapning.banklaan), nytt = kr(nytt), betalt = kr(betalt), renter = kr(renter))), ..s })
            }
            if over_fem > saldo {
                spoer!(Spoersmaal { feil: Some(tr!("Det som forfaller mer enn fem år etter 31.12.{aar}, kan ikke være større enn restgjelden ({saldo}).", aar, saldo = kr(saldo))), ..s })
            }
            if pant > saldo {
                spoer!(Spoersmaal { feil: Some(tr!("Det som er sikret med pant, kan ikke være større enn restgjelden ({saldo}).", saldo = kr(saldo))), ..s })
            }
            if (pant > 0) != (pantsatt > 0) {
                spoer!(Spoersmaal { feil: Some(tr!("Er noe av lånet sikret med pant, skal også verdien av det som er pantsatt, stå der. Er ingenting pantsatt, er begge tallene 0.")), ..s })
            }
            if paalopt != etter.bal.paalopt {
                match etter.utfoer(&Hendelse::RenterPaaloept { belop: paalopt }) {
                    Some((neste, _)) => etter = neste,
                    None => spoer!(Spoersmaal { feil: Some(tr!("De påløpte rentene ({paalopt}) kan ikke føres slik. Uten restgjeld er ingenting påløpt, og rentekostnaden for {aar} blir ikke negativ: ved inngangen til året var {inn} påløpt, og det er betalt i år. Les tallene en gang til i årsoppgaven fra banken.", paalopt = kr(paalopt), aar, inn = kr(aapning.paalopt))), ..s }),
                }
            }
            *tilstand = etter;
            banklaansdel = Banklaansdel { nytt, betalt, renter, over_fem, pant, pantsatt };
            vv.bilag.push(Bilagskrav {
                id: "banklaan".into(),
                gjelder: format!("Lån i banken 31.12.{aar} ({}), renter og gebyrer ({}), påløpte renter ({})", kr(saldo), kr(renter), kr(paalopt)),
                dokument: tr!("Årsoppgaven fra banken for {aar}", aar),
                hvorfor: tr!("Fordelingen mellom avdrag, renter og gebyrer står ikke i bankeksporten. Årsoppgaven dokumenterer den, de påløpte rentene og restgjelden 31.12 (bokføringsloven §§ 10 og 11)."),
                paakrevd: true,
            });
            vv.bilag.push(Bilagskrav {
                id: "banklaan-avtale".into(),
                gjelder: "Lån i banken".into(),
                dokument: tr!("Låneavtalen med banken, med nedbetalingsplanen"),
                hvorfor: tr!("Avtalen viser vilkårene: rente, nedbetaling og sikkerhet (bokføringsloven § 10). Nedbetalingsplanen viser hva som forfaller mer enn fem år fram, og avtalen viser pantet. Begge står i noten om gjelden (regnskapsloven § 7-40)."),
                paakrevd: true,
            });
            let utfall = tr!("Renter og gebyrer: {renter}. Påløpte renter 31.12: {paalopt}. Restgjeld 31.12: {saldo}, og stemmer med banken.", renter = kr(renter), paalopt = kr(paalopt), saldo = kr(saldo));
            vv.besvart(&s, &svar, utfall, tr!("Ditt svar, kontrollert mot lånet."));
        }
        self.banklaansdel = banklaansdel;
        Ok(())
    }

    /// Lån selskapet har gitt andre selskaper: rentene som er lagt til, og det selskapet har
    /// til gode, per forhold til låntakeren.
    pub(super) fn utlaan(&mut self) -> Result<(), Stans> {
        let (g, aar, utlaan_gitt, utlaansrenter) = (self.g, self.aar, self.utlaan_gitt, self.utlaansrenter);
        let Loep { vv, merknader, aapning, laantakere, tilstand, .. } = self;
        let mut utlaan_lagt_til = [0i64; 3];
        if vv.utlaansteg {
            let del = Utlaansdel { laantakere, gitt: utlaan_gitt, lagt_til: utlaan_lagt_til };
            let i_bruk: Vec<Kategori> = UTLAANSKATEGORIER.into_iter().filter(|k| laantakere.iter().any(|l| l.kategori == *k)).collect();
            let alle = laantakere.iter().map(|l| l.navn.as_str()).collect::<Vec<_>>().join(", ");
            let mut oppgi = valg("oppgi", &tr!("Oppgi rentene og det selskapet har til gode"), &tr!("Rentene føres som renteinntekt, og lånet øker like mye. Beløpet selskapet har til gode, kontrolleres mot det Ekorn kommer fram til."));
            for k in &i_bruk {
                let (id, laantaker) = (k.navn(), del.navn(*k));
                oppgi.felt.push(belopsfelt(&format!("renter_{id}"), &tr!("Renter lagt til lånet til {laantaker} i {aar} (0 hvis ingen)", laantaker = laantaker.clone(), aar)));
                oppgi.felt.push(belopsfelt(&format!("saldo_{id}"), &tr!("Det selskapet har til gode hos {laantaker} 31.12.{aar}", laantaker, aar)));
            }
            let s = Spoersmaal {
                lov: vec!["rskl 5-1".into(), "asl 8-7".into(), "sktl 13-1".into(), "sktfvl 8-11".into(), "bokfl 10".into()],
                ..enkelt(
                    "utlaan",
                    tr!("Lånet til {laantaker}", laantaker = alle.clone()),
                    tr!("Selskapet har lånt ut penger til {laantaker}. Hvor mye renter ble lagt til lånet i {aar} uten å bli betalt, og hvor mye har selskapet til gode 31.12.{aar}?", laantaker = alle.clone(), aar),
                    vec![
                        tr!("Renter som ikke betales til kontoen, men legges til lånet, står ikke i bankeksporten. De er likevel inntekt i {aar}, og skattepliktige fullt ut. Renteberegningen etter låneavtalen er bilaget.", aar),
                        tr!("Et lån mellom selskaper med samme eiere skal ha vilkår som mellom uavhengige parter. Uten renter kan Skatteetaten fastsette inntekten ved skjønn (skatteloven § 13-1)."),
                        tr!("Ekorn fører lånet som en langsiktig fordring til pålydende. Svarene under gjelder det Ekorn ikke fører."),
                    ],
                    vec![
                        oppgi,
                        utenfor("kortsiktig", &tr!("Hele lånet, eller en del av det, skal betales tilbake innen ett år etter 31.12.{aar}", aar), &tr!("En fordring som skal betales tilbake innen ett år, kan ikke stå som anleggsmiddel (regnskapsloven § 5-1), og det fører ikke Ekorn. Året stopper, og en regnskapsfører må føre det.")),
                        utenfor("naerstaaende", &tr!("Låntakeren er en aksjonær i selskapet, eller et selskap som en aksjonær eller en aksjonærs nære familie har bestemmende innflytelse over, og er ikke et datterselskap"), &tr!("Kreditt til en aksjonær eller en aksjonærs nærstående kan bare gis innenfor det selskapet kan dele ut som utbytte, og mot betryggende sikkerhet (aksjeloven § 8-7). Det avgjør ikke Ekorn. Året stopper, og en regnskapsfører må føre det.")),
                        utenfor("tap", &tr!("Det er usikkert om låntakeren kan betale tilbake hele lånet"), &tr!("Da kan lånet måtte skrives ned (regnskapsloven § 5-3), og det fører ikke Ekorn. Året stopper, og en regnskapsfører må føre det.")),
                        utenfor("motregning", &tr!("Lånet er gjort opp, helt eller delvis, uten at pengene gikk over kontoen: ved motregning, ettergivelse eller omgjøring til aksjer"), &tr!("Et slikt oppgjør står ikke i bankeksporten, og det fører ikke Ekorn. Året stopper, og en regnskapsfører må føre det.")),
                        utenfor("annet", &tr!("Noe annet: lånet er i en annen valuta, eller har andre vilkår enn rente og nedbetaling"), &tr!("Det er utenfor det Ekorn fører. Året stopper, og en regnskapsfører må føre det.")),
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
            let mut etter = tilstand.clone();
            for k in &i_bruk {
                let (id, laantaker) = (k.navn(), del.navn(*k));
                let Some(renter) = svar.belop(&format!("renter_{id}")).filter(|r| *r >= 0) else {
                    spoer!(Spoersmaal { feil: Some(tr!("Skriv rentene som er lagt til lånet til {laantaker} som et beløp i kroner, 0 eller mer, for eksempel 12500.", laantaker)), ..s })
                };
                let Some(saldo) = svar.belop(&format!("saldo_{id}")).filter(|s| *s >= 0) else {
                    spoer!(Spoersmaal { feil: Some(tr!("Skriv det selskapet har til gode hos {laantaker} som et beløp i kroner, 0 eller mer, for eksempel 1025000.", laantaker)), ..s })
                };
                if renter > 0 {
                    match etter.utfoer(&Hendelse::RenterLagtTilUtlaan { belop: renter, kategori: *k }) {
                        Some((neste, _)) => etter = neste,
                        None => spoer!(Spoersmaal { feil: Some(tr!("Ekorn kan ikke føre dette valget slik regnskapet står nå. Velg et annet svar. Er svaret riktig, avklar med regnskapsfører.")), ..s }),
                    }
                }
                if saldo != etter.bal.utlaan(*k) {
                    // Tallet som ville gått gjennom oppgis ikke: da kontrollerte svaret ingenting.
                    spoer!(Spoersmaal { feil: Some(tr!("{saldo} til gode hos {laantaker} stemmer ikke med lånet 01.01 ({aapning}), linjene om lånet i bankeksporten og rentene du har oppgitt ({renter}). Les tallene en gang til i låneavtalen og renteberegningen. Er de riktige, mangler en linje om lånet i bankeksporten, en linje er ført som noe annet, eller lånet er gjort opp uten at pengene gikk over kontoen (velg det svaret).", saldo = kr(saldo), laantaker, aapning = kr(aapning.utlaan(*k)), renter = kr(renter))), ..s })
                }
                utlaan_lagt_til[slagnr(*k)] = renter;
            }
            *tilstand = etter;
            let (til_gode_31_12, renter): (i64, i64) = (tilstand.bal.utlaan_i_alt(), utlaan_lagt_til.iter().sum());
            // Over grensene skal et selskap med lån til et nærstående selskap levere melding om
            // kontrollerte transaksjoner. Den lager ikke Ekorn, og Ekorn vet ikke sikkert hvem som er
            // nærstående, så grensene måles mot alle lånene selskapet har gitt.
            let (til_gode_01_01, gitt): (i64, i64) = (UTLAANSKATEGORIER.iter().map(|k| aapning.utlaan(*k)).sum(), utlaan_gitt.iter().sum());
            let i_aaret = gitt + (til_gode_01_01 + gitt + renter - til_gode_31_12) + utlaansrenter.iter().sum::<i64>() + renter;
            if i_aaret >= KONTROLLERTE_TRANSAKSJONER || til_gode_31_12 >= KONTROLLERT_MELLOMVAERENDE {
                let hva = tr!(
                    "Selskapet har {til_gode} til gode på lån til andre selskaper 31.12.{aar}, og har i {aar} lånt ut, fått tilbake og fått renter for {i_aaret} til sammen. Er låntakeren et selskap dere eier eller kontrollerer minst 50 prosent av, skal selskapet levere melding om kontrollerte transaksjoner når transaksjonene i året er 10 millioner kroner eller mer, eller mellomværendet 31.12 er 25 millioner kroner eller mer (skatteforvaltningsloven § 8-11 og skatteforvaltningsforskriften § 8-11-1). Den meldingen lager ikke Ekorn, og Ekorn kan derfor ikke føre {aar} for deg.",
                    til_gode = kr(til_gode_31_12),
                    aar,
                    i_aaret = kr(i_aaret)
                );
                let videre = tr!("Dette skjer nå:\n- Svarene dine er lagret, og ingenting er gått tapt.\n- En regnskapsfører må føre {aar}. Gi dem det Ekorn har kommet fram til så langt: ekorn gjennomgang {aar}.\n- Er et beløp feil, rett svaret eller bankeksporten og kjør veiviseren igjen.", aar);
                vv.utenfor = Some(format!("{hva}\n\n{videre}"));
                vv.utenfor_svar = Some(s.id.clone());
                return Err(Stans::Utenfor);
            }
            // Uten renter i året: Ekorn fører det, og sier fra.
            for k in &i_bruk {
                let nr = slagnr(*k);
                if (aapning.utlaan(*k) > 0 || utlaan_gitt[nr] > 0) && utlaansrenter[nr] + utlaan_lagt_til[nr] == 0 {
                    let laantaker = del.navn(*k);
                    merknader.legg(|| {
                        tr!(
                            "Det er ikke ført renter på lånet til {laantaker} i {aar}. Har selskapene samme eiere, eller eier selskapet aksjer i låntakeren, skal lånet ha vilkår som mellom uavhengige parter. Uten renter kan Skatteetaten fastsette inntekten ved skjønn, som om lånet hadde hatt markedsrente (skatteloven § 13-1). Avklar renten med regnskapsfører.",
                            laantaker = laantaker.clone(),
                            aar
                        )
                    });
                }
            }
            vv.bilag.push(Bilagskrav {
                id: "utlaan-avtale".into(),
                gjelder: format!("Lån til {alle}"),
                dokument: tr!("Låneavtalen med låntakeren"),
                hvorfor: tr!("Avtalen viser at pengene er et lån, og vilkårene: rente, sikkerhet og når lånet skal betales tilbake (bokføringsloven § 10). Én avtale dekker alle linjene om lånet."),
                paakrevd: true,
            });
            if til_gode_31_12 > 0 || renter > 0 {
                vv.bilag.push(Bilagskrav {
                    id: "utlaan-renter".into(),
                    gjelder: format!("Lån til {alle} 31.12.{aar} ({}), renter lagt til lånet ({})", kr(til_gode_31_12), kr(renter)),
                    dokument: tr!("Renteberegningen for {aar}, og det selskapet har til gode 31.12, bekreftet av låntakeren", aar),
                    hvorfor: tr!("Rentene som er lagt til lånet, står ikke i banken. Beregningen dokumenterer dem, og bekreftelsen fra låntakeren dokumenterer det selskapet har til gode 31.12 (bokføringsloven §§ 10 og 11)."),
                    paakrevd: true,
                });
            }
            let utfall = tr!("Renter lagt til lånet: {renter}. Til gode 31.12: {saldo}, og stemmer med lånet.", renter = kr(renter), saldo = kr(til_gode_31_12));
            vv.besvart(&s, &svar, utfall, tr!("Ditt svar, kontrollert mot lånet."));
        }
        self.utlaan_lagt_til = utlaan_lagt_til;
        Ok(())
    }
}
