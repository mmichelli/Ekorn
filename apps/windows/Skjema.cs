using System.Text.Json.Nodes;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;

namespace Ekorn;

/// The company in a form, and the settings.
public sealed partial class MainWindow
{
    private Action<string, JsonNode>? skjemaJob;   // the open form hears its search and fetches

    private void SkjemaJobDone(string job, JsonNode e) => skjemaJob?.Invoke(job, e);

    /// A field: the box it is typed in, and the line under it where what is wrong stands.
    private sealed class FormField(string id, Control box, TextBlock fault)
    {
        public string Id { get; } = id;
        public Control Box { get; } = box;
        public TextBlock Fault { get; } = fault;
        public bool Faulty { get; private set; }
        public string Value => Box switch { TextBox t => t.Text, PasswordBox p => p.Password, _ => "" };
        public void Set(string v) { if (Box is TextBox t) t.Text = v; else if (Box is PasswordBox p) p.Password = v; }

        /// Marks the field and shows the messages, or takes the mark away.
        public void Show(IReadOnlyCollection<string> messages)
        {
            Mark(messages.Count > 0);
            Fault.Text = string.Join("\n", messages);
            Fault.Visibility = messages.Count > 0 ? Visibility.Visible : Visibility.Collapsed;
        }

        public void Mark(bool on)
        {
            Faulty = on;
            if (on) Box.BorderBrush = (Microsoft.UI.Xaml.Media.Brush)Application.Current.Resources["SystemFillColorCriticalBrush"];
            else Box.ClearValue(Control.BorderBrushProperty);
        }
    }

    /// A row in a list (a shareholder or a holding): a card with a title, the fields and a
    /// button that removes it.
    private sealed class FormRow(Border card, TextBlock title, List<FormField> fields)
    {
        public Border Card { get; } = card;
        public TextBlock Title { get; } = title;
        public List<FormField> Fields { get; } = fields;
        public JsonObject Values() { var o = new JsonObject(); foreach (var f in Fields) o[f.Id] = f.Value; return o; }
    }

