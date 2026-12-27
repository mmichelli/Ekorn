//! Ekorn-appen for Linux: GTK 4 og libadwaita. Et tynt skall, all logikk bor i
//! `ekorn-core`. Ingenting sendes ut av maskinen uten at eieren ber om det.
//!
//! Start i mappa der regnskapet ligger, eller sett `EKORN_MAPPE`.
//!
//! Skjermene er bygget av de samme delene som søsterappen Elg (`deler.rs`, `farger.rs`,
//! `markdown.rs`, `kommandoer.rs`), og utseendet følger `look.json` mens appen kjører
//! (`utseende.rs`, forklart i `docs/ui-innstillinger.md`).

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;

use adw::prelude::*;
use ekorn_core::utseende::{fyll, HANDLINGER};
use ekorn_core::vindu::{self, aarskort};
use ekorn_core::{i_dag, kjerne, laas, logg, mapper, tr};
use gtk::{gdk, gio, glib};

mod bevegelse;
mod deler;
mod drift;
mod farger;
mod flyt;
mod kommandoer;
mod lager;
mod markdown;
mod nokkelring;
mod oppsett;
mod regnskapsforer;
mod skjema;
mod sende;
mod steg;
mod utseende;
mod veiviser;

use deler::{etikett, framhev, med_tast, melding, overskrift, pille, sidetekst, tilbud, tittel, toem, Side};
use flyt::Flyt;
use utseende::uts;

pub use ekorn_core::vindu::tekst::{kort_sti, uten_kommandoer};

/// Teksten med denne id-en: Ekorns egen, eller den eieren har satt i `look.json`.
pub fn t(id: &str) -> String {
    uts(|u| u.tekst_paa_spraaket(id))
}

/// Som [`t`], med `{navn}` byttet ut.
pub fn tf(id: &str, verdier: &[(&str, &str)]) -> String {
    uts(|u| fyll(&u.tekst_paa_spraaket(id), verdier))
}

/// Skjermene i vinduet. Alle utenom oversikten gjelder ett år.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Skjerm {
    Oversikt,
    Veiviser,
    Bilag,
    Gjennomgang,
    Logg,
    Send,
}

impl Skjerm {
    fn navn(self) -> &'static str {
        match self {
            Self::Oversikt => "oversikt",
            Self::Veiviser => "veiviser",
            Self::Bilag => "bilag",
            Self::Gjennomgang => "gjennomgang",
            Self::Logg => "logg",
            Self::Send => "send",
        }
    }
}

pub struct Ui {
    pub rot: PathBuf,
    pub win: adw::ApplicationWindow,
    toasts: adw::ToastOverlay,
    split: adw::OverlaySplitView,
    stabel: gtk::Stack,
    sidefelt: gtk::Box,
    sideknapp: gtk::Button,
    oversikt: Side,
    pub veiviser: Side,
    pub bilag: Side,
    pub gjennomgang: Side,
    logg: Side,
    pub send: Side,
    /// Det siden «Send inn» husker: loggen, og om noe sendes nå.
    pub sendes: RefCell<sende::Tilstand>,
    skjerm: Cell<Skjerm>,
    /// Året skjermen gjelder.
    pub aar: Cell<i32>,
    /// Siste svar per år: (steget i loggen, tekst, er det en feil).
    meldinger: RefCell<HashMap<i32, (String, String, bool)>>,
    /// Året med et svar eieren ikke har sett ennå: siden ruller til det når den tegnes.
    nytt_svar: Cell<Option<i32>>,
    startmelding: RefCell<Option<(String, bool)>>,
    laasmelding: RefCell<Option<(String, bool)>>,
    /// Om fristene som har gått ut, er foldet ut i sidefeltet.
    forfalt_aapen: Cell<bool>,
    /// Om sidefeltet sto framme på oversikten, mens en annen skjerm vises uten det.
    side_paa_oversikt: Cell<Option<bool>>,
    sikremappe: RefCell<Option<PathBuf>>,
    /// Det siste som skjedde på skjermen som er åpen (svar lagret, angret, bilag lagt ved), vist øverst.
    pub kvittering: RefCell<Option<(String, bool)>>,
    /// Knappene tastene «svar» og «angre» trykker på, når veiviseren har dem framme.
    pub svarknapp: RefCell<Option<gtk::Button>>,
    pub angreknapp: RefCell<Option<gtk::Button>>,
    /// Det veiviseren viste sist, så neste side vet om den går fram eller tilbake.
    pub veiviser_sist: RefCell<Option<bevegelse::Sist>>,
    /// Hvor langt hvert steg på årskortene var kommet sist: (år, steg) og merket.
    sist_merke: RefCell<HashMap<(i32, String), &'static str>>,
    /// Året som nettopp ble låst, til kortet er tegnet.
    nylig_laast: Cell<Option<i32>>,
    tips: gtk::Revealer,
    tips_tekst: gtk::Label,
    tips_knapp: gtk::Button,
    tips_kjoer: RefCell<Option<Box<dyn Fn()>>>,
    tips_tur: Cell<u32>,
}

impl Ui {
    /// Tegner alt på nytt fra det som ligger på disk. Utsatt til GTK er ledig, så
    /// en knapp aldri fjernes mens den selv behandler et trykk.
    pub fn oppdater(self: &Rc<Self>) {
        let ui = self.clone();
        glib::idle_add_local_once(move || ui.tegn());
    }

    /// En melding: det som skjedde med tingene dine. Ordene vises som de er.
    pub fn toast(&self, tekst: &str) {
        self.toasts.add_toast(adw::Toast::builder().title(tekst).use_markup(false).build());
    }

    /// Et tips: et tilbud i hjørnet som går bort av seg selv. Ett om gangen, det nyeste.
    /// `tilbud` er det tipset kan gjøre for brukeren, gjort med et klikk. Advarsler og
    /// avvik er aldri tips: de står på siden til de er rettet.
    pub fn gi_tips(self: &Rc<Self>, tekst: &str, tilbud: Option<(&str, Box<dyn Fn()>)>) {
        const STAAR: u32 = 9;
        if !uts(|u| u.tips) {
            return;
        }
        self.tips_tekst.set_text(tekst);
        self.tips_knapp.set_visible(tilbud.is_some());
        // Bare et tips med noe å klikke på tar imot klikk: de andre slipper dem gjennom til siden.
        self.tips.set_can_target(tilbud.is_some());
        if let Some((navn, _)) = &tilbud {
            self.tips_knapp.set_label(navn);
        }
        *self.tips_kjoer.borrow_mut() = tilbud.map(|(_, kjoer)| kjoer);
        self.tips.set_reveal_child(true);
        let tur = self.tips_tur.get().wrapping_add(1);
        self.tips_tur.set(tur);
        let ui = self.clone();
        glib::timeout_add_seconds_local_once(STAAR, move || {
            if ui.tips_tur.get() == tur {
                ui.skjul_tips();
            }
        });
    }

