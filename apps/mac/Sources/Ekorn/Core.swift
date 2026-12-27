// Mac-appen tegner det kjernen sier. Kjernen går som hjelpeprogrammet ekorn-tjeneste inne i
// appen, og appen snakker med det over standard inn og ut, ett JSON-objekt per linje. Ingen
// nettverksport er med. Kontrakten står i docs/tjeneste.md.
import AppKit
import Foundation
import SwiftUI
import UniformTypeIdentifiers

/// Et ark over vinduet: en dialog fra kjernen, et svar å lese, forslagene til bilag eller kommandopaletten.
struct Ark: Identifiable {
    enum Slag { case dialog, info, funn, kommandoer }
    let id = UUID()
    let slag: Slag
    let j: J
}

final class Core: ObservableObject {
    @Published var state: J = .null
    @Published var ark: Ark?
    /// En feil som ikke står i tilstanden, vist som et varsel.
    @Published var feil: String?
    /// Om sidefeltet med fristene vises.
    @Published var kolonner: NavigationSplitViewVisibility = .all
    /// Kjernen har stoppet av seg selv.
    @Published var stoppet = false
    /// Svarene på jobbene en skjerm venter på selv (søket i Enhetsregisteret og lignende).
    var jobbSvar: [String: (J) -> Void] = [:]
    /// Det appen åpner med for skjermbilder i CI: EKORN_VIS=<skjerm>[:år] eller dialog:<hva>[:år[:dokument]].
    let vis = ProcessInfo.processInfo.environment["EKORN_VIS"]
    /// Innstillingsvinduet åpnes fra visningen, som har handlingen.
    var aapneInnstillinger: (() -> Void)?

    static weak var shared: Core?
    private var process: Process?
    private var input: FileHandle?
    private var buffer = Data()
    private var nextId = 1
    private var waiting: [Int: (J) -> Void] = [:]
    /// Svarene appen viser selv der det ble spurt: feilen vises ikke som et varsel i tillegg.
    private var stille: Set<Int> = []
    /// Om det siste i veiviseren var å angre: da kommer spørsmålet tilbake fra venstre.
    private(set) var tilbake = false
    /// Ruller siden på skjermen til en del av den.
    var rull: ((String) -> Void)?
    /// Det appen sist viste, etter nøkkel: bare en endring eieren nettopp gjorde, får bevegelse.
    private var vist: [String: String] = [:]
    private var avslutter = false
    private var vistVed = false
    private var stoerrelseSatt = false

    /// Til standard feil, for CI: hva appen gjør, aldri noe fra regnskapet.
    static func logg(_ s: String) {
        FileHandle.standardError.write(Data("ekorn-app: \(s)\n".utf8))
    }

    init() {
        Core.logg("starter")
        Core.shared = self
        // Å skrive til en kjerne som har stoppet skal feile stille, ikke avslutte appen.
        signal(SIGPIPE, SIG_IGN)
        let p = Process()
        let env = ProcessInfo.processInfo.environment
        // Et annet hjelpeprogram enn det i appen bare i en utviklerbygg: i appen som deles ut
        // kan ikke en miljøvariabel bytte ut kjernen som låser og sender.
        #if DEBUG
        let annen = env["EKORN_TJENESTE"].map { URL(fileURLWithPath: $0) }
        #else
        let annen: URL? = nil
        #endif
        p.executableURL = annen
            ?? Bundle.main.url(forAuxiliaryExecutable: "ekorn-tjeneste")
            ?? Bundle.main.bundleURL.appendingPathComponent("Contents/MacOS/ekorn-tjeneste")
        let stdin = Pipe(), stdout = Pipe()
        p.standardInput = stdin
        p.standardOutput = stdout
        stdout.fileHandleForReading.readabilityHandler = { [weak self] handle in
            let data = handle.availableData
            if data.isEmpty { handle.readabilityHandler = nil; return }
            DispatchQueue.main.async { self?.receive(data) }
        }
        p.terminationHandler = { [weak self] _ in
            DispatchQueue.main.async {
                guard let self else { return }
                if self.avslutter { NSApplication.shared.reply(toApplicationShouldTerminate: true); return }
                self.stoppet = true
                self.feil = self.en ? "Ekorn's core stopped. Quit and open Ekorn again." : "Kjernen i Ekorn stoppet. Avslutt og åpne Ekorn igjen."
            }
        }
        do {
            try p.run()
            process = p
            input = stdin.fileHandleForWriting
        } catch {
            feil = "ekorn-tjeneste: \(error.localizedDescription)"
        }
        send("state") { [weak self] r in
            guard let self else { return }
            // Uten mappe fra miljøet: den eieren hadde åpen sist.
            if r["state"]["mappe"].isNull, self.vis == nil || self.vis == "oversikt",
               let sist = UserDefaults.standard.string(forKey: "mappe"), FileManager.default.fileExists(atPath: sist) {
                self.send("open", ["path": sist])
            }
        }
    }

