//! Opplysningene om rentene i konsernet.

use super::*;

impl Loep<'_> {
    /// Rentene i konsernet. Et selskap i konsern skal gi opplysninger om rentene i den norske
    /// delen av konsernet i skattemeldingen, også når de er små (skatteloven § 6-41). Ett
    /// selskap gir oversikten for alle, og de andre viser til det. Selskapets egne renter er
    /// ferdig ført her: ingen av stegene under fører renter.
    pub(super) fn renter_i_konsernet(&mut self) -> Result<(), Stans> {
        let (g, aar) = (self.g, self.aar);
        let Loep { vv, merknader, tilstand, .. } = self;
        let mut renteoversikt: Option<Renteoversikt> = None;
        // Et datterselskap eid ved inngangen til året, eller et morselskap, avgjør saken. Har eieren
        // bare oppgitt at et selskap er i samme konsern, vet Ekorn ikke fra når, og spør.
        let sikkert_med = g.selskap.konsern_ved_inngangen(aar)?;
        let sikkert = !sikkert_med.is_empty();
        let i_konsern_med = if sikkert { sikkert_med } else { g.selskap.oppgitt_konsern(aar)? };
        if !i_konsern_med.is_empty() {
            use crate::modell::hele_kroner;
            vv.rentebegrensningssteg = true;
            vv.steg_i_alt += 1;
            let navn = g.selskap.navn.clone();
            let andre = g.selskap.norsk_konsern(aar)?;
            let liste = |navn: Vec<&str>| navn.join(", ");
            // Samme avrunding som skattemeldingen: hver linje i hele kroner. Renter på
            // tilbakebetalt skatt er ikke med (`skl_finansinntekt`).
            let egen = tilstand.fradrag_rente() + hele_kroner(tilstand.res.rente_til_konsern) - tilstand.skl_finansinntekt() - hele_kroner(tilstand.res.rente_konsern);
            let mut hjelp = vec![
                tr!("Et selskap er i konsern etter denne regelen når det ved utgangen av året før var med i et konsernregnskap, eller kunne ha vært det. Det gjelder også små konsern som ikke lager konsernregnskap: et holdingselskap med et datterselskap er nok (skatteloven § 6-41 femte ledd)."),
                tr!("Netto rentekostnader er rentekostnadene minus renteinntektene. Er de 25 millioner kroner eller lavere til sammen i den norske delen av konsernet, kuttes ikke fradraget, og det er nok med en oversikt over tallet for hvert selskap. Ett selskap gir den, og de andre viser til det i sine skattemeldinger."),
                if andre.is_empty() {
                    tr!("Ekorn kjenner ingen andre norske selskaper i konsernet per 31.12.{aar}. Har konsernet flere, skriv dem under konsern i selskap.yaml.", aar)
                } else {
                    tr!("Ekorn kjenner disse andre norske selskapene i konsernet per 31.12.{aar}: {selskaper}. Har konsernet flere, skriv dem under konsern i selskap.yaml.", aar, selskaper = liste(andre.iter().map(|k| k.navn.as_str()).collect()))
                },
            ];
            if let Some(mor) = g.selskap.morselskap_ved(&format!("{aar}-12-31")) {
                hjelp.push(tr!("Skattemeldingen oppgir {mor} som det øverste morselskapet. Er det et selskap lenger opp, skriv det under konsernspiss i selskap.yaml.", mor = mor.navn));
            }
            let mut annet = valg(
                "annet",
                &tr!("Et annet selskap i konsernet gir oversikten, og {navn} er med i den", navn = navn.clone()),
                &tr!("Skattemeldingen viser til det selskapet. Du står inne for at oversikten er riktig, og at netto rentekostnader i den norske delen av konsernet er 25 millioner kroner eller lavere til sammen."),
            );
            annet.felt = vec![
                Felt { id: "navn".into(), ledetekst: tr!("Navnet på selskapet som gir oversikten"), slag: Feltslag::Tekst, valgfritt: false },
                Felt { id: "org_nummer".into(), ledetekst: tr!("Organisasjonsnummeret til det selskapet"), slag: Feltslag::Tekst, valgfritt: false },
            ];
            let mut selv = valg(
                "selv",
                &tr!("{navn} gir oversikten", navn = navn.clone()),
                &tr!("Skattemeldingen får netto rentekostnader for hvert norske selskap i konsernet. Tallet for {navn} regner Ekorn ut: {egen}.", navn = navn.clone(), egen = kr(egen)),
            );
            selv.felt = andre
                .iter()
                .enumerate()
                .map(|(i, k)| Felt { valgfritt: true, ..belopsfelt(&format!("rente{}", i + 1), &tr!("Netto rentekostnader i {selskap} i {aar}, med minus foran når renteinntektene er størst (tomt er 0)", selskap = k.navn.clone(), aar)) })
                .collect();
            let uten_nummer: Vec<&str> = andre.iter().filter(|k| !crate::kjerne::orgnr_ok(&k.org_nummer)).map(|k| k.navn.as_str()).collect();
            if !uten_nummer.is_empty() {
                selv.sperret = Some(tr!(
                    "{selskap} mangler et gyldig organisasjonsnummer. Skriv org_nummer for selskapet i selskap.yaml. Er selskapet utenlandsk, skriv utenlandsk: true på eierposten: da hører det ikke til den norske delen av konsernet.",
                    selskap = liste(uten_nummer)
                ));
            }
            let over = utenfor(
                "over",
                &tr!("Netto rentekostnader i den norske delen av konsernet er over 25 millioner kroner til sammen"),
                &tr!("Da kan rentefradraget avskjæres, og skattemeldingen må ha hele beregningen av rentebegrensningen (skatteloven § 6-41). Den lager ikke Ekorn."),
            );
            let med = liste(i_konsern_med.iter().map(String::as_str).collect());
            let (tekst, alle_valg) = if sikkert {
                let tekst = tr!(
                    "{navn} var i konsern med {med} ved inngangen til {aar}. Da skal skattemeldingen ha opplysninger om rentene i den norske delen av konsernet, også når rentene er små. Ett av selskapene gir oversikten for alle. Hvem gir den for {aar}?",
                    navn = navn.clone(),
                    med,
                    aar
                );
                (tekst, vec![annet, selv, over])
            } else {
                let tekst = tr!(
                    "Etter selskap.yaml er {navn} i konsern med {med}. Var {navn} i konsern alt ved utgangen av {fjor}, skal skattemeldingen for {aar} ha opplysninger om rentene i den norske delen av konsernet, også når rentene er små. Ett av selskapene gir oversikten for alle. Hvem gir den for {aar}?",
                    navn = navn.clone(),
                    med,
                    fjor = aar - 1,
                    aar
                );
                let ikke = valg(
                    "ikke",
                    &tr!("{navn} var ikke i konsern ved utgangen av {fjor}", navn = navn.clone(), fjor = aar - 1),
                    &tr!("Da regnes selskapet ikke som selskap i konsern i {aar}, og skattemeldingen skal ikke ha oversikten.", aar),
                );
                (tekst, vec![annet, selv, ikke, over])
            };
            let s = Spoersmaal {
                lov: vec!["sktl 6-41".into()],
                // Endres konsernet, gjelder ikke tallene i et gammelt svar lenger.
                gjelder: liste(andre.iter().map(|k| k.navn.as_str()).collect()),
                ..enkelt("rentebegrensning", tr!("Rentene i konsernet"), tekst, hjelp, alle_valg)
            };
            let Some(svar) = gyldig(g, &s, None, merknader) else { spoer!(s) };
            if let Some(v) = s.valg.iter().find(|v| v.id == svar.valg && v.utenfor) {
                let hva = tr!("Du svarte «{svar}». {forklaring} Ekorn kan derfor ikke føre {aar} for deg.", svar = v.tekst, forklaring = v.forklaring, aar);
                let videre = tr!("Dette skjer nå:\n- Svarene dine er lagret, og ingenting er gått tapt.\n- Er svaret riktig, må en regnskapsfører føre {aar}. Gi dem det Ekorn har kommet fram til så langt: ekorn gjennomgang {aar}.\n- Var svaret feil, ta det tilbake og svar på nytt.", aar);
                vv.utenfor = Some(format!("{hva}\n\n{videre}"));
                vv.utenfor_svar = Some(s.id.clone());
                return Err(Stans::Utenfor);
            }
            let utfall = if svar.valg == "ikke" {
                tr!("{navn} var ikke i konsern ved utgangen av {fjor}. Skattemeldingen får ikke oversikten over rentene i konsernet.", navn = navn.clone(), fjor = aar - 1)
            } else if svar.valg == "annet" {
                let annet_navn = svar.felt.get("navn").map(|n| n.trim().to_string()).unwrap_or_default();
                let org: String = svar.felt.get("org_nummer").map(|o| o.split_whitespace().collect()).unwrap_or_default();
                if annet_navn.is_empty() {
                    spoer!(Spoersmaal { feil: Some(tr!("Navnet på selskapet som gir oversikten, mangler.")), ..s })
                }
                if org == g.selskap.org_nummer {
                    spoer!(Spoersmaal { feil: Some(tr!("{org} er organisasjonsnummeret til {navn} selv. Gir {navn} oversikten, velg det svaret. Ellers skriv et annet selskap i konsernet.", org = org.clone(), navn = navn.clone())), ..s })
                }
                if !crate::kjerne::orgnr_ok(&org) {
                    spoer!(Spoersmaal { feil: Some(tr!("«{org}» er ikke et gyldig organisasjonsnummer. Det har ni sifre, og det siste er et kontrollsiffer.", org = org.clone())), ..s })
                }
                let utfall = tr!("{selskap} (org.nr. {org}) gir oversikten over rentene i konsernet.", selskap = annet_navn.clone(), org = org.clone());
                renteoversikt = Some(Renteoversikt::Annet(Konsernselskap { navn: annet_navn, org_nummer: org }));
                utfall
            } else {
                let mut rader = vec![(Konsernselskap { navn: navn.clone(), org_nummer: g.selskap.org_nummer.clone() }, egen)];
                for (i, k) in andre.iter().enumerate() {
                    let felt = format!("rente{}", i + 1);
                    let netto = match svar.felt.get(&felt).filter(|t| !t.trim().is_empty()) {
                        None => 0,
                        Some(_) => match svar.belop(&felt) {
                            Some(b) => hele_kroner(b),
                            None => spoer!(Spoersmaal { feil: Some(tr!("Skriv netto rentekostnader i {selskap} som et beløp i kroner, for eksempel 12500, eller -12500 når renteinntektene er størst.", selskap = k.navn.clone())), ..s }),
                        },
                    };
                    rader.push((k.clone(), netto));
                }
                let sum: i64 = rader.iter().map(|(_, netto)| netto).sum();
                if sum > 25_000_000 * crate::modell::KRONE {
                    spoer!(Spoersmaal { feil: Some(tr!("Netto rentekostnader i den norske delen av konsernet blir {sum}, som er over 25 millioner kroner. Da er det ikke nok med en oversikt. Stemmer tallene, velg det siste svaret.", sum = kr(sum))), ..s })
                }
                renteoversikt = Some(Renteoversikt::Selv(rader));
                tr!("{navn} gir oversikten. Netto rentekostnader i den norske delen av konsernet: {sum}.", navn = navn.clone(), sum = kr(sum))
            };
            vv.besvart(&s, &svar, utfall, ditt_svar());
        }
        self.renteoversikt = renteoversikt;
        Ok(())
    }
}
