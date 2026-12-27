//! Næringsspesifikasjonen (RF-1167) som sendes sammen med skattemeldingen. Portet fra
//! `wenche.naeringsspesifikasjon_xml` (MIT). Skjemaet ligger i `skjema/skattemelding/`.
//!
//! Summene som Skatteetaten også avleder selv, skrives uttrykkelig: uten dem melder
//! Skatteetaten avvik selv om valideringen ellers er i orden. Seksjonene bygges i
//! skjemaets rekkefølge, én funksjon per seksjon.

use super::aarsregnskap::heltall;
use super::config::{Aarsregnskap, Balanse, NaeringsPost, Resultatregnskap, SkattemeldingKonfig, NAERINGSKATEGORIER};
use super::skatt::{beregn_skatt, Skatteberegning};
use super::skattemelding::Skjema;
use super::xml::El;
use crate::tr;


type Poster = Vec<(String, Vec<(f64, String)>)>;

/// Kodefordelingen Ekorn bruker når configen ikke har sin egen.
pub(crate) fn standardposter(r: &Aarsregnskap, konfig: &SkattemeldingKonfig) -> Vec<NaeringsPost> {
    let (res, b) = (&r.resultat, &r.balanse);
    // Kodelista har egne koder for gjeld til personlige eiere: 2250 for den langsiktige og 2910
    // for den kortsiktige. Er en av eierne et selskap, er lånet fra aksjonær annen gjeld (2290
    // eller 2990), fordi Ekorn ikke vet om eieren er i samme konsern. SAF-T-fila følger samme
    // regel. Et kortsiktig lån fra aksjonær står i annen kortsiktig gjeld i balansen, og saldoen
    // på lånet står i tallgrunnlaget: det som ikke er langsiktig, er kortsiktig.
    let eier_kort = konfig.laan_fra_aksjonaer.map_or(0.0, |saldo| (saldo - b.laan_fra_aksjonaer).clamp(0.0, b.annen_kortsiktig_gjeld.max(0.0)));
    let (til_personer_lang, til_personer_kort) = if konfig.eiere_er_personer { (b.laan_fra_aksjonaer, eier_kort) } else { (0.0, 0.0) };
    // Lånet fra et selskap i samme konsern har også egne koder: 2260 når det er langsiktig,
    // og 2920 når det står i annen kortsiktig gjeld.
    let konsern = konfig.gjeld_til_foretak_i_samme_konsern.unwrap_or(0.0).max(0.0);
    let konsern_lang = konsern.min(b.andre_langsiktige_laan.max(0.0));
    let konsern_kort = (konsern - konsern_lang).min((b.annen_kortsiktig_gjeld - eier_kort).max(0.0));
    let post = |kategori: &str, kode: &str, beloep: f64| NaeringsPost { kategori: kategori.to_string(), kode: kode.to_string(), beloep };
    let poster = vec![
        post("salgsinntekt", "3200", res.salgsinntekter),
        post("annenDriftsinntekt", "3900", res.andre_driftsinntekter),
        post("loennskostnad", "5000", res.loennskostnader),
        post("annenDriftskostnad", "6000", res.avskrivninger),
        post("annenDriftskostnad", "7700", res.andre_driftskostnader),
        post("finansinntekt", "8090", res.sum_utbytte()),
        // Ekorns andre finansinntekter er bare renter fra banken: 8050 «Annen renteinntekt»,
        // samme kode som SAF-T-fila bruker for konto 8050. (Wenche bruker 8079.)
        post("finansinntekt", "8030", res.renteinntekt_fra_foretak_i_samme_konsern),
        post("finansinntekt", "8050", res.andre_finansinntekter),
        post("finansinntekt", "8074", res.gevinst_ved_realisasjon_av_aksjer),
        // Reversering av nedskrivning er annen finansinntekt, som i årsregnskapet.
        post("finansinntekt", "8079", res.reversering_av_nedskrivning),
        post("finanskostnad", "8130", res.rentekostnad_til_foretak_i_samme_konsern),
        post("finanskostnad", "8150", res.rentekostnader),
        post("finanskostnad", "8179", res.andre_finanskostnader),
        post("finanskostnad", "8174", res.tap_ved_realisasjon_av_aksjer),
        post("finanskostnad", "8115", res.nedskrivning_av_finansielle_eiendeler),
        // Betalbar skatt for seg, og endringen i utsatt skattefordel for seg: nedgang er 8321,
        // økning er 8322, som står med positivt beløp og trekker skattekostnaden ned. Det samme
        // gjelder fjorårets skatt fastsatt annerledes enn avsatt: for lite avsatt er 8323, og
        // for mye avsatt er 8324, som trekker ned.
        post("skattekostnad", "8300", res.skattekostnad - res.endring_utsatt_skattefordel - res.for_lite_avsatt_skatt),
        post("skattekostnad", if res.for_lite_avsatt_skatt >= 0.0 { "8323" } else { "8324" }, res.for_lite_avsatt_skatt.abs()),
        post("skattekostnad", if res.endring_utsatt_skattefordel >= 0.0 { "8321" } else { "8322" }, res.endring_utsatt_skattefordel.abs()),
        post("balanseverdiForAnleggsmiddel", "1070", b.utsatt_skattefordel),
        post("balanseverdiForAnleggsmiddel", "1313", b.aksjer_i_datterselskap),
        post("balanseverdiForAnleggsmiddel", "1320", b.laan_til_foretak_i_samme_konsern),
        post("balanseverdiForAnleggsmiddel", "1332", b.investeringer_i_tilknyttet_selskap),
        post("balanseverdiForAnleggsmiddel", "1340", b.laan_til_tilknyttet_selskap),
        post("balanseverdiForAnleggsmiddel", "1350", b.andre_aksjer),
        post("balanseverdiForAnleggsmiddel", "1390", b.langsiktige_fordringer),
        post("balanseverdiForOmloepsmiddel", "1570", b.kortsiktige_fordringer),
        post("balanseverdiForOmloepsmiddel", "1810", b.markedsbaserte_aksjer),
        // Innskuddet hos megleren står sammen med banken: hver kode kan bare stå én gang.
        post("balanseverdiForOmloepsmiddel", "1920", b.sum_bankinnskudd()),
        post("egenkapital", "2000", b.aksjekapital),
        post("egenkapital", "2020", b.overkursfond),
        post("egenkapital", if b.annen_egenkapital >= 0.0 { "2050" } else { "2080" }, b.annen_egenkapital.abs()),
        post("langsiktigGjeld", "2250", til_personer_lang),
        post("langsiktigGjeld", "2220", b.gjeld_til_kredittinstitusjoner),
        // Hver kode kan bare stå én gang, så et lån fra en eier som er et selskap står sammen
        // med lånet fra et annet selskap.
        post("langsiktigGjeld", "2260", konsern_lang),
        post("langsiktigGjeld", "2290", b.andre_langsiktige_laan - konsern_lang + b.laan_fra_aksjonaer - til_personer_lang),
        post("kortsiktigGjeld", "2400", b.leverandoergjeld),
        post("kortsiktigGjeld", "2500", b.betalbar_skatt),
        post("kortsiktigGjeld", "2600", b.skyldige_offentlige_avgifter),
        post("kortsiktigGjeld", "2800", b.avsatt_utbytte),
        post("kortsiktigGjeld", "2950", b.paaloepte_renter),
        post("kortsiktigGjeld", "2910", til_personer_kort),
        post("kortsiktigGjeld", "2920", konsern_kort),
        post("kortsiktigGjeld", "2990", b.annen_kortsiktig_gjeld - til_personer_kort - konsern_kort),
    ];
    poster.into_iter().filter(|p| p.beloep != 0.0).collect()
}

