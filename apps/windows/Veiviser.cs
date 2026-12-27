using System.Text.Json.Nodes;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;

namespace Ekorn;

/// The guide: one question at a time, from the bank file to the written accounts.
public sealed partial class MainWindow
{
    // What is typed and chosen in the question on screen, kept while the state is drawn again.
    private readonly Dictionary<string, string> chosen = new();      // question → choice
    private readonly Dictionary<string, string> typed = new();       // question/choice/field → text
    private readonly Dictionary<string, string> answerError = new(); // question → why the answer was not saved
    private bool? doneOpen;
    // For the motion: the question last shown, how far the bar had come, and the answer just picked.
    private string shownQuestion = "";
    private double shownDone;
    private string justPicked = "";
    private string justRefused = "";   // the question whose answer was just turned down
    private bool byPointer, undoing;

    private UIElement Veiviser()
    {
        var v = Side;
        var page = Ui.Stack(16);
        page.Children.Add(Ui.H1(v.S("tittel")));
        page.Children.Add(Ui.Text(v.S("undertittel"), "EkornDim"));
        if (v?["framdrift"] is { } f && f.I("alt") > 0)
        {
            var share = (double)f.I("gjort") / f.I("alt");
            page.Children.Add(Motion.Glide(new ProgressBar { Maximum = 1, Value = share, Margin = new Thickness(0, 0, 0, 4) }, shownDone));
            shownDone = share;
        }
        if (Receipt(v?["kvittering"]) is { } k) page.Children.Add(k);

        var c = v?["innhold"];
        switch (c.S("slag"))
        {
            case "laast":
                page.Children.Add(Ui.Bar(c.S("tekst"), InfoBarSeverity.Informational, c.S("tittel")));
                break;
            case "kan_ikke_starte":
                page.Children.Add(Ui.Bar(c.S("feil"), InfoBarSeverity.Error, c.S("tittel")));
                break;
            case "bank":
            case "megler":
                // The bank file, or the broker file when the year cannot go on without it.
                var command = c.S("slag") == "megler" ? "veiviser_megler" : "veiviser_bank";
                var file = Ui.Stack(12,
                    Ui.H3(c.S("tittel")), Ui.Para(c.S("tekst")), Ui.Small(c.S("lokalt")),
                    Ui.Button(c.S("knapp"), async () => { if (await PickFile(".csv", ".txt") is { } p) Run(command, Args(("aar", Year), ("path", p))); }, accent: true));
                if (c?["ta_tilbake"] is { } undoFile) file.Children.Add(Undo(undoFile));
                page.Children.Add(Ui.Card(file));
                break;
            case "utenfor":
                // The way on is the accountant, with what Ekorn has worked out so far.
                var out_ = Ui.Stack(12, Ui.H3(c.S("tittel")), Ui.Para(c.S("grunn")),
                    Ui.Button(c?["gjennomgang"].S("knapp") ?? "", () => Show("gjennomgang", Year), accent: true, help: c?["gjennomgang"].S("hjelp")));
                if (c?["ta_tilbake"] is { } back) out_.Children.Add(Undo(back));
                page.Children.Add(Ui.Card(out_));
                break;
            case "spoersmaal":
                // The next question comes from the right, and one that is undone comes back from the left.
                var name = $"{Year}/{c.S("id")}";
                var question = Question(c!, shownQuestion != name);
                if (shownQuestion.Length > 0 && shownQuestion != name) Motion.SlideIn(question, undoing ? -40 : 40);
                shownQuestion = name;
                page.Children.Add(question);
                break;
            case "ferdig":
                page.Children.Add(Finished(c!));
                break;
        }

        if (v?["ferdige"] is { } done) page.Children.Add(Done(done));
        return page;
    }

    /// The receipt for an answer: one quiet line, so the question below is not pushed down.  An
    /// error stands in its frame.
    private static UIElement? Receipt(JsonNode? m)
    {
        if (m.B("feil")) return Ui.Note(m);
        if (m.Maybe("tekst") is not { } text) return null;
        var line = Ui.Small("✓  " + text);
        Microsoft.UI.Xaml.Automation.AutomationProperties.SetLiveSetting(line, Microsoft.UI.Xaml.Automation.Peers.AutomationLiveSetting.Polite);
        return line;
    }

