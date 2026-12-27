//! Tilstanden: alt et vindu trenger for å tegne skjermen som er åpen, med teksten ferdig
//! på språket eieren har valgt. Den bygges på nytt fra disk for hvert svar. Ingen nøkler,
//! koder eller fødselsnummer står i den.

use std::path::Path;

use ekorn_core::kjerne::{self, Aar};
use ekorn_core::lager::Oppsett as Lageroppsett;
use ekorn_core::sending::{oppsett as mp, Miljo};
use ekorn_core::utseende::{Utseende, HANDLINGER, TEKSTER};
use ekorn_core::vindu::innsending::{self as inn, Hva, Klar, Oppsett, Status, ALLE};
use ekorn_core::vindu::markdown::{self, Bit};
use ekorn_core::vindu::tekst::{kort_sti, uten_fnr, uten_kommandoer, vist};
use ekorn_core::vindu::veiviser::{self as vv, Angre, Innhold};
use ekorn_core::vindu::{aarskort, kommandoer, oversikt, regnskapsforer, sider, t, tf};
use ekorn_core::{i_dag, laas};
use serde_json::{json, Map, Value};

use crate::App;

fn melding(m: &Option<(String, bool)>) -> Value {
    m.as_ref().map_or(Value::Null, |(tekst, feil)| json!({"tekst": vist(tekst), "feil": feil}))
}

/// Markdown som linjer av biter med stiler, så vinduet ikke må tolke Markdown selv.
fn linjer(md: &str) -> Value {
    let bit = |b: &Bit| json!({"tekst": b.tekst, "stiler": b.stiler});
    json!(markdown::linjer(md).iter().map(|l| l.iter().map(bit).collect::<Vec<_>>()).collect::<Vec<_>>())
}

fn angre(a: &Angre) -> Value {
    json!({"svar": a.id, "knapp": a.knapp, "hjelp": a.hjelp})
}

fn par(p: &Option<(String, Vec<String>)>) -> Value {
    p.as_ref().map_or(Value::Null, |(tittel, linjer)| json!({"tittel": tittel, "linjer": linjer}))
}

/// Alle tekstene fra look.json på språket som brukes, med eierens egen ordlyd: til det som
/// står rundt det tilstanden har ferdig (knapper som «Avbryt», «Kopier», innstillingene).
/// `{navn}` fylles inn av vinduet.
fn tekster(u: &Utseende) -> Value {
    Value::Object(TEKSTER.iter().map(|(id, _)| (id.to_string(), Value::String(u.tekst_paa_spraaket(id)))).collect::<Map<_, _>>())
}

/// Ekorns farger, lyse og mørke, med eierens aksent. `null` når eieren har valgt maskinens.
fn farger(u: &Utseende) -> Value {
    use ekorn_core::vindu::farger::Palett;
    if u.colours == "computer" {
        return Value::Null;
    }
    let palett = |mork: bool| {
        let p = Palett::ekorn(mork).med_aksent(&u.accent);
        json!({"grunn": p.grunn, "side": p.side, "hevet": p.hevet, "blekk": p.blekk, "aksent": p.aksent, "paa_aksent": p.paa_aksent})
    };
    json!({"lys": palett(false), "mork": palett(true)})
}

