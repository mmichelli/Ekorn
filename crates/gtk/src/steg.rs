//! Stegene etter at året er ført: bilag, gjennomgang, protokoll, tallgrunnlag og filene
//! til myndighetene. Hvert steg er et kall til kjernen, og svaret vises og føres i loggen.

use std::rc::Rc;

use adw::prelude::*;
use ekorn_core::vindu::{self, sider};
use ekorn_core::{i_dag, kjerne};
use gtk::{gio, glib};

use crate::deler::{alle_aar, etikett, framhev, luft, melding, pille, tittel};
use crate::utseende::uts;
use crate::{markdown, t, tf, Skjerm, Ui};

/// Spør om én verdi, med forklaring, og gir den til `ferdig` når brukeren bekrefter. Knappen
/// virker først når `godtar` sier at steget kan bruke det som er skrevet.
fn spoer(ui: &Rc<Ui>, tittel: &str, forklaring: &str, ledetekst: &str, knapp: &str, godtar: fn(&str) -> bool, ferdig: impl Fn(String) + 'static) {
    let felt = gtk::Entry::builder().placeholder_text(ledetekst).activates_default(true).build();
    let dialog = adw::AlertDialog::new(Some(tittel), Some(forklaring));
    dialog.set_extra_child(Some(&felt));
    dialog.add_responses(&[("avbryt", &t("felles.avbryt")), ("ok", knapp)]);
    dialog.set_response_appearance("ok", adw::ResponseAppearance::Suggested);
    dialog.set_response_enabled("ok", false);
    dialog.set_default_response(Some("ok"));
    dialog.set_close_response("avbryt");
    dialog.set_focus(Some(&felt));
    let d = dialog.downgrade();
    felt.connect_changed(move |f| {
        if let Some(d) = d.upgrade() {
            d.set_response_enabled("ok", godtar(&f.text()));
        }
    });
    dialog.connect_response(None, move |_, svar| {
        if svar == "ok" {
            ferdig(felt.text().trim().to_string());
        }
    });
    dialog.present(Some(&ui.win));
}

/// Det eieren må skrive selv før et steg: knappen virker først når feltet har det
/// `b.skrives` sier, og det eieren skrev gis til `ferdig`.
pub fn bekreft(ui: &Rc<Ui>, b: &vindu::steg::Bekreft, ferdig: impl Fn(String) + 'static) {
    let felt = gtk::Entry::builder().placeholder_text(b.felt.as_str()).activates_default(true).build();
    let dialog = adw::AlertDialog::new(Some(&b.tittel), Some(&b.tekst));
    dialog.set_extra_child(Some(&felt));
    dialog.add_responses(&[("avbryt", &t("felles.avbryt")), ("ok", &b.knapp)]);
    dialog.set_response_appearance("ok", adw::ResponseAppearance::Destructive);
    dialog.set_response_enabled("ok", false);
    dialog.set_default_response(Some("ok"));
    dialog.set_close_response("avbryt");
    dialog.set_focus(Some(&felt));
    let (d, krav) = (dialog.downgrade(), b.clone());
    felt.connect_changed(move |f| {
        if let Some(d) = d.upgrade() {
            d.set_response_enabled("ok", krav.godtar(&f.text()));
        }
    });
    dialog.connect_response(None, move |_, svar| {
        if svar == "ok" {
            ferdig(felt.text().to_string());
        }
    });
    dialog.present(Some(&ui.win));
}

pub fn protokoll(ui: &Rc<Ui>, aar: i32) {
    let u = ui.clone();
    let (aar_tekst, neste) = (aar.to_string(), (aar + 1).to_string());
    spoer(ui, &tf("protokoll.tittel", &[("aar", &aar_tekst)]), &tf("protokoll.tekst", &[("aar", &aar_tekst), ("neste", &neste)]), &t("protokoll.felt"), &t("protokoll.knapp"), vindu::steg::er_moetedato, move |dato| {
        u.meld("protokoll", aar, vindu::steg::protokoll(&u.rot, aar, &dato))
    });
}