    private Button Undo(JsonNode a, bool accent = false)
    {
        var svar = a["svar"]?.DeepClone();
        return Ui.Button(a.S("knapp"), () => Run("veiviser_angre", Args(("aar", Year), ("svar", svar))), accent: accent, help: a.S("hjelp"));
    }

    /// Puts the keyboard on an answer without moving the page.
    private static void FocusQuietly(RadioButton radio)
    {
        var still = true;
        radio.BringIntoViewRequested += (_, e) => e.Handled = still;
        radio.Loaded += (_, _) => radio.DispatcherQueue.TryEnqueue(Microsoft.UI.Dispatching.DispatcherQueuePriority.Low, () =>
        {
            radio.Focus(FocusState.Programmatic);
            still = false;
        });
    }

    private FrameworkElement Question(JsonNode q, bool fresh)
    {
        var id = q.S("id");
        var s = Ui.Stack(14);
        s.Children.Add(Ui.H2(q.S("tittel")));
        s.Children.Add(Ui.Para(q.S("tekst")));
        foreach (var h in q.Strings("hjelp")) s.Children.Add(Ui.Para(h, "EkornDim"));
        if (q.Maybe("lov") is { } law) s.Children.Add(Ui.Small(law));
        if (q.Maybe("feil") is { } fault) s.Children.Add(Ui.Bar(fault, InfoBarSeverity.Error));
        answerError.TryGetValue(id, out var why);

        var choices = Ui.Stack(10);
        chosen.TryGetValue(id, out var picked);
        foreach (var v in q.A("valg"))
        {
            var vid = v.S("id");
            var head = Ui.Text(v.S("tekst"), null, Ui.Base, false);
            head.FontWeight = Microsoft.UI.Text.FontWeights.SemiBold;
            var words = Ui.Stack(4, head);
            if (v.Maybe("forklaring") is { } why2) words.Children.Add(Ui.Para(why2, "EkornDim"));
            if (v.Maybe("utenfor") is { } outside) words.Children.Add(Ui.Para(outside, "EkornWarning"));
            if (v.Maybe("sperret") is { } blocked) words.Children.Add(Ui.Para(blocked, "EkornWarning"));
            var radio = new RadioButton { GroupName = "valg-" + id, Content = words, IsChecked = picked == vid, IsEnabled = v.Maybe("sperret") is null, HorizontalAlignment = HorizontalAlignment.Stretch };
            void Pick()
            {
                if (chosen.TryGetValue(id, out var now) && now == vid) return;
                answerError.Remove(id);
                chosen[id] = vid; justPicked = vid; local++; Render();
            }
            radio.Checked += (_, _) => Pick();
            // The keyboard stands on the first answer of a new question, and stays on the one just picked.
            if (radio.IsEnabled && (fresh || justPicked == vid && !byPointer)) { FocusQuietly(radio); fresh = false; }
            var box = Ui.Stack(10, radio);
            if (picked == vid)
            {
                var fields = Ui.Stack(10);
                fields.Margin = new Thickness(30, 0, 0, 0);
                foreach (var f in v.A("felt")) fields.Children.Add(Field(id, vid, f));
                if (fields.Children.Count > 0) box.Children.Add(fields);
                if (fields.Children.Count > 0 && justPicked == vid) Unfold(fields);
                // Why the answer could not be used, where it is put right.
                if (why is not null)
                {
                    var bar = Ui.Bar(why, InfoBarSeverity.Error);
                    bar.Margin = new Thickness(30, 0, 0, 0);
                    box.Children.Add(bar);
                    if (justRefused == id) bar.Loaded += (_, _) => DispatcherQueue.TryEnqueue(Microsoft.UI.Dispatching.DispatcherQueuePriority.Low, () =>
                    {
                        FirstBox(fields)?.Focus(FocusState.Programmatic);
                        bar.StartBringIntoView(new BringIntoViewOptions { AnimationDesired = !Motion.Still });
                    });
                }
            }
            var card = Ui.Card(box, 14);
            if (picked == vid) card.Style = Ui.St("EkornCardChosen");
            // The whole card chooses, not only the text.
            if (radio.IsEnabled)
            {
                card.AddHandler(UIElement.PointerPressedEvent, new Microsoft.UI.Xaml.Input.PointerEventHandler((_, _) => byPointer = radio.IsChecked != true), true);
                card.Tapped += (_, _) => Pick();
            }
            choices.Children.Add(card);
        }
        justPicked = ""; justRefused = ""; byPointer = false;
        s.Children.Add(choices);

        var answer = Ui.Button(q.S("svar"), Answer, accent: true, help: q.S("svar_hjelp"), key: KeyOf("svar"));
        answer.IsEnabled = picked is not null;
        var buttons = new List<UIElement> { answer };
        if (q?["angre"] is { } a) buttons.Add(Undo(a));
        s.Children.Add(Ui.Buttons(buttons.ToArray()));
        if (q.Maybe("lagres") is { } saved) s.Children.Add(Ui.Small(saved));
        return s;
    }