impl App {
    pub(crate) fn state(&self) -> Value {
        let u = &self.u;
        let felles = json!({
            "sprak": ekorn_core::sprak::naa().kode(),
            "utseende": u.til_json(),
            "tekster": tekster(u),
            "taster": HANDLINGER.iter().map(|(id, navn, _)| json!({"handling": id, "navn": ekorn_core::sprak::tr(navn), "tast": u.tast(id).map(|t| t.vist())})).collect::<Vec<_>>(),
            "jobb": self.jobb,
            // Hjelpeprogrammet til skjermbildene: bare da gjør appen det en miljøvariabel ber om.
            "proeve": cfg!(feature = "falsk-transport"),
            "farger": farger(u),
        });
        let Some(rot) = &self.rot else {
            let mut v = felles;
            v["mappe"] = Value::Null;
            v["siste_mapper"] = json!(ekorn_core::mapper::siste().iter().map(|m| json!({"path": m, "navn": kjerne::selskapsnavn(m).unwrap_or_else(|| kort_sti(m)), "vist": kort_sti(m)})).collect::<Vec<_>>());
            // Det appen viser før en mappe er åpnet.
            v["velkommen"] = json!({
                "tittel": "Ekorn", "undertittel": t(u, "oversikt.undertittel"),
                "tekst": ekorn_core::tr!("Regnskapet ligger i en mappe på denne maskinen, én mappe per selskap. Velg mappa til selskapet. Til et nytt selskap: lag en ny, tom mappe og velg den."),
                "siste_tittel": ekorn_core::tr!("Brukt før"),
                "velg": ekorn_core::tr!("Velg mappe …"), "velg_dialog": ekorn_core::tr!("Mappa til selskapet"),
            });
            return v;
        };
        let mut v = felles;
        v["mappe"] = json!({"path": rot, "vist": kort_sti(rot), "selskap": kjerne::selskapsnavn(rot).unwrap_or_else(|| "Ekorn".into())});
        v["skjerm"] = json!({"navn": self.skjerm, "aar": self.aar});
        v["sidefelt"] = self.sidefelt(rot);
        v["oversikt"] = self.oversikt(rot);
        v["kommandoer"] = json!(kommandoer::kommandoer(rot, u).iter().map(|k| json!({"id": k.id, "aar": k.aar, "navn": k.navn, "tast": k.tast})).collect::<Vec<_>>());
        v["side"] = match self.skjerm {
            "veiviser" => self.veiviser(rot),
            "bilag" => self.bilag(rot),
            "gjennomgang" => self.gjennomgang(rot),
            "logg" => {
                let (tittel, undertittel, md, tekst) = sider::logg(rot, u);
                json!({"tittel": tittel, "undertittel": undertittel, "markdown": md, "linjer": linjer(&md), "tekst": tekst})
            }
            "send" => self.send(rot),
            "lagring" => self.lagring(rot),
            _ => Value::Null,
        };
        v
    }

    fn sidefelt(&self, rot: &Path) -> Value {
        let s = oversikt::sidefelt(rot, &self.u, i_dag());
        let frist = |f: &oversikt::Frist| json!({"dager": f.dager, "enhet": f.enhet, "hjelp": f.hjelp, "navn": f.navn, "under": f.under, "snart": f.snart});
        json!({
            "forfalte": s.forfalte.as_ref().map(|f| json!({"tittel": f.tittel, "frister": f.frister.iter().map(frist).collect::<Vec<_>>(), "hva_naa": f.hva_naa})),
            "frister_tittel": s.frister_tittel, "frister": s.frister.iter().map(frist).collect::<Vec<_>>(),
            "kalender": s.kalender, "kalender_hjelp": s.kalender_hjelp,
            "laaste_tittel": s.laaste_tittel, "kontroller_laaste": s.kontroller_laaste, "laasmelding": melding(&self.laasmelding),
            "mappe": s.mappe, "bytt_selskap": s.bytt_selskap, "bytt_selskap_hjelp": s.bytt_selskap_hjelp,
            "rett_selskap": s.rett_selskap.as_ref().map(|(knapp, hjelp, fil)| json!({"knapp": knapp, "hjelp": hjelp, "path": fil.display().to_string()})),
        })
    }

