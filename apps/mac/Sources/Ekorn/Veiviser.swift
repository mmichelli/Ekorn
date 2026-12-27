// Veiviseren: fila fra banken, ett spørsmål om gangen, og tallene før regnskapet skrives.
import SwiftUI
import UniformTypeIdentifiers

struct Veiviser: View {
    @EnvironmentObject var core: Core
    @Environment(\.look) var look
    @Environment(\.accessibilityReduceMotion) var rolig
    let side: J
    let aar: Int

    var body: some View {
        let inn = side["innhold"]
        Side {
            Overskrift(tittel: side["tittel"].t, under: side["undertittel"].s)
            if side["framdrift"].finnes, let alt = side["framdrift"]["alt"].n, alt > 0 {
                ProgressView(value: side["framdrift"]["gjort"].n ?? 0, total: alt).tint(look.aksent)
                    .animation(rolig ? nil : .easeInOut(duration: 0.35), value: side["framdrift"]["gjort"].n ?? 0)
            }
            Kvittering(j: side["kvittering"])
            innhold(inn)
                .animation(rolig ? nil : .easeOut(duration: 0.22), value: inn["slag"].t + inn["id"].t)
            if side["ferdige"].finnes { Ferdige(f: side["ferdige"], aar: aar) }
        }
    }

    /// Neste spørsmål kommer fra høyre, og det som angres, kommer tilbake fra venstre.
    private var glid: AnyTransition {
        .asymmetric(insertion: .offset(x: core.tilbake ? -36 : 36).combined(with: .opacity), removal: .identity)
    }

    private func innhold(_ inn: J) -> some View {
        VStack(alignment: .leading, spacing: 0) {
            switch inn["slag"].t {
            case "laast":
                Varsel(tekst: inn["tekst"].t, klasse: "success", tittel: inn["tittel"].s)
            case "bank", "megler":
                // Fila fra banken, eller fila fra megleren når året ikke kan føres uten den.
                Kort {
                    Text(inn["tittel"].t).font(look.h3).foregroundStyle(look.blekk)
                    Tekst(inn["tekst"].t)
                    Label { Tekst(inn["lokalt"].t, dempet: true, liten: true) } icon: { Image(systemName: "lock.fill").foregroundStyle(look.dempet) }
                    Knapp(navn: inn["knapp"].t, framhevet: true, ikon: "doc.badge.plus") {
                        if let url = Panel.fil(inn["dialog"].t, typer: [.commaSeparatedText, .plainText, .text]) {
                            core.send(inn["slag"].t == "megler" ? "veiviser_megler" : "veiviser_bank", ["aar": aar, "path": url.path])
                        }
                    }
                    if inn["ta_tilbake"].finnes { AngreKnapp(a: inn["ta_tilbake"], aar: aar) }
                }
            case "kan_ikke_starte":
                Varsel(tekst: inn["feil"].t, klasse: "error", tittel: inn["tittel"].s)
            case "utenfor":
                Boks(farge: look.advarsel) {
                    Text(inn["tittel"].t).font(look.h3).foregroundStyle(look.blekk)
                    Tekst(inn["grunn"].t)
                    // Veien videre er regnskapsføreren, med det Ekorn har kommet fram til.
                    Knapp(navn: inn["gjennomgang"]["knapp"].t, hjelp: inn["gjennomgang"]["hjelp"].s, framhevet: true, ikon: "doc.text.magnifyingglass") {
                        core.send("vis", ["skjerm": "gjennomgang", "aar": aar])
                    }
                    if inn["ta_tilbake"].finnes { AngreKnapp(a: inn["ta_tilbake"], aar: aar) }
                }
            case "spoersmaal":
                Spoersmaal(q: inn, aar: aar).id(inn["id"].t + (inn["feil"].s ?? "")).transition(glid)
            case "ferdig":
                Ferdig(f: inn, aar: aar)
            default:
                EmptyView()
            }
        }
    }
}