    private UIElement Field(string q, string choice, JsonNode f)
    {
        var key = $"{q}/{choice}/{f.S("id")}";
        typed.TryGetValue(key, out var now);
        var label = Ui.Text(f.S("ledetekst"), null, Ui.Base, false);
        if (f.S("slag") == "valg")
        {
            var combo = new ComboBox { MinWidth = 280, FontSize = Ui.Base };
            var options = f.A("alternativer").ToList();
            foreach (var o in options) combo.Items.Add(o.S("tekst"));
            combo.SelectedIndex = options.FindIndex(o => o.S("id") == now);
            combo.SelectionChanged += (_, _) => { if (combo.SelectedIndex >= 0) typed[key] = options[combo.SelectedIndex].S("id"); };
            return Ui.Stack(6, label, combo);
        }
        var box = new TextBox { Text = now ?? "", MaxWidth = 360, HorizontalAlignment = HorizontalAlignment.Left, MinWidth = 240, FontSize = Ui.Base };
        if (f.S("slag") == "belop") box.InputScope = new Microsoft.UI.Xaml.Input.InputScope { Names = { new Microsoft.UI.Xaml.Input.InputScopeName(Microsoft.UI.Xaml.Input.InputScopeNameValue.Number) } };
        if (f.S("slag") == "tekst") { box.MaxWidth = 560; box.HorizontalAlignment = HorizontalAlignment.Stretch; }
        box.TextChanged += (_, _) => typed[key] = box.Text;
        box.KeyDown += (_, e) => { if (e.Key == Windows.System.VirtualKey.Enter) { e.Handled = true; Answer(); } };
        return Ui.Stack(6, label, box);
    }

    /// The fields of the answer just picked slide out and come into view.  The cursor goes to the
    /// first one after a click, not while the arrow keys move between the answers.
    private void Unfold(StackPanel fields)
    {
        var focus = byPointer;
        Motion.SlideIn(fields, 0, -10, 180);
        fields.Loaded += (_, _) => DispatcherQueue.TryEnqueue(Microsoft.UI.Dispatching.DispatcherQueuePriority.Low, () =>
        {
            fields.StartBringIntoView(new BringIntoViewOptions { AnimationDesired = !Motion.Still });
            if (focus) FirstBox(fields)?.Focus(FocusState.Programmatic);
        });
    }

    private static TextBox? FirstBox(StackPanel fields) => fields.Children.OfType<StackPanel>().SelectMany(f => f.Children).OfType<TextBox>().FirstOrDefault();

    /// Sends the answer to the question on screen.  An answer that cannot be used is not saved,
    /// and the form stays as it was with the reason on the answer chosen.
    private void Answer()
    {
        var q = Side?["innhold"];
        if (q.S("slag") == "ferdig" && q?["skriv"] is { } w) { Write(w); return; }
        if (q.S("slag") != "spoersmaal") return;
        var id = q.S("id");
        if (!chosen.TryGetValue(id, out var choice)) return;
        var fields = new JsonObject();
        foreach (var f in q.A("valg").FirstOrDefault(v => v.S("id") == choice).A("felt"))
            if (typed.TryGetValue($"{id}/{choice}/{f.S("id")}", out var t)) fields[f.S("id")] = t.Trim();
        undoing = false;
        core.Send("veiviser_svar", Args(("aar", Year), ("svar", id), ("valg", choice), ("felt", fields)), r =>
        {
            // The state has already drawn the next question: drawing it again would cut its motion short.
            if (r.B("ok")) { if (answerError.Remove(id)) local++; }
            else { answerError[id] = r.S("error"); justRefused = id; local++; }
            Render();
        });
    }