    fn oversikt(&self, rot: &Path) -> Value {
        let u = &self.u;
        let o = oversikt::oversikt(rot, u, i_dag());
        let aar: Vec<Aar> = laas::aarsmapper(rot).into_iter().rev().map(|a| kjerne::status(rot, a)).collect();
        let med_neste = aarskort::aar_med_neste(rot, &aar);
        json!({
            "tittel": o.tittel, "undertittel": o.undertittel,
            "laast_endret": o.laast_endret.as_ref().map(|(tittel, funn)| json!({"tittel": tittel, "funn": funn})),
            "tilbud": o.tilbud.iter().map(|tb| json!({"id": tb.id, "tekst": tb.tekst, "knapp": tb.knapp, "framhevet": tb.framhevet, "aar": tb.aar})).collect::<Vec<_>>(),
            "startmelding": melding(&self.startmelding),
            "aar_tittel": o.aar_tittel,
            "aar": aar.iter().map(|a| self.aarskort(rot, a, med_neste == Some(a.aar))).collect::<Vec<_>>(),
            "linje": u.bar.iter().map(|id| json!({"handling": id, "navn": t(u, &format!("oversikt.{id}")), "hjelp": t(u, &format!("oversikt.{id}.hjelp")), "tast": u.tast(id).map(|t| t.vist())})).collect::<Vec<_>>(),
            "bunntekst": o.bunntekst,
        })
    }

    fn aarskort(&self, rot: &Path, a: &Aar, tast: bool) -> Value {
        let u = &self.u;
        let (merke, klasse) = aarskort::merke(a, u);
        let rader = aarskort::rader(rot, a, u, i_dag());
        // Svaret på det siste steget står på raden med knappen, eller under lista når den er borte.
        let svar = self.meldinger.get(&a.aar);
        let rad = svar.and_then(|(hva, ..)| aarskort::meldingsrad(hva, &rader));
        let svar = svar.map(|(_, tekst, feil)| (tekst.clone(), *feil));
        let rader: Vec<Value> = rader
            .iter()
            .map(|r| {
                json!({
                    "id": r.id, "tittel": r.tittel, "tegn": r.tegn.navn(), "merke": r.tegn.merke(), "tegn_hjelp": r.tegn_hjelp,
                    "neste": r.neste, "under": r.under, "under_dempet": r.under_dempet, "merknader": r.merknader,
                    "melding": melding(&svar.clone().filter(|_| rad == Some(r.id))),
                    "knapper": r.knapper.iter().map(|k| json!({"id": k.id, "navn": k.navn, "hjelp": k.hjelp, "framhevet": k.framhevet})).collect::<Vec<_>>(),
                })
            })
            .collect();
        let sikring = match aarskort::sikring(a) {
            Some(false) => json!({"nokkel": false, "lag_nokkel": t(u, "kort.lag_nokkel")}),
            Some(true) => json!({
                "nokkel": true, "velg_mappe": t(u, "kort.velg_mappe"), "dialog": t(u, "kort.sikre.velg"), "sikre": t(u, "kort.sikre"),
                "mappe": self.sikremappe.as_ref().map(|m| m.display().to_string()),
                "legges": self.sikremappe.as_ref().map(|m| tf(u, "kort.sikre.legges", &[("sti", &m.display().to_string())])),
            }),
            None => Value::Null,
        };
        let rf = regnskapsforer::kort(rot, a.aar, a.foert).map(|k| {
            json!({
                "linjer": k.linjer.iter().map(|(l, advarsel)| json!({"tekst": l, "advarsel": advarsel})).collect::<Vec<_>>(),
                "pakke": {"knapp": k.pakke.0, "hjelp": k.pakke.1, "dialog": k.pakke.2},
                "svar": k.svar.as_ref().map(|(knapp, hjelp, filter, dialog)| json!({"knapp": knapp, "hjelp": hjelp, "filter": filter, "dialog": dialog})),
            })
        });
        json!({
            "aar": a.aar, "foert": a.foert, "laast": a.laast, "sikret": a.sikret,
            "merke": {"tekst": merke, "klasse": klasse},
            "rader": rader, "tast": tast,
            "melding": melding(&svar.filter(|_| rad.is_none())),
            "sikring": sikring, "regnskapsforer": rf,
        })
    }

