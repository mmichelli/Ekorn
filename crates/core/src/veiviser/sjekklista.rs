//! Det Ekorn ikke ser i bankfila, og må spørre om.

use super::*;

impl Loep<'_> {
    /// Andre kontoer, og det som ikke står i bankfila.
    pub(super) fn sjekklista(&mut self) -> Result<(), Stans> {
        let (g, aar, fjoraar, forslag_fjor, solgt_datter) = (self.g, self.aar, self.fjoraar, self.forslag_fjor, self.solgt_datter);
        let Loep { vv, merknader, aapning, ned_eierposter, tilstand, salg, salgsdel, etter_svar, .. } = self;
        let med_megler = g.megler.is_some();
        let mut kontoer = enkelt(
            "kontoer",
            tr!("Andre bankkontoer"),
            if med_megler {
                tr!("Har selskapet andre kontoer enn bankkontoen bankeksporten er fra, og kontoen hos megleren fila derfra gjelder? Tenk også på sparekonto, valutakonto, kontoer i andre banker og kontoer hos andre meglere.")
            } else {
                tr!("Har selskapet andre bankkontoer enn den bankeksporten er fra? Tenk også på sparekonto, valutakonto, kontoer i andre banker og en konto hos Nordnet eller en annen megler.")
            },
            if med_megler {
                vec![tr!("Regnskapet skal ha med alle kontoene selskapet har. Ekorn fører én bankkonto og én konto hos megler. Årsoppgavene fra banken og megleren viser alle kontoene selskapet har der.")]
            } else {
                vec![tr!("Regnskapet skal ha med alle kontoene selskapet har. Ekorn fører én bankkonto, og én konto hos en megler når fila med bevegelsene der er lagt ved. Årsoppgaven fra banken viser alle kontoene selskapet har der.")]
            },
            Vec::new(),
        );
        if med_megler {
            // Med fila fra megleren gjelder spørsmålet de to kontoene: et svar gitt før den kom, står ikke.
            kontoer.gjelder = "megler".into();
            kontoer.valg.push(valg("nei", &tr!("Nei, bare disse to kontoene"), &tr!("Regnskapet fører disse to kontoene, og begge kontrolleres mot årsoppgavene.")));
        } else {
            kontoer.valg.push(valg("nei", &tr!("Nei, bare denne kontoen"), &tr!("Regnskapet fører denne kontoen, og saldoen kontrolleres mot banken.")));
            kontoer.valg.push(utenfor("megler", &tr!("Ja, en konto hos en megler med aksjer i norske børsnoterte selskaper"), &tr!("Ekorn fører kontoen når fila med bevegelsene hos megleren er lagt ved (ekorn foer <år> --megler <fil>). Uten den stopper året, og en regnskapsfører må føre det.")));
        }
        kontoer.valg.push(utenfor("ja", &tr!("Ja, selskapet har flere kontoer"), &tr!("En konto til, også en som står med 0, er utenfor det Ekorn fører i dag. Året stopper, og en regnskapsfører må føre det.")));

        // Det som ikke står i bankfila, og som ville gitt feil tall uten at Ekorn kunne se det.
        let mut utbytte_ubetalt = valg("utbytte_ubetalt", &tr!("Ikke noe av dette, men dere vedtok i {aar} et utbytte som ikke var betalt ut 31.12", aar), &tr!("Står som avsatt utbytte per 31.12 og reduserer egenkapitalen i {aar}. Det går i aksjonærregisteroppgaven for {aar}, fordi det ble vedtatt da. Styrets forslag hører ikke hjemme her: forslaget for {fjoraar} er alt med, betalt eller ikke, og forslaget for {aar} spør Ekorn om til slutt.", aar, fjoraar));
        utbytte_ubetalt.felt.push(belopsfelt("belop", &tr!("Beløpet som ikke var betalt 31.12")));
        utbytte_ubetalt.felt.extend(vedtaksfelt(fjoraar));
        utbytte_ubetalt.felt.push(Felt { id: "betalingsdag".into(), ledetekst: tr!("Dagen utbyttet skal betales, ifølge protokollen"), slag: Feltslag::Dato, valgfritt: false });
        // Utbytte en eierpost har vedtatt i året og ikke betalt per 31.12. Det er inntekt i
        // vedtaksåret (skatteloven § 14-2 første ledd) og en fordring til pengene kommer.
        let mut til_gode: Vec<TilGode> = Vec::new();
        let utdelere: Vec<(usize, &crate::spor::Eierpost)> = g.selskap.eid_i(aar).collect();
        let til_gode_fra_foer = tilstand.bal.fordring;
        let til_gode_felt = |valgfritt: bool| -> Vec<Felt> {
            utdelere
                .iter()
                .map(|(i, p)| {
                    let ledetekst = if valgfritt {
                        tr!("Har også {selskap} vedtatt et utbytte i {aar} som ikke var kommet inn 31.12? Beløpet (la stå tomt hvis ikke)", selskap = p.selskap, aar)
                    } else {
                        tr!("{selskap}: vedtatt i {aar} og ikke kommet inn 31.12 (0 hvis ingen)", selskap = p.selskap, aar)
                    };
                    Felt { valgfritt, ..belopsfelt(&format!("post{i}"), &ledetekst) }
                })
                .collect()
        };
        utbytte_ubetalt.felt.extend(til_gode_felt(true));
        let mut utbytte_til_gode = valg(
            "utbytte_til_gode",
            &tr!("Ikke noe av dette, men et selskap dere eier aksjer i, vedtok i {aar} et utbytte som ikke var kommet inn på kontoen 31.12", aar),
            &tr!("Føres som inntekt i {aar} og som «kortsiktige fordringer» per 31.12: utbytte er inntekt det året generalforsamlingen i selskapet vedtok det (skatteloven § 14-2). Når pengene kommer, er det ikke en ny inntekt. Protokollen fra den generalforsamlingen er bilaget. Har dere også selv vedtatt et utbytte som ikke var betalt ut 31.12, velg det svaret og oppgi utbyttet til gode der.", aar),
        );
        utbytte_til_gode.felt = til_gode_felt(false);
        // Aksjer som er solgt i året uten at noe av salgssummen var betalt 31.12. Salget står ikke
        // i banken, og føres her: kostprisen ut, gevinst eller tap, og en fordring på kjøperen.
        let mut salg_ubetalt = valg(
            "salg_ubetalt",
            &tr!("Ikke noe av dette, men selskapet solgte aksjer i {aar} uten at noe av salgssummen var kommet inn på kontoen 31.12", aar),
            &tr!("Salget føres i {aar}, det året aksjene gikk over til kjøperen: kostprisen går ut av balansen, forskjellen mot salgssummen er gevinst eller tap, og det kjøperen skylder, står som «kortsiktige fordringer». Når pengene kommer, er det ikke en ny inntekt. Salgsavtalen er bilaget. Er en del av salgssummen betalt i {aar}, er dette ikke svaret: oppgi resten på linjen i bankeksporten der oppgjøret kom.", aar),
        );
        salg_ubetalt.felt = vec![
            Felt { id: "solgt".into(), ledetekst: tr!("Hvilket selskap var aksjene i?"), slag: Feltslag::Valg(utdelere.iter().map(|(i, p)| (i.to_string(), p.selskap.clone())).collect()), valgfritt: false },
            belopsfelt("kostpris", &tr!("Kostprisen for aksjene som ble solgt (hele posten, eller den solgte delen)")),
            belopsfelt("salgssum", &tr!("Salgssummen ifølge avtalen")),
        ];
        salg_ubetalt.felt.extend(til_gode_felt(true));
        let mut svarvalg = vec![valg("nei", &tr!("Nei, ingenting av dette"), &tr!("Da føres året slik bankfila og svarene dine viser.")), utbytte_ubetalt];
        if !utdelere.is_empty() {
            svarvalg.push(utbytte_til_gode);
            svarvalg.push(salg_ubetalt);
        }
        svarvalg.push(utenfor("ja", &tr!("Ja, minst én av dem"), &tr!("Det er utenfor det Ekorn fører i dag. Året stopper, og en regnskapsfører må føre det.")));
        let utenfor_ekorn = Spoersmaal {
            lov: vec!["sktl 2-38".into(), "sktl 6-24".into(), "sktl 14-2".into(), "rskl 5-3".into(), "asl 7-6".into()],
            ..enkelt(
                "utenfor_ekorn",
                tr!("Det Ekorn ikke fører"),
                tr!("Gjelder noe av dette for {aar}? Les hele lista før du svarer. Ekorn kan ikke se noe av det i bankfila, og tallene blir feil hvis det er med uten at du sier fra.", aar),
                vec![
                    tr!("– Selskapet eier, eller har i løpet av året eid, aksjer i et utenlandsk selskap. Reglene for skatt på utbytte og gevinst er andre enn for norske aksjer (skatteloven § 2-38)."),
                    tr!("– Selskapet har betalt megler, advokat eller annen rådgiver for å kjøpe eller selge aksjer. De kostnadene gir ikke fradrag (skatteloven § 6-24)."),
                    tr!("– Et selskap dere eier aksjer i, er gått konkurs eller blir avviklet. Aksjer som har falt i verdi uten det, spør Ekorn om etterpå."),
                    tr!("– Dere vedtok i {aar} to eller flere utbytter som ikke var betalt 31.12, eller et ekstraordinært utbytte på grunnlag av en mellombalanse (aksjeloven § 8-2 a).", aar),
                    tr!("– Aksjer er solgt til en pris som avhenger av noe som skjer senere, eller mot noe annet enn penger. Et salg der salgssummen ikke var betalt 31.12, har sitt eget svar under."),
                    tr!("– Selskapet har fått konsernbidrag, eller fått tilbake innbetalt kapital fra et selskap det eier aksjer i."),
                    tr!("– Etter stiftelsen har noen kjøpt, solgt, arvet eller fått aksjer i selskapet i {aar}, eller antallet aksjer eller aksjekapitalen er endret på en annen måte enn ved en kapitalforhøyelse som står i selskap.yaml.", aar),
                    tr!("– Selskapet har revisor, eller har ikke besluttet å unnlate revisjon (aksjeloven § 7-6). Ekorn sender årsregnskapet som ikke revidert. Enhetsregisteret viser om selskapet har revisor."),
                ]
                .into_iter()
                // Utbytte til gode på aksjer hos megleren fører ikke Ekorn: der stopper året.
                .chain(med_megler.then(|| tr!("– Et selskap dere har aksjer i hos megleren, vedtok i {aar} et utbytte som ikke var kommet inn på kontoen hos megleren 31.12.", aar)))
                .chain((til_gode_fra_foer > 0).then(|| tr!("Selskapet har {fordring} i utbytte til gode fra tidligere år som ikke er betalt inn. Det står fortsatt i balansen, og skal ikke oppgis en gang til.", fordring = kr(til_gode_fra_foer))))
                // Et utbytte eller et salg som er gjort opp mot lånet fra et annet selskap, står ikke i banken.
                .chain((vv.selskapslaansteg && !utdelere.is_empty()).then(|| {
                    tr!("Har {laangiver} vedtatt et utbytte til selskapet, eller kjøpt aksjer av selskapet, og er det gjort opp mot lånet i stedet for å bli betalt (motregning)? Det fører Ekorn: velg svaret for utbytte eller salg som ikke var kommet inn på kontoen 31.12, så spør Ekorn om motregningen etterpå.", laangiver = laangivere(&g.selskap).unwrap_or_else(|| tr!("långiveren")))
                }))
                .collect(),
                svarvalg,
            )
        };
        let mut ikke_forfalt = 0;
        for s in [kontoer, utenfor_ekorn] {
            let Some(svar) = gyldig(g, &s, None, merknader) else { spoer!(s) };
            if let Some(v) = s.valg.iter().find(|v| v.id == svar.valg && v.utenfor) {
                vv.trenger_megler = svar.valg == "megler" && !med_megler;
                let (hva, videre) = if vv.trenger_megler {
                    (tr!("Du svarte «{svar}». {forklaring}", svar = v.tekst, forklaring = v.forklaring), uten_meglerfil(aar))
                } else {
                    let hva = tr!("Du svarte «{svar}». {forklaring} Ekorn kan derfor ikke føre {aar} for deg.", svar = v.tekst, forklaring = v.forklaring, aar);
                    let videre = tr!("Dette skjer nå:\n- Svarene dine er lagret, og ingenting er gått tapt.\n- Er svaret riktig, må en regnskapsfører føre {aar}. Gi dem det Ekorn har kommet fram til så langt: ekorn gjennomgang {aar}.\n- Var svaret feil, ta det tilbake og svar på nytt.", aar);
                    (hva, videre)
                };
                vv.utenfor = Some(format!("{hva}\n\n{videre}"));
                vv.utenfor_svar = Some(s.id.clone());
                return Err(Stans::Utenfor);
            }
            let mut utfall = svartekst(&s, &svar);
            if svar.valg == "utbytte_ubetalt" {
                let (vedtak, senere) = match ubetalt_vedtak(&svar, aar, tilstand, forslag_fjor, tilstand.bal.aksjekapital - aapning.aksjekapital) {
                    Ok(v) => v,
                    Err(feil) => spoer!(Spoersmaal { feil: Some(feil), ..s }),
                };
                let (dato, belop) = (dato_no(&vedtak.dato), vedtak.belop);
                if let Some((neste, _)) = tilstand.utfoer(&Hendelse::UtbytteVedtattUbetalt { belop }) {
                    *tilstand = neste;
                }
                ikke_forfalt += if senere { belop } else { 0 };
                utfall = tr!("Utbytte på {belop}, vedtatt {dato} og ikke betalt 31.12.", belop = kr(belop), dato);
                etter_svar.push(format!("Utbytte på {}, vedtatt {dato}: ført som «Utbytte vedtatt i året, ikke betalt» etter svar i veiviseren.", kr(belop)));
                vv.bilag.push(Bilagskrav {
                    id: s.id.clone(),
                    gjelder: format!("Utbytte vedtatt {dato}, ikke betalt per 31.12.{aar} ({})", kr(belop)),
                    dokument: tr!("Protokoll fra generalforsamlingen som vedtok utbyttet ({dato})", dato),
                    hvorfor: tr!("Utbytte vedtas av generalforsamlingen, og vedtaket skal stå i en signert protokoll (aksjeloven § 5-16 og § 8-2). Den er bilaget for gjelden til eierne."),
                    paakrevd: true,
                });
                vv.vedtak.push(vedtak);
            }
            // Aksjer solgt uten at noe er betalt. Banklinjene er ført, så en innbetaling i året kan
            // ikke gjelde et salg som først føres her.
            if s.id == "utenfor_ekorn" && svar.valg == "salg_ubetalt" {
                let Some((_, post)) = svar.felt.get("solgt").and_then(|i| i.parse::<usize>().ok()).and_then(|i| utdelere.iter().find(|(nr, _)| *nr == i)) else {
                    spoer!(Spoersmaal { feil: Some(tr!("Velg selskapet aksjene var i.")), ..s })
                };
                let kategori = match post.kategori() {
                    Ok(k) => k,
                    Err(feil) => spoer!(Spoersmaal { feil: Some(feil), ..s }),
                };
                let Some(kost) = svar.belop("kostpris").filter(|k| *k > 0) else {
                    spoer!(Spoersmaal { feil: Some(tr!("Oppgi kostprisen for aksjene som ble solgt, som et beløp over 0. Den står i kjøpsavtalen eller i selskap.yaml.")), ..s })
                };
                let Some(belop) = svar.belop("salgssum").filter(|b| *b > 0) else {
                    spoer!(Spoersmaal { feil: Some(tr!("Oppgi salgssummen ifølge avtalen, som et beløp over 0.")), ..s })
                };
                let rad = format!("Solgt og ikke betalt 31.12: {} ({}, kostpris {})", post.selskap, sprak::med(Sprak::Nb, || eierpostslag(kategori)), t(kost).replace(' ', ""));
                // Er aksjene skrevet ned, går nedskrivningen på dem ut først, som ved et salg i banken.
                let frigjort = match nedskrivning_ut_ved_salg(g, &tilstand.bal, salg, &(rad.clone(), kategori, kost), ned_eierposter) {
                    Ok(frigjort) => frigjort,
                    Err(feil) => spoer!(Spoersmaal { feil: Some(feil), ..s }),
                };
                let foer_salget = frigjort.and_then(|(_, ut)| tilstand.utfoer(&Hendelse::ReverseringEierpost { belop: ut, kategori })).map(|(neste, _)| neste);
                match foer_salget.as_ref().unwrap_or(tilstand).utfoer(&Hendelse::SalgPaaKreditt { belop, kost, kategori }) {
                    Some((neste, _)) => *tilstand = neste,
                    None => spoer!(Spoersmaal { feil: Some(tr!("Kostprisen {kost} er større enn det som står på linjen ({linja}). Sjekk kostprisen i kjøpsavtalen.", kost = kr(kost), linja = kr(tilstand.bal.eierposter(kategori)))), ..s }),
                }
                if let (Some((i, ut)), true) = (frigjort, foer_salget.is_some()) {
                    etter_svar.push(ned_eierposter.gaatt_ut(i, ut, &post.selskap));
                }
                salg.push((rad.clone(), kategori, kost));
                salgsdel.ubetalt = Some((rad, belop));
                etter_svar.push(format!("Salg av aksjene i {}, salgssum {}: ført i {aar} med «Kortsiktige fordringer» etter svar i veiviseren.", post.selskap, kr(belop)));
                vv.bilag.push(Bilagskrav {
                    id: "salg-ubetalt-avtale".into(),
                    gjelder: format!("Salg av aksjene i {}, ikke betalt 31.12.{aar} ({})", post.selskap, kr(belop)),
                    dokument: tr!("Salgsavtale eller sluttseddel for aksjene"),
                    hvorfor: tr!("Salget står ikke i banken. Avtalen viser at aksjene ble solgt i {aar}, salgssummen og når den skal betales (bokføringsloven §§ 10 og 11).", aar),
                    paakrevd: true,
                });
                utfall = tr!("Aksjene i {selskap} er solgt for {belop}, som ikke var betalt 31.12: salget er ført i {aar}.", selskap = post.selskap, belop = kr(belop), aar);
            }
            // Utbytte selskapet har til gode. Banklinjene er ført, så en innbetaling i året kan
            // ikke gjelde et utbytte som først står til gode 31.12.
            if s.id == "utenfor_ekorn" && matches!(svar.valg.as_str(), "utbytte_til_gode" | "utbytte_ubetalt" | "salg_ubetalt") {
                let paakrevd = svar.valg == "utbytte_til_gode";
                let mut etter = tilstand.clone();
                for (i, p) in &utdelere {
                    let felt = format!("post{i}");
                    if !paakrevd && svar.felt.get(&felt).is_none_or(|f| f.trim().is_empty()) {
                        continue;
                    }
                    let Some(belop) = svar.belop(&felt).filter(|b| *b >= 0) else {
                        spoer!(Spoersmaal { feil: Some(tr!("Skriv utbyttet fra {selskap} som et beløp i kroner, 0 hvis det ikke er noe.", selskap = p.selskap)), ..s })
                    };
                    if belop == 0 {
                        continue;
                    }
                    let Some(andel) = p.eierandel else {
                        spoer!(Spoersmaal { feil: Some(tr!("Eierposten «{selskap}» mangler eierandel_prosent i selskap.yaml. Legg den inn, og kjør veiviseren igjen.", selskap = p.selskap)), ..s })
                    };
                    // Fullt fritak krever konsern 31.12. Er et datterselskap solgt i året, er det
                    // ikke gitt, og spørsmålet om eierandelen 31.12 stilles bare for mottatt utbytte.
                    if andel > KONSERNGRENSE && solgt_datter {
                        spoer!(Spoersmaal { feil: Some(tr!("Aksjer i et datterselskap er solgt i {aar}, og {selskap} har vedtatt et utbytte som ikke er betalt. Om det utbyttet er helt fritatt for skatt, avhenger av eierandelen 31.12. Det avgjør ikke Ekorn for et utbytte som ikke er betalt: avklar med regnskapsfører.", aar, selskap = p.selskap)), ..s })
                    }
                    match etter.utfoer(&Hendelse::UtbytteTilGode { belop, andel }) {
                        Some((neste, _)) => etter = neste,
                        None => spoer!(Spoersmaal { feil: Some(tr!("Ekorn kan ikke føre dette valget slik regnskapet står nå. Velg et annet svar. Er svaret riktig, avklar med regnskapsfører.")), ..s }),
                    }
                    til_gode.push(TilGode { selskap: p.selskap.clone(), andel, belop });
                }
                if paakrevd && til_gode.is_empty() {
                    spoer!(Spoersmaal { feil: Some(tr!("Oppgi et beløp over 0 for minst ett selskap, eller velg et annet svar.")), ..s })
                }
                *tilstand = etter;
                for (nr, t) in til_gode.iter().enumerate() {
                    etter_svar.push(format!("Utbytte til gode fra {}, {}: ført som inntekt og «Kortsiktige fordringer» etter svar i veiviseren.", t.selskap, kr(t.belop)));
                    vv.bilag.push(Bilagskrav {
                        id: format!("utbytte-til-gode-{}", nr + 1),
                        gjelder: format!("Utbytte til gode fra {} 31.12.{aar} ({})", t.selskap, kr(t.belop)),
                        dokument: tr!("Protokollen fra generalforsamlingen i {selskap} som vedtok utbyttet", selskap = t.selskap),
                        hvorfor: tr!("Utbyttet står ikke i banken. Protokollen viser at det ble vedtatt i {aar}, og beløpet (bokføringsloven §§ 10 og 11).", aar),
                        paakrevd: true,
                    });
                }
                if !til_gode.is_empty() {
                    let om = tr!("Utbytte til gode per 31.12: {sum}, inntekt i {aar}.", sum = kr(til_gode.iter().map(|t| t.belop).sum()), aar);
                    utfall = if paakrevd { om } else { format!("{utfall} {om}") };
                }
            }
            vv.besvart(&s, &svar, utfall, ditt_svar());
        }
        self.til_gode = til_gode;
        self.til_gode_fra_foer = til_gode_fra_foer;
        self.ikke_forfalt = ikke_forfalt;
        Ok(())
    }
}