    // MARK: - Protokollen

    var jobbGaar: Bool { state["jobb"].finnes }

    /// Avslutter når en jobb som går er ferdig, så en sending aldri stoppes halvveis.
    func avslutt() -> NSApplication.TerminateReply {
        guard let process, process.isRunning else { return .terminateNow }
        avslutter = true
        try? input?.close()
        return .terminateLater
    }

    private func receive(_ data: Data) {
        buffer.append(data)
        while let nl = buffer.firstIndex(of: 0x0A) {
            let line = buffer.subdata(in: buffer.startIndex..<nl)
            buffer.removeSubrange(buffer.startIndex...nl)
            guard let r = J.parse(line) else { continue }
            let raa = String(decoding: line, as: UTF8.self)
            if r["state"].finnes { ta(r["state"]) }
            if r["event"].t == "ferdig" {
                ferdig(r, raa)
            } else if let id = r["id"].i {
                if r["result"]["dialog"].finnes { ark = Ark(slag: .dialog, j: r["result"]["dialog"]) }
                if let then = waiting.removeValue(forKey: id) { then(r) }
                if stille.remove(id) == nil { visFeil(r, raa) }
            }
        }
    }

    /// Det tilstanden ikke har: feilen vises som et varsel. Står den i tilstanden, vises den der.
    private func visFeil(_ r: J, _ raa: String) {
        guard !r["ok"].b, let e = r["error"].ikkeTom else { return }
        if let d = try? JSONSerialization.data(withJSONObject: [e]), let esc = String(data: d, encoding: .utf8) {
            let inni = String(esc.dropFirst(2).dropLast(2))
            if raa.components(separatedBy: inni).count > 2 { return }
        }
        feil = e
    }

    private func ferdig(_ r: J, _ raa: String) {
        let jobb = r["jobb"].t
        if let h = jobbSvar.removeValue(forKey: jobb) { h(r); return }
        if r["ok"].b {
            let res = r["result"]
            // På en ny maskin spør årskontrollen om lista den fant, skal brukes.
            if res["dialog"].finnes { ark = Ark(slag: .dialog, j: res["dialog"]) }
            else if jobb == "finn_bilag" { ark = Ark(slag: .funn, j: res) }
            else if res["tittel"].finnes && res["tekst"].finnes { ark = Ark(slag: .info, j: res) }
        } else {
            visFeil(r, raa)
        }
    }

    private func ta(_ s: J) {
        if state.isNull { Core.logg("første tilstand, mappe: \(s["mappe"].finnes)") }
        state = s
        if let sti = s["mappe"]["path"].s { UserDefaults.standard.set(sti, forKey: "mappe") }
        NSApp?.appearance = switch s["utseende"]["theme"].t {
        case "light": NSAppearance(named: .aqua)
        case "dark": NSAppearance(named: .darkAqua)
        default: nil
        }
        if !stoerrelseSatt, let w = s["utseende"]["width"].n, let h = s["utseende"]["height"].n,
           let vindu = NSApp?.windows.first(where: { $0.isVisible && $0.canBecomeMain }) {
            stoerrelseSatt = true
            // Så stort som utseendet sier, men aldri større enn skjermen.
            let skjerm = (vindu.screen ?? NSScreen.main)?.visibleFrame ?? NSRect(x: 0, y: 0, width: w, height: h)
            let ramme = vindu.frameRect(forContentRect: NSRect(x: 0, y: 0, width: w, height: h))
            let b = min(ramme.width, skjerm.width), hoeyde = min(ramme.height, skjerm.height)
            vindu.setFrame(NSRect(x: skjerm.midX - b / 2, y: skjerm.midY - hoeyde / 2, width: b, height: hoeyde), display: true)
            vindu.makeKeyAndOrderFront(nil)
            NSApp.activate(ignoringOtherApps: true)
        }
        if !vistVed { vistVed = true; DispatchQueue.main.asyncAfter(deadline: .now() + 0.4) { self.aapneVis() } }
    }

    func send(_ cmd: String, _ args: [String: Any] = [:], stille: Bool = false, then: ((J) -> Void)? = nil) {
        if cmd.hasPrefix("veiviser_") { tilbake = cmd == "veiviser_angre" }
        var body = args
        body["cmd"] = cmd
        body["id"] = nextId
        if let then { waiting[nextId] = then }
        if stille { self.stille.insert(nextId) }
        nextId += 1
        guard !stoppet, let input, var data = try? JSONSerialization.data(withJSONObject: body) else { return }
        data.append(0x0A)
        try? input.write(contentsOf: data)
    }

