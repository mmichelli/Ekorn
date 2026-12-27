//! Selskapet i et skjema: det som ellers fylles inn i `selskap.yaml` med et tekstprogram.
//! Kjernen (`ekorn_core::skjema`) sjekker feltene og skriver fila fra malen, så
//! forklaringene står igjen der. Skjemaet åpnes når fila mangler, fortsatt har
//! eksempeldataene, eller er lagret herfra med en åpningsbalanse som ikke går opp ennå:
//! da står det som er lagret i feltene. Ellers rettes selskapets egne opplysninger i fila.
//!
//! Det som er feil, står ved feltet det gjelder. Linja øverst sier bare at ingenting er
//! lagret. En åpningsbalanse som ikke går opp, stopper ikke lagringen.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use adw::prelude::*;
use ekorn_core::skjema::{self, Skjema};
use ekorn_core::vindu::skjema as vs;
use ekorn_core::{brreg, logg};
use gtk::{gio, glib};

use crate::Ui;

/// Et felt: raden det skrives i, og raden under der det som er feil står.
struct Feltrad {
    id: &'static str,
    rad: gtk::Widget,
    melding: gtk::ListBoxRow,
    tekst: gtk::Label,
}

impl Feltrad {
    fn redigerbar(&self) -> &gtk::Editable {
        self.rad.dynamic_cast_ref::<gtk::Editable>().expect("en tekstrad")
    }

    /// Merker feltet og viser meldingene, eller fjerner merkingen.
    fn vis(&self, meldinger: &[&String]) {
        if meldinger.is_empty() {
            self.rad.remove_css_class("error");
            self.melding.set_visible(false);
        } else {
            self.rad.add_css_class("error");
            self.tekst.set_text(&meldinger.iter().map(|m| m.as_str()).collect::<Vec<_>>().join("\n"));
            self.melding.set_visible(true);
        }
    }
}

/// Lager raden for feltet, og raden for meldingen under, og legger dem til med `legg`.
fn feltrad(f: &vs::Felt, ledetekst: &str, legg: &dyn Fn(&gtk::Widget)) -> Feltrad {
    let rad: gtk::Widget = if f.slag == "hemmelig" {
        adw::PasswordEntryRow::builder().title(ledetekst).build().upcast()
    } else {
        let r = adw::EntryRow::builder().title(ledetekst).build();
        match f.slag {
            "tall" => r.set_input_purpose(gtk::InputPurpose::Number),
            "epost" => r.set_input_purpose(gtk::InputPurpose::Email),
            _ => {}
        }
        r.upcast()
    };
    let tekst = gtk::Label::builder().wrap(true).xalign(0.0).css_classes(["caption", "error"]).margin_start(12).margin_end(12).margin_top(4).margin_bottom(6).build();
    let melding = gtk::ListBoxRow::builder().activatable(false).selectable(false).focusable(false).child(&tekst).visible(false).build();
    legg(&rad);
    legg(melding.upcast_ref());
    Feltrad { id: f.id, rad, melding, tekst }
}

/// En rad i en liste (en aksjonær eller en eierpost): en utvidbar rad med feltene og en
/// knapp som fjerner den.
struct Listerad {
    rad: adw::ExpanderRow,
    felt: Vec<Feltrad>,
}

impl Listerad {
    fn verdi(&self, id: &str) -> String {
        self.felt.iter().find(|f| f.id == id).map(|f| f.redigerbar().text().to_string()).unwrap_or_default()
    }
}

struct Skjemaet {
    rot: PathBuf,
    /// Feltene i gruppene selskap og balanse.
    felt: Vec<Feltrad>,
    aksjonaerer: RefCell<Vec<Listerad>>,
    aksjonaergruppe: adw::PreferencesGroup,
    /// Det som gjelder alle aksjonærene: at det ikke er noen.
    aksjonaerfeil: gtk::Label,
    poster: RefCell<Vec<Listerad>>,
    postgruppe: adw::PreferencesGroup,
    postfeil: gtk::Label,
    /// Summen av åpningsbalansen, under feltene.
    sum: gtk::Label,
    /// Hva som ble hentet fra årsregnskapet, og hva som må sjekkes.
    regnskap: gtk::Label,
    /// Linja over «Lagre», når noe stopper lagringen.
    melding: gtk::Label,
    /// Hva som skjer når et felt endres: summen og feilene sjekkes på nytt.
    ved_endring: RefCell<Option<Rc<dyn Fn()>>>,
}