    pub fn skjul_tips(&self) {
        self.tips.set_reveal_child(false);
        self.tips.set_can_target(false);
        self.tips_kjoer.borrow_mut().take();
    }

    pub fn skjerm(&self) -> Skjerm {
        self.skjerm.get()
    }

    /// Viser eller skjuler sidefeltet med fristene.
    pub fn sett_sidefelt(&self, vis: bool) {
        self.split.set_show_sidebar(vis);
    }

    /// Bytter skjerm. Kvitteringen fra forrige skjerm blir ikke med.
    pub fn vis(self: &Rc<Self>, skjerm: Skjerm, aar: i32) {
        // Fristene hører til oversikten. Et steg er én ting om gangen: der står sidefeltet
        // ikke framme av seg selv, og kommer tilbake når eieren er tilbake på oversikten.
        match (skjerm, self.side_paa_oversikt.get()) {
            (Skjerm::Oversikt, Some(sto)) => {
                self.split.set_show_sidebar(sto);
                self.side_paa_oversikt.set(None);
            }
            (Skjerm::Oversikt, None) => {}
            (_, None) => {
                self.side_paa_oversikt.set(Some(self.split.shows_sidebar()));
                self.split.set_show_sidebar(false);
            }
            _ => {}
        }
        self.skjerm.set(skjerm);
        self.aar.set(aar);
        self.kvittering.borrow_mut().take();
        // Skjermen kommer som en helhet: da skal ikke delene på den gli inn hver for seg.
        self.veiviser_sist.borrow_mut().take();
        self.tegn();
        match skjerm {
            Skjerm::Oversikt => &self.oversikt,
            Skjerm::Veiviser => &self.veiviser,
            Skjerm::Bilag => &self.bilag,
            Skjerm::Gjennomgang => &self.gjennomgang,
            Skjerm::Logg => &self.logg,
            Skjerm::Send => &self.send,
        }
        .til_toppen();
        bevegelse::skjermbytte(&self.stabel);
        self.stabel.set_visible_child_name(skjerm.navn());
    }

    /// Viser svaret på årskortet og fører det i loggen.
    pub fn meld(self: &Rc<Self>, hva: &str, aar: i32, resultat: Result<String, String>) {
        let mut resultat = resultat;
        if let Err(e) = logg::foer_svar(&self.rot, hva, Some(aar), &resultat) {
            let merk = tr!("Merk: {e}", e);
            resultat = resultat.map(|t| format!("{t}\n{merk}")).map_err(|t| format!("{t}\n{merk}"));
        }
        let (tekst, feil) = match resultat {
            Ok(t) => (t, false),
            Err(t) => (t, true),
        };
        self.meldinger.borrow_mut().insert(aar, (hva.to_string(), tekst, feil));
        self.nytt_svar.set(Some(aar));
        self.oppdater();
    }

    pub fn tegn(self: &Rc<Self>) {
        self.svarknapp.borrow_mut().take();
        self.angreknapp.borrow_mut().take();
        self.win.set_title(Some(kjerne::selskapsnavn(&self.rot).as_deref().unwrap_or("Ekorn")));
        self.sideknapp.set_tooltip_text(Some(&med_tastenavn(&t("oversikt.frister.hjelp"), "frister")));
        self.tegn_sidefelt();
        match self.skjerm.get() {
            Skjerm::Oversikt => self.tegn_oversikt(),
            Skjerm::Veiviser => veiviser::tegn(self),
            Skjerm::Bilag => steg::tegn_bilag(self),
            Skjerm::Gjennomgang => steg::tegn_gjennomgang(self),
            Skjerm::Logg => self.tegn_logg(),
            Skjerm::Send => sende::tegn(self),
        }
    }

    /// Skriver fristene til `frister.ics` i regnskapsmappa, viser hvordan de legges inn, og
    /// åpner fila i kalenderen hvis eieren vil.
    fn legg_i_kalenderen(self: &Rc<Self>) {
        match vindu::steg::kalender(&self.rot, i_dag()) {
            Ok((fil, tekst)) => {
                let (tittel, lukk, aapne) = vindu::oversikt::kalender_dialog();
                let d = adw::AlertDialog::new(Some(&tittel), Some(&tekst));
                d.add_response("lukk", &lukk);
                d.add_response("aapne", &aapne);
                d.set_response_appearance("aapne", adw::ResponseAppearance::Suggested);
                d.set_default_response(Some("aapne"));
                let ui = self.clone();
                d.connect_response(None, move |_, svar| {
                    if svar == "aapne" {
                        let ui2 = ui.clone();
                        gtk::FileLauncher::new(Some(&gio::File::for_path(&fil))).launch(Some(&ui.win), gio::Cancellable::NONE, move |r| {
                            if r.is_err() {
                                ui2.toast(&tr!("Fant ingen kalender som kan åpne fila. Den ligger i {fil}: importer den i kalenderen din.", fil = "frister.ics"));
                            }
                        });
                    }
                });
                d.present(Some(&self.win));
            }
            Err(e) => self.toast(&e),
        }
    }

    /// Brev om forsinkelsesgebyr eller tvangsmulkt: velg brevet, og se hva det betyr og hva
    /// som gjøres i dag for årene i denne mappa.
    fn brev(self: &Rc<Self>) {
        let (tittel, tekst, valg) = vindu::oversikt::brev_spoersmaal();
        let d = adw::AlertDialog::new(Some(&tittel), Some(&tekst));
        for (id, navn) in &valg {
            d.add_response(id, navn);
        }
        d.add_response("avbryt", &t("felles.avbryt"));
        d.set_close_response("avbryt");
        let ui = self.clone();
        d.connect_response(None, move |_, svar| {
            if svar == "avbryt" {
                return;
            }
            match vindu::steg::brev(&ui.rot, svar, i_dag()) {
                Ok((tittel, tekst)) => {
                    let vis = adw::AlertDialog::new(Some(&tittel), Some(&tekst));
                    vis.add_response("lukk", &tr!("Lukk"));
                    vis.present(Some(&ui.win));
                }
                Err(e) => ui.toast(&e),
            }
        });
        d.present(Some(&self.win));
    }

