// Selskapet i et skjema: søket i Enhetsregisteret, feltene, aksjonærene, åpningsbalansen og
// eierpostene. Det som er feil, står ved feltet det gjelder, og linja over «Lagre» sier bare at
// ingenting er lagret. En åpningsbalanse som ikke går opp, stopper ikke lagringen.
// Fødselsnummeret (`hemmelig`) vises ikke mens det skrives, og logges aldri.
import AppKit
import SwiftUI

/// En aksjonær eller en eierpost i skjemaet, med en id som står fast når en annen fjernes.
struct Listerad: Identifiable {
    let id = UUID()
    var verdier: [String: String] = [:]
    /// Et fødselsnummer står i fila fra før: feltet kan stå tomt.
    var fnrLagret = false
}

struct Skjema: View {
    @EnvironmentObject var core: Core
    @Environment(\.look) var look
    @Environment(\.dismiss) var dismiss
    let d: J
    @State private var felt: [String: String] = [:]
    @State private var aksjonaerer: [Listerad] = []
    @State private var poster: [Listerad] = []
    /// Meldingene ved hvert felt, etter id (`aksjonaer.<nr>.<felt>`, `eierpost.<felt>`, …).
    @State private var feil: [String: [String]] = [:]
    /// Meldingene under listene: `aksjonaerer` (ingen aksjonærer) og `eierposter`.
    @State private var gruppefeil: [String: [String]] = [:]
    /// Feilene vises først når eieren har trykket «Lagre», og følger så det som skrives.
    @State private var visFeil = false
    @State private var melding: String?
    @State private var balanse: J = .null
    @State private var sok = ""
    @State private var sokStatus: String?
    @State private var sokFeil = false
    @State private var treff: [J] = []
    @State private var linje: J = .null
    @State private var regnskap: String?
    @State private var regnskapKlasse: String?
    @State private var sjekk: DispatchWorkItem?
    @State private var startet = false
    /// Det som sto i skjemaet da det ble åpnet: er noe endret, spør vi før det kastes.
    @State private var foer: [[String: String]] = []
    @State private var spoerForkast = false
    /// Feltet skjemaet skal rulle til, og markøren skal stå i.
    @State private var tilFelt: String?
    @FocusState private var fokus: String?

    var body: some View {
        VStack(spacing: 0) {
            Text(d["tittel"].t).font(look.h2).foregroundStyle(look.blekk)
                .frame(maxWidth: .infinity, alignment: .leading).padding(.horizontal, 24).padding(.vertical, 16)
            Divider()
            ScrollViewReader { rull in
                ScrollView {
                    VStack(alignment: .leading, spacing: 22) {
                        Color.clear.frame(height: 0).id("topp")
                        finn
                        ForEach(d["grupper"].liste) { g in gruppe(g.j).id(g.j["id"].t) }
                        eierposter.id("eierposter")
                        Color.clear.frame(height: 0).id("bunn")
                    }
                    .padding(24)
                }
                .onChange(of: tilFelt) { _, id in
                    guard let id else { return }
                    withAnimation { rull.scrollTo(id, anchor: .center) }
                    fokus = id
                    tilFelt = nil
                }
                .onAppear {
                    // For skjermbildene i CI: EKORN_RULL=<gruppe> eller bunn viser den delen av skjemaet.
                    guard let mot = ProcessInfo.processInfo.environment["EKORN_RULL"], !mot.isEmpty else { return }
                    DispatchQueue.main.asyncAfter(deadline: .now() + 1.5) { rull.scrollTo(mot, anchor: mot == "bunn" ? .bottom : .top) }
                }
            }
            Divider()
            // Det som stopper lagringen, står over «Lagre»: der eieren ser når knappen trykkes.
            if let m = melding { Varsel(tekst: m, klasse: "error").padding(.horizontal, 24).padding(.top, 12) }
            HStack(spacing: 10) {
                Button(d["bare_malen"].t) {
                    dismiss()
                    core.send("lag_selskap")
                }
                .buttonStyle(.link)
                Spacer()
                Button(d["avbryt"].t) { if verdiene == foer { dismiss() } else { spoerForkast = true } }.keyboardShortcut(.cancelAction)
                Button(d["lagre"].t) { lagre() }.keyboardShortcut(.defaultAction).buttonStyle(.borderedProminent)
            }
            .padding(.horizontal, 24).padding(.vertical, 14)
        }
        .frame(width: 680, height: min(760, (NSScreen.main?.visibleFrame.height ?? 800) - 60))
        .background(look.grunn)
        .onAppear(perform: start)
        .alert(d["forkast_tittel"].t, isPresented: $spoerForkast) {
            Button(d["fortsett"].t, role: .cancel) {}
            Button(d["forkast"].t, role: .destructive) { dismiss() }
        }
    }

