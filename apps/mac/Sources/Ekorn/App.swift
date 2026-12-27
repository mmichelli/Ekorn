// Ekorn på Mac: ett vindu med fristene i sidefeltet og skjermen som er åpen ved siden av.
import AppKit
import SwiftUI

final class AppDelegate: NSObject, NSApplicationDelegate {
    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { true }
    func applicationDidFinishLaunching(_ notification: Notification) {
        // Startet fra terminalen eller CI er appen ikke foran av seg selv.
        NSApp.setActivationPolicy(.regular)
        NSApp.activate(ignoringOtherApps: true)
    }
    func applicationShouldTerminate(_ sender: NSApplication) -> NSApplication.TerminateReply {
        Core.shared?.avslutt() ?? .terminateNow
    }
}

@main
struct EkornApp: App {
    @NSApplicationDelegateAdaptor(AppDelegate.self) var delegate
    @StateObject private var core = Core()

    var body: some Scene {
        WindowGroup("Ekorn") {
            Rot()
                .environmentObject(core)
                .frame(minWidth: 760, minHeight: 520)
        }
        .defaultSize(width: 1100, height: 760)
        .commands { Menyer(core: core) }

        Settings {
            Innstillinger()
                .environmentObject(core)
                .medLook(core)
        }
    }
}

extension View {
    /// Utseendet fra tilstanden, lyst eller mørkt etter det som gjelder.
    func medLook(_ core: Core) -> some View { modifier(MedLook(core: core)) }
}

private struct MedLook: ViewModifier {
    @ObservedObject var core: Core
    @Environment(\.colorScheme) var scheme
    func body(content: Content) -> some View {
        content
            .environment(\.look, Look(core.state, mork: scheme == .dark))
            .tint(Look(core.state, mork: scheme == .dark).aksent)
    }
}

/// Menyene: alt i `taster`, med tastene eieren har valgt.
struct Menyer: Commands {
    @ObservedObject var core: Core

    var body: some Commands {
        CommandGroup(replacing: .newItem) {
            // Alltid med, også før tilstanden er kommet, så Arkiv-menyen ikke forsvinner.
            if core.state["taster"].a.contains(where: { $0["handling"].t == "bytt_selskap" }) {
                meny("bytt_selskap")
            } else {
                Button(core.en ? "Open company …" : "Åpne selskap …") { core.velgSelskap() }
                    .keyboardShortcut("o")
            }
            Divider()
            meny("kalender")
            meny("brev")
        }
        // I veiviseren tar ⌘Z tilbake forrige svar, som i GTK-appen. Ellers, og mens markøren
        // står i et felt, er det vanlig angre.
        CommandGroup(replacing: .undoRedo) {
            if core.kan("angre") {
                meny("angre") {
                    if NSApp.keyWindow?.firstResponder is NSText { angreSkriving() } else { core.gjoer("angre") }
                }
            } else {
                Button(core.en ? "Undo" : "Angre") { angreSkriving() }
                    .keyboardShortcut("z")
                Button(core.en ? "Redo" : "Gjør om") { NSApp.sendAction(Selector(("redo:")), to: nil, from: nil) }
                    .keyboardShortcut("z", modifiers: [.command, .shift])
            }
            meny("svar")
        }
        CommandGroup(after: .sidebar) {
            meny("frister")
            Divider()
            meny("kommandoer")
            meny("neste")
            meny("oversikt")
            meny("logg")
            meny("lagring")
            Divider()
            meny("oppdater")
        }
    }

    private func angreSkriving() { NSApp.sendAction(Selector(("undo:")), to: nil, from: nil) }

    @ViewBuilder
    private func meny(_ handling: String, _ gjoer: (() -> Void)? = nil) -> some View {
        let t = core.state["taster"].a.first { $0["handling"].t == handling }
        if let t, let navn = t["navn"].ikkeTom {
            Button(navn + (handling == "bytt_selskap" ? " …" : "")) { if let gjoer { gjoer() } else { core.gjoer(handling) } }
                .keyboardShortcut(Taster.snarvei(t["tast"].s))
                .disabled(!core.kan(handling))
        }
    }
}

struct Rot: View {
    @EnvironmentObject var core: Core
    @Environment(\.openSettings) private var openSettings

    var body: some View {
        Group {
            if core.state["mappe"].isNull {
                Velkommen()
            } else {
                NavigationSplitView(columnVisibility: $core.kolonner) {
                    Sidefelt()
                        .navigationSplitViewColumnWidth(min: 230, ideal: 270, max: 340)
                } detail: {
                    Detalj()
                }
            }
        }
        .medLook(core)
        .sheet(item: $core.ark) { ark in
            ArkVisning(ark: ark)
                .environmentObject(core)
                .medLook(core)
        }
        .alert(core.feil ?? "", isPresented: Binding(get: { core.feil != nil }, set: { if !$0 { core.feil = nil } })) {
            Button("OK") { core.feil = nil }
        }
        .onAppear {
            Core.logg("vinduet er åpent")
            core.aapneInnstillinger = { openSettings() }
            if core.state["utseende"]["sidebar"].finnes && !core.state["utseende"]["sidebar"].b { core.kolonner = .detailOnly }
        }
    }
}

/// Uten mappe: velg mappa med regnskapet, eller en som er brukt før.
struct Velkommen: View {
    @EnvironmentObject var core: Core
    @Environment(\.look) var look

