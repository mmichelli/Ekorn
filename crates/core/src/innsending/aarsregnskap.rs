//! Årsregnskapet til Regnskapsregisteret: hovedskjema (RR-0002) og underskjema
//! (RR-0002U), med Brønnøysunds orid-verdier. Portet fra `wenche.brg_xml` og
//! `wenche.aarsregnskap` (MIT).

use chrono::Datelike;

use super::config::{Aarsregnskap, Balanse, Resultatregnskap};
use crate::tr;

/// Navnet systemet oppgir til Brønnøysund.
const SYSTEMNAVN: &str = "Ekorn";

/// Beløp i hele kroner. Halve rundes til nærmeste partall, som i Wenche (Pythons `round`).
pub fn heltall(verdi: f64) -> i64 {
    verdi.round_ties_even() as i64
}

use super::xml::tekst as t;

/// En tilfeldig UUID (versjon 4) til `altinnRowId`.
pub fn ny_rad_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

/// «1,234.50», som Pythons `{:,.2f}`.
fn nok(v: f64, fortegn: bool) -> String {
    let avrundet = format!("{:.2}", v.abs());
    let (hele, des) = avrundet.split_once('.').unwrap_or((&avrundet, "00"));
    let mut ut = String::new();
    for (i, c) in hele.chars().enumerate() {
        if i > 0 && (hele.len() - i) % 3 == 0 {
            ut.push(',');
        }
        ut.push(c);
    }
    format!("{}{ut}.{des}", if v < 0.0 { "-" } else if fortegn { "+" } else { "" })
}

pub fn hovedskjema(r: &Aarsregnskap, i_dag: &str) -> String {
    let s = &r.selskap;
    // Den som fastsetter regnskapet: daglig leder om den finnes, ellers styrelederen.
    let signatar = if s.daglig_leder.is_empty() { &s.styreleder } else { &s.daglig_leder };
    let morselskap = if r.balanse.aksjer_i_datterselskap > 0.0 { "ja" } else { "nei" };
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<melding xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
         xmlns:xsd="http://www.w3.org/2001/XMLSchema"
         xmlns="http://schema.brreg.no/regnsys/aarsregnskap_vanlig"
         dataFormatId="1266"
         dataFormatVersion="51820"
         tjenestehandling="aarsregnskap_vanlig"
         tjeneste="regnskap">
  <Innsender>
    <enhet>
      <organisasjonsnummer orid="18">{org}</organisasjonsnummer>
      <organisasjonsform orid="756">AS</organisasjonsform>
      <navn orid="1">{navn}</navn>
    </enhet>
    <opplysningerInnsending>
      <noteMaskinellBehandling orid="37499">10</noteMaskinellBehandling>
      <systemNavn orid="39007">{SYSTEMNAVN}</systemNavn>
    </opplysningerInnsending>
  </Innsender>
  <Skjemainnhold>
    <regnskapsperiode>
      <regnskapsaar orid="17102">{aar}</regnskapsaar>
      <regnskapsstart orid="17103">{start}</regnskapsstart>
      <regnskapsslutt orid="17104">{slutt}</regnskapsslutt>
    </regnskapsperiode>
    <konsern>
      <morselskap orid="4168">{morselskap}</morselskap>
      <konsernregnskap orid="25943">nei</konsernregnskap>
    </konsern>
    <regnskapsprinsipper>
      <smaaForetak orid="8079">ja</smaaForetak>
      <regnskapsreglerSelskap orid="25021">nei</regnskapsreglerSelskap>
      <forenkletIFRS orid="36639">nei</forenkletIFRS>
    </regnskapsprinsipper>
    <fastsettelse>
      <fastsettelsedato orid="17105">{i_dag}</fastsettelsedato>
      <bekreftendeSelskapsrepresentant orid="19023">{signatar}</bekreftendeSelskapsrepresentant>
    </fastsettelse>
    <revisjonRegnskapsfoerer>
      <aarsregnskapIkkeRevideres orid="34669">ja</aarsregnskapIkkeRevideres>
      <aarsregnskapUtarbeidetAutorisertRegnskapsfoerer orid="34670">nei</aarsregnskapUtarbeidetAutorisertRegnskapsfoerer>
      <tjenestebistandEksternAutorisertRegnskapsfoerer orid="34671">nei</tjenestebistandEksternAutorisertRegnskapsfoerer>
    </revisjonRegnskapsfoerer>
    <aarsberetning/>
  </Skjemainnhold>
</melding>"#,
        org = t(&s.org_nummer),
        navn = t(&s.navn),
        aar = r.regnskapsaar,
        start = r.periode_start(),
        slutt = r.periode_slutt(),
        signatar = t(signatar),
    )
}

/// Skriver linjene i underskjemaet. Holder på generatoren for radnumre.
struct Linjer<'a> {
    rad_id: &'a mut dyn FnMut() -> String,
}