    fn veiviser(&self, rot: &Path) -> Value {
        let s = vv::side(rot, self.aar, &self.u);
        let innhold = match &s.innhold {
            Innhold::Laast { tittel, tekst } => json!({"slag": "laast", "tittel": tittel, "tekst": tekst}),
            Innhold::Bank { tittel, tekst, lokalt, knapp, dialog, filter } => json!({"slag": "bank", "tittel": tittel, "tekst": tekst, "lokalt": lokalt, "knapp": knapp, "dialog": dialog, "filter": filter}),
            Innhold::Megler { tittel, tekst, lokalt, knapp, dialog, filter, ta_tilbake } => {
                json!({"slag": "megler", "tittel": tittel, "tekst": tekst, "lokalt": lokalt, "knapp": knapp, "dialog": dialog, "filter": filter, "ta_tilbake": ta_tilbake.as_ref().map(angre)})
            }
            Innhold::KanIkkeStarte { tittel, feil } => json!({"slag": "kan_ikke_starte", "tittel": tittel, "feil": feil}),
            Innhold::Utenfor { tittel, grunn, gjennomgang: (knapp, hjelp), ta_tilbake } => json!({"slag": "utenfor", "tittel": tittel, "grunn": grunn, "gjennomgang": {"knapp": knapp, "hjelp": hjelp}, "ta_tilbake": ta_tilbake.as_ref().map(angre)}),
            Innhold::Spoersmaal(q) => json!({
                "slag": "spoersmaal", "id": q.id, "tittel": q.tittel, "tekst": q.tekst, "hjelp": q.hjelp, "lov": q.lov, "feil": q.feil,
                "valg": q.valg.iter().map(|v| json!({
                    "id": v.id, "tekst": v.tekst, "forklaring": v.forklaring, "utenfor": v.utenfor, "sperret": v.sperret,
                    "felt": v.felt.iter().map(|f| json!({"id": f.id, "ledetekst": f.ledetekst, "slag": f.slag, "valgfritt": f.valgfritt,
                        "alternativer": f.alternativer.iter().map(|(id, tekst)| json!({"id": id, "tekst": tekst})).collect::<Vec<_>>()})).collect::<Vec<_>>(),
                })).collect::<Vec<_>>(),
                "svar": q.svar, "svar_hjelp": q.svar_hjelp, "lagres": q.lagres, "angre": q.angre.as_ref().map(angre),
            }),
            Innhold::Ferdig(f) => json!({
                "slag": "ferdig", "skrevet": f.skrevet, "tittel": f.tittel, "tekst": f.tekst,
                "noekkeltall": f.noekkeltall.iter().map(|(navn, belop)| json!({"navn": navn, "belop": belop})).collect::<Vec<_>>(),
                "merk": par(&f.merk), "merknader": par(&f.merknader),
                "skriv": f.skriv.as_ref().map(|s| json!({"knapp": s.knapp, "hjelp": s.hjelp, "erstatt": s.erstatt, "advarsel": s.advarsel, "bekreft": s.bekreft.is_some()})),
                "gjenstaar": par(&f.gjenstaar),
                "til_bilag": f.til_bilag.as_ref().map(|(knapp, hjelp)| json!({"knapp": knapp, "hjelp": hjelp})),
                "angre": angre(&f.angre),
            }),
        };
        json!({
            "tittel": s.tittel, "undertittel": s.undertittel,
            "framdrift": s.framdrift.map(|(gjort, alt)| json!({"gjort": gjort, "alt": alt})),
            "kvittering": melding(&self.kvittering),
            "innhold": innhold,
            "ferdige": s.ferdige.as_ref().map(|(tittel, aapen, steg)| json!({"tittel": tittel, "aapen": aapen, "steg": steg.iter().map(|st| json!({
                "id": st.id, "tittel": st.tittel, "utfall": st.utfall, "grunn": st.grunn, "flagg": st.flagg, "assistent": st.assistent, "ta_tilbake": st.ta_tilbake.as_ref().map(angre),
            })).collect::<Vec<_>>()})),
        })
    }

