using System.Text.Json.Nodes;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;

namespace Ekorn;

/// The overview: the company, what to do first, and a card for each year, newest first.
public sealed partial class MainWindow
{
    private UIElement Oversikt()
    {
        var o = State["oversikt"];
        var page = Ui.Stack(16);
        page.Children.Add(Ui.H1(o.S("tittel")));
        page.Children.Add(Ui.Para(o.S("undertittel"), "EkornDim"));
        if (o?["laast_endret"] is { } changed)
            page.Children.Add(Ui.Bar(string.Join("\n", changed.Strings("funn")), InfoBarSeverity.Error, changed.S("tittel")));
        foreach (var t in o.A("tilbud"))
        {
            var id = t.S("id");
            var year = t.I("aar");
            var b = Ui.Button(t.S("knapp"), () =>
            {
                if (id == "begynn") Show("veiviser", year);
                else Run("dialog", Args(("hva", "skjema")), r => { if (r.B("ok")) _ = ShowDialog(r["result"]!); });
            }, accent: t.B("framhevet"), key: t.B("framhevet") ? KeyOf("neste") : null);
            page.Children.Add(Ui.Card(Ui.Stack(12, Ui.Para(t.S("tekst")), b)));
        }
        if (Ui.Note(o?["startmelding"]) is { } sm) page.Children.Add(sm);
        var years = o.A("aar").ToList();
        if (years.Count > 0)
        {
            page.Children.Add(Gap(Ui.Label(o.S("aar_tittel")), 8));
            foreach (var k in years) page.Children.Add(YearCard(k));
        }
        if (o.Maybe("bunntekst") is { } foot) page.Children.Add(Gap(Ui.Small(foot), 12));
        return page;
    }

    private UIElement YearCard(JsonNode k)
    {
        var year = k.I("aar");
        var card = Ui.Stack(14);

        var head = new Grid();
        head.ColumnDefinitions.Add(new ColumnDefinition());
        head.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        head.Children.Add(Ui.H2(year.ToString()));
        var badge = Ui.Badge(k["merke"].S("tekst"), k["merke"].S("klasse"));
        Grid.SetColumn(badge, 1); head.Children.Add(badge);
        card.Children.Add(head);

        // The answer to the last step stands on the row with its button, or under the list when
        // that row is gone. A new answer is scrolled into view.
        var rows = k.A("rader").ToList();
        var said = rows.Select(r => r["melding"]).Append(k["melding"]).FirstOrDefault(m => m is not null).S("tekst");
        var news = Became($"{year}/svar", said, said) && said.Length > 0;
        for (var i = 0; i < rows.Count; i++)
        {
            card.Children.Add(StepRow(k, rows[i], i == rows.Count - 1, news));
        }
        if (Answered(k["melding"], news) is { } m) card.Children.Add(m);
        var whole = Ui.Card(card, 22);
        // The badge is only green on a locked year.
        return Became($"{year}/laas", k["merke"].S("klasse"), "success") ? Motion.Ring(whole) : whole;
    }

    private static InfoBar? Answered(JsonNode? m, bool news)
    {
        var bar = Ui.Note(m);
        if (bar is not null && news) bar.Loaded += (_, _) => bar.StartBringIntoView(new BringIntoViewOptions { AnimationDesired = !Motion.Still });
        return bar;
    }