    private async Task Skjema(JsonNode d)
    {
        var fields = new List<FormField>();
        var owners = new List<FormRow>();
        var posts = new List<FormRow>();
        var ownerPanel = Ui.Stack(12);
        var postPanel = Ui.Stack(12);
        TextBlock Line(string style) { var t = Ui.Small("", style); t.Visibility = Visibility.Collapsed; return t; }
        var ownerFaults = Line("EkornError");
        var postFaults = Line("EkornError");
        var balance = Line("EkornDim");
        var fetched = Line("EkornDim");
        var note = new InfoBar { IsOpen = false, Severity = InfoBarSeverity.Error, IsClosable = false };
        var timer = DispatcherQueue.CreateTimer();
        timer.Interval = TimeSpan.FromMilliseconds(350);
        timer.IsRepeating = false;
        var scroll = new ScrollViewer { MaxHeight = 560, Padding = new Thickness(0, 0, 16, 0) };

        void Say(TextBlock t, string text, string style)
        {
            t.Text = text;
            t.Style = Ui.St(style);
            t.Visibility = text.Length > 0 ? Visibility.Visible : Visibility.Collapsed;
        }
        JsonObject Fields() { var o = new JsonObject(); foreach (var f in fields) o[f.Id] = f.Value; return o; }
        JsonArray Rows(List<FormRow> rows) => new(rows.Select(r => (JsonNode)r.Values()).ToArray());
        JsonObject Form(params (string Key, JsonNode? Value)[] more) =>
            Args(more.Concat(new (string, JsonNode?)[] { ("felt", Fields()), ("aksjonaerer", Rows(owners)), ("poster", Rows(posts)) }).ToArray());
        void Fill(JsonNode? got)
        {
            if (got is not JsonObject o) return;
            foreach (var (id, v) in o)
                if (fields.Find(f => f.Id == id) is { } f && v is JsonValue jv && jv.TryGetValue<string>(out var s)) f.Set(s);
        }
        // Dim when it adds up, a warning when it does not. It does not stop the saving.
        void Balance(JsonNode? b) { if (b is not null) Say(balance, b.S("tekst"), b.B("gaar_opp") ? "EkornDim" : "EkornWarning"); }

        // Every fault under the field it belongs to; the bar on top is one line. Gives whether
        // anything stops the saving.
        bool Mark(JsonNode res)
        {
            var faults = res.A("feil").ToList();
            List<string> At(string id) => faults.Where(f => f.S("id") == id).Select(f => f.S("tekst")).Distinct().ToList();
            List<string> InGroup(string g) => faults.Where(f => f.S("gruppe") == g).Select(f => f.S("tekst")).Distinct().ToList();
            foreach (var f in fields) f.Show(At(f.Id));
            for (var i = 0; i < owners.Count; i++)
                foreach (var f in owners[i].Fields) f.Show(At($"aksjonaer.{i}.{f.Id}"));
            // The holdings have no number in the faults: the field is marked in each, the message stands under the list.
            foreach (var r in posts)
                foreach (var f in r.Fields) f.Mark(faults.Any(e => e.S("id") == $"eierpost.{f.Id}"));
            Say(postFaults, string.Join("\n", InGroup("eierposter")), "EkornError");
            Say(ownerFaults, string.Join("\n", InGroup("aksjonaerer")), "EkornError");
            note.Message = res.S("melding");
            note.IsOpen = res.Maybe("melding") is not null;
            Balance(res["balanse"]);
            return faults.Count > 0;
        }
        // While typing: the sum always, and the faults again only once they are shown, so a
        // field that is put right loses its mark at once.
        bool Marked() => note.IsOpen || fields.Concat(owners.SelectMany(r => r.Fields)).Any(f => f.Fault.Visibility == Visibility.Visible)
            || ownerFaults.Visibility == Visibility.Visible || postFaults.Visibility == Visibility.Visible;
        void Check() => core.Send("skjema_sjekk", Form(), r =>
        {
            if (!r.B("ok") || r["result"] is not { } res) return;
            if (Marked()) Mark(res); else Balance(res["balanse"]);
        });
        timer.Tick += (_, _) => Check();
        void Changed() { timer.Stop(); timer.Start(); }

        FormField Field(JsonNode f, string? header = null)
        {
            Control c;
            if (f.S("slag") == "hemmelig")
            {
                // The national identity number: not shown while it is typed, and never logged.
                var p = new PasswordBox { Header = header ?? f.S("ledetekst") };
                p.PasswordChanged += (_, _) => Changed();
                c = p;
            }
            else
            {
                var t = new TextBox { Header = header ?? f.S("ledetekst") };
                var scope = f.S("slag") switch
                {
                    "tall" => Microsoft.UI.Xaml.Input.InputScopeNameValue.Number,
                    "epost" => Microsoft.UI.Xaml.Input.InputScopeNameValue.EmailSmtpAddress,
                    _ => Microsoft.UI.Xaml.Input.InputScopeNameValue.Default,
                };
                if (scope != Microsoft.UI.Xaml.Input.InputScopeNameValue.Default)
                    t.InputScope = new Microsoft.UI.Xaml.Input.InputScope { Names = { new Microsoft.UI.Xaml.Input.InputScopeName(scope) } };
                t.TextChanged += (_, _) => Changed();
                c = t;
            }
            return new FormField(f.S("id"), c, Line("EkornError"));
        }
        StackPanel Place(FormField f) => Ui.Stack(4, f.Box, f.Fault);

        // --- the lists: shareholders and the shares the company owns ---
        var ownerTitles = d.Strings("aksjonaer_titler").ToList();
        var postTitles = d.Strings("post_titler").ToList();
        static string Title(List<string> titles, int i) => i < titles.Count ? titles[i] : $"{i + 1}";
        void Number()
        {
            for (var i = 0; i < owners.Count; i++) owners[i].Title.Text = Title(ownerTitles, i);
            for (var i = 0; i < posts.Count; i++) posts[i].Title.Text = Title(postTitles, i);
        }
        void AddRow(bool owner, JsonNode? values = null, bool fnrSaved = false)
        {
            var (rows, panel) = owner ? (owners, ownerPanel) : (posts, postPanel);
            var title = Ui.Label(Title(owner ? ownerTitles : postTitles, rows.Count));
            title.VerticalAlignment = VerticalAlignment.Center;
            var head = new Grid();
            head.ColumnDefinitions.Add(new ColumnDefinition());
            head.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
            head.Children.Add(title);
            var block = Ui.Stack(8, head);
            var list = new List<FormField>();
            foreach (var fd in d.A(owner ? "aksjonaerfelt" : "postfelt"))
            {
                var f = Field(fd, fd.S("id") == "fodselsnummer" && fnrSaved ? d.S("fnr_lagret_ledetekst") : null);
                if (values?[f.Id] is JsonValue v && v.TryGetValue<string>(out var s)) f.Set(s);
                list.Add(f);
                block.Children.Add(Place(f));
            }
            var row = new FormRow(Ui.Card(block, 14), title, list);
            var remove = Ui.Link(d.S("fjern"), () =>
            {
                rows.Remove(row);
                panel.Children.Remove(row.Card);
                Number();
                Changed();
            });
            remove.VerticalAlignment = VerticalAlignment.Center;
            Grid.SetColumn(remove, 1); head.Children.Add(remove);
            rows.Add(row);
            panel.Children.Add(row.Card);
        }

        // --- finding the company in Brønnøysundregistrene ---
        var search = new TextBox { PlaceholderText = d.S("sokefelt"), MinWidth = 320 };
        var status = Line("EkornDim");
        var hits = Ui.Stack(6);
        void Search()
        {
            hits.Children.Clear();
            core.Send("skjema_sok", Args(("tekst", search.Text.Trim())), r =>
                Say(status, r.B("ok") ? r["result"].S("status") : r.S("error"), r.B("ok") ? "EkornDim" : "EkornError"));
        }
        search.KeyDown += (_, e) => { if (e.Key == Windows.System.VirtualKey.Enter) { e.Handled = true; Search(); } };
        var find = Ui.Stack(8, Ui.H3(d.S("finn_tittel")), Ui.Small(d.S("finn_beskrivelse")),
            Ui.Row(8, search, Ui.Button(d.S("sok"), Search)), status, hits);

        // --- the opening balance from the last filed annual accounts: only the organisation number goes out ---
        Button fetch = null!;
        void FetchAccounts()
        {
            core.Send("skjema_regnskap", Form(("org_nummer", fields.Find(f => f.Id == "org_nummer")?.Value ?? "")), r =>
            {
                if (r.B("ok")) { Say(fetched, r["result"].S("status"), "EkornDim"); fetch.IsEnabled = false; }
                else Say(fetched, r.S("error"), "EkornError");
            });
        }
        fetch = Ui.Button(d.S("hent_regnskap"), FetchAccounts);

        skjemaJob = (job, e) =>
        {
            if (job == "skjema_sok")
            {
                hits.Children.Clear();
                if (!e.B("ok")) { Say(status, e.S("error"), "EkornError"); return; }
                Say(status, e["result"].S("status"), "EkornDim");
                foreach (var t in e["result"].A("treff"))
                {
                    var org = t.S("org_nummer");
                    var name = t.S("navn");
                    var head = Ui.Text(name, null, Ui.Base, false);
                    head.FontWeight = Microsoft.UI.Text.FontWeights.SemiBold;
                    var g = new Grid { ColumnSpacing = 12 };
                    g.ColumnDefinitions.Add(new ColumnDefinition());
                    g.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
                    g.Children.Add(Ui.Stack(2, head, Ui.Small($"{org} · {t.S("under")}")));
                    var pick = Ui.Button(d.S("velg"), () => core.Send("skjema_hent", Form(("org_nummer", org), ("navn", name)), r =>
                    {
                        if (r.B("ok")) Say(status, r["result"].S("status"), "EkornDim");
                    }));
                    pick.VerticalAlignment = VerticalAlignment.Center;
                    Grid.SetColumn(pick, 1); g.Children.Add(pick);
                    hits.Children.Add(Ui.Card(g, 10));
                }
            }
            else if (job == "skjema_hent")
            {
                if (!e.B("ok")) { Say(status, e.S("error"), "EkornError"); return; }
                var res = e["result"];
                Fill(res?["felt"]);
                hits.Children.Clear();
                Say(status, res.S("linje"), res.B("merk") ? "EkornWarning" : "EkornDim");
                Balance(res?["balanse"]);
            }
            else if (job == "skjema_regnskap")
            {
                fetch.IsEnabled = true;
                // The answer stands under the button: bring it into view.
                fetched.DispatcherQueue.TryEnqueue(() => fetched.StartBringIntoView());
                if (!e.B("ok")) { Say(fetched, e.S("error"), "EkornError"); return; }
                var res = e["result"];
                Fill(res?["felt"]);
                // What the accounts cannot spread over the fields stands under the line, as things to check.
                var check = res.Strings("sjekk").ToList();
                Say(fetched, string.Join("\n", check.Select(c => $"•  {c}").Prepend(res.S("linje"))), check.Count > 0 ? "EkornWarning" : "EkornDim");
                Balance(res?["balanse"]);
            }
        };

        // --- the groups: the company, the shareholders and the opening balance ---
        var form = Ui.Stack(18, Ui.Card(find, 14));
        var groups = new Dictionary<string, StackPanel>();
        foreach (var g in d.A("grupper"))
        {
            var group = Ui.Stack(10, Ui.H3(g.S("tittel")));
            groups[g.S("id")] = group;
            if (g.Maybe("beskrivelse") is { } about) group.Children.Add(Ui.Small(about));
            if (g.S("id") == "balanse")
            {
                // Filed before, the balance comes with one button: it stands over the fields, not after them.
                group.Children.Add(Ui.Buttons(fetch));
                group.Children.Add(Ui.Small(d.S("hent_regnskap_hjelp")));
                group.Children.Add(fetched);
            }
            foreach (var fd in g.A("felt"))
            {
                var f = Field(fd);
                fields.Add(f);
                group.Children.Add(Place(f));
            }
            switch (g.S("id"))
            {
                case "aksjonaerer":
                    group.Children.Add(ownerPanel);
                    group.Children.Add(ownerFaults);
                    group.Children.Add(Ui.Buttons(Ui.Button(d.S("ny_aksjonaer"), () => { AddRow(true); Changed(); })));
                    break;
                case "balanse":
                    // The sum stands right under the numbers.
                    group.Children.Add(balance);
                    break;
            }
            form.Children.Add(group);
        }
        groups["eierposter"] = Ui.Stack(10, Ui.H3(d.S("poster_tittel")), Ui.Small(d.S("poster_beskrivelse")), postPanel, postFaults,
            Ui.Buttons(Ui.Button(d.S("ny_post"), () => { AddRow(false); Changed(); })));
        form.Children.Add(groups["eierposter"]);

        // Opened again to finish the opening balance: what is saved stands in the fields, without the ID numbers.
        if (d["lagret"] is JsonObject saved)
        {
            Fill(saved["felt"]);
            var fnr = saved.A("fnr_lagret").Select(n => n is JsonValue v && v.TryGetValue<bool>(out var b) && b).ToList();
            var i = 0;
            foreach (var a in saved.A("aksjonaerer")) { AddRow(true, a, i < fnr.Count && fnr[i]); i++; }
            foreach (var p in saved.A("poster")) AddRow(false, p);
        }
        // A new form has room for the first shareholder.
        if (owners.Count == 0) AddRow(true);
        Balance(d["balanse"]);

        // What is typed is not thrown away without asking: Esc and Cancel show this line first.
        // It and what stops the saving stand over the form, in view wherever the owner has scrolled.
        var leaving = false;
        var leave = new InfoBar { IsOpen = false, IsClosable = false, Severity = InfoBarSeverity.Warning, Title = d.S("forkast_tittel") };
        scroll.Content = form;
        var dialog = NewDialog(d.S("tittel"), Ui.Stack(10, leave, note, scroll), d.S("lagre"), d.S("avbryt"), width: 680);
        leave.Content = Gap(Ui.Buttons(Ui.Button(d.S("forkast"), () => { leaving = true; dialog.Hide(); }), Ui.Button(d.S("fortsett"), () => leave.IsOpen = false)), 4);
        string Typed() => string.Join("\n", fields.Concat(owners.Concat(posts).SelectMany(r => r.Fields)).Select(f => f.Value));
        var before = Typed();
        dialog.Closing += (_, e) =>
        {
            if (leaving || e.Result == ContentDialogResult.Primary || Typed() == before) return;
            e.Cancel = true;
            leave.IsOpen = true;
        };
        var template = false;
        // The long "only the template" choice is a link under the form, not a third button.
        form.Children.Add(Ui.Link(d.S("bare_malen"), () => { template = true; leaving = true; dialog.Hide(); }));

        // The cursor in the topmost field that is marked.
        void ToFirstFault()
        {
            var first = fields.Concat(owners.Concat(posts).SelectMany(r => r.Fields)).Where(f => f.Faulty)
                .MinBy(f => f.Box.TransformToVisual(form).TransformPoint(new Windows.Foundation.Point(0, 0)).Y);
            first?.Box.Focus(FocusState.Programmatic);
            first?.Box.StartBringIntoView(new BringIntoViewOptions { AnimationDesired = !Motion.Still, VerticalAlignmentRatio = 0.3 });
        }

        // Faults stop the saving and stand at their fields; an opening balance that does not add up does not.
        async Task<bool> Save()
        {
            var chk = await core.Ask("skjema_sjekk", Form());
            if (chk.B("ok") && chk["result"] is { } res && Mark(res)) { ToFirstFault(); return false; }
            var r = await core.Ask("skjema_lagre", Form());
            if (r.B("ok")) return true;
            note.Message = r.S("error");
            note.IsOpen = true;
            return false;
        }
        dialog.PrimaryButtonClick += async (_, args) =>
        {
            var wait = args.GetDeferral();
            args.Cancel = !await Save();
            wait.Complete();
        };
        // Screenshot hooks: EKORN_SKJEMA_VIS=<group> scrolls to a group, EKORN_SKJEMA_LAGRE
        // presses Save once the form is open, and EKORN_SKJEMA_REGNSKAP fetches the annual accounts.
        // Only with the helper built for screenshots, never in the app that is handed out.
        dialog.Opened += async (_, _) =>
        {
            if (!State.B("proeve")) return;
            if (Environment.GetEnvironmentVariable("EKORN_SKJEMA_REGNSKAP") is { Length: > 0 }) FetchAccounts();
            if (Environment.GetEnvironmentVariable("EKORN_SKJEMA_LAGRE") is { Length: > 0 } && await Save()) { leaving = true; dialog.Hide(); return; }
            if (Environment.GetEnvironmentVariable("EKORN_SKJEMA_VIS") is { Length: > 0 } gid && groups.TryGetValue(gid, out var to))
            {
                await Task.Delay(300);   // once the form is laid out
                scroll.ChangeView(null, to.TransformToVisual(form).TransformPoint(new Windows.Foundation.Point(0, 0)).Y, null, true);
            }
        };
        try { await ShowAsync(dialog); }
        finally { skjemaJob = null; timer.Stop(); }
        if (template) Run("lag_selskap");
    }

