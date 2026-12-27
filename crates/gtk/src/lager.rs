//! «Lagring»: hvor kopiene av regnskapet ligger, om de er i orden, og hva eieren gjør nå.
//! Første gang i høyst tre steg (velg hvor, prøv det, lag den første kopien). Alt som tar tid
//! (prøve, kopiere, kontrollere, hente tilbake) kjører i en egen tråd, så vinduet svarer.
//! All logikk bor i `ekorn_core::lager`, og det vinduet viser i `ekorn_core::vindu::lager`.

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;

use adw::prelude::*;
use ekorn_core::lager::{paamelding, Oppsett};
use ekorn_core::vindu::lager::{self as vl, Invitasjon, LAND, S3};
use ekorn_core::i_dag;
use gtk::{gio, glib};

use crate::deler::{etikett, melding, overskrift};
use crate::Ui;

struct Lagring {
    ui: Rc<Ui>,
    rot: PathBuf,
    oppsett: Oppsett,
    dialog: adw::Dialog,
    innhold: gtk::Box,
    spinner: gtk::Spinner,
    melding: RefCell<Option<(String, bool)>>,
    /// Hvilken måte å legge til på som er åpen: "kode", "s3" eller ingen.
    skjema: RefCell<Option<&'static str>>,
    /// Det standardstedet sa om seg selv, når eieren har spurt.
    standard: RefCell<Option<vl::Om>>,
    /// Om nøkkelen ligger i maskinens nøkkelring. Spørres én gang per dialog.
    i_ringen: Cell<Option<bool>>,
}

/// Åpner «Lagring».
pub fn aapne(ui: &Rc<Ui>) {
    let innhold = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(14).margin_top(18).margin_bottom(24).margin_start(24).margin_end(24).build();
    let rull = gtk::ScrolledWindow::builder().child(&innhold).hscrollbar_policy(gtk::PolicyType::Never).vexpand(true).build();
    let hode = adw::HeaderBar::new();
    let spinner = gtk::Spinner::new();
    hode.pack_end(&spinner);
    let visning = adw::ToolbarView::new();
    visning.add_top_bar(&hode);
    visning.set_content(Some(&rull));
    let oppsett = match Oppsett::fra_miljo() {
        Ok(o) => o,
        Err(e) => return vis_feil(&e, &ui.win),
    };
    let tittel = vl::side(&ui.rot, &oppsett, i_dag()).tittel;
    let dialog = adw::Dialog::builder().title(tittel).content_width(620).content_height(720).child(&visning).build();
    let side = Rc::new(Lagring { ui: ui.clone(), rot: ui.rot.clone(), oppsett, dialog, innhold, spinner, melding: RefCell::default(), skjema: RefCell::default(), standard: RefCell::default(), i_ringen: Cell::new(None) });
    side.tegn();
    // Nøkkelen skal ikke bli liggende på utklippstavla når dialogen lukkes.
    side.dialog.connect_closed({
        let s = side.clone();
        move |_| s.toem_tavla()
    });
    side.dialog.present(Some(&ui.win));
    // Skjermbildekroken: EKORN_SKJERM=lagring-standard spør standardstedet med en gang.
    if std::env::var("EKORN_SKJERM").is_ok_and(|s| s == "lagring-standard") {
        if let Some(adresse) = paamelding::adresse() {
            side.spor_standard(adresse);
        }
    }
}

/// En feil som stopper før siden kan vises, for eksempel uten hjemmemappe.
pub fn vis_feil(tekst: &str, over: &impl IsA<gtk::Widget>) {
    let d = adw::AlertDialog::new(Some(tekst), None);
    d.add_response("ok", &ekorn_core::vindu::lukk());
    d.present(Some(over));
}

fn knapp(tekst: &str, framhevet: bool) -> gtk::Button {
    let b = gtk::Button::builder().label(tekst).css_classes(["pill"]).halign(gtk::Align::Start).build();
    if framhevet {
        b.add_css_class("suggested-action");
    }
    b
}

