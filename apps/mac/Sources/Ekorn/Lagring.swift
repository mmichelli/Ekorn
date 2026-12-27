// «Lagring»: de krypterte kopiene, stedene de ligger, og nøkkelen. Nøkkelen legges også i
// maskinens nøkkelring (Nøkkelring på Mac), som redder en slettet fil.
import Security
import SwiftUI

/// Nøkkelen til kopiene i nøkkelringen, under den offentlige delen.
enum Noekkelring {
    static let tjeneste = "no.michelli.Ekorn.kopier"

    private static func spoerring(_ konto: String) -> [String: Any] {
        [kSecClass as String: kSecClassGenericPassword, kSecAttrService as String: tjeneste, kSecAttrAccount as String: konto]
    }

    static func hent(_ konto: String) -> String? {
        var q = spoerring(konto)
        q[kSecReturnData as String] = true
        q[kSecMatchLimit as String] = kSecMatchLimitOne
        var ut: AnyObject?
        guard SecItemCopyMatching(q as CFDictionary, &ut) == errSecSuccess, let d = ut as? Data else { return nil }
        return String(data: d, encoding: .utf8)
    }

    @discardableResult
    static func lagre(_ innhold: String, konto: String, navn: String) -> Bool {
        if hent(konto) == innhold { return true }
        SecItemDelete(spoerring(konto) as CFDictionary)
        var q = spoerring(konto)
        q[kSecValueData as String] = Data(innhold.utf8)
        q[kSecAttrLabel as String] = "Ekorn: \(navn)"
        return SecItemAdd(q as CFDictionary, nil) == errSecSuccess
    }
}

struct Lagring: View {
    @EnvironmentObject var core: Core
    @Environment(\.look) var look
    let side: J
    @State private var iRingen = false
    @State private var kopiert: Int?
    @State private var fraRingen: String?

    var body: some View {
        let n = side["noekkel"]
        Side {
            Text(side["tittel"].t).font(look.h1).foregroundStyle(look.blekk)
            Text(side["sammendrag"].t).font(look.h3).foregroundStyle(look.blekk).fixedSize(horizontal: false, vertical: true)
            if let m = side["minst"].ikkeTom { Tekst(m, dempet: true) }
            Melding(side["melding"])
            if side["mottakere"].finnes { mottakere(side["mottakere"]) }
            if side["sted"].finnes { sted(side["sted"]) }
            if side["steg"].finnes { steg(side["steg"]) }
            if n["finnes"].b {
                Kort {
                    Text(n["ta_vare"].t).font(look.h3).foregroundStyle(look.blekk)
                    Tekst(n["ta_vare_tekst"].t)
                    Flyt {
                        Knapp(navn: n["ark"].t, ikon: "printer") {
                            core.send("lager_ark") { r in if let f = r["result"]["fil"].s { _ = core.aapne(f) } }
                        }
                        Knapp(navn: n["kopier"].t, ikon: "key") {
                            core.send("lager_noekkel") { r in
                                guard let innhold = r["result"]["innhold"].s else { return }
                                kopiert = core.kopier(innhold, ettMinutt: true)
                            }
                        }
                    }
                    if kopiert != nil { Tekst(n["kopiert"].t, liten: true, farge: look.suksess) }
                    if iRingen { Label { Tekst(n["i_ringen"].t, dempet: true, liten: true) } icon: { Image(systemName: "key.viewfinder").foregroundStyle(look.dempet) } }
                }
            } else if fraRingen != nil {
                Boks(farge: look.aksent) {
                    Text(n["fra_ringen_tittel"].t).font(look.f(look.tekst, .semibold)).foregroundStyle(look.blekk)
                    Tekst(n["fra_ringen_tekst"].t)
                    Knapp(navn: n["hent_fra_ringen"].t, framhevet: true, ikon: "key") {
                        if let t = fraRingen { core.send("lager_legg_tilbake", ["tekst": t]) }
                    }
                }
            }
            Del(side["steder_tittel"].t)
            VStack(spacing: 0) {
                ForEach(side["steder"].liste) { s in
                    HStack(alignment: .firstTextBaseline, spacing: 12) {
                        Circle().fill(look.farge(s.j["farge"].t)).frame(width: 9, height: 9).help(s.j["farge_hjelp"].t)
                        VStack(alignment: .leading, spacing: 2) {
                            Text(s.j["navn"].t).font(look.f(look.tekst, .semibold)).foregroundStyle(look.blekk)
                            Tekst(s.j["under"].t, dempet: true, liten: true)
                        }
                        Button(side["proev"].t) { core.send("lager_proev", ["navn": s.j["navn"].t]) }.controlSize(.regular)
                        Button { core.send("lager_fjern", ["navn": s.j["navn"].t]) } label: { Image(systemName: "trash") }
                            .buttonStyle(.borderless).help(side["fjern_hjelp"].t)
                    }
                    .padding(.vertical, look.px(10))
                    if s.id < side["steder"].a.count - 1 { Divider() }
                }
            }
            .padding(.horizontal, look.px(16))
            .background(look.hevet, in: RoundedRectangle(cornerRadius: 12, style: .continuous))
            .overlay(RoundedRectangle(cornerRadius: 12, style: .continuous).strokeBorder(look.strek))
            if !side["steder"].a.isEmpty {
                Knapp(navn: side["kontroller"].t, ikon: "checkmark.shield") { core.send("lager_kontroller") }
            }
            if side["arbeidskopi"].finnes {
                let a = side["arbeidskopi"]
                Del(a["tittel"].t)
                Tekst(a["tekst"].t)
                Knapp(navn: a["knapp"].t, ikon: a["paa"].b ? "pause.circle" : "doc.on.doc") {
                    core.send("lager_arbeidskopi", ["tekst": a["paa"].b ? "av" : "paa"])
                }
            }
            if !side["aar"].a.isEmpty {
                Del(side["aar_tittel"].t)
                ForEach(side["aar"].liste) { a in
                    HStack(alignment: .firstTextBaseline) {
                        Tekst(a.j["tekst"].t)
                        if a.j["kan_hentes"].b {
                            Button(side["hent"].t) { core.send("lager_hent", ["aar": a.j["aar"].i ?? 0]) }
                        }
                    }
                }
            }
            if !side["advarsler"].a.isEmpty {
                Boks(farge: look.advarsel) {
                    Text(side["merk_tittel"].t).font(look.f(look.tekst, .semibold)).foregroundStyle(look.blekk)
                    ForEach(side["advarsler"].liste) { Tekst($0.j.t) }
                }
            }
            if side["steg"].isNull {
                Del(side["legg_til_tittel"].t)
                Maater(side: side)
            }
        }
        .onAppear { nokkelring() }
        .onChange(of: n["finnes"].b) { nokkelring() }
        .onDisappear { if let k = kopiert { Core.toem(k) } }
    }