/// Postene per kategori. En egen kodefordeling i configen må summere til regnskapet.
fn poster_per_kategori(r: &Aarsregnskap, konfig: &SkattemeldingKonfig) -> Result<Poster, String> {
    let egne = !konfig.naeringsspesifikasjonsposter.is_empty();
    let poster = if egne { konfig.naeringsspesifikasjonsposter.clone() } else { standardposter(r, konfig) };
    let mut per: Poster = NAERINGSKATEGORIER.iter().map(|k| (k.to_string(), Vec::new())).collect();
    for p in poster {
        let plass = per.iter_mut().find(|(k, _)| *k == p.kategori).ok_or_else(|| tr!("Ukjent næringsspesifikasjonskategori: {kategori}", kategori = p.kategori))?;
        plass.1.push((p.beloep, p.kode));
    }
    if egne {
        let (res, b) = (&r.resultat, &r.balanse);
        let forventet = [
            ("salgsinntekt", res.salgsinntekter),
            ("annenDriftsinntekt", res.andre_driftsinntekter),
            ("loennskostnad", res.loennskostnader),
            ("annenDriftskostnad", res.avskrivninger + res.andre_driftskostnader),
            ("finansinntekt", res.sum_finansinntekter()),
            ("finanskostnad", res.sum_finanskostnader()),
            ("skattekostnad", res.skattekostnad),
            ("balanseverdiForAnleggsmiddel", b.sum_anleggsmidler()),
            ("balanseverdiForOmloepsmiddel", b.sum_omloepsmidler()),
            ("egenkapital", b.sum_egenkapital()),
            ("langsiktigGjeld", b.sum_langsiktig_gjeld()),
            ("kortsiktigGjeld", b.sum_kortsiktig_gjeld()),
        ];
        for (kategori, forventet_sum) in forventet {
            let i_kategori = &per.iter().find(|(k, _)| k == kategori).expect("alle kategoriene finnes").1;
            // Udekket tap (2080) står som positivt beløp, men trekker egenkapitalen ned. Det
            // samme gjør postene som trekker skattekostnaden ned (8322 og 8324).
            let trekkes_fra = |kode: &str| (kategori == "egenkapital" && kode == "2080") || (kategori == "skattekostnad" && ["8322", "8324"].contains(&kode));
            let faktisk = i_kategori.iter().fold(0.0, |sum, (beloep, kode)| sum + if trekkes_fra(kode) { -beloep.abs() } else { *beloep });
            if (faktisk - forventet_sum).abs() > 0.01 {
                let (faktisk, forventet) = (format!("{faktisk:.2}"), format!("{forventet_sum:.2}"));
                return Err(tr!("Næringsspesifikasjonens {kategori} summerer til {faktisk}, men regnskapet viser {forventet}.", kategori, faktisk, forventet));
            }
        }
    }
    // Avstemmingen over ser hele lista, også nullposter. De tas bort etterpå.
    for (_, liste) in &mut per {
        liste.retain(|(beloep, _)| *beloep != 0.0);
    }
    Ok(per)
}