    /// Et annet selskap: en av mappene som er brukt før, eller en ny. Vinduet åpnes på nytt
    /// i den mappa, så ingenting fra dette selskapet blir med over.
    fn bytt_selskap(self: &Rc<Self>) {
        let (tittel, tekst, andre, velg) = vindu::oversikt::bytt_selskap(&self.rot);
        let d = adw::AlertDialog::new(Some(&tittel), Some(&tekst));
        for (i, (_, navn)) in andre.iter().enumerate() {
            d.add_response(&format!("m{i}"), navn);
        }
        let andre: Vec<PathBuf> = andre.into_iter().map(|(m, _)| m).collect();
        d.add_response("velg", &velg);
        d.add_response("avbryt", &t("felles.avbryt"));
        d.set_close_response("avbryt");
        let ui = self.clone();
        d.connect_response(None, move |_, svar| {
            if let Some(m) = svar.strip_prefix('m').and_then(|i| i.parse::<usize>().ok()).and_then(|i| andre.get(i)) {
                ui.aapne_mappe(m);
            } else if svar == "velg" {
                let dialog = gtk::FileDialog::builder().title(tr!("Mappa til selskapet")).modal(true).build();
                if let Some(over) = ui.rot.parent() {
                    dialog.set_initial_folder(Some(&gio::File::for_path(over)));
                }
                let ui2 = ui.clone();
                dialog.select_folder(Some(&ui.win), gio::Cancellable::NONE, move |r| {
                    if let Some(sti) = r.ok().and_then(|f| f.path()) {
                        ui2.aapne_mappe(&sti);
                    }
                });
            }
        });
        d.present(Some(&self.win));
    }

    fn aapne_mappe(self: &Rc<Self>, mappe: &std::path::Path) {
        mapper::husk(mappe);
        let start = std::env::current_exe().and_then(|exe| std::process::Command::new(exe).env("EKORN_MAPPE", mappe).spawn());
        match start {
            Ok(_) => self.win.close(),
            Err(e) => self.toast(&tr!("Kunne ikke åpne {mappe}: {e}", mappe = mappe.display(), e)),
        }
    }

    /// Fristene og de låste årene, i sidefeltet.
    fn tegn_sidefelt(self: &Rc<Self>) {
        let boks = &self.sidefelt;
        toem(boks);
        boks.set_spacing(deler::luft(12));
        let felt = uts(|u| vindu::oversikt::sidefelt(&self.rot, u, i_dag()));
        // Frister som har gått ut, ligger sammenfoldet bak en dempet linje: fristene som
        // kommer, er det som skal gjøres nå. Foldet ut er dagene røde.
        if let Some(forfalte) = &felt.forfalte {
            let indre = gtk::Box::new(gtk::Orientation::Vertical, deler::luft(12));
            indre.set_margin_top(8);
            for f in &forfalte.frister {
                let rad = gtk::Box::new(gtk::Orientation::Horizontal, 12);
                let tall = gtk::Label::builder().label(f.dager.to_string()).width_chars(3).xalign(1.0).valign(gtk::Align::Start).css_classes(["dager", "numeric", "error"]).build();
                tall.set_tooltip_text(Some(&f.hjelp));
                let tekst = gtk::Box::new(gtk::Orientation::Vertical, 2);
                tekst.append(&sidetekst(&f.navn, &["heading"]));
                tekst.append(&sidetekst(&f.under, &["caption", "dim-label"]));
                rad.append(&tall);
                rad.append(&tekst);
                indre.append(&rad);
            }
            let hva = sidetekst(&forfalte.hva_naa, &["caption"]);
            hva.set_wrap(true);
            indre.append(&hva);
            let etikett = sidetekst(&forfalte.tittel, &["heading", "dim-label"]);
            let ekspander = gtk::Expander::builder().label_widget(&etikett).child(&indre).expanded(self.forfalt_aapen.get()).build();
            let ui = self.clone();
            ekspander.connect_expanded_notify(move |e| ui.forfalt_aapen.set(e.is_expanded()));
            boks.append(&ekspander);
        }
        let kommende = sidetekst(&felt.frister_tittel, &["heading", "dim-label"]);
        if felt.forfalte.is_some() {
            kommende.set_margin_top(12);
        }
        boks.append(&kommende);
        let kalender = gtk::Button::builder().label(felt.kalender.as_str()).halign(gtk::Align::Start).css_classes(["flat", "lenke"]).build();
        kalender.set_tooltip_text(Some(&felt.kalender_hjelp));
        let ui = self.clone();
        kalender.connect_clicked(move |_| ui.legg_i_kalenderen());
        boks.append(&kalender);
        for f in &felt.frister {
            let rad = gtk::Box::new(gtk::Orientation::Horizontal, 12);
            let dager = gtk::Label::builder().label(f.dager.to_string()).width_chars(3).xalign(1.0).valign(gtk::Align::Start).css_classes(["dager", "numeric"]).build();
            if f.snart {
                dager.add_css_class("warning");
            }
            dager.set_tooltip_text(Some(&f.hjelp));
            let tekst = gtk::Box::new(gtk::Orientation::Vertical, 2);
            tekst.append(&sidetekst(&f.navn, &["heading"]));
            tekst.append(&sidetekst(&f.under, &["caption", "dim-label"]));
            // Tallet er dager: enheten står under, så det ikke må gjettes.
            let teller = gtk::Box::builder().orientation(gtk::Orientation::Vertical).valign(gtk::Align::Start).build();
            teller.append(&dager);
            teller.append(&gtk::Label::builder().label(f.enhet.as_str()).xalign(1.0).css_classes(["caption", "dim-label"]).build());
            rad.append(&teller);
            rad.append(&tekst);
            boks.append(&rad);
        }
        let laaste = sidetekst(&felt.laaste_tittel, &["heading", "dim-label"]);
        laaste.set_margin_top(12);
        boks.append(&laaste);
        let sjekk = gtk::Button::builder().label(felt.kontroller_laaste.as_str()).halign(gtk::Align::Start).css_classes(["flat", "lenke"]).build();
        let ui = self.clone();
        sjekk.connect_clicked(move |_| {
            *ui.laasmelding.borrow_mut() = Some(vindu::steg::kontroller_laaste(&ui.rot));
            ui.oppdater();
        });
        boks.append(&sjekk);
        if let Some((tekst, feil)) = &*self.laasmelding.borrow() {
            boks.append(&melding(tekst, *feil));
        }
        if let Some(sti) = &felt.mappe {
            let mappe = sidetekst(sti, &["caption", "dim-label"]);
            mappe.set_wrap_mode(gtk::pango::WrapMode::WordChar);
            mappe.set_vexpand(true);
            mappe.set_valign(gtk::Align::End);
            boks.append(&mappe);
        }
        // Bytt selskap rett under mappa, så det synes uten paletten.
        let bytt = gtk::Button::builder().label(felt.bytt_selskap.as_str()).halign(gtk::Align::Start).css_classes(["flat", "lenke"]).build();
        bytt.set_tooltip_text(Some(&felt.bytt_selskap_hjelp));
        if felt.mappe.is_none() {
            bytt.set_vexpand(true);
            bytt.set_valign(gtk::Align::End);
        }
        let ui = self.clone();
        bytt.connect_clicked(move |_| ui.bytt_selskap());
        boks.append(&bytt);
        if let Some((navn, hjelp, fil)) = felt.rett_selskap {
            let rett = gtk::Button::builder().label(navn).tooltip_text(hjelp).halign(gtk::Align::Start).css_classes(["flat", "lenke"]).build();
            let ui = self.clone();
            rett.connect_clicked(move |_| {
                let u = ui.clone();
                gtk::FileLauncher::new(Some(&gio::File::for_path(&fil))).launch(Some(&ui.win), gio::Cancellable::NONE, move |r| {
                    // Finnes det ingen app for fila, sies det i stedet for at ingenting skjer.
                    if let Err(e) = r {
                        u.toast(e.message());
                    }
                });
            });
            boks.append(&rett);
        }
    }