    fn bilag(&self, rot: &Path) -> Value {
        let b = sider::bilag(rot, self.aar, &self.u);
        json!({
            "tittel": b.tittel, "undertittel": b.undertittel, "om": b.om, "kvittering": melding(&self.kvittering),
            "status": b.status.as_ref().map(|(tekst, alt)| json!({"tekst": tekst, "alt_er_der": alt})),
            "ingen": b.ingen, "feil": b.feil,
            "bilag": b.bilag.iter().map(|r| json!({
                "nr": r.nr, "gjelder": r.gjelder, "lagt_ved": r.lagt_ved, "paakrevd": r.paakrevd, "merke": r.merke, "mangler": r.mangler,
                "dokument": r.dokument, "hvorfor": r.hvorfor, "filer": r.filer, "feil": r.feil, "knapp": r.knapp,
            })).collect::<Vec<_>>(),
            "velg": t(&self.u, "bilag.velg"),
            "til_veiviseren": {"knapp": b.til_veiviseren, "hjelp": b.til_veiviseren_hjelp},
            "finn": {"knapp": b.finn, "hjelp": b.finn_hjelp, "dialog": sider::velg_bilagsmappe()},
        })
    }

    fn gjennomgang(&self, rot: &Path) -> Value {
        let u = &self.u;
        let g = sider::gjennomgang(rot, self.aar, u, &i_dag().to_string());
        json!({
            "tittel": g.tittel, "undertittel": g.undertittel, "kvittering": melding(&self.kvittering), "feil": g.feil,
            "funn": g.funn, "markdown": g.markdown, "linjer": linjer(&g.markdown), "tekst": g.tekst,
            "lagre": {"knapp": t(u, "gjennomgang.lagre"), "hjelp": t(u, "gjennomgang.lagre.hjelp"), "dialog": t(u, "gjennomgang.lagre.dialog"), "filnavn": format!("gjennomgang-{}.md", self.aar)},
        })
    }

    fn send(&self, rot: &Path) -> Value {
        let (u, aar) = (&self.u, self.aar);
        let tx = |id: &str| t(u, id);
        let at = aar.to_string();
        let mappe = mp::mappe();
        let oppsatt = inn::oppsett(&mappe);
        let klar_oppsett = matches!(oppsatt, Oppsett::Klar { .. });
        let miljo = self.miljo();
        let opptatt = self.jobb.is_some_and(|j| j == "send" || j == "send_proev");
        let lokalt = &self.sendes.lokalt;
        let oversikt: Vec<Value> = ALLE.iter().map(|h| json!({"hva": h.navn(), "status": inn::kort_status(*h, &inn::status(rot, aar, *h, lokalt)), "til": inn::til_mottaker(*h)})).collect();
        let signer = |url: &str| json!({"url": url, "tittel": tx("oversikt.neste_steg"), "tekst": tx("send.signer.tekst"), "knapp": tx("send.signer"), "aapnet_ikke": tx("send.signer.aapnet_ikke")});
        let rader: Vec<Value> = ALLE.iter().map(|h| self.sendrad(rot, *h, miljo, klar_oppsett, opptatt, &signer)).collect();
        let logg = (!self.sendes.logg.is_empty()).then(|| {
            json!({
                "tittel": tx("send.logg"),
                "sender": opptatt.then(|| tx("send.sender")),
                "linjer": self.sendes.logg.iter().map(|(l, feil)| json!({"tekst": uten_fnr(l), "feil": feil})).collect::<Vec<_>>(),
                "tekst": uten_fnr(&self.sendes.logg.iter().map(|(l, _)| l.as_str()).collect::<Vec<_>>().join("\n")),
                "kopier": {"knapp": tx("felles.kopier"), "hjelp": tx("send.kopier.hjelp")},
            })
        });
        json!({
            "tittel": tf(u, "send.tittel", &[("aar", &at)]), "undertittel": tf(u, "send.undertittel", &[("aar", &at)]),
            "oversikt": oversikt,
            "miljo": klar_oppsett.then(|| json!({"id": miljo.navn(), "tekst": if miljo == Miljo::Prod { tx("send.miljo.prod") } else { tx("send.miljo.test") }, "advarsel": miljo == Miljo::Prod})),
            "annet_sted": inn::sendes_annet_sted(rot, aar).then(|| tx("send.annet_sted")),
            "logg": logg,
            "signer": self.sendes.innboks.as_deref().map(signer),
            "hva_tittel": tx("send.hva"),
            "rader": rader,
            // Uten Maskinporten kan ingenting sendes: da står oppsettet først. Ellers står det sist.
            "oppsett_foerst": !klar_oppsett,
            "maskinporten": self.maskinporten(&mappe, &oppsatt, opptatt),
        })
    }