/// Knappen som tar tilbake et svar: `{svar, knapp, hjelp}`.
struct AngreKnapp: View {
    @EnvironmentObject var core: Core
    let a: J
    let aar: Int
    var tast: String?
    var body: some View {
        Knapp(navn: a["knapp"].t, hjelp: a["hjelp"].s, tast: tast, ikon: "arrow.uturn.backward") {
            var args: [String: Any] = ["aar": aar]
            if let s = a["svar"].s { args["svar"] = s }
            core.send("veiviser_angre", args)
        }
    }
}

struct Spoersmaal: View {
    @EnvironmentObject var core: Core
    @Environment(\.look) var look
    let q: J
    let aar: Int
    @State private var valgt: String?
    @State private var felt: [String: String] = [:]
    @State private var feil: String?
    @State private var over: String?
    @FocusState private var fokus: String?
    @Environment(\.accessibilityReduceMotion) var rolig

    var body: some View {
        Kort {
            Text(q["tittel"].t).font(look.h2).foregroundStyle(look.blekk).fixedSize(horizontal: false, vertical: true)
            Tekst(q["tekst"].t)
            ForEach(q["hjelp"].liste) { Tekst($0.j.t, dempet: true, liten: true) }
            if let lov = q["lov"].ikkeTom {
                Label { Tekst(lov, dempet: true, liten: true) } icon: { Image(systemName: "book.closed").foregroundStyle(look.dempet) }
            }
            if let f = q["feil"].ikkeTom { Varsel(tekst: f, klasse: "error") }
            VStack(spacing: look.px(8)) {
                ForEach(q["valg"].liste) { valg($0.j) }
            }
            HStack(spacing: 10) {
                Knapp(navn: q["svar"].t, hjelp: q["svar_hjelp"].s, framhevet: true, aktiv: valgt != nil, tast: core.tast("svar")) { svar() }
                if q["angre"].finnes { AngreKnapp(a: q["angre"], aar: aar, tast: core.tast("angre")) }
                Spacer()
            }
            if let l = q["lagres"].ikkeTom { Tekst(l, dempet: true, liten: true) }
        }
        .onReceive(NotificationCenter.default.publisher(for: .ekornSvar)) { _ in svar() }
    }