    fn tegn_oversikt(self: &Rc<Self>) {
        let rot = &self.rot;
        let side = &self.oversikt;
        side.toem();
        let o = uts(|u| vindu::oversikt::oversikt(rot, u, i_dag()));
        side.legg(&tittel(&o.tittel));
        if !o.undertittel.is_empty() {
            side.legg(&etikett(&o.undertittel, &["dim-label"]));
        }
        if let Some((hode, funn)) = &o.laast_endret {
            let boks = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(4).css_classes(["card", "kort"]).build();
            boks.append(&etikett(hode, &["heading", "error"]));
            for f in funn {
                boks.append(&etikett(&format!("•  {f}"), &[]));
            }
            side.legg(&boks);
        }
        let mut aar_tilbud = Vec::new();
        for tb in &o.tilbud {
            let rad = tilbud(&etikett(&tb.tekst, &[]));
            let k = pille(&tb.knapp, "");
            let k = if tb.framhevet { framhev(k) } else { k.remove_css_class("flat"); k };
            // Den framhevede knappen øverst har tasten for neste steg.
            let k = if tb.framhevet && tb.id != "fyll_inn" { med_tast(k, "neste") } else { k };
            k.set_valign(gtk::Align::Center);
            if tb.id == "fyll_inn" {
                let ui = self.clone();
                k.connect_clicked(move |_| skjema::aapne(&ui));
            } else {
                k.set_action_name(Some("win.neste"));
            }
            rad.append(&k);
            if tb.id == "begynn" { aar_tilbud.push(rad) } else { side.legg(&rad) }
        }
        if let Some((tekst, feil)) = &*self.startmelding.borrow() {
            side.legg(&melding(tekst, *feil));
        }
        let aar: Vec<kjerne::Aar> = laas::aarsmapper(rot).into_iter().rev().map(|a| kjerne::status(rot, a)).collect();
        if !aar.is_empty() || !aar_tilbud.is_empty() {
            let hode = overskrift(&o.aar_tittel);
            hode.set_margin_top(deler::luft(12));
            side.legg(&hode);
        }
        // Ingen år ennå: én knapp som åpner veiviseren for det første året, ikke bare en setning.
        for rad in &aar_tilbud {
            side.legg(rad);
        }
        let med_neste = aarskort::aar_med_neste(rot, &aar);
        for a in &aar {
            side.legg(&self.aarkort(a, med_neste == Some(a.aar)));
        }

        // Den flytende linja: det som alltid er der, og til slutt det som er neste.
        let mut knapper: Vec<gtk::Button> = Vec::new();
        for id in uts(|u| u.bar.clone()) {
            let b = med_tast(pille(&t(&format!("oversikt.{id}")), &t(&format!("oversikt.{id}.hjelp"))), &id);
            b.set_action_name(Some(&format!("win.{id}")));
            knapper.push(b);
        }
        // Neste steg står på årskortet, der det hører hjemme, og har tasten sin der.
        // Det som alltid gjelder, står til slutt: det skal ikke konkurrere med årets gang.
        side.legg(&etikett(&o.bunntekst, &["caption", "dim-label"]));
        side.knapper(&knapper);
    }

    fn lag_selskap(self: &Rc<Self>) {
        let r = vindu::oversikt::lag_selskap(&self.rot);
        let _ = logg::foer_svar(&self.rot, "start", None, &r);
        *self.startmelding.borrow_mut() = Some(match r {
            Ok(t) => (t, false),
            Err(t) => (t, true),
        });
        self.oppdater();
    }

    /// Gjør det knappen med denne id-en på årskortet gjør.
    pub fn kjoer(self: &Rc<Self>, knapp: &str, aar: i32) {
        match knapp {
            "veiviser" => self.vis(Skjerm::Veiviser, aar),
            "bilag" => self.vis(Skjerm::Bilag, aar),
            "gjennomgang" => self.vis(Skjerm::Gjennomgang, aar),
            "protokoll" => steg::protokoll(self, aar),
            "tallgrunnlag" => steg::config(self, aar),
            "filer" => steg::innsending(self, aar),
            "kontroller" => self.meld("sjekk", aar, vindu::steg::kontroller(&self.rot, aar, &i_dag().to_string())),
            "laas" => self.spor_om_laas(aar),
            "send" => self.vis(Skjerm::Send, aar),
            "merknader" => regnskapsforer::vis_merknader(self, aar),
            _ => {}
        }
    }

    /// Knappen «neste steg»: det første åpne året som har et neste steg, nyeste først.
    fn neste(self: &Rc<Self>) {
        match vindu::oversikt::neste(&self.rot, i_dag()) {
            Some(("lag_selskap", _)) => skjema::aapne(self),
            // Ingen år ennå: veiviseren begynner med fila fra banken for det første året.
            Some(("veiviser", Some(aar))) if laas::aarsmapper(&self.rot).is_empty() => self.vis(Skjerm::Veiviser, aar),
            Some((knapp, Some(aar))) => {
                self.vis(Skjerm::Oversikt, aar);
                self.kjoer(knapp, aar);
            }
            _ => {}
        }
    }

