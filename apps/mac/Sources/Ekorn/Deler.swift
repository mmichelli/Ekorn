// Delene skjermene bygges av: tekst, kort, merker, meldinger og knapper.
import SwiftUI

/// Et avsnitt i lesestørrelsen, med linjeavstanden fra utseendet.
struct Tekst: View {
    @Environment(\.look) var look
    let s: String
    var dempet = false
    var liten = false
    var farge: Color?
    init(_ s: String, dempet: Bool = false, liten: Bool = false, farge: Color? = nil) {
        self.s = s; self.dempet = dempet; self.liten = liten; self.farge = farge
    }
    var body: some View {
        Text(s)
            .font(liten ? look.liten : look.brod)
            .foregroundStyle(farge ?? (dempet ? look.dempet : look.blekk))
            .lineSpacing(look.mellom * (liten ? 0.7 : 1))
            .fixedSize(horizontal: false, vertical: true)
            .frame(maxWidth: .infinity, alignment: .leading)
            .textSelection(.enabled)
    }
}

/// En overskrift på en skjerm, med undertittelen under.
struct Overskrift: View {
    @Environment(\.look) var look
    let tittel: String
    var under: String?
    var body: some View {
        VStack(alignment: .leading, spacing: look.px(8)) {
            Text(tittel).font(look.h1).foregroundStyle(look.blekk).fixedSize(horizontal: false, vertical: true)
            if let under, !under.isEmpty { Tekst(under, dempet: true) }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

/// En liten overskrift over en del av skjermen.
struct Del: View {
    @Environment(\.look) var look
    let s: String
    init(_ s: String) { self.s = s }
    var body: some View {
        Text(s).font(look.f(look.tekst * 0.9, .semibold)).foregroundStyle(look.dempet)
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(.top, look.px(10))
    }
}

/// Et kort som ligger over siden.
struct Kort<Innhold: View>: View {
    @Environment(\.look) var look
    @ViewBuilder let innhold: () -> Innhold
    var body: some View {
        VStack(alignment: .leading, spacing: look.px(12)) { innhold() }
            .padding(look.px(18))
            .frame(maxWidth: .infinity, alignment: .leading)
            .background(look.hevet, in: RoundedRectangle(cornerRadius: 12, style: .continuous))
            .overlay(RoundedRectangle(cornerRadius: 12, style: .continuous).strokeBorder(look.strek))
    }
}

/// En farget boks: en melding, en advarsel eller en feil.
struct Boks<Innhold: View>: View {
    @Environment(\.look) var look
    let farge: Color
    @ViewBuilder let innhold: () -> Innhold
    var body: some View {
        VStack(alignment: .leading, spacing: look.px(8)) { innhold() }
            .padding(.vertical, look.px(12))
            .padding(.horizontal, look.px(14))
            .frame(maxWidth: .infinity, alignment: .leading)
            .background(farge.opacity(0.12), in: RoundedRectangle(cornerRadius: 9, style: .continuous))
    }
}

/// En `melding` fra tilstanden: `{tekst, feil}`. Står til neste svar.
struct Melding: View {
    @Environment(\.look) var look
    let j: J
    init(_ j: J) { self.j = j }
    var body: some View {
        if let t = j["tekst"].ikkeTom {
            Boks(farge: j["feil"].b ? look.feil : look.suksess) {
                Label { Tekst(t) } icon: {
                    Image(systemName: j["feil"].b ? "exclamationmark.triangle.fill" : "checkmark.circle.fill")
                        .foregroundStyle(j["feil"].b ? look.feil : look.suksess)
                }
            }
        }
    }
}

/// En tekst med en farge for klassen, i en boks.
struct Varsel: View {
    @Environment(\.look) var look
    let tekst: String
    let klasse: String
    var tittel: String?
    var body: some View {
        Boks(farge: look.farge(klasse)) {
            if let tittel, !tittel.isEmpty { Text(tittel).font(look.f(look.tekst, .semibold)).foregroundStyle(look.blekk) }
            Tekst(tekst)
        }
    }
}

/// Et merke: `{tekst, klasse}`.
struct Merke: View {
    @Environment(\.look) var look
    let tekst: String
    let klasse: String
    var body: some View {
        Text(tekst)
            .font(look.f(look.tekst * 0.78, .medium))
            .foregroundStyle(look.farge(klasse))
            .padding(.horizontal, 9)
            .padding(.vertical, 3)
            .background(look.farge(klasse).opacity(0.12), in: Capsule())
    }
}

/// Tasten ved siden av en knapp, når utseendet viser tastene.
struct Tast: View {
    @Environment(\.look) var look
    let tast: String?
    var body: some View {
        if look.taster, let tast, !tast.isEmpty {
            Text(tast).font(.system(size: look.tekst * 0.72, weight: .medium, design: .rounded)).opacity(0.7)
        }
    }
}

/// En knapp. Den framhevede er den ene som er neste, eller det eieren mest sannsynlig vil.
struct Knapp: View {
    @Environment(\.look) var look
    let navn: String
    var hjelp: String?
    var framhevet = false
    var roed = false
    var aktiv = true
    var tast: String?
    var ikon: String?
    let handling: () -> Void
    var body: some View {
        let b = Button(action: handling) {
            HStack(spacing: 6) {
                if let ikon { Image(systemName: ikon) }
                Text(navn).font(look.f(look.tekst * 0.9, framhevet ? .semibold : .regular))
                Tast(tast: tast)
            }
            .padding(.horizontal, 2)
        }
        .controlSize(.large)
        .disabled(!aktiv)
        .help(hjelp ?? "")
        if framhevet || roed {
            b.buttonStyle(.borderedProminent).tint(roed ? look.feil : look.aksent)
        } else {
            b.buttonStyle(.bordered)
        }
    }
}

/// Knapper som brytes til neste linje når de ikke får plass.
struct Flyt<Innhold: View>: View {
    var mellom: CGFloat = 8
    @ViewBuilder let innhold: () -> Innhold
    var body: some View { FlytLayout(mellom: mellom).callAsFunction(innhold) }
}

struct FlytLayout: Layout {
    var mellom: CGFloat = 8
    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
        let bredde = proposal.width ?? .infinity
        var x: CGFloat = 0, y: CGFloat = 0, rad: CGFloat = 0, mest: CGFloat = 0
        for v in subviews {
            let s = v.sizeThatFits(.unspecified)
            if x > 0 && x + s.width > bredde { y += rad + mellom; x = 0; rad = 0 }
            x += s.width + mellom
            rad = max(rad, s.height)
            mest = max(mest, x - mellom)
        }
        return CGSize(width: proposal.width ?? mest, height: y + rad)
    }
    func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) {
        var x = bounds.minX, y = bounds.minY, rad: CGFloat = 0
        for v in subviews {
            let s = v.sizeThatFits(.unspecified)
            if x > bounds.minX && x + s.width > bounds.maxX { y += rad + mellom; x = bounds.minX; rad = 0 }
            v.place(at: CGPoint(x: x, y: y), proposal: ProposedViewSize(s))
            x += s.width + mellom
            rad = max(rad, s.height)
        }
    }
}

/// Siden som rulles, med teksten i en kolonne så bred som utseendet sier.
struct Side<Innhold: View>: View {
    @Environment(\.look) var look
    @ViewBuilder let innhold: () -> Innhold
    var body: some View {
        ScrollViewReader { rull in
            ScrollView {
                VStack(alignment: .leading, spacing: look.px(18)) {
                    innhold()
                    Color.clear.frame(height: 1).id("bunn")
                }
                .frame(maxWidth: look.kolonne, alignment: .leading)
                .padding(.horizontal, look.px(32))
                .padding(.vertical, look.px(28))
                .frame(maxWidth: .infinity)
            }
            .background(look.grunn)
            .onAppear {
                Core.shared?.rull = { rull.scrollTo($0) }
                // For skjermbildene i CI: EKORN_RULL=bunn viser slutten av siden.
                guard ProcessInfo.processInfo.environment["EKORN_RULL"] == "bunn" else { return }
                DispatchQueue.main.asyncAfter(deadline: .now() + 1.5) { rull.scrollTo("bunn", anchor: .bottom) }
            }
        }
    }
}

/// Et tekstfelt med ledeteksten over.
struct Felt: View {
    @Environment(\.look) var look
    let ledetekst: String
    @Binding var verdi: String
    var hemmelig = false
    var feil: String?
    /// Rammen i feilfargen uten en melding under: meldingen står et annet sted.
    var merket = false
    /// Skjemaet som kan sette markøren i feltet, og navnet på feltet der.
    var fokus: FocusState<String?>.Binding?
    var fokusId = ""
    var body: some View {
        let rod = merket || !(feil ?? "").isEmpty
        VStack(alignment: .leading, spacing: 4) {
            Text(ledetekst).font(look.liten).foregroundStyle(rod ? look.feil : look.dempet)
            Group {
                if hemmelig { SecureField("", text: $verdi) } else { TextField("", text: $verdi) }
            }
            .textFieldStyle(.roundedBorder)
            .modifier(Fokus(binding: fokus, id: fokusId))
            .font(look.brod)
            .controlSize(.large)
            .overlay(RoundedRectangle(cornerRadius: 6, style: .continuous).strokeBorder(look.feil, lineWidth: rod ? 1.5 : 0))
            if let feil, !feil.isEmpty { Text(feil).font(look.liten).foregroundStyle(look.feil).fixedSize(horizontal: false, vertical: true) }
        }
    }
}
