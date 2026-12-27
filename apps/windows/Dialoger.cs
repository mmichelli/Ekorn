using System.Text.Json.Nodes;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;

namespace Ekorn;

/// The dialogs: what the owner sees before a step.  A dialog changes nothing; the command in
/// `dialog.cmd` is sent only when the owner answers yes.
public sealed partial class MainWindow
{
    private readonly SemaphoreSlim oneDialog = new(1, 1);
    private ContentDialog? openDialog;
    private bool dialogOpen => openDialog is not null;

    private ContentDialog NewDialog(string title, object content, string? primary = null, string? close = null, double width = 560)
    {
        var d = new ContentDialog
        {
            Title = title, Content = content, PrimaryButtonText = primary ?? "", CloseButtonText = close ?? "",
            DefaultButton = primary is null ? ContentDialogButton.Close : ContentDialogButton.Primary,
            RequestedTheme = Root.ActualTheme,
        };
        d.Resources["ContentDialogMaxWidth"] = width + 48;
        if (content is FrameworkElement fe) fe.Width = width;
        return d;
    }

    private async Task<ContentDialogResult> ShowAsync(ContentDialog d)
    {
        await oneDialog.WaitAsync();
        try
        {
            // The first state can come before the window is on screen.
            while (Root.XamlRoot is null || !Root.IsLoaded) await Task.Delay(100);
            d.XamlRoot = Root.XamlRoot;
            openDialog = d;
            return await d.ShowAsync();
        }
        catch (Exception e) { App.Note(e); return ContentDialogResult.None; }
        finally { openDialog = null; oneDialog.Release(); }
    }

    private void CloseDialog() => openDialog?.Hide();

    private Task ShowMessage(string title, string text, string close) => ShowAsync(NewDialog(title, Scrolling(Ui.Para(text)), close: close));

    private static ScrollViewer Scrolling(UIElement e) => new() { Content = e, MaxHeight = 560, Padding = new Thickness(0, 0, 12, 0) };

