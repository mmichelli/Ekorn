//! Linjene fra banken og megleren, ført én om gangen i datorekkefølge.

use super::*;

impl Loep<'_> {
    /// Linjene fra banken og megleren, i datorekkefølge, og det som skal stemme når alle er ført.
    pub(super) fn banklinjene(&mut self) -> Result<(), Stans> {
        let (g, aar, fjoraar, meglerlinjer, konsernlaan) = (self.g, self.aar, self.fjoraar, self.meglerlinjer, self.konsernlaan);
        let Loep { vv, merknader, fjor, aapning, kapitalendring, ned_eierposter, par, meglerhendelser, laantakere, tilstand, .. } = self;
        // Banklinjene, i datorekkefølge.
        let forslag_fjor = fjor.as_ref().and_then(|f| crate::regnskap::tall(&f.utbytte, 1, "avsatt for året")).unwrap_or(0);
        let ubetalt_fjor = fjor.as_ref().and_then(crate::spor::vedtatt_ubetalt).unwrap_or(0);
        let regler = Regler { selskap: &g.selskap, forslag_fjor, avsatte: [aapning.avsatt, forslag_fjor, ubetalt_fjor], megler: g.megler.is_some(), laantakere, konsernlaan };
        // Det selskapet har lånt ut, og rentene som er betalt til kontoen, per forhold til låntakeren.
        let (mut utlaan_gitt, mut utlaansrenter) = ([0i64; 3], [0i64; 3]);
        *tilstand = Tilstand::ny(aapning);
        let mut bank: Vec<(&Banklinje, String)> = g.bank.iter().zip(linje_ider(&g.bank)).collect();
        bank.sort_by(|a, b| a.0.dato.cmp(&b.0.dato));
        let mut logg: Vec<(String, String, i64, String)> = Vec::new();
        let mut salg: Vec<Salgslinje> = Vec::new();
        // Det som er ført som aksjeinnskudd ved kapitalforhøyelsen i året.
        let mut aksjeinnskudd = 0i64;
        let mut salgsdel = Salgsdel::default();
        // Er aksjer i et datterselskap solgt i året, spørres det til slutt om eierandelen 31.12 i
        // hvert selskap som ga skattefritt utbytte. Svaret brukes når utbyttet føres.
        // Bare svar på linjer som fortsatt står i banken teller.
        let i_banken = |s: &Svar| bank.iter().any(|(l, id)| *id == s.id || (gammel_id(l) == s.id && samme_linje(l, &s.gjelder)));
        // Et salg der ingenting er betalt, står ikke i banken: svaret ved årets slutt navngir eierposten.
        let solgt_ubetalt = |s: &Svar| s.id == "utenfor_ekorn" && s.valg == "salg_ubetalt" && s.felt.get("solgt").and_then(|i| i.parse::<usize>().ok()).and_then(|i| g.selskap.eierposter.get(i)).is_some_and(|p| p.er_datter() == Ok(true));
        let solgt_datter = g.svar.0.iter().any(|s| s.valg == "salg" && s.felt.get("slag").is_some_and(|k| k == "datter") && i_banken(s)) || g.svar.for_id("utenfor_ekorn").last().is_some_and(|s| solgt_ubetalt(s)) || g.selskap.eierposter.iter().any(|p| p.solgt_aar == Some(aar) && p.er_datter() == Ok(true));
        let ikke_konsern_31_12 = |i: usize| g.svar.for_id(&konsern_id(i)).last().is_some_and(|s| s.valg == "nei" && g.selskap.eierposter.get(i).is_some_and(|p| p.selskap == s.gjelder));
        let mut konsernutbytte: BTreeSet<usize> = BTreeSet::new();
        // Linjene som er ført etter svar, slik de står under «Merknader» i regnskap.md.
        let mut etter_svar: Vec<String> = Vec::new();
        // Det som er svart at er innskuddet fra stiftelsen. Det står alt i åpningsbalansen.
        let mut fra_stiftelsen = 0;
        // Et svar på en linje som ikke lenger står i eksporten, brukes ikke, men sies fra om.
        let ider: Vec<&String> = bank.iter().map(|(_, id)| id).collect();
        for svar in g.svar.0.iter().filter(|s| s.id.starts_with("linje-") && !ider.contains(&&s.id)) {
            let gammel = g.bank.iter().any(|l| gammel_id(l) == svar.id && samme_linje(l, &svar.gjelder));
            if !gammel {
                // Et svar med id-en «linje-N» er fra før, med beløpet i øre. Ellers står det i kroner.
                let i_oere = svar.id["linje-".len()..].parse::<usize>().is_ok();
                let hva = svar.gjelder.splitn(3, ' ').collect::<Vec<_>>();
                let belop = |b: &str| if i_oere { b.parse::<i64>().ok() } else { crate::regnskap::til_ore(b) };
                let linja = match hva.as_slice() {
                    [dato, b, tekst] => format!("{} «{tekst}» ({})", dato_no(dato), belop(b).map(kr).unwrap_or_default()),
                    _ => svar.gjelder.clone(),
                };
                merknader.legg(|| tr!("Et svar i svar.yaml gjelder en linje som ikke lenger står i bankeksporten: {linja}. Svaret er ikke brukt. Er linja endret, svar på den nye.", linja = linja.clone()));
            }
        }
        // Linjene fra banken og fra megleren i datorekkefølge, banken først innen dagen. En
        // overføring føres én gang, på dagen den står hos megleren.
        let overfoert = |l: &Banklinje| par.iter().flatten().any(|i| std::ptr::eq(l, &g.bank[*i]));
        let mut rekke: Vec<(&str, Steg)> = bank.iter().filter(|(l, _)| !overfoert(l)).map(|(l, id)| (l.dato.as_str(), Steg::Bank(l, id))).collect();
        rekke.extend(meglerlinjer.iter().enumerate().map(|(n, m)| (m.dato.as_str(), Steg::Megler(n))));
        rekke.sort_by(|a, b| a.0.cmp(b.0)); // stabil: beholder rekkefølgen innen dagen
        for (_, steg) in rekke {
            let (l, id) = match steg {
                Steg::Bank(l, id) => (l, id),
                Steg::Megler(n) => {
                    let (m, h) = (&meglerlinjer[n], &meglerhendelser[n]);
                    let Some((neste, _)) = tilstand.utfoer(h) else {
                        return Err(tr!("Intern feil: linje {nr} i fila fra megleren kan ikke føres ({hendelse}). Ingenting er skrevet.", nr = m.nr, hendelse = h.navn()).into());
                    };
                    *tilstand = neste;
                    let banklinje = par[n].map(|i| &g.bank[i]);
                    let beskrivelse = banklinje.map_or_else(|| m.beskrivelse(), |l| l.beskrivelse.clone());
                    let belop = m.fortegn() * m.belop;
                    logg.push((m.dato.clone(), beskrivelse.clone(), belop, sprak::med(Sprak::Nb, || betegnelse(h))));
                    let grunn = match banklinje {
                        Some(l) => tr!("Samme beløp står i banken {dato} og i fila fra megleren: pengene er flyttet mellom selskapets egne kontoer.", dato = dato_no(&l.dato)),
                        None => tr!("Linje {nr} i fila fra megleren.", nr = m.nr),
                    };
                    let tittel = format!("{} {} ({})", dato_no(&m.dato), beskrivelse, kr(belop));
                    vv.ferdige.push(Ferdig { flagg: None, forklaring: None, id: format!("megler-{}", m.nr), tittel, utfall: betegnelse(h), grunn, automatisk: true, linje: banklinje.cloned(), valgt: None, spoersmaal: None });
                    continue;
                }
            };
            let Vurdering { auto, tyder, mer, spoersmaal: s } = regler.vurder(l, id, tilstand);
            let svar = gyldig(g, &s, Some(l), merknader);
            let flagg = svar.as_ref().and_then(|svar| match (&tyder, &auto) {
                (Some((id, hva)), _) if *id != svar.valg => Some(tr!("Teksten i banken tyder på {hva}, men eieren svarte «{svar}».", hva, svar = svartekst(&s, svar))),
                (_, Some((id, _))) if *id != svar.valg => Some(tr!("Ekorns regel ville ført linja som «{regel}», men eieren svarte «{svar}».", regel = s.valg.iter().find(|v| v.id == *id).map(|v| v.tekst.as_str()).unwrap_or(id), svar = svartekst(&s, svar))),
                _ => None,
            });
            let flagg = flagg.or_else(|| {
                (svar.as_ref().is_some_and(|s| s.valg == "nedbetaling") && l.beskrivelse.to_lowercase().contains("utbytte")).then(|| {
                    tr!(
                        "Teksten i banken sier utbytte, men du svarte nedbetaling av lån, og det er ført slik. Var det utbytte, må generalforsamlingen ha vedtatt det. Ta da tilbake svaret og svar på nytt (ekorn foer {aar} --angre {id}). I vinduet er det «Ta tilbake svaret» ved svaret, under «Det som er gjort så langt».",
                        aar,
                        id = s.id
                    )
                })
            });
            let til_eier = svar.as_ref().is_some_and(|s| s.valg == "kostnad") && s.valg.iter().any(|v| v.id == "loenn");
            let flagg = flagg.or_else(|| til_eier.then(|| tr!("Pengene gikk til eieren, og er ført som en kostnad for selskapet: et utlegg. Kvitteringen for det eieren betalte er bilaget. Finnes den ikke, er det ikke en kostnad.")));
            let flagg = flagg.or_else(|| (svar.as_ref().is_some_and(|s| s.valg == "kostnad") && har(&l.beskrivelse.to_lowercase(), &ORD_OFFENTLIG)).then(offentlig_flagg));
            let (valgt, grunn, automatisk) = match (&svar, auto) {
                (Some(svar), _) => (svar.valg.clone(), ditt_svar(), false),
                (None, Some((id, grunn))) => (id, grunn, true),
                (None, None) => spoer!(s),
            };
            if let Some(v) = s.valg.iter().find(|v| v.id == valgt && v.utenfor) {
                vv.trenger_megler = valgt == "megler" && !regler.megler;
                let (hva, videre) = if vv.trenger_megler {
                    (tr!("{dato} «{tekst}» ({belop}) er besvart med «{svar}». {forklaring}", dato = dato_no(&l.dato), tekst = l.beskrivelse, belop = kr(l.belop), svar = v.tekst, forklaring = v.forklaring), uten_meglerfil(aar))
                } else {
                    let hva = tr!("{dato} «{tekst}» ({belop}) er besvart med «{svar}». {forklaring} Ekorn kan derfor ikke føre {aar} for deg.", dato = dato_no(&l.dato), tekst = l.beskrivelse, belop = kr(l.belop), svar = v.tekst, forklaring = v.forklaring, aar);
                    let videre = tr!("Dette skjer nå:\n- Svarene dine er lagret, og ingenting er gått tapt.\n- Er svaret riktig, må en regnskapsfører føre {aar}. Gi dem det Ekorn har kommet fram til så langt: ekorn gjennomgang {aar}.\n- Var svaret feil, ta det tilbake og svar på nytt.", aar);
                    (hva, videre)
                };
                vv.utenfor = Some(format!("{hva}\n\n{videre}"));
                vv.utenfor_svar = Some(s.id.clone());
                return Err(Stans::Utenfor);
            }
            if valgt == "stiftelse" {
                fra_stiftelsen += l.belop;
                if fra_stiftelsen > aapning.bank {
                    let feil = tr!("Åpningsbalansen har {bank} i banken fra stiftelsen, og linjene du har svart det samme på, er {sum} til sammen. Er denne linja noe annet, velg det.", bank = kr(aapning.bank), sum = kr(fra_stiftelsen));
                    spoer!(Spoersmaal { feil: Some(feil), ..s })
                }
                let tittel = format!("{} {} ({})", dato_no(&l.dato), l.beskrivelse, kr(l.belop));
                etter_svar.push(format!("{tittel}: innskuddet fra stiftelsen. Det står i åpningsbalansen, og er ikke ført en gang til."));
                vv.bilag.push(Bilagskrav {
                    id: s.id.clone(),
                    gjelder: tittel.clone(),
                    dokument: tr!("Stiftelsesdokumentet"),
                    hvorfor: tr!("Aksjekapitalen står i åpningsbalansen. Stiftelsesdokumentet viser hvor stor den er, og når den skulle betales inn (aksjeloven § 2-11). Bokførte opplysninger skal være dokumentert (bokføringsloven § 10)."),
                    paakrevd: true,
                });
                vv.ferdige.push(Ferdig { flagg, forklaring: None, id: s.id.clone(), tittel, utfall: tr!("Aksjekapitalen fra stiftelsen. Den står i åpningsbalansen, og føres ikke en gang til."), grunn, automatisk, linje: Some(l.clone()), valgt: Some(valgt), spoersmaal: Some(s) });
                continue;
            }
            // Innskudd og tilbakebetaling av kapital holdes mot det som alt er ført i året.
            let foert = match valgt.as_str() {
                "aksjeinnskudd" => regler.aksjeinnskudd(l, aksjeinnskudd).map(|h| vec![h]),
                "overkurs_tilbake" => regler.overkurs_tilbake(l, tilstand.res.tilbakebetalt).map(|h| vec![h]),
                _ => regler.hendelser(l, &valgt, svar.as_ref(), tilstand),
            };
            let hendelser = match foert {
                Ok(h) => h,
                Err(feil) => spoer!(Spoersmaal { feil: Some(feil), ..s }),
            };
            aksjeinnskudd += hendelser.iter().map(|h| if let Hendelse::Kapitalforhoyelse { belop, .. } = h { *belop } else { 0 }).sum::<i64>();
            let post = valgt.strip_prefix("utbytte:").and_then(|i| i.parse::<usize>().ok());
            let solgt_foer = post.is_some_and(|i| regler.solgt_foer(i, &l.dato));
            let solgt_ned = solgt_foer || post.is_some_and(|i| solgt_datter && ikke_konsern_31_12(i));
            let mut hendelser = hendelser;
            for h in &mut hendelser {
                if let Hendelse::UtbytteMottatt { andel, .. } = h {
                    if *andel > KONSERNGRENSE {
                        // Solgt et tidligere år: da er svaret gitt.
                        konsernutbytte.extend(post.filter(|_| !solgt_foer));
                        if solgt_ned {
                            *andel = KONSERNGRENSE;
                        }
                    }
                }
            }
            let mut ny = tilstand.clone();
            // Selges aksjer som er skrevet ned, går nedskrivningen på dem ut først, som en
            // tilbakeføring. Gevinsten eller tapet regnes så mot kostprisen.
            let mut frigjort: Option<(usize, i64)> = None;
            for h in &hendelser {
                if let Hendelse::Salg { kost, kategori, .. } | Hendelse::SalgDelvisBetalt { kost, kategori, .. } = h {
                    match nedskrivning_ut_ved_salg(g, &ny.bal, &salg, &(l.beskrivelse.clone(), *kategori, *kost), ned_eierposter) {
                        Err(feil) => spoer!(Spoersmaal { feil: Some(feil), ..s }),
                        Ok(None) => {}
                        Ok(Some((i, ut))) => {
                            if let Some((neste, _)) = ny.utfoer(&Hendelse::ReverseringEierpost { belop: ut, kategori: *kategori }) {
                                ny = neste;
                                frigjort = Some((i, ut));
                            }
                        }
                    }
                }
                match ny.utfoer(h) {
                    Some((neste, _)) => ny = neste,
                    None => {
                        let feil = match h {
                            Hendelse::Salg { kost, kategori, .. } | Hendelse::SalgDelvisBetalt { kost, kategori, .. } => tr!("Kostprisen {kost} er større enn det som står på linjen ({linja}). Sjekk kostprisen i kjøpsavtalen.", kost = kr(*kost), linja = kr(tilstand.bal.eierposter(*kategori))),
                            Hendelse::UtbetalingAvsetning { belop } => tr!("Utbyttedelen {del} er større enn utestående avsatt utbytte ({avsatt}). Oppgi et lavere beløp.", del = kr(*belop), avsatt = kr(tilstand.bal.avsatt)),
                            Hendelse::NedbetalingLaan { belop } => tr!("Nedbetalingsdelen {del} er større enn utestående lån fra aksjonær ({laan}). Oppgi et høyere beløp for utbyttet.", del = kr(*belop), laan = kr(tilstand.bal.laan)),
                            Hendelse::UtlaanNedbetalt { belop, kategori } => tr!("Nedbetalingsdelen {del} er større enn det selskapet har til gode på lånet ({laan}). Oppgi et høyere beløp for rentene.", del = kr(*belop), laan = kr(ny.bal.utlaan(*kategori))),
                            Hendelse::UtbytteVedtatt { belop } => uten_dekning(tilstand, *belop, aar, tilstand.bal.aksjekapital - aapning.aksjekapital),
                            _ => tr!("Ekorn kan ikke føre dette valget slik regnskapet står nå. Velg et annet svar. Er svaret riktig, avklar med regnskapsfører."),
                        };
                        spoer!(Spoersmaal { feil: Some(feil), ..s })
                    }
                }
            }
            // Et utbytte vedtatt i året merkes med hva slags utbytte det var, når eieren har sagt det.
            let vedtatt_belop = hendelser.iter().find_map(|h| if let Hendelse::UtbytteVedtatt { belop } = h { Some(*belop) } else { None });
            let utbytteslag = svar.as_ref().filter(|_| vedtatt_belop.is_some()).and_then(|s| s.felt.get("slag")).cloned();
            let merk = |h: &Hendelse, tekst: String| match (h, utbytteslag.as_deref()) {
                (Hendelse::UtbytteVedtatt { .. }, Some("ordinaert")) => format!("{tekst} ({})", tr!("ordinært utbytte for {fjoraar}", fjoraar)),
                (Hendelse::UtbytteMottatt { .. }, _) if solgt_ned => tekst.replacen("%)", &format!("%, {})", tr!("eide ikke mer 31.12")), 1),
                (Hendelse::UtbytteVedtatt { .. }, Some("tillegg")) => format!("{tekst} ({})", tr!("tilleggsutbytte")),
                _ => tekst,
            };
            let flagg = flagg.or_else(|| match utbytteslag.as_deref() {
                Some("ordinaert") if aapning.avsatt == 0 => Some(tr!("Du svarte at utbyttet var ordinært utbytte for {fjoraar}. Det står normalt som avsatt utbytte i balansen for {fjoraar}, men åpningsbalansen i selskap.yaml har ikke noe avsatt utbytte. Se i årsregnskapet for {fjoraar} som ble sendt inn. Står det ikke avsatt utbytte der, er alt i orden: utbyttet er ført som vedtatt i {aar}. Står det avsatt utbytte der, er åpningsbalansen feil: rett avsatt_utbytte og annen_egenkapital i selskap.yaml, og kjør veiviseren igjen.", fjoraar, aar)),
                None if valgt == "vedtatt" && svar.as_ref().is_some_and(|s| !s.felt.contains_key("slag")) => Some(tr!("Svaret ble gitt før Ekorn spurte om utbyttet var ordinært utbytte for {fjoraar} eller tilleggsutbytte. Protokollen sier derfor bare når det ble vedtatt. Svar på nytt for å få det med: ekorn foer {aar} --angre {id}.", fjoraar, aar, id = s.id)),
                _ => None,
            });
            *tilstand = ny;
            if let Some((i, ut)) = frigjort {
                etter_svar.push(ned_eierposter.gaatt_ut(i, ut, &g.selskap.eierposter[i].selskap));
            }
            let fortegn = l.belop.signum();
            for h in &hendelser {
                match h {
                    Hendelse::LaanGitt { belop, kategori } => utlaan_gitt[slagnr(*kategori)] += belop,
                    Hendelse::RenterUtlaan { belop, kategori } => utlaansrenter[slagnr(*kategori)] += belop,
                    _ => {}
                }
                // Det som går ut av betalbar skatt eller skatt til gode uten en betaling, er ikke
                // en linje i banken: det står på raden for skatten under «Skattemessig».
                if !matches!(h, Hendelse::SkattFastsattLavere { .. } | Hendelse::SkattFastsattMotTilGode { .. }) {
                    logg.push((l.dato.clone(), l.beskrivelse.clone(), fortegn * h.belop().unwrap_or(0), sprak::med(Sprak::Nb, || merk(h, betegnelse(h)))));
                }
                match h {
                    Hendelse::Kjop { belop, .. } if !g.selskap.eierposter.iter().any(|p| p.kjopt_aar == Some(aar) && p.kostpris == *belop) => merknader.legg(|| {
                        tr!(
                            "Aksjene kjøpt {dato} ({belop}) må inn i selskap.yaml under eierposter, med kjøpsåret så de ikke regnes med i åpningsbalansen:\n  - selskap: \"<navnet på selskapet>\"\n    org_nummer: \"<9 siffer>\"\n    eierandel_prosent: <andel>\n    kostpris: {kostpris}\n    kjopt_aar: {aar}",
                            dato = dato_no(&l.dato),
                            belop = kr(*belop),
                            kostpris = t(*belop).replace(' ', ""),
                            aar
                        )
                    }),
                    Hendelse::Salg { kost, kategori, .. } => salg.push((l.beskrivelse.clone(), *kategori, *kost)),
                    Hendelse::SalgDelvisBetalt { til_gode, kost, kategori, .. } => {
                        salg.push((l.beskrivelse.clone(), *kategori, *kost));
                        salgsdel.delvis += til_gode;
                    }
                    _ => {}
                }
            }
            let vedtatt = svar.as_ref().zip(vedtatt_belop).and_then(|(s, belop)| vedtak_fra(s, belop));
            let vedtaksdato = vedtatt.as_ref().map(|v| v.dato.clone());
            vv.vedtak.extend(vedtatt);
            if let Some(k) = hendelser.iter().find_map(|h| bilagskrav(&s.id, l, h, &valgt, automatisk, vedtaksdato.as_deref())) {
                // Skatteoppgjøret viser ikke forsinkelsesrentene.
                let forsinket = valgt == "skatt_hoyere" && hendelser.iter().any(|h| matches!(h, Hendelse::Debetrente { .. }));
                vv.bilag.push(if forsinket { Bilagskrav { dokument: tr!("Skatteoppgjøret og kravet fra Skatteetaten, som viser skatten og forsinkelsesrentene"), ..k } } else { k });
            }
            let utfall = |betegn: &dyn Fn(&Hendelse) -> String| {
                let fort = hendelser.iter().map(|h| merk(h, betegn(h))).collect::<Vec<_>>().join(" + ");
                match &vedtaksdato {
                    Some(d) => tr!("{utfall} (vedtak datert {dato})", utfall = fort, dato = dato_no(d)),
                    None => fort,
                }
            };
            let tittel = format!("{} {} ({})", dato_no(&l.dato), l.beskrivelse, kr(l.belop));
            if !automatisk {
                let nb = sprak::med(Sprak::Nb, || utfall(&betegnelse));
                etter_svar.push(format!("{tittel}: ført som «{nb}» etter svar i veiviseren."));
            }
            // Utbytte ført etter regel vises med selskapet det kom fra. Linjen i resultatet står i grunnen.
            let vist = match (automatisk, valgt.strip_prefix("utbytte:").and_then(|i| i.parse::<usize>().ok()).and_then(|i| g.selskap.eierposter.get(i))) {
                (true, Some(p)) => tr!("Utbytte fra {selskap} (du eier {prosent} %)", selskap = p.selskap, prosent = prosent(p.eierandel.unwrap_or(0))),
                _ => utfall(&betegnelse),
            };
            vv.ferdige.push(Ferdig { flagg, forklaring: mer, id: s.id.clone(), tittel, utfall: vist, grunn, automatisk, linje: Some(l.clone()), valgt: Some(valgt.clone()), spoersmaal: (!automatisk).then(|| s.clone()) });
        }

        salgsmerknader(g, &salg, tilstand, merknader);
        if let Some(hva) = linjeavvik(g, &salg, tilstand) {
            let videre = tr!("Dette skjer nå:\n- Svarene dine er lagret, og ingenting er gått tapt.\n- Er eierandelen i selskap.yaml feil, rett den og kjør veiviseren igjen. Valgte du feil linje for et kjøp i {aar}, ta svaret tilbake og svar på nytt.\n- Har eierposten krysset en av grensene, må en regnskapsfører føre {aar}: ekorn gjennomgang {aar} viser det Ekorn har kommet fram til så langt.", aar);
            vv.utenfor = Some(format!("{hva}\n\n{videre}"));
            return Err(Stans::Utenfor);
        }

        // Overkursen generalforsamlingen vedtok å betale tilbake i året, skal være betalt i året.
        if let Some(t) = g.selskap.tilbakebetaling_i(aar).filter(|t| t.belop != tilstand.res.tilbakebetalt) {
            vv.utenfor = Some(tr!("selskap.yaml har en tilbakebetaling av overkurs på {belop} som generalforsamlingen vedtok {vedtatt}, men utbetalingene som er ført som tilbakebetaling av overkurs i {aar}, er {sum}. Gå tilbake og svar «Tilbakebetaling av innbetalt overkurs» på utbetalingene som gjelder den. Gikk ikke alt ut av kontoen i {aar}, er resten gjeld til aksjonærene ved årsskiftet. Det er utenfor det Ekorn fører, og en regnskapsfører må føre {aar}.", belop = kr(t.belop), vedtatt = dato_no(&t.vedtatt), aar, sum = kr(tilstand.res.tilbakebetalt)));
            return Err(Stans::Utenfor);
        }

        // Kapitalforhøyelsen som er registrert i året, skal være betalt inn i året, alt sammen.
        if let Some(k) = kapitalendring.as_ref().filter(|k| k.aksjekapital + k.overkurs != aksjeinnskudd) {
            vv.utenfor = Some(tr!("selskap.yaml har en kapitalforhøyelse på {i_alt} som ble registrert i Foretaksregisteret {registrert} (aksjekapital {aksjekapital} og overkurs {overkurs}), men innbetalingene som er ført som aksjeinnskudd i {aar}, er {sum}. Gå tilbake og svar «Aksjeinnskudd ved kapitalforhøyelsen» på innbetalingene som gjelder den. Kom ikke alt inn på kontoen i {aar}, er det utenfor det Ekorn fører, og en regnskapsfører må føre {aar}.", i_alt = kr(k.aksjekapital + k.overkurs), registrert = dato_no(&k.registrert), aksjekapital = kr(k.aksjekapital), overkurs = kr(k.overkurs), sum = kr(aksjeinnskudd), aar));
            return Err(Stans::Utenfor);
        }

        // Utbytte er helt fritatt bare når selskapet eier mer enn 90 % ved utgangen av året.
        for i in konsernutbytte.into_iter().filter(|_| solgt_datter) {
            let p = &g.selskap.eierposter[i];
            vv.steg_i_alt += 1;
            let s = Spoersmaal {
                gjelder: p.selskap.clone(),
                lov: vec!["sktl 2-38".into(), "sktl 10-4".into()],
                ..enkelt(
                    &konsern_id(i),
                    tr!("Eierandelen i {selskap} 31.12", selskap = p.selskap),
                    tr!("Eide selskapet fortsatt mer enn 90 % av aksjene og stemmene i {selskap} 31.12.{aar}?", selskap = p.selskap, aar),
                    vec![tr!("Utbytte fra et datterselskap er helt skattefritt bare når selskapet eier mer enn 90 % ved utgangen av året. Ble aksjer solgt etter utbyttet, regnes 3 % av utbyttet som skattepliktig inntekt.")],
                    vec![
                        valg("ja", &tr!("Ja, mer enn 90 % også 31.12"), &tr!("Utbyttet er helt skattefritt.")),
                        valg("nei", &tr!("Nei, 90 % eller mindre, eller alt er solgt"), &tr!("3 % av utbyttet er skattepliktig inntekt.")),
                    ],
                )
            };
            let Some(svar) = gyldig(g, &s, None, merknader) else { spoer!(s) };
            vv.besvart(&s, &svar, svartekst(&s, &svar), ditt_svar());
        }

        // En konto i minus 31.12 er gjeld til banken uten nedbetalingsplan (kassekreditt eller
        // overtrekk), og det er utenfor modellen.
        if tilstand.bal.bank < 0 {
            let hva = tr!("Åpningssaldoen ({aapning}) og linjene i bankeksporten gir {saldo} på kontoen 31.12.{aar}. En konto i minus ved årets slutt er gjeld til banken (kassekreditt eller overtrekk), og det er utenfor det Ekorn fører.", aapning = kr(aapning.bank), saldo = kr(tilstand.bal.bank), aar);
            let videre = tr!("Dette skjer nå:\n- Svarene dine er lagret, og ingenting er gått tapt.\n- Var kontoen ikke i minus, mangler det en innbetaling i bankeksporten, eller åpningssaldoen i selskap.yaml er feil. Rett det og kjør veiviseren igjen.\n- Var den i minus, må en regnskapsfører føre {aar}: ekorn gjennomgang {aar} viser det Ekorn har kommet fram til så langt.", aar);
            vv.utenfor = Some(format!("{hva}\n\n{videre}"));
            return Err(Stans::Utenfor);
        }
        self.forslag_fjor = forslag_fjor;
        self.logg = logg;
        self.salg = salg;
        self.salgsdel = salgsdel;
        self.solgt_datter = solgt_datter;
        self.etter_svar = etter_svar;
        self.utlaan_gitt = utlaan_gitt;
        self.utlaansrenter = utlaansrenter;
        Ok(())
    }
}