    private async Task Settings(JsonNode d)
    {
        var hide = d.Strings("hide").ToList();
        var note = new InfoBar { IsOpen = false, Severity = InfoBarSeverity.Error, IsClosable = true };
        void Change(string felt, JsonNode? value) => core.Send("innstillinger", Args(("endring", new JsonObject { [felt] = value })), r =>
        {
            note.IsOpen = !r.B("ok");
            note.Message = r.S("error");
        });

        var form = Ui.Stack(22, note);
        foreach (var g in d.A("grupper"))
        {
            var group = Ui.Stack(12);
            if (g.Maybe("tittel") is { } title) group.Children.Add(Ui.H3(title));
            if (g.Maybe("beskrivelse") is { } about) group.Children.Add(Ui.Small(about));
            foreach (var f in g.A("felt"))
            {
                var felt = f.S("felt");
                var label = Ui.Text(f.S("navn"), null, Ui.Base, false);
                var words = Ui.Stack(2, label);
                if (f.Maybe("hjelp") is { } help) words.Children.Add(Ui.Small(help));
                FrameworkElement control;
                switch (f.S("slag"))
                {
                    case "valg":
                    {
                        var c = new ComboBox { MinWidth = 200 };
                        var options = f.A("valg").ToList();
                        foreach (var o in options) c.Items.Add(o.S("navn"));
                        c.SelectedIndex = options.FindIndex(o => o.S("verdi") == f.S("verdi"));
                        c.SelectionChanged += (_, _) => { if (c.SelectedIndex >= 0) Change(felt, options[c.SelectedIndex].S("verdi")); };
                        control = c;
                        break;
                    }
                    case "tall":
                    {
                        var n = new NumberBox
                        {
                            Minimum = f.D("minst"), Maximum = f.D("mest"), SmallChange = f.D("steg"), LargeChange = f.D("steg") * 5, Value = f.D("verdi"),
                            SpinButtonPlacementMode = NumberBoxSpinButtonPlacementMode.Inline, MinWidth = 160,
                            NumberFormatter = new Windows.Globalization.NumberFormatting.DecimalFormatter { FractionDigits = f.D("steg") < 1 ? 2 : 0, IntegerDigits = 1 },
                        };
                        n.ValueChanged += (_, e) => { if (!double.IsNaN(e.NewValue) && e.NewValue != e.OldValue) Change(felt, e.NewValue); };
                        control = n;
                        break;
                    }
                    case "bryter":
                    {
                        var t = new ToggleSwitch { IsOn = f.B("verdi"), OnContent = "", OffContent = "", MinWidth = 0 };
                        var skjul = f.Maybe("skjul");
                        t.Toggled += (_, _) =>
                        {
                            if (skjul is null) { Change(felt, t.IsOn); return; }
                            hide.Remove(skjul);
                            if (!t.IsOn) hide.Add(skjul);
                            Change("hide", new JsonArray(hide.Select(h => (JsonNode)JsonValue.Create(h)!).ToArray()));
                        };
                        control = t;
                        break;
                    }
                    default:
                    {
                        var t = new TextBox { Text = f.S("verdi"), MinWidth = 200 };
                        var was = t.Text;
                        void Commit() { if (t.Text != was) { was = t.Text; Change(felt, t.Text.Trim()); } }
                        t.LostFocus += (_, _) => Commit();
                        t.KeyDown += (_, e) => { if (e.Key == Windows.System.VirtualKey.Enter) { e.Handled = true; Commit(); } };
                        control = t;
                        break;
                    }
                }
                control.VerticalAlignment = VerticalAlignment.Center;
                var row = new Grid { ColumnSpacing = 16 };
                row.ColumnDefinitions.Add(new ColumnDefinition());
                row.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
                row.Children.Add(words);
                Grid.SetColumn(control, 1); row.Children.Add(control);
                group.Children.Add(Ui.Card(row, 14));
            }
            if (g?["fil"] is { } fil)
            {
                var path = fil.S("path");
                var open = Ui.Button(fil.S("aapne"), () => core.Send("look_fil", null, async r => { if (r.B("ok")) await OpenFile(r["result"].Maybe("fil") ?? path); }));
                var name = Ui.Text(fil.S("navn"), null, Ui.Base, false);
                var row = new Grid { ColumnSpacing = 16 };
                row.ColumnDefinitions.Add(new ColumnDefinition());
                row.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
                var pathText = Ui.Small(path);
                pathText.FontFamily = Ui.Mono;
                row.Children.Add(Ui.Stack(2, name, pathText));
                open.VerticalAlignment = VerticalAlignment.Center;
                Grid.SetColumn(open, 1); row.Children.Add(open);
                group.Children.Add(Ui.Card(row, 14));
                if (fil.Maybe("forklaring") is { } why) group.Children.Add(Ui.Small(why));
                if (fil.Maybe("terminal") is { } term) group.Children.Add(Ui.Small(term));
            }
            form.Children.Add(group);
        }
        var dialog = NewDialog(d.S("tittel"), new ScrollViewer { Content = form, MaxHeight = 620, Padding = new Thickness(0, 0, 16, 0) }, close: d.Maybe("lukk") ?? "OK", width: 640);
        await ShowAsync(dialog);
    }
}