    fn sendrad(&self, rot: &Path, h: Hva, miljo: Miljo, oppsatt: bool, opptatt: bool, signer: &dyn Fn(&str) -> Value) -> Value {
        let (u, aar) = (&self.u, self.aar);
        let tx = |id: &str| t(u, id);
        let klar = inn::klar(rot, aar, h, miljo, u);
        let status = inn::status(rot, aar, h, &self.sendes.lokalt);
        let kv = status.kvittering().cloned();
        let paa_ordentlig = matches!(&status, Status::Sendt(k) if k.miljo == Miljo::Prod);
        let (merke, klasse) = inn::merke(&klar, &status, u);
        let filer = match &klar {
            Klar::Ja { filer, .. } => filer.clone(),
            _ => inn::filer(rot, aar, h),
        };
        let merknad = match &klar {
            Klar::Sperret(grunn) => Some((uten_kommandoer(&uten_fnr(grunn)), "warning")),
            Klar::Kommer => Some((tx("send.kommer.tekst"), "dim")),
            Klar::Ja { .. } if !oppsatt => Some((tx("send.sett_opp_foerst"), "dim")),
            Klar::Ja { .. } => None,
        };
        let usikker = (status == Status::Usikker).then(|| {
            json!({"tekst": tx("send.usikker.tekst"), "innboks": miljo.altinn_innboks(), "aapne_innboks": tx("send.aapne_innboks"), "ligger_der": tx("send.ligger_der"), "ligger_ikke_der": tx("send.ligger_ikke_der"), "aktiv": !opptatt})
        });
        let (knapp, rettes) = match &status {
            Status::Usikker | Status::Sender => (Value::Null, Value::Null),
            _ if klar == Klar::Kommer => (Value::Null, Value::Null),
            _ if !inn::kan_sendes_igjen(h, &status) => (Value::Null, json!(tx("send.rettes_i_altinn"))),
            _ => {
                let kan = matches!(klar, Klar::Ja { .. }) && oppsatt && !opptatt;
                (json!({"tekst": if kv.is_some() { tx("send.knapp.igjen") } else { tx("send.knapp") }, "aktiv": kan, "framhevet": kan && kv.is_none()}), Value::Null)
            }
        };
        let signer = (h == Hva::Aarsregnskap && matches!(status, Status::Sendt(_)) && self.sendes.innboks.is_none()).then(|| signer(kv.as_ref().map_or(miljo, |k| k.miljo).altinn_innboks()));
        json!({
            "hva": h.navn(), "tittel": h.tittel(u), "til": h.til(u), "status": status.navn(), "paa_ordentlig": paa_ordentlig,
            "merke": {"tekst": merke, "klasse": klasse},
            "kvittering": kv.as_ref().map(|k| inn::kvitteringslinje(h, k, u)),
            "filer_tittel": (!filer.is_empty()).then(|| tf(u, "send.filer", &[("aar", &aar.to_string())])), "filer": filer,
            "merknad": merknad.map(|(tekst, klasse)| json!({"tekst": tekst, "klasse": klasse})),
            "usikker": usikker, "knapp": knapp, "rettes_i_altinn": rettes, "signer": signer,
        })
    }

