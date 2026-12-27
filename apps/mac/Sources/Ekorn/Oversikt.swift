// Oversikten: selskapet og årskortene, nyeste først.
import SwiftUI
import UniformTypeIdentifiers

struct Oversikt: View {
    @EnvironmentObject var core: Core
    @Environment(\.look) var look
    let o: J

    var body: some View {
        Side {
            Overskrift(tittel: o["tittel"].t, under: o["undertittel"].s)
            if o["laast_endret"].finnes {
                Boks(farge: look.feil) {
                    Text(o["laast_endret"]["tittel"].t).font(look.f(look.tekst, .semibold)).foregroundStyle(look.feil)
                    ForEach(o["laast_endret"]["funn"].liste) { Tekst("• " + $0.j.t) }
                }
            }
            ForEach(o["tilbud"].liste) { t in
                Boks(farge: look.aksent) {
                    Tekst(t.j["tekst"].t)
                    Knapp(navn: t.j["knapp"].t, framhevet: t.j["framhevet"].b, tast: t.j["framhevet"].b ? core.tast("neste") : nil) {
                        switch t.j["id"].t {
                        case "begynn": core.send("vis", ["skjerm": "veiviser", "aar": t.j["aar"].i ?? 0])
                        default: core.dialog("skjema")
                        }
                    }
                }
            }
            Melding(o["startmelding"])
            if !o["aar"].a.isEmpty { Del(o["aar_tittel"].t) }
            ForEach(o["aar"].liste) { Aarskort(k: $0.j) }
            if let b = o["bunntekst"].ikkeTom {
                Text(b).font(look.liten).foregroundStyle(look.dempet).fixedSize(horizontal: false, vertical: true).padding(.top, 6)
            }
        }
    }
}

struct Aarskort: View {
    @EnvironmentObject var core: Core
    @Environment(\.look) var look
    @Environment(\.accessibilityReduceMotion) var rolig
    let k: J
    var aar: Int { k["aar"].i ?? 0 }
    /// Svaret på det siste steget: på raden med knappen, eller under lista når raden er borte.
    private var svar: String {
        ([k["melding"]] + k["rader"].a.map { $0["melding"] }).compactMap { $0["tekst"].ikkeTom }.first ?? ""
    }

    var body: some View {
        Kort(framhevet: k["tast"].b) {
            HStack(alignment: .firstTextBaseline) {
                Text(k["aar"].t).font(look.h2.monospacedDigit()).foregroundStyle(look.blekk)
                Spacer()
                Merke(tekst: k["merke"]["tekst"].t, klasse: k["merke"]["klasse"].t)
            }
            VStack(alignment: .leading, spacing: look.px(4)) {
                ForEach(k["rader"].liste) { Rad(r: $0.j, aar: aar, tast: k["tast"].b) }
            }
            if k["melding"].finnes { Melding(k["melding"]).id("svar-\(aar)") }
            if k["sikring"].finnes { sikring(k["sikring"]) }
            if k["regnskapsforer"].finnes { regnskapsforer(k["regnskapsforer"]) }
        }
        // Merket er bare grønt på et låst år.
        .modifier(Laasering(laast: k["merke"]["klasse"].t == "success", noekkel: "\(aar)/laas"))
        .onAppear { visSvaret() }
        .onChange(of: svar) { visSvaret() }
    }

    /// Siden ruller til et nytt svar, så eieren ser det uansett hvor på siden de står.
    private func visSvaret() {
        guard core.ble("\(aar)/svar", svar, svar), !svar.isEmpty else { return }
        DispatchQueue.main.async { withAnimation(rolig ? nil : .easeOut(duration: 0.25)) { core.rull?("svar-\(aar)") } }
    }