fn i<'a>(poster: &'a Poster, kategori: &str) -> &'a [(f64, String)] {
    &poster.iter().find(|(k, _)| k == kategori).expect("alle kategoriene finnes").1
}

/// Hele kroner med to desimaler («123.00»), som skjemaets beløpstype krever.
fn beloep_tekst(verdi: f64) -> String {
    format!("{}.00", heltall(verdi))
}

/// `<tag><beloep><beloep>123.00</beloep></beloep></tag>`
fn beloep(parent: &mut El, tag: &str, verdi: f64) {
    parent.barn(tag).barn("beloep").tekst("beloep", beloep_tekst(verdi));
}

/// Én gruppe i resultatregnskapet. Skatteetaten krever at id er lik koden.
fn resultatgruppe(parent: &mut El, tag: &str, barn_tag: &str, poster: &[(f64, String)]) {
    if poster.is_empty() {
        return;
    }
    let gruppe = parent.barn(tag);
    for (verdi, kode) in poster {
        let el = gruppe.barn(barn_tag);
        beloep(el, "beloep", *verdi);
        el.tekst("id", kode.as_str());
        el.barn("type").tekst("resultatOgBalanseregnskapstype", kode.as_str());
    }
}

/// Én gruppe i balansen. Her står id foran beløpet.
fn balansegruppe(parent: &mut El, tag: &str, barn_tag: &str, poster: &[(f64, String)]) {
    if poster.is_empty() {
        return;
    }
    let gruppe = parent.barn(tag);
    for (verdi, kode) in poster {
        let el = gruppe.barn(barn_tag);
        el.tekst("id", kode.as_str());
        beloep(el, "beloep", *verdi);
        el.barn("type").tekst("resultatOgBalanseregnskapstype", kode.as_str());
    }
}