pub fn config(ui: &Rc<Ui>, aar: i32) {
    let u = ui.clone();
    let aar_tekst = aar.to_string();
    // Uten aksjer per 31.12 er formuesverdien 0: ingenting å spørre om.
    let poster = match vindu::steg::tallgrunnlag(&ui.rot, aar, None) {
        vindu::steg::Tallgrunnlag::Ferdig(r) => return ui.meld("config", aar, r),
        vindu::steg::Tallgrunnlag::Spoer(p) => p.join(", "),
    };
    spoer(ui, &tf("tallgrunnlag.tittel", &[("aar", &aar_tekst)]), &tf("tallgrunnlag.tekst", &[("aar", &aar_tekst), ("poster", &poster)]), &t("tallgrunnlag.felt"), &t("tallgrunnlag.knapp"), vindu::steg::er_formuesverdi, move |verdi| {
        if let vindu::steg::Tallgrunnlag::Ferdig(r) = vindu::steg::tallgrunnlag(&u.rot, aar, Some(&verdi)) {
            u.meld("config", aar, r);
        }
    });
}

pub fn innsending(ui: &Rc<Ui>, aar: i32) {
    ui.meld("innsending", aar, vindu::steg::innsending(&ui.rot, aar, &i_dag().to_string()));
}

/// Gjennomgangen som en egen skjerm: det en regnskapsfører trenger for å se over året.
/// Bare lesing. Den skrives til en fil først når brukeren ber om det.
pub fn tegn_gjennomgang(ui: &Rc<Ui>) {
    let (aar, side) = (ui.aar.get(), &ui.gjennomgang);
    side.toem();
    let g = uts(|u| sider::gjennomgang(&ui.rot, aar, u, &i_dag().to_string()));
    side.legg(&tittel(&g.tittel));
    side.legg(&etikett(&g.undertittel, &["dim-label"]));
    if let Some((tekst, feil)) = &*ui.kvittering.borrow() {
        side.legg(&melding(tekst, *feil));
    }
    if let Some(e) = &g.feil {
        side.legg(&melding(e, true));
        return side.knapper(&[alle_aar()]);
    }
    // Funnene står øverst, og kan ikke skjules.
    if let Some(funn) = &g.funn {
        side.legg(&melding(funn, true));
    }
    side.legg(&markdown::vis(&g.markdown));
    let lagre = framhev(pille(&t("gjennomgang.lagre"), &t("gjennomgang.lagre.hjelp")));
    let u = ui.clone();
    lagre.connect_clicked(move |_| gjennomgang_til_fil(&u, aar));
    side.knapper(&[alle_aar(), ui.kopier_knapp(&g.tekst, &t("gjennomgang.kopier.hjelp")), lagre]);
}

/// Skriver gjennomgangen til en fil brukeren velger, så den kan sendes til regnskapsfører.
fn gjennomgang_til_fil(ui: &Rc<Ui>, aar: i32) {
    let dialog = gtk::FileDialog::builder().title(t("gjennomgang.lagre.dialog")).modal(true).initial_name(format!("gjennomgang-{aar}.md")).build();
    let u = ui.clone();
    dialog.save(Some(&ui.win), gio::Cancellable::NONE, move |valgt| {
        let Some(sti) = valgt.ok().and_then(|f| f.path()) else { return };
        let r = vindu::steg::gjennomgang_til_fil(&u.rot, aar, &sti, &i_dag().to_string());
        // Det som skjedde står både her og på årskortet.
        *u.kvittering.borrow_mut() = Some(match &r {
            Ok(t) => (t.clone(), false),
            Err(t) => (t.clone(), true),
        });
        u.gjennomgang.til_toppen();
        u.meld("gjennomgang", aar, r);
    });
}

