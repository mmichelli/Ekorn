//! Veiviseren som skjerm: de samme spørsmålene som `ekorn foer`, ett om gangen. Skjermen
//! tegner bare det kjernen gir (`ekorn_core::vindu::veiviser`), og lagrer ingenting selv.

use std::rc::Rc;

use adw::prelude::*;
use ekorn_core::vindu::veiviser::{self as vv, Angre, Innhold};
use ekorn_core::vindu::{self, steg};
use ekorn_core::{i_dag, logg};
use gtk::gio;

use crate::bevegelse::{self, Sist};
use crate::deler::{alle_aar, etikett, framhev, luft, med_tast, melding, overskrift, pille, tittel, vist, Side};
use crate::utseende::uts;
use crate::{Skjerm, Ui};

/// Det som trengs for å lese svaret ut av skjemaet når «Svar» trykkes.
struct Valgrad {
    id: String,
    kort: gtk::Box,
    knapp: gtk::CheckButton,
    felt: Vec<(String, Feltverdi)>,
}

impl Valgrad {
    /// Grunnen til at svaret ikke kunne brukes, nederst på kortet som er valgt. Markøren står i
    /// feltet, så det er bare å skrive på nytt.
    fn avvis(&self, side: &Side, feil: &gtk::Label, grunn: &str) {
        fjern_feil(feil);
        feil.set_label(&vist(grunn));
        self.kort.append(feil);
        if let Some((_, felt)) = self.felt.first() {
            felt.widget().grab_focus();
        }
        // Med ett felt er det det som er galt. Med flere sier grunnen hvilket.
        if let [(_, felt)] = self.felt.as_slice() {
            felt.widget().add_css_class("error");
        }
        side.rull_fram_naar_klar(&self.kort);
    }
}

/// Tar grunnen bort igjen, når eieren retter svaret eller velger et annet.
fn fjern_feil(feil: &gtk::Label) {
    if let Some(kort) = feil.parent().and_downcast::<gtk::Box>() {
        kort.remove(feil);
    }
}

enum Feltverdi {
    Tekst(gtk::Entry),
    Liste(gtk::DropDown, Vec<String>),
}

impl Feltverdi {
    fn widget(&self) -> gtk::Widget {
        match self {
            Self::Tekst(e) => e.clone().upcast(),
            Self::Liste(d, _) => d.clone().upcast(),
        }
    }

    fn verdi(&self) -> String {
        match self {
            Self::Tekst(e) => e.text().trim().to_string(),
            Self::Liste(d, ider) => ider.get(d.selected() as usize).cloned().unwrap_or_default(),
        }
    }
}

/// Fører det som skjedde i loggen og viser det øverst.
fn kvitter(ui: &Rc<Ui>, resultat: Result<String, String>) {
    let _ = logg::foer_svar(&ui.rot, "foer", Some(ui.aar.get()), &resultat);
    *ui.kvittering.borrow_mut() = Some(match resultat {
        Ok(t) => (t, false),
        Err(t) => (t, true),
    });
    ui.veiviser.til_toppen();
    ui.oppdater();
}

fn angreknapp(ui: &Rc<Ui>, a: &Angre) -> gtk::Button {
    let k = pille(&a.knapp, &a.hjelp);
    let (u, id) = (ui.clone(), a.id.clone());
    k.connect_clicked(move |_| kvitter(&u, steg::angre(&u.rot, u.aar.get(), id.as_deref())));
    k
}

