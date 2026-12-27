//! Skatten for fjoråret: det som kom tilbake, det som ikke er betalt, og skatteoppgjøret.

use super::*;

impl Loep<'_> {
    /// Forskuddsskatt som ikke er kommet tilbake i året.
    pub(super) fn skatt_til_gode(&mut self) -> Result<(), Stans> {
        let (g, aar, fjoraar) = (self.g, self.aar, self.fjoraar);
        let Loep { vv, merknader, tilstand, .. } = self;
        // Skatt til gode 31.12 er forskuddsskatt som ikke er kommet tilbake i året. Modellen
        // fører den bare når den er gjort opp før årsskiftet.
        if tilstand.bal.skatt_til_gode > 0 {
            // Var skatten avsatt og ikke endret i året, kan skatteoppgjøret si at ingenting kommer
            // tilbake: beløpet er under 100 kr, eller skatten ble fastsatt høyere enn avsatt.
            let mut stoppet = None;
            if tilstand.skatt_ib > 0 && tilstand.res.skatt_fastsatt == 0 {
                vv.skattesteg = true;
                vv.steg_i_alt += 1;
                let (avsatt, til_gode) = (tilstand.skatt_ib, tilstand.bal.skatt_til_gode);
                let under_100 = |belop: i64| belop < 100 * crate::modell::KRONE;
                let mut alle = vec![valg("kommet", &tr!("Pengene kom tilbake i {aar}", aar), &tr!("Da mangler innbetalingen i fila fra banken, og den rettes der. Ekorn sier hva du gjør."))];
                if under_100(til_gode) {
                    alle.push(valg("under_100", &tr!("Ingenting kommer tilbake: beløpet var under 100 kr"), &tr!("Beløpet ({til_gode}) er skattekostnad i år, og endrer ikke skattepliktig inntekt. Skatteoppgjøret er bilaget.", til_gode = kr(til_gode))));
                }
                let mut hoyere = valg(
                    "hoyere",
                    &tr!("Ingenting kommer tilbake: skatten ble fastsatt høyere enn avsatt"),
                    &tr!("Skatten var avsatt med {avsatt}. Det selskapet hadde til gode ({til_gode}), dekker økningen, og er skattekostnad i år. Skattepliktig inntekt endres ikke. Skatteoppgjøret er bilaget.", avsatt = kr(avsatt), til_gode = kr(til_gode)),
                );
                hoyere.felt.push(belopsfelt("fastsatt", &tr!("Skatten for {fjoraar}, slik skatteoppgjøret viser den", fjoraar)));
                alle.push(hoyere);
                alle.push(utenfor(
                    "annet",
                    &tr!("Pengene var ikke kommet tilbake 31.12.{aar}, eller noe annet", aar),
                    &tr!("Etter regnskapet har selskapet {til_gode} til gode hos Skatteetaten. Skatt til gode over årsskiftet er utenfor det Ekorn fører. Året stopper, og en regnskapsfører må føre det.", til_gode = kr(til_gode)),
                ));
                let mut hjelp = vec![tr!("Skatteoppgjøret finner du i Altinn og på skattekontoen hos Skatteetaten. Det viser hva skatten for {fjoraar} ble, og hva selskapet skulle få tilbake.", fjoraar)];
                if under_100(til_gode) {
                    hjelp.push(tr!("«Skatte- og avgiftskrav samt tilgodebeløp ... som alene utgjør under 100 kroner, betales eller tilbakebetales ikke» (skattebetalingsforskriften § 10-4-1). Et slikt beløp får ikke selskapet tilbake."));
                }
                let s = enkelt(
                    "skatt_til_gode",
                    tr!("Skatt til gode for {fjoraar}", fjoraar),
                    tr!("Selskapet har betalt {til_gode} mer i forskuddsskatt enn skatten i balansen, og bankeksporten viser ikke at pengene kom tilbake i {aar}. Hva sa skatteoppgjøret for {fjoraar}?", til_gode = kr(til_gode), aar, fjoraar),
                    hjelp,
                    alle,
                );
                let Some(svar) = gyldig(g, &s, None, merknader) else { spoer!(s) };
                if svar.valg == "kommet" {
                    let feil = tr!("Tilbakebetalingen av skatten for {fjoraar} står ikke i fila fra banken. Kom den inn på selskapets konto, mangler den i fila: last ned hele året fra nettbanken, slett {aar}/bankeksport.csv og legg inn den nye fila (ekorn foer {aar} --bank <fil>). Kom den ikke inn på selskapets konto i {aar}, velg «Pengene var ikke kommet tilbake». Ingenting er lagret.", fjoraar, aar);
                    spoer!(Spoersmaal { feil: Some(feil), ..s })
                }
                if let Some(v) = s.valg.iter().find(|v| v.id == svar.valg && v.utenfor) {
                    stoppet = Some(tr!("Du svarte «{svar}». {forklaring} Ekorn kan derfor ikke føre {aar} for deg.", svar = v.tekst, forklaring = v.forklaring, aar));
                    vv.utenfor_svar = Some(s.id.clone());
                } else {
                    // Skatten i skatteoppgjøret er høyere enn avsatt, og mindre enn 100 kr fra det
                    // som er betalt: så lite kreves ikke inn, og kommer heller ikke tilbake.
                    let betalt = avsatt + til_gode;
                    if svar.valg == "hoyere" && !svar.belop("fastsatt").is_some_and(|f| f > avsatt && under_100((betalt - f).abs())) {
                        let feil = tr!("Skatten var avsatt med {avsatt}, og selskapet har betalt {betalt}. Kom ingenting tilbake, og ble ingenting mer krevd, er skatten i skatteoppgjøret høyere enn {avsatt}, og mindre enn 100 kr fra det selskapet har betalt. Kontroller tallet. Stemmer det, er det utenfor det Ekorn fører: velg «Pengene var ikke kommet tilbake». Ingenting er lagret.", avsatt = kr(avsatt), betalt = kr(betalt));
                        spoer!(Spoersmaal { feil: Some(feil), ..s })
                    }
                    let Some((neste, _)) = tilstand.utfoer(&Hendelse::SkattFastsattMotTilGode { belop: til_gode }) else {
                        spoer!(Spoersmaal { feil: Some(tr!("Ekorn kan ikke føre dette valget slik regnskapet står nå. Velg et annet svar. Er svaret riktig, avklar med regnskapsfører.")), ..s })
                    };
                    *tilstand = neste;
                    vv.bilag.push(Bilagskrav { id: "skatteoppgjoer".into(), gjelder: format!("Skatt til gode for {fjoraar} som ikke kommer tilbake ({})", kr(til_gode)), dokument: tr!("Skatteoppgjøret for {fjoraar}", fjoraar), hvorfor: tr!("Skatteoppgjøret viser hva skatten ble, og at ingenting kommer tilbake. Det dokumenterer at beløpet er skattekostnad (bokføringsloven § 10)."), paakrevd: true });
                    vv.besvart(&s, &svar, tr!("{til_gode} av forskuddsskatten kommer ikke tilbake, og er skattekostnad i år.", til_gode = kr(til_gode)), ditt_svar());
                }
            }
            if tilstand.bal.skatt_til_gode > 0 {
                let hva = stoppet.unwrap_or_else(|| tr!(
                    "Selskapet har betalt {til_gode} mer i forskuddsskatt enn skatten i balansen, og pengene er ikke kommet tilbake i {aar}: de står til gode hos Skatteetaten 31.12.{aar}. Ekorn fører skatt til gode som kommer tilbake i løpet av året, og ikke en som står over årsskiftet.",
                    til_gode = kr(tilstand.bal.skatt_til_gode),
                    aar
                ));
                let videre = tr!("Dette skjer nå:\n- Svarene dine er lagret, og ingenting er gått tapt.\n- Kom pengene tilbake i {aar}, står innbetalingen i bankeksporten: svar at den er skatt selskapet hadde til gode, eller legg linja til om den mangler, og kjør veiviseren igjen.\n- Kom de ikke tilbake i {aar}, må en regnskapsfører føre {aar}: ekorn gjennomgang {aar} viser det Ekorn har kommet fram til så langt.", aar);
                vv.utenfor = Some(format!("{hva}\n\n{videre}"));
                return Err(Stans::Utenfor);
            }
        }
        Ok(())
    }

    /// Betalbar skatt for fjoråret som ikke er betalt fra kontoen: hva sa skatteoppgjøret?
    pub(super) fn skatteoppgjoer(&mut self) -> Result<(), Stans> {
        let (g, aar, fjoraar) = (self.g, self.aar, self.fjoraar);
        let Loep { vv, merknader, tilstand, .. } = self;
        if tilstand.bal.skatt > 0 {
            vv.skattesteg = true;
            vv.steg_i_alt += 1;
            let (skatt_ib, rest) = (tilstand.skatt_ib, tilstand.bal.skatt);
            let mut alle = vec![valg(
                "betalt",
                &tr!("Skatten er betalt"),
                &tr!("Da mangler betalingen i fila fra banken, og den rettes der. Ekorn sier hva du gjør."),
            )];
            // Bare et krav under 100 kr kreves ikke inn (skattebetalingsforskriften § 10-4-1). Er noe
            // betalt, er kravet det som er igjen.
            let hundre = 100 * crate::modell::KRONE;
            if rest < hundre {
                alle.push(valg("under_100", &tr!("Ingenting å betale: beløpet var under 100 kr"), &tr!("Det som ikke er betalt av skatten for {fjoraar} ({rest}), går ut av balansen, og årets skattekostnad blir like mye lavere. Skatteoppgjøret er bilaget.", fjoraar, rest = kr(rest))));
            }
            // Skatten ble fastsatt lavere enn avsatt, og selskapet har betalt den, eller så nær at
            // forskjellen verken kreves inn eller betales tilbake. Uten en betaling er den fastsatt
            // til under 100 kr, eller til 0, og det siste fører ikke Ekorn.
            let avsatt = skatt_ib + tilstand.res.skatt_fastsatt;
            let betalt = avsatt - rest;
            if (betalt > 0 || rest >= hundre) && tilstand.res.skatt_fastsatt <= 0 {
                let mut lavere = valg(
                    "lavere",
                    &tr!("Ingenting mer å betale: skatten ble fastsatt lavere enn avsatt"),
                    &tr!("Selskapet har betalt {betalt}. Resten ({rest}) går ut av balansen, og årets skattekostnad blir like mye lavere. Skattepliktig inntekt endres ikke. Skatteoppgjøret er bilaget.", betalt = kr(betalt), rest = kr(rest)),
                );
                lavere.felt.push(belopsfelt("fastsatt", &tr!("Skatten for {fjoraar}, slik skatteoppgjøret viser den", fjoraar)));
                alle.push(lavere);
            }
            alle.push(utenfor(
                "annet",
                &tr!("Noe annet: Skatteetaten krevde et annet beløp, eller skatten ble betalt fra en annen konto"),
                &tr!("Et annet beløp enn det Ekorn kan føre her, eller en betaling som ikke gikk fra selskapets bankkonto, er utenfor det Ekorn fører. Året stopper, og en regnskapsfører må føre det."),
            ));
            let tekst = if rest == skatt_ib {
                tr!("Ved inngangen til {aar} skyldte selskapet {skatt} i skatt for {fjoraar}, og bankeksporten viser ingen betaling av den. Hva sa skatteoppgjøret for {fjoraar}?", aar, skatt = kr(skatt_ib), fjoraar)
            } else {
                tr!("Ved inngangen til {aar} skyldte selskapet {skatt} i skatt for {fjoraar}, og {rest} av det er ikke betalt fra kontoen. Hva sa skatteoppgjøret for {fjoraar}?", aar, skatt = kr(skatt_ib), rest = kr(rest), fjoraar)
            };
            let s = enkelt(
                "skatteoppgjoer",
                tr!("Skatteoppgjøret for {fjoraar}", fjoraar),
                tekst,
                vec![
                    tr!("Skatteoppgjøret finner du i Altinn og på skattekontoen hos Skatteetaten. Det viser hva selskapet skulle betale for {fjoraar}.", fjoraar),
                    tr!("«Skatte- og avgiftskrav ... som alene utgjør under 100 kroner, betales eller tilbakebetales ikke» (skattebetalingsforskriften § 10-4-1). Selskapet skylder da ikke lenger beløpet: gjelden går ut, og årets skattekostnad blir like mye lavere."),
                ],
                alle,
            );
            let Some(svar) = gyldig(g, &s, None, merknader) else { spoer!(s) };
            // Betalt, men ikke i fila: det er grunnlaget som rettes, ikke året som stopper.
            if svar.valg == "betalt" {
                let feil = tr!("Betalingen av skatten for {fjoraar} står ikke i fila fra banken. Ble den betalt fra selskapets konto, mangler den i fila: last ned hele året fra nettbanken, slett {aar}/bankeksport.csv og legg inn den nye fila (ekorn foer {aar} --bank <fil>). Ble den betalt fra en annen konto, eller av deg privat, velg «Noe annet». Ingenting er lagret.", fjoraar, aar);
                spoer!(Spoersmaal { feil: Some(feil), ..s })
            }
            if let Some(v) = s.valg.iter().find(|v| v.id == svar.valg && v.utenfor) {
                let hva = tr!("Du svarte «{svar}». {forklaring} Ekorn kan derfor ikke føre {aar} for deg.", svar = v.tekst, forklaring = v.forklaring, aar);
                let videre = tr!("Dette skjer nå:\n- Svarene dine er lagret, og ingenting er gått tapt.\n- Er svaret riktig, må en regnskapsfører føre {aar}. Gi dem det Ekorn har kommet fram til så langt: ekorn gjennomgang {aar}.\n- Var svaret feil, ta det tilbake og svar på nytt.", aar);
                vv.utenfor = Some(format!("{hva}\n\n{videre}"));
                vv.utenfor_svar = Some(s.id.clone());
                return Err(Stans::Utenfor);
            }
            // Skatten går ut av balansen mot årets skattekostnad: fordi den ble fastsatt lavere, eller
            // fordi et krav under 100 kr ikke kreves inn.
            let (hendelser, gjelder, hvorfor, utfall) = if svar.valg == "lavere" {
                let Some(fastsatt) = svar.belop("fastsatt").filter(|f| *f > 0 && *f < avsatt && (*f - betalt).abs() < hundre) else {
                    // Er den fastsatt som avsatt, og resten under 100 kr, er det svaret over som gjelder.
                    if rest < hundre && svar.belop("fastsatt").is_some_and(|f| f >= avsatt && f - betalt < hundre) {
                        spoer!(Spoersmaal { feil: Some(tr!("Skatten er fastsatt til det som var avsatt, eller mer, og mindre enn 100 kr er igjen å betale. Så lite kreves ikke inn: velg «Ingenting å betale: beløpet var under 100 kr». Ingenting er lagret.")), ..s })
                    }
                    let feil = tr!("Selskapet har betalt {betalt} av skatten for {fjoraar}, og {avsatt} var avsatt. Svaret gjelder når skatteoppgjøret viser mer enn 0 og mindre enn {avsatt}, og under 100 kr fra det som er betalt: så lite kreves ikke inn og betales ikke tilbake. Viser det et annet beløp, skylder selskapet fortsatt skatt, eller det har penger til gode: velg «Noe annet». Ingenting er lagret.", betalt = kr(betalt), avsatt = kr(avsatt), fjoraar);
                    spoer!(Spoersmaal { feil: Some(feil), ..s })
                };
                // Det av den fastsatte skatten som ikke er betalt, kreves ikke inn. Resten var for
                // mye avsatt.
                let kreves_ikke = (fastsatt - betalt).max(0);
                let mut hendelser = vec![Hendelse::SkattFastsattLavere { belop: rest - kreves_ikke }];
                if kreves_ikke > 0 {
                    hendelser.push(Hendelse::SkattIkkeKrevd { belop: kreves_ikke });
                }
                (
                    hendelser,
                    format!("Skatt for {fjoraar} fastsatt lavere enn avsatt ({})", kr(rest)),
                    tr!("Skatteoppgjøret viser hva skatten ble fastsatt til. Det dokumenterer at resten går ut av balansen mot årets skattekostnad (bokføringsloven § 10)."),
                    tr!("Skatten for {fjoraar} ble fastsatt til {fastsatt}. Det som ikke er betalt av det avsatte ({rest}), går ut mot årets skattekostnad.", fjoraar, fastsatt = kr(fastsatt), rest = kr(rest)),
                )
            } else {
                (
                    vec![Hendelse::SkattIkkeKrevd { belop: rest }],
                    format!("Betalbar skatt for {fjoraar} som ikke kreves inn ({})", kr(rest)),
                    tr!("Skatteoppgjøret viser at det ikke er noe å betale, fordi kravet er under 100 kr (skattebetalingsforskriften § 10-4-1). Det dokumenterer at gjelden går ut (bokføringsloven § 10)."),
                    tr!("Det som ikke er betalt av skatten for {fjoraar} ({rest}), kreves ikke inn, og går ut mot årets skattekostnad.", fjoraar, rest = kr(rest)),
                )
            };
            for hendelse in &hendelser {
                let Some((neste, _)) = tilstand.utfoer(hendelse) else {
                    spoer!(Spoersmaal { feil: Some(tr!("Ekorn kan ikke føre dette valget slik regnskapet står nå. Velg et annet svar. Er svaret riktig, avklar med regnskapsfører.")), ..s })
                };
                *tilstand = neste;
            }
            vv.bilag.push(Bilagskrav { id: "skatteoppgjoer".into(), gjelder, dokument: tr!("Skatteoppgjøret for {fjoraar}", fjoraar), hvorfor, paakrevd: true });
            vv.besvart(&s, &svar, utfall, ditt_svar());
        }
        Ok(())
    }
}