fn vis_tekst(l: &gtk::Label, tekst: &str, klasse: Option<&str>) {
    for k in ["error", "warning", "dim-label"] {
        l.remove_css_class(k);
    }
    if let Some(k) = klasse {
        l.add_css_class(k);
    }
    l.set_text(tekst);
    l.set_visible(!tekst.is_empty());
}

impl Skjemaet {
    fn feltet(&self, id: &str) -> Option<&Feltrad> {
        self.felt.iter().find(|f| f.id == id)
    }

    fn verdi(&self, id: &str) -> String {
        self.feltet(id).map(|f| f.redigerbar().text().to_string()).unwrap_or_default()
    }

    fn sett(&self, id: &str, verdi: &str) {
        if let Some(f) = self.feltet(id) {
            f.redigerbar().set_text(verdi);
        }
    }

    /// Skjemaet slik det står. Med `sjekk` også kjernens krav, med fødselsnumrene som er lagret.
    fn les(&self, sjekk: bool) -> (Skjema, Vec<(String, String)>) {
        let verdi = |id: &str| self.verdi(id);
        let (aksjonaerer, poster) = (self.aksjonaerer.borrow(), self.poster.borrow());
        let a: Vec<Box<dyn Fn(&str) -> String + '_>> = aksjonaerer.iter().map(|r| Box::new(move |id: &str| r.verdi(id)) as Box<dyn Fn(&str) -> String>).collect();
        let p: Vec<Box<dyn Fn(&str) -> String + '_>> = poster.iter().map(|r| Box::new(move |id: &str| r.verdi(id)) as Box<dyn Fn(&str) -> String>).collect();
        let a: Vec<vs::Leser> = a.iter().map(|b| b.as_ref()).collect();
        let p: Vec<vs::Leser> = p.iter().map(|b| b.as_ref()).collect();
        if sjekk { vs::feil(&self.rot, &verdi, &a, &p) } else { vs::les(&verdi, &a, &p) }
    }

    /// Summen av åpningsbalansen: dempet når den går opp, som en advarsel når den ikke gjør det.
    fn oppdater_sum(&self) {
        let (mut s, _) = self.les(false);
        // Det som står hos megler, står i fila og ikke i feltene.
        ekorn_core::skjema::fyll_fra_fil(&self.rot, &mut s);
        let (tekst, opp) = vs::balanse(&s);
        vis_tekst(&self.sum, &tekst, Some(if opp { "dim-label" } else { "warning" }));
    }

    /// Alt som er skrevet, for å se om noe er endret siden sist.
    fn tekstene(&self) -> Vec<String> {
        let (aksjonaerer, poster) = (self.aksjonaerer.borrow(), self.poster.borrow());
        self.felt.iter().chain(aksjonaerer.iter().chain(poster.iter()).flat_map(|r| &r.felt)).map(|f| f.redigerbar().text().to_string()).collect()
    }

    /// Setter markøren i det øverste feltet som er merket med en feil. Skjemaet ruller dit.
    fn til_foerste_feil(&self, skjemaet: &gtk::ScrolledWindow) {
        let (aksjonaerer, poster) = (self.aksjonaerer.borrow(), self.poster.borrow());
        let hoeyde = |w: &gtk::Widget| w.compute_bounds(skjemaet).map_or(f32::MAX, |b| b.y());
        let merkede = self.felt.iter().chain(aksjonaerer.iter().chain(poster.iter()).flat_map(|r| &r.felt)).map(|f| &f.rad).filter(|r| r.has_css_class("error"));
        if let Some(rad) = merkede.min_by(|a, b| hoeyde(a).total_cmp(&hoeyde(b))) {
            rad.grab_focus();
        }
    }

