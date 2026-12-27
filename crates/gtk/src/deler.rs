//! Delene skjermene er bygget av: de samme som i søsterappen Elg (crates/gtk/src/pages.rs),
//! så de to appene ser ut som de kommer fra samme sted. En side er én kolonne på snø med
//! en stor tittel, og én liten flytende linje med knapper over nedre kant.

use adw::prelude::*;
use gtk::glib;

use crate::utseende::uts;
use crate::t;

// Rangordenen, den samme på hver skjerm og i hver dialog:
//   1. sidens tittel (.doc-title), én per skjerm
//   2. overskriften på et kort eller et spørsmål (.section, .aarstall)
//   3. navnet på en rad eller et punkt (.navn): tung, i lesestørrelse
//   4. lesetekst
//   5. det som står ved siden av (caption, dempet): hvorfor, når, hvor
//   en liten dempet overskrift (heading + dim-label) står over en gruppe
// Handlinger: én fylt knapp per skjerm (det som er neste), ellers tonede piller i vanlig
// vekt, og lenker (.lenke) for det som står i margen. Ingen knapp er tyngre enn en tittel.
// Skriften er utformingen. Én skala, hvert trinn 1,2 ganger det forrige, fra størrelsen
// teksten leses i (17 punkter der systemets er 16): 0,833 for det som står ved siden av
// (taster, tidspunkt), 1 for lesing, 1,2 / 1,44 / 1,728 for de tre overskriftene. Sidens
// tittel er den største. Lesetekst er satt åpent (1,5), overskrifter tett.
/// Elgs stilark, med Ekorns egne deler nederst. Størrelsene som følger utseendet står i
/// `utseende::css`.
pub const CSS: &str = "
.doc-title { font-weight: 800; letter-spacing: -0.02em; line-height: 1.15; }
.person, .person > button { border-radius: 999px; }
.person { padding: 2px 12px; min-height: 26px; font-weight: 500; background: alpha(currentColor, 0.07); }
.person.talking { background: @accent_bg_color; color: @accent_fg_color; }
.person.last { box-shadow: inset 0 0 0 1.5px @accent_bg_color; }
.floatbar { background: @popover_bg_color; border-radius: 999px; padding: 5px; box-shadow: 0 6px 24px alpha(black, 0.16), 0 0 0 1px alpha(currentColor, 0.08); }
button.pill { padding: 5px 16px; font-weight: 500; }
button.lenke { font-weight: 500; color: @accent_color; padding: 2px 8px; min-height: 0; margin-left: -8px; }
.floatbar button { padding: 4px 16px; font-weight: 500; }
.slor { background-image: linear-gradient(to bottom, alpha(@window_bg_color, 0), @window_bg_color 62%); }
.key { font-size: 0.833em; font-weight: 400; opacity: 0.55; }
.stop { color: @destructive_color; }
.who { font-weight: 700; font-size: 0.833em; letter-spacing: 0.01em; }
.section { font-weight: 700; letter-spacing: -0.005em; line-height: 1.25; }
.quiet { font-weight: 400; opacity: 0.7; }
.offer { padding: 10px 10px 10px 16px; border-radius: 12px; background: alpha(@accent_bg_color, 0.12); }
toast { margin-bottom: 76px; }
.tip { padding: 8px 13px 8px 10px; border-radius: 12px; font-size: 0.9em; line-height: 1.35; color: alpha(currentColor, 0.72); background: alpha(@popover_bg_color, 0.92); box-shadow: 0 2px 10px alpha(black, 0.07), 0 0 0 1px alpha(currentColor, 0.06); }
.tip image { color: @accent_color; }
.tip-act { padding: 0 2px; min-height: 0; font-weight: 600; color: @accent_color; }
.spot entry { font-size: 1.25em; min-height: 44px; background: none; box-shadow: none; outline: none; }
.spot list { background: none; }
.spot row { border-radius: 10px; margin: 0 8px; }
.notepad, .notepad text { background: none; }

.aarstall { font-weight: 800; letter-spacing: -0.01em; line-height: 1.2; }
.kort, .valg { border-radius: 12px; }
.person.gjort { color: @success_color; background: alpha(@success_color, 0.1); }
.person.venter { opacity: 0.65; }
.knapper button, .offer button { padding: 4px 16px; font-weight: 500; }
.knapper button { background: alpha(currentColor, 0.07); }
.knapper button:hover { background: alpha(currentColor, 0.12); }
.knapper button.suggested-action, .offer button.suggested-action { background: @accent_bg_color; color: @accent_fg_color; }
.dager { font-size: 1.44em; font-weight: 800; }
.melding { border-radius: 12px; background: alpha(@success_color, 0.1); }
.melding.error { background: alpha(@error_color, 0.1); }
.ferdig { color: @success_color; }
.navn { font-weight: 700; }
.valg button.pill { padding: 4px 16px; font-weight: 500; }
.rad { padding: 8px 10px; border-radius: 10px; }
.rad.naa { background: alpha(@accent_bg_color, 0.12); padding: 12px 10px; }
.rad.venter .navn { font-weight: 500; opacity: 0.72; }
.rad.gjort .navn { font-weight: 500; }
.tegn { font-weight: 700; }
.rad.gjort .tegn { color: @success_color; }
.rad.naa .tegn { color: @accent_color; }
.rad.venter .tegn { opacity: 0.4; }
.rad button.pill { padding: 2px 13px; font-weight: 500; }
.rad button.pill.flat { font-size: 0.9em; }
.rad button.pill.flat { background: alpha(currentColor, 0.07); }
";