/// Bilagene som en egen skjerm: hva året trenger, hva som er lagt ved, og en knapp per bilag.
pub fn tegn_bilag(ui: &Rc<Ui>) {
    let (aar, side) = (ui.aar.get(), &ui.bilag);
    side.toem();
    let b = uts(|u| sider::bilag(&ui.rot, aar, u));
    side.legg(&tittel(&b.tittel));
    side.legg(&etikett(&b.undertittel, &["dim-label"]));
    // Loven og hva Ekorn gjør med fila er bakgrunn: det som mangler, er det siden handler om.
    side.legg(&etikett(&b.om, &["caption", "dim-label"]));
    if let Some((tekst, feil)) = &*ui.kvittering.borrow() {
        side.legg(&melding(tekst, *feil));
    }
    let veiviser = pille(&b.til_veiviseren, &b.til_veiviseren_hjelp);
    let u = ui.clone();
    veiviser.connect_clicked(move |_| u.vis(Skjerm::Veiviser, aar));
    let finn = pille(&b.finn, &b.finn_hjelp);
    let u = ui.clone();
    finn.connect_clicked(move |_| finn_bilag(&u, aar));
    side.knapper(&[alle_aar(), veiviser, finn]);
    if let Some(e) = &b.feil {
        return side.legg(&melding(e, true));
    }
    if let Some(ingen) = &b.ingen {
        side.legg(&etikett(ingen, &["dim-label"]));
    }
    if let Some((tekst, alt_er_der)) = &b.status {
        let status = etikett(tekst, &["heading", if *alt_er_der { "success" } else { "warning" }]);
        status.set_margin_top(luft(8));
        side.legg(&status);
    }
    for r in b.bilag {
        let kort = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(4).css_classes(["card", "valg"]).build();
        let hode = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        let navn = etikett(&format!("{}  {}", if r.lagt_ved { "✓" } else { "○" }, r.gjelder), &["navn"]);
        navn.set_hexpand(true);
        hode.append(&navn);
        hode.append(&gtk::Label::builder().label(r.merke.as_str()).valign(gtk::Align::Start).css_classes(["caption", if r.mangler { "warning" } else { "dim-label" }]).build());
        kort.append(&hode);
        kort.append(&etikett(&r.dokument, &[]));
        kort.append(&etikett(&r.hvorfor, &["caption", "dim-label"]));
        for f in &r.filer {
            kort.append(&etikett(f, &["caption", "ferdig"]));
        }
        if let Some(f) = &r.feil {
            kort.append(&etikett(f, &["caption", "error"]));
        }
        let knapp = gtk::Button::builder().label(r.knapp.as_str()).halign(gtk::Align::Start).margin_top(6).css_classes(["pill"]).build();
        // Hvert kort har sin knapp, og ingen av dem er viktigere enn de andre: ingen er framhevet.
        let (u, nr) = (ui.clone(), r.nr.clone());
        knapp.connect_clicked(move |_| {
            let dialog = gtk::FileDialog::builder().title(t("bilag.velg")).modal(true).build();
            let (u, nr) = (u.clone(), nr.clone());
            dialog.open(Some(&u.win.clone()), gio::Cancellable::NONE, move |valgt| {
                let Some(sti) = valgt.ok().and_then(|f| f.path()) else { return };
                let r = vindu::steg::legg_ved(&u.rot, aar, &nr, &sti);
                let _ = ekorn_core::logg::foer_svar(&u.rot, "bilag", Some(aar), &r);
                *u.kvittering.borrow_mut() = Some(match r {
                    Ok(t) => (t, false),
                    Err(t) => (t, true),
                });
                // Tegnes på nytt når GTK er ledig, så knappen ikke fjernes midt i et trykk.
                let u2 = u.clone();
                glib::idle_add_local_once(move || {
                    u2.bilag.til_toppen();
                    u2.tegn();
                });
            });
        });
        kort.append(&knapp);
        side.legg(&kort);
    }
}