    private void Write(JsonNode w) => Run("veiviser_skriv", Args(("aar", Year), ("erstatt", w.B("erstatt"))));

    private UIElement Finished(JsonNode c)
    {
        var s = Ui.Stack(14);
        s.Children.Add(Ui.H2(c.S("tittel")));
        s.Children.Add(Ui.Para(c.S("tekst")));

        var table = new Grid { ColumnSpacing = 24, RowSpacing = Ui.Px(6) };
        table.ColumnDefinitions.Add(new ColumnDefinition());
        table.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        var row = 0;
        foreach (var n in c.A("noekkeltall"))
        {
            table.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
            var name = Ui.Text(n.S("navn"));
            var sum = Ui.Text(n.S("belop"));
            sum.HorizontalAlignment = HorizontalAlignment.Right;
            Grid.SetRow(name, row); Grid.SetRow(sum, row); Grid.SetColumn(sum, 1);
            table.Children.Add(name); table.Children.Add(sum);
            row++;
        }
        if (row > 0) s.Children.Add(Ui.Card(table, 16));

        if (c?["merk"] is { } merk) s.Children.Add(Ui.Bar(string.Join("\n\n", merk.Strings("linjer")), InfoBarSeverity.Warning, merk.S("tittel")));
        if (c?["merknader"] is { } notes) s.Children.Add(Ui.Bar(string.Join("\n\n", notes.Strings("linjer")), InfoBarSeverity.Informational, notes.S("tittel")));

        var buttons = new List<UIElement>();
        if (c?["skriv"] is { } w)
        {
            var b = Ui.Button(w.S("knapp"), () => Write(w), accent: true, help: w.S("hjelp"), key: KeyOf("svar"));
            buttons.Add(w.B("erstatt") ? Ui.Danger(b) : b);
        }
        if (c?["til_bilag"] is { } tb) buttons.Add(Ui.Button(tb.S("knapp"), () => Show("bilag", Year), accent: true, help: tb.S("hjelp")));
        if (c?["angre"] is { } a) buttons.Add(Undo(a));
        s.Children.Add(Ui.Buttons(buttons.ToArray()));
        if (c?["skriv"]?.Maybe("advarsel") is { } warn) s.Children.Add(Ui.Para(warn, "EkornError"));

        if (c?["gjenstaar"] is { } left)
        {
            var l = Ui.Stack(6, Ui.H3(left.S("tittel")));
            foreach (var t in left.Strings("linjer")) l.Children.Add(Ui.Para("•  " + t));
            s.Children.Add(l);
        }
        return s;
    }

    private UIElement Done(JsonNode done)
    {
        var list = Ui.Stack(12);
        foreach (var st in done.A("steg"))
        {
            var head = Ui.Text(st.S("tittel"), null, Ui.Base);
            head.FontWeight = Microsoft.UI.Text.FontWeights.SemiBold;
            var one = Ui.Stack(3, head, Ui.Text(st.S("utfall")));
            if (st.Maybe("grunn") is { } why) one.Children.Add(Ui.Small(why));
            if (st.Maybe("flagg") is { } flag) one.Children.Add(Ui.Para(flag, "EkornWarning"));
            if (st?["ta_tilbake"] is { } back) one.Children.Add(Gap(Undo(back), 4));
            list.Children.Add(one);
        }
        var exp = new Expander
        {
            Header = done.S("tittel"), Content = list, IsExpanded = doneOpen ?? done.B("aapen"),
            HorizontalAlignment = HorizontalAlignment.Stretch, HorizontalContentAlignment = HorizontalAlignment.Stretch, Margin = new Thickness(0, 8, 0, 0),
        };
        exp.Expanding += (_, _) => doneOpen = true;
        exp.Collapsed += (_, _) => doneOpen = false;
        return exp;
    }
}
