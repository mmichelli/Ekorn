//! Hva reglene sier om én banklinje: ført av regelen selv, eller et spørsmål til eieren.

use super::*;

/// Utbetalinger over dette føres ikke som kostnad uten at brukeren har sett på dem.
pub(super) const STOR_POST: i64 = 25_000 * 100;

pub(super) fn har(tekst: &str, ord: &[&str]) -> bool {
    ord.iter().any(|o| tekst.contains(o))
}

/// Som `har`, men bare hele ord: «gave» finnes ikke i «årsoppgave».
pub(super) fn har_ord(tekst: &str, ord: &[&str]) -> bool {
    tekst.split(|c: char| !c.is_alphanumeric()).any(|t| ord.contains(&t))
}

pub(super) const ORD_GEBYR: [&str; 9] = ["gebyr", "kontohold", "årsavgift", "aarsavgift", "årspris", "månedspris", "kortavgift", "omkostning", "nettbank"];
pub(super) const ORD_TERMIN: [&str; 4] = ["termin", "avdrag", "nedbetalingslån", "innfri"];
pub(super) const ORD_KAPITAL: [&str; 7] = ["kapitalforhøyelse", "kapitalforhoyelse", "aksjeinnskudd", "emisjon", "tilskudd", "kapitalinnskudd", "innbetalt kapital"];
pub(super) const ORD_EIER: [&str; 5] = ["eier", "aksjonær", "aksjonaer", "aksjeeier", "privat"];
pub(super) const ORD_SKATT: [&str; 4] = ["skatteetaten", "skatt", "skatteoppgjør", "skatteoppgjor"];
/// Betalinger til det offentlige som ikke uten videre gir fradrag.
pub(super) const ORD_OFFENTLIG: [&str; 9] = ["skatteetaten", "skatt", "tvangsmulkt", "forsinkelsesgebyr", "forsinkelsesavgift", "brønnøysund", "bronnoysund", "regnskapsregisteret", "innkrevingssentral"];
pub(super) fn offentlig_flagg() -> String {
    tr!("Betalingen ser ut til å gå til det offentlige, og er ført som en vanlig kostnad med fradrag. Tilleggsskatt, forsinkelsesgebyr og tvangsmulkt gir normalt ikke fradrag: er betalingen en av dem, angre svaret og velg «En kostnad som ikke gir fradrag i skatten». Er den selskapets skatt, velg det, og er den renter på skatt, velg «Renter Skatteetaten har lagt på skatten (rentetillegg)» eller «Forsinkelsesrenter til Skatteetaten». Er du i tvil om hva betalingen var, avklar med regnskapsfører.")
}
pub(super) const ORD_SALG: [&str; 3] = ["salg", "solgt", "realisasjon"];
pub(super) const ORD_AVVIKLING: [&str; 7] = ["likvid", "avvikl", "oppløs", "opplos", "sluttutbytte", "sluttoppgjør", "sluttoppgjor"];
/// Betaling for noe selskapet har gjort eller leid ut: ikke utbytte, uansett hvem som betaler.
pub(super) const ORD_ARBEID: [&str; 5] = ["faktura", "honorar", "husleie", "leieinntekt", "konsulent"];
/// Penger tilbake av innbetalt kapital fra et selskap dere eier aksjer i.
pub(super) const ORD_NEDSETTELSE: [&str; 4] = ["kapitalnedsettelse", "kapitalnedsetting", "nedsettelse", "nedsetting"];
/// Lønn og honorar til en person. «Honorar» alene er som oftest en regning fra et firma.
pub(super) const ORD_LOENN: [&str; 6] = ["lønn", "loenn", "styrehonorar", "styregodtgjørelse", "styregodtgjorelse", "feriepenger"];
/// Fond og konto hos en megler: utenfor det Ekorn fører, men lett å svare «kjøp av aksjer» på.
pub(super) const ORD_FOND: [&str; 5] = ["fond", "nordnet", "megler", "investeringskonto", "verdipapirkonto"];
pub(super) const ORD_KJOP: [&str; 4] = ["kjøp", "kjop", "tegning", "aksjekjøp"];
/// Hele ord for gaver og bøter: kostnader som normalt ikke gir fradrag.
pub(super) const ORD_GAVE_BOT: [&str; 8] = ["gave", "gaver", "gavekort", "bot", "bøter", "boter", "forelegg", "overtredelsesgebyr"];
/// Ord for en betaling som kommer etter at et salg av aksjer er ført.
pub(super) const ORD_ETTEROPPGJOER: [&str; 6] = ["earn-out", "earnout", "earn out", "tilleggsvederlag", "etteroppgjør", "etteroppgjor"];

pub(super) struct Regler<'a> {
    pub(super) selskap: &'a Selskap,
    /// Styrets forslag til utbytte for fjoråret, som sto avsatt 01.01.
    pub(super) forslag_fjor: i64,
    /// Utbytte som kan bli betalt under ett: alt som sto avsatt 01.01, og hvert av fjorårets vedtak.
    pub(super) avsatte: [i64; 3],
    /// Om fila fra megleren er lagt ved. Da fører Ekorn overføringene dit selv.
    pub(super) megler: bool,
    /// Selskapene som har lånt penger av selskapet.
    pub(super) laantakere: &'a [Laantaker],
    /// Långiverne er i samme konsern som selskapet: rentene på lånet er rentekostnad til
    /// foretak i samme konsern.
    pub(super) konsernlaan: bool,
}

/// Ett steg i året: en linje fra banken, eller en linje fra megleren (plassen i fila).
pub(super) enum Steg<'a> {
    Bank(&'a Banklinje, &'a str),
    Megler(usize),
}

/// Hva reglene sier om en banklinje i en gitt tilstand.
pub(super) struct Vurdering {
    /// Valget regelen tar selv, med regelen i klartekst.
    pub(super) auto: Option<(String, String)>,
    /// Det teksten i banken tyder på når det ikke er noe Ekorn fører: (valg, hva teksten tyder på).
    pub(super) tyder: Option<(String, String)>,
    /// Den lange forklaringen til regelen, når grunnen i `auto` er kortversjonen.
    pub(super) mer: Option<String>,
    pub(super) spoersmaal: Spoersmaal,
}

/// Teksten sier kjøp, men ikke som betalingskortet gjør det («Varekjøp»).
fn sier_kjop(tekst: &str) -> bool {
    har(tekst, &ORD_KJOP) && !har(tekst, &["varekjøp", "varekjop"])
}

/// Setter valgene i `passer` først, i den rekkefølgen, og sier hvor mange de ble. Et valg som er
/// sperret, passer ikke.
fn passer_foerst(alle: &mut Vec<Valg>, passer: &[&str]) -> usize {
    let mut n = 0;
    for id in passer {
        if let Some(i) = alle.iter().position(|v| v.id == *id && v.sperret.is_none()).filter(|i| *i >= n) {
            let v = alle.remove(i);
            alle.insert(n, v);
            n += 1;
        }
    }
    n
}