    // MARK: - Delene

    private var finn: some View {
        Kort {
            Text(d["finn_tittel"].t).font(look.h3).foregroundStyle(look.blekk)
            Tekst(d["finn_beskrivelse"].t, dempet: true, liten: true)
            HStack {
                TextField(d["sokefelt"].t, text: $sok).textFieldStyle(.roundedBorder).controlSize(.large).onSubmit { soek() }
                Button(d["sok"].t) { soek() }.controlSize(.large).disabled(sok.trimmingCharacters(in: .whitespaces).isEmpty || core.jobbGaar)
            }
            if let s = sokStatus { Tekst(s, liten: true, farge: sokFeil ? look.feil : look.dempet) }
            ForEach(Array(treff.enumerated()), id: \.offset) { _, t in
                HStack(alignment: .firstTextBaseline) {
                    VStack(alignment: .leading, spacing: 1) {
                        Text(t["navn"].t).font(look.f(look.tekst * 0.95, .semibold)).foregroundStyle(look.blekk)
                        Text([t["org_nummer"].t, t["under"].t].filter { !$0.isEmpty }.joined(separator: " · ")).font(look.liten).foregroundStyle(look.dempet)
                    }
                    Spacer()
                    Button(d["velg"].t) { hent(t) }.disabled(core.jobbGaar)
                }
                .padding(.vertical, 4)
            }
            if let l = linje["linje"].ikkeTom { Tekst(l, liten: true, farge: linje["merk"].b ? look.advarsel : look.suksess) }
        }
    }

    private func gruppe(_ g: J) -> some View {
        VStack(alignment: .leading, spacing: 10) {
            Text(g["tittel"].t).font(look.h3).foregroundStyle(look.blekk)
            if let b = g["beskrivelse"].ikkeTom { Tekst(b, dempet: true, liten: true) }
            if g["id"].t == "balanse" { henting }
            ForEach(g["felt"].liste) { f in
                let id = f.j["id"].t
                Felt(ledetekst: f.j["ledetekst"].t,
                     verdi: Binding(get: { felt[id] ?? "" }, set: { felt[id] = $0; endret() }),
                     hemmelig: f.j["slag"].t == "hemmelig",
                     feil: tekst(feil[id]), fokus: $fokus, fokusId: id).id(id)
            }
            switch g["id"].t {
            case "aksjonaerer": aksjonaerliste
            case "balanse": balansesum
            default: EmptyView()
            }
        }
    }

    private var aksjonaerliste: some View {
        VStack(alignment: .leading, spacing: 10) {
            ForEach(Array(aksjonaerer.enumerated()), id: \.element.id) { i, a in
                Kort {
                    radhode(d["aksjonaer_titler"][i].t) { fjern(a.id, fra: $aksjonaerer) }
                    ForEach(d["aksjonaerfelt"].liste) { f in
                        let id = f.j["id"].t
                        Felt(ledetekst: id == "fodselsnummer" && a.fnrLagret ? d["fnr_lagret_ledetekst"].t : f.j["ledetekst"].t,
                             verdi: verdi(a.id, id, i: $aksjonaerer),
                             hemmelig: f.j["slag"].t == "hemmelig",
                             feil: tekst(feil["aksjonaer.\(i).\(id)"]), fokus: $fokus, fokusId: "aksjonaer.\(i).\(id)").id("aksjonaer.\(i).\(id)")
                    }
                }
            }
            if let m = tekst(gruppefeil["aksjonaerer"]) { Tekst(m, liten: true, farge: look.feil) }
            Button { aksjonaerer.append(Listerad()); endret() } label: { Label(d["ny_aksjonaer"].t, systemImage: "plus") }
                .disabled(aksjonaerer.count >= d["aksjonaer_titler"].a.count)
        }
    }

    /// Summen, rett under tallene.
    @ViewBuilder
    private var balansesum: some View {
        let b = balanse.finnes ? balanse : d["balanse"]
        if let t = b["tekst"].ikkeTom {
            let opp = b["gaar_opp"].b
            Label { Tekst(t, liten: true, farge: opp ? look.dempet : look.advarsel) } icon: {
                Image(systemName: opp ? "checkmark.circle.fill" : "exclamationmark.triangle.fill").foregroundStyle(opp ? look.suksess : look.advarsel)
            }
        }
    }

    /// Balansen hentes med én knapp når den er levert før: den står over feltene, ikke etter dem.
    private var henting: some View {
        VStack(alignment: .leading, spacing: 8) {
            Button { hentRegnskap() } label: { Label(d["hent_regnskap"].t, systemImage: "arrow.down.doc") }
                .disabled(core.jobbGaar || (felt["org_nummer"] ?? "").trimmingCharacters(in: .whitespaces).isEmpty)
            Tekst(d["hent_regnskap_hjelp"].t, dempet: true, liten: true)
            if let r = regnskap { Tekst(r, liten: true, farge: regnskapKlasse.map { look.farge($0) } ?? look.blekk) }
        }
    }

