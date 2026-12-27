// Dialogene fra kjernen, vist som ark over vinduet. En dialog endrer ingenting: svaret
// sendes som kommandoen i `cmd`, med det eieren skrev i feltet `svarfelt`.
import SwiftUI

struct ArkVisning: View {
    let ark: Ark
    var body: some View {
        switch ark.slag {
        case .info: Info(j: ark.j)
        case .funn: Funn(j: ark.j)
        case .kommandoer: Kommandoer()
        case .dialog:
            switch ark.j["hva"].t {
            case "send": SendDialog(d: ark.j)
            case "skjema": Skjema(d: ark.j)
            case "merknader": Merknader(d: ark.j)
            case "brev": Brev(d: ark.j)
            case "bytt_selskap": ByttSelskap(d: ark.j)
            case "kalender": Info(j: ark.j)
            // Låsen, produksjon, nøklene, nye steder for kopiene og assistentens svar: eieren
            // skriver det `skrives` sier, som før en sending.
            default:
                if ark.j["skrives"].finnes { SendDialog(d: ark.j) } else { Spoer(d: ark.j) }
            }
        }
    }
}

/// Rammen rundt en dialog: tittelen, innholdet og knappene nederst.
struct Dialogramme<Innhold: View, Knapper: View>: View {
    @Environment(\.look) var look
    let tittel: String
    var bredde: CGFloat = 480
    @ViewBuilder let innhold: () -> Innhold
    @ViewBuilder let knapper: () -> Knapper

    var body: some View {
        VStack(alignment: .leading, spacing: 16) {
            Text(tittel).font(look.h3).foregroundStyle(look.blekk).fixedSize(horizontal: false, vertical: true)
            innhold()
            HStack(spacing: 10) { Spacer(); knapper() }
        }
        .padding(24)
        .frame(width: bredde)
        .background(look.grunn)
    }
}

/// Protokollen og tallgrunnlaget: en tekst, kanskje et felt, og ja eller avbryt.
struct Spoer: View {
    @EnvironmentObject var core: Core
    @Environment(\.look) var look
    @Environment(\.dismiss) var dismiss
    let d: J
    @State private var verdi = ""
    @FocusState private var fokus: String?

    var body: some View {
        Dialogramme(tittel: d["tittel"].t) {
            Tekst(d["tekst"].t)
            if let f = d["felt"].ikkeTom {
                Felt(ledetekst: f, verdi: $verdi, fokus: $fokus, fokusId: "svar").onSubmit { if !tomt { svar() } }
            }
        } knapper: {
            Button(d["avbryt"].t) { dismiss() }
                .keyboardShortcut(.cancelAction)
            Button(d["knapp"].t) { svar() }
                .keyboardShortcut(.defaultAction)
                .tint(look.aksent)
                .buttonStyle(.borderedProminent)
                .disabled(tomt)
        }
        .onAppear { fokus = "svar" }
    }

    private var tomt: Bool { d["felt"].finnes && verdi.trimmingCharacters(in: .whitespaces).isEmpty }

    private func svar() {
        var args: [String: Any] = [:]
        if let a = d["aar"].i { args["aar"] = a }
        if let felt = d["svarfelt"].ikkeTom { args[felt] = verdi }
        dismiss()
        core.send(d["cmd"].t, args)
    }
}

/// Bekreftelsen før noe sendes til myndighetene, og før det andre eieren må skrive selv
/// (`skrives`): låsen, produksjon, nøklene, nye steder for kopiene og assistentens svar.
/// Knappen er av til feltet har nøyaktig det `skrives` sier. Appen sender det eieren skrev
/// med kommandoen i `cmd` og argumentene i `args`, og fyller aldri inn noe selv.
struct SendDialog: View {
    @EnvironmentObject var core: Core
    @Environment(\.look) var look
    @Environment(\.dismiss) var dismiss
    let d: J
    @State private var skrevet = ""
    @FocusState private var fokus: String?

