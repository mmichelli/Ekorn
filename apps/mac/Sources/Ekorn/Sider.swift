// Bilagene, gjennomgangen og loggen.
import SwiftUI

struct Bilag: View {
    @EnvironmentObject var core: Core
    @Environment(\.look) var look
    let side: J
    let aar: Int

    var body: some View {
        Side {
            Overskrift(tittel: side["tittel"].t, under: side["undertittel"].s)
            if let om = side["om"].ikkeTom { Tekst(om, dempet: true, liten: true) }
            Melding(side["kvittering"])
            if side["status"].finnes {
                Varsel(tekst: side["status"]["tekst"].t, klasse: side["status"]["alt_er_der"].b ? "success" : "warning")
            }
            if let i = side["ingen"].ikkeTom { Tekst(i, dempet: true) }
            if let f = side["feil"].ikkeTom { Varsel(tekst: f, klasse: "error") }
            ForEach(side["bilag"].liste) { b in kort(b.j) }
            Flyt {
                Knapp(navn: side["finn"]["knapp"].t, hjelp: side["finn"]["hjelp"].s, ikon: "doc.text.magnifyingglass") {
                    if let url = Panel.mappe(side["finn"]["dialog"].t) { core.send("finn_bilag", ["aar": aar, "path": url.path]) }
                }
                Knapp(navn: side["til_veiviseren"]["knapp"].t, hjelp: side["til_veiviseren"]["hjelp"].s, ikon: "wand.and.stars") {
                    core.send("vis", ["skjerm": "veiviser", "aar": aar])
                }
            }
        }
    }

    private func kort(_ b: J) -> some View {
        Kort {
            HStack(alignment: .firstTextBaseline, spacing: 12) {
                Image(systemName: b["lagt_ved"].b ? "checkmark.circle.fill" : "circle")
                    .foregroundStyle(b["lagt_ved"].b ? look.suksess : look.dempet)
                VStack(alignment: .leading, spacing: look.px(6)) {
                    HStack(alignment: .firstTextBaseline) {
                        Text(b["gjelder"].t).font(look.f(look.tekst, .semibold)).foregroundStyle(look.blekk)
                            .fixedSize(horizontal: false, vertical: true)
                        Spacer()
                        Merke(tekst: b["merke"].t, klasse: b["mangler"].b ? "warning" : "dim")
                    }
                    Tekst(b["dokument"].t)
                    if let h = b["hvorfor"].ikkeTom { Tekst(h, dempet: true, liten: true) }
                    ForEach(b["filer"].liste) { f in
                        Label(f.j.t, systemImage: "doc.fill").font(look.liten).foregroundStyle(look.blekk)
                    }
                    if let f = b["feil"].ikkeTom { Tekst(f, liten: true, farge: look.feil) }
                    Knapp(navn: b["knapp"].t, framhevet: b["mangler"].b, ikon: "paperclip") {
                        if let url = Panel.fil(side["velg"].t) { core.send("legg_ved", ["aar": aar, "nr": b["nr"].t, "path": url.path]) }
                    }
                }
            }
        }
    }
}

/// Forslagene fra «Finn bilag i en mappe»: hver fil, og bilagene den kan høre til.
struct Funn: View {
    @EnvironmentObject var core: Core
    @Environment(\.look) var look
    @Environment(\.dismiss) var dismiss
    let j: J
    @State private var lagtVed: Set<String> = []