    /// Legger nøkkelen i nøkkelringen når fila finnes, og ser etter den når fila er borte.
    private func nokkelring() {
        let n = side["noekkel"]
        if n["finnes"].b {
            core.send("lager_noekkel", stille: true) { r in
                let res = r["result"]
                guard let innhold = res["innhold"].s, let offentlig = res["offentlig"].s else { return }
                iRingen = Noekkelring.lagre(innhold, konto: offentlig, navn: res["navn"].t)
            }
        } else {
            fraRingen = n["savnet"].a.lazy.compactMap { $0.s.flatMap(Noekkelring.hent) }.first
        }
    }

    @ViewBuilder
    private func steg(_ s: J) -> some View {
        Kort {
            Text(s["overskrift"].t).font(look.liten).foregroundStyle(look.dempet)
            Text(s["tittel"].t).font(look.h3).foregroundStyle(look.blekk)
            Tekst(s["setning"].t)
            if s["id"].t == "velg_sted" { Maater(side: side) }
            if s["knapp"].finnes {
                let k = s["knapp"]
                Knapp(navn: k["knapp"].t, framhevet: true) {
                    switch s["id"].t {
                    case "proev": core.send("lager_proev", ["navn": k["verdi"].t])
                    case "forste_kopi": core.send("lager_sikre", ["aar": Int(k["verdi"].t) ?? 0])
                    default: break
                    }
                }
            }
        }
    }

    /// Hvem som kan lese kopiene, når eieren ikke har godkjent lista. Knappen åpner dialogen
    /// der eieren skriver at lista er sett.
    private func mottakere(_ m: J) -> some View {
        Boks(farge: look.advarsel) {
            Text(m["tittel"].t).font(look.f(look.tekst, .semibold)).foregroundStyle(look.blekk)
            Tekst(m["tekst"].t)
            ForEach(m["nokler"].liste) { n in
                Text(n.j.t).font(.system(.callout, design: .monospaced)).foregroundStyle(look.blekk)
                    .textSelection(.enabled).fixedSize(horizontal: false, vertical: true)
            }
            Knapp(navn: m["knapp"].t, framhevet: true) { core.send("lager_godkjenn") }
        }
    }