impl Linjer<'_> {
    /// Linje som kan gjentas: med altinnRowId og beskrivelse. Utelates når begge år er 0.
    fn linje(&mut self, tag: &str, verdi: f64, besk: &str, orid_besk: &str, orid_aarets: &str, orid_fjor: &str, fjor: f64) -> String {
        let (iv, ifv) = (heltall(verdi), heltall(fjor));
        if iv == 0 && ifv == 0 {
            return String::new();
        }
        format!(r#"<{tag} altinnRowId="{}"><beskrivelse orid="{orid_besk}">{besk}</beskrivelse><aarets orid="{orid_aarets}">{iv}</aarets><fjoraarets orid="{orid_fjor}">{ifv}</fjoraarets></{tag}>"#, (self.rad_id)())
    }
}

/// Linje som bare kan forekomme én gang: uten altinnRowId og beskrivelse. Utelates når begge år er 0.
fn enkel(tag: &str, verdi: f64, orid_aarets: &str, orid_fjor: &str, fjor: f64) -> String {
    let (iv, ifv) = (heltall(verdi), heltall(fjor));
    if iv == 0 && ifv == 0 {
        return String::new();
    }
    format!(r#"<{tag}><aarets orid="{orid_aarets}">{iv}</aarets><fjoraarets orid="{orid_fjor}">{ifv}</fjoraarets></{tag}>"#)
}

/// Flere linjer på samme plass i skjemaet, hver på sin linje. De som er utelatt, tar ingen plass.
fn flere(linjer: &[String]) -> String {
    linjer.iter().filter(|l| !l.is_empty()).map(String::as_str).collect::<Vec<_>>().join("\n        ")
}

/// Sum- og resultatlinje. Sendes alltid, også når begge verdiene er 0.
fn sum(tag: &str, verdi: f64, orid_aarets: &str, orid_fjor: &str, fjor: f64) -> String {
    format!(r#"<{tag}><aarets orid="{orid_aarets}">{}</aarets><fjoraarets orid="{orid_fjor}">{}</fjoraarets></{tag}>"#, heltall(verdi), heltall(fjor))
}

fn resultat_xml(l: &mut Linjer, r: &Resultatregnskap, f: &Resultatregnskap) -> String {
    // Gevinst ved realisasjon er en annen finansinntekt på egen linje. Tap står sammen med andre finanskostnader.
    let andre_fk = r.andre_finanskostnader + r.tap_ved_realisasjon_av_aksjer;
    let f_andre_fk = f.andre_finanskostnader + f.tap_ved_realisasjon_av_aksjer;
    let d = [
        sum("driftsresultat", r.driftsresultat(), "146", "7026", f.driftsresultat()),
        l.linje("salgsinntekt", r.salgsinntekter, "Salgsinntekter", "28998", "1340", "7965", f.salgsinntekter),
        l.linje("driftsinntekt", r.andre_driftsinntekter, "Andre driftsinntekter", "28999", "7709", "7966", f.andre_driftsinntekter),
        sum("driftsinntektSum", r.sum_driftsinntekter(), "72", "6972", f.sum_driftsinntekter()),
        l.linje("loennskostnad", r.loennskostnader, "Lønnskostnader", "29001", "81", "6979", f.loennskostnader),
        l.linje("avskrivning", r.avskrivninger, "Avskrivninger", "29002", "2139", "10181", f.avskrivninger),
        l.linje("annenDriftskostnad", r.andre_driftskostnader, "Andre driftskostnader", "29003", "82", "7023", f.andre_driftskostnader),
        sum("sumDriftskostnad", r.sum_driftskostnader(), "17126", "17127", f.sum_driftskostnader()),
        sum("nettoFinans", r.sum_finansinntekter() - r.sum_finanskostnader(), "158", "7999", f.sum_finansinntekter() - f.sum_finanskostnader()),
        l.linje("investeringDatterforetakTilknyttetSelskap", r.utbytte_fra_datterselskap, "Utbytte fra datterselskap og tilknyttet selskap", "29004", "27934", "27935", f.utbytte_fra_datterselskap),
        l.linje("andreInvesteringer", r.utbytte_fra_andre_aksjer, "Utbytte fra andre aksjer", "29005", "27936", "27937", f.utbytte_fra_andre_aksjer),
        flere(&[
            enkel("renteinntektSammeKonsern", r.renteinntekt_fra_foretak_i_samme_konsern, "149", "7029", f.renteinntekt_fra_foretak_i_samme_konsern),
            enkel("annenRenteinntekt", r.andre_finansinntekter, "150", "7030", f.andre_finansinntekter),
        ]),
        flere(&[
            l.linje("annenFinansinntekt", r.gevinst_ved_realisasjon_av_aksjer, "Gevinst ved realisasjon av aksjer", "29006", "152", "7032", f.gevinst_ved_realisasjon_av_aksjer),
            l.linje("annenFinansinntekt", r.reversering_av_nedskrivning, "Reversering av nedskrivning av finansielle eiendeler", "29006", "152", "7032", f.reversering_av_nedskrivning),
        ]),
        sum("sumFinansinntekter", r.sum_finansinntekter(), "153", "7993", f.sum_finansinntekter()),
        flere(&[
            l.linje("nedskrivningFinansielleEiendeler", r.nedskrivning_av_finansielle_eiendeler, "Nedskrivning av finansielle eiendeler", "29010", "7035", "7036", f.nedskrivning_av_finansielle_eiendeler),
            // «Rentekostnad» i skjemaet er renter til foretak i samme konsern (regnskapsloven
            // § 6-1 nr. 17), og «annen rentekostnad» er resten.
            enkel("rentekostnad", r.rentekostnad_til_foretak_i_samme_konsern, "7037", "7038", f.rentekostnad_til_foretak_i_samme_konsern),
            enkel("annenRentekostnad", r.rentekostnader, "2216", "7039", f.rentekostnader),
        ]),
        l.linje("annenFinanskostnad", andre_fk, "Andre finanskostnader", "29011", "156", "7041", f_andre_fk),
        sum("sumFinanskostnader", r.sum_finanskostnader(), "17130", "17131", f.sum_finanskostnader()),
        sum("resultatFoerSkattekostnad", r.resultat_foer_skatt(), "167", "7042", f.resultat_foer_skatt()),
        l.linje("skattekostnad", r.skattekostnad, "Skattekostnad på ordinært resultat", "29013", "11835", "11836", f.skattekostnad),
        sum("aarsresultat", r.aarsresultat(), "172", "7054", f.aarsresultat()),
        sum("sumOverfoeringerOgDisponeringer", r.aarsresultat(), "7071", "7072", f.aarsresultat()),
    ];
    format!(
        "
    <resultatregnskapDriftsresultat>
      {}
      <inntekt>
        {}
        {}
        {}
      </inntekt>
      <kostnad>
        {}
        {}
        {}
        {}
      </kostnad>
    </resultatregnskapDriftsresultat>

    <resultatregnskapFinansinntekt>
      {}
      <finansinntekt>
        {}
        {}
        {}
        {}
        {}
      </finansinntekt>
      <finanskostnad>
        {}
        {}
        {}
      </finanskostnad>
    </resultatregnskapFinansinntekt>

    <resultatregnskapResultat>
      <resultat>
        {}
        {}
        {}
      </resultat>
      <overfoeringer>
        {}
      </overfoeringer>
    </resultatregnskapResultat>
",
        d[0], d[1], d[2], d[3], d[4], d[5], d[6], d[7], d[8], d[9], d[10], d[11], d[12], d[13], d[14], d[15], d[16], d[17], d[18], d[19], d[20]
    )
}

fn eiendeler_xml(l: &mut Linjer, b: &Balanse, f: &Balanse) -> String {
    let d = [
        sum("sumEiendeler", b.sum_eiendeler(), "219", "7127", f.sum_eiendeler()),
        sum("sumAnleggsmidler", b.sum_anleggsmidler(), "217", "7108", f.sum_anleggsmidler()),
        flere(&[
            sum("investeringDatterselskap", b.aksjer_i_datterselskap, "9686", "10289", f.aksjer_i_datterselskap),
            enkel("laanForetakSammeKonsern", b.laan_til_foretak_i_samme_konsern, "6500", "7093", f.laan_til_foretak_i_samme_konsern),
        ]),
        flere(&[
            enkel("investeringTilknyttetSelskap", b.investeringer_i_tilknyttet_selskap, "7726", "8013", f.investeringer_i_tilknyttet_selskap),
            enkel("laanTilknyttetSelskapFelleskontrollertVirksomhet", b.laan_til_tilknyttet_selskap, "7098", "7099", f.laan_til_tilknyttet_selskap),
        ]),
        l.linje("investeringAksjerAndeler", b.andre_aksjer, "Andre aksjer", "29024", "7100", "7101", f.andre_aksjer),
        l.linje("annenFordring", b.langsiktige_fordringer, "Andre langsiktige fordringer", "29025", "203", "27585", f.langsiktige_fordringer),
        sum("sumFinansielleAnleggsmidler", b.sum_finansielle_anleggsmidler(), "5267", "8014", f.sum_finansielle_anleggsmidler()),
        sum("sumOmloepsmidler", b.sum_omloepsmidler(), "194", "7126", f.sum_omloepsmidler()),
        l.linje("andreFordringer", b.kortsiktige_fordringer, "Kortsiktige fordringer", "29028", "282", "7112", f.kortsiktige_fordringer),
        sum("sumFordringer", b.kortsiktige_fordringer, "80", "8015", f.kortsiktige_fordringer),
        flere(&[
            l.linje("bankinnskuddKontanter", b.bankinnskudd, "Bankinnskudd", "29031", "786", "8019", f.bankinnskudd),
            l.linje("bankinnskuddKontanter", b.innskudd_hos_megler, "Innskudd hos megler", "29031", "786", "8019", f.innskudd_hos_megler),
        ]),
        sum("sumBankinnskuddKontanter", b.sum_bankinnskudd(), "29042", "29043", f.sum_bankinnskudd()),
    ];
    // Børsnoterte aksjer er omløpsmidler: «Investeringer», foran bankinnskuddene. Gruppen er
    // bare med når selskapet har eller hadde slike aksjer.
    let aksjer = enkel("markedsbaserteAksjer", b.markedsbaserte_aksjer, "7117", "7118", f.markedsbaserte_aksjer);
    let investering = match aksjer.is_empty() {
        true => String::new(),
        false => format!("<investering>\n            {aksjer}\n            {}\n          </investering>\n          ", sum("sumInvesteringer", b.markedsbaserte_aksjer, "6601", "8018", f.markedsbaserte_aksjer)),
    };
    // Utsatt skattefordel er en immateriell eiendel, foran de finansielle anleggsmidlene.
    // Gruppen er bare med når selskapet har eller hadde en.
    let skattefordel = enkel("utsattSkattefordel", b.utsatt_skattefordel, "202", "7076", f.utsatt_skattefordel);
    let immaterielle = match skattefordel.is_empty() {
        true => String::new(),
        false => format!(
            "<immaterielleEiendelerVarigeDriftsmidler>\n          <immaterielleEiendeler>\n            {skattefordel}\n            {}\n          </immaterielleEiendeler>\n        </immaterielleEiendelerVarigeDriftsmidler>\n        ",
            sum("sumImmaterielleEiendeler", b.utsatt_skattefordel, "2400", "8006", f.utsatt_skattefordel)
        ),
    };
    format!(
        "
    <balanseAnleggsmidlerOmloepsmidler>
      {}
      <balanseAnleggsmidler>
        {}
        {immaterielle}<balanseFinansielleAnleggsmidler>
          {}
          {}{}
          {}
          {}
        </balanseFinansielleAnleggsmidler>
      </balanseAnleggsmidler>
      <balanseOmloepsmidler>
        {}
        <balanseOmloepsmidlerVarerFordringer>
          <fordringer>
            {}
            {}
          </fordringer>
        </balanseOmloepsmidlerVarerFordringer>
        <balanseOmloepsmidlerInvesteringerBankinnskuddKontanter>
          {investering}<bankinnskuddKontanter>
            {}
            {}
          </bankinnskuddKontanter>
        </balanseOmloepsmidlerInvesteringerBankinnskuddKontanter>
      </balanseOmloepsmidler>
    </balanseAnleggsmidlerOmloepsmidler>
",
        d[0], d[1], d[2], d[3], d[4], d[5], d[6], d[7], d[8], d[9], d[10], d[11]
    )
}

fn egenkapital_og_gjeld_xml(l: &mut Linjer, b: &Balanse, f: &Balanse) -> String {
    let gjeld = |x: &Balanse| x.sum_langsiktig_gjeld() + x.sum_kortsiktig_gjeld();
    let d = [
        sum("sumEgenkapitalGjeld", b.sum_egenkapital_og_gjeld(), "251", "7185", f.sum_egenkapital_og_gjeld()),
        l.linje("selskapskapital", b.aksjekapital, "Aksjekapital", "29032", "20488", "20489", f.aksjekapital),
        enkel("overkursfond", b.overkursfond, "2585", "7135", f.overkursfond),
        sum("sumInnskuttEgenkapital", b.aksjekapital + b.overkursfond, "3730", "9984", f.aksjekapital + f.overkursfond),
        l.linje("annenEgenkapital", b.annen_egenkapital, "Annen egenkapital", "29034", "3274", "7140", f.annen_egenkapital),
        sum("sumOpptjentEgenkapital", b.annen_egenkapital, "9702", "9985", f.annen_egenkapital),
        sum("sumEgenkapital", b.sum_egenkapital(), "250", "7142", f.sum_egenkapital()),
        sum("sumGjeld", gjeld(b), "1119", "7184", gjeld(f)),
        sum("sumLangsiktigGjeld", b.sum_langsiktig_gjeld(), "86", "7156", f.sum_langsiktig_gjeld()),
        foran(enkel("gjeldKredittinstitusjoner", b.gjeld_til_kredittinstitusjoner, "7150", "7151", f.gjeld_til_kredittinstitusjoner), l.linje("oevrigLangsiktigGjeld", b.laan_fra_aksjonaer, "Lån fra aksjonær", "29036", "242", "7155", f.laan_fra_aksjonaer), 12),
        l.linje("oevrigLangsiktigGjeld", b.andre_langsiktige_laan, "Andre langsiktige lån", "29036", "242", "7155", f.andre_langsiktige_laan),
        sum("sumAnnenLangsiktigGjeld", b.sum_langsiktig_gjeld(), "25019", "25020", f.sum_langsiktig_gjeld()),
        enkel("leverandoergjeld", b.leverandoergjeld, "220", "7162", f.leverandoergjeld),
        l.linje("betalbarSkatt", b.betalbar_skatt, "Betalbar skatt", "29038", "2483", "10293", f.betalbar_skatt),
        l.linje("skyldigeOffentligeAvgifter", b.skyldige_offentlige_avgifter, "Skyldige offentlige avgifter", "29039", "225", "7170", f.skyldige_offentlige_avgifter),
        enkel("utbytte", b.avsatt_utbytte, "235", "7171", f.avsatt_utbytte),
        // Skjemaet har ingen egen linje for påløpte renter: de er annen kortsiktig gjeld.
        foran(l.linje("annenKortsiktigGjeld", b.paaloepte_renter, "Påløpte renter", "29040", "236", "7182", f.paaloepte_renter), l.linje("annenKortsiktigGjeld", b.annen_kortsiktig_gjeld, "Annen kortsiktig gjeld", "29040", "236", "7182", f.annen_kortsiktig_gjeld), 10),
        sum("sumKortsiktigGjeld", b.sum_kortsiktig_gjeld(), "85", "7183", f.sum_kortsiktig_gjeld()),
    ];
    // «opptjentEgenkaiptal» er elementnavnet i Brønnøysunds skjema, med skrivefeilen.
    format!(
        "
    <balanseEgenkapitalGjeld>
      {}
      <balanseEgenkapitalInnskuttOpptjentEgenkapital>
        <innskuttEgenkapital>
          {}
          {}
          {}
        </innskuttEgenkapital>
        <opptjentEgenkaiptal>
          {}
          {}
          {}
        </opptjentEgenkaiptal>
      </balanseEgenkapitalInnskuttOpptjentEgenkapital>
      <balanseGjeldOversikt>
        {}
        <balanseGjeldAvsetningerForpliktelserAnnenLangsiktigGjeld>
          {}
          <annenLangsiktigGjeld>
            {}
            {}
            {}
          </annenLangsiktigGjeld>
        </balanseGjeldAvsetningerForpliktelserAnnenLangsiktigGjeld>
        <balanseKortsiktigGjeld>
          {}
          {}
          {}
          {}
          {}
          {}
        </balanseKortsiktigGjeld>
      </balanseGjeldOversikt>
    </balanseEgenkapitalGjeld>
",
        d[0], d[1], d[2], d[3], d[4], d[5], d[6], d[7], d[8], d[9], d[10], d[11], d[12], d[13], d[14], d[15], d[16], d[17]
    )
}

/// En linje bare noen selskaper har, satt foran den neste linja i skjemaet. Uten den er fila
/// den samme som før.
fn foran(linje: String, neste: String, innrykk: usize) -> String {
    if linje.is_empty() {
        return neste;
    }
    format!("{linje}\n{:innrykk$}{neste}", "")
}

pub fn underskjema(r: &Aarsregnskap, rad_id: &mut dyn FnMut() -> String) -> String {
    let mut l = Linjer { rad_id };
    let resultat = resultat_xml(&mut l, &r.resultat, &r.fjor_resultat);
    let eiendeler = eiendeler_xml(&mut l, &r.balanse, &r.fjor_balanse);
    let ek_gjeld = egenkapital_og_gjeld_xml(&mut l, &r.balanse, &r.fjor_balanse);
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<melding xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
         xmlns:xsd="http://www.w3.org/2001/XMLSchema"
         xmlns="http://schema.brreg.no/regnsys/aarsregnskap_vanlig/underskjema"
         dataFormatId="758"
         dataFormatVersion="51980"
         versjon="1.1"
         tjenestehandling="aarsregnskap_vanlig_underskjema"
         tjeneste="regnskap">
  <Rapport-RR0002U>
    <aarsregnskap>
      <regnskapstype orid="25942">S</regnskapstype>
      <valuta orid="34984">NOK</valuta>
      <valoer orid="28974">H</valoer>
    </aarsregnskap>
  </Rapport-RR0002U>
  <Skjemainnhold-RR0002U>
{resultat}
{eiendeler}
{ek_gjeld}
    <noter>
      <noteAarsverkTjenestePensjon>
        <antallAarsverk orid="37467">{aarsverk}</antallAarsverk>
      </noteAarsverkTjenestePensjon>{fordringer}{gjeld}
    </noter>
  </Skjemainnhold-RR0002U>
</melding>"#,
        aarsverk = r.antall_ansatte,
        fordringer = note_fordringer(&r.balanse),
        gjeld = note_gjeld(r)
    )
}

/// Noten om lånet i banken (rskl. § 7-40 andre ledd): det som forfaller mer enn fem år etter
/// regnskapsårets slutt, det som er sikret med pant, og hva de pantsatte eiendelene står til i
/// balansen. Bare det som har et beløp, er med, og uten noe av det er noten tom.
fn note_gjeld(r: &Aarsregnskap) -> String {
    let Some(n) = r.gjeldsnote else { return String::new() };
    let felt: String = [("noteGjeldForfallerEtterFemAar", "40005", n.forfaller_etter_fem_aar), ("noteGjeldMedSikkerhetIRegnskapsplEiendeler", "40006", n.sikret_med_pant), ("noteGjeldBalansefoertVerdiPantsatteEiendeler", "40008", n.pantsatte_eiendeler)]
        .into_iter()
        .filter(|(_, _, belop)| heltall(*belop) != 0)
        .map(|(tag, orid, belop)| format!("\n        <{tag} orid=\"{orid}\">{}</{tag}>", heltall(belop)))
        .collect();
    if felt.is_empty() {
        return String::new();
    }
    format!("\n      <noteGjeld>{felt}\n      </noteGjeld>")
}

/// Noten om hvor stor del av fordringene som forfaller senere enn ett år etter regnskapsårets
/// slutt (rskl. § 7-40 første ledd). Lånene Ekorn fører som anleggsmidler, gjør alle det: et
/// lån som skal tilbake innen ett år, stopper året i veiviseren. Uten slike lån er noten tom.
fn note_fordringer(b: &Balanse) -> String {
    let langsiktige = heltall(b.sum_langsiktige_fordringer());
    if langsiktige == 0 {
        return String::new();
    }
    format!(
        r#"
      <noteKundefordringer>
        <fordringerForfallerMerEnnEttAarEtterRegnskapsaaretsSlutt orid="39938">{langsiktige}</fordringerForfallerMerEnnEttAarEtterRegnskapsaaretsSlutt>
      </noteKundefordringer>"#
    )
}

/// Dokumentene årsregnskapet består av, med filnavn. Ren bygging: ingen validering, nettverk eller disk.
/// `i_dag` er fastsettelsesdatoen (ÅÅÅÅ-MM-DD). Med andre aksjer i balansen kommer aksjenoten
/// som et tredje dokument: Regnskapsregisteret krever den som vedlegg (som hos Wenche).
pub fn bygg_filer(r: &Aarsregnskap, i_dag: &str, rad_id: &mut dyn FnMut() -> String) -> Vec<(String, String)> {
    let r = &r.i_hele_kroner();
    let base = format!("aarsregnskap_{}_{}", r.regnskapsaar, r.selskap.org_nummer);
    let mut ut = vec![(format!("{base}_hovedskjema.xml"), hovedskjema(r, i_dag)), (format!("{base}_underskjema.xml"), underskjema(r, rad_id))];
    if r.balanse.andre_aksjer + r.balanse.investeringer_i_tilknyttet_selskap > 0.0 {
        ut.push((format!("{base}{AKSJENOTE}"), aksjenote(r)));
    }
    ut
}

/// Slutten på filnavnet til aksjenoten.
pub const AKSJENOTE: &str = "_aksjenote.pdf";

/// Noten om andre aksjer og andeler (regnskapsloven § 7-36), som Wenche lager den. Alltid på
/// bokmål: den sendes til Regnskapsregisteret.
pub fn aksjenote(r: &Aarsregnskap) -> String {
    let s = &r.selskap;
    let aar = r.regnskapsaar;
    let kr = |v: f64| crate::regnskap::kr((v * 100.0).round() as i64);
    let mut linjer = vec![
        format!("Note til årsregnskap, {}", s.navn),
        format!("Organisasjonsnummer: {}", s.org_nummer),
        format!("Regnskapsår: {aar}"),
        String::new(),
        "Note: Andre aksjer og andeler (rskl. § 7-36)".to_string(),
        String::new(),
        "Selskapet eier aksjer og andeler i andre foretak.".to_string(),
        "Investeringene er vurdert til kostpris. De skrives ned til virkelig verdi".to_string(),
        "ved verdifall som ikke ventes å være forbigående (rskl. § 5-3).".to_string(),
        "Fritaksmetoden (sktl. § 2-38) vurderes for mottatt utbytte.".to_string(),
    ];
    let (tilknyttet, andre) = (r.balanse.investeringer_i_tilknyttet_selskap, r.balanse.andre_aksjer);
    let mut verdier = match tilknyttet > 0.0 {
        true => vec![format!("Investeringer i tilknyttet selskap, bokført verdi per 31.12.{aar}: {}", kr(tilknyttet)), format!("Andre aksjer, bokført verdi per 31.12.{aar}: {}", kr(andre))],
        false => vec![format!("Bokført verdi per 31.12.{aar}: {}", kr(andre))],
    };
    verdier.push(String::new());
    let foer_vurderingen = linjer.len() - 3;
    linjer.splice(foer_vurderingen..foer_vurderingen, verdier);
    pdf(&linjer)
}

/// En PDF-streng med WinAnsi-tegn: æ, ø, å og § som oktale koder, så hele fila er ASCII.
fn pdf_tekst(t: &str) -> String {
    let mut ut = String::from("(");
    for c in t.chars() {
        match c {
            '\\' | '(' | ')' => {
                ut.push('\\');
                ut.push(c);
            }
            ' '..='~' => ut.push(c),
            // Latin-1-tegnene har samme kode i WinAnsi. Hardt mellomrom blir vanlig mellomrom.
            '\u{a0}' | '\u{202f}' => ut.push(' '),
            c if (c as u32) < 0x100 => ut.push_str(&format!("\\{:03o}", c as u32)),
            _ => ut.push('?'),
        }
    }
    ut.push(')');
    ut
}

/// En minimal, gyldig PDF med én side tekst i Helvetica (som Wenches `_lag_pdf`).
fn pdf(linjer: &[String]) -> String {
    let mut strom = String::from("BT\n/F1 11 Tf\n50 790 Td\n16 TL");
    for l in linjer {
        strom.push_str(&format!("\n{} Tj T*", pdf_tekst(l)));
    }
    strom.push_str("\nET");
    let objekter = [
        "<</Type /Catalog /Pages 2 0 R>>".to_string(),
        "<</Type /Pages /Kids [3 0 R] /Count 1>>".to_string(),
        "<</Type /Page /Parent 2 0 R /Resources <</Font <</F1 4 0 R>>>> /MediaBox [0 0 595 842] /Contents 5 0 R>>".to_string(),
        "<</Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding>>".to_string(),
        format!("<</Length {}>>\nstream\n{strom}\nendstream", strom.len()),
    ];
    let mut ut = String::from("%PDF-1.4\n");
    let mut plasser = Vec::new();
    for (i, o) in objekter.iter().enumerate() {
        plasser.push(ut.len());
        ut.push_str(&format!("{} 0 obj\n{o}\nendobj\n", i + 1));
    }
    let xref = ut.len();
    ut.push_str(&format!("xref\n0 {}\n0000000000 65535 f \n", objekter.len() + 1));
    for p in plasser {
        ut.push_str(&format!("{p:010} 00000 n \n"));
    }
    ut.push_str(&format!("trailer\n<</Size {} /Root 1 0 R>>\nstartxref\n{xref}\n%%EOF\n", objekter.len() + 1));
    ut
}

/// Setter de to svarene om autorisert regnskapsfører i hovedskjemaet: (årsregnskapet er
/// utarbeidet av autorisert regnskapsfører, tjenestebistand fra ekstern autorisert
/// regnskapsfører). Hovedskjemaet har «nei» på begge fra før. Se `regnskapsforer::bistand`.
pub fn med_regnskapsforer(filer: Vec<(String, String)>, (utarbeidet, bistand): (bool, bool)) -> Vec<(String, String)> {
    let jn = |b: bool| if b { "ja" } else { "nei" };
    filer
        .into_iter()
        .map(|(navn, xml)| {
            if !navn.ends_with("_hovedskjema.xml") {
                return (navn, xml);
            }
            let xml = xml
                .replace(r#"<aarsregnskapUtarbeidetAutorisertRegnskapsfoerer orid="34670">nei<"#, &format!(r#"<aarsregnskapUtarbeidetAutorisertRegnskapsfoerer orid="34670">{}<"#, jn(utarbeidet)))
                .replace(r#"<tjenestebistandEksternAutorisertRegnskapsfoerer orid="34671">nei<"#, &format!(r#"<tjenestebistandEksternAutorisertRegnskapsfoerer orid="34671">{}<"#, jn(bistand)));
            (navn, xml)
        })
        .collect()
}

/// Feilene som stopper en innsending. Tom liste betyr OK.
pub fn valider(r: &Aarsregnskap) -> Vec<String> {
    let mut feil = Vec::new();
    if !r.balanse.er_i_balanse() {
        feil.push(tr!("Balansen går ikke opp: eiendeler og egenkapital+gjeld avviker med {belop} NOK.", belop = nok(r.balanse.differanse(), true)));
    }
    if r.selskap.org_nummer.replace(' ', "").chars().count() != 9 {
        feil.push(tr!("Organisasjonsnummeret må være 9 siffer."));
    }
    feil.extend(valider_periode(r));
    feil.extend(valider_tinginnskudd(r));
    feil.extend(valider_megler(r));
    feil.extend(valider_banklaan(r));
    feil
}

/// Lånet i banken og de påløpte rentene er aldri negative, og noten om gjelden sier ikke mer
/// enn lånet er på. Pant og pantsatte eiendeler hører sammen: det ene uten det andre er en feil.
pub fn valider_banklaan(r: &Aarsregnskap) -> Vec<String> {
    let mut feil = Vec::new();
    for (hvor, b) in [("", &r.balanse), ("foregaaende_aar.", &r.fjor_balanse)] {
        let poster = [("balanse.egenkapital_og_gjeld.langsiktig_gjeld.gjeld_til_kredittinstitusjoner", b.gjeld_til_kredittinstitusjoner), ("balanse.egenkapital_og_gjeld.kortsiktig_gjeld.paaloepte_renter", b.paaloepte_renter)];
        for (felt, verdi) in poster.into_iter().filter(|(_, v)| *v < 0.0) {
            feil.push(tr!("{felt} er negativ ({belop} NOK). Det kan posten ikke være. Lag tallgrunnlaget på nytt: ekorn config <år>", felt = format!("{hvor}{felt}"), belop = nok(verdi, false)));
        }
    }
    let laan = r.balanse.gjeld_til_kredittinstitusjoner;
    let Some(n) = r.gjeldsnote else { return feil };
    for (felt, verdi) in [("gjeldsnote.forfaller_etter_fem_aar", n.forfaller_etter_fem_aar), ("gjeldsnote.sikret_med_pant", n.sikret_med_pant)] {
        if verdi < 0.0 || verdi > laan {
            feil.push(tr!("{felt} er {belop} NOK, men lånet i banken er {laan} NOK. Noten kan ikke si mer enn lånet er på. Lag tallgrunnlaget på nytt: ekorn config <år>", felt, belop = nok(verdi, false), laan = nok(laan, false)));
        }
    }
    if n.pantsatte_eiendeler < 0.0 || (n.sikret_med_pant > 0.0) != (n.pantsatte_eiendeler > 0.0) {
        feil.push(tr!("gjeldsnote.pantsatte_eiendeler er {eiendeler} NOK og gjeldsnote.sikret_med_pant er {pant} NOK. Er lånet sikret med pant, skal noten si hva de pantsatte eiendelene står til i balansen, og uten pant er begge 0.", eiendeler = nok(n.pantsatte_eiendeler, false), pant = nok(n.sikret_med_pant, false)));
    }
    feil
}

/// Postene for børsnoterte aksjer og kontoen hos megleren er aldri negative: en nedskrivning
/// som går andre veien er en reversering, og kontoen hos megleren kan ikke stå i minus.
pub fn valider_megler(r: &Aarsregnskap) -> Vec<String> {
    let mut feil = Vec::new();
    for (hvor, res, b) in [("", &r.resultat, &r.balanse), ("foregaaende_aar.", &r.fjor_resultat, &r.fjor_balanse)] {
        let poster = [
            ("resultatregnskap.finansposter.reversering_av_nedskrivning", res.reversering_av_nedskrivning),
            ("resultatregnskap.finansposter.nedskrivning_av_finansielle_eiendeler", res.nedskrivning_av_finansielle_eiendeler),
            ("balanse.eiendeler.omloepmidler.markedsbaserte_aksjer", b.markedsbaserte_aksjer),
            ("balanse.eiendeler.omloepmidler.innskudd_hos_megler", b.innskudd_hos_megler),
        ];
        for (felt, verdi) in poster.into_iter().filter(|(_, v)| *v < 0.0) {
            feil.push(tr!("{felt} er negativ ({belop} NOK). Det kan posten ikke være. Lag tallgrunnlaget på nytt: ekorn config <år>", felt = format!("{hvor}{felt}"), belop = nok(verdi, false)));
        }
    }
    feil
}

/// Perioden er normalt kalenderåret (rskl. § 1-7). Et kort første regnskapsår er lov,
/// et forlenget støttes ikke: skattemeldingen leveres per kalenderår (sktl. § 14-1).
pub fn valider_periode(r: &Aarsregnskap) -> Vec<String> {
    let (start, slutt) = (r.periode_start(), r.periode_slutt());
    if slutt < start {
        return vec![tr!("Regnskapsperioden slutter før den starter ({start} til {slutt}). Kontroller regnskapsstart og regnskapsslutt.", start, slutt)];
    }
    let mut feil = Vec::new();
    if start.year() != slutt.year() {
        feil.push(tr!("Regnskapsperioden går over to kalenderår ({start} til {slutt}). Ekorn støtter ikke forlenget første regnskapsår, fordi skattemeldingen skal leveres for hvert kalenderår. Bruk et kort første regnskapsår fra stiftelsesdatoen til 31. desember samme år.", start, slutt));
    }
    if (slutt.month(), slutt.day()) != (12, 31) {
        feil.push(tr!("Regnskapsperioden slutter {slutt}, ikke 31. desember. Ekorn støtter bare regnskapsår som avsluttes ved kalenderårets slutt.", slutt));
    }
    if slutt.year() != r.regnskapsaar {
        feil.push(tr!("Regnskapsåret er oppgitt som {aar}, men perioden avsluttes i {slutt_aar}. Regnskapsåret skal være året perioden avsluttes.", aar = r.regnskapsaar, slutt_aar = slutt.year()));
    }
    feil
}

/// Tinginnskuddet er en oppdeling av økningen i innskutt egenkapital, ikke et beløp i tillegg.
fn valider_tinginnskudd(r: &Aarsregnskap) -> Vec<String> {
    let ting = r.selskap.tinginnskudd_ved_stiftelse;
    if ting == 0.0 {
        return Vec::new();
    }
    if ting < 0.0 {
        return vec![tr!("Tinginnskudd ved stiftelse kan ikke være negativt ({belop} NOK).", belop = nok(ting, false))];
    }
    if !r.er_foerste_regnskapsaar() {
        // En config som bæres videre fra år til år tar feltet med seg. Da skal innsendingen gå.
        return Vec::new();
    }
    let innskudd = (r.balanse.aksjekapital + r.balanse.overkursfond) - (r.fjor_balanse.aksjekapital + r.fjor_balanse.overkursfond);
    if ting > innskudd + 0.01 {
        return vec![tr!(
            "Tinginnskudd ved stiftelse ({ting} NOK) er større enn økningen i innskutt egenkapital ({innskudd} NOK). Tinginnskuddet er den delen av aksjekapital og overkursfond som ble skutt inn som ting, ikke et beløp i tillegg til den.",
            ting = nok(ting, false),
            innskudd = nok(innskudd, false)
        )];
    }
    Vec::new()
}