pub fn tegn(ui: &Rc<Ui>) {
    let (aar, side) = (ui.aar.get(), &ui.veiviser);
    side.toem();
    let s = uts(|u| vv::side(&ui.rot, aar, u));
    side.legg(&tittel(&s.tittel));
    let mut naa = Sist { aar, gjort: 0, alt: 0, side: sidenavn(&s.innhold) };
    let framdrift = gtk::ProgressBar::builder().hexpand(true).valign(gtk::Align::Center).visible(false).build();
    if let Some((gjort, alt)) = s.framdrift {
        framdrift.set_visible(true);
        naa.gjort = gjort;
        naa.alt = alt;
    }
    let foer = ui.veiviser_sist.replace(Some(naa.clone()));
    let vei = foer.as_ref().and_then(|f| naa.vei_fra(f));
    let ny_side = foer.as_ref().is_none_or(|f| f.side != naa.side || f.aar != naa.aar);
    let topp = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    topp.append(&etikett(&s.undertittel, &["dim-label"]));
    topp.append(&framdrift);
    side.legg(&topp);
    // Tittelen og framdriften står stille. Det under er det som kommer og går.
    let hode = side.deler_fra(0).len();
    bevegelse::framdrift(&framdrift, foer.filter(|f| f.aar == aar && f.alt > 0).map_or(naa.andel(), |f| f.andel()), naa.andel());
    if let Some((tekst, feil)) = &*ui.kvittering.borrow() {
        // Et lagret svar kvitteres i én stille linje. Det er spørsmålet eieren skal se.
        if *feil {
            side.legg(&melding(tekst, true));
        } else {
            let linje = gtk::Box::new(gtk::Orientation::Horizontal, 6);
            let merke = gtk::Label::builder().label("✓").valign(gtk::Align::Start).css_classes(["caption", "ferdig"]).build();
            linje.append(&merke);
            let ord = etikett(&crate::deler::uten_fnr(tekst), &["caption", "dim-label"]);
            ord.set_hexpand(true);
            linje.append(&ord);
            bevegelse::hake(&merke);
            side.legg(&linje);
        }
    }
    let mut foerste = None;
    match &s.innhold {
        Innhold::Laast { tittel, tekst } => {
            side.legg(&etikett(tittel, &["section"]));
            side.legg(&etikett(tekst, &[]));
            side.knapper(&[alle_aar()]);
        }
        Innhold::Bank { tittel, tekst, lokalt, knapp, dialog, filter } => tegn_fil(ui, tittel, tekst, lokalt, knapp, dialog, filter, steg::bank, None),
        Innhold::Megler { tittel, tekst, lokalt, knapp, dialog, filter, ta_tilbake } => tegn_fil(ui, tittel, tekst, lokalt, knapp, dialog, filter, steg::megler, ta_tilbake.as_ref()),
        Innhold::KanIkkeStarte { tittel, feil } => {
            side.legg(&etikett(tittel, &["section"]));
            side.legg(&melding(feil, true));
            side.knapper(&[alle_aar()]);
        }
        Innhold::Utenfor { tittel, grunn, gjennomgang: (knapp, hjelp), ta_tilbake } => {
            side.legg(&etikett(tittel, &["section", "warning"]));
            side.legg(&etikett(grunn, &[]));
            let mut knapper = vec![alle_aar()];
            knapper.extend(ta_tilbake.as_ref().map(|a| angreknapp(ui, a)));
            // Veien videre er regnskapsføreren, med det Ekorn har kommet fram til.
            let videre = framhev(pille(knapp, hjelp));
            let u = ui.clone();
            videre.connect_clicked(move |_| u.vis(Skjerm::Gjennomgang, aar));
            knapper.push(videre);
            side.knapper(&knapper);
        }
        Innhold::Spoersmaal(sp) => foerste = tegn_spoersmaal(ui, sp),
        Innhold::Ferdig(f) => tegn_ferdig(ui, f),
    }
    if let Some((overskrift, aapen, steg)) = &s.ferdige {
        tegn_ferdige_steg(ui, overskrift, *aapen, steg);
    }
    if let Some(vei) = vei {
        bevegelse::inn(&side.deler_fra(hode), vei);
    }
    // En ny side tar tastaturet: piltastene velger svaret med en gang. Tegnes den samme siden
    // på nytt, blir markøren der den er.
    if ny_side {
        let maal = foerste.map(|k| k.upcast::<gtk::Widget>()).or_else(|| ui.svarknapp.borrow().clone().map(|k| k.upcast()));
        if let Some(maal) = maal {
            maal.grab_focus();
        }
    }
}