    fn maskinporten(&self, mappe: &Path, oppsatt: &Oppsett, opptatt: bool) -> Value {
        let u = &self.u;
        let tx = |id: &str| t(u, id);
        let offentlig = kort_sti(&mappe.join(mp::OFFENTLIGFIL));
        let (status, klasse) = match oppsatt {
            Oppsett::Klar { .. } => (tx("send.maskinporten.klar"), "success"),
            _ => (tx("send.maskinporten.mangler"), "warning"),
        };
        let (ledetekst, test, prod) = inn::miljovalg();
        let felt = json!({"klient_id": tx("send.klient_id"), "kid": tx("send.kid"), "lagre": tx("send.lagre"), "aktiv": !opptatt});
        let mut v = json!({
            "tittel": tx("send.maskinporten"), "status": {"tekst": status, "klasse": klasse}, "klar": matches!(oppsatt, Oppsett::Klar { .. }),
            "felt": felt,
            "proev": {"knapp": tx("send.proev"), "hjelp": tx("send.proev.hjelp"), "aktiv": !opptatt && matches!(oppsatt, Oppsett::Klar { .. })},
            "svar": melding(&self.sendes.oppsett_svar),
        });
        match oppsatt {
            Oppsett::Klar { klient_id, miljo } => {
                v["oppsatt"] = json!(tf(u, "send.maskinporten.oppsatt", &[("klient", klient_id), ("miljo", &miljo.vist())]));
                v["miljovalg"] = json!({"ledetekst": ledetekst, "valg": [{"miljo": "test", "navn": test}, {"miljo": "produksjon", "navn": prod}], "valgt": miljo.navn(), "aktiv": !opptatt});
                v["endre_klient"] = json!(inn::endre_klient());
                v["filer"] = json!(tf(u, "send.maskinporten.filer", &[("mappe", &kort_sti(mappe))]));
            }
            _ => {
                let har_noekkel = *oppsatt != Oppsett::IngenNoekkel;
                v["hva"] = json!(tx("send.maskinporten.hva"));
                v["steg"] = json!({
                    "noekkel": tf(u, "send.steg.noekkel", &[("mappe", &kort_sti(mappe))]),
                    "noekkel_finnes": har_noekkel.then(|| tf(u, "send.maskinporten.noekkel_finnes", &[("fil", &offentlig)])),
                    "lag_noekkel": (!har_noekkel).then(|| json!({"knapp": tx("send.lag_noekkel"), "aktiv": !opptatt})),
                    "klient": tx("send.steg.klient"), "last_opp": tf(u, "send.maskinporten.last_opp", &[("fil", &offentlig)]),
                    "id": tx("send.steg.id"),
                    "grunn": match oppsatt { Oppsett::Ufullstendig(g) if har_noekkel && mappe.join(mp::OPPSETTFIL).exists() => Some(g.clone()), _ => None },
                    "proev": tx("send.steg.proev"), "les_mer": tx("send.maskinporten.les_mer"),
                });
                v["felt"]["framhevet"] = json!(har_noekkel);
            }
        }
        v
    }