    private async Task ShowDialog(JsonNode d)
    {
        var hva = d.S("hva");
        var year = d.I("aar");
        // The lock, production, the keys, new places for the copies and the assistant's
        // answers: the owner types what `skrives` says, as before a submission.
        if (hva != "send" && d["skrives"] is not null)
        {
            await SendDialog(d);
            return;
        }
        switch (hva)
        {
            case "protokoll" or "tallgrunnlag":
            {
                var box = new TextBox { PlaceholderText = d.S("felt"), Header = d.S("felt") };
                var dialog = NewDialog(d.S("tittel"), Ui.Stack(14, Ui.Para(d.S("tekst")), box), d.S("knapp"), d.S("avbryt"));
                dialog.IsPrimaryButtonEnabled = false;
                dialog.Opened += (_, _) => box.Focus(FocusState.Programmatic);
                box.TextChanged += (_, _) => dialog.IsPrimaryButtonEnabled = box.Text.Trim().Length > 0;
                box.KeyDown += (_, e) => { if (e.Key == Windows.System.VirtualKey.Enter && dialog.IsPrimaryButtonEnabled) { e.Handled = true; dialog.Hide(); Reply(box.Text); } };
                if (await ShowAsync(dialog) == ContentDialogResult.Primary) Reply(box.Text);
                void Reply(string text) => Run(d.S("cmd"), Args(("aar", year), (d.S("svarfelt"), text.Trim())));
                break;
            }
            case "merknader":
            {
                var list = Ui.Stack(14);
                ContentDialog? dialog = null;
                foreach (var m in d.A("merknader"))
                {
                    var head = Ui.Text($"{m.S("nr")}. {m.S("overskrift")}", null, Ui.Base);
                    head.FontWeight = Microsoft.UI.Text.FontWeights.SemiBold;
                    var one = Ui.Stack(6, head, Ui.Para(m.S("tekst")));
                    if (m?["ta_tilbake"] is { } back)
                    {
                        var svar = back.S("svar");
                        one.Children.Add(Ui.Buttons(Ui.Button(back.S("knapp"), () => { dialog?.Hide(); Run("merknad_ta_tilbake", Args(("aar", year), ("svar", svar))); }, help: back.S("hjelp"))));
                    }
                    list.Children.Add(Ui.Card(one, 14));
                }
                dialog = NewDialog(d.S("tittel"), Scrolling(list), close: d.S("lukk"), width: 640);
                await ShowAsync(dialog);
                break;
            }
            case "brev":
            {
                var buttons = Ui.Stack(8);
                string? picked = null;
                ContentDialog? dialog = null;
                foreach (var v in d.A("valg"))
                {
                    var id = v.S("hva");
                    var b = Ui.Button(v.S("knapp"), () => { picked = id; dialog?.Hide(); });
                    b.HorizontalAlignment = HorizontalAlignment.Stretch;
                    buttons.Children.Add(b);
                }
                dialog = NewDialog(d.S("tittel"), Ui.Stack(14, Ui.Para(d.S("tekst")), buttons), close: d.S("avbryt"));
                await ShowAsync(dialog);
                if (picked is not null) Run("brev", Args(("hva", picked)), r => { if (r.B("ok") && r["result"] is { } res) _ = ShowMessage(res.S("tittel"), res.S("tekst"), res.S("lukk")); });
                break;
            }
            case "bytt_selskap":
            {
                var list = Ui.Stack(8, Ui.Para(d.S("tekst")));
                foreach (var m in d.A("mapper")) list.Children.Add(FolderButton(m));
                string? other = null;
                ContentDialog? dialog = null;
                list.Children.Add(Gap(Ui.Button(d.S("velg"), () => { other = ""; dialog?.Hide(); }), 6));
                dialog = NewDialog(d.S("tittel"), Scrolling(list), close: d.S("avbryt"));
                await ShowAsync(dialog);
                if (other is not null && await PickFolder() is { } p) Run("open", Args(("path", p)));
                break;
            }
            case "send":
                await SendDialog(d);
                break;
            case "skjema":
                await Skjema(d);
                break;
            case "innstillinger":
                await Settings(d);
                break;
            case "kalender":
                Calendar();
                break;
        }
    }

    private Style DangerStyle()
    {
        var s = new Style(typeof(Button)) { BasedOn = Ui.St("AccentButtonStyle") };
        s.Setters.Add(new Setter(Control.BackgroundProperty, new Microsoft.UI.Xaml.Media.SolidColorBrush(Theme.Rgb(0xC42B1C))));
        s.Setters.Add(new Setter(Control.BorderBrushProperty, new Microsoft.UI.Xaml.Media.SolidColorBrush(Theme.Rgb(0xC42B1C))));
        s.Setters.Add(new Setter(Control.ForegroundProperty, new Microsoft.UI.Xaml.Media.SolidColorBrush(Microsoft.UI.Colors.White)));
        return s;
    }

    /// The last check before something goes to the authorities, or before anything else the
    /// owner must type (`skrives`): the button stays off until the owner has typed exactly
    /// that, and what the owner typed is sent with `cmd` and `args`.
    private async Task SendDialog(JsonNode d)
    {
        var must = d.S("skrives").Replace(" ", "").ToLowerInvariant();
        var box = new TextBox { Header = d.S("felt"), PlaceholderText = d.S("felt") };
        var dialog = NewDialog(d.S("tittel"), Ui.Stack(14, Scrolling(Ui.Para(d.S("tekst"))), box), d.S("knapp"), d.S("avbryt"));
        dialog.IsPrimaryButtonEnabled = false;
        dialog.DefaultButton = ContentDialogButton.Close;
        if (d.B("ekte")) dialog.PrimaryButtonStyle = DangerStyle();
        box.TextChanged += (_, _) => dialog.IsPrimaryButtonEnabled = box.Text.Replace(" ", "").ToLowerInvariant() == must && must.Length > 0;
        if (await ShowAsync(dialog) != ContentDialogResult.Primary) return;
        var args = d["args"]?.DeepClone() as JsonObject ?? new JsonObject();
        args[d.S("svarfelt") is { Length: > 0 } f ? f : "bekreftelse"] = box.Text;
        Run(d.S("cmd"), args);
    }