    /// En dialog fra kjernen, vist som et ark.
    func dialog(_ hva: String, _ args: [String: Any] = [:]) {
        var a = args
        a["hva"] = hva
        send("dialog", a) { [weak self] r in
            guard let self, r["ok"].b else { return }
            if hva == "innstillinger" { self.aapneInnstillinger?(); return }
            self.ark = Ark(slag: .dialog, j: r["result"])
        }
    }

    /// Om det som vises under nøkkelen, nettopp ble `maal`. Det som vises første gang, teller ikke.
    func ble(_ noekkel: String, _ verdi: String, _ maal: String) -> Bool {
        let n = state["mappe"]["path"].t + "|" + noekkel
        let foer = vist.updateValue(verdi, forKey: n)
        return verdi == maal && foer != nil && foer != verdi
    }

    // MARK: - Det tilstanden har

    var en: Bool { state["sprak"].t == "en" }
    func tx(_ id: String) -> String { state["tekster"][id].t }
    var skjerm: String { state["skjerm"]["navn"].s ?? "oversikt" }
    var aar: Int { state["skjerm"]["aar"].i ?? 0 }

    /// Tasten for en handling slik Mac viser den (⌘N), eller `nil`.
    func tast(_ handling: String) -> String? {
        let t = state["taster"].a.first { $0["handling"].t == handling }?["tast"].ikkeTom
        return t.map(Taster.vist)
    }

    /// Om handlingen kan gjøres der eieren står.
    func kan(_ handling: String) -> Bool {
        let mappe = state["mappe"].finnes
        switch handling {
        case "svar": return skjerm == "veiviser" && state["side"]["innhold"]["slag"].t == "spoersmaal"
        case "angre": return skjerm == "veiviser" && (state["side"]["innhold"]["angre"].finnes || state["side"]["innhold"]["slag"].t == "ferdig")
        case "oversikt": return mappe && skjerm != "oversikt"
        case "innstillinger", "kommandoer", "bytt_selskap": return true
        default: return mappe
        }
    }

    /// En handling fra `taster`, kommandopaletten eller verktøylinja.
    func gjoer(_ handling: String) {
        guard kan(handling) else { return }
        switch handling {
        case "neste": send("neste")
        case "oversikt": send("vis", ["skjerm": "oversikt"])
        case "logg": send("vis", ["skjerm": "logg"])
        case "lagring": send("vis", ["skjerm": "lagring"])
        case "innstillinger": aapneInnstillinger?()
        case "oppdater": send("state")
        case "frister": withAnimation { kolonner = kolonner == .detailOnly ? .all : .detailOnly }
        case "svar": NotificationCenter.default.post(name: .ekornSvar, object: nil)
        case "angre": send("veiviser_angre", ["aar": aar])
        case "kalender": kalender()
        case "bytt_selskap": state["mappe"].isNull ? velgSelskap() : dialog("bytt_selskap")
        case "brev": dialog("brev")
        case "kommandoer": ark = Ark(slag: .kommandoer, j: .null)
        default: send(handling)
        }
    }

    /// En knapp på årskortet.
    func knapp(_ id: String, _ aar: Int) { send("knapp", ["knapp": id, "aar": aar]) }

    func kalender() {
        send("kalender") { [weak self] r in
            if r["ok"].b { self?.ark = Ark(slag: .info, j: r["result"]) }
        }
    }

    func velgSelskap() {
        let tittel = en ? "The company's folder" : "Mappa til selskapet"
        if let url = Panel.mappe(tittel) { send("open", ["path": url.path]) }
    }

    // MARK: - Skjermbilder i CI

    private func aapneVis() {
        guard let vis, !vis.isEmpty else { return }
        let deler = vis.split(separator: ":").map(String.init)
        let aar = deler.count > 1 ? Int(deler[1]) ?? 2025 : 2025
        switch deler[0] {
        case "oversikt", "logg", "lagring": send("vis", ["skjerm": deler[0]])
        case "veiviser", "bilag", "gjennomgang", "send": send("vis", ["skjerm": deler[0], "aar": aar])
        case "dialog":
            var args: [String: Any] = [:]
            if deler.count > 2, let a = Int(deler[2]) { args["aar"] = a }
            if deler.count > 3 { args["dokument"] = deler[3] }
            let hva = deler.count > 1 ? deler[1] : ""
            if hva == "send" { send("vis", ["skjerm": "send", "aar": args["aar"] ?? aar]) }
            dialog(hva, args)
        case "kommandoer": ark = Ark(slag: .kommandoer, j: .null)
        case "innstillinger": aapneInnstillinger?()
        case "kalender": kalender()
        default: break
        }
    }