/// Det avrundingen til hele kroner høyst flytter mellom resultatet og egenkapitalen: hver post
/// rundes for seg, så summen av dem kan avvike noen få kroner fra endringen i egenkapitalen.
const AVRUNDING: i64 = 5;

/// Egenkapitalavstemmingen: (inngående EK, utgående EK, tillegg, fradrag). Inngående pluss
/// tillegg minus fradrag er alltid lik utgående. Det som ikke kan forklares, havner i
/// `annenPositivEndringIEgenkapital` eller `annenNegativEndringIEgenkapital`.
pub fn egenkapitalavstemming(r: &Aarsregnskap) -> (i64, i64, Vec<(&'static str, i64)>, Vec<(&'static str, i64)>) {
    let (b, fjor) = (&r.balanse, &r.fjor_balanse);
    let inngaaende = heltall(fjor.sum_egenkapital());
    let utgaaende = heltall(b.sum_egenkapital());
    let endring = utgaaende - inngaaende;
    let mut tillegg: Vec<(&'static str, i64)> = Vec::new();
    let mut fradrag: Vec<(&'static str, i64)> = Vec::new();

    // I første regnskapsår er økningen i innskutt egenkapital stiftelsesinnskuddet.
    // Selskapet oppgir tingdelen selv, resten er kontantinnskudd.
    let innskudd = heltall(b.aksjekapital + b.overkursfond) - heltall(fjor.aksjekapital + fjor.overkursfond);
    if r.er_foerste_regnskapsaar() {
        if innskudd > 0 {
            // Klemmes mot innskuddet, så det aldri rapporteres mer tinginnskudd enn innskudd.
            let ting = heltall(r.selskap.tinginnskudd_ved_stiftelse).max(0).min(innskudd);
            let kontant = innskudd - ting;
            if kontant > 0 {
                tillegg.push(("kontantinnskudd", kontant));
            }
            if ting > 0 {
                tillegg.push(("tinginnskudd", ting));
            }
        }
    } else {
        // Senere år: det aksjonærene betalte inn ved en kapitalforhøyelse registrert i året,
        // høyst det innskutt egenkapital har økt med.
        let kontant = heltall(r.innskutt_ved_kapitalforhoyelse).min(innskudd);
        if kontant > 0 {
            tillegg.push(("kontantinnskudd", kontant));
        }
        // Innbetalt overkurs som er betalt tilbake til aksjonærene, høyst det innskutt
        // egenkapital har falt med.
        let tilbakebetalt = heltall(r.overkurs_tilbakebetalt).min(-innskudd);
        if tilbakebetalt > 0 {
            fradrag.push(("nedsettelseAvAksjekapitalOgUtdelingAvOverkursKontanter", tilbakebetalt));
        }
    }

    let aarsresultat = heltall(r.resultat.aarsresultat());
    if aarsresultat > 0 {
        tillegg.push(("aaretsOverskudd", aarsresultat));
    } else if aarsresultat < 0 {
        fradrag.push(("aaretsUnderskudd", aarsresultat.abs()));
    }

    let forklart: i64 = tillegg.iter().map(|t| t.1).sum::<i64>() - fradrag.iter().map(|f| f.1).sum::<i64>();
    let annen = endring - forklart;
    if annen > 0 {
        tillegg.push(("annenPositivEndringIEgenkapital", annen));
    } else if annen < 0 {
        // Et utbytte forklarer høyst det egenkapitalen har falt med. Mangler det bare kronene
        // avrundingen av hver post gir, står utbyttet likevel med hele beløpet.
        let dekker = |rest: i64, belop: i64| if belop > rest && belop - rest <= AVRUNDING { belop } else { rest.min(belop) };
        let mut rest = annen.abs();
        // Årets avsetning reduserer egenkapitalen nå, og forklarer nedgangen først.
        let avsatt = dekker(rest, heltall(r.utbytte_foreslaatt).max(0));
        if avsatt > 0 {
            fradrag.push(("avsattEllerForventetUtbytte", avsatt));
        }
        rest -= avsatt;
        // En utbetaling som gjør opp en tidligere avsetning rører ikke egenkapitalen (SSV-5813).
        // Bare utbytte vedtatt i året uten avsetning er tilleggsutbytte, betalt eller ikke.
        let utbytte = if rest > 0 { dekker(rest, heltall(r.utbytte_uten_avsetning).max(0)) } else { 0 };
        if utbytte > 0 {
            fradrag.push(("tilleggsutbytte", utbytte));
        }
        rest -= utbytte;
        if rest > 0 {
            fradrag.push(("annenNegativEndringIEgenkapital", rest));
        } else if rest < 0 {
            tillegg.push(("annenPositivEndringIEgenkapital", -rest));
        }
    }
    (inngaaende, utgaaende, tillegg, fradrag)
}

fn resultatregnskap(rot: &mut El, res: &Resultatregnskap, poster: &Poster) {
    let rr = rot.barn("resultatregnskap");
    let di = rr.barn("driftsinntekt");
    if res.sum_driftsinntekter() != 0.0 {
        beloep(di, "sumDriftsinntekt", res.sum_driftsinntekter());
    }
    resultatgruppe(di, "salgsinntekt", "inntekt", i(poster, "salgsinntekt"));
    resultatgruppe(di, "annenDriftsinntekt", "inntekt", i(poster, "annenDriftsinntekt"));

    let dk = rr.barn("driftskostnad");
    if res.sum_driftskostnader() != 0.0 {
        beloep(dk, "sumDriftskostnad", res.sum_driftskostnader());
    }
    resultatgruppe(dk, "loennskostnad", "kostnad", i(poster, "loennskostnad"));
    resultatgruppe(dk, "annenDriftskostnad", "kostnad", i(poster, "annenDriftskostnad"));

    if res.sum_finansinntekter() != 0.0 {
        beloep(rr, "sumFinansinntekt", res.sum_finansinntekter());
    }
    if res.sum_finanskostnader() != 0.0 {
        beloep(rr, "sumFinanskostnad", res.sum_finanskostnader());
    }
    if res.skattekostnad != 0.0 {
        beloep(rr, "sumSkattekostnad", res.skattekostnad);
    }
    resultatgruppe(rr, "finansinntekt", "inntekt", i(poster, "finansinntekt"));
    resultatgruppe(rr, "finanskostnad", "kostnad", i(poster, "finanskostnad"));
    resultatgruppe(rr, "skattekostnad", "kostnad", i(poster, "skattekostnad"));
    if res.aarsresultat() != 0.0 {
        beloep(rr, "aarsresultat", res.aarsresultat());
    }
}

/// Rekkefølgen i gjeldOgEgenkapital er bundet av skjemaet. Til og med 2025: summene først
/// (langsiktig, kortsiktig, egenkapital), så postene. Fra 2026 står sumEgenkapital etter
/// egenkapitalpostene.
fn balanseregnskap(rot: &mut El, b: &Balanse, poster: &Poster, skjema: Skjema) {
    let br = rot.barn("balanseregnskap");
    let am = i(poster, "balanseverdiForAnleggsmiddel");
    if !am.is_empty() || b.sum_anleggsmidler() != 0.0 {
        let el = br.barn("anleggsmiddel");
        if b.sum_anleggsmidler() != 0.0 {
            beloep(el, "sumBalanseverdiForAnleggsmiddel", b.sum_anleggsmidler());
        }
        balansegruppe(el, "balanseverdiForAnleggsmiddel", "balanseverdi", am);
    }
    let om = i(poster, "balanseverdiForOmloepsmiddel");
    if !om.is_empty() || b.sum_omloepsmidler() != 0.0 {
        let el = br.barn("omloepsmiddel");
        if b.sum_omloepsmidler() != 0.0 {
            beloep(el, "sumBalanseverdiForOmloepsmiddel", b.sum_omloepsmidler());
        }
        balansegruppe(el, "balanseverdiForOmloepsmiddel", "balanseverdi", om);
    }
    let (lg, kg, ek) = (b.sum_langsiktig_gjeld(), b.sum_kortsiktig_gjeld(), b.sum_egenkapital());
    let gek = br.barn("gjeldOgEgenkapital");
    if lg != 0.0 {
        beloep(gek, "sumLangsiktigGjeld", lg);
    }
    if kg != 0.0 {
        beloep(gek, "sumKortsiktigGjeld", kg);
    }
    if ek != 0.0 && skjema == Skjema::Aar2025 {
        beloep(gek, "sumEgenkapital", ek);
    }
    balansegruppe(gek, "langsiktigGjeld", "gjeld", i(poster, "langsiktigGjeld"));
    balansegruppe(gek, "kortsiktigGjeld", "gjeld", i(poster, "kortsiktigGjeld"));
    balansegruppe(gek, "egenkapital", "kapital", i(poster, "egenkapital"));
    if ek != 0.0 && skjema == Skjema::Aar2026 {
        beloep(gek, "sumEgenkapital", ek);
    }

    if b.sum_eiendeler() != 0.0 {
        beloep(br, "sumBalanseverdiForEiendel", b.sum_eiendeler());
    }
    let gek_total = lg + kg + ek;
    if gek_total != 0.0 {
        beloep(br, "sumGjeldOgEgenkapital", gek_total);
    }
}

/// Skattemessig resultat er den skattepliktige inntekten fra skatteberegningen. Skrives også
/// når den er 0, så lenge det er poster i resultatregnskapet. Et helt hvilende selskap
/// utelater seksjonen.
fn beregnet_naeringsinntekt(rot: &mut El, res: &Resultatregnskap, beregning: &Skatteberegning) {
    let resultat = beregning.skattepliktig_inntekt_brutto;
    let har_poster = res.sum_driftsinntekter() != 0.0 || res.sum_driftskostnader() != 0.0 || res.sum_finansinntekter() != 0.0 || res.sum_finanskostnader() != 0.0 || res.skattekostnad != 0.0;
    if resultat == 0.0 && !har_poster {
        return;
    }
    let bni = rot.barn("beregnetNaeringsinntekt");
    let fordelt = bni.barn("fordeltBeregnetNaeringsinntektForUpersonligSkattepliktig");
    fordelt.tekst("id", "1");
    beloep(fordelt, "fordeltSkattemessigResultat", resultat);
    beloep(fordelt, "fordeltSkattemessigResultatEtterKorreksjon", resultat);
    beloep(bni, "skattemessigResultat", resultat);
}

/// Broen mellom regnskapet og skattegrunnlaget. Skatteetaten regner årsresultat pluss
/// tillegg minus fradrag og sammenligner med skattemessig resultat, så seksjonen må forklare
/// hele differansen: skattekostnaden (§ 6-1), fritatt utbytte med den skattepliktige delen
/// lagt til igjen, og gevinst og tap på aksjer (§ 2-38).
fn permanente_forskjeller(rot: &mut El, res: &Resultatregnskap, konfig: &SkattemeldingKonfig, beregning: &Skatteberegning, skjema: Skjema) {
    let mut tillegg: Vec<(&str, f64)> = Vec::new();
    let mut fradrag: Vec<(&str, f64)> = Vec::new();
    if res.skattekostnad > 0.0 {
        tillegg.push(("positivSkattekostnad", res.skattekostnad));
    } else if res.skattekostnad < 0.0 {
        fradrag.push(("negativSkattekostnad", res.skattekostnad.abs()));
    }
    let utbytte = res.sum_utbytte();
    if konfig.anvend_fritaksmetoden && utbytte > 0.0 {
        fradrag.push(("tilbakefoeringAvInntektsfoertUtbytte", utbytte));
        if beregning.skattepliktig_utbytte > 0.0 {
            tillegg.push(("skattepliktigDelAvUtbytterOgUtdelinger", beregning.skattepliktig_utbytte));
        }
    }
    if beregning.fritatt_gevinst_aksjer > 0.0 {
        fradrag.push(("regnskapsmessigGevinstVedRealisasjonAvFinansielleInstrumenter", beregning.fritatt_gevinst_aksjer));
    }
    if beregning.ikke_fradragsberettiget_tap_aksjer > 0.0 {
        tillegg.push(("regnskapsmessigTapVedRealisasjonAvFinansielleInstrumenter", beregning.ikke_fradragsberettiget_tap_aksjer));
    }
    // Tvangsmulkt, forsinkelsesgebyr, tilleggsskatt, bøter og gaver: kostnad i regnskapet,
    // uten fradrag i inntekten.
    if beregning.kostnader_uten_fradrag > 0.0 {
        tillegg.push(("ikkeFradragsberettigetKostnad", beregning.kostnader_uten_fradrag));
    }
    // Rentetillegg på restskatt og renter ved endring: rentekostnad i regnskapet, uten fradrag
    // i inntekten (skatteloven § 6-40 femte ledd).
    if beregning.rentekostnad_paa_skatt > 0.0 {
        tillegg.push(("rentekostnadPaaFastsattSkatt", beregning.rentekostnad_paa_skatt));
    }
    // Renter på skatt som er betalt tilbake etter skatteoppgjøret: inntekt i regnskapet, og
    // ikke skattepliktig inntekt (skatteloven § 5-60).
    if beregning.renteinntekt_paa_skatt > 0.0 {
        fradrag.push(("renteinntektPaaTilbakebetaltSkatt", beregning.renteinntekt_paa_skatt));
    }
    // Børsnoterte aksjer skrevet ned til markedsverdi: nedskrivningen gir ikke fradrag, og
    // reverseringen er ikke inntekt. Gevinst og tap er fritatt (§ 2-38), så forskjellen snur aldri.
    if res.nedskrivning_av_finansielle_eiendeler > 0.0 {
        tillegg.push(("regnskapsmessigNedskrivningPaaFinansielleInstrumenter", res.nedskrivning_av_finansielle_eiendeler));
    }
    if res.reversering_av_nedskrivning > 0.0 {
        fradrag.push(("reverseringAvRegnskapsmessigNedskrivningPaaFinansielleInstrumenter", res.reversering_av_nedskrivning));
    }
    if tillegg.is_empty() && fradrag.is_empty() {
        return;
    }
    let el = rot.barn("forskjellMellomRegnskapsmessigOgSkattemessigVerdi");
    let skriv = |el: &mut El, tagg: &str, liste: &[(&str, f64)]| {
        for (kode, verdi) in liste {
            let p = el.barn(tagg);
            p.tekst("id", *kode);
            p.barn("permanentForskjellstype").tekst("permanentForskjellstype", *kode);
            beloep(p, "beloep", *verdi);
        }
    };
    // Til og med 2025 står alle forskjellene samlet foran summene. Fra 2026 er de delt:
    // de som øker inntekten foran summene, de som reduserer den etter.
    match skjema {
        Skjema::Aar2025 => {
            skriv(el, "permanentForskjell", &tillegg);
            skriv(el, "permanentForskjell", &fradrag);
        }
        Skjema::Aar2026 => skriv(el, "inntektsoekendePermanentForskjell", &tillegg),
    }
    if !tillegg.is_empty() {
        beloep(el, "sumTilleggINaeringsinntekt", tillegg.iter().fold(0.0, |s, t| s + t.1));
    }
    if !fradrag.is_empty() {
        beloep(el, "sumFradragINaeringsinntekt", fradrag.iter().fold(0.0, |s, f| s + f.1));
    }
    if skjema == Skjema::Aar2026 {
        skriv(el, "inntektsreduserendePermanentForskjell", &fradrag);
    }
}

fn virksomhet(rot: &mut El, r: &Aarsregnskap) {
    let v = rot.barn("virksomhet");
    v.barn("regnskapspliktstype").tekst("regnskapspliktstype", "fullRegnskapsplikt");
    let periode = v.barn("regnskapsperiode");
    periode.barn("start").tekst("dato", r.periode_start().format("%Y-%m-%d").to_string());
    periode.barn("slutt").tekst("dato", r.periode_slutt().format("%Y-%m-%d").to_string());
    v.barn("virksomhetstype").tekst("virksomhetstype", "oevrigSelskap");
    v.barn("regeltypeForAarsregnskap").tekst("regeltypeForAarsregnskap", "regnskapslovensReglerForSmaaForetak");
}

fn egenkapitalavstemming_element(rot: &mut El, r: &Aarsregnskap) {
    let (inn, ut, tillegg, fradrag) = egenkapitalavstemming(r);
    if inn == 0 && ut == 0 && tillegg.is_empty() && fradrag.is_empty() {
        return;
    }
    let el = rot.barn("egenkapitalavstemming");
    beloep(el, "inngaaendeEgenkapital", inn as f64);
    if !tillegg.is_empty() {
        beloep(el, "sumTilleggIEgenkapital", tillegg.iter().map(|t| t.1).sum::<i64>() as f64);
    }
    if !fradrag.is_empty() {
        beloep(el, "sumFradragIEgenkapital", fradrag.iter().map(|f| f.1).sum::<i64>() as f64);
    }
    for (kode, verdi) in tillegg.iter().chain(&fradrag) {
        let e = el.barn("egenkapitalendring");
        e.tekst("id", *kode);
        e.barn("egenkapitalendringstype").tekst("egenkapitalendringstype", *kode);
        beloep(e, "beloep", *verdi as f64);
    }
    beloep(el, "utgaaendeEgenkapital", ut as f64);
}

/// Saldoen 31.12 på lånet fra aksjonær, når selskapet hadde et slikt lån i året. Et kortsiktig
/// lån står under annen kortsiktig gjeld i balansen, så saldoen kommer fra tallgrunnlaget.
pub(super) fn laan_fra_aksjonaer(b: &Balanse, konfig: &SkattemeldingKonfig) -> Option<f64> {
    konfig.laan_fra_aksjonaer.or((b.laan_fra_aksjonaer > 0.0).then_some(b.laan_fra_aksjonaer))
}

/// Om selskapet og aksjonærene har hatt ytelser mellom seg som skattemeldingen skal ha med.
pub(super) fn har_ytelse(r: &Aarsregnskap, konfig: &SkattemeldingKonfig) -> bool {
    laan_fra_aksjonaer(&r.balanse, konfig).is_some() || heltall(r.utbytte_vedtatt) > 0
}

/// Utbytte vedtatt i året er en ytelse fra selskapet til aksjonærene, og et lån fra aksjonær er
/// en ytelse den andre veien. Begge må spesifiseres.
fn andre_forhold(rot: &mut El, r: &Aarsregnskap, konfig: &SkattemeldingKonfig) {
    if !har_ytelse(r, konfig) {
        return;
    }
    let forhold = rot.barn("andreForhold");
    let vedtatt = heltall(r.utbytte_vedtatt);
    if vedtatt > 0 {
        forhold.barn("ytelseFraSelskapEllerSelskapetsDatterselskap").tekst("totaltUtdeltUtbytteVedUtgangAvInntektsaar", vedtatt.to_string());
    }
    if let Some(saldo) = laan_fra_aksjonaer(&r.balanse, konfig) {
        forhold.barn("ytelseFraAksjonaerDeltakerEllerNaerstaaende").barn("laan").tekst("laanesaldoVedUtgangAvInntektsaar", heltall(saldo).to_string());
    }
}

/// Næringsspesifikasjonen som XML. `partsnummer` er Skatteetatens interne nummer for
/// selskapet, fra den forhåndsutfylte skattemeldingen. Feiler når en egen kodefordeling i
/// configen ikke summerer til regnskapet.
pub fn generer(r: &Aarsregnskap, partsnummer: u64, konfig: &SkattemeldingKonfig, skjema: Skjema) -> Result<String, String> {
    let beregning = beregn_skatt(&r.resultat, konfig);
    let poster = poster_per_kategori(r, konfig)?;
    let mut rot = El::rot("naeringsspesifikasjon", skjema.ns_naeringsspesifikasjon());
    rot.tekst("partsreferanse", partsnummer.to_string());
    rot.tekst("inntektsaar", r.regnskapsaar.to_string());
    resultatregnskap(&mut rot, &r.resultat, &poster);
    balanseregnskap(&mut rot, &r.balanse, &poster, skjema);
    beregnet_naeringsinntekt(&mut rot, &r.resultat, &beregning);
    permanente_forskjeller(&mut rot, &r.resultat, konfig, &beregning, skjema);
    virksomhet(&mut rot, r);
    egenkapitalavstemming_element(&mut rot, r);
    andre_forhold(&mut rot, r, konfig);
    // Ekorn fører selskaper uten revisor.
    rot.tekst("skalBekreftesAvRevisor", "false");
    Ok(rot.skriv())
}
