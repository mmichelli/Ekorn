//! Saldoen, ubetalte regninger, skattefordel, utbytte og det ferdige regnskapet.

use super::*;

impl Loep<'_> {
    /// Saldoen 31.12 mot banken.
    pub(super) fn saldoen(&mut self) -> Result<(), Stans> {
        let (g, aar, fjoraar, til_gode_fra_foer) = (self.g, self.aar, self.fjoraar, self.til_gode_fra_foer);
        let Loep { vv, merknader, fjor, aapning, tilstand, .. } = self;
        let mut oppgi = valg("oppgi", &tr!("Oppgi saldoen"), &tr!("Ekorn sammenligner den med saldoen bankeksporten gir. Stemmer de ikke, føres ikke året."));
        oppgi.felt.push(belopsfelt("belop", &tr!("Saldo på kontoen 31.12.{aar} ifølge banken", aar)));
        let kilde = if fjor.is_some() { tr!("hentet fra {fjoraar}/regnskap.md", fjoraar) } else { tr!("hentet fra åpningsbalansen i selskap.yaml") };
        let s = enkelt(
            "saldo",
            tr!("Stemmer saldoen?"),
            tr!("Hva sto på selskapets bankkonto 31.12.{aar}, ifølge årsoppgaven eller kontoutskriften fra banken?", aar),
            vec![
                tr!("Åpningssaldoen 01.01.{aar} er {saldo}, {kilde}. Årsoppgaven fra banken viser også saldoen 01.01: se at den er den samme.", aar, saldo = kr(aapning.bank), kilde),
                tr!("Ekorn regner saldoen fra åpningssaldoen og linjene i bankeksporten. Stemmer den ikke med banken, mangler det en transaksjon, eller åpningssaldoen er feil. Da skal ikke året føres før det er funnet."),
            ],
            vec![oppgi],
        );
        let Some(svar) = gyldig(g, &s, None, merknader) else { spoer!(s) };
        match svar.belop("belop") {
            Some(b) if b == tilstand.bal.bank => {}
            Some(b) => spoer!(Spoersmaal {
                // Tallet som ville gått gjennom oppgis ikke: da kontrollerte svaret ingenting.
                feil: Some(tr!("{svar} stemmer ikke med åpningssaldoen ({aapning}) pluss linjene i bankeksporten. Les tallet en gang til på årsoppgaven fra banken. Er det riktig, mangler en linje i bankeksporten eller står dobbelt, eller åpningssaldoen er feil: da skal ikke året føres før det er funnet.", svar = kr(b), aapning = kr(aapning.bank))),
                ..s
            }),
            None => spoer!(Spoersmaal { feil: Some(tr!("Skriv saldoen som et beløp i kroner, for eksempel 67413 eller 67 413,50.")), ..s }),
        }
        vv.bilag.push(Bilagskrav {
            id: "saldo".into(),
            gjelder: format!("Bankinnskudd 31.12.{aar} ({})", kr(tilstand.bal.bank)),
            dokument: tr!("Årsoppgaven fra banken for {aar}", aar),
            hvorfor: tr!("Alle balanseposter skal være dokumentert når årsregnskapet lages (bokføringsloven § 11). Årsoppgaven viser saldoen 31.12, og alle kontoene selskapet har i banken."),
            paakrevd: true,
        });
        vv.ferdige.push(Ferdig { flagg: None, forklaring: None, id: s.id.clone(), tittel: s.tittel.clone(), utfall: tr!("Saldoen 31.12 er {saldo}, og stemmer med banken.", saldo = kr(tilstand.bal.bank)), grunn: tr!("Ditt svar, kontrollert mot bankeksporten."), automatisk: false, linje: None, valgt: None, spoersmaal: None });

        if til_gode_fra_foer > 0 {
            merknader.legg(|| tr!("Selskapet har fortsatt {fordring} i utbytte til gode som ble vedtatt før {aar}. Kommer ikke pengene, er det et tap på fordringen. Det fører ikke Ekorn: avklar med regnskapsfører.", fordring = kr(til_gode_fra_foer), aar));
        }
        Ok(())
    }

    /// Regninger for året som ikke er betalt 31.12.
    pub(super) fn ubetalte_regninger(&mut self) -> Result<(), Stans> {
        let (g, aar) = (self.g, self.aar);
        let Loep { vv, merknader, aapning, tilstand, .. } = self;
        // Regninger fra i fjor som ingen betaling har gjort opp: enten er de fortsatt ubetalte, eller
        // så er betalingen ført som en ny kostnad.
        if tilstand.bal.lev > 0 {
            vv.steg_i_alt += 1;
            let (rest, foer) = (kr(tilstand.bal.lev), kr(aapning.lev));
            let s = Spoersmaal {
                gjelder: format!("Leverandørgjeld fra før {aar}: {rest}"),
                ..enkelt(
                    "gammel_leverandoergjeld",
                    tr!("Regningene fra i fjor"),
                    tr!("Selskapet hadde {foer} i ubetalte regninger 01.01.{aar}, og {rest} av det er ikke gjort opp. Var det fortsatt ubetalt 31.12.{aar}?", foer, rest, aar),
                    vec![tr!("Regningene ble en kostnad året de gjaldt. Er en av dem betalt i år, skal betalingen gjøre opp gjelden, og ikke bli en kostnad en gang til.")],
                    vec![
                        valg("ubetalt", &tr!("Ja, det er fortsatt ubetalt"), &tr!("Gjelden blir stående i balansen til den betales.")),
                        valg("betalt", &tr!("Nei, det ble betalt fra kontoen i år"), &tr!("Da er betalingen ført som noe annet. Ekorn sier hvordan du retter det.")),
                        utenfor("bortfalt", &tr!("Nei, regningen er kreditert, ettergitt eller betalt av noen andre"), &tr!("Da skal gjelden ut av balansen på en annen måte enn med en betaling, og det fører ikke Ekorn. Året stopper, og en regnskapsfører må føre det.")),
                    ],
                )
            };
            let Some(svar) = gyldig(g, &s, None, merknader) else { spoer!(s) };
            if svar.valg == "betalt" {
                let feil = tr!("Finn betalingen blant svarene, ta det svaret tilbake, og velg «Betaling av en regning som sto ubetalt 31.12 i fjor». Blir den stående som en kostnad, trekkes regningen fra to ganger.");
                spoer!(Spoersmaal { feil: Some(feil), ..s })
            }
            if let Some(v) = s.valg.iter().find(|v| v.id == svar.valg && v.utenfor) {
                return Err(vv.stans_utenfor(&s, v));
            }
            vv.besvart(&s, &svar, tr!("{rest} fra før {aar} er fortsatt ubetalt.", rest = kr(tilstand.bal.lev), aar), ditt_svar());
        }
        let mut ubetalte: Vec<Ubetalt> = Vec::new();
        let mut ferdig = false;
        let regning = || {
            let mut v = valg("legg_til", &tr!("Legg til en ubetalt regning"), &tr!("Regnes som en kostnad i år, og som penger selskapet skylder (leverandørgjeld). Når regningen betales neste år, er det ikke en ny kostnad."));
            v.felt = vec![
                Felt { id: "leverandoer".into(), ledetekst: tr!("Leverandør"), slag: Feltslag::Tekst, valgfritt: false },
                Felt { id: "fakturadato".into(), ledetekst: tr!("Fakturadato"), slag: Feltslag::Dato, valgfritt: false },
                belopsfelt("belop", &tr!("Beløp")),
            ];
            v
        };
        let ubetalt_spm = |har_noen: bool| {
            enkelt(
                "ubetalte",
                tr!("Ubetalte regninger"),
                if har_noen { tr!("Har selskapet flere ubetalte regninger?") } else { tr!("Har selskapet regninger som gjelder {aar}, men som ikke var betalt 31.12.{aar}?", aar) },
                vec![tr!("Bankeksporten viser bare det som er betalt. En regning fra regnskapsfører eller et gebyr fakturert i desember skal likevel med i årets regnskap. Fakturaen er bilaget.")],
                if har_noen { vec![valg("ferdig", &tr!("Nei, det var alle"), &tr!("Ingen flere regninger føres for året.")), regning()] } else { vec![valg("ingen", &tr!("Nei, ingen ubetalte regninger"), &tr!("Leverandørgjelden fra i år blir 0.")), regning()] },
            )
        };
        for svar in g.svar.for_id("ubetalte") {
            let s = ubetalt_spm(!ubetalte.is_empty());
            match svar.valg.as_str() {
                "legg_til" => {
                    let leverandoer = svar.felt.get("leverandoer").map(|l| l.replace('|', "/").trim().to_string()).unwrap_or_default();
                    let raa_dato = svar.felt.get("fakturadato").map(|d| d.trim()).unwrap_or("");
                    let raatt_belop = svar.felt.get("belop").map(|d| d.trim()).unwrap_or("");
                    let feil = if leverandoer.is_empty() {
                        Some(tr!("Leverandør mangler: skriv hvem regningen er fra."))
                    } else if iso_dato(raa_dato).is_none() {
                        Some(tr!("Fakturadato: «{dato}» er ikke en dato. Skriv den som DD.MM.ÅÅÅÅ, for eksempel 15.12.{aar}.", dato = raa_dato, aar))
                    } else if iso_dato(raa_dato).is_some_and(|d| d[..4].parse::<i32>().is_ok_and(|a| a != aar && a != aar + 1)) {
                        Some(tr!("Fakturadato: {dato} er verken i {aar} eller tidlig i {neste}. En ubetalt regning her er en kostnad for {aar} som sto ubetalt 31.12.{aar}. En eldre regning hører til et tidligere år: avklar med regnskapsfører.", dato = dato_no(&iso_dato(raa_dato).unwrap_or_default()), aar, neste = aar + 1))
                    } else if svar.belop("belop").filter(|b| *b > 0).is_none() {
                        Some(tr!("Beløp: «{belop}» er ikke et beløp over 0. Skriv det i kroner, for eksempel 6250 eller 6 250,50.", belop = raatt_belop))
                    } else {
                        None
                    };
                    match (feil, iso_dato(raa_dato), svar.belop("belop")) {
                        (None, Some(fakturadato), Some(belop)) => ubetalte.push(Ubetalt { leverandoer, fakturadato, belop }),
                        (feil, _, _) => spoer!(Spoersmaal { feil: Some(feil.unwrap_or_else(|| tr!("Regningen kunne ikke leses, og er ikke lagt til. Sjekk leverandør, fakturadato og beløp."))), ..s }),
                    }
                }
                "ingen" if ubetalte.is_empty() => ferdig = true,
                "ferdig" if !ubetalte.is_empty() => ferdig = true,
                _ => {}
            }
            if ferdig {
                break;
            }
        }
        let s = ubetalt_spm(!ubetalte.is_empty());
        if !ferdig {
            spoer!(s);
        }
        let sum_ubetalt: i64 = ubetalte.iter().map(|u| u.belop).sum();
        for (i, u) in ubetalte.iter().enumerate() {
            vv.bilag.push(Bilagskrav {
                id: format!("ubetalt-{}", i + 1),
                gjelder: format!("Ubetalt regning fra {}, datert {} ({})", u.leverandoer, dato_no(&u.fakturadato), kr(u.belop)),
                dokument: tr!("Fakturaen"),
                hvorfor: med_efaktura(tr!("Bokførte opplysninger skal være dokumentert (bokføringsloven § 10). Fakturaen viser også at kostnaden hører til {aar}.", aar), &u.fakturadato),
                paakrevd: true,
            });
        }
        let utfall = match ubetalte.len() {
            0 => tr!("Ingen ubetalte regninger."),
            1 => tr!("1 regning, {sum}.", sum = kr(sum_ubetalt)),
            n => tr!("{n} regninger, i alt {sum}.", n, sum = kr(sum_ubetalt)),
        };
        // En regning som er ubetalt 31.12 føres alltid med fradrag. Et gebyr eller en mulkt til
        // det offentlige gir normalt ikke det, så den merkes.
        let offentlige: Vec<&str> = ubetalte.iter().filter(|u| har(&u.leverandoer.to_lowercase(), &ORD_OFFENTLIG)).map(|u| u.leverandoer.as_str()).collect();
        let flagg = (!offentlige.is_empty()).then(|| tr!("En ubetalt regning ser ut til å være til det offentlige ({hvem}), og er ført som en kostnad med fradrag: det er alle regninger som er ubetalt 31.12. Tilleggsskatt, forsinkelsesgebyr og tvangsmulkt gir normalt ikke fradrag, og en slik regning som er ubetalt 31.12 fører ikke Ekorn. Avklar med regnskapsfører hva regningen var, og om skattemeldingen må rettes.", hvem = offentlige.join(", ")));
        vv.ferdige.push(Ferdig { flagg, forklaring: None, id: "ubetalte".into(), tittel: s.tittel.clone(), utfall, grunn: ditt_svar(), automatisk: false, linje: None, valgt: None, spoersmaal: None });
        self.ubetalte = ubetalte;
        self.sum_ubetalt = sum_ubetalt;
        Ok(())
    }

    /// Utsatt skattefordel av underskuddet til fremføring. Den kan stå i balansen så lenge
    /// selskapet venter skattepliktig overskudd å bruke underskuddet mot, og er aldri større enn
    /// 22 % av underskuddet etter året. Endringen er skattekostnad, uten at noe betales.
    pub(super) fn skattefordel(&mut self) -> Result<(), Stans> {
        let (g, aar, sum_ubetalt) = (self.g, self.aar, self.sum_ubetalt);
        let Loep { vv, merknader, tilstand, .. } = self;
        if vv.skattefordelsteg {
            let inn = tilstand.bal.skattefordel;
            let underskudd = tilstand.underskudd_neste(sum_ubetalt);
            let tak = crate::modell::skattefordel_av(underskudd);
            let folg = valg("folg", &tr!("Behold den, og la den følge underskuddet"), &tr!("Den settes til 22 % av underskuddet til fremføring etter {aar}: {tak}. Endringen fra {inn} føres som skattekostnad.", aar, tak = kr(tak), inn = kr(inn)));
            let uendret = valg("uendret", &tr!("Behold den som den er, uten å øke den"), &tr!("Den blir stående med {inn}. Underskuddet som er kommet til i år, gir ingen ny skattefordel.", inn = kr(inn)));
            let ut = valg("ut", &tr!("Før den ut av balansen"), &tr!("Hele beløpet, {inn}, føres som skattekostnad i {aar}. Underskuddet til fremføring står som før, og gir fortsatt fradrag når selskapet får skattepliktig inntekt.", inn = kr(inn), aar));
            let annet = utenfor("annet", &tr!("Den kommer av noe annet enn underskudd til fremføring"), &tr!("Ekorn fører bare utsatt skattefordel av underskudd til fremføring. Andre forskjeller mellom regnskapet og skatten er utenfor det Ekorn kan føre. Året stopper, og en regnskapsfører må føre det."));
            let mut hjelp = vec![
                tr!("Utsatt skattefordel er skatten selskapet sparer når underskuddet til fremføring brukes mot senere overskudd: 22 % av underskuddet. Etter {aar} er underskuddet {underskudd}, og 22 % av det er {tak}.", aar, underskudd = kr(underskudd), tak = kr(tak)),
                tr!("Den er en eiendel bare så lenge det er sannsynlig at selskapet får skattepliktig overskudd å bruke underskuddet mot. Utbytte og gevinst på aksjer er for det meste skattefrie (fritaksmetoden), så et holdingselskap som ellers bare har kostnader, får sjelden det. Er du i tvil, spør regnskapsføreren."),
                tr!("Endringen føres som skattekostnad i resultatet (regnskapsloven § 4-2), uten at selskapet betaler eller får noe. Skattepliktig inntekt og underskuddet til fremføring er de samme uansett hva du velger."),
                tr!("Skattefordelen teller med i egenkapitalen, og dermed i det loven lar selskapet dele ut. Den er ikke penger."),
            ];
            if tak < inn {
                hjelp.insert(1, tr!("Underskuddet er brukt eller blitt mindre, så skattefordelen kan ikke stå med mer enn {tak}.", tak = kr(tak)));
            }
            let s = Spoersmaal {
                lov: vec!["rskl 6-2".into(), "rskl 4-2".into(), "sktl 14-6".into()],
                ..enkelt(
                    "skattefordel",
                    tr!("Utsatt skattefordel"),
                    tr!("Selskapet hadde {inn} i utsatt skattefordel i balansen ved inngangen til {aar}. Skal den stå der 31.12.{aar}?", inn = kr(inn), aar),
                    hjelp,
                    if tak > inn { vec![folg, uendret, ut, annet] } else { vec![folg, ut, annet] },
                )
            };
            let Some(svar) = gyldig(g, &s, None, merknader) else { spoer!(s) };
            if let Some(v) = s.valg.iter().find(|v| v.id == svar.valg && v.utenfor) {
                return Err(vv.stans_utenfor(&s, v));
            }
            let ny = match svar.valg.as_str() {
                "folg" => tak,
                "uendret" => inn.min(tak),
                _ => 0,
            };
            if let Some((neste, _)) = tilstand.utfoer(&Hendelse::UtsattSkattefordel { belop: ny }) {
                *tilstand = neste;
            }
            let utfall = if ny == inn {
                tr!("Utsatt skattefordel 31.12: {ny}, som ved inngangen til året.", ny = kr(ny))
            } else if ny < inn {
                tr!("Utsatt skattefordel 31.12: {ny}. Nedgangen, {endring}, er ført som skattekostnad.", ny = kr(ny), endring = kr(inn - ny))
            } else {
                tr!("Utsatt skattefordel 31.12: {ny}. Økningen, {endring}, er trukket fra skattekostnaden.", ny = kr(ny), endring = kr(ny - inn))
            };
            vv.besvart(&s, &svar, utfall, tr!("Ditt svar, regnet av underskuddet til fremføring."));
        }
        Ok(())
    }

    /// Styrets forslag til utbytte for året, og det som er avsatt fra før.
    pub(super) fn utbytte(&mut self) -> Result<(), Stans> {
        let (g, aar, ubetalt_utbytte, mut ikke_forfalt, sum_ubetalt) = (self.g, self.aar, self.ubetalt_utbytte, self.ikke_forfalt, self.sum_ubetalt);
        let Loep { vv, merknader, fjor, aapning, tilstand, logg, .. } = self;
        let overkurs = tilstand.bal.overkurs;
        let fri_ek = tilstand.bal.annen_ek + tilstand.aarsresultat(sum_ubetalt) - tilstand.res.vedtatt;
        let mut belop = valg("belop", &tr!("Ja, styret foreslår utbytte"), &tr!("Avsettes som gjeld per 31.12 og reduserer egenkapitalen i år. Generalforsamlingen vedtar det når den godkjenner årsregnskapet."));
        belop.felt.push(belopsfelt("belop", &tr!("Utbytte for året")));
        if fri_ek <= 0 {
            belop.sperret = Some(match overkurs_ikke_med(overkurs) {
                Some(m) => format!("{} {m}", tr!("Opptjent egenkapital etter årets resultat er {fri}. Det er ikke noe overskudd å dele ut.", fri = kr(fri_ek))),
                None => tr!("Fri egenkapital etter årets resultat er {fri}. Det er ikke noe å dele ut (aksjeloven § 8-1).", fri = kr(fri_ek)),
            });
        }
        // Loven setter en øvre grense for utbyttet. Den sier ikke at pengene finnes.
        let b = &tilstand.bal;
        let ledig = b.bank - b.lev - b.skatt - b.avsatt - sum_ubetalt;
        let resultat = kr(tilstand.aarsresultat(sum_ubetalt));
        let mut hjelp = match overkurs_ikke_med(overkurs) {
            Some(m) => vec![
                tr!("Årsresultatet er {resultat}. Opptjent egenkapital etter årets resultat er {fri}, og Ekorn fører ikke et større utbytte enn det.", resultat, fri = kr(fri_ek)),
                m,
                tr!("Det er en øvre grense, ikke et råd. Selskapet har {bank} i banken, og skal ha nok igjen til å betale regningene sine.", bank = kr(b.bank)),
            ],
            None => vec![
                tr!("Årsresultatet er {resultat}. Fri egenkapital etter årets resultat er {fri}: mer enn det kan ikke deles ut (aksjeloven § 8-1).", resultat, fri = kr(fri_ek)),
                tr!("Det er lovens øvre grense, ikke et råd. Selskapet har {bank} i banken, og skal ha nok igjen til å betale regningene sine.", bank = kr(b.bank)),
            ],
        };
        if b.skattefordel > 0 {
            hjelp.push(tr!("Av egenkapitalen er {fordel} utsatt skattefordel. Den teller med i grensen, men er ikke penger.", fordel = kr(b.skattefordel)));
        }
        if tilstand.res.vedtatt > 0 {
            hjelp.insert(0, tr!("Utbyttet på {belop} som ble vedtatt i {aar}, er alt ført. Dette gjelder et nytt utbytte, som betales i {neste}.", belop = kr(tilstand.res.vedtatt), aar, neste = aar + 1));
        }
        let s = Spoersmaal {
            lov: vec!["asl 8-1".into(), "asl 8-2".into()],
            ..enkelt(
                "utbytte",
                tr!("Utbytte for året"),
                tr!("Foreslår styret utbytte for {aar}?", aar),
                hjelp,
                vec![valg("ingen", &tr!("Nei, ikke noe utbytte for året"), &tr!("Hele resultatet blir stående i selskapet.")), belop],
            )
        };
        let Some(svar) = gyldig(g, &s, None, merknader) else { spoer!(s) };
        let avsetning = if svar.valg == "belop" {
            match svar.belop("belop").filter(|b| *b > 0) {
                Some(b) if b <= fri_ek => b,
                Some(b) => {
                    let feil = match overkurs_ikke_med(overkurs) {
                        Some(m) => format!("{} {m}", tr!("{belop} er mer enn Ekorn kan føre: opptjent egenkapital etter årets resultat er {fri}. Velg et lavere beløp, eller svar nei.", belop = kr(b), fri = kr(fri_ek))),
                        None => tr!("{belop} har ikke dekning: fri egenkapital etter årets resultat er {fri} (aksjeloven § 8-1). Velg et lavere beløp, eller svar nei.", belop = kr(b), fri = kr(fri_ek)),
                    };
                    spoer!(Spoersmaal { feil: Some(feil), ..s })
                }
                None => spoer!(Spoersmaal { feil: Some(tr!("Oppgi et beløp over 0, eller svar nei.")), ..s }),
            }
        } else {
            0
        };
        let utfall = if avsetning > 0 { tr!("Avsatt utbytte for året: {belop}. Det betales først når generalforsamlingen har vedtatt det.", belop = kr(avsetning)) } else { tr!("Ikke noe utbytte for året.") };
        vv.besvart(&s, &svar, utfall, tr!("Ditt svar, kontrollert mot fri egenkapital."));

        if avsetning > ledig.max(0) {
            merknader.legg(|| tr!("Styret foreslår {belop} i utbytte, men selskapet har {ledig} i banken når regninger, skatt og tidligere utbytte er betalt. Hvordan skal det betales, og er det nok igjen til å drive selskapet? Et utbytte skal bare deles ut når selskapet har forsvarlig egenkapital og likviditet etterpå (aksjeloven § 8-1 fjerde ledd).", belop = kr(avsetning), ledig = kr(ledig.max(0))));
        }

        // Det første året i Ekorn finnes ingen protokoll fra Ekorn: når ble det avsatte utbyttet vedtatt?
        if fjor.is_none() && aapning.avsatt > 0 {
            vv.steg_i_alt += 1;
            let dato = || Felt { id: "vedtaksdato".into(), ledetekst: tr!("Datoen generalforsamlingen vedtok utbyttet"), slag: Feltslag::Dato, valgfritt: false };
            let mut i_aar = valg("i_aar", &tr!("I {aar}, alt på ett møte", aar), &tr!("Hele beløpet går i aksjonærregisteroppgaven for {aar}, betalt eller ikke.", aar));
            i_aar.felt.push(dato());
            let mut noe = valg("noe", &tr!("Noe av det i {aar}, resten før", aar), &tr!("Bare det som ble vedtatt i {aar}, går i oppgaven for {aar}. Resten hører til oppgaven for året det ble vedtatt.", aar));
            noe.felt.push(belopsfelt("belop", &tr!("Hvor mye ble vedtatt i {aar}?", aar)));
            noe.felt.push(dato());
            let s = Spoersmaal {
                lov: vec!["asl 5-5".into(), "asl 8-2".into()],
                ..enkelt(
                    "utbytte_aapning",
                    tr!("Utbyttet fra før Ekorn"),
                    tr!("Selskapet skyldte {belop} i utbytte 01.01.{aar}. Når vedtok generalforsamlingen det?", belop = kr(aapning.avsatt), aar),
                    vec![tr!("Datoen står i protokollen fra generalforsamlingen. Aksjonærregisteroppgaven skal ha et utbytte det året det ble vedtatt, også når det betales senere.")],
                    vec![
                        i_aar,
                        valg("foer", &tr!("Før {aar}", aar), &tr!("Da hører det til oppgaven for året det ble vedtatt. Se etter at det står i den.")),
                        noe,
                        utenfor("annet", &tr!("Etter {aar}, eller på flere møter i {aar}", aar), &tr!("Det er utenfor det Ekorn fører i dag. Året stopper, og en regnskapsfører må føre det.")),
                    ],
                )
            };
            let Some(svar) = gyldig(g, &s, None, merknader) else { spoer!(s) };
            if let Some(v) = s.valg.iter().find(|v| v.id == svar.valg && v.utenfor) {
                return Err(vv.stans_utenfor(&s, v));
            }
            let betalt: Vec<(&str, i64)> = logg.iter().filter(|(_, _, _, som)| *som == sprak::med(Sprak::Nb, || betegnelse(&Hendelse::UtbetalingAvsetning { belop: 0 }))).map(|(dato, _, belop, _)| (dato.as_str(), belop.abs())).collect();
            let vedtatt = match avsatt_vedtatt(&svar, aar, aapning.avsatt, &betalt, &vv.vedtak) {
                Ok(v) => v,
                Err(feil) => spoer!(Spoersmaal { feil: Some(feil), ..s }),
            };
            let utfall = vedtatt.as_ref().map_or_else(|| svartekst(&s, &svar), |u| tr!("Utbytte på {belop}, vedtatt {dato}.", belop = kr(u.belop), dato = dato_no(&u.dato)));
            vv.avsatt_vedtatt = Some(vedtatt.into_iter().collect());
            vv.besvart(&s, &svar, utfall, ditt_svar());
        }

        // Stilles til slutt, så svarene og bilagskravene i år som alt er ført, er de samme.
        if ubetalt_utbytte > 0 {
            let s = Spoersmaal {
                lov: vec!["sktl 4-3".into(), "asl 8-3".into()],
                ..enkelt(
                    "utbytte_forfall",
                    tr!("Utbytte som ikke er betalt"),
                    tr!("Selskapet har ikke betalt {belop} av et utbytte fra før {aar}. Når skulle det betales?", belop = kr(ubetalt_utbytte), aar),
                    vec![tr!("Betalingsdagen står i protokollen fra generalforsamlingen, og kan ikke være senere enn seks måneder etter vedtaket (aksjeloven § 8-3). Den avgjør om utbyttet trekkes fra i formuesverdien av aksjene dine (skatteloven § 4-3). Regnskapet er det samme.")],
                    vec![
                        valg("forfalt", &tr!("Senest 31.12.{aar}", aar), &tr!("Utbyttet er forfalt, og trekkes fra som gjeld i formuesverdien.")),
                        valg("senere", &tr!("Etter 31.12.{aar}", aar), &tr!("Utbyttet er ikke forfalt ennå, og trekkes ikke fra i formuesverdien.")),
                        utenfor("laan", &tr!("Det er gjort om til lån fra eierne"), &tr!("Da er det ikke lenger utbytte selskapet skylder, men et lån, og omgjøringen må føres. Det gjør ikke Ekorn ennå.")),
                        utenfor("ikke_vedtatt", &tr!("Generalforsamlingen vedtok det aldri"), &tr!("Da skylder ikke selskapet pengene, og avsetningen må føres tilbake. Det fører ikke Ekorn.")),
                    ],
                )
            };
            let Some(svar) = gyldig(g, &s, None, merknader) else { spoer!(s) };
            if let Some(v) = s.valg.iter().find(|v| v.id == svar.valg && v.utenfor) {
                return Err(vv.stans_utenfor(&s, v));
            }
            if svar.valg == "senere" {
                ikke_forfalt += ubetalt_utbytte;
            }
            vv.besvart(&s, &svar, svartekst(&s, &svar), ditt_svar());
        }
        self.ikke_forfalt = ikke_forfalt;
        self.avsetning = avsetning;
        Ok(())
    }

    /// Avslutter året, og skriver `regnskap.md`.
    pub(super) fn ferdig(&mut self) -> Result<(), Stans> {
        let (g, aar, sum_ubetalt, avsetning) = (self.g, self.aar, self.sum_ubetalt, self.avsetning);
        let Loep { vv, merknader, tilstand, .. } = self;
        let foer = tilstand.clone();
        let Some((slutt, _)) = tilstand.utfoer(&Hendelse::Aarsslutt { ubetalt: sum_ubetalt, avsetning }) else {
            vv.utenfor = Some(tr!(
                "Året kan ikke avsluttes: utbyttet som er vedtatt i året ({utbytte}) gir negativ fri egenkapital per 31.12 ({fri}). Utdelingen kan være ulovlig (aksjeloven §§ 8-1 og 3-7). Avklar med regnskapsfører.",
                utbytte = kr(foer.res.vedtatt),
                fri = kr(tilstand.bal.overkurs + tilstand.bal.annen_ek + tilstand.aarsresultat(sum_ubetalt) - tilstand.res.vedtatt)
            ));
            return Err(Stans::Utenfor);
        };

        let egenkapital = slutt.egenkapital();
        if egenkapital < 0 {
            merknader.legg(|| tr!("Egenkapitalen er {ek} per 31.12.{aar}. Er egenkapitalen lavere enn forsvarlig, skal styret straks behandle det, innkalle generalforsamlingen innen rimelig tid og foreslå tiltak (aksjeloven § 3-5). Snakk med regnskapsføreren om hva som trengs.", ek = kr(egenkapital), aar));
        }
        // Skatt under 100 kr kreves ikke inn. Det vet ikke Ekorn før skatteoppgjøret er kommet.
        let aarets_skatt = slutt.bal.skatt - foer.bal.skatt;
        if aarets_skatt > 0 && aarets_skatt < 100 * crate::modell::KRONE {
            merknader.legg(|| tr!("Skatten for {aar} er {skatt}. Skatteetaten krever ikke inn krav under 100 kr (skattebetalingsforskriften § 10-4-1). Står det i skatteoppgjøret for {aar} at det ikke er noe å betale, spør veiviseren for {neste} om det, og skatten går da ut av balansen.", aar, skatt = kr(aarets_skatt), neste = aar + 1));
        }
        // En negativ skattekostnad er ikke en feil, men den må forklares.
        if foer.res.ikke_krevd > 0 && foer.res.skatt_fastsatt == 0 {
            let (ikke_krevd, skatt) = (foer.res.ikke_krevd, aarets_skatt.max(0));
            merknader.legg(|| tr!("Skattekostnaden for {aar} er {kostnad}: årets skatt er {skatt}, og {ikke_krevd} i skatt for {fjoraar} som ikke kreves inn, trekkes fra. Derfor kan den bli negativ, og årsresultatet blir like mye høyere.", aar, kostnad = kr(slutt.fjor.skattekostnad), skatt = kr(skatt), ikke_krevd = kr(ikke_krevd), fjoraar = aar - 1));
        }
        // Fjorårets skatt fastsatt annerledes enn avsatt står i årets skattekostnad.
        if foer.res.skatt_fastsatt != 0 {
            let (fastsatt, ikke_krevd, skatt, kostnad) = (foer.res.skatt_fastsatt, foer.res.ikke_krevd, aarets_skatt.max(0), slutt.fjor.skattekostnad);
            merknader.legg(|| {
                if ikke_krevd > 0 {
                    tr!("Skattekostnaden for {aar} er {kostnad}: årets skatt er {skatt}. Skatten for {fjoraar} ble fastsatt {fastsatt} lavere enn avsatt, og de siste {ikke_krevd} kreves ikke inn. Begge trekkes fra, så skattekostnaden kan bli negativ, og årsresultatet blir like mye høyere.", aar, kostnad = kr(kostnad), skatt = kr(skatt), fastsatt = kr(-fastsatt), ikke_krevd = kr(ikke_krevd), fjoraar = aar - 1)
                } else if fastsatt > 0 {
                    tr!("Skattekostnaden for {aar} er {kostnad}: årets skatt er {skatt}, og skatten for {fjoraar} ble {fastsatt} mer enn avsatt. Det som manglet, er skattekostnad i år, og endrer ikke skattepliktig inntekt.", aar, kostnad = kr(kostnad), skatt = kr(skatt), fastsatt = kr(fastsatt), fjoraar = aar - 1)
                } else {
                    tr!("Skattekostnaden for {aar} er {kostnad}: årets skatt er {skatt}, og skatten for {fjoraar} ble {fastsatt} mindre enn avsatt. Det trekkes fra, så skattekostnaden kan bli negativ, og årsresultatet blir like mye høyere.", aar, kostnad = kr(kostnad), skatt = kr(skatt), fastsatt = kr(-fastsatt), fjoraar = aar - 1)
                }
            });
        }
        if foer.res.kildeskatt > 0 {
            let kildeskatt = foer.res.kildeskatt;
            merknader.legg(|| tr!("{kildeskatt} er trukket i kildeskatt i utlandet på årets utbytte. Den står i skattekostnaden, og gir verken fradrag i inntekten eller i norsk skatt (skatteloven § 16-20 første ledd). Har landet trukket mer enn skatteavtalen med Norge tillater, kan det overskytende søkes tilbake derfra. En slik tilbakebetaling fører Ekorn ikke: avklar den med regnskapsfører.", kildeskatt = kr(kildeskatt)));
        }
        let md = skriv_md(self, &slutt);
        // Det ferdige regnskapet må gå gjennom samme kontroll som `ekorn sjekk`.
        let sjekk = spor::sjekk(&md, Some(&g.selskap)).map_err(|e| tr!("Intern feil: regnskapet veiviseren skrev kan ikke leses ({feil}). Ingenting er skrevet.", feil = e))?;
        if !sjekk.avvik.is_empty() {
            return Err(tr!("Intern feil: regnskapet veiviseren skrev går ikke gjennom kontrollen. Ingenting er skrevet. {avvik}", avvik = sjekk.avvik.join(" ")).into());
        }
        let f = &slutt.fjor;
        self.vv.noekkeltall = vec![
            (tr!("Årsresultat"), f.aarsresultat),
            (tr!("Skattekostnad"), f.skattekostnad),
            (tr!("Bankinnskudd 31.12"), slutt.bal.bank),
            (tr!("Sum eiendeler"), slutt.eiendeler()),
            (tr!("Egenkapital 31.12"), slutt.egenkapital()),
            (tr!("Avsatt utbytte for året"), f.avsetning),
            (tr!("Underskudd til fremføring neste år"), slutt.fremfoert),
        ];
        self.vv.regnskap_md = Some(md);
        Ok(())
    }
}