    @ViewBuilder
    private func valg(_ v: J) -> some View {
        let id = v["id"].t
        let sperret = v["sperret"].ikkeTom
        let paa = valgt == id
        VStack(alignment: .leading, spacing: look.px(8)) {
            Button {
                velg(v)
            } label: {
                HStack(alignment: .firstTextBaseline, spacing: 10) {
                    Image(systemName: paa ? "largecircle.fill.circle" : "circle")
                        .foregroundStyle(paa ? look.aksent : look.dempet)
                    VStack(alignment: .leading, spacing: 3) {
                        Text(v["tekst"].t).font(look.f(look.tekst, paa ? .semibold : .regular)).foregroundStyle(look.blekk)
                            .fixedSize(horizontal: false, vertical: true)
                        if let f = v["forklaring"].ikkeTom { Tekst(f, dempet: true, liten: true) }
                        if let s = sperret { Tekst(s, liten: true, farge: look.dempet) }
                    }
                    Spacer(minLength: 0)
                }
                .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .disabled(sperret != nil)
            .opacity(sperret != nil ? 0.55 : 1)
            if let u = v["utenfor"].ikkeTom {
                Label { Tekst(u, liten: true, farge: look.advarsel) } icon: { Image(systemName: "exclamationmark.triangle.fill").foregroundStyle(look.advarsel) }
                    .padding(.leading, 26)
            }
            if paa && !v["felt"].a.isEmpty {
                VStack(alignment: .leading, spacing: look.px(10)) {
                    ForEach(v["felt"].liste) { f in feltet(f.j, i: v) }
                }
                .padding(.leading, 26)
                .padding(.top, 4)
                .id("felt-" + id)
                .transition(.opacity)
            }
            // Grunnen til at svaret ikke kunne brukes, der det skal rettes.
            if paa, let feil { Varsel(tekst: feil, klasse: "error").padding(.leading, 26).id("feil-" + id) }
        }
        .padding(look.px(12))
        .background(look.aksent.opacity(paa ? 0.07 : (over == id && sperret == nil ? 0.04 : 0)), in: RoundedRectangle(cornerRadius: 9, style: .continuous))
        .overlay(RoundedRectangle(cornerRadius: 9, style: .continuous).strokeBorder(paa ? look.aksent.opacity(0.55) : look.strek))
        // Hele kortet velger, ikke bare teksten.
        .contentShape(Rectangle())
        .onTapGesture { velg(v) }
        .onHover { over = $0 ? id : (over == id ? nil : over) }
    }

    /// Velger svaret. Har det felt, folder de seg ut, siden ruller til dem, og markøren står i
    /// det første.
    private func velg(_ v: J) {
        let id = v["id"].t
        guard v["sperret"].ikkeTom == nil, valgt != id else { return }
        withAnimation(rolig ? nil : .easeOut(duration: 0.18)) {
            valgt = id
            feil = nil
        }
        let alle = v["felt"].a
        guard !alle.isEmpty else { return }
        DispatchQueue.main.async {
            withAnimation(rolig ? nil : .easeOut(duration: 0.25)) { core.rull?("felt-" + id) }
            fokus = tekstfelt(v).first
        }
    }

    @ViewBuilder
    private func feltet(_ f: J, i v: J) -> some View {
        let id = f["id"].t
        let binding = Binding(get: { felt[id] ?? "" }, set: { felt[id] = $0 })
        if f["slag"].t == "valg" {
            VStack(alignment: .leading, spacing: 4) {
                Text(f["ledetekst"].t).font(look.liten).foregroundStyle(look.dempet)
                Picker("", selection: binding) {
                    Text("–").tag("")
                    ForEach(f["alternativer"].liste) { a in Text(a.j["tekst"].t).tag(a.j["id"].t) }
                }
                .labelsHidden()
                .frame(maxWidth: 360, alignment: .leading)
            }
        } else {
            Felt(ledetekst: f["ledetekst"].t, verdi: binding, merket: feil != nil && tekstfelt(v).count == 1, fokus: $fokus, fokusId: id)
                .frame(maxWidth: f["slag"].t == "tekst" ? .infinity : 260, alignment: .leading)
                .onSubmit { svar() }
        }
    }

    /// Feltene svaret skrives i, uten nedtrekkslistene.
    private func tekstfelt(_ v: J) -> [String] {
        v["felt"].a.filter { $0["slag"].t != "valg" }.map { $0["id"].t }
    }

    private func svar() {
        guard let valgt else { return }
        let id = valgt
        let v = q["valg"].a.first { $0["id"].t == id }
        var ut: [String: String] = [:]
        for f in v?["felt"].a ?? [] {
            let fid = f["id"].t
            if let verdi = felt[fid], !verdi.isEmpty { ut[fid] = verdi }
        }
        core.send("veiviser_svar", ["aar": aar, "svar": q["id"].t, "valg": id, "felt": ut], stille: true) { r in
            // Et svar som ikke kan brukes lagres ikke: skjemaet står som det var, med grunnen.
            guard !r["ok"].b else { return }
            feil = r["error"].s
            DispatchQueue.main.async {
                withAnimation(rolig ? nil : .easeOut(duration: 0.25)) { core.rull?("feil-" + id) }
                fokus = v.map(tekstfelt)?.first
            }
        }
    }
}

struct Ferdig: View {
    @EnvironmentObject var core: Core
    @Environment(\.look) var look
    let f: J
    let aar: Int