/// Det som skiller denne siden av veiviseren fra den forrige.
fn sidenavn(innhold: &Innhold) -> String {
    match innhold {
        Innhold::Laast { .. } => "laast".into(),
        Innhold::Bank { .. } => "bank".into(),
        Innhold::Megler { .. } => "megler".into(),
        Innhold::KanIkkeStarte { .. } => "kan-ikke-starte".into(),
        Innhold::Utenfor { .. } => "utenfor".into(),
        Innhold::Spoersmaal(s) => format!("{} {}", s.id, s.tekst),
        Innhold::Ferdig(_) => "ferdig".into(),
    }
}

/// Siden som ber om en fil: fila fra banken, eller fila fra megleren. `hent` legger den inn i
/// året, og `ta_tilbake` er svaret som ba om den.
#[allow(clippy::too_many_arguments)]
fn tegn_fil(ui: &Rc<Ui>, tittel: &str, tekst: &str, lokalt: &str, knapp: &str, dialog: &str, filter: &str, hent: fn(&std::path::Path, i32, &std::path::Path) -> Result<String, String>, ta_tilbake: Option<&Angre>) {
    let side = &ui.veiviser;
    side.legg(&etikett(tittel, &["section"]));
    side.legg(&etikett(tekst, &[]));
    side.legg(&etikett(lokalt, &["dim-label"]));
    let velg = med_tast(framhev(pille(knapp, "")), "svar");
    let (u, dialog, filter) = (ui.clone(), dialog.to_string(), filter.to_string());
    velg.connect_clicked(move |_| {
        let f = gtk::FileFilter::new();
        f.set_name(Some(&filter));
        f.add_suffix("csv");
        f.add_suffix("txt");
        let filtre = gio::ListStore::new::<gtk::FileFilter>();
        filtre.append(&f);
        let d = gtk::FileDialog::builder().title(dialog.as_str()).modal(true).filters(&filtre).build();
        let u2 = u.clone();
        d.open(Some(&u.win), gio::Cancellable::NONE, move |valgt| {
            if let Some(sti) = valgt.ok().and_then(|f| f.path()) {
                kvitter(&u2, hent(&u2.rot, u2.aar.get(), &sti));
            }
        });
    });
    *ui.svarknapp.borrow_mut() = Some(velg.clone());
    let mut knapper = vec![alle_aar()];
    knapper.extend(ta_tilbake.map(|a| angreknapp(ui, a)));
    knapper.push(velg);
    side.knapper(&knapper);
}

/// Et trykk hvor som helst på kortet velger svaret, og setter markøren i det første feltet.
/// Med tastatur og skjermleser er det fortsatt valgknappen som velges.
fn hele_kortet_velger(kort: &gtk::Box, knapp: &gtk::CheckButton, foerste: Option<gtk::Widget>) {
    kort.add_css_class("kan-velges");
    // Trykket går til kortet, også når det treffer selve valgknappen.
    knapp.set_can_target(false);
    let trykk = gtk::GestureClick::new();
    let knapp = knapp.clone();
    trykk.connect_released(move |_, _, _, _| {
        if knapp.is_active() {
            return;
        }
        knapp.set_active(true);
        let maal = foerste.clone().unwrap_or_else(|| knapp.clone().upcast());
        maal.grab_focus();
    });
    kort.add_controller(trykk);
}

