// Sidefeltet: fristene, de låste årene og mappa.
import SwiftUI

struct Sidefelt: View {
    @EnvironmentObject var core: Core
    @Environment(\.look) var look
    @State private var forfalteAapne = false

    var body: some View {
        let s = core.state["sidefelt"]
        List {
            if s["forfalte"].finnes {
                let f = s["forfalte"]
                Section {
                    DisclosureGroup(isExpanded: $forfalteAapne) {
                        ForEach(f["frister"].liste) { Frist(f: $0.j, forfalt: true) }
                        Text(f["hva_naa"].t).font(look.liten).foregroundStyle(look.dempet)
                            .lineLimit(6).fixedSize(horizontal: false, vertical: true).padding(.vertical, 4)
                    } label: {
                        Label(f["tittel"].t, systemImage: "exclamationmark.circle.fill")
                            .font(look.f(look.tekst * 0.86, .semibold)).foregroundStyle(look.feil)
                    }
                }
            }
            Section {
                ForEach(s["frister"].liste) { Frist(f: $0.j, forfalt: false) }
                Lenke(tekst: s["kalender"].t, ikon: "calendar.badge.plus", hjelp: s["kalender_hjelp"].t) { core.kalender() }
                    .padding(.top, 2)
            } header: {
                Text(s["frister_tittel"].t)
            }
            Section {
                Lenke(tekst: s["kontroller_laaste"].t, ikon: "lock.shield") { core.send("kontroller_laaste") }
                if let t = s["laasmelding"]["tekst"].ikkeTom {
                    Text(t).font(look.liten).foregroundStyle(s["laasmelding"]["feil"].b ? look.feil : look.suksess)
                        .fixedSize(horizontal: false, vertical: true)
                }
            } header: {
                Text(s["laaste_tittel"].t)
            }
        }
        .listStyle(.sidebar)
        .scrollContentBackground(.hidden)
        .background(look.grunn)
        .safeAreaInset(edge: .bottom) {
            VStack(alignment: .leading, spacing: 6) {
                Divider()
                if let m = s["mappe"].ikkeTom {
                    Text(m).font(look.f(look.tekst * 0.74)).foregroundStyle(look.dempet).lineLimit(2).truncationMode(.middle)
                }
                Lenke(tekst: s["bytt_selskap"].t, ikon: "building.2", hjelp: s["bytt_selskap_hjelp"].t) { core.gjoer("bytt_selskap") }
                if s["rett_selskap"].finnes {
                    let r = s["rett_selskap"]
                    Lenke(tekst: r["knapp"].t, ikon: "pencil", hjelp: r["hjelp"].t) {
                        // Uten en app for .yaml vises fila i Finder i stedet.
                        if !core.aapne(r["path"].t) { NSWorkspace.shared.activateFileViewerSelecting([URL(fileURLWithPath: r["path"].t)]) }
                    }
                }
            }
            .padding(.horizontal, 14).padding(.bottom, 12)
            .background(look.grunn)
        }
    }
}

/// Én frist: dagene igjen, navnet og datoen.
struct Frist: View {
    @Environment(\.look) var look
    let f: J
    let forfalt: Bool

    var body: some View {
        HStack(alignment: .firstTextBaseline, spacing: 10) {
            VStack(spacing: 0) {
                Text(f["dager"].t)
                    .font(.system(size: look.tekst * 1.12, weight: .bold, design: .rounded).monospacedDigit())
                    .foregroundStyle(forfalt ? look.feil : f["snart"].b ? look.advarsel : look.blekk)
                if let e = f["enhet"].ikkeTom { Text(e).font(look.f(look.tekst * 0.66)).foregroundStyle(look.dempet) }
            }
            .frame(width: 42)
            VStack(alignment: .leading, spacing: 2) {
                Text(f["navn"].t).font(look.f(look.tekst * 0.86, .semibold)).foregroundStyle(look.blekk)
                    .lineLimit(4).fixedSize(horizontal: false, vertical: true)
                Text(f["under"].t).font(look.f(look.tekst * 0.74)).foregroundStyle(look.dempet)
                    .lineLimit(4).fixedSize(horizontal: false, vertical: true)
            }
        }
        .padding(.vertical, 3)
        .help(f["hjelp"].t)
    }
}

/// En knapp som ser ut som en lenke i sidefeltet, i aksentfargen.
struct Lenke: View {
    @Environment(\.look) var look
    let tekst: String
    let ikon: String
    var hjelp: String?
    let handling: () -> Void
    var body: some View {
        Button(action: handling) {
            Label { Text(tekst).lineLimit(3).fixedSize(horizontal: false, vertical: true) } icon: { Image(systemName: ikon) }
                .font(look.f(look.tekst * 0.84, .medium))
                .foregroundStyle(look.aksent)
                .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .help(hjelp ?? "")
    }
}