    var body: some View {
        Kort {
            Label {
                Text(f["tittel"].t).font(look.h2).foregroundStyle(look.blekk)
            } icon: {
                Image(systemName: f["skrevet"].b ? "checkmark.seal.fill" : "list.bullet.clipboard").foregroundStyle(f["skrevet"].b ? look.suksess : look.aksent)
            }
            Tekst(f["tekst"].t)
            Grid(alignment: .leading, horizontalSpacing: 24, verticalSpacing: look.px(6)) {
                ForEach(f["noekkeltall"].liste) { n in
                    GridRow {
                        Text(n.j["navn"].t).font(look.brod).foregroundStyle(look.blekk)
                        Text(n.j["belop"].t).font(look.brod.monospacedDigit()).foregroundStyle(look.blekk)
                            .gridColumnAlignment(.trailing)
                    }
                    if n.id < f["noekkeltall"].a.count - 1 { Divider().gridCellUnsizedAxes(.horizontal) }
                }
            }
            .padding(.vertical, 4)
            if f["merk"].finnes { liste(f["merk"], klasse: "warning") }
            if f["merknader"].finnes { liste(f["merknader"], klasse: "accent") }
            if f["skriv"].finnes {
                let s = f["skriv"]
                Knapp(navn: s["knapp"].t, hjelp: s["hjelp"].s, framhevet: !s["erstatt"].b, roed: s["erstatt"].b, ikon: "square.and.pencil") {
                    core.send("veiviser_skriv", ["aar": aar, "erstatt": s["erstatt"].b])
                }
                if let a = s["advarsel"].ikkeTom { Tekst(a, liten: true, farge: look.feil) }
            }
            if f["gjenstaar"].finnes { liste(f["gjenstaar"], klasse: "dim") }
            HStack(spacing: 10) {
                if f["til_bilag"].finnes {
                    Knapp(navn: f["til_bilag"]["knapp"].t, hjelp: f["til_bilag"]["hjelp"].s, framhevet: true, ikon: "paperclip") {
                        core.send("vis", ["skjerm": "bilag", "aar": aar])
                    }
                }
                if f["angre"].finnes { AngreKnapp(a: f["angre"], aar: aar, tast: core.tast("angre")) }
            }
        }
    }

    private func liste(_ p: J, klasse: String) -> some View {
        Boks(farge: look.farge(klasse)) {
            Text(p["tittel"].t).font(look.f(look.tekst, .semibold)).foregroundStyle(look.blekk)
            ForEach(p["linjer"].liste) { Tekst($0.j.t, liten: true) }
        }
    }
}

/// «Det som er gjort så langt»: hvert steg, hva det ble, og hvorfor.
struct Ferdige: View {
    @Environment(\.look) var look
    let f: J
    let aar: Int
    @State private var aapen: Bool?

    var body: some View {
        DisclosureGroup(isExpanded: Binding(get: { aapen ?? f["aapen"].b }, set: { aapen = $0 })) {
            VStack(alignment: .leading, spacing: 0) {
                ForEach(f["steg"].liste) { s in
                    VStack(alignment: .leading, spacing: 3) {
                        Text(s.j["tittel"].t).font(look.f(look.tekst * 0.92, .semibold)).foregroundStyle(look.blekk)
                        Tekst(s.j["utfall"].t, liten: true)
                        if let g = s.j["grunn"].ikkeTom { Tekst(g, dempet: true, liten: true) }
                        if let fl = s.j["flagg"].ikkeTom {
                            Label { Tekst(fl, liten: true, farge: look.advarsel) } icon: { Image(systemName: "flag.fill").foregroundStyle(look.advarsel) }
                        }
                        if s.j["ta_tilbake"].finnes { AngreKnapp(a: s.j["ta_tilbake"], aar: aar).padding(.top, 2) }
                    }
                    .padding(.vertical, look.px(10))
                    Divider()
                }
            }
            .padding(.top, 6)
        } label: {
            Text(f["tittel"].t).font(look.f(look.tekst, .semibold)).foregroundStyle(look.blekk)
        }
        .padding(look.px(16))
        .background(look.hevet, in: RoundedRectangle(cornerRadius: 12, style: .continuous))
        .overlay(RoundedRectangle(cornerRadius: 12, style: .continuous).strokeBorder(look.strek))
    }
}