    // MARK: - Utklippstavla

    /// Legger teksten på utklippstavla. Med `ettMinutt` tømmes den etter et minutt, hvis det
    /// fortsatt er teksten som ligger der.
    @discardableResult
    func kopier(_ tekst: String, ettMinutt: Bool = false) -> Int {
        let tavle = NSPasteboard.general
        tavle.clearContents()
        tavle.setString(tekst, forType: .string)
        let n = tavle.changeCount
        if ettMinutt { DispatchQueue.main.asyncAfter(deadline: .now() + 60) { Core.toem(n) } }
        return n
    }

    static func toem(_ n: Int) {
        if NSPasteboard.general.changeCount == n { NSPasteboard.general.clearContents() }
    }

    func aapne(_ sti: String) -> Bool { NSWorkspace.shared.open(URL(fileURLWithPath: sti)) }
    func aapne(url: String) -> Bool { URL(string: url).map { NSWorkspace.shared.open($0) } ?? false }
}

extension Notification.Name {
    static let ekornSvar = Notification.Name("ekorn.svar")
}

/// Fil- og mappevelgerne. Titlene står i tilstanden.
enum Panel {
    static func mappe(_ tittel: String) -> URL? {
        let p = NSOpenPanel()
        p.canChooseDirectories = true
        p.canChooseFiles = false
        p.canCreateDirectories = true
        p.message = tittel
        p.title = tittel
        return p.runModal() == .OK ? p.url : nil
    }

    static func fil(_ tittel: String, typer: [UTType] = []) -> URL? {
        let p = NSOpenPanel()
        p.canChooseFiles = true
        p.canChooseDirectories = false
        p.message = tittel
        p.title = tittel
        if !typer.isEmpty { p.allowedContentTypes = typer }
        return p.runModal() == .OK ? p.url : nil
    }

    static func lagre(_ tittel: String, navn: String) -> URL? {
        let p = NSSavePanel()
        p.title = tittel
        p.message = tittel
        p.nameFieldStringValue = navn
        p.canCreateDirectories = true
        return p.runModal() == .OK ? p.url : nil
    }
}

/// Tastene fra tilstanden («Ctrl Shift P», «Ctrl+N», «F5», «Esc»), vist og brukt slik Mac gjør:
/// Cmd for Ctrl.
enum Taster {
    private static func deler(_ t: String) -> [String] {
        // «Ctrl +» er plusstasten, ikke et skille.
        var d = t.split(whereSeparator: { $0 == " " || $0 == "+" }).map(String.init)
        if t.hasSuffix("+") && !t.hasSuffix(" +") || t.hasSuffix("++") { d.append("+") }
        if t.hasSuffix(" +") { d.append("+") }
        return d
    }

    static func vist(_ t: String) -> String {
        deler(t).map { d in
            switch d.lowercased() {
            case "ctrl", "control", "cmd", "super", "primary": return "⌘"
            case "shift": return "⇧"
            case "alt", "option": return "⌥"
            case "enter", "return": return "↩"
            case "esc", "escape": return "⎋"
            case "tab": return "⇥"
            case "space": return "Space"
            case "up": return "↑"
            case "down": return "↓"
            case "left": return "←"
            case "right": return "→"
            case "delete", "backspace": return "⌫"
            default: return d.count == 1 ? d.uppercased() : d
            }
        }.joined()
    }

    static func snarvei(_ t: String?) -> KeyboardShortcut? {
        guard let t, !t.isEmpty else { return nil }
        var mods: EventModifiers = []
        var tast: KeyEquivalent?
        for d in deler(t) {
            switch d.lowercased() {
            case "ctrl", "control", "cmd", "super", "primary": mods.insert(.command)
            case "shift": mods.insert(.shift)
            case "alt", "option": mods.insert(.option)
            case "enter", "return": tast = .return
            case "esc", "escape": tast = .escape
            case "tab": tast = .tab
            case "space": tast = .space
            case "up": tast = .upArrow
            case "down": tast = .downArrow
            case "left": tast = .leftArrow
            case "right": tast = .rightArrow
            case "delete", "backspace": tast = .delete
            case let f where f.hasPrefix("f") && Int(f.dropFirst()) != nil:
                let n = Int(f.dropFirst())!
                if (1...20).contains(n), let u = UnicodeScalar(0xF704 + n - 1) { tast = KeyEquivalent(Character(u)) }
            default:
                if let c = d.lowercased().first, d.count == 1 { tast = KeyEquivalent(c) }
            }
        }
        guard let tast else { return nil }
        return KeyboardShortcut(tast, modifiers: mods)
    }
}