/// Tegner spørsmålet. Gir det første svaret som kan velges, der tastaturet skal stå.
fn tegn_spoersmaal(ui: &Rc<Ui>, s: &vv::Spoersmaal) -> Option<gtk::CheckButton> {
    let side = &ui.veiviser;
    let hode = overskrift(&s.tittel);
    hode.set_margin_top(luft(8));
    side.legg(&hode);
    side.legg(&etikett(&s.tekst, &["section"]));
    for h in &s.hjelp {
        side.legg(&etikett(h, &["dim-label"]));
    }
    if let Some(lov) = &s.lov {
        side.legg(&etikett(lov, &["caption", "dim-label"]));
    }

    // Et lagret svar som ikke kan brukes lenger, sies før valgene.
    if let Some(f) = &s.feil {
        side.legg(&melding(f, true));
    }
    let feil = melding("", true);
    feil.set_margin_start(28);
    feil.set_margin_top(4);

    let svarknapp = med_tast(framhev(pille(&s.svar, &s.svar_hjelp)), "svar");
    svarknapp.set_sensitive(false);
    let liste = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(luft(8)).build();
    let mut rader: Vec<Valgrad> = Vec::new();
    let mut gruppe: Option<gtk::CheckButton> = None;
    for valg in &s.valg {
        let kort = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(4).css_classes(["card", "valg", "svarkort"]).build();
        let knapp = gtk::CheckButton::new();
        // Teksten brytes over flere linjer i den smale kolonnen.
        let navn = etikett(&valg.tekst, &["navn"]);
        knapp.set_child(Some(&navn));
        if let Some(g) = &gruppe {
            knapp.set_group(Some(g));
        } else {
            gruppe = Some(knapp.clone());
        }
        kort.append(&knapp);
        let forklaring = etikett(&valg.forklaring, &["dim-label"]);
        forklaring.set_margin_start(28);
        kort.append(&forklaring);
        // Advarslene på et valg er Ekorns egne, og står alltid.
        for advarsel in [&valg.utenfor, &valg.sperret].into_iter().flatten() {
            let l = etikett(advarsel, &["caption", "warning"]);
            l.set_margin_start(28);
            kort.append(&l);
        }
        if valg.sperret.is_some() {
            knapp.set_sensitive(false);
        }
        let feltboks = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(6).margin_start(28).margin_top(6).build();
        let mut felt = Vec::new();
        for f in &valg.felt {
            feltboks.append(&etikett(&f.ledetekst, &["caption-heading"]));
            let verdi = if f.slag == "valg" {
                let tekster: Vec<&str> = f.alternativer.iter().map(|(_, t)| t.as_str()).collect();
                let d = gtk::DropDown::from_strings(&tekster);
                d.set_halign(gtk::Align::Start);
                feltboks.append(&d);
                Feltverdi::Liste(d, f.alternativer.iter().map(|(id, _)| id.clone()).collect())
            } else {
                let e = gtk::Entry::builder().width_chars(24).halign(gtk::Align::Start).build();
                if f.slag == "belop" {
                    e.set_input_purpose(gtk::InputPurpose::Number);
                }
                let k = svarknapp.clone();
                e.connect_activate(move |_| k.emit_clicked());
                let feil = feil.clone();
                e.connect_changed(move |e| {
                    e.remove_css_class("error");
                    fjern_feil(&feil);
                });
                feltboks.append(&e);
                Feltverdi::Tekst(e)
            };
            felt.push((f.id.clone(), verdi));
        }
        if !valg.felt.is_empty() {
            let fold = gtk::Revealer::builder().transition_type(gtk::RevealerTransitionType::SlideDown).transition_duration(if bevegelse::rolig() { 0 } else { bevegelse::FOLD }).child(&feltboks).build();
            kort.append(&fold);
            knapp.bind_property("active", &fold, "reveal-child").sync_create().build();
            // Feltene kan folde seg ut under kanten av vinduet: rull til kortet er helt framme.
            let (ui, kort) = (ui.clone(), kort.downgrade());
            fold.connect_child_revealed_notify(move |f| {
                if let Some(kort) = kort.upgrade().filter(|_| f.is_child_revealed()) {
                    ui.veiviser.rull_fram(&kort);
                }
            });
        }
        if valg.sperret.is_none() {
            hele_kortet_velger(&kort, &knapp, felt.first().map(|(_, f)| f.widget()));
        }
        let (k, svarkort, grunn) = (svarknapp.clone(), kort.downgrade(), feil.clone());
        knapp.connect_toggled(move |b| {
            let Some(svarkort) = svarkort.upgrade() else { return };
            if b.is_active() {
                fjern_feil(&grunn);
                k.set_sensitive(true);
                svarkort.add_css_class("valgt");
            } else {
                svarkort.remove_css_class("valgt");
            }
        });
        liste.append(&kort);
        rader.push(Valgrad { id: valg.id.clone(), kort, knapp, felt });
    }
    side.legg(&liste);
    let foerste = rader.iter().map(|r| &r.knapp).find(|k| k.is_sensitive()).cloned();

    let u = ui.clone();
    svarknapp.connect_clicked(move |_| {
        let Some(rad) = rader.iter().find(|r| r.knapp.is_active()) else { return };
        let verdier: Vec<(String, String)> = rad.felt.iter().map(|(id, w)| (id.clone(), w.verdi())).collect();
        // Spørsmålet slik kjernen har det nå: det er det svaret gjelder.
        let aar = u.aar.get();
        let Some(naa) = ekorn_core::kjerne::veiviser_naa(&u.rot, aar).ok().and_then(|v| v.neste) else { return kvitter(&u, Err(steg::intet_spoersmaal())) };
        match steg::svar(&u.rot, aar, &naa, &rad.id, &verdier) {
            Ok(steg::Svar::Lagret(t)) => kvitter(&u, Ok(t)),
            // Et svar som ikke kan brukes lagres ikke, og skjemaet står som det var.
            Ok(steg::Svar::IkkeLagret(grunn)) => rad.avvis(&u.veiviser, &feil, &grunn),
            Err(e) => kvitter(&u, Err(e)),
        }
    });
    side.legg(&etikett(&s.lagres, &["caption", "dim-label"]));
    // Knappen står under skjemaet, ikke ved siden av «Svar».
    if let Some(a) = &s.angre {
        let k = med_tast(angreknapp(ui, a), "angre");
        k.add_css_class("flat");
        k.set_halign(gtk::Align::Start);
        *ui.angreknapp.borrow_mut() = Some(k.clone());
        side.legg(&k);
    }
    *ui.svarknapp.borrow_mut() = Some(svarknapp.clone());
    side.knapper(&[alle_aar(), svarknapp]);
    foerste
}