    /// Hver feil ved feltet den gjelder. Gir om noe stopper lagringen.
    fn merk(&self, feil: &[(String, String)]) -> bool {
        let ved = |id: &str| feil.iter().filter(|(f, _)| f == id).map(|(_, m)| m).collect::<Vec<_>>();
        for f in &self.felt {
            f.vis(&ved(f.id));
        }
        for (i, r) in self.aksjonaerer.borrow().iter().enumerate() {
            for f in &r.felt {
                f.vis(&ved(&format!("aksjonaer.{i}.{}", f.id)));
            }
            r.rad.set_expanded(r.rad.is_expanded() || r.felt.iter().any(|f| f.melding.is_visible()));
        }
        // Eierpostene har ikke nummer i feilene: feltet merkes i hver post, og meldingen står i gruppen.
        for r in self.poster.borrow().iter() {
            for f in &r.felt {
                let id = format!("eierpost.{}", f.id);
                if feil.iter().any(|(e, _)| *e == id) {
                    f.rad.add_css_class("error");
                } else {
                    f.rad.remove_css_class("error");
                }
            }
        }
        vis_tekst(&self.postfeil, &vs::ved_gruppen(feil, "eierposter").join("\n"), Some("error"));
        vis_tekst(&self.aksjonaerfeil, &vs::ved_gruppen(feil, "aksjonaerer").join("\n"), Some("error"));
        match vs::feilmelding(feil) {
            Some(m) => vis_tekst(&self.melding, &m, Some("error")),
            None => vis_tekst(&self.melding, "", None),
        }
        !feil.is_empty()
    }

    /// Sjekker på nytt mens det skrives, men bare når feilene alt vises: et felt som rettes,
    /// mister merkingen med en gang.
    fn endret(&self) {
        self.oppdater_sum();
        if self.melding.is_visible() || self.felt.iter().any(|f| f.melding.is_visible()) {
            let (_, feil) = self.les(true);
            self.merk(&feil);
        }
    }

    fn kobl(&self, e: &gtk::Editable) {
        let endret = self.ved_endring.borrow().clone();
        if let Some(endret) = endret {
            e.connect_changed(move |_| endret());
        }
    }

    /// Nummeret i overskriften på hver aksjonær, etter at en er fjernet.
    fn nummerer(&self) {
        for (i, r) in self.aksjonaerer.borrow().iter().enumerate() {
            r.rad.set_title(&vs::aksjonaer_tittel(i + 1));
        }
        for (i, r) in self.poster.borrow().iter().enumerate() {
            r.rad.set_title(&vs::post_tittel(i + 1));
        }
    }

    /// Setter inn det Enhetsregisteret vet. Resten står som eieren skrev det.
    fn fyll(&self, e: &brreg::Enhet) -> (String, bool) {
        let (mut s, _) = self.les(false);
        let (endret, linje, merk) = vs::fyll(&mut s, e);
        for (id, verdi) in endret {
            self.sett(id, &verdi);
        }
        (linje, merk)
    }
}