    @ViewBuilder
    private func sikring(_ s: J) -> some View {
        Divider()
        Flyt {
            if !s["nokkel"].b {
                Knapp(navn: s["lag_nokkel"].t, framhevet: true, ikon: "key") { core.send("ny_nokkel", ["aar": aar]) }
            } else {
                Knapp(navn: s["velg_mappe"].t, ikon: "folder") {
                    if let url = Panel.mappe(s["dialog"].t) { core.send("sikremappe", ["path": url.path]) }
                }
                if s["mappe"].finnes {
                    Knapp(navn: s["sikre"].t, framhevet: true, ikon: "lock.doc") { core.send("sikre", ["aar": aar]) }
                }
            }
        }
        if let l = s["legges"].ikkeTom { Tekst(l, dempet: true, liten: true) }
    }

    @ViewBuilder
    private func regnskapsforer(_ r: J) -> some View {
        Divider()
        ForEach(r["linjer"].liste) { l in
            Tekst(l.j["tekst"].t, liten: true, farge: l.j["advarsel"].b ? look.advarsel : nil)
        }
        Flyt {
            Knapp(navn: r["pakke"]["knapp"].t, hjelp: r["pakke"]["hjelp"].s, ikon: "shippingbox") {
                if let url = Panel.mappe(r["pakke"]["dialog"].t) { core.send("regnskapsforer_pakke", ["aar": aar, "path": url.path]) }
            }
            if r["svar"].finnes {
                Knapp(navn: r["svar"]["knapp"].t, hjelp: r["svar"]["hjelp"].s, ikon: "tray.and.arrow.down") {
                    let typer = [UTType(filenameExtension: "yaml"), UTType(filenameExtension: "yml")].compactMap { $0 }
                    if let url = Panel.fil(r["svar"]["dialog"].t, typer: typer) { core.send("regnskapsforer_svar", ["aar": aar, "path": url.path]) }
                }
            }
        }
    }
}

/// Et steg på årskortet: tegnet, tittelen, hva som er neste, og knappene.
struct Rad: View {
    @EnvironmentObject var core: Core
    @Environment(\.look) var look
    let r: J
    let aar: Int
    let tast: Bool

    var body: some View {
        let naa = r["tegn"].t == "naa"
        HStack(alignment: .firstTextBaseline, spacing: 12) {
            Tegn(tegn: r["tegn"].t, noekkel: "\(aar)/\(r["id"].t)").frame(width: 18).help(r["tegn_hjelp"].t)
            VStack(alignment: .leading, spacing: look.px(7)) {
                Text(r["tittel"].t)
                    .font(look.f(look.tekst, naa ? .semibold : .regular))
                    .foregroundStyle(r["tegn"].t == "venter" ? look.dempet : look.blekk)
                if let u = r["under"].ikkeTom {
                    Tekst(u, dempet: r["under_dempet"].b, liten: true)
                }
                if let n = r["neste"].ikkeTom {
                    Tekst(n, liten: true, farge: look.blekk)
                }
                let knapper = r["knapper"].a
                if !knapper.isEmpty || r["merknader"].finnes {
                    Flyt {
                        if let m = r["merknader"].ikkeTom {
                            Knapp(navn: m, framhevet: true, ikon: "text.bubble") { core.knapp("merknader", aar) }
                        }
                        ForEach(r["knapper"].liste) { k in
                            let fram = k.j["framhevet"].b
                            Knapp(navn: k.j["navn"].t, hjelp: k.j["hjelp"].s, framhevet: fram, tast: fram && tast ? core.tast("neste") : nil) {
                                core.knapp(k.j["id"].t, aar)
                            }
                        }
                    }
                    .padding(.top, 2)
                }
                if r["melding"].finnes { Melding(r["melding"]).id("svar-\(aar)") }
            }
        }
        .padding(.vertical, look.px(naa ? 10 : 6))
        .padding(.horizontal, naa ? look.px(12) : 0)
        .background(naa ? look.aksent.opacity(0.08) : .clear, in: RoundedRectangle(cornerRadius: 9, style: .continuous))
        .padding(.horizontal, naa ? -look.px(12) : 0)
    }
}