fn rad() -> gtk::Box {
    gtk::Box::builder().spacing(8).build()
}

fn avvis(felt: &gtk::Label, hvorfor: &str) {
    felt.set_text(hvorfor);
    felt.set_visible(true);
}

fn landvalg() -> gtk::DropDown {
    let navn: Vec<String> = vl::land().into_iter().map(|(_, n)| n).collect();
    let navn: Vec<&str> = navn.iter().map(String::as_str).collect();
    gtk::DropDown::from_strings(&navn)
}

impl Lagring {
    fn meld(self: &Rc<Self>, tekst: String, feil: bool) {
        *self.melding.borrow_mut() = Some((tekst, feil));
        self.tegn();
    }

    fn meld_svar(self: &Rc<Self>, r: Result<String, String>) {
        match r {
            Ok(t) => self.meld(t, false),
            Err(e) => self.meld(e, true),
        }
    }

    /// Kjører arbeid i en egen tråd, og `ferdig` i vinduet etterpå.
    fn bak<T: Send + 'static>(self: &Rc<Self>, arbeid: impl FnOnce() -> T + Send + 'static, ferdig: impl FnOnce(&Rc<Self>, T) + 'static) {
        self.spinner.start();
        self.innhold.set_sensitive(false);
        let s = self.clone();
        glib::spawn_future_local(async move {
            let r = gio::spawn_blocking(arbeid).await;
            s.spinner.stop();
            s.innhold.set_sensitive(true);
            match r {
                Ok(v) => ferdig(&s, v),
                Err(_) => s.meld(vl::stoppet(), true),
            }
        });
    }

    fn proev(self: &Rc<Self>, navn: String) {
        let (rot, oppsett) = (self.rot.clone(), self.oppsett.clone());
        self.bak(move || vl::proev(&rot, &oppsett, &navn, &i_dag().to_string()), |s, r| s.meld_svar(r));
    }

    fn sikre(self: &Rc<Self>, aar: i32) {
        let (rot, oppsett) = (self.rot.clone(), self.oppsett.clone());
        self.bak(move || vl::sikre(&rot, &oppsett, aar, &i_dag().to_string()), |s, r| {
            s.meld_svar(r);
            s.ui.oppdater();
        });
    }

    /// Kontrollen. På en ny maskin finner den en liste i lagringsstedene, som eieren må se først.
    fn kontroller(self: &Rc<Self>) {
        let (rot, oppsett) = (self.rot.clone(), self.oppsett.clone());
        self.bak(
            move || vl::listeforslag(&rot, &oppsett).ok_or_else(|| vl::kontroller(&rot, &oppsett, &i_dag().to_string())),
            |s, r| match r {
                Err(svar) => s.meld_svar(svar),
                Ok((forslag, [tittel, tekst, knapp])) => {
                    let d = adw::AlertDialog::new(Some(&tittel), Some(&tekst));
                    d.add_responses(&[("avbryt", &crate::t("felles.avbryt")), ("bruk", &knapp)]);
                    let (s2, forslag) = (s.clone(), Cell::new(Some(forslag)));
                    d.connect_response(Some("bruk"), move |_, _| {
                        let (rot, oppsett) = (s2.rot.clone(), s2.oppsett.clone());
                        if let Some(f) = forslag.take() {
                            s2.bak(move || vl::godta_og_kontroller(&rot, &oppsett, &f, &i_dag().to_string()), |s, r| s.meld_svar(r));
                        }
                    });
                    d.present(Some(&s.dialog));
                }
            },
        );
    }

    fn hent_tilbake(self: &Rc<Self>, aar: i32) {
        let (rot, oppsett) = (self.rot.clone(), self.oppsett.clone());
        self.bak(move || vl::hent_tilbake(&rot, &oppsett, aar), move |s, r| match r {
            Ok((tittel, tekst)) => {
                let d = adw::AlertDialog::new(Some(&tittel), Some(&tekst));
                d.add_response("ok", &ekorn_core::vindu::lukk());
                d.present(Some(&s.dialog));
            }
            Err(e) => s.meld(e, true),
        });
    }

    /// Et sted som er lagt til, prøves med en gang.
    fn lagt_til(self: &Rc<Self>, r: Result<(String, String), String>) {
        *self.skjema.borrow_mut() = None;
        match r {
            Ok((t, navn)) => {
                self.meld(t, false);
                self.proev(navn);
            }
            Err(e) => self.meld(e, true),
        }
    }

    /// Spør et åpent lagringssted hvem det er. Ingenting om selskapet sendes, og ingenting
    /// legges til før eieren har sett svaret og valgt det.
    fn spor_standard(self: &Rc<Self>, adresse: String) {
        self.bak(
            move || vl::spoer_sted(&adresse),
            move |s, r| match r {
                Ok(om) => {
                    *s.standard.borrow_mut() = Some(om);
                    *s.skjema.borrow_mut() = Some("standard");
                    *s.melding.borrow_mut() = None;
                    s.tegn();
                }
                Err(e) => s.meld(e, true),
            },
        );
    }

    /// Ber om plassen og blir med, og prøver stedet med en gang.
    fn ta_plass(self: &Rc<Self>, adresse: String) {
        let (rot, oppsett) = (self.rot.clone(), self.oppsett.clone());
        *self.skjema.borrow_mut() = None;
        *self.standard.borrow_mut() = None;
        self.bak(move || vl::ta_plass(&rot, &oppsett, &adresse, &i_dag().to_string()), |s, r| match r {
            Ok((linjer, navn)) => {
                s.meld(linjer, false);
                if let Some(navn) = navn {
                    s.proev(navn);
                }
            }
            Err(e) => s.meld(e, true),
        });
    }

    fn velg_mappe(self: &Rc<Self>, land: &'static str) {
        let dialog = gtk::FileDialog::builder().title(vl::skjematekster().mappe_dialog).modal(true).build();
        let s = self.clone();
        dialog.select_folder(Some(&self.ui.win), gio::Cancellable::NONE, move |valgt| {
            if let Some(sti) = valgt.ok().and_then(|f| f.path()) {
                let r = vl::legg_til_mappe(&s.rot, &s.oppsett, &sti, land, &i_dag().to_string());
                s.lagt_til(r);
            }
        });
    }

    /// Måtene å legge til et lagringssted på.
    fn valg_for_sted(self: &Rc<Self>) -> gtk::Box {
        let boks = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(10).build();
        let tk = vl::skjematekster();
        let aapent = *self.skjema.borrow();
        // Én ting om gangen: enten lista over måtene, eller den ene som er valgt.
        if aapent.is_none() {
            let liste = adw::PreferencesGroup::new();
            let (maater, hjelp) = vl::maater(&self.oppsett);
            for m in maater {
                let r = adw::ActionRow::builder().title(m.tittel.as_str()).subtitle(m.under.as_str()).activatable(true).build();
                r.add_suffix(&gtk::Image::from_icon_name("go-next-symbolic"));
                let s = self.clone();
                r.connect_activated(move |_| match (m.id, &m.adresse) {
                    ("standard", Some(a)) => s.spor_standard(a.clone()),
                    (id, _) => {
                        *s.skjema.borrow_mut() = Some(id);
                        *s.melding.borrow_mut() = None;
                        s.tegn();
                    }
                });
                liste.add(&r);
            }
            boks.append(&liste);
            boks.append(&etikett(&hjelp, &["caption", "dim-label"]));
            return boks;
        }
        let tilbake = gtk::Button::builder().label(tk.tilbake.as_str()).css_classes(["flat", "lenke"]).halign(gtk::Align::Start).build();
        let s = self.clone();
        tilbake.connect_clicked(move |_| {
            *s.skjema.borrow_mut() = None;
            *s.standard.borrow_mut() = None;
            s.tegn();
        });
        boks.append(&tilbake);

        // Et svar som ikke kan brukes, står i skjemaet, og det som er skrevet blir stående.
        let avvist = etikett("", &["error"]);
        avvist.set_visible(false);
        match aapent {
            Some("kode") => {
                let felt = gtk::PasswordEntry::builder().placeholder_text("ekorn-lager:…").show_peek_icon(false).hexpand(true).build();
                let legg = knapp(&tk.kode_knapp, true);
                let (s, f, avvist_) = (self.clone(), felt.clone(), avvist.clone());
                legg.connect_clicked(move |_| {
                    match vl::invitasjon(&s.rot, &s.oppsett, &f.text(), &i_dag().to_string()) {
                        // En adresse er et åpent lagringssted: spør hvem det er, før noe legges til.
                        Ok(Invitasjon::Adresse(a)) => s.spor_standard(a),
                        Ok(Invitasjon::LagtTil(t, navn)) => {
                            *s.skjema.borrow_mut() = None;
                            s.meld(t, false);
                            if let Some(navn) = navn {
                                s.proev(navn);
                            }
                        }
                        Err(e) => avvis(&avvist_, &e),
                    }
                });
                boks.append(&etikett(&tk.kode, &["dim-label"]));
                let r = rad();
                r.append(&felt);
                r.append(&legg);
                boks.append(&r);
                boks.append(&avvist);
            }
            Some("mappe") => {
                boks.append(&etikett(&tk.mappe, &["dim-label"]));
                let land = landvalg();
                let velg = knapp(&tk.mappe_knapp, true);
                let (s, l) = (self.clone(), land.clone());
                velg.connect_clicked(move |_| s.velg_mappe(LAND[l.selected() as usize % LAND.len()]));
                let r = rad();
                r.append(&etikett(&tk.mappe_land, &["dim-label"]));
                r.append(&land);
                r.append(&velg);
                boks.append(&r);
            }
            Some("standard") => {
                if let Some(om) = self.standard.borrow().clone() {
                    let kort = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(8).css_classes(["card", "kort"]).build();
                    kort.append(&etikett(&om.linje, &[]));
                    for f in &om.forklaring {
                        kort.append(&etikett(f, &["caption", "dim-label"]));
                    }
                    let r = rad();
                    if om.aapent {
                        let ta = knapp(&om.knapp, true);
                        let (s, adresse) = (self.clone(), om.adresse.clone());
                        ta.connect_clicked(move |_| s.ta_plass(adresse.clone()));
                        r.append(&ta);
                    } else {
                        kort.append(&etikett(&om.fullt, &["error"]));
                    }
                    kort.append(&r);
                    boks.append(&kort);
                }
            }
            Some("s3") => {
                let gruppe = adw::PreferencesGroup::builder().title(tk.s3_tittel.as_str()).description(tk.s3_tekst.as_str()).build();
                let mut rader: Vec<(&'static str, gtk::Editable)> = Vec::new();
                for (id, ledetekst) in &tk.s3_felt {
                    let r: gtk::Editable = if *id == "hemmelig" { adw::PasswordEntryRow::builder().title(ledetekst.as_str()).build().upcast() } else { adw::EntryRow::builder().title(ledetekst.as_str()).build().upcast() };
                    gruppe.add(&r);
                    rader.push((id, r));
                }
                let navn: Vec<String> = vl::land().into_iter().map(|(_, n)| n).collect();
                let landrad = adw::ComboRow::builder().title(tk.s3_land.as_str()).model(&gtk::StringList::new(&navn.iter().map(String::as_str).collect::<Vec<_>>())).build();
                gruppe.add(&landrad);
                boks.append(&gruppe);
                let legg = knapp(&tk.s3_knapp, true);
                let (s, avvist_) = (self.clone(), avvist.clone());
                legg.connect_clicked(move |_| {
                    let verdi = |id: &str| rader.iter().find(|(i, _)| *i == id).map(|(_, r)| r.text().to_string()).unwrap_or_default();
                    let s3 = S3 { navn: verdi("navn"), adresse: verdi("adresse"), bucket: verdi("bucket"), region: verdi("region"), nokkel_id: verdi("nokkel_id"), hemmelig: verdi("hemmelig"), land: LAND[landrad.selected() as usize % LAND.len()].into() };
                    match vl::legg_til_s3(&s.rot, &s.oppsett, s3, &i_dag().to_string()) {
                        Err(e) => avvis(&avvist_, &e),
                        r => s.lagt_til(r),
                    }
                });
                boks.append(&avvist);
                boks.append(&legg);
            }
            _ => {}
        }
        boks
    }

    fn tegn(self: &Rc<Self>) {
        let b = &self.innhold;
        while let Some(c) = b.first_child() {
            b.remove(&c);
        }
        let side = vl::side(&self.rot, &self.oppsett, i_dag());
        let nt = vl::noekkeltekster();
        // Det viktigste først, alltid: hvor trygt det er.
        b.append(&etikett(&side.sammendrag, &["title-3"]));
        if let Some(t) = &side.minst {
            b.append(&etikett(t, &[]));
        }
        if let Some((tekst, feil)) = &*self.melding.borrow() {
            b.append(&melding(tekst, *feil));
        }
        // Lista over hvem som kan lese kopiene, med hver nøkkel, før den godkjennes.
        if let Some(m) = &side.mottakere {
            b.append(&overskrift(&m.tittel));
            b.append(&etikett(&m.tekst, &["warning"]));
            for n in &m.nokler {
                let l = etikett(n, &["monospace"]);
                l.set_selectable(true);
                b.append(&l);
            }
            let k = knapp(&m.knapp, false);
            let s = self.clone();
            k.connect_clicked(move |_| {
                let s2 = s.clone();
                let b = vl::mottakerbekreftelse(&s.rot, &s.oppsett);
                let sett = b.avtrykk.clone();
                crate::steg::bekreft(&s.ui, &b, move |_| s2.meld_svar(vl::godkjenn_mottakere(&s2.rot, &s2.oppsett, &sett)));
            });
            b.append(&k);
        }

        let ferdig = side.steg.is_none();
        if let Some(steg) = &side.steg {
            b.append(&overskrift(&steg.overskrift));
            // I første steg sier overskriften øverst og lista det samme.
            if steg.id != "velg_sted" {
                b.append(&etikett(&steg.tittel, &["heading"]));
                b.append(&etikett(&steg.setning, &[]));
            }
            match (steg.id, &steg.knapp) {
                ("velg_sted", _) => b.append(&self.valg_for_sted()),
                ("proev", Some((navn, sted))) => {
                    let k = knapp(navn, true);
                    let (s, n) = (self.clone(), sted.clone());
                    k.connect_clicked(move |_| s.proev(n.clone()));
                    b.append(&k);
                }
                ("forste_kopi", Some((navn, aar))) => {
                    let k = knapp(navn, true);
                    let (s, a) = (self.clone(), aar.parse().unwrap_or_default());
                    k.connect_clicked(move |_| s.sikre(a));
                    b.append(&k);
                }
                _ => {}
            }
            // Det eieren må ta vare på, sagt én gang mens lagringen settes opp: når nøkkelen finnes.
            if side.noekkel_finnes {
                b.append(&overskrift(&nt.ta_vare));
                b.append(&etikett(&nt.ta_vare_tekst, &[]));
                let knapper = rad();
                knapper.append(&self.ark_knapp());
                knapper.append(&self.kopier_knapp());
                b.append(&knapper);
                if let Some(linje) = self.ringlinje() {
                    b.append(&etikett(&linje, &["caption", "dim-label"]));
                }
            } else if let Some(k) = self.hent_knapp() {
                // Nøkkelfila er borte, men maskinens nøkkelring har en kopi.
                b.append(&overskrift(&nt.fra_ringen_tittel));
                b.append(&etikett(&nt.fra_ringen_tekst, &[]));
                b.append(&k);
            }
        }

        if !side.steder.is_empty() {
            let gruppe = adw::PreferencesGroup::builder().title(side.steder_tittel.as_str()).build();
            for st in &side.steder {
                let rad = adw::ActionRow::builder().title(&st.navn).subtitle(glib::markup_escape_text(&st.under).as_str()).build();
                let prikk = gtk::Label::builder().label("●").css_classes([st.farge]).tooltip_text(st.farge_hjelp.as_str()).build();
                rad.add_prefix(&prikk);
                let proev = gtk::Button::builder().label(side.proev.as_str()).valign(gtk::Align::Center).css_classes(["flat"]).build();
                let (s, n) = (self.clone(), st.navn.clone());
                proev.connect_clicked(move |_| s.proev(n.clone()));
                rad.add_suffix(&proev);
                let fjern = gtk::Button::builder().icon_name("user-trash-symbolic").tooltip_text(side.fjern_hjelp.as_str()).valign(gtk::Align::Center).css_classes(["flat"]).build();
                let (s, n) = (self.clone(), st.navn.clone());
                fjern.connect_clicked(move |_| {
                    let (s2, n) = (s.clone(), n.clone());
                    crate::steg::bekreft(&s.ui, &vl::fjernbekreftelse(&n), move |_| s2.meld_svar(vl::fjern(&s2.rot, &s2.oppsett, &n, &i_dag().to_string())));
                });
                rad.add_suffix(&fjern);
                gruppe.add(&rad);
            }
            b.append(&gruppe);
            let knapper = rad();
            let k = knapp(&side.kontroller, ferdig);
            let s = self.clone();
            k.connect_clicked(move |_| s.kontroller());
            knapper.append(&k);
            if ferdig {
                knapper.append(&self.ark_knapp());
                if side.noekkel_finnes {
                    knapper.append(&self.kopier_knapp());
                }
            }
            b.append(&knapper);
            if ferdig {
                if let Some(linje) = self.ringlinje() {
                    b.append(&etikett(&linje, &["caption", "dim-label"]));
                }
            }
        }

        if let Some(a) = &side.arbeidskopi {
            b.append(&overskrift(&a.tittel));
            b.append(&etikett(&a.tekst, &[]));
            let k = knapp(&a.knapp, false);
            let (s, paa) = (self.clone(), !a.paa);
            k.connect_clicked(move |_| {
                let (rot, oppsett) = (s.rot.clone(), s.oppsett.clone());
                s.bak(move || vl::arbeidskopi(&rot, &oppsett, paa), |s, r| s.meld_svar(r));
            });
            b.append(&k);
        }

        if !side.aar.is_empty() {
            let gruppe = adw::PreferencesGroup::builder().title(side.aar_tittel.as_str()).build();
            for a in &side.aar {
                let rad = adw::ActionRow::builder().title(a.aar.to_string()).subtitle(glib::markup_escape_text(&a.tekst).as_str()).build();
                if a.kan_hentes {
                    let k = gtk::Button::builder().label(side.hent.as_str()).valign(gtk::Align::Center).css_classes(["flat"]).build();
                    let (s, aar) = (self.clone(), a.aar);
                    k.connect_clicked(move |_| s.hent_tilbake(aar));
                    rad.add_suffix(&k);
                }
                gruppe.add(&rad);
            }
            b.append(&gruppe);
        }
        if !side.advarsler.is_empty() {
            b.append(&overskrift(&side.merk_tittel));
            for a in &side.advarsler {
                b.append(&etikett(a, &["warning"]));
            }
        }
        if ferdig {
            b.append(&overskrift(&side.legg_til_tittel));
            b.append(&self.valg_for_sted());
        }
        // For den som har en maskin i Norge og vil gi venner et sted å legge kopiene.
        let k = gtk::Button::builder().label(side.drift.as_str()).css_classes(["flat", "lenke"]).halign(gtk::Align::Start).build();
        let s = self.clone();
        k.connect_clicked(move |_| crate::drift::aapne(&s.ui, &s.dialog));
        b.append(&k);
    }

    /// Legger en kopi av nøkkelen i maskinens nøkkelring, når den ikke ligger der, og sier
    /// hvor den ligger. Ingen nøkkelring: ingen linje.
    fn ringlinje(&self) -> Option<String> {
        let (innhold, offentlig) = vl::noekkel(&self.oppsett)?;
        let der = match self.i_ringen.get() {
            Some(d) => d,
            None => {
                // Selskapets navn kjenner eieren igjen i passordbehandleren; mappenavnet er bare reserven.
                let mappe = self.rot.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                let navn = ekorn_core::kjerne::selskapsnavn(&self.rot).unwrap_or(mappe);
                let d = crate::nokkelring::finnes(&offentlig) || crate::nokkelring::lagre(&navn, &offentlig, &innhold).is_ok();
                self.i_ringen.set(Some(d));
                d
            }
        };
        der.then(|| vl::noekkeltekster().i_ringen)
    }

    /// «Kopier nøkkelen»: til passordbehandleren. Tavla tømmes etter ett minutt, og når dialogen lukkes.
    fn kopier_knapp(self: &Rc<Self>) -> gtk::Button {
        let nt = vl::noekkeltekster();
        let k = knapp(&nt.kopier, false);
        let s = self.clone();
        k.connect_clicked(move |_| {
            let Some((innhold, _)) = vl::noekkel(&s.oppsett) else { return };
            s.dialog.clipboard().set_text(&innhold);
            s.meld(nt.kopiert.clone(), false);
            let s2 = s.clone();
            glib::timeout_add_seconds_local_once(60, move || s2.toem_tavla());
        });
        k
    }

    /// Tømmer utklippstavla hvis det er nøkkelen som ligger der.
    fn toem_tavla(&self) {
        let Some((innhold, _)) = vl::noekkel(&self.oppsett) else { return };
        let tavle = self.dialog.clipboard();
        let t2 = tavle.clone();
        tavle.read_text_async(gio::Cancellable::NONE, move |t| {
            if t.ok().flatten().is_some_and(|t| t == innhold) {
                t2.set_text("");
            }
        });
    }

    /// «Hent nøkkelen fra nøkkelringen», når fila er borte og ringen har kopien.
    fn hent_knapp(self: &Rc<Self>) -> Option<gtk::Button> {
        let offentlig = vl::savnet_noekkel(&self.rot, &self.oppsett).into_iter().find(|o| crate::nokkelring::finnes(o))?;
        let nt = vl::noekkeltekster();
        let k = knapp(&nt.hent_fra_ringen, true);
        let s = self.clone();
        k.connect_clicked(move |_| {
            let r = crate::nokkelring::hent(&offentlig).and_then(|n| n.ok_or_else(|| nt.ikke_i_ringen.clone())).and_then(|n| vl::legg_tilbake_noekkel(&s.rot, &s.oppsett, &n));
            if r.is_ok() {
                s.i_ringen.set(Some(true));
            }
            s.meld_svar(r);
        });
        Some(k)
    }

    fn ark_knapp(self: &Rc<Self>) -> gtk::Button {
        let k = knapp(&vl::noekkeltekster().ark, false);
        let s = self.clone();
        k.connect_clicked(move |_| match vl::gjenopprettingsark(&s.rot, &s.oppsett, &i_dag().to_string()) {
            Ok((fil, t)) => {
                s.meld(t, false);
                gtk::FileLauncher::new(Some(&gio::File::for_path(&fil))).launch(Some(&s.ui.win), gio::Cancellable::NONE, |_| {});
            }
            Err(e) => s.meld(e, true),
        });
        k
    }
}