    private var eierposter: some View {
        VStack(alignment: .leading, spacing: 10) {
            Text(d["poster_tittel"].t).font(look.h3).foregroundStyle(look.blekk)
            if let b = d["poster_beskrivelse"].ikkeTom { Tekst(b, dempet: true, liten: true) }
            ForEach(Array(poster.enumerated()), id: \.element.id) { i, p in
                Kort {
                    radhode(d["post_titler"][i].t) { fjern(p.id, fra: $poster) }
                    ForEach(d["postfelt"].liste) { f in
                        let id = f.j["id"].t
                        // Eierpostene har ikke nummer i feilene: feltet merkes i hver post, og meldingen står under listen.
                        Felt(ledetekst: f.j["ledetekst"].t, verdi: verdi(p.id, id, i: $poster), merket: feil["eierpost.\(id)"] != nil, fokus: $fokus, fokusId: "eierpost.\(i).\(id)").id("eierpost.\(i).\(id)")
                    }
                }
            }
            if let m = tekst(gruppefeil["eierposter"]) { Tekst(m, liten: true, farge: look.feil) }
            Button { poster.append(Listerad()); endret() } label: { Label(d["ny_post"].t, systemImage: "plus") }
                .disabled(poster.count >= d["post_titler"].a.count)
        }
    }

    private func radhode(_ tittel: String, fjern: @escaping () -> Void) -> some View {
        HStack {
            Text(tittel).font(look.f(look.tekst, .semibold)).foregroundStyle(look.blekk)
            Spacer()
            Button(d["fjern"].t, action: fjern).buttonStyle(.link)
        }
    }

    // MARK: - Verdiene

    private func tekst(_ m: [String]?) -> String? {
        guard let m, !m.isEmpty else { return nil }
        return m.joined(separator: "\n")
    }

    private func verdi(_ rad: UUID, _ id: String, i liste: Binding<[Listerad]>) -> Binding<String> {
        Binding(get: { liste.wrappedValue.first { $0.id == rad }?.verdier[id] ?? "" },
                set: { v in
                    guard let n = liste.wrappedValue.firstIndex(where: { $0.id == rad }) else { return }
                    liste.wrappedValue[n].verdier[id] = v
                    endret()
                })
    }

    private func fjern(_ rad: UUID, fra liste: Binding<[Listerad]>) {
        liste.wrappedValue.removeAll { $0.id == rad }
        endret()
    }

    /// Det som sendes: feltene, aksjonærene og eierpostene slik de står.
    private var skjemaet: [String: Any] {
        ["felt": felt, "aksjonaerer": aksjonaerer.map(\.verdier), "poster": poster.map(\.verdier)]
    }

    /// Alt som er skrevet, uten de tomme feltene, for å se om noe er endret.
    private var verdiene: [[String: String]] {
        ([felt] + aksjonaerer.map(\.verdier) + poster.map(\.verdier)).map { $0.filter { !$0.value.isEmpty } }
    }

    /// Det øverste feltet med en feil, i den rekkefølgen feltene står.
    private var foersteFeil: String? {
        for g in d["grupper"].a {
            if let f = g["felt"].a.first(where: { feil[$0["id"].t] != nil }) { return f["id"].t }
            guard g["id"].t == "aksjonaerer" else { continue }
            for i in aksjonaerer.indices {
                if let f = d["aksjonaerfelt"].a.first(where: { feil["aksjonaer.\(i).\($0["id"].t)"] != nil }) { return "aksjonaer.\(i).\(f["id"].t)" }
            }
        }
        guard !poster.isEmpty, let f = d["postfelt"].a.first(where: { feil["eierpost.\($0["id"].t)"] != nil }) else { return nil }
        return "eierpost.0.\(f["id"].t)"
    }

    private func strenger(_ j: J) -> [String: String] {
        guard case .obj(let o) = j else { return [:] }
        return o.mapValues(\.t)
    }

    // MARK: - Kjernen