/// Et mål i punkter, strukket eller krympet etter tettheten brukeren har valgt.
pub fn luft(punkter: i32) -> i32 {
    (f64::from(punkter) * uts(|u| u.luft())).round() as i32
}

/// Tekst som leses: brytes over flere linjer, og har utseendets linjeavstand.
pub fn etikett(tekst: &str, klasser: &[&str]) -> gtk::Label {
    let l = gtk::Label::builder().label(tekst).xalign(0.0).wrap(true).wrap_mode(gtk::pango::WrapMode::WordChar).css_classes(klasser.to_vec()).build();
    if !klasser.iter().any(|k| ["doc-title", "section", "aarstall"].contains(k)) {
        l.add_css_class("les");
    }
    l
}

/// Tekst i sidefeltet: i systemets størrelse, og brutt mellom ord.
pub fn sidetekst(tekst: &str, klasser: &[&str]) -> gtk::Label {
    gtk::Label::builder().label(tekst).xalign(0.0).wrap(true).css_classes(klasser.to_vec()).build()
}

/// En liten, dempet overskrift over en del av siden.
pub fn overskrift(tekst: &str) -> gtk::Label {
    etikett(tekst, &["heading", "dim-label"])
}

/// Sidens tittel: stor og tung, som et dokuments.
pub fn tittel(tekst: &str) -> gtk::Label {
    etikett(tekst, &["doc-title"])
}

/// Det som nettopp skjedde, eller det som er galt. Teksten kan merkes og kopieres.
pub fn melding(tekst: &str, feil: bool) -> gtk::Label {
    let l = etikett(&vist(tekst), if feil { &["melding", "error"] } else { &["melding"] });
    l.set_selectable(true);
    l
}

pub use ekorn_core::vindu::tekst::{uten_fnr, vist};

/// En stille, rund knapp til de flytende linjene.
pub fn pille(navn: &str, hjelp: &str) -> gtk::Button {
    let b = gtk::Button::builder().label(navn).css_classes(["flat", "pill"]).build();
    if !hjelp.is_empty() {
        b.set_tooltip_text(Some(hjelp));
    }
    b
}

/// Gjør en knapp til den ene som peker videre.
pub fn framhev(b: gtk::Button) -> gtk::Button {
    b.remove_css_class("flat");
    b.add_css_class("suggested-action");
    b
}

/// En knapp som viser tasten for en handling ved siden av navnet sitt.
pub fn med_tast(b: gtk::Button, handling: &str) -> gtk::Button {
    let Some(tast) = uts(|u| u.tast(handling)).map(|t| t.vist()) else { return b };
    let navn = b.label().unwrap_or_default();
    let begge = gtk::Box::new(gtk::Orientation::Horizontal, 7);
    begge.append(&gtk::Label::new(Some(&navn)));
    begge.append(&gtk::Label::builder().label(&tast).css_classes(["key"]).build());
    b.set_child(Some(&begge));
    b.update_property(&[gtk::accessible::Property::Label(&navn), gtk::accessible::Property::KeyShortcuts(&tast)]);
    b
}

/// Det som er aktuelt nå: en tonet rad med tekst til venstre og knapper til høyre.
pub fn tilbud(tekst: &impl IsA<gtk::Widget>) -> gtk::Box {
    let rad = gtk::Box::builder().orientation(gtk::Orientation::Horizontal).spacing(8).css_classes(["offer"]).build();
    tekst.set_hexpand(true);
    rad.append(tekst);
    rad
}

/// Hver side har den samme kolonnen, så venstrekanten står stille fra side til side.
pub fn kolonne(barn: &impl IsA<gtk::Widget>) -> adw::Clamp {
    let clamp = adw::Clamp::builder().child(barn).margin_start(18).margin_end(18).build();
    crate::utseende::kolonne(&clamp);
    clamp
}

pub fn toem(boks: &gtk::Box) {
    while let Some(barn) = boks.first_child() {
        boks.remove(&barn);
    }
}

/// Høyden den flytende linja og sløret bak den dekker nederst på siden.
const UNDER_LINJA: i32 = 96;

/// En skjerm: innholdet i én kolonne som kan rulles, og en flytende linje med knapper.
pub struct Side {
    pub rot: gtk::Overlay,
    pub innhold: gtk::Box,
    linje: gtk::Box,
    rull: gtk::ScrolledWindow,
}