impl Regler<'_> {
    /// Eierposten linja betaler for, når den er kjøpt i året ifølge selskap.yaml: teksten navngir
    /// den, og sier kjøp eller har samme beløp som kostprisen.
    fn betaler_eierpost(&self, l: &Banklinje) -> Option<&spor::Eierpost> {
        let tekst = norm(&l.beskrivelse);
        self.eierposter_i(&tekst).into_iter().map(|i| &self.selskap.eierposter[i]).find(|p| p.kjopt_aar == Some(aar_i(&l.dato)) && (p.kostpris == l.belop.abs() || sier_kjop(&tekst)))
    }

    /// Selskapet er stiftet i året, og åpningsbalansen har pengene fra stiftelsen i banken.
    fn stiftet_med_innskudd(&self, dato: &str) -> bool {
        self.selskap.stiftelsesaar == Some(aar_i(dato)) && self.selskap.aapning.bank > 0
    }

    /// Om et beløp er hele resten av det avsatte utbyttet, et helt vedtak, eller nøyaktig én eiers del.
    pub(super) fn gjoer_opp_avsetningen(&self, belop: i64, rest: i64, dato: &str) -> bool {
        belop == rest || self.avsatte.iter().any(|sum| *sum == belop || crate::dokumenter::fordel(*sum, &self.selskap.aksjer_ved(dato)).contains(&belop))
    }

    pub(super) fn eierposter_i(&self, tekst: &str) -> Vec<usize> {
        self.selskap.eierposter.iter().enumerate().filter(|(_, p)| !p.selskap.is_empty() && tekst.contains(&norm(&p.selskap))).map(|(i, _)| i).collect()
    }

    /// Långiverne fra selskap.yaml som teksten i banken navngir.
    pub(super) fn laangiver_i(&self, tekst: &str) -> Option<&str> {
        self.selskap.laangivere.iter().map(|(navn, _)| navn.as_str()).find(|navn| !navn.trim().is_empty() && tekst.contains(&norm(navn)))
    }

    /// Låntakerne et valg på en banklinje kan gjelde: de teksten navngir, ellers alle. Det
    /// andre svaret er om teksten navngir en låntaker.
    pub(super) fn laantakere_for(&self, tekst: &str) -> (Vec<usize>, bool) {
        let navngitt: Vec<usize> = self.laantakere.iter().enumerate().filter(|(_, l)| tekst.contains(&norm(&l.navn))).map(|(i, _)| i).collect();
        if navngitt.is_empty() {
            ((0..self.laantakere.len()).collect(), false)
        } else {
            (navngitt, true)
        }
    }

    /// Låntakeren et valg som «utlaan_ned:0» gjelder.
    pub(super) fn laantaker_i_valg(&self, valgt: &str) -> Option<&Laantaker> {
        valgt.split_once(':').filter(|(slag, _)| slag.starts_with("utlaan")).and_then(|(_, i)| i.parse::<usize>().ok()).and_then(|i| self.laantakere.get(i))
    }

    /// Om selskapet har lån fra et annet selskap, eller kan få det: da finnes valgene for det.
    pub(super) fn har_selskapslaan(&self, b: &crate::modell::Balanse) -> bool {
        b.andre_laan > 0 || !self.selskap.laangivere.is_empty()
    }

    /// Navnet på långiveren, eller långiverne, slik det står i et valg.
    pub(super) fn laangiver_navn(&self, tekst: &str) -> String {
        match self.laangiver_i(tekst) {
            Some(navn) => navn.to_string(),
            None if self.selskap.laangivere.len() == 1 => self.selskap.laangivere[0].0.clone(),
            None => tr!("selskapet som har lånt selskapet penger"),
        }
    }

    pub(super) fn gjelder_eier(&self, tekst: &str) -> bool {
        har(tekst, &ORD_EIER) || self.selskap.eiere.iter().any(|(navn, _)| !navn.trim().is_empty() && tekst.contains(&norm(navn)))
    }

    /// Teksten navngir eieren, og ingenting i den tyder på en bank, et selskap eller penger
    /// noen betaler tilbake. Da er det trygt å la være å spørre. «Eier» må stå som eget ord:
    /// «Meieriet» er ikke eieren, og et privatlån kommer fra en bank.
    pub(super) fn er_bare_eieren(&self, tekst: &str) -> bool {
        let ord = |liste: &[&str]| tekst.split(|c: char| !c.is_alphanumeric()).any(|o| liste.contains(&o));
        let navngitt = ord(&["eier", "eieren", "aksjonær", "aksjonaer", "aksjonæren", "aksjeeier"]) || self.selskap.eiere.iter().any(|(navn, _)| !navn.trim().is_empty() && tekst.contains(&norm(navn)));
        navngitt && !har(tekst, &["bank", "tilbake", "nedbetal", "avdrag", "innfri", "privatlån"]) && !ord(&["as", "asa"])
    }

    /// Om eierposten ble solgt før året banklinja er fra.
    pub(super) fn solgt_foer(&self, i: usize, dato: &str) -> bool {
        self.selskap.eierposter.get(i).and_then(|p| p.solgt_aar).is_some_and(|s| dato[..4].parse::<i32>().is_ok_and(|aar| s < aar))
    }

    /// Hendelsene et svar gir. `Err` er en melding til brukeren.
    /// Tilbakebetaling av innbetalt overkurs etter vedtaket som står i selskap.yaml for året
    /// linjen hører til. `foer` er det som alt er ført som tilbakebetaling i året.
    pub(super) fn overkurs_tilbake(&self, l: &Banklinje, foer: i64) -> Result<Hendelse, String> {
        let (aar, belop) = (aar_i(&l.dato), l.belop.abs());
        let Some(t) = self.selskap.tilbakebetaling_i(aar) else {
            return Err(tr!("selskap.yaml har ingen tilbakebetaling av overkurs som er vedtatt i {aar}. Legg vedtaket inn under kapitalendringer med typen overkurs_tilbakebetalt (selskap.example.yaml viser hvordan), så kan utbetalingen føres. Er tilbakebetalingen vedtatt et annet år enn den er betalt, er den utenfor det Ekorn fører.", aar));
        };
        if l.dato < t.vedtatt {
            return Err(tr!("Tilbakebetalingen ble vedtatt {vedtatt}, og denne utbetalingen gikk ut {dato}. En utdeling må være vedtatt av generalforsamlingen før den betales ut (aksjeloven § 8-2), så en utbetaling før vedtaket er ikke tilbakebetaling etter det.", vedtatt = dato_no(&t.vedtatt), dato = dato_no(&l.dato)));
        }
        if foer + belop > t.belop {
            return Err(tr!("Generalforsamlingen vedtok {vedtatt} å betale tilbake {vedtak} av overkursen. Med denne utbetalingen blir {sum} ført som tilbakebetaling. Det som er betalt utover vedtaket, er noe annet: avklar med regnskapsfører.", vedtatt = dato_no(&t.vedtatt), vedtak = kr(t.belop), sum = kr(foer + belop)));
        }
        Ok(Hendelse::OverkursTilbakebetalt { belop })
    }

    /// Aksjeinnskudd ved kapitalforhøyelsen som er registrert i året linjen hører til. `foer` er
    /// det som alt er ført som aksjeinnskudd i året. Hver innbetaling deles mellom aksjekapital
    /// og overkurs som forhøyelsen i alt, slik at summen går opp på øret når alt er betalt.
    pub(super) fn aksjeinnskudd(&self, l: &Banklinje, foer: i64) -> Result<Hendelse, String> {
        let (aar, belop) = (aar_i(&l.dato), l.belop.abs());
        let Some(k) = self.selskap.kapitalendring_i(aar)? else {
            return Err(tr!("selskap.yaml har ingen kapitalforhøyelse som er registrert i Foretaksregisteret i {aar}. Legg den inn under kapitalendringer (selskap.example.yaml viser hvordan), så kan innbetalingen føres. Er forhøyelsen ikke registrert i {aar}, er den utenfor det Ekorn fører.", aar));
        };
        if l.dato > k.registrert {
            return Err(tr!("Kapitalforhøyelsen ble registrert i Foretaksregisteret {registrert}, og denne innbetalingen kom {dato}. Aksjeinnskuddet skal være betalt fullt ut før forhøyelsen meldes til Foretaksregisteret (aksjeloven § 10-9), så en innbetaling etter registreringen er ikke aksjeinnskudd ved denne forhøyelsen.", registrert = dato_no(&k.registrert), dato = dato_no(&l.dato)));
        }
        let i_alt = k.aksjekapital + k.overkurs;
        if foer + belop > i_alt {
            return Err(tr!("Kapitalforhøyelsen i selskap.yaml er på {i_alt} i alt (aksjekapital og overkurs). Med denne innbetalingen blir {sum} ført som aksjeinnskudd. Er det betalt inn mer enn aksjene kostet, er resten ikke aksjeinnskudd.", i_alt = kr(i_alt), sum = kr(foer + belop)));
        }
        let overkurs_av = |sum: i64| (sum as i128 * k.overkurs as i128 / i_alt as i128) as i64;
        Ok(Hendelse::Kapitalforhoyelse { belop, overkurs: overkurs_av(foer + belop) - overkurs_av(foer) })
    }

    /// `foer` er balansen før linja: betalbar skatt og leverandørgjeld avgjør hvor mye av en
    /// betaling som gjør opp gjelden.
    pub(super) fn hendelser(&self, l: &Banklinje, valgt: &str, svar: Option<&Svar>, t: &Tilstand) -> Result<Vec<Hendelse>, String> {
        use Hendelse::*;
        let foer = &t.bal;
        let (skyldig_skatt, skyldig_lev, til_gode) = (foer.skatt, foer.lev, foer.skatt_til_gode);
        // Skatten for fjoråret slik den står nå: det som var avsatt, med det som alt er ført
        // som fastsatt annerledes i året.
        let avsatt_skatt = t.skatt_ib + t.res.skatt_fastsatt;
        let belop = l.belop.abs();
        let kategori = || {
            let valgt = match svar.and_then(|s| s.felt.get("slag")).map(String::as_str) {
                Some("datter") => Kategori::Datter,
                Some("tilknyttet") => Kategori::Tilknyttet,
                Some("andre") => Kategori::Andre,
                _ => return Err(tr!("Velg om aksjene står som aksjer i datterselskap, investeringer i tilknyttet selskap eller andre aksjer.")),
            };
            // Svaret og selskap.yaml skal si det samme. Gjør de ikke det, er det ene feil.
            if let [i] = self.eierposter_i(&norm(&l.beskrivelse))[..] {
                let post = &self.selskap.eierposter[i];
                if let Some(fra_yaml) = post.kategori().ok().filter(|k| *k != valgt) {
                    let (selskap, svaret, yaml) = (&post.selskap, balanselinje(valgt), balanselinje(fra_yaml));
                    return Err(tr!("Svaret sier {svaret}, men selskap.yaml gir {yaml} for «{selskap}». Rett det som er feil: velg linjen på nytt, eller rett eierandel_prosent (eller datterselskap) i selskap.yaml.", svaret, yaml, selskap));
                }
            }
            Ok(valgt)
        };
        if let Some(i) = valgt.strip_prefix("utbytte:").and_then(|i| i.parse::<usize>().ok()) {
            let post = self.selskap.eierposter.get(i).ok_or_else(|| tr!("Eierposten finnes ikke lenger i selskap.yaml. Velg et annet svar, eller legg eierposten inn igjen."))?;
            let andel = post.eierandel.ok_or_else(|| tr!("Eierposten «{selskap}» mangler eierandel_prosent i selskap.yaml. Legg den inn, og kjør veiviseren igjen.", selskap = post.selskap))?;
            return Ok(vec![UtbytteMottatt { belop, andel }]);
        }
        if let Some((slag, _)) = valgt.split_once(':').filter(|(slag, _)| slag.starts_with("utlaan")) {
            let kategori = self.laantaker_i_valg(valgt).map(|l| l.kategori).ok_or_else(|| tr!("Låntakeren finnes ikke lenger i selskap.yaml. Velg et annet svar, eller legg låntakeren inn igjen."))?;
            return match slag {
                "utlaan" => Ok(vec![LaanGitt { belop, kategori }]),
                "utlaan_ned" => Ok(vec![UtlaanNedbetalt { belop, kategori }]),
                "utlaan_rente" => Ok(vec![RenterUtlaan { belop, kategori }]),
                "utlaan_delt" => {
                    let renter = svar.and_then(|s| s.belop("renter")).filter(|r| *r > 0 && *r < belop).ok_or_else(|| tr!("Oppgi hvor mye av {belop} som er renter: mer enn 0 og mindre enn hele beløpet.", belop = kr(belop)))?;
                    Ok(vec![RenterUtlaan { belop: renter, kategori }, UtlaanNedbetalt { belop: belop - renter, kategori }])
                }
                annet => Err(tr!("«{valg}» er ikke et av valgene her.", valg = annet)),
            };
        }
        Ok(match valgt {
            "laan_inn" => vec![InnskuddEier { belop }],
            "aksjeinnskudd" => vec![self.aksjeinnskudd(l, 0)?],
            "overkurs_tilbake" => vec![self.overkurs_tilbake(l, 0)?],
            "til_gode" => vec![FordringInnbetalt { belop }],
            "rente_inn" => vec![Renteinntekt { belop }],
            "salg" => {
                let kost = svar.and_then(|s| s.belop("kostpris")).filter(|k| *k > 0).ok_or_else(|| tr!("Oppgi kostprisen for aksjene som ble solgt. Den står i kjøpsavtalen eller i selskap.yaml."))?;
                // Står en del av salgssummen til gode, føres hele salget nå, og resten som fordring.
                match svar.filter(|s| s.felt.get("til_gode").is_some_and(|f| !f.trim().is_empty())).map(|s| s.belop("til_gode")) {
                    None | Some(Some(0)) => vec![Salg { belop, kost, kategori: kategori()? }],
                    Some(Some(til_gode)) if til_gode > 0 => vec![SalgDelvisBetalt { belop, til_gode, kost, kategori: kategori()? }],
                    Some(_) => return Err(tr!("Skriv det kjøperen skyldte etter denne betalingen som et beløp i kroner, eller la feltet stå tomt hvis alt er betalt.")),
                }
            }
            "salgssum_inn" => vec![SalgssumInnbetalt { belop }],
            "kostnad" => vec![Driftskostnad { belop }],
            "kostnad_uten_fradrag" => vec![KostnadUtenFradrag { belop }],
            "debetrente" => vec![Debetrente { belop }],
            "skatt" => vec![SkattBetalt { belop }],
            // Skatten i balansen gjøres opp, og resten er renter Skatteetaten har lagt på.
            // Eieren skriver rentene slik skatteoppgjøret viser dem: er de noe annet enn
            // resten, krevde Skatteetaten en annen skatt enn regnskapet har. Beløpet står i
            // svaret, så betalingen deles ikke på nytt i stillhet om skatten i balansen endres.
            "skatt_rente" if skyldig_skatt > 0 && belop > skyldig_skatt => {
                let rest = belop - skyldig_skatt;
                match svar.and_then(|s| s.belop("renter")).filter(|r| *r > 0) {
                    Some(renter) if renter == rest => vec![SkattBetalt { belop: skyldig_skatt }, RenteAvSkatt { belop: rest }],
                    Some(renter) => {
                        return Err(tr!(
                            "Betalingen er {belop}, og betalbar skatt i balansen er {skatt}, så rentene skulle vært {rest}. Du skrev {renter}. Viser skatteoppgjøret {renter} i renter, krevde Skatteetaten en annen skatt enn regnskapet har. Ble skatten fastsatt høyere enn avsatt, velg svaret for det, og skriv skatten og rentene der. Ellers er det utenfor det Ekorn fører: avklar med regnskapsfører.",
                            belop = kr(belop),
                            skatt = kr(skyldig_skatt),
                            rest = kr(rest),
                            renter = kr(renter)
                        ))
                    }
                    None => return Err(tr!("Oppgi rentene slik skatteoppgjøret viser dem. Betalingen er {belop}, og betalbar skatt i balansen er {skatt}, så rentene skal være {rest}.", belop = kr(belop), skatt = kr(skyldig_skatt), rest = kr(rest))),
                }
            }
            "rente_skatt" => vec![RenteAvSkatt { belop }],
            // Forskuddsskatten er større enn skatten i balansen: skatten gjøres opp, og resten
            // har selskapet til gode til skatteoppgjøret. Delingen følger balansen, og det
            // som kommer tilbake, skal være det samme beløpet.
            "skatt_forskudd" if belop > skyldig_skatt => {
                let mut ut = Vec::new();
                if skyldig_skatt > 0 {
                    ut.push(SkattBetalt { belop: skyldig_skatt });
                }
                ut.push(SkattForMye { belop: belop - skyldig_skatt });
                ut
            }
            // Skatten for fjoråret ble fastsatt høyere enn avsatt. Betalingen gjør opp det som
            // står igjen i balansen, det som manglet er skattekostnad i år, og rentene
            // Skatteetaten har lagt på, gir ikke fradrag. Tallene står i svaret, og skal til
            // sammen være betalingen. Har selskapet skatt til gode, går det mot økningen først.
            "skatt_hoyere" if t.skatt_ib > 0 && belop > skyldig_skatt && (til_gode == 0 || t.res.skatt_fastsatt == 0) => {
                let felt = |navn: &str| svar.and_then(|s| s.felt.get(navn)).filter(|r| !r.trim().is_empty());
                // Et tomt felt er 0.
                let rentefelt = |navn: &str| felt(navn).map_or(Some(0), |r| til_ore(r).filter(|r| *r >= 0));
                let (Some(fastsatt), Some(tillegg), Some(forsinket)) = (felt("fastsatt").and_then(|r| til_ore(r)).filter(|f| *f > avsatt_skatt), rentefelt("renter"), rentefelt("forsinkelsesrenter")) else {
                    return Err(tr!(
                        "Skriv skatten for {fjoraar} slik skatteoppgjøret viser den, og rentene hvis det er noen. Skatten skal være høyere enn de {avsatt} som var avsatt: betalingen er {belop}, og betalbar skatt i balansen er {skatt}.",
                        fjoraar = aar_i(&l.dato) - 1,
                        avsatt = kr(avsatt_skatt),
                        belop = kr(belop),
                        skatt = kr(skyldig_skatt)
                    ));
                };
                let (mer, renter) = (fastsatt - avsatt_skatt, tillegg + forsinket);
                // Dekker det selskapet har til gode hele økningen, er dette ikke restskatt.
                if til_gode > 0 && (mer <= til_gode || belop != mer - til_gode + renter) {
                    return Err(tr!(
                        "Selskapet har {til_gode} til gode hos Skatteetaten, og betalingen er {belop}. Med {fastsatt} i fastsatt skatt manglet det {mer}. Betalingen skal være det som manglet, minus det selskapet har til gode, pluss rentene ({renter}). Kontroller tallene mot skatteoppgjøret. Dekker det selskapet har til gode, hele økningen, kommer resten tilbake, og da hører svaret til den innbetalingen. Ellers er det utenfor det Ekorn fører: avklar med regnskapsfører.",
                        til_gode = kr(til_gode),
                        belop = kr(belop),
                        fastsatt = kr(fastsatt),
                        mer = kr(mer),
                        renter = kr(renter)
                    ));
                }
                if til_gode == 0 && belop != skyldig_skatt + mer + renter {
                    return Err(tr!(
                        "Betalingen er {belop}. Med {fastsatt} i fastsatt skatt skulle den vært {forventet}: {skatt} som står igjen av skatten i balansen, {mer} som manglet, og {renter} i renter. Kontroller tallene mot skatteoppgjøret. Er betalingen bare en del av skatten, eller gjelder den noe mer, er det utenfor det Ekorn fører: avklar med regnskapsfører.",
                        belop = kr(belop),
                        fastsatt = kr(fastsatt),
                        forventet = kr(skyldig_skatt + mer + renter),
                        skatt = kr(skyldig_skatt),
                        mer = kr(mer),
                        renter = kr(renter)
                    ));
                }
                let mut ut = Vec::new();
                if skyldig_skatt > 0 {
                    ut.push(SkattBetalt { belop: skyldig_skatt });
                }
                if til_gode > 0 {
                    ut.push(SkattFastsattMotTilGode { belop: til_gode });
                }
                ut.push(SkattFastsattHoyere { belop: mer - til_gode });
                if tillegg > 0 {
                    ut.push(RenteAvSkatt { belop: tillegg });
                }
                // Er skatten også betalt etter forfall, gir de rentene fradrag.
                if forsinket > 0 {
                    ut.push(Debetrente { belop: forsinket });
                }
                ut
            }
            // Skatten for fjoråret ble fastsatt lavere enn avsatt, og Skatteetaten betaler
            // tilbake det som var betalt for mye. Det selskapet hadde til gode, gjøres opp
            // først. Det som står igjen av skatten i balansen, skal ikke betales, og går ut.
            // Det som kommer tilbake uten rentene, skal være det selskapet har betalt minus
            // den fastsatte skatten.
            "skatt_tilbake_lavere" if t.skatt_ib > 0 => {
                let felt = |navn: &str| svar.and_then(|s| s.felt.get(navn)).filter(|r| !r.trim().is_empty());
                let renter = match felt("renter") {
                    Some(r) => til_ore(r).filter(|r| *r >= 0 && *r < belop),
                    None => Some(0),
                };
                let (Some(fastsatt), Some(renter)) = (felt("fastsatt").and_then(|r| til_ore(r)).filter(|f| *f > 0 && *f < avsatt_skatt), renter) else {
                    return Err(tr!(
                        "Skriv skatten for {fjoraar} slik skatteoppgjøret viser den, og rentene hvis det er noen. Skatten skal være over 0 og lavere enn de {avsatt} som var avsatt. Ble den fastsatt til 0, kan selskapet ha et underskudd Ekorn ikke kjenner: det er utenfor det Ekorn fører, så avklar med regnskapsfører.",
                        fjoraar = aar_i(&l.dato) - 1,
                        avsatt = kr(avsatt_skatt)
                    ));
                };
                let mindre = avsatt_skatt - fastsatt;
                let forventet = til_gode + mindre - skyldig_skatt;
                if forventet <= 0 || belop - renter != forventet {
                    return Err(tr!(
                        "Innbetalingen er {belop}. Med {fastsatt} i fastsatt skatt og {renter} i renter stemmer den ikke med regnskapet: selskapet har betalt {betalt} av skatten for {fjoraar}, og skulle da fått tilbake {tilbake} uten rentene. Kontroller tallene mot skatteoppgjøret. Kom pengene i flere deler, eller gjelder innbetalingen noe mer, er det utenfor det Ekorn fører: avklar med regnskapsfører.",
                        belop = kr(belop),
                        fastsatt = kr(fastsatt),
                        renter = kr(renter),
                        betalt = kr(avsatt_skatt - skyldig_skatt + til_gode),
                        fjoraar = aar_i(&l.dato) - 1,
                        tilbake = kr(forventet.max(0))
                    ));
                }
                let mut ut = Vec::new();
                if til_gode > 0 {
                    ut.push(SkattTilbake { belop: til_gode });
                }
                ut.push(SkattFastsattTilbake { belop: forventet - til_gode });
                if skyldig_skatt > 0 {
                    ut.push(SkattFastsattLavere { belop: skyldig_skatt });
                }
                if renter > 0 {
                    ut.push(RenteSkattTilbake { belop: renter });
                }
                ut
            }
            // Skatt selskapet hadde til gode kommer tilbake, med eller uten renter. Rentene
            // står i svaret, og resten skal være det selskapet har til gode: er det noe annet,
            // har Skatteetaten fastsatt en annen skatt enn regnskapet har.
            // Skatten for fjoråret ble fastsatt høyere enn avsatt mens selskapet hadde skatt til
            // gode, så mindre kommer tilbake. Det som manglet, går fra skatt til gode til
            // skattekostnaden, og resten kommer tilbake, med eller uten renter.
            "skatt_tilbake_hoyere" if t.skatt_ib > 0 && til_gode > 0 && t.res.skatt_fastsatt == 0 => {
                let felt = |navn: &str| svar.and_then(|s| s.felt.get(navn)).filter(|r| !r.trim().is_empty());
                let renter = match felt("renter") {
                    Some(r) => til_ore(r).filter(|r| *r >= 0 && *r < belop),
                    None => Some(0),
                };
                let mer = felt("fastsatt").and_then(|r| til_ore(r)).map(|f| f - avsatt_skatt);
                match (mer, renter) {
                    (Some(mer), Some(renter)) if mer > 0 && mer < til_gode && belop - renter == til_gode - mer => {
                        let mut ut = vec![SkattFastsattMotTilGode { belop: mer }, SkattTilbake { belop: til_gode - mer }];
                        if renter > 0 {
                            ut.push(RenteSkattTilbake { belop: renter });
                        }
                        ut
                    }
                    _ => {
                        return Err(tr!(
                            "Selskapet har {til_gode} til gode hos Skatteetaten, og {avsatt} var avsatt i skatt for {fjoraar}. Innbetalingen er {belop}. Skriv skatten slik skatteoppgjøret viser den, og rentene hvis det er noen: det som kommer tilbake uten rentene, skal være {til_gode} minus det skatten ble fastsatt høyere. Kom det ingenting tilbake av skatten, er ikke dette svaret: velg det innbetalingen er, så spør veiviseren om skatten til slutt. Stemmer ikke tallene, er det utenfor det Ekorn fører: avklar med regnskapsfører.",
                            til_gode = kr(til_gode),
                            avsatt = kr(avsatt_skatt),
                            fjoraar = aar_i(&l.dato) - 1,
                            belop = kr(belop)
                        ))
                    }
                }
            }
            "skatt_tilbake" if til_gode > 0 => {
                if belop < til_gode && t.skatt_ib > 0 {
                    return Err(tr!(
                        "Selskapet har {til_gode} til gode hos Skatteetaten, og innbetalingen er {belop}. Ekorn fører tilbakebetalingen når hele beløpet kommer i én innbetaling. Ble skatten fastsatt høyere enn avsatt, så mindre kommer tilbake, velg svaret for det. Kom pengene i flere deler, er det utenfor det Ekorn fører: avklar med regnskapsfører.",
                        til_gode = kr(til_gode),
                        belop = kr(belop)
                    ));
                }
                if belop < til_gode {
                    return Err(tr!(
                        "Selskapet har {til_gode} til gode hos Skatteetaten, og innbetalingen er {belop}. Ekorn fører tilbakebetalingen når hele beløpet kommer i én innbetaling. Har Skatteetaten fastsatt en høyere skatt enn regnskapet har, eller kom pengene i flere deler, er det utenfor det Ekorn fører: avklar med regnskapsfører.",
                        til_gode = kr(til_gode),
                        belop = kr(belop)
                    ));
                }
                let renter = match svar.and_then(|s| s.felt.get("renter")).filter(|r| !r.trim().is_empty()) {
                    Some(r) => til_ore(r).filter(|r| *r >= 0),
                    None => Some(0),
                };
                if renter != Some(belop - til_gode) && t.skatt_ib > 0 {
                    return Err(tr!(
                        "Selskapet har {til_gode} til gode hos Skatteetaten, og innbetalingen er {belop}. Da skal rentene være {rest}: skriv dem slik skatteoppgjøret viser dem. Viser skatteoppgjøret andre renter, har Skatteetaten fastsatt en annen skatt enn regnskapet har. Ble den fastsatt lavere enn avsatt, velg svaret for det.",
                        til_gode = kr(til_gode),
                        belop = kr(belop),
                        rest = kr(belop - til_gode)
                    ));
                }
                if renter != Some(belop - til_gode) {
                    return Err(tr!(
                        "Selskapet har {til_gode} til gode hos Skatteetaten, og innbetalingen er {belop}. Da skal rentene være {rest}: skriv dem slik skatteoppgjøret viser dem. Viser skatteoppgjøret andre renter, har Skatteetaten fastsatt en annen skatt enn regnskapet har. Er det et svar for skatt som ble fastsatt høyere eller lavere enn avsatt, velg det. Ellers er det utenfor det Ekorn fører: avklar med regnskapsfører.",
                        til_gode = kr(til_gode),
                        belop = kr(belop),
                        rest = kr(belop - til_gode)
                    ));
                }
                let mut ut = vec![SkattTilbake { belop: til_gode }];
                if belop > til_gode {
                    ut.push(RenteSkattTilbake { belop: belop - til_gode });
                }
                ut
            }
            // Skatten betalt etter forfall: forsinkelsesrentene gir fradrag som andre renter
            // (skatteloven § 6-40 første ledd). Det som er igjen, er renter Skatteetaten har
            // lagt på skatten.
            "skatt_forsinket" if skyldig_skatt > 0 && belop > skyldig_skatt => {
                let rest = belop - skyldig_skatt;
                // Begge rentene står i svaret, og skal til sammen være resten. Et tomt felt
                // for rentetillegget er 0.
                let forsinket = svar.and_then(|s| s.belop("forsinkelsesrenter")).filter(|f| *f > 0);
                let tillegg = match svar.and_then(|s| s.felt.get("rentetillegg")).filter(|t| !t.trim().is_empty()) {
                    Some(t) => til_ore(t).filter(|t| *t >= 0),
                    None => Some(0),
                };
                let (forsinket, tillegg) = forsinket.zip(tillegg).filter(|(f, t)| f + t == rest).ok_or_else(|| {
                    tr!(
                        "Oppgi forsinkelsesrentene og rentetillegget slik kravet fra Skatteetaten viser dem. Forsinkelsesrentene skal være mer enn 0, og de to skal til sammen være {rest}: betalingen er {belop}, og betalbar skatt i balansen er {skatt}. Viser kravet en annen sum, krevde Skatteetaten en annen skatt enn regnskapet har. Ble skatten fastsatt høyere enn avsatt, velg svaret for det, og skriv skatten og rentene der. Ellers er det utenfor det Ekorn fører: avklar med regnskapsfører.",
                        rest = kr(rest),
                        belop = kr(belop),
                        skatt = kr(skyldig_skatt)
                    )
                })?;
                let mut ut = vec![SkattBetalt { belop: skyldig_skatt }];
                if tillegg > 0 {
                    ut.push(RenteAvSkatt { belop: tillegg });
                }
                ut.push(Debetrente { belop: forsinket });
                ut
            }
            "forsinkelsesrente" => vec![Debetrente { belop }],
            "leverandor" => vec![LeverandorBetalt { belop }],
            // Regningen ble større enn det som sto ubetalt: resten er en kostnad i år.
            "leverandor_mer" if skyldig_lev > 0 && belop > skyldig_lev => vec![LeverandorBetalt { belop: skyldig_lev }, Driftskostnad { belop: belop - skyldig_lev }],
            "kjop" => vec![Kjop { belop, kategori: kategori()? }],
            "avsetning" => vec![UtbetalingAvsetning { belop }],
            "nedbetaling" => vec![NedbetalingLaan { belop }],
            "selskapslaan_inn" => vec![LaanFraSelskap { belop }],
            "selskapslaan_ned" => vec![NedbetalingSelskapslaan { belop }],
            "selskapslaan_rente" => vec![RenterSelskapslaan { belop, konsern: self.konsernlaan }],
            "banklaan_inn" => vec![BanklaanOpptatt { belop }],
            "banklaan_betalt" => vec![BanklaanBetalt { belop }],
            "vedtatt" | "delt_vedtatt" => {
                let dato = svar.and_then(|s| s.felt.get("vedtaksdato")).and_then(|d| iso_dato(d)).ok_or_else(|| tr!("Oppgi datoen generalforsamlingen vedtok utbyttet (DD.MM.ÅÅÅÅ). Den står i protokollen."))?;
                if !dato.starts_with(&format!("{}-", &l.dato[..4])) {
                    return Err(tr!("Vedtaket er datert {vedtak}, som ikke er i {aar}. «Utbytte vedtatt i år» gjelder et vedtak gjort i samme år som utbetalingen. Ble utbyttet vedtatt da fjorårets regnskap ble godkjent, er det utbetaling av avsatt utbytte.", vedtak = dato_no(&dato), aar = &l.dato[..4]));
                }
                if dato > l.dato {
                    return Err(tr!("Vedtaket er datert {vedtak}, etter utbetalingen {utbetalt}. Et utbytte må være vedtatt før det betales ut (aksjeloven § 8-2). Var det ikke vedtatt da, er utbetalingen noe annet: avklar med regnskapsfører.", vedtak = dato_no(&dato), utbetalt = dato_no(&l.dato)));
                }
                utbyttevedtak(svar, &l.dato[..4], &dato, self.forslag_fjor)?;
                if valgt == "vedtatt" {
                    return Ok(vec![UtbytteVedtatt { belop }]);
                }
                let avsatt = svar.and_then(|s| s.belop("belop")).filter(|a| (0..belop).contains(a)).ok_or_else(|| tr!("Oppgi hvor mye av {belop} som gjelder utbyttet som sto avsatt 01.01: 0 eller mer, og mindre enn hele beløpet.", belop = kr(belop)))?;
                let mut ut = vec![UtbytteVedtatt { belop: belop - avsatt }];
                ut.extend((avsatt > 0).then_some(UtbetalingAvsetning { belop: avsatt }));
                ut
            }
            "delt" => {
                let utbytte = svar.and_then(|s| s.belop("belop")).filter(|u| *u > 0 && *u < belop).ok_or_else(|| tr!("Oppgi hvor mye av {belop} som er utbytte: mer enn 0 og mindre enn hele beløpet.", belop = kr(belop)))?;
                vec![UtbetalingAvsetning { belop: utbytte }, NedbetalingLaan { belop: belop - utbytte }]
            }
            annet => return Err(tr!("«{valg}» er ikke et av valgene her.", valg = annet)),
        })
    }

    /// Hvorfor modellen ikke tillater valget nå, med tallene.
    pub(super) fn sperre(&self, l: &Banklinje, valgt: &str, tilstand: &Tilstand) -> Option<String> {
        let (belop, b) = (l.belop.abs(), &tilstand.bal);
        if let Some(i) = valgt.strip_prefix("utbytte:").and_then(|i| i.parse::<usize>().ok()) {
            let post = &self.selskap.eierposter[i];
            if post.eierandel.is_none() {
                return Some(tr!("Eierposten «{selskap}» mangler eierandel_prosent i selskap.yaml. Legg den inn, og kjør veiviseren igjen.", selskap = post.selskap));
            }
        }
        match valgt {
            "aksjeinnskudd" => return self.aksjeinnskudd(l, 0).err(),
            "stiftelse" => return (belop > self.selskap.aapning.bank).then(|| tr!("Åpningsbalansen har {bank} i banken fra stiftelsen, og beløpet er {belop}. Rett bankinnskudd og aksjekapital i åpningsbalansen hvis innskuddet var større.", bank = kr(self.selskap.aapning.bank), belop = kr(belop))),
            "kostnad" | "kostnad_uten_fradrag" => {
                if let Some(p) = self.betaler_eierpost(l) {
                    return Some(tr!("selskap.yaml sier at aksjene i {selskap} er kjøpt i {aar} for {kostpris}. Aksjer er ikke en kostnad: de står i balansen til det de kostet, og gir ikke fradrag i skatten. Velg «Kjøp av aksjer i et annet selskap».", selskap = p.selskap, aar = aar_i(&l.dato), kostpris = kr(p.kostpris)));
                }
            }
            "overkurs_tilbake" if b.overkurs == 0 && tilstand.res.tilbakebetalt == 0 => return Some(tr!("Balansen har ingen overkurs å betale tilbake. Har aksjonærene betalt inn overkurs, skal den stå som overkursfond i åpningsbalansen.")),
            "overkurs_tilbake" => {
                if let Err(feil) = self.overkurs_tilbake(l, tilstand.res.tilbakebetalt) {
                    return Some(feil);
                }
            }
            "salg" if b.datter + b.tilknyttet + b.andre == 0 => return Some(tr!("Selskapet har ingen aksjer i balansen å selge.")),
            "vedtatt" if b.avsatt > 0 && belop > b.avsatt => return Some(tr!("Selskapet skylder fortsatt {avsatt} av utbyttet som sto avsatt 01.01, og utbetalingen er større enn det. Velg «Delt: noe gjelder det avsatte utbyttet, resten er vedtatt i år», også når alt er vedtatt i år: skriv da 0 på det avsatte.", avsatt = kr(b.avsatt))),
            "salg" | "kjop" | "delt" | "delt_vedtatt" => return None, // avhenger av feltene, kontrolleres når svaret kommer
            _ => {}
        }
        let hendelser = if valgt == "vedtatt" { vec![Hendelse::UtbytteVedtatt { belop }] } else { self.hendelser(l, valgt, None, tilstand).ok()? };
        if tilstand.utfoer(&hendelser[0]).is_some() {
            return None;
        }
        let belop = kr(belop);
        Some(match valgt {
            "nedbetaling" => tr!("Utestående lån fra aksjonær er {laan}, og beløpet er {belop}. En nedbetaling kan ikke være større enn lånet.", laan = kr(b.laan), belop),
            "selskapslaan_ned" => tr!("Utestående lån fra selskap er {laan}, og beløpet er {belop}. En nedbetaling kan ikke være større enn lånet.", laan = kr(b.andre_laan), belop),
            v if v.starts_with("utlaan_ned:") => {
                let laan = self.laantaker_i_valg(v).map_or(0, |l| b.utlaan(l.kategori));
                tr!("Selskapet har {laan} til gode på lånet, og beløpet er {belop}. En nedbetaling kan ikke være større enn lånet. Er noe av beløpet renter, velg delt.", laan = kr(laan), belop)
            }
            "salgssum_inn" => tr!("Selskapet har {salgssum} til gode for aksjer det har solgt, og beløpet er {belop}. Innbetalingen kan ikke være større enn det selskapet har til gode. Er noe av beløpet renter eller noe annet, avklar med regnskapsfører.", salgssum = kr(b.salgssum), belop),
            "til_gode" => tr!("Selskapet har {fordring} i utbytte til gode, og beløpet er {belop}. Innbetalingen kan ikke være større enn det selskapet har til gode. Er noe av beløpet et nytt utbytte, avklar med regnskapsfører.", fordring = kr(b.fordring), belop),
            "avsetning" => tr!("Utestående avsatt utbytte er {avsatt}, og beløpet er {belop}. Utbetalingen kan ikke være større enn avsetningen.", avsatt = kr(b.avsatt), belop),
            "overkurs_tilbake" => {
                let udekket = (-tilstand.fri_ek_sist).max(0);
                if tilstand.res.forhoyet > 0 {
                    tr!("Aksjekapitalen er forhøyet i {aar}. Overkursen fra forhøyelsen står ikke i sist godkjente balanse, og forhøyelsen binder mer aksjekapital (aksjeloven § 8-1). Etter en kapitalforhøyelse fører Ekorn derfor ingen tilbakebetaling av overkurs før året er avsluttet. Avklar med regnskapsfører.", aar = aar_i(&l.dato))
                } else if udekket > 0 {
                    tr!("Det står {overkurs} igjen i overkurs, og selskapet hadde et udekket tap på {udekket} i sist godkjente balanse. Tapet binder like mye av overkursen (aksjeloven § 8-1), så {fri} kan betales tilbake, og beløpet er {belop}.", overkurs = kr(b.overkurs), udekket = kr(udekket), fri = kr((b.overkurs - udekket).max(0)), belop)
                } else {
                    tr!("Det står {overkurs} igjen i overkurs, og beløpet er {belop}. Mer enn overkursen kan ikke betales tilbake som innbetalt overkurs. Er resten utbytte, avklar med regnskapsfører.", overkurs = kr(b.overkurs), belop)
                }
            }
            "vedtatt" => {
                let fri = kr(tilstand.fri_ek_sist);
                let aar = aar_i(&l.dato);
                let forhoyet = b.aksjekapital - self.selskap.aksjekapital_ved(&format!("{}-12-31", aar - 1));
                let mut deler = vec![if forhoyet > 0 {
                    etter_forhoyelsen(tilstand, forhoyet, aar)
                } else if tilstand.fri_ek_sist <= 0 {
                    tr!("Ved forrige årsavslutning hadde selskapet ikke noe overskudd igjen å dele ut ({fri}).", fri)
                } else {
                    tr!("Ved forrige årsavslutning hadde selskapet bare {fri} igjen å dele ut.", fri)
                }];
                if tilstand.res.vedtatt > 0 {
                    deler.push(tr!("Av det er {delt} allerede delt ut i år.", delt = kr(tilstand.res.vedtatt)));
                }
                deler.push(tr!("Derfor kan ikke {belop} føres som utbytte vedtatt i år: et slikt utbytte må dekkes av det som var igjen i sist godkjente årsregnskap, ikke av årets resultat (aksjeloven § 8-1).", belop));
                deler.extend(overkurs_ikke_med(b.overkurs));
                deler.push(if b.laan > 0 { tr!("Var det nedbetaling av lånet selskapet har fra deg, velg det. Ellers: snakk med en regnskapsfører.") } else { tr!("Snakk med en regnskapsfører om hva utbetalingen var.") });
                deler.join(" ")
            }
            "skatt" => tr!("Betalbar skatt i balansen er {skatt}, og beløpet er {belop}. Er dette forskuddsskatt som er større enn skatten, velg svaret for det: da står resten til gode hos Skatteetaten. Ble skatten for i fjor fastsatt høyere enn avsatt, velg svaret for det når det står i lista. Annen skatt utover det som er avsatt er utenfor det Ekorn fører. Var skatten for i fjor ubetalt 01.01, skal den stå i åpningsbalansen: det første året i Ekorn som betalbar_skatt i selskap.yaml, med annen_egenkapital like mye lavere.", skatt = kr(b.skatt), belop),
            "leverandor" if b.lev > 0 => tr!("Leverandørgjeld fra i fjor er {lev}, og beløpet er {belop}. Betalingen kan ikke være større enn det som sto ubetalt. Ble regningen større enn det som var satt av, velg svaret for det: da gjør {lev} opp gjelden, og resten er en kostnad i år. Var regningen ubetalt 01.01, skal den stå i åpningsbalansen: det første året i Ekorn som leverandoergjeld i selskap.yaml, med annen_egenkapital like mye lavere.", lev = kr(b.lev), belop),
            "leverandor" => tr!("Leverandørgjeld fra i fjor er 0 kr, så ingen regning sto ubetalt 31.12 i fjor. Var regningen ubetalt 01.01, skal den stå i åpningsbalansen: det første året i Ekorn som leverandoergjeld i selskap.yaml, med annen_egenkapital like mye lavere."),
            _ => tr!("Ekorn kan ikke føre dette valget slik regnskapet står nå. Velg et annet svar. Er svaret riktig, avklar med regnskapsfører."),
        })
    }

    pub(super) fn vurder(&self, l: &Banklinje, id: &str, tilstand: &Tilstand) -> Vurdering {
        let tekst = norm(&l.beskrivelse);
        let (belop, b) = (l.belop.abs(), &tilstand.bal);
        let poster = self.eierposter_i(&tekst);
        let mut hjelp: Vec<String> = Vec::new();
        let mut lov: Vec<String> = Vec::new();
        let mut alle: Vec<Valg> = Vec::new();
        let mut auto: Option<(&str, String)> = None;
        let mut auto_utbytte: Option<(String, String)> = None;
        let mut tyder: Option<(String, String)> = None;
        let mut mer: Option<String> = None;
        // Penger ut til andre enn eieren: der er det flest svar å velge mellom.
        let mut til_andre = false;
        // Teksten sier lån og navngir en eierpost som verken står som låntaker eller långiver.
        let ukjent_laan = har(&tekst, &["lån", "laan"]) && !tekst.contains("utbytte") && !har(&tekst, &ORD_KJOP) && !self.laantakere_for(&tekst).1 && self.laangiver_i(&tekst).is_none();
        let laan_med_eierpost = poster.first().filter(|_| ukjent_laan).map(|i| {
            let selskap = self.selskap.eierposter[*i].selskap.clone();
            tr!("Teksten sier lån og navngir {selskap}, som selskapet eier aksjer i. Et lån mellom de to er verken kjøp av aksjer eller utbytte. Ekorn fører det når {selskap} står i selskap.yaml: under laantakere når selskapet har lånt {selskap} penger, under laangivere når {selskap} har lånt selskapet penger. Legg det inn og kjør veiviseren på nytt. Uten det er «Noe annet» det riktige svaret, og året stopper.", selskap)
        });
        let til_eier = |alle: &mut Vec<Valg>, lov: &mut Vec<String>, hjelp: &mut Vec<String>| {
            hjelp.push(tr!("Et utbytte vedtatt i år er enten ordinært utbytte for fjoråret, vedtatt på generalforsamlingen som godkjente fjorårets årsregnskap, eller et tilleggsutbytte vedtatt senere på grunnlag av det samme regnskapet. Protokollen fra møtet sier hva det var."));
            if b.avsatt > 0 {
                alle.push(valg("avsetning", &tr!("Utbetaling av utbyttet som ble avsatt i fjor"), &tr!("Gjør opp gjelden «avsatt utbytte». Egenkapitalen ble redusert i fjor og endres ikke nå. Utbyttet går i aksjonærregisteroppgaven.")));
            }
            alle.push(valg("nedbetaling", &tr!("Nedbetaling av lånet selskapet har fra deg"), &if belop <= b.laan {
                tr!("Lånet går fra {foer} til {etter}. Vedtok generalforsamlingen et utbytte, velg utbytte i stedet: det er skattepliktig for deg, og en nedbetaling er det ikke.", foer = kr(b.laan), etter = kr(b.laan - belop))
            } else {
                tr!("Reduserer «lån fra aksjonær». Verken resultat eller egenkapital endres, og det er ikke utbytte.")
            }));
            if b.avsatt > 0 {
                let mut delt = valg("delt", &tr!("Delt: noe er utbytte, resten er nedbetaling av lån"), &tr!("Føres som to linjer: utbyttet mot avsetningen, resten mot lånet."));
                delt.felt.push(belopsfelt("belop", &tr!("Hvor mye av beløpet er utbytte?")));
                alle.push(delt);
            }
            let mut vedtatt = valg(
                "vedtatt",
                &tr!("Utbytte vedtatt i år, med vedtak datert senest {dato}", dato = dato_no(&l.dato)),
                &tr!("Reduserer egenkapitalen i år og går i aksjonærregisteroppgaven. Generalforsamlingen må ha vedtatt utbyttet før det ble betalt ut, og protokollen fra det møtet er bilaget."),
            );
            let fjoraar = l.dato[..4].parse::<i32>().unwrap_or(0) - 1;
            vedtatt.felt.extend(vedtaksfelt(fjoraar));
            alle.push(vedtatt);
            if b.avsatt > 0 {
                let mut delt = valg("delt_vedtatt", &tr!("Delt: noe gjelder det avsatte utbyttet, resten er vedtatt i år"), &tr!("Føres som to linjer: en del mot avsetningen, resten som utbytte vedtatt i år."));
                delt.felt.push(belopsfelt("belop", &tr!("Hvor mye gjelder utbyttet som sto avsatt 01.01?")));
                delt.felt.extend(vedtaksfelt(fjoraar));
                alle.push(delt);
            }
            alle.push(utenfor("vedtak_ukjent", &tr!("Utbytte, men jeg finner ikke vedtaket eller protokollen er ikke skrevet"), &tr!("Et utbytte må være vedtatt av generalforsamlingen før det betales ut (aksjeloven § 8-2), og protokollen fra det møtet er bilaget. Finn protokollen og datoen, og svar på nytt. Skriv ikke en protokoll nå med en tidligere dato. Ble det ikke vedtatt noe, er utbetalingen ikke et lovlig utbytte: avklar med regnskapsfører. Året stopper til dette er avklart.")));
            alle.push(utenfor("laan_til_eier", &tr!("Lån fra selskapet til deg"), &tr!("Et lån til aksjonær er utenfor det Ekorn fører, og har egne skatteregler. Året stopper, og en regnskapsfører må føre det.")));
            alle.push(valg("overkurs_tilbake", &tr!("Tilbakebetaling av innbetalt overkurs"), &tr!("Reduserer overkursen, etter vedtaket i selskap.yaml. Det er ikke utbytte for deg, men inngangsverdien på aksjene dine går ned like mye (skatteloven § 10-11 andre ledd og § 10-35). Generalforsamlingen må ha vedtatt tilbakebetalingen før pengene gikk ut, og protokollen fra det møtet er bilaget.")));
            alle.push(utenfor("kapital_tilbake", &tr!("Annen tilbakebetaling av innbetalt kapital"), &tr!("For eksempel en nedsetting av aksjekapitalen. Det krever egne vedtak og er utenfor det Ekorn fører. Året stopper, og en regnskapsfører må føre det.")));
            lov.extend(["asl 8-1".to_string(), "asl 8-2".to_string(), "asl 5-5".to_string(), "asl 3-7".to_string(), "sktl 10-11".to_string(), "sktl 10-35".to_string()]);
        };

        let (tittel, spm);
        if l.belop > 0 {
            tittel = tr!("Inn {belop} {dato}", belop = kr(belop), dato = dato_no(&l.dato));
            spm = tr!("{dato} kom det inn {belop} med teksten «{tekst}». Hva er dette?", dato = dato_no(&l.dato), belop = kr(belop), tekst = l.beskrivelse);
            if self.stiftet_med_innskudd(&l.dato) {
                alle.push(valg("stiftelse", &tr!("Aksjekapitalen fra stiftelsen"), &tr!("Selskapet er stiftet i år, og innskuddet står allerede i åpningsbalansen. Linja føres derfor ikke en gang til.")));
            }
            alle.push(valg("laan_inn", &tr!("Penger fra eier til selskapet (lån)"), &tr!("Føres som «lån fra aksjonær». Selskapet skylder deg pengene, og kan betale dem tilbake uten skatt.")));
            if self.har_selskapslaan(b) {
                alle.push(valg("selskapslaan_inn", &tr!("Nytt lån fra {laangiver}", laangiver = self.laangiver_navn(&tekst)), &tr!("Føres som lån fra selskap, som er gjeld. Ved årets slutt spør Ekorn om rentene og om når lånet skal betales tilbake.")));
            }
            alle.push(valg("banklaan_inn", &tr!("Lån fra banken (utbetaling av et nedbetalingslån)"), &tr!("Føres som «gjeld til kredittinstitusjoner». Rentene, gebyrene og restgjelden føres ved årets slutt, fra årsoppgaven fra banken.")));
            // Utbytte selskapet har til gode er inntektsført året det ble vedtatt.
            // Salgssum selskapet har til gode: salget er ført det året aksjene ble solgt.
            if b.salgssum > 0 {
                alle.push(valg("salgssum_inn", &tr!("Salgssum selskapet hadde til gode for aksjer det har solgt ({salgssum} står igjen)", salgssum = kr(b.salgssum)), &tr!("Salget er ført det året aksjene ble solgt, med gevinsten eller tapet. Innbetalingen reduserer «kortsiktige fordringer», og er ikke en ny inntekt.")));
                hjelp.push(tr!("Selskapet har {salgssum} til gode for aksjer det har solgt. Er dette betalingen fra kjøperen, velg salgssum selskapet hadde til gode.", salgssum = kr(b.salgssum)));
            }
            // Forskuddsskatt betalt utover skatten kommer tilbake etter skatteoppgjøret.
            if b.skatt_til_gode > 0 {
                let mut tilbake = valg(
                    "skatt_tilbake",
                    &tr!("Skatt selskapet hadde til gode hos Skatteetaten ({til_gode} står igjen)", til_gode = kr(b.skatt_til_gode)),
                    &tr!("Forskuddsskatten var større enn skatten, og det som ble betalt for mye, kommer tilbake etter skatteoppgjøret. Det er ikke en inntekt. Renter Skatteetaten har lagt til, føres som «andre finansinntekter», og er ikke skattepliktige."),
                );
                tilbake.felt.push(Felt { valgfritt: true, ..belopsfelt("renter", &tr!("Renter Skatteetaten har lagt til, slik skatteoppgjøret viser dem (la stå tomt hvis ingen)")) });
                alle.push(tilbake);
            }
            // Skatten for fjoråret fastsatt høyere enn avsatt mens selskapet har skatt til gode:
            // mindre kommer tilbake. Bare første gang skatten endres i året.
            if tilstand.skatt_ib > 0 && b.skatt_til_gode > 0 && tilstand.res.skatt_fastsatt == 0 {
                let mut hoyere = valg(
                    "skatt_tilbake_hoyere",
                    &tr!("Skatt tilbake fra Skatteetaten, mindre enn selskapet hadde til gode fordi skatten for {fjoraar} ble fastsatt høyere enn avsatt", fjoraar = aar_i(&l.dato) - 1),
                    &tr!("Skatten var avsatt med {avsatt}, og selskapet har {til_gode} til gode. Det skatten ble fastsatt høyere, kommer ikke tilbake: det er skattekostnad i år, og endrer ikke skattepliktig inntekt. Renter Skatteetaten har lagt til, føres som «andre finansinntekter», og er ikke skattepliktige.", avsatt = kr(tilstand.skatt_ib + tilstand.res.skatt_fastsatt), til_gode = kr(b.skatt_til_gode)),
                );
                hoyere.felt.push(belopsfelt("fastsatt", &tr!("Skatten for {fjoraar}, slik skatteoppgjøret viser den", fjoraar = aar_i(&l.dato) - 1)));
                hoyere.felt.push(Felt { valgfritt: true, ..belopsfelt("renter", &tr!("Renter Skatteetaten har lagt til, slik skatteoppgjøret viser dem (la stå tomt hvis ingen)")) });
                alle.push(hoyere);
            }
            // Skatten for fjoråret fastsatt lavere enn avsatt: det som var betalt for mye, kommer tilbake.
            if tilstand.skatt_ib > 0 {
                let mut lavere = valg(
                    "skatt_tilbake_lavere",
                    &tr!("Skatt tilbake fra Skatteetaten, fordi skatten for {fjoraar} ble fastsatt lavere enn avsatt", fjoraar = aar_i(&l.dato) - 1),
                    &tr!("Skatten var avsatt med {avsatt}. Det den ble fastsatt lavere, trekkes fra årets skattekostnad, og endrer ikke skattepliktig inntekt. Renter Skatteetaten har lagt til, føres som «andre finansinntekter», og er ikke skattepliktige.", avsatt = kr(tilstand.skatt_ib + tilstand.res.skatt_fastsatt)),
                );
                lavere.felt.push(belopsfelt("fastsatt", &tr!("Skatten for {fjoraar}, slik skatteoppgjøret viser den", fjoraar = aar_i(&l.dato) - 1)));
                lavere.felt.push(Felt { valgfritt: true, ..belopsfelt("renter", &tr!("Renter Skatteetaten har lagt til, slik skatteoppgjøret viser dem (la stå tomt hvis ingen)")) });
                alle.push(lavere);
            }
            if b.fordring > 0 {
                alle.push(valg("til_gode", &tr!("Utbytte selskapet hadde til gode ({fordring} står igjen)", fordring = kr(b.fordring)), &tr!("Utbyttet ble vedtatt et tidligere år og er inntektsført da. Innbetalingen reduserer «kortsiktige fordringer», og er ikke en ny inntekt.")));
            }
            // En post som er solgt tidligere, er med når teksten navngir den: utbyttet kan være vedtatt før salget.
            let eid = self.selskap.eid_i(l.dato[..4].parse().unwrap_or(0));
            for (i, p) in eid.chain(poster.iter().filter(|i| self.solgt_foer(**i, &l.dato)).map(|i| (*i, &self.selskap.eierposter[*i]))) {
                alle.push(valg(&format!("utbytte:{i}"), &tr!("Utbytte fra {selskap}", selskap = p.selskap), &tr!("Finansinntekt. Fritaksmetoden gjør det meste skattefritt for selskapet.")));
            }
            alle.push(valg("rente_inn", &tr!("Renter fra banken"), &tr!("Føres som «andre finansinntekter», og er skattepliktig fullt ut.")));
            let mut salg = valg("salg", &tr!("Oppgjør for aksjer selskapet har solgt"), &tr!("Kostprisen går ut av balansen. Forskjellen mellom salgssum og kostpris er gevinst eller tap. Etter fritaksmetoden er gevinsten skattefri, og tapet gir ikke fradrag."));
            salg.felt = vec![
                aksjeslag(),
                belopsfelt("kostpris", &tr!("Kostprisen for aksjene som ble solgt (hele posten, eller den solgte delen)")),
                Felt { valgfritt: true, ..belopsfelt("til_gode", &tr!("Er ikke hele salgssummen betalt: det kjøperen skyldte etter denne betalingen (la stå tomt hvis alt er betalt)")) },
            ];
            alle.push(salg);
            // Penger fra eier kan være et lån eller egenkapital. Det valget finnes alltid.
            alle.push(valg("aksjeinnskudd", &tr!("Aksjeinnskudd ved kapitalforhøyelsen (nye aksjer)"), &tr!("Føres som aksjekapital og overkurs, etter kapitalforhøyelsen i selskap.yaml. Pengene er egenkapital: de er ikke et lån, og gir ikke dekning for utbytte.")));
            alle.push(utenfor("kapitalforhoyelse", &tr!("Annet innskudd av egenkapital"), &tr!("For eksempel en kapitalforhøyelse som ikke er registrert i Foretaksregisteret i året, høyere pålydende på aksjene, innskudd i annet enn penger eller et tilskudd uten nye aksjer. Det endrer aksjekapitalen eller aksjonærregisteret på en måte Ekorn ikke fører. Året stopper, og en regnskapsfører må føre det.")));
            if tekst.contains("konsernbidrag") {
                hjelp.push(tr!("Teksten sier konsernbidrag. Et konsernbidrag regnes ikke som utbytte, og er skattepliktig inntekt for selskapet som mottar det når giveren får fradrag for det (skatteloven § 10-3). Ekorn fører det ikke. Velg «Noe annet», så stopper året, og en regnskapsfører må føre det."));
                lov.push("sktl 10-3".into());
                tyder = Some(("annet_inn".into(), tr!("et konsernbidrag")));
            } else if har(&tekst, &ORD_NEDSETTELSE) || (tekst.contains("tilbake") && har(&tekst, &["kapital", "overkurs"])) {
                hjelp.push(tr!("Teksten tyder på at et selskap dere eier aksjer i, har betalt tilbake innbetalt kapital. Det er ikke utbytte (skatteloven § 10-11 annet ledd), og skal ikke føres som inntekt. Ekorn fører det ikke. Velg «Noe annet», så stopper året, og en regnskapsfører må føre det."));
                lov.push("sktl 10-11".into());
                tyder = Some(("annet_inn".into(), tr!("en tilbakebetaling av innbetalt kapital fra et selskap dere eier aksjer i")));
            } else if har(&tekst, &ORD_KAPITAL) {
                hjelp.push(tr!("Teksten tyder på en kapitalforhøyelse eller tilleggsinnbetaling. Det krever vedtak i generalforsamlingen og registrering i Foretaksregisteret, og endrer aksjekapitalen, ikke gjelden."));
                lov.extend(["asl 10-1".to_string(), "asl 10-10".to_string()]);
                let foert = self.selskap.kapitalendring_i(aar_i(&l.dato)).is_ok_and(|k| k.is_some());
                tyder = Some(if self.stiftet_med_innskudd(&l.dato) {
                    ("stiftelse".into(), tr!("innskuddet fra stiftelsen"))
                } else {
                    (if foert { "aksjeinnskudd" } else { "kapitalforhoyelse" }.into(), tr!("en kapitalforhøyelse eller tilleggsinnbetaling"))
                });
            } else if har(&tekst, &ORD_SKATT) && b.skatt_til_gode > 0 {
                hjelp.push(tr!(
                    "Selskapet har {til_gode} til gode hos Skatteetaten, for forskuddsskatt som var større enn skatten. Er dette pengene som kommer tilbake etter skatteoppgjøret, velg det, og skriv rentene skatteoppgjøret viser. Rentene er inntekt i regnskapet, men regnes ikke som skattepliktig inntekt (skatteloven § 5-60).",
                    til_gode = kr(b.skatt_til_gode)
                ));
                lov.push("sktl 5-60".into());
            } else if har(&tekst, &ORD_SKATT) && tilstand.skatt_ib > 0 {
                hjelp.push(tr!(
                    "Selskapet har ikke skatt til gode i balansen. Kommer pengene fordi skatten for {fjoraar} ble fastsatt lavere enn de {avsatt} som var avsatt, velg svaret for det, og skriv skatten og rentene slik skatteoppgjøret viser dem. Er det noe annet, velg «Noe annet».",
                    fjoraar = aar_i(&l.dato) - 1,
                    avsatt = kr(tilstand.skatt_ib + tilstand.res.skatt_fastsatt)
                ));
            } else if har(&tekst, &ORD_SKATT) {
                hjelp.push(tr!("Selskapet har ikke skatt til gode i balansen, så penger tilbake fra Skatteetaten er utenfor det Ekorn fører. Er det det, velg «Noe annet»."));
            } else if har(&tekst, &ORD_AVVIKLING) {
                hjelp.push(tr!("Teksten tyder på at et selskap er oppløst. Pengene du får da, er oppgjør for aksjene og ikke vanlig utbytte (skatteloven § 10-37): velg oppgjør for aksjer selskapet har solgt."));
                lov.push("sktl 10-37".into());
            } else if tekst.contains("utbytte") && har(&tekst, &["tilbake"]) {
                hjelp.push(tr!("Teksten sier både utbytte og tilbake, så Ekorn kan ikke se om dette er et nytt utbytte eller penger som går tilbake."));
            } else if har(&tekst, &ORD_ARBEID) && !tekst.contains("utbytte") {
                hjelp.push(tr!("Teksten tyder på betaling for arbeid, leie eller et styreverv. Det er ikke utbytte, heller ikke når det kommer fra et selskap dere eier: hele beløpet er skattepliktig for selskapet. Er det det, velg «Noe annet»."));
                tyder = Some(("annet_inn".into(), tr!("betaling for arbeid, leie eller et styreverv")));
            } else if har(&tekst, &ORD_FOND) {
                hjelp.push(tr!("Teksten tyder på et fond eller en konto hos en megler. Andeler i norske aksjefond og aksjer hos en megler fører Ekorn fra en fil med kjøpene og salgene (ekorn foer <år> --megler <fil>). For andre fond er gevinsten bare skattefri for aksjeandelen (skatteloven § 10-20): velg «Noe annet», så stopper året, og en regnskapsfører må føre det."));
            } else if har(&tekst, &ORD_ETTEROPPGJOER) {
                hjelp.push(tr!("Teksten tyder på en senere betaling for aksjer selskapet har solgt før. Sto beløpet som til gode da salget ble ført, velg salgssum selskapet hadde til gode. Ble det først avtalt eller kjent etter at salget var ført (earn-out, tilleggsvederlag), er det mer salgssum for et salg som alt er ført, og det fører ikke Ekorn: velg «Noe annet», så stopper året, og en regnskapsfører må føre det."));
                if b.salgssum == 0 {
                    tyder = Some(("annet_inn".into(), tr!("en senere betaling for aksjer som er solgt før")));
                }
            } else if let Some(laan) = &laan_med_eierpost {
                hjelp.push(laan.clone());
                tyder = Some(("annet_inn".into(), tr!("et lån mellom selskapet og et selskap det eier aksjer i")));
            } else if har(&tekst, &ORD_SALG) {
                hjelp.push(tr!("Teksten tyder på salg av aksjer. Kostpris, salgssum og dato står i avtalen eller sluttseddelen."));
            } else if let Some(i) = poster.iter().find(|i| self.solgt_foer(**i, &l.dato)) {
                hjelp.push(tr!("Aksjene i {selskap} ble solgt i {solgt}. Er dette utbytte som ble vedtatt før salget, velg utbytte fra {selskap}. Er det en del av salgssummen som kom senere, er det ikke utbytte: avklar med regnskapsfører.", selskap = self.selskap.eierposter[*i].selskap, solgt = self.selskap.eierposter[*i].solgt_aar.unwrap_or_default()));
            } else if b.fordring > 0 && (tekst.contains("utbytte") || !poster.is_empty()) {
                // Ekorn velger ikke selv: det samme utbyttet skal ikke bli inntekt to ganger.
                hjelp.push(tr!("Selskapet har {fordring} i utbytte til gode, vedtatt et tidligere år og inntektsført da. Er dette den betalingen, velg utbytte selskapet hadde til gode. Er det et nytt utbytte, velg utbytte fra selskapet.", fordring = kr(b.fordring)));
            } else if tekst.contains("utbytte") && poster.len() == 1 && self.selskap.eierposter[poster[0]].eierandel.is_some() {
                let p = &self.selskap.eierposter[poster[0]];
                let andel = p.eierandel.unwrap_or(0);
                let grunn = if andel >= 2000 { tr!("Står i resultatet på linjen «Utbytte fra datterselskap og tilknyttet selskap», fordi du eier 20 % eller mer.") } else { tr!("Står i resultatet på linjen «Utbytte fra andre aksjer», fordi du eier under 20 %.") };
                mer = Some(if andel >= 2000 && !p.er_datter().unwrap_or(false) {
                    tr!("Teksten sier utbytte og navngir eierposten {selskap}. Utbytte fra en eierpost er finansinntekt. Eierandelen er 20 % eller mer, så selskapet er et tilknyttet selskap (regnskapsloven § 1-4), og utbyttet står på linjen «Utbytte fra datterselskap og tilknyttet selskap» i resultatet. Aksjene står på linjen «Investeringer i tilknyttet selskap» i balansen.", selskap = p.selskap)
                } else {
                    tr!("Teksten sier utbytte og navngir eierposten {selskap}. Utbytte fra en eierpost er finansinntekt.", selskap = p.selskap)
                });
                auto_utbytte = Some((format!("utbytte:{}", poster[0]), grunn));
            } else if tekst.contains("utbytte") || !poster.is_empty() {
                hjelp.push(tr!("Teksten tyder på utbytte eller oppgjør fra en eierpost, men Ekorn kan ikke se hvilken."));
            } else if tekst.contains("rente") && b.skatt_til_gode > 0 && belop >= b.skatt_til_gode && !har(&tekst, &["kreditrente", "innskuddsrente"]) {
                // Stor nok til å være tilbakebetalingen med renter, og teksten er ikke bankens
                // egen: den føres ikke som renter fra banken av seg selv.
                hjelp.push(tr!("Teksten sier renter, og selskapet har {til_gode} til gode hos Skatteetaten. Er dette skatten som kommer tilbake, med eller uten renter, velg svaret for det. Er det renter fra banken, velg renteinntekt.", til_gode = kr(b.skatt_til_gode)));
            } else if tekst.contains("rente") {
                auto = Some(("rente_inn", tr!("Renter inn på kontoen er renteinntekt fra banken.")));
            } else if har(&tekst, &["lån", "laan"]) && self.er_bare_eieren(&tekst) {
                auto = Some(("laan_inn", tr!("Teksten sier lån, og penger inn fra eier som lån føres som lån fra aksjonær.")));
            } else if self.gjelder_eier(&tekst) || har(&tekst, &["innskudd", "overføring", "overforing"]) {
                hjelp.push(tr!("Penger fra deg til selskapet er enten et lån, som selskapet skal betale tilbake, eller egenkapital, som du ikke får tilbake uten et nytt vedtak. Teksten i banken sier ikke hva som ble avtalt, så Ekorn gjetter ikke."));
                lov.extend(["bokfl 10".to_string(), "asl 10-1".to_string()]);
            } else {
                hjelp.push(tr!("Teksten sier ikke hvem pengene kom fra."));
            }
            alle.push(utenfor("annet_inn", &tr!("Noe annet"), &tr!("Andre inntekter enn utbytte, renter og salg av aksjer er utenfor et passivt holdingselskap. Året stopper, og en regnskapsfører må føre det.")));
        } else {
            tittel = tr!("Ut {belop} {dato}", belop = kr(belop), dato = dato_no(&l.dato));
            spm = tr!("{dato} gikk det ut {belop} med teksten «{tekst}». Hva er dette?", dato = dato_no(&l.dato), belop = kr(belop), tekst = l.beskrivelse);
            let kostnad = valg("kostnad", &tr!("En kostnad for selskapet (gebyr, regning)"), &tr!("Føres som «andre driftskostnader». Private kjøp er ikke en kostnad for selskapet."));
            if self.har_selskapslaan(b) {
                let laangiver = self.laangiver_navn(&tekst);
                alle.push(valg("selskapslaan_ned", &tr!("Nedbetaling av lånet fra {laangiver}", laangiver = laangiver.clone()), &tr!("Reduserer lånet fra selskapet. Verken resultat eller egenkapital endres.")));
                alle.push(valg("selskapslaan_rente", &tr!("Renter på lånet fra {laangiver}, betalt fra kontoen", laangiver), &if self.konsernlaan { tr!("Føres som «rentekostnad til foretak i samme konsern», og gir fradrag i skatten.") } else { tr!("Føres som «rentekostnader», og gir fradrag i skatten.") }));
            }
            if b.banklaan > 0 {
                alle.push(valg("banklaan_betalt", &tr!("Betaling på lånet i banken (terminbeløp, ekstra avdrag eller innfrielse)"), &tr!("Avdrag, renter og gebyrer er ett beløp her. Fordelingen føres ved årets slutt, fra årsoppgaven fra banken.")));
                if har(&tekst, &ORD_TERMIN) || har(&tekst, &["lån", "laan"]) {
                    hjelp.push(tr!("Selskapet har lån i banken ({laan}). Er dette et terminbeløp, et ekstra avdrag eller innfrielsen, velg betaling på lånet i banken. Ekorn gjetter ikke: teksten kan også gjelde et annet lån.", laan = kr(b.banklaan)));
                }
            } else if har(&tekst, &ORD_TERMIN) && !har(&tekst, &ORD_SKATT) {
                hjelp.push(tr!("Teksten tyder på en betaling på et lån, men selskapet har ikke noe lån i banken i regnskapet. Kom lånet inn på kontoen i år, velg «Lån fra banken» på den linjen først. Er lånet eldre enn det første året i Ekorn, skal det stå i åpningsbalansen i selskap.yaml (gjeld_til_kredittinstitusjoner)."));
            }
            let stor = belop > STOR_POST;
            if har(&tekst, &ORD_OFFENTLIG) {
                hjelp.push(tr!("Teksten tyder på en betaling til det offentlige. Er det selskapets skatt, velg det. Er det tvangsmulkt, forsinkelsesgebyr eller tilleggsskatt, velg kostnaden som ikke gir fradrag: fradrag gis for kostnader som er pådratt for å skaffe skattepliktig inntekt (skatteloven § 6-1), og en mulkt eller et gebyr for noe som kom for sent, er normalt ikke det. Er du i tvil, spør regnskapsfører."));
                lov.push("sktl 6-1".into());
            }
            if stor {
                hjelp.push(tr!("{belop} er en uvanlig stor post for et passivt holdingselskap. Se over at den hører hjemme i selskapet.", belop = kr(belop)));
            }
            if (tekst.contains("utbytte") || self.gjelder_eier(&tekst)) && !har(&tekst, &ORD_SKATT) {
                til_eier(&mut alle, &mut lov, &mut hjelp);
                // Penger til eieren selv er bare en kostnad når eieren har lagt ut for selskapet.
                alle.push(valg("kostnad", &tr!("Et utlegg: du betalte en regning for selskapet, og har kvitteringen"), &tr!("Føres som «andre driftskostnader», og regnskapsføreren får beskjed. Uten en kvittering er det ikke en kostnad.")));
                alle.push(utenfor("loenn", &tr!("Lønn, honorar eller annen betaling til deg"), &tr!("Lønn og honorar skal meldes til Skatteetaten og gir skattetrekk og arbeidsgiveravgift. Det er utenfor det Ekorn fører. Året stopper, og en regnskapsfører må føre det.")));
                if b.avsatt > 0 && b.laan > 0 {
                    hjelp.push(tr!("Selskapet har både avsatt utbytte og lån fra deg, så utbetalingen kan være begge deler. Utbytte er skattepliktig for deg og går i aksjonærregisteroppgaven. En nedbetaling av lån gjør ikke det."));
                } else if b.avsatt > 0 && belop <= b.avsatt && !(self.gjoer_opp_avsetningen(belop, b.avsatt, &l.dato) && !har(&tekst, &["tillegg", "ekstra"])) {
                    hjelp.push(tr!("Selskapet skylder {avsatt} av utbyttet som sto avsatt 01.01. Ekorn kan ikke se om utbetalingen er en del av det, eller et nytt utbytte vedtatt i år. Det nye skal i aksjonærregisteroppgaven med sin egen dato, så se etter i protokollen.", avsatt = kr(b.avsatt)));
                } else if b.avsatt > 0 && belop <= b.avsatt {
                    auto = Some(("avsetning", tr!("Penger ut til eier, opp til utestående avsatt utbytte, gjør opp avsetningen. Selskapet har ikke lån fra aksjonær.")));
                } else {
                    hjelp.push(tr!("Pengene gikk til deg, og ikke noe utbytte vedtatt i fjor dekker dem. Bare du vet hva utbetalingen er, så Ekorn gjetter ikke."));
                }
                // Er det vedtatt en tilbakebetaling av overkurs i året, kan utbetalingen være den.
                if let Some(t) = self.selskap.tilbakebetaling_i(aar_i(&l.dato)) {
                    auto = None;
                    hjelp.push(tr!("selskap.yaml har en tilbakebetaling av overkurs på {belop}, vedtatt {vedtatt}. Er utbetalingen en del av den, velg det: den er ikke utbytte.", belop = kr(t.belop), vedtatt = dato_no(&t.vedtatt)));
                    if tekst.contains("overkurs") {
                        tyder = Some(("overkurs_tilbake".into(), tr!("en tilbakebetaling av innbetalt overkurs")));
                    }
                }
            } else {
                alle.push(kostnad);
                alle.push(valg("kostnad_uten_fradrag", &tr!("En kostnad som ikke gir fradrag i skatten (tvangsmulkt, forsinkelsesgebyr, tilleggsskatt, bot, gave)"), &tr!("Føres som «andre driftskostnader» i regnskapet, og legges til igjen i skattemeldingen: skatten blir ikke lavere av den.")));
                alle.push(valg("debetrente", &tr!("Renter banken har belastet kontoen (overtrekk)"), &tr!("Føres som «rentekostnader».")));
                alle.push(valg("skatt", &tr!("Betaling av selskapets skatt til Skatteetaten"), &tr!("Gjør opp «betalbar skatt» i balansen. Det er ikke en ny kostnad.")));
                if b.skatt > 0 && belop > b.skatt {
                    let mut med_renter = valg(
                        "skatt_rente",
                        &tr!("Betaling av selskapets skatt, med renter Skatteetaten har lagt på"),
                        &tr!("{skatt} gjør opp «betalbar skatt» i balansen. Resten, {rente}, føres som «rentekostnader» og legges til igjen i skattemeldingen: renter på skatt gir ikke fradrag.", skatt = kr(b.skatt), rente = kr(belop - b.skatt)),
                    );
                    med_renter.felt.push(belopsfelt("renter", &tr!("Rentene, slik skatteoppgjøret viser dem")));
                    alle.push(med_renter);
                    let mut forsinket = valg(
                        "skatt_forsinket",
                        &tr!("Betaling av selskapets skatt etter forfall, med forsinkelsesrenter"),
                        &tr!("{skatt} gjør opp «betalbar skatt» i balansen. Forsinkelsesrentene føres som «rentekostnader», og gir fradrag i skatten. Er det noe igjen av {rente}, er det renter Skatteetaten har lagt på skatten, uten fradrag.", skatt = kr(b.skatt), rente = kr(belop - b.skatt)),
                    );
                    forsinket.felt.push(belopsfelt("forsinkelsesrenter", &tr!("Hvor mye av beløpet er forsinkelsesrenter?")));
                    forsinket.felt.push(Felt { valgfritt: true, ..belopsfelt("rentetillegg", &tr!("Renter Skatteetaten har lagt på skatten (rentetillegg), la stå tomt hvis ingen")) });
                    alle.push(forsinket);
                }
                // Skatten for fjoråret fastsatt høyere enn avsatt: det som manglet, er skattekostnad.
                if tilstand.skatt_ib > 0 && belop > b.skatt && (b.skatt_til_gode == 0 || tilstand.res.skatt_fastsatt == 0) {
                    let avsatt = kr(tilstand.skatt_ib + tilstand.res.skatt_fastsatt);
                    let forklaring = if b.skatt_til_gode > 0 {
                        tr!("Skatten var avsatt med {avsatt}, og selskapet har {til_gode} til gode hos Skatteetaten, som går mot økningen. Det skatten ble fastsatt høyere, er skattekostnad i år, og endrer ikke skattepliktig inntekt. Renter Skatteetaten har lagt på, føres som «rentekostnader» og gir ikke fradrag. Forsinkelsesrenter er også «rentekostnader», og gir fradrag.", avsatt, til_gode = kr(b.skatt_til_gode))
                    } else {
                        tr!("Skatten var avsatt med {avsatt}. Det den ble fastsatt høyere, er skattekostnad i år, og endrer ikke skattepliktig inntekt. Renter Skatteetaten har lagt på, føres som «rentekostnader» og gir ikke fradrag. Forsinkelsesrenter er også «rentekostnader», og gir fradrag.", avsatt)
                    };
                    let mut hoyere = valg("skatt_hoyere", &tr!("Betaling av skatt for {fjoraar}, som ble fastsatt høyere enn avsatt", fjoraar = aar_i(&l.dato) - 1), &forklaring);
                    hoyere.felt.push(belopsfelt("fastsatt", &tr!("Skatten for {fjoraar}, slik skatteoppgjøret viser den", fjoraar = aar_i(&l.dato) - 1)));
                    hoyere.felt.push(Felt { valgfritt: true, ..belopsfelt("renter", &tr!("Renter Skatteetaten har lagt på skatten (rentetillegg), la stå tomt hvis ingen")) });
                    hoyere.felt.push(Felt { valgfritt: true, ..belopsfelt("forsinkelsesrenter", &tr!("Forsinkelsesrenter fordi skatten ble betalt etter forfall, la stå tomt hvis ingen")) });
                    alle.push(hoyere);
                }
                if belop > b.skatt {
                    let forklaring = if b.skatt > 0 {
                        tr!("{skatt} gjør opp «betalbar skatt» i balansen. Resten, {rest}, har selskapet til gode hos Skatteetaten: det kommer tilbake etter skatteoppgjøret, og er ikke en kostnad.", skatt = kr(b.skatt), rest = kr(belop - b.skatt))
                    } else {
                        tr!("Selskapet har ingen betalbar skatt i balansen, så hele beløpet, {rest}, står til gode hos Skatteetaten til skatteoppgjøret. Det er ikke en kostnad.", rest = kr(belop))
                    };
                    alle.push(valg("skatt_forskudd", &tr!("Forskuddsskatt som er større enn skatten i balansen"), &forklaring));
                }
                alle.push(valg("rente_skatt", &tr!("Renter Skatteetaten har lagt på skatten (rentetillegg)"), &tr!("Føres som «rentekostnader» og legges til igjen i skattemeldingen: renter på skatt gir ikke fradrag.")));
                alle.push(valg("forsinkelsesrente", &tr!("Forsinkelsesrenter til Skatteetaten (skatten ble betalt etter forfall)"), &tr!("Føres som «rentekostnader», og gir fradrag i skatten.")));
                alle.push(valg("leverandor", &tr!("Betaling av en regning som sto ubetalt 31.12 i fjor"), &tr!("Gjør opp «leverandørgjeld». Kostnaden ble ført i fjor.")));
                if b.lev > 0 && belop > b.lev {
                    alle.push(valg(
                        "leverandor_mer",
                        &tr!("Betaling av en regning fra i fjor, som ble større enn det som sto ubetalt"),
                        &tr!("{lev} gjør opp «leverandørgjeld». Resten, {rest}, er en kostnad i år.", lev = kr(b.lev), rest = kr(belop - b.lev)),
                    ));
                }
                let mut kjop = valg("kjop", &tr!("Kjøp av aksjer i et annet selskap"), &tr!("Føres i balansen til kostpris. Det er ikke en kostnad."));
                kjop.felt = vec![aksjeslag()];
                alle.push(kjop);
                alle.push(utenfor("fond", &tr!("Kjøp av andeler i et fond"), &tr!("Andeler i et norsk aksjefond fører Ekorn når fila med kjøpene og salgene er lagt ved, som for en konto hos megler (ekorn foer <år> --megler <fil>). For andre fond gjelder fritaksmetoden bare aksjeandelen (skatteloven § 10-20), og den regner Ekorn ikke ut. Uten fila stopper året, og en regnskapsfører må føre det.")));
                let hos_megler = if self.megler {
                    tr!("Overføringen står ikke i fila fra megleren med samme beløp innen fem dager. Mangler den der, legg den inn i fila. Gjelder den en annen megler eller en annen konto, er det utenfor det Ekorn fører: året stopper, og en regnskapsfører må føre det.")
                } else {
                    tr!("Pengene er fortsatt selskapets, på en konto til hos megleren. Har selskapet aksjer i norske børsnoterte selskaper eller andeler i norske aksjefond der, fører Ekorn kontoen når fila med bevegelsene hos megleren er lagt ved (ekorn foer <år> --megler <fil>). Uten den stopper året, og en regnskapsfører må føre det.")
                };
                alle.push(utenfor("megler", &tr!("Penger flyttet til en konto hos Nordnet eller en annen megler"), &hos_megler));
                // Teksten navngir ikke eieren: valgene finnes, men forklaringen og lovene hører ikke til her.
                til_eier(&mut alle, &mut Vec::new(), &mut Vec::new());
                alle.push(utenfor("annet_ut", &tr!("Noe annet (renter til eier, utlån, forskuddsbetaling)"), &tr!("Utenfor det Ekorn fører. Året stopper, og en regnskapsfører må føre det.")));
                let gebyr = har(&tekst, &ORD_GEBYR);
                if har(&tekst, &ORD_LOENN) || (tekst.contains("styre") && tekst.contains("honorar")) {
                    let plass = alle.iter().position(|v| v.utenfor).unwrap_or(alle.len());
                    alle.insert(plass, utenfor("loenn_annen", &tr!("Lønn eller honorar til en person (for eksempel styrehonorar)"), &tr!("Lønn og honorar skal meldes til Skatteetaten og gir skattetrekk og arbeidsgiveravgift. Det er utenfor det Ekorn fører. Året stopper, og en regnskapsfører må føre det.")));
                    hjelp.push(tr!("Teksten tyder på lønn eller honorar til en person. Det er utenfor et passivt holdingselskap slik Ekorn fører det: velg lønn eller honorar, så stopper året. En regning fra et firma er en vanlig kostnad."));
                    tyder = Some(("loenn_annen".into(), tr!("lønn eller honorar til en person")));
                }
                if tekst.contains("rente") {
                    if har(&tekst, &["debetrente", "overtrekk"]) {
                        auto = Some(("debetrente", tr!("Renter banken belaster kontoen er rentekostnad.")));
                    } else if har(&tekst, &ORD_SKATT) {
                        hjelp.push(tr!("Renter Skatteetaten har lagt på skatten, er rentetillegg på restskatt som ikke ble betalt innen 31. mai året etter inntektsåret, eller renter fordi skatten er økt ved en endring. De er rentekostnad i regnskapet og gir ikke fradrag i skatten (skatteloven § 6-40 femte ledd). Renter fordi skatten ble betalt etter forfall (forsinkelsesrenter) er noe annet: de gir fradrag som andre renter, og har et eget svar. Skatteoppgjøret eller kravet fra Skatteetaten viser hva rentene er."));
                        lov.push("sktl 6-40".into());
                    } else {
                        hjelp.push(tr!("Renter ut kan være renter banken belaster kontoen, renter på et lån i banken, renter til eier, eller renter til Skatteetaten. Renter på lånet i banken er en del av betalingen på lånet. Renter til Skatteetaten har egne svar: renter Skatteetaten har lagt på skatten, gir ikke fradrag, og forsinkelsesrenter gir fradrag. Renter til eier er utenfor det Ekorn fører."));
                    }
                } else if har(&tekst, &ORD_SKATT) {
                    if tilstand.utfoer(&Hendelse::SkattBetalt { belop }).is_some() && !tekst.contains("forsink") {
                        auto = Some(("skatt", tr!("Betaling til Skatteetaten, innenfor betalbar skatt i balansen, gjør opp skattegjelden.")));
                    } else if b.skatt > 0 && belop > b.skatt {
                        hjelp.push(tr!(
                            "Betalingen er {mer} mer enn betalbar skatt i balansen ({skatt}). Restskatt som ikke er betalt innen 31. mai året etter inntektsåret, får rentetillegg (skattebetalingsloven § 11-5), og rentetillegget gir ikke fradrag i skatten (skatteloven § 6-40 femte ledd). Står {mer} som renter i skatteoppgjøret, velg skatten med renter. Ble skatten betalt etter forfall, er noe av beløpet forsinkelsesrenter, som gir fradrag: velg skatten med forsinkelsesrenter, og skriv hvor mye de er. Ble skatten fastsatt høyere enn avsatt, velg svaret for det.",
                            mer = kr(belop - b.skatt),
                            skatt = kr(b.skatt)
                        ));
                        lov.push("sktl 6-40".into());
                        hjelp.push(forskuddsskatt_hjelp());
                        if tilstand.skatt_ib > 0 && b.skatt_til_gode == 0 {
                            hjelp.push(fastsatt_hoyere_hjelp(aar_i(&l.dato) - 1));
                        }
                    } else {
                        hjelp.push(tr!("Betalingen til Skatteetaten kan ikke knyttes til betalbar skatt i balansen."));
                        // Svaret for forskuddsskatt finnes bare når betalingen er større enn skatten.
                        if belop > b.skatt {
                            hjelp.push(forskuddsskatt_hjelp());
                        }
                        if tilstand.skatt_ib > 0 && b.skatt_til_gode == 0 && belop > b.skatt {
                            hjelp.push(fastsatt_hoyere_hjelp(aar_i(&l.dato) - 1));
                        }
                    }
                } else if har(&tekst, &ORD_FOND) {
                    hjelp.push(tr!("Teksten tyder på et fond eller en konto hos en megler. Det er ikke kjøp av aksjer i et selskap, og skattlegges ikke likt."));
                } else if har_ord(&tekst, &ORD_GAVE_BOT) {
                    hjelp.push(tr!("Teksten tyder på en gave eller en bot. Det er en kostnad i regnskapet, men gir normalt ikke fradrag i skatten: fradrag gis for kostnader som er pådratt for å skaffe skattepliktig inntekt (skatteloven § 6-1). Velg kostnaden som ikke gir fradrag. Er du i tvil, spør regnskapsfører."));
                    lov.push("sktl 6-1".into());
                    tyder = Some(("kostnad_uten_fradrag".into(), tr!("en gave eller en bot, som normalt ikke gir fradrag")));
                } else if let Some(laan) = &laan_med_eierpost {
                    hjelp.push(laan.clone());
                    tyder = Some(("annet_ut".into(), tr!("et lån mellom selskapet og et selskap det eier aksjer i")));
                } else if sier_kjop(&tekst) || !poster.is_empty() {
                    hjelp.push(tr!("Teksten tyder på kjøp av aksjer. Husk å legge eierposten inn i selskap.yaml."));
                    if sier_kjop(&tekst) && (tekst.contains("aksje") || !poster.is_empty()) {
                        tyder = Some(("kjop".into(), tr!("kjøp av aksjer, som ikke er en kostnad og ikke gir fradrag")));
                    }
                } else if gebyr && !stor && !har(&tekst, &ORD_OFFENTLIG) && !(b.lev > 0 && belop == b.lev) {
                    auto = Some(("kostnad", tr!("Gebyr fra banken er en driftskostnad.")));
                } else if b.lev > 0 && belop <= b.lev {
                    hjelp.push(tr!("Selskapet hadde {lev} i ubetalte regninger 31.12 i fjor. Er dette betalingen av en av dem, er den ikke en ny kostnad.", lev = kr(b.lev)));
                }
                if b.lev > 0 && belop == b.lev && auto.is_none() && tyder.is_none() {
                    tyder = Some(("leverandor".into(), tr!("betaling av regningen som sto ubetalt 31.12 i fjor. Den ble en kostnad i fjor, og skal ikke trekkes fra to ganger")));
                }
                til_andre = true;
            }
        }
        // Lån selskapet har gitt et annet selskap. Navngir teksten låntakeren, står valgene
        // først, og Ekorn gjetter ikke.
        let (laantakere, navngitt) = self.laantakere_for(&tekst);
        let mut utlaan: Vec<Valg> = Vec::new();
        for i in &laantakere {
            let lt = &self.laantakere[*i];
            let (laantaker, linje) = (lt.navn.clone(), utlaanslinje(lt.kategori));
            if l.belop < 0 {
                utlaan.push(valg(&format!("utlaan:{i}"), &tr!("Lån til {laantaker}", laantaker), &tr!("Føres som «{linje}» i balansen. Selskapet har pengene til gode, og det er ikke en kostnad. Låneavtalen er bilaget.", linje)));
            } else {
                utlaan.push(valg(&format!("utlaan_ned:{i}"), &tr!("Nedbetaling av lånet til {laantaker}", laantaker = laantaker.clone()), &tr!("Reduserer «{linje}» i balansen. Det er ikke en inntekt.", linje)));
                utlaan.push(valg(&format!("utlaan_rente:{i}"), &tr!("Renter på lånet til {laantaker}", laantaker = laantaker.clone()), &tr!("Føres som renteinntekt, og er skattepliktig fullt ut.")));
                let mut delt = valg(&format!("utlaan_delt:{i}"), &tr!("Delt: noe er renter, resten er nedbetaling av lånet til {laantaker}", laantaker), &tr!("Føres som to linjer: rentene som renteinntekt, resten mot lånet."));
                delt.felt.push(belopsfelt("renter", &tr!("Hvor mye av beløpet er renter?")));
                utlaan.push(delt);
            }
        }
        if !utlaan.is_empty() {
            let plass = if navngitt { 0 } else { alle.iter().position(|v| v.utenfor).unwrap_or(alle.len()) };
            alle.splice(plass..plass, utlaan);
        }
        if navngitt {
            let navn = laantakere.iter().map(|i| self.laantakere[*i].navn.as_str()).collect::<Vec<_>>().join(", ");
            hjelp.push(tr!("Teksten navngir {laantaker}, som selskapet har lånt penger til. Låneavtalen viser hva betalingen var.", laantaker = navn));
            (auto, auto_utbytte, tyder) = (None, None, None);
        } else if l.belop > 0 && b.utlaan_i_alt() > 0 && auto.as_ref().is_some_and(|(id, _)| *id == "rente_inn") {
            hjelp.push(tr!("Selskapet har lånt ut penger, så renter inn på kontoen kan komme fra banken eller fra låntakeren. Ekorn gjetter ikke."));
            auto = None;
        }
        // En linje som navngir en långiver, kan være lån, nedbetaling eller renter: Ekorn gjetter ikke.
        if let Some(navn) = self.laangiver_i(&tekst) {
            hjelp.push(tr!("Teksten navngir {laangiver}, som har lånt selskapet penger. Låneavtalen og oppgaven fra långiveren viser hva betalingen var.", laangiver = navn));
            (auto, auto_utbytte, tyder) = (None, None, None);
        }
        for v in alle.iter_mut().filter(|v| !v.utenfor) {
            v.sperret = self.sperre(l, &v.id, tilstand);
        }
        let mut auto = auto.map(|(id, grunn)| (id.to_string(), grunn)).or(auto_utbytte);
        // En regel som modellen ikke tillater i denne tilstanden, blir et spørsmål.
        if auto.as_ref().is_some_and(|(id, _)| alle.iter().any(|v| v.id == *id && v.sperret.is_some())) {
            auto = None;
        }
        let mer = mer.filter(|_| auto.is_some());
        // Svarene som passer teksten, først.
        let utlaansvalg: Vec<String>;
        let mut passer: Vec<&str> = Vec::new();
        if til_andre {
            utlaansvalg = alle.iter().filter(|v| navngitt && v.id.starts_with("utlaan")).map(|v| v.id.clone()).collect();
            passer.extend(utlaansvalg.iter().map(String::as_str));
            if self.laangiver_i(&tekst).is_some() {
                passer.extend(["selskapslaan_ned", "selskapslaan_rente"]);
            }
            passer.extend(tyder.as_ref().map(|(id, _)| id.as_str()));
            if har(&tekst, &ORD_SKATT) {
                passer.extend(["skatt", "skatt_rente", "skatt_forsinket", "skatt_hoyere", "skatt_forskudd", "rente_skatt", "forsinkelsesrente", "kostnad_uten_fradrag"]);
            } else {
                if har(&tekst, &ORD_FOND) {
                    passer.extend(["fond", "megler"]);
                }
                if har(&tekst, &ORD_TERMIN) || har(&tekst, &["lån", "laan"]) {
                    passer.push("banklaan_betalt");
                }
                if tekst.contains("rente") {
                    passer.push("debetrente");
                }
                if har(&tekst, &ORD_OFFENTLIG) {
                    passer.push("kostnad_uten_fradrag");
                }
                if b.lev > 0 {
                    passer.push("leverandor");
                }
                passer.extend(["kostnad", "leverandor_mer", "banklaan_betalt", "kjop", "annet_ut"]);
            }
        }
        let vanlige = passer_foerst(&mut alle, &passer);
        Vurdering { auto, tyder, mer, spoersmaal: Spoersmaal { id: id.to_string(), gjelder: linje_gjelder(l), tittel, tekst: spm, hjelp, lov, valg: alle, vanlige, feil: None } }
    }
}