    private func sted(_ s: J) -> some View {
        Kort {
            Tekst(s["linje"].t)
            ForEach(s["forklaring"].liste) { Tekst($0.j.t, dempet: true, liten: true) }
            HStack {
                if s["aapent"].b {
                    Knapp(navn: s["knapp"].t, framhevet: true) { core.send("lager_ta_plass", ["adresse": s["adresse"].t]) }
                } else if let f = s["fullt"].ikkeTom {
                    Varsel(tekst: f, klasse: "error")
                }
                Button(side["skjema"]["tilbake"].t) { core.send("lager_glem") }.buttonStyle(.link)
            }
        }
    }
}

/// Måtene å legge til et lagringssted på, og skjemaet for den som er valgt.
struct Maater: View {
    @EnvironmentObject var core: Core
    @Environment(\.look) var look
    let side: J
    @State private var valgt: String?
    @State private var kode = ""
    @State private var land = "NO"
    @State private var s3: [String: String] = [:]

    var body: some View {
        let sk = side["skjema"]
        VStack(alignment: .leading, spacing: look.px(10)) {
            switch valgt {
            case "kode":
                Tekst(sk["kode"].t)
                SecureField("", text: $kode).textFieldStyle(.roundedBorder).controlSize(.large).frame(maxWidth: 420)
                Knapp(navn: sk["kode_knapp"].t, framhevet: true, aktiv: !kode.isEmpty) {
                    core.send("lager_invitasjon", ["tekst": kode]) { r in if r["ok"].b { kode = ""; valgt = nil } }
                }
            case "mappe":
                Tekst(sk["mappe"].t)
                landvalg(sk["mappe_land"].t)
                Knapp(navn: sk["mappe_knapp"].t, framhevet: true, ikon: "folder") {
                    if let url = Panel.mappe(sk["mappe_dialog"].t) {
                        core.send("lager_mappe", ["path": url.path, "land": land]) { r in if r["ok"].b { valgt = nil } }
                    }
                }
            case "s3":
                Text(sk["s3_tittel"].t).font(look.h3).foregroundStyle(look.blekk)
                Tekst(sk["s3_tekst"].t, dempet: true, liten: true)
                ForEach(sk["s3_felt"].liste) { f in
                    let id = f.j["id"].t
                    Felt(ledetekst: f.j["ledetekst"].t, verdi: Binding(get: { s3[id] ?? "" }, set: { s3[id] = $0 }), hemmelig: f.j["hemmelig"].b)
                        .frame(maxWidth: 420)
                }
                landvalg(sk["s3_land"].t)
                Knapp(navn: sk["s3_knapp"].t, framhevet: true) {
                    core.send("lager_s3", ["felt": s3, "land": land]) { r in if r["ok"].b { s3 = [:]; valgt = nil } }
                }
            default:
                ForEach(side["maater"].liste) { m in
                    Button {
                        if m.j["id"].t == "standard" { core.send("lager_spoer", ["adresse": m.j["adresse"].t]) } else { valgt = m.j["id"].t }
                    } label: {
                        HStack(spacing: 12) {
                            Image(systemName: ["kode": "ticket", "mappe": "externaldrive", "s3": "cloud", "standard": "server.rack"][m.j["id"].t] ?? "plus")
                                .font(.title2).foregroundStyle(look.aksent).frame(width: 30)
                            VStack(alignment: .leading, spacing: 2) {
                                Text(m.j["tittel"].t).font(look.f(look.tekst, .semibold)).foregroundStyle(look.blekk)
                                Text(m.j["under"].t).font(look.liten).foregroundStyle(look.dempet).fixedSize(horizontal: false, vertical: true)
                            }
                            Spacer()
                            Image(systemName: "chevron.right").foregroundStyle(look.dempet)
                        }
                        .padding(look.px(12))
                        .background(look.hevet, in: RoundedRectangle(cornerRadius: 10, style: .continuous))
                        .overlay(RoundedRectangle(cornerRadius: 10, style: .continuous).strokeBorder(look.strek))
                        .contentShape(Rectangle())
                    }
                    .buttonStyle(.plain)
                }
                if let h = side["maater_hjelp"].ikkeTom { Tekst(h, dempet: true, liten: true) }
            }
            if valgt != nil {
                Button(sk["tilbake"].t) { valgt = nil; core.send("lager_glem") }.buttonStyle(.link)
            }
        }
    }

    private func landvalg(_ ledetekst: String) -> some View {
        Picker(ledetekst, selection: $land) {
            ForEach(side["skjema"]["land"].liste) { l in Text(l.j["navn"].t).tag(l.j["land"].t) }
        }
        .frame(maxWidth: 320)
    }
}