    var body: some View {
        let en = core.en
        VStack(spacing: 22) {
            Image(nsImage: NSApp.applicationIconImage).resizable().frame(width: 112, height: 112)
            Text("Ekorn").font(look.h1).foregroundStyle(look.blekk)
            Text(en ? "Accounts for a passive holding company, kept on this Mac. Choose the company's folder, or an empty folder for a new company."
                    : "Regnskapet for et passivt holdingselskap, på denne maskinen. Velg mappa til selskapet, eller en tom mappe for et nytt selskap.")
                .font(look.brod).foregroundStyle(look.dempet).multilineTextAlignment(.center)
                .frame(maxWidth: 460).fixedSize(horizontal: false, vertical: true)
            Knapp(navn: en ? "Choose folder …" : "Velg mappe …", framhevet: true, tast: core.tast("bytt_selskap")) { core.velgSelskap() }
            let siste = core.state["siste_mapper"].a
            if !siste.isEmpty {
                VStack(alignment: .leading, spacing: 6) {
                    Del(en ? "Recent" : "Brukt før")
                    ForEach(core.state["siste_mapper"].liste) { m in
                        Button { core.send("open", ["path": m.j["path"].t]) } label: {
                            HStack(spacing: 10) {
                                Image(systemName: "folder.fill").foregroundStyle(look.aksent)
                                VStack(alignment: .leading, spacing: 1) {
                                    Text(m.j["navn"].t).font(look.f(look.tekst, .medium)).foregroundStyle(look.blekk)
                                    Text(m.j["path"].t).font(look.liten).foregroundStyle(look.dempet).lineLimit(1).truncationMode(.middle)
                                }
                                Spacer()
                            }
                            .padding(.vertical, 8).padding(.horizontal, 12)
                            .background(look.hevet, in: RoundedRectangle(cornerRadius: 9))
                            .overlay(RoundedRectangle(cornerRadius: 9).strokeBorder(look.strek))
                            .contentShape(Rectangle())
                        }
                        .buttonStyle(.plain)
                    }
                }
                .frame(width: 420)
            }
        }
        .padding(40)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(look.grunn)
        .navigationTitle("Ekorn")
    }
}

/// Skjermen som er åpen, med verktøylinja over.
struct Detalj: View {
    @EnvironmentObject var core: Core
    @Environment(\.look) var look

    var body: some View {
        let s = core.state
        Group {
            switch core.skjerm {
            case "veiviser": Veiviser(side: s["side"], aar: core.aar)
            case "bilag": Bilag(side: s["side"], aar: core.aar)
            case "gjennomgang": Dokument(side: s["side"], aar: core.aar, lagre: true)
            case "logg": Dokument(side: s["side"], aar: 0, lagre: false)
            case "send": Send(side: s["side"], aar: core.aar)
            case "lagring": Lagring(side: s["side"])
            default: Oversikt(o: s["oversikt"])
            }
        }
        .id(core.skjerm + String(core.aar))
        .navigationTitle(s["mappe"]["selskap"].t)
        .navigationSubtitle(core.skjerm == "oversikt" ? s["mappe"]["vist"].t : s["side"]["tittel"].t)
        .toolbar { verktoy }
        .background(look.grunn)
    }

    @ToolbarContentBuilder
    private var verktoy: some ToolbarContent {
        ToolbarItem(placement: .navigation) {
            if core.skjerm != "oversikt" {
                Button { core.gjoer("oversikt") } label: { Label(core.tx("felles.alle_aar"), systemImage: "chevron.backward") }
                    .help(core.tx("felles.alle_aar.hjelp"))
            }
        }
        ToolbarItemGroup(placement: .primaryAction) {
            if core.jobbGaar { ProgressView().controlSize(.small) }
            ForEach(core.state["oversikt"]["linje"].liste) { l in
                Button { core.gjoer(l.j["handling"].t) } label: {
                    Label(l.j["navn"].t, systemImage: ikon(l.j["handling"].t))
                }
                .help([l.j["hjelp"].t, l.j["tast"].s.map(Taster.vist) ?? ""].filter { !$0.isEmpty }.joined(separator: " · "))
            }
            Button { core.gjoer("lagring") } label: { Label(navn("lagring"), systemImage: ikon("lagring")) }
                .help(navn("lagring"))
            Button { core.gjoer("kommandoer") } label: { Label(core.tx("oversikt.kommandoer"), systemImage: ikon("kommandoer")) }
                .help(core.tx("oversikt.kommandoer.hjelp"))
            if let aar = core.nesteAar, core.skjerm == "oversikt" {
                Button { core.gjoer("neste") } label: {
                    HStack(spacing: 6) {
                        Text(core.tx("oversikt.neste").fyll(["aar": String(aar)])).fontWeight(.semibold)
                        Tast(tast: core.tast("neste"))
                    }
                    .padding(.horizontal, 12).padding(.vertical, 5)
                    .foregroundStyle(look.paaAksent)
                    .background(look.aksent, in: Capsule())
                    .contentShape(Capsule())
                }
                .buttonStyle(.plain)
                .help(core.tx("oversikt.neste.hjelp") + (core.tast("neste").map { " · \($0)" } ?? ""))
            }
        }
    }

    private func navn(_ handling: String) -> String {
        core.state["taster"].a.first { $0["handling"].t == handling }?["navn"].t ?? handling
    }

    private func ikon(_ handling: String) -> String {
        [
            "logg": "list.bullet.rectangle", "innstillinger": "gearshape", "oppdater": "arrow.clockwise",
            "kommandoer": "command", "lagring": "externaldrive", "kalender": "calendar", "frister": "sidebar.left",
            "neste": "arrow.right.circle", "bytt_selskap": "building.2", "brev": "envelope", "oversikt": "square.grid.2x2",
        ][handling] ?? "circle"
    }
}