fn tegn_ferdig(ui: &Rc<Ui>, f: &vv::Ferdig) {
    let side = &ui.veiviser;
    let hode = etikett(&f.tittel, &["section"]);
    hode.set_margin_top(luft(8));
    side.legg(&hode);
    side.legg(&etikett(&f.tekst, &[]));

    let tall = gtk::Grid::builder().column_spacing(24).row_spacing(4).css_classes(["card", "valg"]).build();
    for (i, (navn, verdi)) in f.noekkeltall.iter().enumerate() {
        tall.attach(&etikett(navn, &[]), 0, i as i32, 1, 1);
        tall.attach(&gtk::Label::builder().label(verdi.as_str()).xalign(1.0).hexpand(true).css_classes(["numeric"]).build(), 1, i as i32, 1, 1);
    }
    side.legg(&tall);

    if let Some((overskriften, flagg)) = &f.merk {
        side.legg(&overskrift(overskriften));
        for fl in flagg {
            // Bare merket har varselfargen: en hel avsnitt i farge er tungt å lese.
            let rad = gtk::Box::new(gtk::Orientation::Horizontal, 8);
            rad.append(&gtk::Label::builder().label("●").valign(gtk::Align::Start).css_classes(["warning", "caption"]).margin_top(5).build());
            let tekst = etikett(fl, &[]);
            tekst.set_hexpand(true);
            rad.append(&tekst);
            side.legg(&rad);
        }
    }
    if let Some((overskriften, merknader)) = &f.merknader {
        side.legg(&overskrift(overskriften));
        for m in merknader {
            side.legg(&etikett(&format!("•  {m}"), &[]));
        }
    }

    // «Angre forrige svar», med tasten sin. Tasten trykker på denne knappen.
    let angre = med_tast(angreknapp(ui, &f.angre), "angre");
    *ui.angreknapp.borrow_mut() = Some(angre.clone());
    let mut knapper = vec![alle_aar()];
    if let Some(sk) = &f.skriv {
        let skriv = if sk.erstatt {
            let k = pille(&sk.knapp, &sk.hjelp);
            k.remove_css_class("flat");
            k.add_css_class("destructive-action");
            k
        } else {
            med_tast(framhev(pille(&sk.knapp, &sk.hjelp)), "svar")
        };
        let (u, erstatt, bekreft) = (ui.clone(), sk.erstatt, sk.bekreft.clone());
        let vist = std::time::Instant::now();
        skriv.connect_clicked(move |k| {
            // Knappen står der «Svar» nettopp sto. Det andre trykket i et dobbelttrykk hører til
            // svaret, og skal ikke hoppe over tallene eieren skal se over.
            if vist.elapsed().as_millis() < k.settings().gtk_double_click_time().max(0) as u128 {
                return;
            }
            let aar = u.aar.get();
            let skrevet = move |u: &Rc<Ui>, r: Result<String, String>| {
                let gikk = r.is_ok();
                kvitter(u, r);
                if gikk {
                    tips_skrevet(u, aar);
                }
            };
            match &bekreft {
                // Svar fra en assistent: eieren ser dem og skriver det dialogen ber om først.
                Some(b) => {
                    let (u2, sett) = (u.clone(), b.avtrykk.clone());
                    crate::steg::bekreft(&u, b, move |ord| skrevet(&u2, steg::bekreft_og_skriv(&u2.rot, aar, erstatt, &ord, &sett, &i_dag().to_string())));
                }
                None => skrevet(&u, steg::skriv(&u.rot, aar, erstatt, &i_dag().to_string())),
            }
        });
        match &sk.advarsel {
            Some(a) => side.legg(&etikett(a, &["warning"])),
            None => *ui.svarknapp.borrow_mut() = Some(skriv.clone()),
        }
        knapper.push(skriv);
    }
    if let Some((overskriften, linjer)) = &f.gjenstaar {
        side.legg(&overskrift(overskriften));
        for l in linjer {
            side.legg(&etikett(l, &[]));
        }
    }
    if let Some((navn, hjelp)) = &f.til_bilag {
        let k = pille(navn, hjelp);
        let u = ui.clone();
        k.connect_clicked(move |_| u.vis(Skjerm::Bilag, u.aar.get()));
        knapper.push(framhev(k));
    }
    // På siden, som ved spørsmålene, og ikke i linja, der et dobbelttrykk på «Svar» ville tatt
    // tilbake svaret.
    angre.add_css_class("flat");
    angre.set_halign(gtk::Align::Start);
    side.legg(&angre);
    side.knapper(&knapper);
}