    /// `tast`: om dette er året tasten for neste steg gjelder, så knappen viser den.
    fn aarkort(self: &Rc<Self>, a: &kjerne::Aar, tast: bool) -> gtk::Box {
        let aar = a.aar;
        let kort = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(deler::luft(10)).css_classes(["card", "kort"]).build();

        let hode = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        let aarstall = etikett(&aar.to_string(), &["aarstall"]);
        aarstall.set_hexpand(true);
        hode.append(&aarstall);
        let (tekst, klasse) = uts(|u| aarskort::merke(a, u));
        hode.append(&gtk::Label::builder().label(tekst).css_classes(["caption", if klasse == "dim" { "dim-label" } else { klasse }]).build());
        kort.append(&hode);
        // Året som én liste: hvert steg på sin rad, med hva som er gjort, hva som er neste
        // og knappen som gjør det. Ett sted å se, i stedet for brikker, en boks og en knapperad.
        let liste = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(2).build();
        let rader = uts(|u| aarskort::rader(&self.rot, a, u, i_dag()));
        // Svaret på det som nettopp ble gjort, på raden med knappen som ble trykket.
        let svar = self.meldinger.borrow().get(&aar).cloned();
        let svarrad = svar.as_ref().and_then(|(hva, ..)| aarskort::meldingsrad(hva, &rader));
        let svar = svar.map(|(_, tekst, feil)| melding(&tekst, feil));
        for r in rader {
            let rad = gtk::Box::builder().orientation(gtk::Orientation::Horizontal).spacing(10).css_classes(["rad"]).build();
            rad.add_css_class(r.tegn.navn());
            let merke = gtk::Label::builder().label(r.tegn.merke()).valign(gtk::Align::Start).width_chars(2).css_classes(["tegn"]).build();
            merke.set_tooltip_text(Some(&r.tegn_hjelp));
            let foer = self.sist_merke.borrow_mut().insert((aar, r.tittel.clone()), r.tegn.navn());
            if foer.is_some_and(|f| f != r.tegn.navn()) && r.tegn.navn() == "gjort" {
                bevegelse::hake(&merke);
            }
            rad.append(&merke);
            let tekst = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(1).hexpand(true).valign(gtk::Align::Center).build();
            tekst.append(&etikett(&r.tittel, &["navn"]));
            if let Some(n) = &r.neste {
                tekst.append(&etikett(n, &[]));
            }
            if let Some(u) = &r.under {
                tekst.append(&etikett(u, &["caption", if r.under_dempet { "dim-label" } else { "quiet" }]));
            }
            rad.append(&tekst);
            let knapperad = gtk::Box::builder().orientation(gtk::Orientation::Horizontal).spacing(6).valign(gtk::Align::Center).build();
            if let Some(navn) = &r.merknader {
                let k = gtk::Button::builder().label(navn.as_str()).css_classes(["pill"]).build();
                let ui = self.clone();
                k.connect_clicked(move |_| regnskapsforer::vis_merknader(&ui, aar));
                knapperad.append(&framhev(k));
            }
            for knapp in &r.knapper {
                let k = gtk::Button::builder().label(knapp.navn.as_str()).tooltip_text(knapp.hjelp.as_str()).css_classes(["pill", "flat"]).valign(gtk::Align::Center).build();
                let (ui, id) = (self.clone(), knapp.id);
                k.connect_clicked(move |_| ui.kjoer(id, aar));
                knapperad.append(&match (knapp.framhevet, tast) {
                    (true, true) => med_tast(framhev(k), "neste"),
                    (true, false) => framhev(k),
                    _ => k,
                });
            }
            rad.append(&knapperad);
            liste.append(&rad);
            if let Some(s) = svar.as_ref().filter(|_| svarrad == Some(r.id)) {
                liste.append(s);
            }
        }
        kort.append(&liste);
        if let Some(s) = &svar {
            // Er raden borte, står svaret rett under lista.
            if svarrad.is_none() {
                kort.append(s);
            }
            if self.nytt_svar.get() == Some(aar) {
                self.nytt_svar.set(None);
                self.oversikt.rull_fram_naar_klar(s);
            }
        }

        let knapper = Flyt::ny("knapper", 8);
        match aarskort::sikring(a) {
            Some(false) => {
                let k = gtk::Button::builder().label(t("kort.lag_nokkel")).css_classes(["pill", "flat"]).build();
                let ui = self.clone();
                k.connect_clicked(move |_| ui.meld("ny-nokkel", aar, vindu::steg::ny_nokkel(&ui.rot, &i_dag().to_string())));
                knapper.legg(&k);
            }
            Some(true) => {
                let velg = gtk::Button::builder().label(t("kort.velg_mappe")).css_classes(["pill", "flat"]).build();
                let ui = self.clone();
                velg.connect_clicked(move |_| {
                    let dialog = gtk::FileDialog::builder().title(t("kort.sikre.velg")).modal(true).build();
                    let ui2 = ui.clone();
                    dialog.select_folder(Some(&ui.win), gio::Cancellable::NONE, move |valgt| {
                        if let Some(sti) = valgt.ok().and_then(|f| f.path()) {
                            *ui2.sikremappe.borrow_mut() = Some(sti);
                            ui2.oppdater();
                        }
                    });
                });
                knapper.legg(&velg);
                let mappe = self.sikremappe.borrow().clone();
                // Knappen kommer når mappa er valgt: en grå knapp uten forklaring er til ingen hjelp.
                if let Some(m) = mappe {
                    let sikre_knapp = gtk::Button::builder().label(t("kort.sikre")).css_classes(["pill", "suggested-action"]).build();
                    let ui = self.clone();
                    sikre_knapp.connect_clicked(move |_| ui.meld("sikre", aar, ekorn_core::lager::Oppsett::fra_miljo().and_then(|o| ekorn_core::sikre::sikre(&ui.rot, &o, aar, &m, &i_dag().to_string()))));
                    knapper.legg(&sikre_knapp);
                }
            }
            None => {}
        }
        if !knapper.er_tom() {
            kort.append(&knapper);
        }
        if aarskort::sikring(a) == Some(true) {
            if let Some(m) = &*self.sikremappe.borrow() {
                kort.append(&etikett(&tf("kort.sikre.legges", &[("sti", &m.display().to_string())]), &["caption", "dim-label"]));
            }
        }
        regnskapsforer::paa_kortet(self, a, &kort);
        if self.nylig_laast.get() == Some(aar) {
            self.nylig_laast.set(None);
            bevegelse::feir(&kort);
        }
        kort
    }