/// Velg en mappe, og se hvilke filer i den som passer til bilag som mangler. Leser i en egen
/// tråd. Hvert forslag har en knapp som legger fila ved; ingenting legges ved av seg selv.
fn finn_bilag(ui: &Rc<Ui>, aar: i32) {
    let dialog = gtk::FileDialog::builder().title(sider::velg_bilagsmappe()).modal(true).build();
    if let Some(ned) = glib::user_special_dir(glib::UserDirectory::Downloads).filter(|d| d.is_dir()) {
        dialog.set_initial_folder(Some(&gio::File::for_path(ned)));
    }
    let u = ui.clone();
    dialog.select_folder(Some(&ui.win), gio::Cancellable::NONE, move |valgt| {
        if let Some(mappe) = valgt.ok().and_then(|f| f.path()) {
            les_bilagsmappe(&u, aar, mappe);
        }
    });
}

/// Leser mappa i en egen tråd og viser det som passer. Også for skjermbilder
/// (`EKORN_SKJERM=finn-bilag:<år>` med `EKORN_BILAGSMAPPE`).
pub(crate) fn les_bilagsmappe(ui: &Rc<Ui>, aar: i32, mappe: std::path::PathBuf) {
    let (rot, u) = (ui.rot.clone(), ui.clone());
    glib::spawn_future_local(async move {
        let r = gio::spawn_blocking(move || kjerne::foreslaa_bilag(&rot, aar, &mappe)).await.unwrap_or_else(|_| Err(sider::bilagsmappe_stoppet()));
        match r {
            Ok(funn) => vis_funn(&u, aar, funn),
            Err(e) => {
                *u.kvittering.borrow_mut() = Some((e, true));
                u.tegn();
            }
        }
    });
}

fn vis_funn(ui: &Rc<Ui>, aar: i32, funn: Vec<kjerne::Bilagsfunn>) {
    let (innledning, tittel, funn) = sider::bilagsfunn(&funn);
    let innhold = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(12).margin_top(12).margin_bottom(24).margin_start(24).margin_end(24).build();
    innhold.append(&etikett(&innledning, &[]));
    let rull = gtk::ScrolledWindow::builder().child(&innhold).hscrollbar_policy(gtk::PolicyType::Never).vexpand(true).build();
    let visning = adw::ToolbarView::new();
    visning.add_top_bar(&adw::HeaderBar::new());
    visning.set_content(Some(&rull));
    let dialog = adw::Dialog::builder().title(tittel).content_width(640).content_height((220 + 150 * funn.len() as i32).min(640)).child(&visning).build();
    for f in funn {
        let kort = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(4).css_classes(["card", "valg"]).build();
        kort.append(&etikett(&f.navn, &["navn"]));
        if let Some(m) = &f.merknad {
            kort.append(&etikett(m, &["caption", "dim-label"]));
        }
        for (nr, tekst, framhevet) in f.forslag {
            let knapp = gtk::Button::builder().label(&tekst).halign(gtk::Align::Start).css_classes(["pill"]).build();
            if let Some(l) = knapp.child().and_downcast::<gtk::Label>() {
                l.set_wrap(true);
                l.set_xalign(0.0);
            }
            if framhevet {
                knapp.add_css_class("suggested-action");
            }
            let (u, sti, d, k) = (ui.clone(), f.fil.clone(), dialog.clone(), kort.clone());
            knapp.connect_clicked(move |_| {
                let r = vindu::steg::legg_ved(&u.rot, aar, &nr, &sti);
                let _ = ekorn_core::logg::foer_svar(&u.rot, "bilag", Some(aar), &r);
                let ok = r.is_ok();
                *u.kvittering.borrow_mut() = Some(match r {
                    Ok(t) => (t, false),
                    Err(t) => (t, true),
                });
                if ok {
                    // Fila er lagt ved: kortet går bort, og resten står.
                    k.set_sensitive(false);
                    k.set_opacity(0.5);
                }
                let (u2, d2) = (u.clone(), d.clone());
                glib::idle_add_local_once(move || {
                    u2.tegn();
                    if !ok {
                        d2.close();
                    }
                });
            });
            kort.append(&knapp);
        }
        innhold.append(&kort);
    }
    dialog.present(Some(&ui.win));
}