    var body: some View {
        let ekte = d["ekte"].b
        let rent = { (t: String) in t.replacingOccurrences(of: " ", with: "").lowercased() }
        let rett = rent(skrevet) == rent(d["skrives"].t) && !skrevet.isEmpty
        Dialogramme(tittel: d["tittel"].t, bredde: 520) {
            if ekte {
                Label { Tekst(d["tekst"].t) } icon: { Image(systemName: "exclamationmark.triangle.fill").foregroundStyle(look.feil) }
            } else {
                Tekst(d["tekst"].t)
            }
            Felt(ledetekst: d["felt"].t, verdi: $skrevet, fokus: $fokus, fokusId: "svar").onSubmit { if rett { send() } }
        } knapper: {
            Button(d["avbryt"].t) { dismiss() }.keyboardShortcut(.cancelAction)
            Button(d["knapp"].t) { send() }
                .buttonStyle(.borderedProminent)
                .tint(ekte ? look.feil : look.aksent)
                .disabled(!rett)
        }
        .onAppear { fokus = "svar" }
    }

    private func send() {
        dismiss()
        var args = d["args"].any as? [String: Any] ?? [:]
        args[d["svarfelt"].ikkeTom ?? "bekreftelse"] = skrevet
        core.send(d["cmd"].t, args)
    }
}

struct Merknader: View {
    @EnvironmentObject var core: Core
    @Environment(\.look) var look
    @Environment(\.dismiss) var dismiss
    let d: J

    var body: some View {
        Dialogramme(tittel: d["tittel"].t, bredde: 560) {
            ScrollView {
                VStack(alignment: .leading, spacing: 14) {
                    ForEach(d["merknader"].liste) { m in
                        VStack(alignment: .leading, spacing: 6) {
                            Text("\(m.j["nr"].t). \(m.j["overskrift"].t)").font(look.f(look.tekst, .semibold)).foregroundStyle(look.blekk)
                            Tekst(m.j["tekst"].t)
                            if m.j["ta_tilbake"].finnes {
                                let t = m.j["ta_tilbake"]
                                Knapp(navn: t["knapp"].t, hjelp: t["hjelp"].s, ikon: "arrow.uturn.backward") {
                                    dismiss()
                                    core.send("merknad_ta_tilbake", ["aar": d["aar"].i ?? 0, "svar": t["svar"].t])
                                }
                            }
                        }
                        Divider()
                    }
                }
            }
            .frame(maxHeight: 420)
        } knapper: {
            Button(d["lukk"].t) { dismiss() }.keyboardShortcut(.defaultAction)
        }
    }
}

struct Brev: View {
    @EnvironmentObject var core: Core
    @Environment(\.dismiss) var dismiss
    let d: J

    var body: some View {
        Dialogramme(tittel: d["tittel"].t) {
            Tekst(d["tekst"].t)
        } knapper: {
            Button(d["avbryt"].t) { dismiss() }.keyboardShortcut(.cancelAction)
            ForEach(d["valg"].liste) { v in
                Button(v.j["knapp"].t) {
                    dismiss()
                    core.send("brev", ["hva": v.j["hva"].t]) { r in
                        if r["ok"].b { DispatchQueue.main.asyncAfter(deadline: .now() + 0.3) { core.ark = Ark(slag: .info, j: r["result"]) } }
                    }
                }
            }
        }
    }
}

struct ByttSelskap: View {
    @EnvironmentObject var core: Core
    @Environment(\.look) var look
    @Environment(\.dismiss) var dismiss
    let d: J

    var body: some View {
        Dialogramme(tittel: d["tittel"].t) {
            Tekst(d["tekst"].t, dempet: true)
            VStack(spacing: 6) {
                ForEach(d["mapper"].liste) { m in
                    Button {
                        dismiss()
                        core.send("open", ["path": m.j["path"].t])
                    } label: {
                        HStack(spacing: 10) {
                            Image(systemName: "building.2").foregroundStyle(look.aksent)
                            VStack(alignment: .leading, spacing: 1) {
                                Text(m.j["navn"].t).font(look.f(look.tekst, .medium)).foregroundStyle(look.blekk)
                                Text(m.j["path"].t).font(look.liten).foregroundStyle(look.dempet).lineLimit(1).truncationMode(.middle)
                            }
                            Spacer()
                        }
                        .padding(10)
                        .background(look.hevet, in: RoundedRectangle(cornerRadius: 8))
                        .overlay(RoundedRectangle(cornerRadius: 8).strokeBorder(look.strek))
                        .contentShape(Rectangle())
                    }
                    .buttonStyle(.plain)
                }
            }
        } knapper: {
            Button(d["avbryt"].t) { dismiss() }.keyboardShortcut(.cancelAction)
            Button(d["velg"].t) {
                dismiss()
                if let url = Panel.mappe(d["velg_dialog"].t) { core.send("open", ["path": url.path]) }
            }
            .keyboardShortcut(.defaultAction)
        }
    }
}