/// En ny utvidbar rad i gruppen, med feltene og en knapp som fjerner den.
fn listerad(sk: &Rc<Skjemaet>, aksjonaer: bool, verdier: &[(&'static str, String)], fnr_lagret: bool) {
    let (gruppe, liste) = if aksjonaer { (&sk.aksjonaergruppe, &sk.aksjonaerer) } else { (&sk.postgruppe, &sk.poster) };
    let nr = liste.borrow().len() + 1;
    let tittel = if aksjonaer { vs::aksjonaer_tittel(nr) } else { vs::post_tittel(nr) };
    let rad = adw::ExpanderRow::builder().title(tittel).expanded(true).build();
    let fjern = gtk::Button::builder().label(vs::tekster().fjern).valign(gtk::Align::Center).css_classes(["flat"]).build();
    rad.add_suffix(&fjern);
    let felt: Vec<Feltrad> = if aksjonaer { vs::aksjonaerfelt() } else { vs::postfelt() }
        .iter()
        .map(|f| {
            let ledetekst = if f.id == "fodselsnummer" && fnr_lagret { vs::fnr_lagret() } else { f.ledetekst.clone() };
            feltrad(f, &ledetekst, &|w| rad.add_row(w))
        })
        .collect();
    for f in &felt {
        if let Some((_, v)) = verdier.iter().find(|(id, _)| *id == f.id) {
            f.redigerbar().set_text(v);
        }
        sk.kobl(f.redigerbar());
    }
    gruppe.add(&rad);
    liste.borrow_mut().push(Listerad { rad: rad.clone(), felt });
    let (sk2, rad2) = (sk.clone(), rad.clone());
    fjern.connect_clicked(move |_| {
        let liste = if aksjonaer { &sk2.aksjonaerer } else { &sk2.poster };
        let gruppe = if aksjonaer { &sk2.aksjonaergruppe } else { &sk2.postgruppe };
        liste.borrow_mut().retain(|r| r.rad != rad2);
        gruppe.remove(&rad2);
        sk2.nummerer();
        sk2.endret();
    });
}

/// Åpner skjemaet. Har `selskap.yaml` selskapets egne opplysninger, sier den det i stedet.
pub fn aapne(ui: &Rc<Ui>) {
    if !skjema::kan_fylles(&ui.rot) {
        ui.toast(&vs::allerede_fylt());
        return;
    }
    let tk = vs::tekster();
    let side = adw::PreferencesPage::new();
    let melding = gtk::Label::builder().wrap(true).xalign(0.0).css_classes(["error"]).visible(false).margin_start(24).margin_end(24).margin_top(10).build();

    // Søket i Enhetsregisteret: det går ut av maskinen bare når eieren trykker «Søk».
    let finn = adw::PreferencesGroup::builder().title(tk.finn_tittel.as_str()).description(tk.finn_beskrivelse.as_str()).build();
    let sokefelt = adw::EntryRow::builder().title(tk.sokefelt.as_str()).build();
    let sok = gtk::Button::builder().label(tk.sok.as_str()).valign(gtk::Align::Center).css_classes(["pill"]).build();
    sokefelt.add_suffix(&sok);
    finn.add(&sokefelt);
    let sokestatus = gtk::Label::builder().wrap(true).xalign(0.0).css_classes(["caption", "dim-label"]).margin_top(6).visible(false).build();
    finn.add(&sokestatus);
    side.add(&finn);
    // Treffene har sin egen gruppe, så meldingen om søket står over dem og ikke under.
    let treffgruppe = adw::PreferencesGroup::builder().visible(false).build();
    side.add(&treffgruppe);

    // Gruppene og feltene er kjernens, så Mac og Windows spør om det samme.
    let mut felt = Vec::new();
    let (mut aksjonaergruppe, mut balansegruppe) = (None, None);
    // Balansen hentes med én knapp når den er levert før: den står over feltene, ikke etter dem.
    let liten = |klasser: &[&str]| gtk::Label::builder().wrap(true).xalign(0.0).css_classes(klasser).margin_top(6).visible(false).build();
    let hent = gtk::Button::builder().label(tk.hent_regnskap.as_str()).css_classes(["pill"]).halign(gtk::Align::Start).build();
    let hjelp = liten(&["caption", "dim-label"]);
    hjelp.set_text(&tk.hent_regnskap_hjelp);
    hjelp.set_visible(true);
    let regnskap = liten(&["caption"]);
    let henting = gtk::Box::builder().orientation(gtk::Orientation::Vertical).build();
    henting.append(&hent);
    henting.append(&hjelp);
    henting.append(&regnskap);
    for g in vs::grupper() {
        let mut gruppe = adw::PreferencesGroup::builder().title(g.tittel.as_str()).description(g.beskrivelse.as_str()).build();
        if g.id == "balanse" {
            // En gruppe legger alltid det som ikke er en rad, etter radene. Feltene får sin egen.
            gruppe.add(&henting);
            side.add(&gruppe);
            gruppe = adw::PreferencesGroup::new();
        }
        for f in &g.felt {
            felt.push(feltrad(f, &f.ledetekst, &|w| gruppe.add(w)));
        }
        side.add(&gruppe);
        match g.id {
            "aksjonaerer" => aksjonaergruppe = Some(gruppe),
            "balanse" => balansegruppe = Some(gruppe),
            _ => {}
        }
    }
    let aksjonaergruppe = aksjonaergruppe.expect("aksjonærene er en av gruppene");
    let balansegruppe = balansegruppe.expect("åpningsbalansen er en av gruppene");
    let ny_aksjonaer = gtk::Button::builder().label(tk.ny_aksjonaer.as_str()).css_classes(["pill", "flat"]).halign(gtk::Align::Start).margin_top(6).build();
    let aksjonaerfeil = liten(&["caption", "error"]);
    aksjonaergruppe.add(&aksjonaerfeil);
    aksjonaergruppe.add(&ny_aksjonaer);

    // Summen står rett under tallene.
    let sum = liten(&["caption", "dim-label"]);
    balansegruppe.add(&sum);

    let postgruppe = adw::PreferencesGroup::builder().title(tk.poster_tittel.as_str()).description(tk.poster_beskrivelse.as_str()).build();
    let ny_post = gtk::Button::builder().label(tk.ny_post.as_str()).css_classes(["pill", "flat"]).halign(gtk::Align::Start).margin_top(6).build();
    let postfeil = liten(&["caption", "error"]);
    postgruppe.add(&postfeil);
    postgruppe.add(&ny_post);
    side.add(&postgruppe);

    let sk = Rc::new(Skjemaet { rot: ui.rot.clone(), felt, aksjonaerer: RefCell::default(), aksjonaergruppe, aksjonaerfeil, poster: RefCell::default(), postgruppe, postfeil, sum, regnskap, melding: melding.clone(), ved_endring: RefCell::default() });
    {
        let s = Rc::downgrade(&sk);
        *sk.ved_endring.borrow_mut() = Some(Rc::new(move || {
            if let Some(s) = s.upgrade() {
                s.endret();
            }
        }));
    }
    for f in &sk.felt {
        sk.kobl(f.redigerbar());
    }

    // Åpnes skjemaet igjen for åpningsbalansen, står det som er lagret i feltene.
    match vs::lagret(&ui.rot) {
        Some(lagret) => {
            for (id, v) in vs::feltverdier(&lagret) {
                sk.sett(id, &v);
            }
            for a in &lagret.aksjonaerer {
                listerad(&sk, true, &vs::aksjonaer_verdier(a), skjema::har_lagret_fnr(&ui.rot, &a.navn));
            }
            for p in &lagret.eierposter {
                listerad(&sk, false, &vs::post_verdier(p), false);
            }
        }
        // Et nytt skjema har plass til den første aksjonæren.
        None => listerad(&sk, true, &[], false),
    }
    {
        let sk = sk.clone();
        ny_aksjonaer.connect_clicked(move |_| {
            listerad(&sk, true, &[], false);
            sk.endret();
        });
    }
    {
        let sk = sk.clone();
        ny_post.connect_clicked(move |_| {
            listerad(&sk, false, &[], false);
            sk.endret();
        });
    }
    sk.oppdater_sum();

    // Søket og treffene.
    {
        let treffrader: Rc<RefCell<Vec<adw::ActionRow>>> = Rc::default();
        let status = {
            let l = sokestatus.clone();
            Rc::new(move |tekst: &str, feil: bool| vis_tekst(&l, tekst, Some(if feil { "error" } else { "dim-label" })))
        };
        let kjor = {
            let (sk, finn, sokefelt, sok, treffrader, status) = (sk.clone(), treffgruppe.clone(), sokefelt.clone(), sok.clone(), treffrader.clone(), status.clone());
            Rc::new(move || {
                let tekst = sokefelt.text().to_string();
                for r in treffrader.borrow_mut().drain(..) {
                    finn.remove(&r);
                }
                finn.set_visible(false);
                // Sjekkes før noe sendes: et fødselsnummer går aldri ut, og vises ikke igjen.
                if let Err(e) = vs::kan_soekes(&tekst) {
                    status(&e, true);
                    return;
                }
                status(&vs::soeker(), false);
                sok.set_sensitive(false);
                let (sk, finn, sok, treffrader, status) = (sk.clone(), finn.clone(), sok.clone(), treffrader.clone(), status.clone());
                glib::spawn_future_local(async move {
                    let r = gio::spawn_blocking(move || vs::sok(&tekst)).await.unwrap_or_else(|_| Err(vs::stoppet()));
                    sok.set_sensitive(true);
                    let (linje, treff) = match r {
                        Ok(t) => t,
                        Err(e) => return status(&e, true),
                    };
                    status(&linje, false);
                    for t in treff {
                        let rad = adw::ActionRow::builder().title(glib::markup_escape_text(&t.navn)).subtitle(glib::markup_escape_text(&t.under)).activatable(true).build();
                        rad.add_suffix(&gtk::Label::builder().label(vs::tekster().velg).css_classes(["accent"]).build());
                        let (sk2, finn2, rader2, status2) = (sk.clone(), finn.clone(), treffrader.clone(), status.clone());
                        rad.connect_activated(move |_| {
                            status2(&vs::henter(&t.navn), false);
                            let (sk, finn, treffrader, status, nr) = (sk2.clone(), finn2.clone(), rader2.clone(), status2.clone(), t.org_nummer.clone());
                            glib::spawn_future_local(async move {
                                let r = gio::spawn_blocking(move || brreg::hent(&nr)).await.unwrap_or_else(|_| Err(vs::stoppet()));
                                match r {
                                    Ok(e) => {
                                        let (linje, merk) = sk.fyll(&e);
                                        for r in treffrader.borrow_mut().drain(..) {
                                            finn.remove(&r);
                                        }
                                        finn.set_visible(false);
                                        status(&linje, merk);
                                        if let Some(f) = sk.feltet("epost") {
                                            f.rad.grab_focus();
                                        }
                                    }
                                    Err(e) => status(&e, true),
                                }
                            });
                        });
                        finn.add(&rad);
                        finn.set_visible(true);
                        treffrader.borrow_mut().push(rad);
                    }
                });
            })
        };
        let k = kjor.clone();
        sok.connect_clicked(move |_| k());
        let k = kjor.clone();
        sokefelt.connect_entry_activated(move |_| k());
        // Skjermbildekroken, bare i en utviklerbygg: EKORN_SOK=<tekst> søker med en gang skjemaet åpnes.
        if let Some(tekst) = std::env::var("EKORN_SOK").ok().filter(|_| cfg!(debug_assertions)) {
            sokefelt.set_text(&tekst);
            kjor();
        }
    }

    // Årsregnskapet: bare organisasjonsnummeret går ut av maskinen, og bare når eieren ber om det.
    let hent_regnskap = {
        let (sk, hent) = (sk.clone(), hent.clone());
        Rc::new(move || {
            let org = sk.verdi("org_nummer");
            vis_tekst(&sk.regnskap, &vs::henter_regnskap(), Some("dim-label"));
            hent.set_sensitive(false);
            let (sk, hent) = (sk.clone(), hent.clone());
            glib::spawn_future_local(async move {
                let r = gio::spawn_blocking(move || vs::hent_regnskap(&org)).await.unwrap_or_else(|_| Err(vs::stoppet()));
                hent.set_sensitive(true);
                match r {
                    Ok(regnskap) => {
                        let (mut s, _) = sk.les(false);
                        let f = vs::fyll_regnskap(&mut s, &regnskap);
                        for (id, v) in &f.endret {
                            sk.sett(id, v);
                        }
                        let tekst = std::iter::once(f.linje.clone()).chain(f.sjekk.iter().map(|m| format!("•  {m}"))).collect::<Vec<_>>().join("\n");
                        vis_tekst(&sk.regnskap, &tekst, (!f.sjekk.is_empty()).then_some("warning"));
                        sk.endret();
                    }
                    Err(e) => vis_tekst(&sk.regnskap, &e, Some("error")),
                }
            });
        })
    };
    {
        let h = hent_regnskap.clone();
        hent.connect_clicked(move |_| h());
    }

    // Knappene står nederst, der eieren er når skjemaet er fylt ut, og er alltid synlige.
    let lagre = gtk::Button::builder().label(tk.lagre.as_str()).css_classes(["pill", "suggested-action"]).build();
    let avbryt = gtk::Button::builder().label(tk.avbryt.as_str()).css_classes(["pill"]).build();
    let bare_malen = gtk::Button::builder().label(tk.bare_malen.as_str()).css_classes(["flat", "lenke"]).hexpand(true).halign(gtk::Align::Start).build();
    let hode = adw::HeaderBar::new();
    let fot = gtk::Box::builder().orientation(gtk::Orientation::Horizontal).spacing(8).margin_top(10).margin_bottom(10).margin_start(24).margin_end(24).build();
    fot.append(&bare_malen);
    fot.append(&avbryt);
    fot.append(&lagre);
    // Det som stopper lagringen, står over «Lagre»: der eieren ser når knappen trykkes.
    let bunn = gtk::Box::new(gtk::Orientation::Vertical, 0);
    bunn.append(&melding);
    bunn.append(&fot);
    let rull = gtk::ScrolledWindow::builder().child(&side).hscrollbar_policy(gtk::PolicyType::Never).vexpand(true).build();
    let visning = adw::ToolbarView::new();
    visning.add_top_bar(&hode);
    visning.add_bottom_bar(&bunn);
    visning.set_content(Some(&rull));
    let dialog = adw::Dialog::builder().title(tk.tittel.as_str()).content_width(620).content_height(760).child(&visning).focus_widget(&sokefelt).build();

    // Esc, krysset og «Avbryt» kaster ikke det som er skrevet uten å spørre.
    dialog.set_can_close(false);
    {
        let (sk, foer) = (sk.clone(), sk.tekstene());
        dialog.connect_close_attempt(move |d| {
            if sk.tekstene() == foer {
                d.force_close();
                return;
            }
            let tk = vs::tekster();
            let spoer = adw::AlertDialog::new(Some(&tk.forkast_tittel), None);
            spoer.add_responses(&[("fortsett", &tk.fortsett), ("forkast", &tk.forkast)]);
            spoer.set_response_appearance("forkast", adw::ResponseAppearance::Destructive);
            spoer.set_default_response(Some("fortsett"));
            spoer.set_close_response("fortsett");
            let skjemaet = d.clone();
            spoer.connect_response(Some("forkast"), move |_, _| skjemaet.force_close());
            spoer.present(Some(d));
        });
    }
    {
        let d = dialog.clone();
        avbryt.connect_clicked(move |_| {
            d.close();
        });
    }
    {
        let (d, ui) = (dialog.clone(), ui.clone());
        bare_malen.connect_clicked(move |_| {
            d.force_close();
            ui.lag_selskap();
        });
    }
    let lagre_na = {
        let (d, ui, sk, melding, rull) = (dialog.clone(), ui.clone(), sk.clone(), melding.clone(), rull.clone());
        Rc::new(move || {
            let (s, feil) = sk.les(true);
            if sk.merk(&feil) {
                sk.til_foerste_feil(&rull);
                return;
            }
            let r = vs::lagre(&ui.rot, &s);
            let _ = logg::foer_svar(&ui.rot, "start", None, &r);
            match r {
                Ok(t) => {
                    *ui.startmelding.borrow_mut() = Some((t, false));
                    d.force_close();
                    ui.oppdater();
                }
                Err(e) => vis_tekst(&melding, &e, Some("error")),
            }
        })
    };
    {
        let l = lagre_na.clone();
        lagre.connect_clicked(move |_| l());
    }
    dialog.present(Some(&ui.win));
    // Skjermbildekrokene: EKORN_SKJEMA_REGNSKAP henter årsregnskapet, EKORN_SKJEMA_LAGRE
    // trykker «Lagre», med en gang skjemaet åpnes. Bare i en utviklerbygg.
    if cfg!(debug_assertions) && std::env::var_os("EKORN_SKJEMA_REGNSKAP").is_some() {
        hent_regnskap();
    }
    if cfg!(debug_assertions) && std::env::var_os("EKORN_SKJEMA_LAGRE").is_some() {
        lagre_na();
    }
}