/// Tipset etter at regnskapet er skrevet: bilagene er neste.
pub fn tips_skrevet(ui: &Rc<Ui>, aar: i32) {
    let u = ui.clone();
    let (tekst, knapp) = uts(|ut| (vindu::t(ut, "tips.skrevet"), vindu::t(ut, "tips.skrevet.knapp")));
    ui.gi_tips(&tekst, Some((&knapp, Box::new(move || u.vis(Skjerm::Bilag, aar)))));
}

/// Det som er gjort så langt, og hvorfor: det reglene avgjorde og det eieren svarte.
fn tegn_ferdige_steg(ui: &Rc<Ui>, overskrift: &str, aapen: bool, steg: &[vv::Steg]) {
    let boks = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(luft(10)).margin_top(8).build();
    for f in steg {
        let rad = gtk::Box::new(gtk::Orientation::Vertical, 1);
        rad.append(&etikett(&f.tittel, &["who"]));
        rad.append(&etikett(&f.utfall, &[]));
        rad.append(&etikett(&f.grunn, &["caption", "dim-label"]));
        if let Some(fl) = &f.flagg {
            rad.append(&etikett(fl, &["caption", "warning"]));
        }
        if let Some(a) = &f.ta_tilbake {
            let k = angreknapp(ui, a);
            k.set_halign(gtk::Align::Start);
            rad.append(&k);
        }
        boks.append(&rad);
    }
    let ekspander = gtk::Expander::builder().label(overskrift).child(&boks).margin_top(12).expanded(aapen).build();
    ui.veiviser.legg(&gtk::Separator::new(gtk::Orientation::Horizontal));
    ui.veiviser.legg(&ekspander);
}