    fn spor_om_laas(self: &Rc<Self>, aar: i32) {
        let (tekst, sett) = match vindu::steg::laas_spoersmaal(&self.rot, aar, &i_dag().to_string()) {
            Ok(t) => t,
            Err(e) => return self.meld("laas", aar, Err(e)),
        };
        let aar_tekst = aar.to_string();
        let (ingress, detaljer) = deler::dialogtekst(&tekst);
        let dialog = adw::AlertDialog::new(Some(&tf("laas.tittel", &[("aar", &aar_tekst)])), Some(&ingress));
        if let Some(d) = &detaljer {
            dialog.set_extra_child(Some(d));
            // Bredere enn vanlig, der libadwaita kan det (1.6).
            if dialog.find_property("prefer-wide-layout").is_some() {
                dialog.set_property("prefer-wide-layout", true);
            }
        }
        dialog.add_responses(&[("avbryt", &t("felles.avbryt")), ("laas", &tf("laas.knapp", &[("aar", &aar_tekst)]))]);
        dialog.set_response_appearance("laas", adw::ResponseAppearance::Suggested);
        dialog.set_default_response(Some("avbryt"));
        dialog.set_close_response("avbryt");
        let ui = self.clone();
        dialog.connect_response(None, move |_, svar| {
            if svar == "laas" {
                let laast = vindu::steg::laas(&ui.rot, aar, &sett, &i_dag().to_string());
                ui.nylig_laast.set(laast.is_ok().then_some(aar));
                ui.meld("laas", aar, laast);
            }
        });
        dialog.present(Some(&self.win));
    }

    /// Loggen som en egen skjerm, nyeste først. Teksten kan merkes og kopieres.
    fn tegn_logg(self: &Rc<Self>) {
        let side = &self.logg;
        side.toem();
        let (overskrift, under, md, tekst) = uts(|u| vindu::sider::logg(&self.rot, u));
        side.legg(&tittel(&overskrift));
        side.legg(&etikett(&under, &["dim-label"]));
        side.legg(&markdown::vis(&md));
        side.knapper(&[deler::alle_aar(), self.kopier_knapp(&tekst, &t("logg.kopier.hjelp"))]);
    }

    /// En knapp som legger teksten på utklippstavla, uten fødselsnummer.
    pub fn kopier_knapp(self: &Rc<Self>, tekst: &str, hjelp: &str) -> gtk::Button {
        let k = pille(&t("felles.kopier"), hjelp);
        let (ui, tekst) = (self.clone(), deler::uten_fnr(tekst));
        k.connect_clicked(move |_| {
            ui.win.clipboard().set_text(&tekst);
            ui.toast(&t("felles.kopiert"));
        });
        k
    }
}

/// Et hjelpetips med tasten for handlingen i parentes, når den har en.
fn med_tastenavn(hjelp: &str, handling: &str) -> String {
    match uts(|u| u.tast(handling)) {
        Some(tast) => format!("{hjelp} ({})", tast.vist()),
        None => hjelp.to_string(),
    }
}