/// Et svar å lese: kalenderfila, brevet, eller et år hentet tilbake fra en kopi.
struct Info: View {
    @EnvironmentObject var core: Core
    @Environment(\.look) var look
    @Environment(\.dismiss) var dismiss
    let j: J
    @State private var aapnetIkke = false
    @State private var kopiert = false

    var body: some View {
        Dialogramme(tittel: j["tittel"].t, bredde: 560) {
            ScrollView {
                Tekst(j["tekst"].t).padding(.trailing, 6)
            }
            .frame(maxHeight: 440)
            .fixedSize(horizontal: false, vertical: true)
            if aapnetIkke, let a = j["aapnet_ikke"].ikkeTom { Tekst(a, liten: true, farge: look.feil) }
            if kopiert { Text(core.tx("felles.kopiert")).font(look.liten).foregroundStyle(look.suksess) }
        } knapper: {
            if j["fil"].isNull {
                Button(core.tx("felles.kopier")) { core.kopier(j["tekst"].t); kopiert = true }
            }
            if let a = j["aapne"].ikkeTom, let fil = j["fil"].s {
                Button(a) { aapnetIkke = !core.aapne(fil) }
            }
            Button(j["lukk"].ikkeTom ?? "OK") { dismiss() }.keyboardShortcut(.defaultAction)
        }
    }
}

/// Kommandopaletten: alt som kan gjøres der eieren står.
struct Kommandoer: View {
    @EnvironmentObject var core: Core
    @Environment(\.look) var look
    @Environment(\.dismiss) var dismiss
    @State private var sok = ""

    var treff: [J] {
        core.state["kommandoer"].a.filter { k in
            (k["aar"].finnes || core.kan(k["id"].t)) && (sok.isEmpty || k["navn"].t.localizedCaseInsensitiveContains(sok))
        }
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            HStack(spacing: 8) {
                Image(systemName: "magnifyingglass").foregroundStyle(look.dempet)
                TextField(core.tx("kommandoer.sok"), text: $sok)
                    .textFieldStyle(.plain)
                    .font(look.f(look.tekst * 1.1))
                    .onSubmit { if let k = treff.first { gjoer(k) } }
            }
            .padding(14)
            Divider()
            ScrollView {
                VStack(spacing: 0) {
                    ForEach(Array(treff.enumerated()), id: \.offset) { i, k in
                        Button { gjoer(k) } label: {
                            HStack {
                                Text(k["navn"].t).font(look.brod).foregroundStyle(look.blekk)
                                Spacer()
                                if let t = k["tast"].ikkeTom { Text(Taster.vist(t)).font(look.liten).foregroundStyle(look.dempet) }
                            }
                            .padding(.horizontal, 14).padding(.vertical, 8)
                            .background(i == 0 && !sok.isEmpty ? look.aksent.opacity(0.12) : .clear)
                            .contentShape(Rectangle())
                        }
                        .buttonStyle(.plain)
                    }
                }
                .padding(.vertical, 6)
            }
            .frame(height: 360)
            HStack { Spacer(); Button(core.tx("felles.avbryt")) { dismiss() }.keyboardShortcut(.cancelAction) }.padding(10)
        }
        .frame(width: 520)
        .background(look.grunn)
    }

    private func gjoer(_ k: J) {
        dismiss()
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.2) {
            if let aar = k["aar"].i { core.knapp(k["id"].t, aar) } else { core.gjoer(k["id"].t) }
        }
    }
}