    private void Calendar()
    {
        Run("kalender", null, async r =>
        {
            if (!r.B("ok") || r["result"] is not { } res) return;
            var file = res.S("fil");
            var dialog = NewDialog(res.S("tittel"), Scrolling(Ui.Para(res.S("tekst"))), res.S("aapne"), res.S("lukk"));
            if (await ShowAsync(dialog) == ContentDialogResult.Primary && !await OpenFile(file))
                await ShowMessage(res.S("tittel"), res.S("aapnet_ikke"), res.S("lukk"));
        });
    }

    /// Everything that can be done now, to search: Ctrl+Shift+P.
    private async Task Palette()
    {
        if (dialogOpen) return;
        var all = State.A("kommandoer").Where(k => Usable(k)).ToList();
        var box = new AutoSuggestBox { PlaceholderText = Text("kommandoer.sok"), QueryIcon = new SymbolIcon(Symbol.Find) };
        var list = new ListView { SelectionMode = ListViewSelectionMode.Single, MaxHeight = 420, IsItemClickEnabled = true };
        JsonNode? picked = null;
        ContentDialog? dialog = null;
        void Fill(string q)
        {
            list.Items.Clear();
            foreach (var k in all.Where(k => q.Length == 0 || k.S("navn").Contains(q, StringComparison.CurrentCultureIgnoreCase)))
            {
                var g = new Grid { ColumnSpacing = 12, Tag = k };
                g.ColumnDefinitions.Add(new ColumnDefinition());
                g.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
                g.Children.Add(Ui.Text(k.S("navn"), null, Ui.Base, false));
                if (k.Maybe("tast") is { } t) { var key = Ui.Small(Keys.Display(t)); Grid.SetColumn(key, 1); g.Children.Add(key); }
                list.Items.Add(new ListViewItem { Content = g, Tag = k, HorizontalContentAlignment = HorizontalAlignment.Stretch });
            }
            if (list.Items.Count > 0) list.SelectedIndex = 0;
        }
        Fill("");
        box.TextChanged += (_, _) => Fill(box.Text.Trim());
        box.QuerySubmitted += (_, _) => { if (list.SelectedItem is ListViewItem i) { picked = (JsonNode)i.Tag; dialog?.Hide(); } };
        box.KeyDown += (_, e) =>
        {
            if (e.Key == Windows.System.VirtualKey.Down && list.SelectedIndex < list.Items.Count - 1) { list.SelectedIndex++; e.Handled = true; }
            if (e.Key == Windows.System.VirtualKey.Up && list.SelectedIndex > 0) { list.SelectedIndex--; e.Handled = true; }
        };
        list.ItemClick += (_, e) => { picked = (e.ClickedItem as ListViewItem)?.Tag as JsonNode ?? ((e.ClickedItem as Grid)?.Tag as JsonNode); dialog?.Hide(); };
        dialog = NewDialog(Text("kommandoer.tittel"), Ui.Stack(10, box, list), close: Text("felles.avbryt"), width: 560);
        dialog.Opened += (_, _) => box.Focus(FocusState.Programmatic);
        await ShowAsync(dialog);
        if (picked is null) return;
        if (picked["aar"] is JsonValue) Run("knapp", Args(("knapp", picked.S("id")), ("aar", picked.I("aar"))));
        else Act(picked.S("id"));
    }

    /// What cannot be done where the owner stands is left out, such as answering without a question.
    private bool Usable(JsonNode k) => k.S("id") switch
    {
        "svar" => Screen == "veiviser" && Side?["innhold"].S("slag") is "spoersmaal" or "ferdig",
        "angre" => Screen == "veiviser" && Side?["innhold"]?["angre"] is not null,
        "oversikt" => Screen != "oversikt",
        "kommandoer" => false,
        _ => true,
    };
}