fn bygg(app: &adw::Application, rot: PathBuf) {
    mapper::husk(&rot);
    ekorn_core::lager::arbeidskopi::i_bakgrunnen({
        let rot = rot.clone();
        move || Some(rot.clone())
    });
    // En melding som får fokus, skal ikke stå med all teksten merket.
    if let Some(innstillinger) = gtk::Settings::default() {
        innstillinger.set_gtk_label_select_on_focus(false);
    }
    let skjerm = gdk::Display::default().expect("en skjerm");
    let provider = gtk::CssProvider::new();
    provider.load_from_string(&format!("{}{}", deler::CSS, bevegelse::CSS));
    gtk::style_context_add_provider_for_display(&skjerm, &provider, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
    utseende::foer_vinduet();

    // --- sidefeltet: fristene ---
    let sidefelt = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(12).margin_top(12).margin_bottom(12).margin_start(16).margin_end(16).vexpand(true).build();
    let side = gtk::ScrolledWindow::builder().child(&sidefelt).hscrollbar_policy(gtk::PolicyType::Never).build();

    // --- hodet: flatt, uten tittel, som i Elg ---
    let hode = adw::HeaderBar::new();
    let sideknapp = gtk::Button::builder().icon_name("sidebar-show-symbolic").action_name("win.frister").build();
    hode.pack_start(&sideknapp);
    hode.pack_end(&gtk::Button::builder().icon_name("drive-harddisk-symbolic").action_name("win.lagring").tooltip_text(tr!("Lagring")).build());
    hode.set_title_widget(Some(&gtk::Label::new(None)));
    hode.add_css_class("flat");

    let (oversikt, veiviser, bilag, gjennomgang, loggside, sendside) = (Side::ny(), Side::ny(), Side::ny(), Side::ny(), Side::ny(), Side::ny());
    let stabel = gtk::Stack::new();
    for (s, navn) in [(&oversikt, Skjerm::Oversikt), (&veiviser, Skjerm::Veiviser), (&bilag, Skjerm::Bilag), (&gjennomgang, Skjerm::Gjennomgang), (&loggside, Skjerm::Logg), (&sendside, Skjerm::Send)] {
        stabel.add_named(&s.rot, Some(navn.navn()));
    }

    let toasts = adw::ToastOverlay::new();
    // Et tips er ikke en melding. En melding sier hva som skjedde med tingene dine, og står
    // midt på til den er lest. Et tips er et tilbud: lite og lett, i hjørnet, og borte av seg selv.
    let tips_tekst = gtk::Label::builder().xalign(0.0).wrap(true).max_width_chars(34).build();
    let tips_knapp = gtk::Button::builder().css_classes(["flat", "tip-act"]).halign(gtk::Align::Start).visible(false).build();
    let tips_ord = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(2).build();
    tips_ord.append(&tips_tekst);
    tips_ord.append(&tips_knapp);
    let tips_kort = gtk::Box::builder().spacing(8).css_classes(["tip"]).build();
    tips_kort.append(&gtk::Image::builder().icon_name("starred-symbolic").pixel_size(13).valign(gtk::Align::Start).margin_top(3).build());
    tips_kort.append(&tips_ord);
    let tips = gtk::Revealer::builder().transition_type(gtk::RevealerTransitionType::Crossfade).transition_duration(350).halign(gtk::Align::End).valign(gtk::Align::Start).margin_top(10).margin_end(14).can_target(false).child(&tips_kort).build();
    let under = gtk::Overlay::builder().child(&stabel).build();
    under.add_overlay(&tips);
    toasts.set_child(Some(&under));
    let visning = adw::ToolbarView::new();
    visning.add_top_bar(&hode);
    visning.set_content(Some(&toasts));
    let (bredde, hoyde, vis_side) = uts(|u| (u.width as i32, u.height as i32, u.sidebar));
    let split = adw::OverlaySplitView::builder().sidebar(&side).content(&visning).show_sidebar(vis_side).min_sidebar_width(280.0).max_sidebar_width(320.0).build();
    let win = adw::ApplicationWindow::builder().application(app).title("Ekorn").default_width(bredde).default_height(hoyde).width_request(360).height_request(420).content(&split).build();
    // Når det ikke er plass til sidefeltet ved siden av kolonnen, glir det over siden i stedet.
    let trangt = adw::Breakpoint::new(adw::BreakpointCondition::new_length(adw::BreakpointConditionLengthType::MaxWidth, 900.0, adw::LengthUnit::Px));
    trangt.add_setter(&split, "collapsed", Some(&true.to_value()));
    win.add_breakpoint(trangt);

    let ui = Rc::new(Ui {
        rot,
        win,
        toasts,
        split,
        stabel,
        sidefelt,
        sideknapp,
        oversikt,
        veiviser,
        bilag,
        gjennomgang,
        logg: loggside,
        send: sendside,
        sendes: RefCell::default(),
        skjerm: Cell::new(Skjerm::Oversikt),
        aar: Cell::new(0),
        meldinger: RefCell::default(),
        nytt_svar: Cell::new(None),
        startmelding: RefCell::default(),
        laasmelding: RefCell::default(),
        forfalt_aapen: Cell::new(false),
        side_paa_oversikt: Cell::new(None),
        sikremappe: RefCell::default(),
        kvittering: RefCell::default(),
        svarknapp: RefCell::default(),
        angreknapp: RefCell::default(),
        veiviser_sist: RefCell::default(),
        sist_merke: RefCell::default(),
        nylig_laast: Cell::new(None),
        tips,
        tips_tekst,
        tips_knapp,
        tips_kjoer: RefCell::default(),
        tips_tur: Cell::new(0),
    });

    let u = ui.clone();
    ui.tips_knapp.connect_clicked(move |_| {
        let kjoer = u.tips_kjoer.borrow_mut().take();
        if let Some(kjoer) = kjoer {
            kjoer();
        }
        u.skjul_tips();
    });
    let u = ui.clone();
    ui.stabel.connect_visible_child_notify(move |_| u.skjul_tips());

    // Handlingene har de samme navnene som i HANDLINGER, og tastene kommer fra utseendet.
    let legg = |navn: &str, f: fn(&Rc<Ui>)| {
        let a = gio::SimpleAction::new(navn, None);
        let u = ui.clone();
        a.connect_activate(move |_, _| f(&u));
        ui.win.add_action(&a);
    };
    legg("kommandoer", kommandoer::palett);
    legg("neste", |u| u.neste());
    legg("oversikt", |u| u.vis(Skjerm::Oversikt, 0));
    legg("logg", |u| u.vis(Skjerm::Logg, 0));
    legg("innstillinger", oppsett::aapne);
    legg("lagring", lager::aapne);
    legg("kalender", |u| u.legg_i_kalenderen());
    legg("bytt_selskap", |u| u.bytt_selskap());
    legg("brev", |u| u.brev());
    legg("oppdater", |u| u.oppdater());
    legg("frister", |u| u.split.set_show_sidebar(!u.split.shows_sidebar()));
    legg("svar", |u| trykk(&u.svarknapp));
    legg("angre", |u| trykk(&u.angreknapp));
    debug_assert!(HANDLINGER.iter().all(|(id, ..)| ui.win.lookup_action(id).is_some()));
    kommandoer::lytt(&ui);

    farger::foelg(&skjerm, || farger::ta_paa(&uts(Clone::clone)));
    utseende::foelg(&ui);
    ui.win.present();

    // EKORN_VEIVISER=<år> og EKORN_BILAG=<år> åpner de skjermene med en gang, og
    // EKORN_SKJERM=<navn>[:<år>] de andre (brukes til skjermbilder).
    let aar_fra = |navn: &str| std::env::var(navn).ok().and_then(|a| a.parse::<i32>().ok());
    if let Some(aar) = aar_fra("EKORN_BILAG") {
        ui.vis(Skjerm::Bilag, aar);
    }
    if let Some(aar) = aar_fra("EKORN_VEIVISER") {
        ui.vis(Skjerm::Veiviser, aar);
    }
    if let Ok(skjerm) = std::env::var("EKORN_SKJERM") {
        let (navn, aar) = skjerm.split_once(':').map_or((skjerm.as_str(), 0), |(n, a)| (n, a.parse().unwrap_or(0)));
        match navn {
            "logg" => ui.vis(Skjerm::Logg, 0),
            "send" => ui.vis(Skjerm::Send, aar),
            "send-prove" | "send-usikker" => {
                ui.vis(Skjerm::Send, aar);
                sende::proevesend(&ui, aar, navn == "send-usikker");
            }
            "gjennomgang" => ui.vis(Skjerm::Gjennomgang, aar),
            "innstillinger" => oppsett::aapne(&ui),
            "lagring" | "lagring-standard" => lager::aapne(&ui),
            "selskap" => skjema::aapne(&ui),
            "kommandoer" => kommandoer::palett(&ui),
            "protokoll" | "laas" => ui.kjoer(navn, aar),
            // Uten aksjer skrives tallgrunnlaget uten å spørre: bare i en utviklerbygg.
            "tallgrunnlag" if cfg!(debug_assertions) => ui.kjoer(navn, aar),
            "tips" => veiviser::tips_skrevet(&ui, aar),
            "finn-bilag" => {
                ui.vis(Skjerm::Bilag, aar);
                if let Some(mappe) = std::env::var_os("EKORN_BILAGSMAPPE") {
                    steg::les_bilagsmappe(&ui, aar, mappe.into());
                }
            }
            _ => {}
        }
    }
}

/// Trykker på en knapp som står framme og kan trykkes.
fn trykk(knapp: &RefCell<Option<gtk::Button>>) {
    let knapp = knapp.borrow().clone();
    if let Some(k) = knapp.filter(|k| k.is_sensitive() && k.is_mapped()) {
        k.emit_clicked();
    }
}

/// `ekorn-app utseende`: les og endre utseendet uten vindu, for en AI-assistent eller et
/// skript. Samme regler som fila: alt i en endring gjøres, eller ingenting.
fn utseende_fra_terminalen(argumenter: &[String]) -> glib::ExitCode {
    use ekorn_core::utseende::{mappe, Slag, Utseende, FELT, FIL};
    let mappe = mappe();
    let (naa, galt) = Utseende::les(&mappe);
    let vis = |u: &Utseende| println!("{}", serde_json::to_string_pretty(&u.til_json()).expect("JSON kan alltid skrives"));
    match argumenter {
        [] => {
            vis(&naa);
            println!("\n{}\n", tr!("Fila: {sti}", sti = mappe.join(FIL).display()));
            for (navn, hva, slag) in FELT {
                println!("{navn}: {}{}", ekorn_core::sprak::tr(hva), match slag {
                    Slag::Tall(minst, mest) => tr!(", fra {minst} til {mest}", minst, mest),
                    Slag::Valg(mulige) | Slag::Liste(mulige) => format!(" ({})", mulige.join(", ")),
                    _ => String::new(),
                });
            }
            if let Some(galt) = galt {
                println!("\n{galt}");
            }
            glib::ExitCode::SUCCESS
        }
        [flagg, resten @ ..] if flagg == "--sett" || flagg == "--tilbakestill" => {
            // En fil som er gal bygges det ikke på: endringen starter fra Ekorns eget utseende.
            let fra = if flagg == "--tilbakestill" { Utseende::default() } else { naa };
            let endringer = match resten {
                [] if flagg == "--tilbakestill" => serde_json::Map::new(),
                [json] if flagg == "--sett" => match serde_json::from_str(json) {
                    Ok(serde_json::Value::Object(o)) => o,
                    _ => {
                        eprintln!("{}", tr!("Endringene skal være JSON i krøllparenteser, for eksempel '{{\"text\": 19}}'. Ingenting er endret."));
                        return glib::ExitCode::FAILURE;
                    }
                },
                _ => {
                    eprintln!("{}", tr!("Bruk: ekorn-app utseende [--sett '<json>' | --tilbakestill]"));
                    return glib::ExitCode::FAILURE;
                }
            };
            match fra.med(&endringer).map_err(|e| tr!("{e} Ingenting er endret.", e)).and_then(|u| u.lagre(&mappe).map(|()| u).map_err(|e| tr!("Utseendet kunne ikke skrives: {e}. Ingenting er endret.", e))) {
                Ok(u) => {
                    vis(&u);
                    println!("\n{}", tr!("Skrevet til {sti}. Appen følger etter i løpet av et sekund eller to.", sti = mappe.join(FIL).display()));
                    glib::ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("{e}");
                    glib::ExitCode::FAILURE
                }
            }
        }
        _ => {
            eprintln!("{}", tr!("Bruk: ekorn-app utseende [--sett '<json>' | --tilbakestill]"));
            glib::ExitCode::FAILURE
        }
    }
}

fn main() -> glib::ExitCode {
    let argumenter: Vec<String> = std::env::args().skip(1).collect();
    if argumenter.first().is_some_and(|a| a == "utseende") {
        return utseende_fra_terminalen(&argumenter[1..]);
    }
    // Fra menyen startes appen i hjemmemappa: da åpnes selskapet som ble brukt sist.
    let dokumenter = glib::user_special_dir(glib::UserDirectory::Documents);
    let rot = mapper::startmappe(std::env::var_os("EKORN_MAPPE").map(PathBuf::from), std::env::current_dir().ok(), dokumenter.as_deref());
    let Some(rot) = rot else {
        eprintln!("{}", tr!("Fant ikke mappa med regnskapet. Start appen i den mappa, eller sett EKORN_MAPPE."));
        return glib::ExitCode::FAILURE;
    };
    let app = adw::Application::builder().application_id("no.michelli.Ekorn").flags(gio::ApplicationFlags::NON_UNIQUE).build();
    app.connect_activate(move |app| bygg(app, rot.clone()));
    app.run_with_args::<&str>(&[])
}

#[cfg(test)]
mod tester {
    use ekorn_core::utseende::TEKSTER;

    /// Koden kan ikke be om en tekst som ikke finnes, og ingen tekst står ubrukt.
    #[test]
    fn koden_bruker_bare_tekster_som_finnes() {
        // Vinduets egne filer, og det vinduene deler i kjernen (der tar `t` utseendet først).
        let kilder = [
            include_str!("main.rs"),
            include_str!("veiviser.rs"),
            include_str!("steg.rs"),
            include_str!("oppsett.rs"),
            include_str!("kommandoer.rs"),
            include_str!("deler.rs"),
            include_str!("sende.rs"),
            include_str!("../../core/src/vindu/aarskort.rs"),
            include_str!("../../core/src/vindu/innsending.rs"),
            include_str!("../../core/src/vindu/oversikt.rs"),
            include_str!("../../core/src/vindu/sider.rs"),
            include_str!("../../core/src/vindu/veiviser.rs"),
        ];
        let mut brukt: Vec<&str> = Vec::new();
        for kilde in kilder {
            for kall in ["t(\"", "tf(\"", "t(u, \"", "tf(u, \"", "t(ut, \""] {
                let mut rest = kilde;
                while let Some(start) = rest.find(kall) {
                    // Bare kall til funksjonen, ikke slutten av et annet navn.
                    let foran = rest[..start].chars().next_back();
                    rest = &rest[start + kall.len()..];
                    if foran.is_some_and(|c| c.is_alphanumeric() || c == '_') {
                        continue;
                    }
                    let id = &rest[..rest.find('"').expect("slutten av id-en")];
                    assert!(TEKSTER.iter().any(|(kjent, _)| *kjent == id), "t(\"{id}\") finnes ikke i TEKSTER");
                    brukt.push(id);
                }
            }
        }
        assert!(brukt.len() > 60, "fant bare {} kall", brukt.len());
        // Noen id-er settes sammen av navnet på en knapp.
        let satt_sammen = |id: &str| ["kort.", "oversikt."].iter().any(|p| id.starts_with(p)) || ekorn_core::vindu::innsending::ALLE.iter().any(|h| id == format!("send.{}", h.navn()) || id == format!("send.{}.til", h.navn()));
        for (id, _) in TEKSTER {
            assert!(satt_sammen(id) || brukt.contains(id), "{id} brukes ikke");
        }
    }

    #[test]
    fn hver_knapp_og_handling_har_navn_og_hjelp() {
        use ekorn_core::utseende::{KNAPPER, LINJE};
        let finnes = |id: String| assert!(TEKSTER.iter().any(|(kjent, _)| **kjent == id), "{id} mangler");
        for k in KNAPPER {
            finnes(format!("kort.{k}"));
            finnes(format!("kort.{k}.hjelp"));
        }
        for k in LINJE {
            finnes(format!("oversikt.{k}"));
            finnes(format!("oversikt.{k}.hjelp"));
        }
    }

    #[test]
    fn neste_steg_vises_uten_kommandoene_fra_terminalen() {
        assert_eq!(super::uten_kommandoer("Lag protokollen for generalforsamlingen (ekorn protokoll 2025)."), "Lag protokollen for generalforsamlingen.");
        assert_eq!(super::uten_kommandoer("Før året (ekorn foer 2025 --bank <fil>), eller knappen i appen."), "Før året.");
    }
}