    /// Fyller inn det som er lagret når skjemaet åpnes igjen. Et nytt skjema har én aksjonær.
    private func start() {
        guard !startet else { return }
        startet = true
        let l = d["lagret"]
        if l.finnes {
            felt = strenger(l["felt"])
            aksjonaerer = l["aksjonaerer"].liste.map { Listerad(verdier: strenger($0.j), fnrLagret: l["fnr_lagret"][$0.id].b) }
            poster = l["poster"].liste.map { Listerad(verdier: strenger($0.j)) }
        } else {
            aksjonaerer = [Listerad()]
        }
        foer = verdiene
        // Skjermbildekrokene, som i GTK-appen: søk, hent årsregnskapet eller trykk «Lagre» med en
        // gang. Bare med hjelpeprogrammet til skjermbildene, aldri i appen som deles ut.
        guard core.state["proeve"].b else { return }
        let env = ProcessInfo.processInfo.environment
        if let s = env["EKORN_SOK"], !s.isEmpty { sok = s; soek() }
        if env["EKORN_SKJEMA_REGNSKAP"] != nil { hentRegnskap() }
        if env["EKORN_SKJEMA_LAGRE"] != nil { lagre() }
    }

    /// Sjekker skjemaet litt etter siste tast: summen alltid, feilene når de vises.
    private func endret() {
        sjekk?.cancel()
        let jobb = DispatchWorkItem { sjekkNaa() }
        sjekk = jobb
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.3, execute: jobb)
    }

    private func sjekkNaa(tilFeilen: Bool = false) {
        core.send("skjema_sjekk", skjemaet, stille: true) { r in
            let res = r["result"]
            balanse = res["balanse"]
            guard visFeil else { return }
            var f: [String: [String]] = [:], g: [String: [String]] = [:]
            for x in res["feil"].a {
                let (id, t, gr) = (x["id"].t, x["tekst"].t, x["gruppe"].t)
                f[id, default: []].append(t)
                if gr == "aksjonaerer" || gr == "eierposter", !(g[gr] ?? []).contains(t) { g[gr, default: []].append(t) }
            }
            feil = f
            gruppefeil = g
            melding = res["melding"].s ?? (tilFeilen ? melding : nil)
            if tilFeilen { tilFelt = foersteFeil }
        }
    }

    private func status(_ s: String?, feil: Bool = false) {
        sokStatus = s
        sokFeil = feil
    }

    private func soek() {
        treff = []
        linje = .null
        core.jobbSvar["skjema_sok"] = { r in
            status(r["ok"].b ? r["result"]["status"].s : r["error"].s, feil: !r["ok"].b)
            treff = r["result"]["treff"].a
        }
        core.send("skjema_sok", ["tekst": sok], stille: true) { r in
            if r["ok"].b { status(r["result"]["status"].s) } else { status(r["error"].s, feil: true); core.jobbSvar["skjema_sok"] = nil }
        }
    }

    private func hent(_ t: J) {
        core.jobbSvar["skjema_hent"] = { r in
            guard r["ok"].b else { status(r["error"].s, feil: true); return }
            let res = r["result"]
            for (k, v) in strenger(res["felt"]) { felt[k] = v }
            linje = res
            status(nil)
            treff = []
            if res["balanse"].finnes { balanse = res["balanse"] }
            endret()
        }
        var args = skjemaet
        args["org_nummer"] = t["org_nummer"].t
        args["navn"] = t["navn"].t
        core.send("skjema_hent", args, stille: true) { r in
            if r["ok"].b { status(r["result"]["status"].s) } else { status(r["error"].s, feil: true); core.jobbSvar["skjema_hent"] = nil }
        }
    }

    /// Årsregnskapet: bare organisasjonsnummeret går ut av maskinen. Det som ikke kan fordeles
    /// på feltene, står som en liste under knappen, og er ikke fylt inn.
    private func hentRegnskap() {
        func vis(_ t: String?, _ klasse: String?) { regnskap = t; regnskapKlasse = klasse }
        core.jobbSvar["skjema_regnskap"] = { r in
            guard r["ok"].b else { vis(r["error"].s, "error"); return }
            let res = r["result"]
            for (k, v) in strenger(res["felt"]) { felt[k] = v }
            let sjekk = res["sjekk"].a.map { "•  " + $0.t }
            vis(([res["linje"].t] + sjekk).filter { !$0.isEmpty }.joined(separator: "\n"), sjekk.isEmpty ? nil : "warning")
            if res["balanse"].finnes { balanse = res["balanse"] }
            endret()
        }
        var args = skjemaet
        args["org_nummer"] = felt["org_nummer"] ?? ""
        core.send("skjema_regnskap", args, stille: true) { r in
            if r["ok"].b { vis(r["result"]["status"].s, nil) } else { vis(r["error"].s, "error"); core.jobbSvar["skjema_regnskap"] = nil }
        }
    }

    /// Lagrer, eller viser hva som er feil ved feltene og én linje over skjemaet.
    private func lagre() {
        core.send("skjema_lagre", skjemaet, stille: true) { r in
            if r["ok"].b { dismiss(); return }
            visFeil = true
            melding = r["error"].s
            sjekkNaa(tilFeilen: true)
        }
    }
}