    fn lagring(&self, rot: &Path) -> Value {
        use ekorn_core::vindu::lager as vl;
        // Uten hjemmemappe vet ikke Ekorn hvor nøklene ligger: det er alt siden sier.
        let oppsett = match Lageroppsett::fra_miljo() {
            Ok(o) => o,
            Err(e) => return json!({"sammendrag": e, "melding": melding(&self.lagring.melding)}),
        };
        let s = vl::side(rot, &oppsett, i_dag());
        let nt = vl::noekkeltekster();
        let tk = vl::skjematekster();
        let (maater, maater_hjelp) = vl::maater(&oppsett);
        json!({
            "tittel": s.tittel, "sammendrag": s.sammendrag, "minst": s.minst, "melding": melding(&self.lagring.melding),
            // Lista over hvem som kan lese kopiene, når eieren ikke har godkjent den (`lager_godkjenn`).
            "mottakere": s.mottakere.as_ref().map(|m| json!({"tittel": m.tittel, "tekst": m.tekst, "nokler": m.nokler, "knapp": m.knapp})),
            "steg": s.steg.as_ref().map(|st| json!({"nr": st.nr, "overskrift": st.overskrift, "tittel": st.tittel, "setning": st.setning, "id": st.id,
                "knapp": st.knapp.as_ref().map(|(knapp, verdi)| json!({"knapp": knapp, "verdi": verdi}))})),
            "noekkel": {
                "finnes": s.noekkel_finnes,
                // Nøkkelfila er borte: den offentlige delen en nøkkelring kan ha en kopi av.
                "savnet": vl::savnet_noekkel(rot, &oppsett),
                "ta_vare": nt.ta_vare, "ta_vare_tekst": nt.ta_vare_tekst, "ark": nt.ark, "kopier": nt.kopier, "kopiert": nt.kopiert, "i_ringen": nt.i_ringen,
                "fra_ringen_tittel": nt.fra_ringen_tittel, "fra_ringen_tekst": nt.fra_ringen_tekst, "hent_fra_ringen": nt.hent_fra_ringen, "ikke_i_ringen": nt.ikke_i_ringen,
            },
            "steder_tittel": s.steder_tittel,
            "steder": s.steder.iter().map(|st| json!({"navn": st.navn, "under": st.under, "farge": st.farge, "farge_hjelp": st.farge_hjelp})).collect::<Vec<_>>(),
            "proev": s.proev, "fjern_hjelp": s.fjern_hjelp, "kontroller": s.kontroller,
            "aar_tittel": s.aar_tittel, "aar": s.aar.iter().map(|a| json!({"aar": a.aar, "tekst": a.tekst, "kan_hentes": a.kan_hentes})).collect::<Vec<_>>(), "hent": s.hent,
            // Kopien av det som ikke er låst (`lager_arbeidskopi` med `tekst` «paa» eller «av»).
            "arbeidskopi": s.arbeidskopi.as_ref().map(|a| json!({"tittel": a.tittel, "tekst": a.tekst, "knapp": a.knapp, "paa": a.paa})),
            "merk_tittel": s.merk_tittel, "advarsler": s.advarsler,
            "legg_til_tittel": s.legg_til_tittel,
            "maater": maater.iter().map(|m| json!({"id": m.id, "tittel": m.tittel, "under": m.under, "adresse": m.adresse})).collect::<Vec<_>>(),
            "maater_hjelp": maater_hjelp,
            "skjema": {
                "tilbake": tk.tilbake, "kode": tk.kode, "kode_knapp": tk.kode_knapp,
                "mappe": tk.mappe, "mappe_land": tk.mappe_land, "mappe_knapp": tk.mappe_knapp, "mappe_dialog": tk.mappe_dialog,
                "s3_tittel": tk.s3_tittel, "s3_tekst": tk.s3_tekst, "s3_felt": tk.s3_felt.iter().map(|(id, l)| json!({"id": id, "ledetekst": l, "hemmelig": *id == "hemmelig"})).collect::<Vec<_>>(),
                "s3_land": tk.s3_land, "s3_knapp": tk.s3_knapp,
                "land": vl::land().iter().map(|(k, n)| json!({"land": k, "navn": n})).collect::<Vec<_>>(),
            },
            "sted": self.lagring.om.as_ref().map(|om| json!({"adresse": om.adresse, "linje": om.linje, "forklaring": om.forklaring, "aapent": om.aapent, "knapp": om.knapp, "fullt": om.fullt})),
            "drift": s.drift,
        })
    }
}