    var body: some View {
        VStack(alignment: .leading, spacing: 14) {
            Text(j["tittel"].t).font(look.h2).foregroundStyle(look.blekk)
            if let i = j["innledning"].ikkeTom { Tekst(i, dempet: true) }
            ScrollView {
                VStack(alignment: .leading, spacing: 10) {
                    ForEach(j["filer"].liste) { f in
                        let sti = f.j["path"].t
                        Kort {
                            Label(f.j["navn"].t, systemImage: lagtVed.contains(sti) ? "checkmark.circle.fill" : "doc.fill")
                                .font(look.f(look.tekst, .semibold)).foregroundStyle(look.blekk)
                            if let m = f.j["merknad"].ikkeTom { Tekst(m, dempet: true, liten: true) }
                            Flyt {
                                ForEach(f.j["forslag"].liste) { p in
                                    Knapp(navn: p.j["knapp"].t, framhevet: p.j["framhevet"].b, aktiv: !lagtVed.contains(sti)) {
                                        core.send("legg_ved", ["aar": j["aar"].i ?? core.aar, "nr": p.j["nr"].t, "path": sti]) { r in
                                            if r["ok"].b { lagtVed.insert(sti) }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            HStack { Spacer(); Button("OK") { dismiss() }.keyboardShortcut(.defaultAction) }
        }
        .padding(24)
        .frame(minWidth: 560, idealWidth: 640, minHeight: 420, idealHeight: 560)
        .background(look.grunn)
    }
}

/// Gjennomgangen og loggen: et dokument som er ferdig delt opp i linjer og biter.
struct Dokument: View {
    @EnvironmentObject var core: Core
    @Environment(\.look) var look
    let side: J
    let aar: Int
    let lagre: Bool
    @State private var kopiert = false

    var body: some View {
        Side {
            Overskrift(tittel: side["tittel"].t, under: side["undertittel"].s)
            Melding(side["kvittering"])
            if let f = side["feil"].ikkeTom { Varsel(tekst: f, klasse: "error") }
            if let f = side["funn"].ikkeTom { Varsel(tekst: f, klasse: "error") }
            HStack(spacing: 10) {
                Knapp(navn: core.tx("felles.kopier"), hjelp: core.tx(lagre ? "gjennomgang.kopier.hjelp" : "logg.kopier.hjelp"), ikon: "doc.on.doc") {
                    core.kopier(side["tekst"].t)
                    kopiert = true
                }
                if lagre {
                    Knapp(navn: side["lagre"]["knapp"].t, hjelp: side["lagre"]["hjelp"].s, ikon: "square.and.arrow.down") {
                        if let url = Panel.lagre(side["lagre"]["dialog"].t, navn: side["lagre"]["filnavn"].t) {
                            core.send("gjennomgang_lagre", ["aar": aar, "path": url.path])
                        }
                    }
                }
                if kopiert { Text(core.tx("felles.kopiert")).font(look.liten).foregroundStyle(look.suksess) }
            }
            Kort {
                LazyVStack(alignment: .leading, spacing: 0) {
                    ForEach(side["linjer"].liste) { l in Linje(biter: l.j.a) }
                }
                .textSelection(.enabled)
            }
        }
    }
}

/// Én linje i et dokument: bitene med stilene sine.
struct Linje: View {
    @Environment(\.look) var look
    let biter: [J]

    var body: some View {
        let stiler = Set(biter.first?["stiler"].a.map(\.t) ?? [])
        if stiler.contains("gap") {
            Color.clear.frame(height: look.tekst * 0.55)
        } else if stiler.contains("table") {
            ScrollView(.horizontal, showsIndicators: false) {
                tekst.font(.system(size: look.tekst * 0.8, design: .monospaced)).foregroundStyle(look.blekk).fixedSize()
            }
        } else if stiler.contains("quote") {
            tekst.font(look.f(look.tekst * 0.92).italic()).foregroundStyle(look.dempet)
                .lineSpacing(look.mellom * 0.8)
                .fixedSize(horizontal: false, vertical: true)
                .padding(.leading, 12)
                .frame(maxWidth: .infinity, alignment: .leading)
        } else {
            tekst
                .font(font(stiler))
                .foregroundStyle(look.blekk)
                .lineSpacing(look.mellom * 0.8)
                .fixedSize(horizontal: false, vertical: true)
                .padding(.leading, stiler.contains("list") ? 6 : 0)
                .padding(.top, stiler.contains("h1") || stiler.contains("h2") ? look.px(8) : 0)
                .frame(maxWidth: .infinity, alignment: .leading)
        }
    }

    private func font(_ s: Set<String>) -> Font {
        if s.contains("h1") { return look.h1 }
        if s.contains("h2") { return look.h2 }
        if s.contains("h3") { return look.h3 }
        return look.f(look.tekst * 0.94)
    }

    private var tekst: Text {
        biter.reduce(Text("")) { sum, b in
            let st = Set(b["stiler"].a.map(\.t))
            var t = Text(b["tekst"].t.replacingOccurrences(of: "\t", with: " "))
            if st.contains("bold") { t = t.bold() }
            if st.contains("italic") { t = t.italic() }
            if st.contains("code") { t = t.font(.system(size: look.tekst * 0.86, design: .monospaced)) }
            return sum + t
        }
    }
}
