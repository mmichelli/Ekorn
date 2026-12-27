//! Spørsmålene, valgene og svarene, slik de lagres i `svar.yaml`.

use super::*;

// --- Spørsmål og svar ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Feltslag {
    Belop,
    Tekst,
    Dato,
    /// Ett av (id, tekst).
    Valg(Vec<(String, String)>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Felt {
    pub id: String,
    pub ledetekst: String,
    pub slag: Feltslag,
    /// Kan stå tomt (tomt beløp er 0).
    pub valgfritt: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Valg {
    pub id: String,
    pub tekst: String,
    /// Hva valget betyr i regnskapet.
    pub forklaring: String,
    pub felt: Vec<Felt>,
    /// Hvorfor valget ikke kan brukes nå.
    pub sperret: Option<String>,
    /// Valget er utenfor den låste modellen, og stopper året.
    pub utenfor: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spoersmaal {
    pub id: String,
    /// Det spørsmålet gjelder, slik at et svar ikke brukes på noe annet enn det ble gitt for.
    pub gjelder: String,
    pub tittel: String,
    pub tekst: String,
    pub hjelp: Vec<String>,
    /// Paragrafer som kan slås opp med `ekorn lov`, f.eks. «asl 8-1».
    pub lov: Vec<String>,
    pub valg: Vec<Valg>,
    /// Hvor mange av valgene, regnet fra det første, som passer det Ekorn vet om linja. 0 når alle
    /// er like aktuelle. De andre finnes også, men trenger ikke å vises før eieren ber om dem.
    pub vanlige: usize,
    /// Hvorfor forrige svar ikke kunne brukes.
    pub feil: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Svar {
    pub id: String,
    pub gjelder: String,
    pub valg: String,
    pub felt: BTreeMap<String, String>,
    /// Gitt av en assistent, ikke bekreftet av eieren: et forslag (`kilde: "assistent"`).
    pub assistent: bool,
}

impl Svar {
    pub fn ny(s: &Spoersmaal, valg: &str, felt: &[(&str, &str)]) -> Self {
        Svar { id: s.id.clone(), gjelder: s.gjelder.clone(), valg: valg.to_string(), felt: felt.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(), assistent: false }
    }

    pub(super) fn belop(&self, felt: &str) -> Option<i64> {
        til_ore(self.felt.get(felt)?)
    }
}

/// Svarene i den rekkefølgen de ble gitt. Lagres som `<år>/svar.yaml`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Svarliste(pub Vec<Svar>);

pub(super) fn sitat(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

impl Svarliste {
    /// Legger til et svar. Et nytt svar erstatter det gamle på samme spørsmål, unntatt for
    /// ubetalte regninger, der hver regning er et eget svar.
    pub fn legg_til(&mut self, svar: Svar) {
        if !(svar.id == "ubetalte" && svar.valg != "ingen") {
            self.angre(&svar.id);
        }
        self.0.push(svar);
    }

    pub fn angre(&mut self, id: &str) {
        self.0.retain(|s| s.id != id);
    }

    /// Tar tilbake svaret på spørsmålet `id` i `g`, også et svar lagret med den gamle
    /// id-en «linje-N». `id` kan være på gammel form. Gir id-en som ble angret.
    pub fn angre_i(&mut self, bank: &[Banklinje], id: &str) -> Option<String> {
        let id = los_id(bank, id);
        let gammel = bank.iter().zip(linje_ider(bank)).find(|(_, i)| *i == id).map(|(l, _)| (gammel_id(l), l));
        let foer = self.0.len();
        self.0.retain(|s| s.id != id && gammel.as_ref().is_none_or(|(gid, l)| !(s.id == *gid && samme_linje(l, &s.gjelder))));
        (self.0.len() < foer).then_some(id)
    }

    pub(super) fn for_id(&self, id: &str) -> Vec<&Svar> {
        self.0.iter().filter(|s| s.id == id).collect()
    }

    pub fn til_yaml(&self, aar: i32) -> String {
        // Fila er data, ikke skjermtekst: kommentaren øverst er alltid bokmål.
        let mut ut = format!("# Svarene dine i veiviseren for {aar}. Ekorn skriver denne fila.\n# Den inneholder ikke fødselsnummer, og kan ligge i git sammen med regnskapet.\nsvar:\n");
        for s in &self.0 {
            ut += &format!("  - id: {}\n    gjelder: {}\n    valg: {}\n", sitat(&s.id), sitat(&s.gjelder), sitat(&s.valg));
            if s.assistent {
                ut += "    kilde: \"assistent\"\n";
            }
            if !s.felt.is_empty() {
                ut += "    felt:\n";
                for (k, v) in &s.felt {
                    ut += &format!("      {k}: {}\n", sitat(v));
                }
            }
        }
        if self.0.is_empty() {
            ut = ut.replace("svar:\n", "svar: []\n");
        }
        ut
    }

    pub fn fra_yaml(yaml: &str) -> Result<Self, String> {
        let dok = crate::yaml::last(yaml).map_err(|e| tr!("svar.yaml kan ikke leses: {feil}", feil = e))?;
        let Some(rot) = dok.first() else { return Ok(Self::default()) };
        let tekst = |y: &Yaml| match y {
            Yaml::String(s) | Yaml::Real(s) => s.clone(),
            Yaml::Integer(i) => i.to_string(),
            _ => String::new(),
        };
        let mut ut = Vec::new();
        for s in rot["svar"].as_vec().map(Vec::as_slice).unwrap_or_default() {
            let (id, valg) = (tekst(&s["id"]), tekst(&s["valg"]));
            if id.is_empty() || valg.is_empty() {
                return Err(tr!("svar.yaml: et svar mangler id eller valg."));
            }
            let felt = s["felt"].as_hash().map(|h| h.iter().map(|(k, v)| (tekst(k), tekst(v))).collect()).unwrap_or_default();
            ut.push(Svar { id, gjelder: tekst(&s["gjelder"]), valg, felt, assistent: tekst(&s["kilde"]) == "assistent" });
        }
        Ok(Svarliste(ut))
    }
}

/// Et valg. Tekst og forklaring er allerede på språket som brukes (`tr!`).
pub(super) fn valg(id: &str, tekst: &str, forklaring: &str) -> Valg {
    Valg { id: id.into(), tekst: tekst.into(), forklaring: forklaring.into(), felt: Vec::new(), sperret: None, utenfor: false }
}

pub(super) fn utenfor(id: &str, tekst: &str, forklaring: &str) -> Valg {
    Valg { utenfor: true, ..valg(id, tekst, forklaring) }
}

pub(super) fn belopsfelt(id: &str, ledetekst: &str) -> Felt {
    Felt { id: id.into(), ledetekst: ledetekst.into(), slag: Feltslag::Belop, valgfritt: false }
}

/// «1.250» er 1 250 kroner på norsk og 1,25 på engelsk, og «2,000» motsatt. Ett punktum eller
/// komma med nøyaktig tre sifre etter, og ingenting mer, er derfor ikke et svar Ekorn gjetter på.
pub(super) fn tvetydig_belop(verdi: &str) -> bool {
    let rent: String = verdi.trim().trim_end_matches("kr").trim().trim_start_matches(['-', '−', '–']).trim().to_string();
    let Some(skille) = rent.find(['.', ',']) else { return false };
    let (hele, des) = (&rent[..skille], &rent[skille + 1..]);
    (1..=3).contains(&hele.len()) && hele.bytes().all(|b| b.is_ascii_digit()) && des.len() == 3 && des.bytes().all(|b| b.is_ascii_digit())
}

/// Kontrollerer ett felt med en gang det er skrevet, så en skrivefeil ikke oppdages først
/// når hele svaret er gitt. `Err` er en melding til brukeren med et eksempel.
pub fn kontroller_felt(f: &Felt, verdi: &str) -> Result<(), String> {
    let verdi = verdi.trim();
    if verdi.is_empty() {
        return if f.valgfritt { Ok(()) } else { Err(tr!("«{felt}» mangler. Fyll det ut for å gå videre.", felt = f.ledetekst)) };
    }
    match &f.slag {
        Feltslag::Belop if tvetydig_belop(verdi) => Err(tr!("«{verdi}» kan leses på to måter: som tusen eller som kroner og øre. Skriv tusen uten skilletegn eller med mellomrom, for eksempel 1250 eller 1 250. Øre skrives med komma eller punktum og to sifre, for eksempel 1250,50.", verdi)),
        Feltslag::Belop if til_ore(verdi).is_none() => Err(tr!("«{verdi}» er ikke et beløp. Skriv det i kroner, for eksempel 1250 eller 1 250,50.", verdi)),
        Feltslag::Belop if til_ore(verdi).is_some_and(|v| v < 0) => Err(tr!("«{verdi}» er negativt. Skriv beløpet uten minus.", verdi)),
        Feltslag::Dato if iso_dato(verdi).is_none() => Err(tr!("«{verdi}» er ikke en dato. Skriv den som DD.MM.ÅÅÅÅ, for eksempel 15.12.2025.", verdi)),
        Feltslag::Valg(a) if !a.iter().any(|(id, _)| id == verdi) => Err(tr!("«{verdi}» er ikke et av alternativene.", verdi)),
        _ => Ok(()),
    }
}
