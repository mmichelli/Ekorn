//! Inngangen til året: fjorårets regnskap, åpningsbalansen og det som må oppgis uten et fjorår.

use super::*;

impl<'a> Loep<'a> {
    /// Åpningsbalansen, det selskapet har hos megleren og stegene året får.
    pub(super) fn ny(g: &'a Grunnlag) -> Result<Loep<'a>, String> {
        let aar = g.aar;
        let fjoraar = aar - 1;
        let kapitalendring = g.selskap.kapitalendring_i(aar)?.cloned();
        let assistent = g.svar.0.iter().filter(|s| s.assistent).map(|s| s.id.clone()).collect();
        let mut vv = Veiviser { aar, steg_i_alt: g.bank.len() + ARSSLUTT_STEG, banklinjer: g.bank.len(), assistent, ..Veiviser::default() };
        let fjor = g.fjor_md.as_deref().map(spor::les_regnskap).transpose().map_err(|e| format!("{fjoraar}/regnskap.md: {e}"))?;
        if let Some(f) = fjor.as_ref().filter(|f| f.aar != fjoraar) {
            return Err(tr!("{fjoraar}/regnskap.md gjelder {gjelder}, ikke {fjoraar}. Legg riktig års regnskap i mappa {fjoraar}.", fjoraar, gjelder = f.aar));
        }
        let mut fjortall: BTreeMap<&str, i64> = fjor.as_ref().map(|f| spor::rapportert(f).into_iter().collect()).unwrap_or_default();
        // Et fjorår ført før linjen for tilknyttet selskap fantes, har slike eierposter under
        // andre aksjer. Kostprisen flyttes til linjen sin, også i sammenligningstallene
        // (rskl. § 6-6 første ledd).
        let mut omarbeidet = 0;
        if fjor.is_some() && !fjortall.contains_key("investeringer_i_tilknyttet_selskap") {
            let andre = fjortall.get("andre_aksjer").copied().unwrap_or(0);
            let mut tilknyttet = 0;
            for (_, p) in g.selskap.eid_i(aar).filter(|(_, p)| p.kjopt_aar != Some(aar)) {
                match p.kategori() {
                    Ok(Kategori::Tilknyttet) => tilknyttet += p.kostpris,
                    Ok(_) => {}
                    Err(feil) if andre > 0 => return Err(feil),
                    Err(_) => {}
                }
            }
            if tilknyttet > andre {
                return Err(tr!("Eierpostene i selskap.yaml som er tilknyttet selskap (20 % eller mer), har kostpris {tilknyttet}, men andre aksjer i {fjoraar}/regnskap.md er {andre}. Ekorn kan ikke avgjøre hva som skal flyttes til linjen «Investeringer i tilknyttet selskap». Sjekk eierpostene og kostprisene i selskap.yaml, og avklar med regnskapsfører.", tilknyttet = kr(tilknyttet), andre = kr(andre), fjoraar));
            }
            if tilknyttet > 0 {
                fjortall.insert("investeringer_i_tilknyttet_selskap", tilknyttet);
                fjortall.insert("andre_aksjer", andre - tilknyttet);
                omarbeidet = tilknyttet;
            }
        }

        // Åpningsbalansen: fjorårets utgående balanse, ellers selskap.yaml.
        let mut aapning = match &fjor {
            Some(fjoraaret) => {
                let f = |k: &str| fjortall.get(k).copied().unwrap_or(0);
                // Utbytte til gode og salgssum til gode står på samme linje i balansen. Delingen
                // står under «Fordringer» i fjorårets regnskap.
                let salgssum = crate::regnskap::tall(&fjoraaret.fordringer, 1, "salgssum til gode 31.12").unwrap_or(0);
                if salgssum < 0 || salgssum > f("kortsiktige_fordringer") {
                    return Err(tr!("«Salgssum til gode 31.12» i {fjoraar}/regnskap.md er {salgssum}, men «Kortsiktige fordringer» der er {linje}. Rett {fjoraar}/regnskap.md før året føres.", fjoraar, salgssum = kr(salgssum), linje = kr(f("kortsiktige_fordringer"))));
                }
                // Linjene for aksjer viser kostprisen minus nedskrivningen. Nedskrivningen står
                // under «Nedskrivning av aksjer» i fjorårets regnskap, og kostprisen er summen.
                let mut ned = crate::modell::Aapning::default();
                for rad in spor::nedskrivningsrader(fjoraaret).map_err(|e| format!("{fjoraar}/regnskap.md: {e}"))? {
                    *ned.nedskrevet(rad.kategori) += rad.ut;
                }
                crate::modell::Aapning { ned_datter: ned.ned_datter, ned_tilknyttet: ned.ned_tilknyttet, ned_andre: ned.ned_andre, bank: f("bankinnskudd"), fordring: f("kortsiktige_fordringer") - salgssum, salgssum, datter: f("aksjer_i_datterselskap") + ned.ned_datter, tilknyttet: f("investeringer_i_tilknyttet_selskap") + ned.ned_tilknyttet, andre: f("andre_aksjer") + ned.ned_andre, utlaan_datter: f("laan_til_foretak_i_samme_konsern"), utlaan_tilknyttet: f("laan_til_tilknyttet_selskap"), utlaan_andre: f("andre_langsiktige_fordringer"), skattefordel: f("utsatt_skattefordel"), aksjekapital: f("aksjekapital"), overkurs: f("overkursfond"), annen_ek: f("annen_egenkapital"), laan: f("laan_fra_aksjonaer"), andre_laan: f("andre_langsiktige_laan"), banklaan: f("gjeld_til_kredittinstitusjoner"), paalopt: f("paaloepte_renter"), lev: f("leverandoergjeld"), skatt: f("betalbar_skatt"), avsatt: f("avsatt_utbytte"), fremfoert: f("underskudd_til_fremfoering_neste_aar"), ..Default::default() }
            }
            None => {
                for p in &g.selskap.eierposter {
                    p.kategori()?;
                }
                g.selskap.uten_kapitalendring_foer(aar)?;
                g.selskap.aapning_for(aar)
            }
        };
        // Det aksjene i hvert selskap var skrevet ned med 01.01, etter nummeret i eierposter.
        let mut ned_eierposter = Nedskrevet::default();
        if fjor.is_none() {
            // Det første året: nedskrivningen står på eierposten i selskap.yaml.
            for (i, p) in g.selskap.eid_i(aar).filter(|(_, p)| p.kjopt_aar.is_none() && p.nedskrevet != 0) {
                if g.selskap.eid_i(aar).filter(|(_, andre)| norm(&andre.selskap) == norm(&p.selskap)).count() > 1 {
                    return Err(tr!("Aksjene i {selskap} står som flere eierposter i selskap.yaml. Da kan ikke Ekorn følge nedskrivningen fra år til år, og fører den ikke. En regnskapsfører må føre {aar}.", selskap = p.selskap, aar));
                }
                ned_eierposter.foer.insert(i, p.nedskrevet);
            }
        }
        if let Some(f) = &fjor {
            for rad in spor::nedskrivningsrader(f).map_err(|e| format!("{fjoraar}/regnskap.md: {e}"))?.into_iter().filter(|rad| rad.ut != 0) {
                let treff: Vec<usize> = g.selskap.eid_i(aar).filter(|(_, p)| p.kjopt_aar != Some(aar) && norm(&p.selskap) == norm(&rad.selskap)).map(|(i, _)| i).collect();
                let [i] = treff[..] else {
                    return Err(tr!("Aksjene i {selskap} er skrevet ned med {ned} i {fjoraar}/regnskap.md, men Ekorn finner ikke akkurat én eierpost med det navnet i selskap.yaml. Sjekk navnet på eierposten der.", selskap = rad.selskap, ned = kr(rad.ut), fjoraar));
                };
                let post = &g.selskap.eierposter[i];
                if post.kategori()? != rad.kategori {
                    return Err(tr!("Aksjene i {selskap} er skrevet ned i {fjoraar}/regnskap.md, og sto da på en annen linje i balansen enn den eierandelen i selskap.yaml gir nå. Aksjer som bytter linje mens de er skrevet ned, fører ikke Ekorn. Avklar med regnskapsfører.", selskap = rad.selskap, fjoraar));
                }
                let ned = ned_eierposter.foer.entry(i).or_default();
                *ned += rad.ut;
                if *ned > post.kostpris {
                    return Err(tr!("Aksjene i {selskap} er skrevet ned med {ned} i {fjoraar}/regnskap.md, men kostprisen i selskap.yaml er {kost}. Rett kostprisen i selskap.yaml, eller {fjoraar}/regnskap.md, før året føres.", selskap = rad.selskap, ned = kr(*ned), kost = kr(post.kostpris), fjoraar));
                }
            }
        }
        // Det selskapet har hos megleren ved inngangen til året: fjorårets beholdning, ellers selskap.yaml.
        let kilde = if fjor.is_some() { format!("{fjoraar}/regnskap.md") } else { "selskap.yaml".to_string() };
        let (partier, nedskrevet) = match &fjor {
            Some(f) => spor::beholdning(f).map_err(|e| format!("{kilde}: {e}"))?,
            None => (g.selskap.boers.clone(), g.selskap.boers_nedskrevet.clone()),
        };
        let mut portefolje = Portefolje::ny(partier, nedskrevet).map_err(|e| format!("{kilde}: {e}"))?;
        if fjor.is_some() {
            aapning.megler = fjortall.get("innskudd_hos_megler").copied().unwrap_or(0);
            (aapning.marked, aapning.marked_ned) = (portefolje.kost(), portefolje.nedskrevet());
            let bokfoert = fjortall.get("markedsbaserte_aksjer").copied().unwrap_or(0);
            if aapning.marked - aapning.marked_ned != bokfoert {
                return Err(tr!("«Markedsbaserte aksjer» i {fjoraar}/regnskap.md er {bokfoert}, men «Partier 31.12» og «Beholdning 31.12» der gir {beholdning}. Rett {fjoraar}/regnskap.md før året føres.", fjoraar, bokfoert = kr(bokfoert), beholdning = kr(aapning.marked - aapning.marked_ned)));
            }
        }
        let (eiendeler, ek_gjeld) = (aapning.eiendeler(), aapning.egenkapital_og_gjeld());
        let avvik = ek_gjeld - eiendeler;
        if eiendeler != ek_gjeld {
            let (eiendeler, ek_gjeld) = (kr(eiendeler), kr(ek_gjeld));
            return Err(if fjor.is_some() {
                tr!("Åpningsbalansen går ikke opp: eiendeler er {eiendeler}, egenkapital og gjeld er {ek_gjeld}. Rett {fjoraar}/regnskap.md før året føres. Er fjoråret låst, er fila endret etter låsingen: ekorn kontroller viser hva, og fila skal da legges tilbake slik den var.", eiendeler, ek_gjeld, fjoraar)
            } else {
                let grunn = tr!("Åpningsbalansen går ikke opp: eiendeler er {eiendeler}, egenkapital og gjeld er {ek_gjeld}. Fyll inn åpningsbalansen («Fyll inn åpningsbalansen» på oversikten, eller aapningsbalanse og eierposter i selskap.yaml) før året føres.", eiendeler, ek_gjeld);
                let hint = g.selskap.ukjente_felt().unwrap_or_else(|| aapning_hint(&g.selskap, &aapning, avvik, fjoraar));
                format!("{grunn} {hint}")
            });
        }

        // Kontoen hos megleren. Sto det noe der 01.01, kan ikke året føres uten fila derfra.
        if g.megler.is_none() && (aapning.megler != 0 || aapning.marked != 0) {
            return Err(tr!(
                "Selskapet hadde {belop} hos megler 01.01.{aar}, i innskudd og børsnoterte aksjer. Legg ved fila med bevegelsene hos megleren i {aar}: ekorn foer {aar} --megler <fil>. Skjedde det ingenting der i året, skal fila bare ha overskriften.",
                belop = kr(aapning.megler + aapning.marked - aapning.marked_ned),
                aar
            ));
        }
        // Linjene fra megleren fører Ekorn selv. Alt kontrolleres før det første spørsmålet: en feil
        // i fila rettes der, og skal ikke dukke opp midt i året.
        let meglerlinjer: &[Meglerlinje] = g.megler.as_deref().unwrap_or(&[]);
        let par = crate::megler::par_overfoeringer(&g.bank, meglerlinjer)?;
        let mut meglerhendelser = Vec::new();
        let mut hos_megler = aapning.megler;
        for m in meglerlinjer {
            meglerhendelser.push(portefolje.foer(m)?);
            if !m.inn_hos_megler() && m.belop > hos_megler {
                return Err(tr!(
                    "Fila fra megleren, {dato}: «{linje}» er på {belop}, men det står bare {saldo} på kontoen hos megleren. Mangler et innskudd eller et salg i fila, legg det inn. Står linjene på samme dag i feil rekkefølge, rett rekkefølgen. Et lån hos megleren er utenfor det Ekorn fører.",
                    dato = dato_no(&m.dato),
                    linje = m.beskrivelse(),
                    belop = kr(m.belop),
                    saldo = kr(hos_megler)
                ));
            }
            hos_megler += if m.inn_hos_megler() { m.belop } else { -m.belop };
        }
        // En overføring er steget til banklinja. De andre linjene fra megleren er egne steg.
        vv.meglerlinjer = par.iter().filter(|p| p.is_none()).count();
        if g.megler.is_some() {
            vv.meglersteg = 1 + usize::from(!portefolje.verdipapirer().is_empty()) + usize::from(!portefolje.eid().is_empty());
        }
        vv.steg_i_alt += vv.meglerlinjer + vv.meglersteg;

        // Et lån fra eier ved årets start gir et spørsmål til slutt om vilkårene.
        if aapning.laan > 0 {
            vv.laansteg = true;
            vv.steg_i_alt += 1;
        }
        // Et lån fra et annet selskap gir et spørsmål til slutt om rentene og saldoen.
        if aapning.andre_laan > 0 || !g.selskap.laangivere.is_empty() {
            vv.selskapslaansteg = true;
            vv.steg_i_alt += 1;
        }
        // Et lån i banken gir et spørsmål til slutt om tallene i årsoppgaven fra banken.
        if aapning.banklaan > 0 || aapning.paalopt > 0 {
            vv.banklaansteg = true;
            vv.steg_i_alt += 1;
        }
        // Utsatt skattefordel i balansen gir et spørsmål til slutt om den skal stå der.
        if aapning.skattefordel > 0 {
            vv.skattefordelsteg = true;
            vv.steg_i_alt += 1;
        }
        // Aksjer i andre selskaper gir et spørsmål til slutt om verdien av dem. Selges alle i året,
        // faller steget bort.
        if g.selskap.eierposter_31_12(aar, &[]).iter().any(|(_, rest)| *rest > 0) {
            vv.verdifallsteg = true;
            vv.steg_i_alt += 1;
        }
        // Et lån selskapet har gitt et annet selskap, gir et spørsmål til slutt om rentene og saldoen.
        let laantakere = laantakere(&g.selskap, aar, &aapning)?;
        if UTLAANSKATEGORIER.iter().any(|k| aapning.utlaan(*k) > 0) {
            vv.utlaansteg = true;
            vv.steg_i_alt += 1;
        }

        // Et svar brukes bare når det er gitt på nøyaktig dette spørsmålet og valget fortsatt finnes.
        let mut merknader = Merknader::default();
        if omarbeidet > 0 {
            merknader.legg(|| tr!("Eierposter med eierandel 20 % eller mer står nå på linjen «Investeringer i tilknyttet selskap» (regnskapsloven § 1-4), ikke under andre aksjer. Kostprisen {belop} er flyttet i åpningsbalansen og i sammenligningstallene for {fjoraar} (regnskapsloven § 6-6 første ledd). Summen av eiendelene er den samme.", belop = kr(omarbeidet), fjoraar));
        }
        // Långiverne: er alle i samme konsern som selskapet, er rentene rentekostnad til foretak i
        // samme konsern (regnskapsloven § 6-1), og gjelden er gjeld til konsernselskap.
        let laangiverforhold = g.selskap.laangiverforhold(aar)?;
        let konsernlaan = !laangiverforhold.is_empty() && laangiverforhold.iter().all(|l| l.slag.i_konsern());
        if !konsernlaan {
            let i_konsern = laangiverforhold.iter().filter(|l| l.slag.i_konsern()).map(|l| l.navn.as_str()).collect::<Vec<_>>().join(", ");
            if !i_konsern.is_empty() {
                merknader.legg(|| tr!("{laangiver} er i samme konsern som selskapet, men ikke alle långiverne er det. Ekorn fører lånene fra flere selskaper samlet, og kan ikke skille gjelden og rentene til {laangiver} fra resten. Alt er derfor ført som gjeld og rentekostnader til andre. Renter til et selskap i samme konsern skal stå på linjen «Rentekostnad til foretak i samme konsern» (regnskapsloven § 6-1), og notene skal si hvor mye av gjelden som gjelder slike selskaper (§ 7-36 femte ledd). Avklar det med regnskapsføreren.", laangiver = i_konsern.clone()));
            }
        }
        for l in laangiverforhold.iter().filter(|l| l.solgt_i_aaret) {
            merknader.legg(|| tr!("Aksjene i {laangiver} er solgt i {aar}, og selskapet har lånt penger av {laangiver}. Fram til salget var {laangiver} et datterselskap. Er det renter på lånet i {aar}, skulle rentene fram til salget stått på linjen «Rentekostnad til foretak i samme konsern» (regnskapsloven § 6-1). Ekorn fører alle rentene i {aar} som andre rentekostnader. Avklar det med regnskapsføreren.", laangiver = l.navn.clone(), aar));
        }
        Ok(Loep {
            tilstand: Tilstand::ny(&aapning),
            g,
            aar,
            fjoraar,
            vv,
            merknader,
            fjor,
            fjortall,
            fjor_resultat: Default::default(),
            aapning,
            kapitalendring,
            ned_eierposter,
            portefolje,
            meglerlinjer,
            par,
            meglerhendelser,
            laantakere,
            konsernlaan,
            forslag_fjor: 0,
            logg: Default::default(),
            salg: Default::default(),
            salgsdel: Default::default(),
            solgt_datter: false,
            etter_svar: Default::default(),
            utlaan_gitt: [0; 3],
            utlaansrenter: [0; 3],
            utlaan_lagt_til: [0; 3],
            til_gode: Default::default(),
            til_gode_fra_foer: 0,
            ubetalt_utbytte: 0,
            ikke_forfalt: 0,
            nedskrivninger: Default::default(),
            markedsverdier: Default::default(),
            fond: Default::default(),
            reversert_31_12: 0,
            nedskrevet_31_12: 0,
            laan_kortsiktig: false,
            selskapslaan_kortsiktig: false,
            laansdel: Default::default(),
            banklaansdel: Default::default(),
            renteoversikt: Default::default(),
            ubetalte: Default::default(),
            sum_ubetalt: 0,
            avsetning: 0,
        })
    }

    /// Uten fjorårets regnskap må to ting oppgis: fremførbart underskudd og fjorårets tall.
    pub(super) fn fjoraaret(&mut self) -> Result<(), Stans> {
        let (g, aar, fjoraar, konsernlaan) = (self.g, self.aar, self.fjoraar, self.konsernlaan);
        let Loep { vv, merknader, fjor, aapning, .. } = self;
        let mut fjor_resultat: BTreeMap<&str, i64> = BTreeMap::new();
        let eldre_selskap = g.selskap.stiftelsesaar.is_none_or(|s| s < aar);
        if fjor.is_none() && eldre_selskap {
            vv.steg_i_alt += 2;
            let mut oppgi = valg("oppgi", &tr!("Ja, selskapet har underskudd til fremføring"), &tr!("Underskuddet trekkes fra når selskapet får skattepliktig inntekt, så det betaler mindre skatt."));
            oppgi.felt.push(belopsfelt("belop", &tr!("Fremførbart underskudd 01.01, fra fjorårets skattemelding")));
            let s = enkelt(
                "fremfoert",
                tr!("Underskudd fra tidligere år"),
                tr!("Hadde selskapet underskudd til fremføring ved inngangen til {aar}?", aar),
                vec![tr!("Tallet står i fjorårets skattemelding. Et feil tall gir feil skatt. Fra neste år finner Ekorn det selv.")],
                vec![valg("ingen", &tr!("Nei, ikke noe underskudd til fremføring"), &tr!("Fremførbart underskudd 01.01 settes til 0.")), oppgi],
            );
            let Some(svar) = gyldig(g, &s, None, merknader) else { spoer!(s) };
            aapning.fremfoert = if svar.valg == "oppgi" {
                match svar.belop("belop").filter(|b| *b >= 0) {
                    Some(b) => b,
                    None => spoer!(Spoersmaal { feil: Some(tr!("Skriv underskuddet som et beløp i kroner, 0 eller mer, for eksempel 12500.")), ..s }),
                }
            } else {
                0
            };
            // Utsatt skattefordel i åpningsbalansen skal komme av dette underskuddet.
            if let Some(feil) = spor::skattefordel_uten_underskudd(aapning) {
                spoer!(Spoersmaal { feil: Some(feil), ..s })
            }
            vv.besvart(&s, &svar, tr!("Fremførbart underskudd 01.01: {belop}", belop = kr(aapning.fremfoert)), ditt_svar());

            // Underskuddet trekkes fra før skatten regnes ut: har selskapet betalbar skatt, er det brukt opp.
            if aapning.skatt > 0 && aapning.fremfoert > 0 {
                vv.steg_i_alt += 1;
                let (skatt, underskudd) = (kr(aapning.skatt), kr(aapning.fremfoert));
                let s = Spoersmaal {
                    gjelder: format!("Betalbar skatt {skatt} og underskudd {underskudd}"),
                    lov: vec!["sktl 14-6".into()],
                    ..enkelt(
                        "skatt_og_underskudd",
                        tr!("Både skatt og underskudd"),
                        tr!("Åpningsbalansen har {skatt} i betalbar skatt, og du svarte at selskapet hadde {underskudd} i underskudd til fremføring. Viser skattemeldingen for {fjoraar} begge deler?", skatt, underskudd = underskudd.clone(), fjoraar),
                        vec![tr!("Et underskudd trekkes fra før skatten regnes ut. Et selskap som skylder skatt for {fjoraar}, har derfor normalt ikke noe underskudd igjen. Er det skatten som er feil, retter du betalbar_skatt i åpningsbalansen.", fjoraar)],
                        vec![
                            valg("ikke_underskudd", &tr!("Nei, selskapet hadde ikke noe underskudd igjen"), &tr!("Fremførbart underskudd 01.01 settes til 0.")),
                            valg("stemmer", &tr!("Ja, skattemeldingen viser både skatten og underskuddet"), &tr!("Begge tallene brukes. Et underskudd som ikke finnes, gir for lite skatt.")),
                        ],
                    )
                };
                let Some(svar) = gyldig(g, &s, None, merknader) else { spoer!(s) };
                if svar.valg == "ikke_underskudd" {
                    aapning.fremfoert = 0;
                }
                vv.besvart(&s, &svar, tr!("Fremførbart underskudd 01.01: {belop}", belop = kr(aapning.fremfoert)), ditt_svar());
            }

            let mut tall = valg("tall", &tr!("Selskapet hadde inntekter eller kostnader i fjor"), &tr!("Tallene står i fjorårets innsendte årsregnskap, som også finnes i Regnskapsregisteret."));
            let fjorlinjene = fjorlinjer(g.megler.is_some(), konsernlaan && aapning.andre_laan > 0);
            tall.felt = fjorlinjene.iter().map(|(id, navn)| Felt { id: id.to_string(), ledetekst: sprak::tr(navn), slag: Feltslag::Belop, valgfritt: true }).collect();
            let s = enkelt(
                "fjor",
                tr!("Fjorårets resultat"),
                tr!("Årsregnskapet viser tallene for {fjoraar} ved siden av årets. Hva sto i resultatregnskapet for {fjoraar}?", fjoraar),
                vec![
                    tr!("Tallene står i resultatregnskapet i årsregnskapet for {fjoraar}, slik det ble sendt inn. Har du det ikke, finnes det i Regnskapsregisteret hos Brønnøysundregistrene.", fjoraar),
                    tr!("Balansen per 31.12 i fjor er hentet fra selskap.yaml. Resultatregnskapet finnes ikke i noen fil, så det må oppgis her. Et tomt felt er 0."),
                    tr!("Ble selskapet stiftet i {aar}, har det ikke noe fjorår: skriv stiftelsesaar: {aar} i selskap.yaml, så stilles ikke dette spørsmålet.", aar),
                ],
                vec![valg("ingen", &tr!("Selskapet hadde verken inntekter eller kostnader i {fjoraar}", fjoraar), &tr!("Alle linjene settes til 0.")), tall],
            );
            let Some(svar) = gyldig(g, &s, None, merknader) else { spoer!(s) };
            if svar.valg == "tall" {
                for &(id, navn) in &fjorlinjene {
                    let celle = svar.felt.get(id).map(|c| c.trim()).unwrap_or("");
                    match if celle.is_empty() { Some(0) } else { til_ore(celle).filter(|b| *b >= 0) } {
                        Some(b) => fjor_resultat.insert(id, b),
                        None => spoer!(Spoersmaal { feil: Some(tr!("«{navn}»: «{celle}» er ikke et gyldig beløp. Skriv det i kroner, 0 eller mer, for eksempel 12500.", navn = sprak::tr(navn), celle)), ..s }),
                    };
                }
            }
            // Skatten selskapet skylder for i fjor, sto som skattekostnad i fjorårets resultat.
            if aapning.skatt > 0 && aapning.skattefordel == 0 && fjor_resultat.get("skattekostnad").is_none_or(|b| *b == 0) {
                spoer!(Spoersmaal { feil: Some(tr!("Åpningsbalansen har {skatt} i betalbar skatt, men det står ingen «Skattekostnad» for {fjoraar}. Skatten selskapet skylder for {fjoraar}, er også en kostnad i resultatregnskapet for {fjoraar}. Skriv skattekostnaden derfra, eller rett betalbar_skatt i åpningsbalansen.", skatt = kr(aapning.skatt), fjoraar)), ..s })
            }
            // Et underskudd i fjor og «ingen» fremførbart underskudd kan stemme, men spørres om.
            let r = |k: &str| fjor_resultat.get(k).copied().unwrap_or(0);
            let fjor_aarsresultat = r("utbytte_fra_datterselskap") + r("utbytte_fra_andre_aksjer") + r("gevinst_ved_realisasjon_av_aksjer") + r("andre_finansinntekter") - r("andre_driftskostnader") - r("rentekostnader") - r(spor::KONSERNRENTE) - r("tap_ved_realisasjon_av_aksjer") + r("reversering_av_nedskrivning") - r("nedskrivning_av_finansielle_eiendeler") - r("skattekostnad");
            if fjor_aarsresultat < 0 && aapning.fremfoert == 0 {
                vv.steg_i_alt += 1;
                let mut endre = valg("oppgi", &tr!("Nei, selskapet har underskudd til fremføring"), &tr!("Underskuddet du oppgir her, brukes i stedet for svaret om at det ikke var noe."));
                endre.felt.push(belopsfelt("belop", &tr!("Fremførbart underskudd 01.01, fra fjorårets skattemelding")));
                let s = Spoersmaal {
                    lov: vec!["sktl 14-6".into()],
                    ..enkelt(
                        "fremfoert_kontroll",
                        tr!("Underskudd i fjor"),
                        tr!("Resultatet for {fjoraar} var {resultat}, og du svarte at selskapet ikke har underskudd til fremføring. Stemmer det?", fjoraar, resultat = kr(fjor_aarsresultat)),
                        vec![tr!("Et underskudd i årsregnskapet gir ofte et underskudd til fremføring i skattemeldingen, men ikke alltid: utbytte og gevinst på aksjer regnes ulikt i regnskapet og i skatten. Fjorårets skattemelding viser tallet.")],
                        vec![valg("stemmer", &tr!("Ja, skattemeldingen for {fjoraar} viser ikke underskudd til fremføring", fjoraar), &tr!("Fremførbart underskudd 01.01 er 0.")), endre],
                    )
                };
                let Some(svar) = gyldig(g, &s, None, merknader) else { spoer!(s) };
                if svar.valg == "oppgi" {
                    match svar.belop("belop").filter(|b| *b > 0) {
                        Some(b) => aapning.fremfoert = b,
                        None => spoer!(Spoersmaal { feil: Some(tr!("Skriv underskuddet som et beløp i kroner over 0, for eksempel 1250.")), ..s }),
                    }
                }
                vv.besvart(&s, &svar, tr!("Fremførbart underskudd 01.01: {belop}", belop = kr(aapning.fremfoert)), ditt_svar());
            }
            // Tallene er skrevet inn for hånd, og skal kunne kontrolleres mot det som ble sendt inn.
            let gjelder_fjor = format!("Åpningsbalansen 01.01.{aar} og resultatet for {fjoraar}");
            vv.bilag.push(Bilagskrav { id: "fjor-aarsregnskap".into(), gjelder: gjelder_fjor, dokument: tr!("Årsregnskapet for {fjoraar}, slik det ble sendt inn", fjoraar), hvorfor: tr!("Åpningsbalansen og fjorårstallene er ikke hentet fra et regnskap Ekorn har ført. Årsregnskapet som ble sendt inn, dokumenterer dem (bokføringsloven §§ 10 og 11)."), paakrevd: true });
            vv.bilag.push(Bilagskrav { id: "fjor-skattemelding".into(), gjelder: format!("Fremførbart underskudd 01.01.{aar} ({})", kr(aapning.fremfoert)), dokument: tr!("Skattemeldingen for {fjoraar}, slik den ble levert", fjoraar), hvorfor: tr!("Fremførbart underskudd står ikke i årsregnskapet, bare i skattemeldingen. Den dokumenterer tallet du har skrevet inn (bokføringsloven § 10)."), paakrevd: true });
            let utfall = if svar.valg == "tall" { fjorlinjene.iter().filter(|(id, _)| fjor_resultat.get(id).copied().unwrap_or(0) != 0).map(|(id, navn)| format!("{} {}", sprak::tr(navn), kr(fjor_resultat[id]))).collect::<Vec<_>>().join(", ") } else { svartekst(&s, &svar) };
            vv.besvart(&s, &svar, utfall, ditt_svar());
        }
        self.fjor_resultat = fjor_resultat;
        Ok(())
    }
}