impl Side {
    pub fn ny() -> Self {
        let innhold = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(10).margin_top(36).margin_bottom(110).css_classes(["side"]).build();
        let rull = gtk::ScrolledWindow::builder().child(&kolonne(&innhold)).hscrollbar_policy(gtk::PolicyType::Never).vexpand(true).hexpand(true).build();
        let linje = gtk::Box::builder().orientation(gtk::Orientation::Horizontal).spacing(2).halign(gtk::Align::Center).valign(gtk::Align::End).margin_bottom(22).css_classes(["floatbar"]).build();
        let rot = gtk::Overlay::builder().child(&rull).build();
        // Et slør bak linja: teksten toner ut under knappene i stedet for å stå bak dem.
        let slor = gtk::Box::builder().valign(gtk::Align::End).height_request(UNDER_LINJA).can_target(false).css_classes(["slor"]).build();
        linje.bind_property("visible", &slor, "visible").sync_create().build();
        rot.add_overlay(&slor);
        rot.add_overlay(&linje);
        Side { rot, innhold, linje, rull }
    }

    /// Tømmer siden før den tegnes på nytt.
    pub fn toem(&self) {
        toem(&self.innhold);
        toem(&self.linje);
        self.linje.set_visible(false);
        self.innhold.set_spacing(luft(10));
    }

    pub fn legg(&self, barn: &impl IsA<gtk::Widget>) {
        self.innhold.append(barn);
    }

    /// Knappene i den flytende linja. Uten knapper vises ikke linja.
    pub fn knapper(&self, knapper: &[gtk::Button]) {
        for k in knapper {
            self.linje.append(k);
        }
        self.linje.set_visible(!knapper.is_empty());
    }

    /// Delene som er lagt på siden fra og med nummer `fra`.
    pub fn deler_fra(&self, fra: usize) -> Vec<gtk::Widget> {
        std::iter::successors(self.innhold.first_child(), |w| w.next_sibling()).skip(fra).collect()
    }

    /// Ruller så langt som trengs for at hele `w` står over den flytende linja, men aldri så
    /// langt at toppen av `w` forsvinner.
    pub fn rull_fram(&self, w: &impl IsA<gtk::Widget>) {
        rull_fram(&self.rull, w);
    }

    /// Som [`Self::rull_fram`], for noe som nettopp ble lagt på siden: det har ingen plass før
    /// siden er lagt ut på nytt, og det skjer etter den første bildeoppdateringen.
    pub fn rull_fram_naar_klar(&self, w: &impl IsA<gtk::Widget>) {
        let (rull, lagt_ut) = (self.rull.downgrade(), std::cell::Cell::new(false));
        w.add_tick_callback(move |w, _| {
            if !lagt_ut.replace(true) || w.height() == 0 {
                return glib::ControlFlow::Continue;
            }
            if let Some(rull) = rull.upgrade() {
                rull_fram(&rull, w);
            }
            glib::ControlFlow::Break
        });
    }

    pub fn til_toppen(&self) {
        self.rull.vadjustment().set_value(0.0);
    }
}

fn rull_fram(rull: &gtk::ScrolledWindow, w: &impl IsA<gtk::Widget>) {
    let Some(plass) = w.compute_bounds(rull) else { return };
    let mangler = f64::from(plass.y() + plass.height()) - f64::from(rull.height() - UNDER_LINJA);
    let rom = f64::from(plass.y()) - 12.0;
    let ned = mangler.min(rom);
    if ned > 0.0 {
        crate::bevegelse::rull(rull, rull.vadjustment().value() + ned);
    }
}

/// En lang tekst i en dialog: ingressen til dialogen selv, og resten som en venstrestilt liste.
/// Alt i teksten vises. En lang tekst midtstilt i en dialog er ikke til å lese.
pub fn dialogtekst(tekst: &str) -> (String, Option<gtk::Widget>) {
    let Some((ingress, resten)) = tekst.split_once("\n\n") else { return (tekst.to_string(), None) };
    let boks = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(10).build();
    for linje in resten.lines().filter(|l| !l.trim().is_empty()) {
        let ren = linje.trim_start();
        if let Some(punkt) = ren.strip_prefix("•  ") {
            let rad = gtk::Box::new(gtk::Orientation::Horizontal, 8);
            rad.append(&gtk::Label::builder().label("●").valign(gtk::Align::Start).css_classes(["warning", "caption"]).margin_top(2).build());
            let l = sidetekst(punkt, &[]);
            l.set_hexpand(true);
            rad.append(&l);
            boks.append(&rad);
        } else if let Some(under) = ren.strip_prefix("- ") {
            let l = sidetekst(under, &["caption", "dim-label"]);
            l.set_margin_start(20);
            boks.append(&l);
        } else {
            boks.append(&sidetekst(linje, &["heading"]));
        }
    }
    (ingress.to_string(), Some(boks.upcast()))
}

/// Knappen som går tilbake til oversikten, først i hver linje.
pub fn alle_aar() -> gtk::Button {
    let b = med_tast(pille(&t("felles.alle_aar"), &t("felles.alle_aar.hjelp")), "oversikt");
    b.set_action_name(Some("win.oversikt"));
    b
}