    /// One step on the card: ✓ done, ● next, ○ waiting, with what it says and its buttons.
    private UIElement StepRow(JsonNode kort, JsonNode r, bool last, bool news)
    {
        var year = kort.I("aar");
        var g = new Grid { ColumnSpacing = 14 };
        g.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(22) });
        g.ColumnDefinitions.Add(new ColumnDefinition());

        var sign = r.S("tegn");
        var mark = new Grid { Width = 22, Height = 22, VerticalAlignment = VerticalAlignment.Top, Margin = new Thickness(0, 1, 0, 0) };
        var dot = Ui.Dot(sign switch { "gjort" => "success", "naa" => "accent", _ => "dim" }, 20);
        mark.Children.Add(dot);
        if (sign == "gjort")
        {
            var tick = Ui.Icon("\uE73E", 11);
            tick.Foreground = new Microsoft.UI.Xaml.Media.SolidColorBrush(Microsoft.UI.Colors.White);
            tick.HorizontalAlignment = HorizontalAlignment.Center; tick.VerticalAlignment = VerticalAlignment.Center;
            mark.Children.Add(tick);
        }
        if (Became($"{year}/{r.S("id")}", sign, "gjort")) Motion.Pop(mark);
        ToolTipService.SetToolTip(mark, r.S("tegn_hjelp"));
        g.Children.Add(mark);

        var body = Ui.Stack(8);
        var title = Ui.Text(r.S("tittel"), sign == "venter" ? "EkornDim" : "EkornPlain", Ui.Base, false);
        title.FontWeight = sign == "naa" ? Microsoft.UI.Text.FontWeights.SemiBold : Microsoft.UI.Text.FontWeights.Normal;
        if (sign == "naa") title.FontSize = Math.Round(Ui.Base * 1.07);
        body.Children.Add(title);
        if (r.Maybe("neste") is { } next)
            body.Children.Add(Ui.Well(Ui.Stack(4, Ui.Small(Text("oversikt.neste_her"), "EkornAccent"), Ui.Para(next)), "EkornNext"));
        if (r.Maybe("under") is { } under)
            body.Children.Add(r.B("under_dempet") ? Ui.Small(under) : Ui.Para(under));

        var buttons = new List<UIElement>();
        if (r.Maybe("merknader") is { } notes)
            buttons.Add(Ui.Button(notes, () => Run("knapp", Args(("knapp", "merknader"), ("aar", year))), accent: true));
        foreach (var b in r.A("knapper"))
        {
            var id = b.S("id");
            var accent = b.B("framhevet");
            buttons.Add(Ui.Button(b.S("navn"), () => Run("knapp", Args(("knapp", id), ("aar", year))), accent: accent, help: b.S("hjelp"), key: accent && kort.B("tast") ? KeyOf("neste") : null));
        }
        if (buttons.Count > 0) body.Children.Add(Ui.Buttons(buttons.ToArray()));
        if (Answered(r["melding"], news) is { } said) body.Children.Add(said);

        // What belongs to a step but is not a step's own button: the accountant's package and
        // answer, and the encrypted copy of a locked year.
        if (r.S("id") == "regnskapsforer" && kort["regnskapsforer"] is { } rf) body.Children.Add(Accountant(year, rf));
        if (r.S("id") == "kopi" && kort["sikring"] is { } sk) body.Children.Add(BackUp(year, sk));

        Grid.SetColumn(body, 1); g.Children.Add(body);
        if (!last) g.Margin = new Thickness(0, 0, 0, Ui.Px(4));
        return g;
    }

    private UIElement Accountant(int year, JsonNode rf)
    {
        var s = Ui.Stack(8);
        foreach (var l in rf.A("linjer")) s.Children.Add(Ui.Para(l.S("tekst"), l.B("advarsel") ? "EkornWarning" : null));
        var buttons = new List<UIElement>();
        if (rf["pakke"] is { } p)
            buttons.Add(Ui.Button(p.S("knapp"), async () => { if (await PickFolder() is { } f) Run("regnskapsforer_pakke", Args(("aar", year), ("path", f))); }, help: p.S("hjelp")));
        if (rf["svar"] is { } a)
            buttons.Add(Ui.Button(a.S("knapp"), async () => { if (await PickFile(".yaml", ".yml") is { } f) Run("regnskapsforer_svar", Args(("aar", year), ("path", f))); }, help: a.S("hjelp")));
        if (buttons.Count > 0) s.Children.Add(Ui.Buttons(buttons.ToArray()));
        return s;
    }

    private UIElement BackUp(int year, JsonNode sk)
    {
        if (!sk.B("nokkel"))
            return Ui.Buttons(Ui.Button(sk.S("lag_nokkel"), () => Run("ny_nokkel", Args(("aar", year))), accent: true));
        var s = Ui.Stack(8);
        var buttons = new List<UIElement>
        {
            Ui.Button(sk.S("velg_mappe"), async () => { if (await PickFolder() is { } f) Run("sikremappe", Args(("path", f))); }, accent: sk.Maybe("mappe") is null),
        };
        if (sk.Maybe("mappe") is not null) buttons.Add(Ui.Button(sk.S("sikre"), () => Run("sikre", Args(("aar", year))), accent: true));
        s.Children.Add(Ui.Buttons(buttons.ToArray()));
        if (sk.Maybe("legges") is { } where) s.Children.Add(Ui.Small(where));
        return s;
    }
}
