using System.Text.Json.Nodes;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;

namespace Ekorn;

/// «Lagring»: where the encrypted copies of the locked years lie, and the key to them.
public sealed partial class MainWindow
{
    private string? way;                                   // the way of adding a place, being filled in
    private string code = "", country = "NO";
    private readonly Dictionary<string, string> s3 = new();
    private string? keyOnClipboard;                        // to clear it again, if it is still there
    private bool keyCopied;
    private string ringCheckedFor = "";
    private bool inRing;
    private string? fromRing;                             // the key the Credential Manager has for a missing file

    private UIElement Lagring()
    {
        var l = Side;
        var page = Ui.Stack(16);
        page.Children.Add(Ui.H1(l.S("tittel")));
        page.Children.Add(Big(Ui.Para(l.S("sammendrag"))));
        if (l.Maybe("minst") is { } least) page.Children.Add(Ui.Para(least, "EkornDim"));
        if (Ui.Note(l?["melding"]) is { } m) page.Children.Add(m);
        CheckRing(l?["noekkel"]);

        // Who can read the copies, when the owner has not approved the list: every key, and the
        // button that opens the dialog where the owner writes that it has been seen.
        if (l?["mottakere"] is { } readers)
        {
            var s = Ui.Stack(10, Ui.H3(readers.S("tittel")), Ui.Para(readers.S("tekst")));
            foreach (var k in readers.Strings("nokler"))
            {
                var line = Ui.Text(k);
                line.FontFamily = new Microsoft.UI.Xaml.Media.FontFamily("Consolas");
                line.IsTextSelectionEnabled = true;
                s.Children.Add(line);
            }
            s.Children.Add(Ui.Buttons(Ui.Button(readers.S("knapp"), () => Run("lager_godkjenn"), accent: true)));
            page.Children.Add(Ui.Card(s, 18));
        }

        if (l?["steg"] is { } st)
        {
            var s = Ui.Stack(10, Ui.Small(st.S("overskrift")), Ui.H3(st.S("tittel")), Ui.Para(st.S("setning")));
            if (st?["knapp"] is { } k)
            {
                var value = k.S("verdi");
                Action go = st.S("id") switch
                {
                    "proev" => () => Run("lager_proev", Args(("navn", value))),
                    "forste_kopi" => () => Run("lager_sikre", Args(("aar", int.TryParse(value, out var y) ? y : 0))),
                    _ => () => { },
                };
                var b = Ui.Button(k.S("knapp"), go, accent: true);
                b.IsEnabled = State.Maybe("jobb") is null;
                s.Children.Add(Ui.Buttons(b));
            }
            if (st.S("id") == "velg_sted") s.Children.Add(Ways(l!));
            page.Children.Add(Ui.Card(s, 20));
        }

        if (l?["sted"] is { } sted) page.Children.Add(OpenPlace(sted));

        var key = l?["noekkel"];
        if (key.B("finnes"))
        {
            var s = Ui.Stack(10, Ui.H3(key.S("ta_vare")), Ui.Para(key.S("ta_vare_tekst")));
            s.Children.Add(Ui.Buttons(
                Ui.Button(key.S("ark"), () => Run("lager_ark", null, async r => { if (r.B("ok") && r["result"].Maybe("fil") is { } f) await OpenFile(f); })),
                Ui.Button(key.S("kopier"), CopyKey)));
            if (keyCopied) s.Children.Add(Ui.Para(key.S("kopiert"), "EkornSuccess"));
            if (inRing) s.Children.Add(Ui.Small(key.S("i_ringen")));
            page.Children.Add(Ui.Card(s, 18));
        }
        else if (fromRing is not null)
        {
            var back = fromRing;
            page.Children.Add(Ui.Card(Ui.Stack(10, Ui.H3(key.S("fra_ringen_tittel")), Ui.Para(key.S("fra_ringen_tekst")),
                Ui.Buttons(Ui.Button(key.S("hent_fra_ringen"), () => Run("lager_legg_tilbake", Args(("tekst", back))), accent: true))), 18));
        }

        var places = l.A("steder").ToList();
        if (places.Count > 0)
        {
            var s = Ui.Stack(12, Ui.H3(l.S("steder_tittel")));
            foreach (var p in places) s.Children.Add(Place(l!, p));
            var check = Ui.Button(l.S("kontroller"), () => Run("lager_kontroller"));
            check.IsEnabled = State.Maybe("jobb") is null;
            s.Children.Add(Ui.Buttons(check));
            page.Children.Add(Ui.Card(s, 18));
        }

        if (l?["arbeidskopi"] is { } work)
        {
            var on = work.B("paa");
            var b = Ui.Button(work.S("knapp"), () => Run("lager_arbeidskopi", Args(("tekst", on ? "av" : "paa"))));
            b.IsEnabled = State.Maybe("jobb") is null;
            page.Children.Add(Ui.Card(Ui.Stack(10, Ui.H3(work.S("tittel")), Ui.Para(work.S("tekst")), Ui.Buttons(b)), 18));
        }

        var years = l.A("aar").ToList();
        if (years.Count > 0)
        {
            var s = Ui.Stack(10, Ui.H3(l.S("aar_tittel")));
            foreach (var y in years)
            {
                var g = new Grid { ColumnSpacing = 12 };
                g.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(60) });
                g.ColumnDefinitions.Add(new ColumnDefinition());
                g.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
                var yr = Ui.Label(y.I("aar").ToString());
                g.Children.Add(yr);
                var t = Ui.Text(y.S("tekst"));
                Grid.SetColumn(t, 1); g.Children.Add(t);
                if (y.B("kan_hentes"))
                {
                    var year = y.I("aar");
                    var b = Ui.Button(l.S("hent"), () => Run("lager_hent", Args(("aar", year))));
                    Grid.SetColumn(b, 2); g.Children.Add(b);
                }
                s.Children.Add(g);
            }
            page.Children.Add(Ui.Card(s, 18));
        }

        var warnings = l.Strings("advarsler").ToList();
        if (warnings.Count > 0)
            page.Children.Add(Ui.Bar(string.Join("\n\n", warnings), InfoBarSeverity.Warning, l.S("merk_tittel")));

        if (l?["steg"] is null)
            page.Children.Add(Ui.Card(Ui.Stack(10, Ui.H3(l.S("legg_til_tittel")), Ways(l!)), 18));
        return page;
    }

    private static TextBlock Big(TextBlock t) { t.LineHeight = 0; t.FontSize = Math.Round(Ui.Base * Ui.Scale * Ui.Scale); t.FontWeight = Microsoft.UI.Text.FontWeights.SemiBold; return t; }

    private UIElement Place(JsonNode l, JsonNode p)
    {
        var name = p.S("navn");
        var g = new Grid { ColumnSpacing = 12 };
        g.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        g.ColumnDefinitions.Add(new ColumnDefinition());
        g.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        var dot = Ui.Dot(p.S("farge"), 12);
        dot.VerticalAlignment = VerticalAlignment.Top; dot.Margin = new Thickness(0, 6, 0, 0);
        ToolTipService.SetToolTip(dot, p.S("farge_hjelp"));
        g.Children.Add(dot);
        var title = Ui.Text(name, null, Ui.Base);
        title.FontWeight = Microsoft.UI.Text.FontWeights.SemiBold;
        var words = Ui.Stack(2, title, Ui.Small(p.S("under")));
        Grid.SetColumn(words, 1); g.Children.Add(words);
        var tryIt = Ui.Button(l.S("proev"), () => Run("lager_proev", Args(("navn", name))));
        tryIt.IsEnabled = State.Maybe("jobb") is null;
        var remove = new Button { Content = Ui.Icon("\uE74D", 14), Padding = new Thickness(8, 6, 8, 6) };
        ToolTipService.SetToolTip(remove, l.S("fjern_hjelp"));
        remove.Click += (_, _) => Run("lager_fjern", Args(("navn", name)));
        var buttons = Ui.Row(6, tryIt, remove);
        buttons.VerticalAlignment = VerticalAlignment.Top;
        Grid.SetColumn(buttons, 2); g.Children.Add(buttons);
        return g;
    }

    /// The ways of adding a place: a code, a folder or S3, each with its own small form.
    private UIElement Ways(JsonNode l)
    {
        var f = l["skjema"];
        var s = Ui.Stack(10);
        if (way is null)
        {
            foreach (var m in l.A("maater"))
            {
                var id = m.S("id");
                var adresse = m.S("adresse");
                var title = Ui.Text(m.S("tittel"), null, Ui.Base, false);
                title.FontWeight = Microsoft.UI.Text.FontWeights.SemiBold;
                var b = new Button
                {
                    Content = Ui.Stack(2, title, Ui.Small(m.S("under"))),
                    HorizontalAlignment = HorizontalAlignment.Stretch, HorizontalContentAlignment = HorizontalAlignment.Left, Padding = new Thickness(14, 10, 14, 10),
                };
                b.Click += (_, _) =>
                {
                    if (id == "standard") Run("lager_spoer", Args(("adresse", adresse)));
                    else { way = id; local++; Render(); }
                };
                s.Children.Add(b);
            }
            if (l.Maybe("maater_hjelp") is { } help) s.Children.Add(Ui.Small(help));
            return s;
        }

        s.Children.Add(Ui.Link(f.S("tilbake"), () => { way = null; Run("lager_glem"); local++; Render(); }));
        var countries = f.A("land").ToList();
        ComboBox Countries()
        {
            var c = new ComboBox { MinWidth = 200, FontSize = Ui.Base };
            foreach (var x in countries) c.Items.Add(x.S("navn"));
            c.SelectedIndex = Math.Max(0, countries.FindIndex(x => x.S("land") == country));
            c.SelectionChanged += (_, _) => { if (c.SelectedIndex >= 0) country = countries[c.SelectedIndex].S("land"); };
            return c;
        }
        switch (way)
        {
            case "kode":
                s.Children.Add(Ui.Para(f.S("kode")));
                var box = new PasswordBox { Password = code, MaxWidth = 480, HorizontalAlignment = HorizontalAlignment.Left, MinWidth = 320 };
                box.PasswordChanged += (_, _) => code = box.Password;
                s.Children.Add(box);
                s.Children.Add(Ui.Buttons(Ui.Button(f.S("kode_knapp"), () => { var t = code.Trim(); code = ""; Run("lager_invitasjon", Args(("tekst", t)), r => { if (r.B("ok")) { way = null; local++; Render(); } }); }, accent: true)));
                break;
            case "mappe":
                s.Children.Add(Ui.Para(f.S("mappe")));
                var label = Ui.Text(f.S("mappe_land"), null, Ui.Base, false);
                label.VerticalAlignment = VerticalAlignment.Center;
                s.Children.Add(Ui.Row(12, label, Countries()));
                s.Children.Add(Ui.Buttons(Ui.Button(f.S("mappe_knapp"), async () =>
                {
                    if (await PickFolder() is { } p) Run("lager_mappe", Args(("path", p), ("land", country)), r => { if (r.B("ok")) { way = null; local++; Render(); } });
                }, accent: true)));
                break;
            case "s3":
                s.Children.Add(Ui.Label(f.S("s3_tittel")));
                s.Children.Add(Ui.Para(f.S("s3_tekst")));
                foreach (var field in f.A("s3_felt"))
                {
                    var id = field.S("id");
                    s3.TryGetValue(id, out var now);
                    if (field.B("hemmelig"))
                    {
                        var p = new PasswordBox { Header = field.S("ledetekst"), Password = now ?? "", MaxWidth = 480, HorizontalAlignment = HorizontalAlignment.Left, MinWidth = 320 };
                        p.PasswordChanged += (_, _) => s3[id] = p.Password;
                        s.Children.Add(p);
                    }
                    else
                    {
                        var t = new TextBox { Header = field.S("ledetekst"), Text = now ?? "", MaxWidth = 480, HorizontalAlignment = HorizontalAlignment.Left, MinWidth = 320 };
                        t.TextChanged += (_, _) => s3[id] = t.Text;
                        s.Children.Add(t);
                    }
                }
                var land = Ui.Text(f.S("s3_land"), null, Ui.Base, false);
                land.VerticalAlignment = VerticalAlignment.Center;
                s.Children.Add(Ui.Row(12, land, Countries()));
                s.Children.Add(Ui.Buttons(Ui.Button(f.S("s3_knapp"), () =>
                {
                    var fields = new JsonObject();
                    foreach (var (k, v) in s3) fields[k] = v.Trim();
                    Run("lager_s3", Args(("felt", fields), ("land", country)), r => { if (r.B("ok")) { way = null; s3.Clear(); local++; Render(); } });
                }, accent: true)));
                break;
        }
        return s;
    }

    /// An open place has said who it is: take a place there, or hear that it is full.
    private UIElement OpenPlace(JsonNode sted)
    {
        var s = Ui.Stack(10, Ui.Label(sted.S("linje")));
        foreach (var t in sted.Strings("forklaring")) s.Children.Add(Ui.Para(t));
        var adresse = sted.S("adresse");
        if (sted.B("aapent")) s.Children.Add(Ui.Buttons(Ui.Button(sted.S("knapp"), () => Run("lager_ta_plass", Args(("adresse", adresse))), accent: true)));
        else if (sted.Maybe("fullt") is { } full) s.Children.Add(Ui.Bar(full, InfoBarSeverity.Error));
        return Ui.Card(s, 18);
    }

    /// The key goes into the Credential Manager when «Lagring» is opened, and a key file that is
    /// gone can be put back from it.
    private void CheckRing(JsonNode? key)
    {
        var folder = State["mappe"].S("path");
        var savnet = key.Strings("savnet").ToList();
        var mark = folder + "|" + key.B("finnes") + "|" + string.Join(",", savnet);
        if (mark == ringCheckedFor) return;
        ringCheckedFor = mark;
        inRing = false;
        fromRing = null;
        if (key.B("finnes"))
        {
            core.Send("lager_noekkel", null, r =>
            {
                if (!r.B("ok") || r["result"] is not { } k) return;
                var offentlig = k.S("offentlig");
                var innhold = k.S("innhold");
                inRing = Nokkelring.Get(offentlig) == innhold || Nokkelring.Put(offentlig, innhold, k.S("navn"));
                local++;
                Render();
            });
        }
        else
        {
            fromRing = savnet.Select(Nokkelring.Get).FirstOrDefault(k => k is not null);
        }
    }

    private void CopyKey()
    {
        core.Send("lager_noekkel", null, r =>
        {
            if (!r.B("ok") || r["result"] is not { } k) { Handle(r); return; }
            var innhold = k.S("innhold");
            Copy(innhold);
            keyOnClipboard = innhold;
            keyCopied = true;
            local++;
            Render();
            var timer = DispatcherQueue.CreateTimer();
            timer.Interval = TimeSpan.FromMinutes(1);
            timer.IsRepeating = false;
            timer.Tick += (_, _) => { ClearKey(); keyCopied = false; local++; Render(); };
            timer.Start();
        });
    }

    /// Takes the key off the clipboard, if it is still the key that lies there.
    private async void ClearKey()
    {
        if (keyOnClipboard is not { } key) return;
        keyOnClipboard = null;
        try
        {
            var content = Windows.ApplicationModel.DataTransfer.Clipboard.GetContent();
            if (content.Contains(Windows.ApplicationModel.DataTransfer.StandardDataFormats.Text) && await content.GetTextAsync() == key)
                Windows.ApplicationModel.DataTransfer.Clipboard.Clear();
        }
        catch (Exception) { }
    }

    private void Lagring_Leave()
    {
        ClearKey();
        keyCopied = false;
        way = null;
    }
}
