using System.Runtime.InteropServices;
using System.Text.Json.Nodes;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;

namespace Ekorn;

/// One window: the deadlines in a pane on the left, the page that is open beside it, and the
/// commands along the top.  Everything shown comes from the helper's state; the window keeps
/// only what is on screen (text typed but not sent, a choice ticked).
public sealed partial class MainWindow : Window
{
    private readonly Core core;
    private JsonNode State => core.State;
    private JsonNode? Look => State["utseende"];
    private JsonNode? Side => State["side"];
    private string Screen => State["skjerm"].S("navn");
    private int Year => State["skjerm"].I("aar");

    private readonly Grid titleBar = new() { Height = 48 };
    private readonly TextBlock titleCompany = new() { VerticalAlignment = VerticalAlignment.Center, FontSize = 12, Style = Ui.St("EkornDim"), Margin = new Thickness(10, 0, 0, 0), TextTrimming = TextTrimming.CharacterEllipsis };
    private readonly ProgressRing working = new() { Width = 16, Height = 16, IsActive = false, Visibility = Visibility.Collapsed, Margin = new Thickness(12, 0, 0, 0) };
    private readonly TextBlock workingText = new() { VerticalAlignment = VerticalAlignment.Center, FontSize = 12, Margin = new Thickness(8, 0, 0, 0), Style = Ui.St("EkornDim") };
    private readonly Border pane = new() { Width = 300, Padding = new Thickness(16, 4, 12, 12) };
    private readonly Border layer = new() { Style = Ui.St("EkornLayer"), BorderThickness = new Thickness(1, 1, 0, 0), CornerRadius = new CornerRadius(8, 0, 0, 0) };
    private readonly Grid top = new() { Padding = new Thickness(16, 8, 8, 8), ColumnSpacing = 8 };
    private readonly ScrollViewer scroll = new() { HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled, Padding = new Thickness(28, 8, 28, 40) };
    private readonly StackPanel faults = new() { Spacing = 8, Margin = new Thickness(28, 0, 28, 0) };

    private string rendered = "";
    private string shownScreen = "";
    private int local;              // bumped when something only the window knows changes
    private bool? paneShown;        // the owner's Ctrl+B for this session; null follows look.json
    private bool started;

    [DllImport("user32.dll")] private static extern uint GetDpiForWindow(IntPtr hwnd);

    public MainWindow(Core core)
    {
        this.core = core;
        InitializeComponent();
        SystemBackdrop = new MicaBackdrop();
        var hwnd = WinRT.Interop.WindowNative.GetWindowHandle(this);
        var dpi = Math.Max(GetDpiForWindow(hwnd), 96u) / 96.0;
        var (w, h) = (Look.D("width") is > 400 and var ww ? ww : 1100, Look.D("height") is > 300 and var hh ? hh : 760);
        AppWindow.Resize(new Windows.Graphics.SizeInt32((int)(w * dpi), (int)(h * dpi)));
        var icon = Path.Combine(AppContext.BaseDirectory, "ekorn.ico");
        if (File.Exists(icon)) AppWindow.SetIcon(icon);

        // --- the title bar: the window's own, with the company and a spinner while a job runs ---
        ExtendsContentIntoTitleBar = true;
        AppWindow.TitleBar.PreferredHeightOption = Microsoft.UI.Windowing.TitleBarHeightOption.Tall;
        var mark = new Image { Width = 16, Height = 16, Margin = new Thickness(16, 0, 10, 0), VerticalAlignment = VerticalAlignment.Center };
        if (File.Exists(icon)) mark.Source = new Microsoft.UI.Xaml.Media.Imaging.BitmapImage(new Uri(icon));
        var name = new TextBlock { Text = "Ekorn", VerticalAlignment = VerticalAlignment.Center, FontSize = 12 };
        var titleRow = Ui.Row(0, mark, name, titleCompany, working, workingText);
        titleRow.VerticalAlignment = VerticalAlignment.Center;
        titleBar.Children.Add(titleRow);
        SetTitleBar(titleBar);

        // --- the body: the pane, and the page on its layer ---
        var body = new Grid();
        body.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        body.ColumnDefinitions.Add(new ColumnDefinition());
        body.Children.Add(pane);
        var page = new Grid();
        page.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        page.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        page.RowDefinitions.Add(new RowDefinition());
        page.Children.Add(top);
        Grid.SetRow(faults, 1); page.Children.Add(faults);
        Grid.SetRow(scroll, 2); page.Children.Add(scroll);
        layer.Child = page;
        Grid.SetColumn(layer, 1); body.Children.Add(layer);

        Root.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        Root.RowDefinitions.Add(new RowDefinition());
        Root.Children.Add(titleBar);
        Grid.SetRow(body, 1); Root.Children.Add(body);
        Root.ActualThemeChanged += (_, _) => CaptionColours();
        Root.KeyboardAcceleratorPlacementMode = Microsoft.UI.Xaml.Input.KeyboardAcceleratorPlacementMode.Hidden;

        core.Changed += Render;
        core.JobDone += JobDone;
        core.Gone += () => Fault(Text("felles.stoppet") is { Length: > 0 } t ? t : "ekorn-tjeneste stopped.");
        Closed += (_, _) => { Lagring_Leave(); core.Close(); };
        core.Start();
        Render();
        if (!core.Running) Fault("ekorn-tjeneste.exe was not found next to ekorn-app.exe.");
    }

    /// A text from `tekster`, in the owner's language and words.
    private string Text(string id) => State["tekster"].S(id);

    /// The name of an action from `taster`.
    private string ActionName(string id) => State.A("taster").FirstOrDefault(k => k.S("handling") == id).S("navn");
    private string? KeyOf(string id) => State.A("taster").FirstOrDefault(k => k.S("handling") == id).Maybe("tast");

    private void CaptionColours()
    {
        var dark = Root.ActualTheme == ElementTheme.Dark;
        var tb = AppWindow.TitleBar;
        tb.ButtonBackgroundColor = tb.ButtonInactiveBackgroundColor = Microsoft.UI.Colors.Transparent;
        tb.ButtonForegroundColor = dark ? Microsoft.UI.Colors.White : Microsoft.UI.Colors.Black;
        tb.ButtonHoverBackgroundColor = dark ? Windows.UI.Color.FromArgb(24, 255, 255, 255) : Windows.UI.Color.FromArgb(18, 0, 0, 0);
        tb.ButtonHoverForegroundColor = tb.ButtonForegroundColor;
    }

    // ---------------------------------------------------------------- talking to the helper

    /// Sends a command and handles the reply: a dialog to show, or an error to show when the
    /// state does not already say it.
    private void Run(string cmd, JsonObject? args = null, Action<JsonNode>? then = null)
    {
        if (cmd.StartsWith("veiviser_")) undoing = cmd == "veiviser_angre";
        core.Send(cmd, args, r => { Handle(r); then?.Invoke(r); });
    }

    // What was last shown under a name: only a change the owner just made gets motion.
    private readonly Dictionary<string, string> seen = new();
    private bool Became(string name, string value, string goal)
    {
        var key = State["mappe"].S("path") + "|" + name;
        var changed = seen.TryGetValue(key, out var before) && before != value;
        seen[key] = value;
        return changed && value == goal;
    }

    private void Handle(JsonNode reply)
    {
        if (reply.B("ok"))
        {
            if (reply["result"]?["dialog"] is { } d) _ = ShowDialog(d);
            return;
        }
        Fault(reply.S("error"));
    }

    /// An error the state does not show by itself.  Errors about the protocol are for the one
    /// who writes the app, and are noted, not shown.
    private void Fault(string error)
    {
        if (error.Length == 0) return;
        if (error.StartsWith("Bad request") || error.StartsWith("Unknown ") || error.StartsWith("Missing field")) { App.Note(new Exception(error)); return; }
        if (J.Texts(State).Any(t => t.Contains(error))) return;
        faults.Children.Clear();
        var bar = Ui.Bar(error, InfoBarSeverity.Error, closable: true);
        bar.CloseButtonClick += (_, _) => faults.Children.Clear();
        faults.Children.Add(bar);
    }

    private static JsonObject Args(params (string Key, JsonNode? Value)[] pairs)
    {
        var o = new JsonObject();
        foreach (var (k, v) in pairs) o[k] = v;
        return o;
    }

    private void JobDone(string job, JsonNode e)
    {
        // The open form shows what went wrong with its own search and fetches, where they were asked for.
        if (skjemaJob is not null && job.StartsWith("skjema_")) { SkjemaJobDone(job, e); return; }
        if (!e.B("ok")) { Fault(e.S("error")); return; }
        var result = e["result"];
        // On a new machine the yearly check asks whether the list it found is to be used.
        if (result?["dialog"] is { } d) { _ = ShowDialog(d); return; }
        switch (job)
        {
            case "finn_bilag": _ = ShowFound(result); break;
            case "lager_hent": _ = ShowMessage(result.S("tittel"), result.S("tekst"), result.S("lukk")); break;
        }
    }

    // ---------------------------------------------------------------- the actions with keys

    private void Act(string id)
    {
        switch (id)
        {
            case "neste": Run("neste"); break;
            case "oversikt": if (Screen != "oversikt") Show("oversikt"); break;
            case "logg": Show("logg"); break;
            case "lagring": Show("lagring"); break;
            case "innstillinger": Run("dialog", Args(("hva", "innstillinger")), r => { if (r.B("ok")) _ = ShowDialog(r["result"]!); }); break;
            case "oppdater": Run("state"); break;
            case "frister": paneShown = !PaneShown; local++; Render(); break;
            case "svar": if (Screen == "veiviser") Answer(); break;
            case "angre": if (Screen == "veiviser" && Side?["innhold"]?["angre"] is { } a) Run("veiviser_angre", Args(("aar", Year), ("svar", a["svar"]?.DeepClone()))); break;
            case "kalender": Calendar(); break;
            case "bytt_selskap": Run("dialog", Args(("hva", "bytt_selskap")), r => { if (r.B("ok")) _ = ShowDialog(r["result"]!); }); break;
            case "brev": Run("dialog", Args(("hva", "brev")), r => { if (r.B("ok")) _ = ShowDialog(r["result"]!); }); break;
            case "kommandoer": _ = Palette(); break;
        }
    }

    private void Show(string screen, int year = 0)
    {
        var a = Args(("skjerm", screen));
        if (year != 0) a["aar"] = year;
        Run("vis", a);
    }

    private bool PaneShown => paneShown ?? (Look?["sidebar"] is null || Look.B("sidebar"));

    private string keysFor = "";
    private void Accelerators()
    {
        var key = State["taster"]?.ToJsonString() ?? "";
        if (key == keysFor) return;
        keysFor = key;
        Root.KeyboardAccelerators.Clear();
        foreach (var k in State.A("taster"))
        {
            if (k.Maybe("tast") is not { } tast || Keys.Parse(tast) is not { } acc) continue;
            var id = k.S("handling");
            acc.Invoked += (_, e) =>
            {
                // Esc and Ctrl+Z belong to a text field that is being written in.
                if (id is "oversikt" or "angre" && Microsoft.UI.Xaml.Input.FocusManager.GetFocusedElement(Root.XamlRoot) is TextBox) return;
                if (dialogOpen && id != "svar") return;
                e.Handled = true;
                Act(id);
            };
            Root.KeyboardAccelerators.Add(acc);
        }
    }

    // ---------------------------------------------------------------- drawing

    private void Render()
    {
        if (core.State["sprak"] is null) return;
        var key = core.State.ToJsonString() + "|" + local;
        if (key == rendered) return;
        rendered = key;
        WearLook();
        Accelerators();

        var mappe = State["mappe"];
        titleCompany.Text = mappe is null ? "" : mappe.S("selskap");
        Title = mappe is null ? "Ekorn" : $"{mappe.S("selskap")} – Ekorn";
        var job = State.Maybe("jobb");
        working.IsActive = job is not null;
        working.Visibility = job is null ? Visibility.Collapsed : Visibility.Visible;

        pane.Visibility = mappe is not null && PaneShown ? Visibility.Visible : Visibility.Collapsed;
        layer.CornerRadius = pane.Visibility == Visibility.Visible ? new CornerRadius(8, 0, 0, 0) : new CornerRadius(0);
        layer.BorderThickness = pane.Visibility == Visibility.Visible ? new Thickness(1, 1, 0, 0) : new Thickness(0, 1, 0, 0);
        if (mappe is not null) pane.Child = Sidebar();
        top.Children.Clear();
        top.ColumnDefinitions.Clear();
        if (mappe is not null) TopBar();

        var screen = mappe is null ? "velkommen" : Screen + ":" + Year;
        var same = screen == shownScreen;
        if (!same) { faults.Children.Clear(); if (shownScreen.StartsWith("lagring")) Lagring_Leave(); }
        var offset = same ? scroll.VerticalOffset : 0;
        shownScreen = screen;

        UIElement content = mappe is null ? Welcome() : Screen switch
        {
            "veiviser" => Veiviser(),
            "bilag" => Bilag(),
            "gjennomgang" or "logg" => Document(),
            "send" => SendPage(),
            "lagring" => Lagring(),
            _ => Oversikt(),
        };
        var column = new Grid { MaxWidth = Math.Max(Look.D("column"), 420) * 1.25, HorizontalAlignment = HorizontalAlignment.Stretch };
        column.Children.Add(content);
        var center = new Grid();
        center.Children.Add(column);
        scroll.Content = center;
        if (offset > 0) DispatcherQueue.TryEnqueue(Microsoft.UI.Dispatching.DispatcherQueuePriority.Low, () => scroll.ChangeView(null, offset, null, true));
        else scroll.ChangeView(null, 0, null, true);

        if (!started)
        {
            started = true;
            Demo();
            // Without a folder from EKORN_MAPPE, the one used last is opened, as the Linux app does.
            if (mappe is null && Environment.GetEnvironmentVariable("EKORN_VIS") != "velkommen" && State.A("siste_mapper").FirstOrDefault() is { } last)
                Run("open", Args(("path", last.S("path"))));
        }
    }

    private string worn = "";
    private void WearLook()
    {
        var l = Look;
        var key = l?.ToJsonString() ?? "";
        if (key == worn) return;
        worn = key;
        Ui.Base = Math.Round((l.D("text") is > 8 and var t ? t : 17) * 14.0 / 17.0, 1);
        Ui.Scale = l.D("scale") is > 1 and var s ? s : 1.2;
        Ui.Line = l.D("line") is > 1 and var li ? li : 1.5;
        Ui.Air = l.S("density") switch { "compact" => 0.75, "airy" => 1.35, _ => 1.0 };
        Ui.Font = l.Maybe("font") is { } f ? new FontFamily(f) : null;
        Keys.Shown = l?["keys"] is null || l.B("keys");
        Root.RequestedTheme = Theme.Of(l);
        CaptionColours();
    }

    private void TopBar()
    {
        top.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        top.ColumnDefinitions.Add(new ColumnDefinition());
        top.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        top.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });

        if (Screen != "oversikt")
        {
            var back = new Button { Content = Ui.Row(8, Ui.Icon("\uE72B", 14), new TextBlock { Text = Text("felles.alle_aar"), VerticalAlignment = VerticalAlignment.Center }), VerticalAlignment = VerticalAlignment.Center };
            ToolTipService.SetToolTip(back, Text("felles.alle_aar.hjelp") + (KeyOf("oversikt") is { } k ? $" ({Keys.Display(k)})" : ""));
            back.Click += (_, _) => Show("oversikt");
            top.Children.Add(back);
        }

        // «Neste steg for 2025»: the year that has the key on its card.
        if (State["oversikt"].A("aar").FirstOrDefault(k => k.B("tast")) is { } kort && Screen == "oversikt")
        {
            var next = Ui.Button(Ui.Fill(Text("oversikt.neste"), ("aar", kort.I("aar").ToString())), () => Act("neste"), accent: true, help: Text("oversikt.neste.hjelp"), key: KeyOf("neste"));
            next.VerticalAlignment = VerticalAlignment.Center;
            Grid.SetColumn(next, 2); top.Children.Add(next);
        }

        var bar = new CommandBar { DefaultLabelPosition = CommandBarDefaultLabelPosition.Right, IsDynamicOverflowEnabled = true, Background = new SolidColorBrush(Microsoft.UI.Colors.Transparent), VerticalAlignment = VerticalAlignment.Center };
        var icons = new Dictionary<string, string>
        {
            ["logg"] = "\uE81C", ["innstillinger"] = "\uE713", ["oppdater"] = "\uE72C", ["kommandoer"] = "\uE721", ["kalender"] = "\uE787",
            ["lagring"] = "\uE753", ["bytt_selskap"] = "\uE838", ["brev"] = "\uE715", ["frister"] = "\uE89F", ["neste"] = "\uE72A", ["oversikt"] = "\uE80F",
        };
        AppBarButton Item(string id, string label, string? help)
        {
            var b = new AppBarButton { Label = label, Icon = icons.TryGetValue(id, out var g) ? Ui.Icon(g) : null };
            if (KeyOf(id) is { } k && Keys.Shown) b.KeyboardAcceleratorTextOverride = Keys.Display(k);
            if (help is { Length: > 0 }) ToolTipService.SetToolTip(b, help);
            b.Click += (_, _) => Act(id);
            return b;
        }
        var inBar = new HashSet<string>();
        foreach (var l in State["oversikt"].A("linje"))
        {
            var id = l.S("handling");
            inBar.Add(id);
            bar.PrimaryCommands.Add(Item(id, l.S("navn"), l.S("hjelp")));
        }
        foreach (var id in new[] { "kommandoer", "kalender", "lagring", "bytt_selskap", "brev", "frister" })
            if (!inBar.Contains(id) && ActionName(id) is { Length: > 0 } n) bar.SecondaryCommands.Add(Item(id, n, null));
        Grid.SetColumn(bar, 3); top.Children.Add(bar);
    }

    private UIElement Sidebar()
    {
        var s = State["sidefelt"];
        var list = Ui.Stack(10);
        list.Children.Add(Gap(Ui.Label(s.S("frister_tittel")), 8));
        if (s?["forfalte"] is { } over)
        {
            var inner = Ui.Stack(10);
            foreach (var f in over.A("frister")) inner.Children.Add(Deadline(f, "EkornError"));
            if (over.Maybe("hva_naa") is { } now) inner.Children.Add(Ui.Small(now));
            var exp = new Expander { Header = Ui.Text(over.S("tittel"), "EkornError", Math.Round(Ui.Base * 0.93), false), Content = inner, HorizontalAlignment = HorizontalAlignment.Stretch, HorizontalContentAlignment = HorizontalAlignment.Stretch };
            list.Children.Add(exp);
        }
        foreach (var f in s.A("frister")) list.Children.Add(Deadline(f, f.B("snart") ? "EkornWarning" : null));
        if (s.Maybe("kalender") is { } cal) list.Children.Add(Ui.Link(cal, () => Act("kalender"), s.S("kalender_hjelp")));

        list.Children.Add(Gap(Ui.Label(s.S("laaste_tittel")), 14));
        list.Children.Add(Ui.Link(s.S("kontroller_laaste"), () => Run("kontroller_laaste")));
        if (Ui.Note(s?["laasmelding"]) is { } lm) list.Children.Add(lm);

        var foot = Ui.Stack(4);
        if (s.Maybe("mappe") is { } m) { var t = Ui.Small(m); t.TextTrimming = TextTrimming.CharacterEllipsis; t.TextWrapping = TextWrapping.Wrap; foot.Children.Add(t); }
        foot.Children.Add(Ui.Link(s.S("bytt_selskap"), () => Act("bytt_selskap"), s.S("bytt_selskap_hjelp")));
        if (s?["rett_selskap"] is { } edit)
        {
            var file = edit.S("path");
            // Without an app for .yaml the folder is shown instead.
            foot.Children.Add(Ui.Link(edit.S("knapp"), async () => { if (!await OpenFile(file)) await Windows.System.Launcher.LaunchFolderPathAsync(System.IO.Path.GetDirectoryName(file)); }, edit.S("hjelp")));
        }

        var g = new Grid();
        g.RowDefinitions.Add(new RowDefinition());
        g.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        g.Children.Add(new ScrollViewer { Content = list, Padding = new Thickness(0, 0, 8, 0) });
        Grid.SetRow(foot, 1); foot.Margin = new Thickness(0, 12, 0, 0); g.Children.Add(foot);
        return g;
    }

    private static T Gap<T>(T e, double top) where T : FrameworkElement { e.Margin = new Thickness(0, top, 0, 0); return e; }

    private UIElement Deadline(JsonNode f, string? style)
    {
        var g = new Grid { ColumnSpacing = 12 };
        g.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(46) });
        g.ColumnDefinitions.Add(new ColumnDefinition());
        var days = Ui.Text(f.I("dager").ToString(), style ?? "EkornPlain", Math.Round(Ui.Base * 1.35), false);
        days.FontWeight = Microsoft.UI.Text.FontWeights.SemiBold;
        days.HorizontalAlignment = HorizontalAlignment.Right;
        var num = Ui.Stack(0, days);
        if (f.Maybe("enhet") is { } unit) { var u = Ui.Small(unit); u.HorizontalAlignment = HorizontalAlignment.Right; num.Children.Add(u); }
        g.Children.Add(num);
        var name = Ui.Text(f.S("navn"), null, Ui.Base, false);
        name.FontWeight = Microsoft.UI.Text.FontWeights.SemiBold;
        var words = Ui.Stack(2, name, Ui.Small(f.S("under")));
        Grid.SetColumn(words, 1); g.Children.Add(words);
        ToolTipService.SetToolTip(g, f.S("hjelp"));
        return g;
    }

    // ---------------------------------------------------------------- before a folder is open

    private UIElement Welcome()
    {
        var w = State["velkommen"];
        var page = Ui.Stack(16);
        page.Margin = new Thickness(0, 40, 0, 0);
        page.Children.Add(Ui.H1(w.Maybe("tittel") ?? "Ekorn"));
        if (w.Maybe("undertittel") is { } u) page.Children.Add(Ui.Para(u, "EkornDim"));
        if (w.Maybe("tekst") is { } t) page.Children.Add(Ui.Para(t));
        var choose = Ui.Button(w.Maybe("velg") ?? "…", async () => { if (await PickFolder() is { } p) Run("open", Args(("path", p))); }, accent: true);
        page.Children.Add(choose);
        var used = State.A("siste_mapper").ToList();
        if (used.Count > 0)
        {
            page.Children.Add(Gap(Ui.Label(w.S("siste_tittel")), 12));
            foreach (var m in used) page.Children.Add(FolderButton(m));
        }
        return page;
    }

    private Button FolderButton(JsonNode m)
    {
        var name = Ui.Text(m.S("navn"), null, Ui.Base, false);
        name.FontWeight = Microsoft.UI.Text.FontWeights.SemiBold;
        var b = new Button
        {
            Content = Ui.Row(14, Ui.Icon("\uE8B7", 20), Ui.Stack(2, name, Ui.Small(m.Maybe("vist") ?? m.S("path")))),
            HorizontalAlignment = HorizontalAlignment.Stretch, HorizontalContentAlignment = HorizontalAlignment.Left, Padding = new Thickness(14, 10, 14, 10),
        };
        var path = m.S("path");
        b.Click += (_, _) => { CloseDialog(); Run("open", Args(("path", path))); };
        return b;
    }

    // ---------------------------------------------------------------- the platform's own things

    private async Task<string?> PickFolder()
    {
        var picker = new Windows.Storage.Pickers.FolderPicker();
        picker.FileTypeFilter.Add("*");
        WinRT.Interop.InitializeWithWindow.Initialize(picker, WinRT.Interop.WindowNative.GetWindowHandle(this));
        try { return (await picker.PickSingleFolderAsync())?.Path; } catch (Exception e) { App.Note(e); return null; }
    }

    private async Task<string?> PickFile(params string[] types)
    {
        var picker = new Windows.Storage.Pickers.FileOpenPicker();
        if (types.Length == 0) picker.FileTypeFilter.Add("*");
        foreach (var t in types) picker.FileTypeFilter.Add(t);
        WinRT.Interop.InitializeWithWindow.Initialize(picker, WinRT.Interop.WindowNative.GetWindowHandle(this));
        try { return (await picker.PickSingleFileAsync())?.Path; } catch (Exception e) { App.Note(e); return null; }
    }

    private async Task<string?> PickSave(string name, string kind)
    {
        var picker = new Windows.Storage.Pickers.FileSavePicker { SuggestedFileName = Path.GetFileNameWithoutExtension(name) };
        var ext = Path.GetExtension(name);
        picker.FileTypeChoices.Add(kind, new List<string> { ext.Length > 0 ? ext : ".txt" });
        WinRT.Interop.InitializeWithWindow.Initialize(picker, WinRT.Interop.WindowNative.GetWindowHandle(this));
        try { return (await picker.PickSaveFileAsync())?.Path; } catch (Exception e) { App.Note(e); return null; }
    }

    private static async Task<bool> OpenFile(string path)
    {
        try { return await Windows.System.Launcher.LaunchFileAsync(await Windows.Storage.StorageFile.GetFileFromPathAsync(path)); }
        catch (Exception) { return false; }
    }

    private static async Task<bool> OpenUrl(string url)
    {
        try { return await Windows.System.Launcher.LaunchUriAsync(new Uri(url)); }
        catch (Exception) { return false; }
    }

    private static void Copy(string text)
    {
        var data = new Windows.ApplicationModel.DataTransfer.DataPackage();
        data.SetText(text);
        Windows.ApplicationModel.DataTransfer.Clipboard.SetContent(data);
    }

    // ---------------------------------------------------------------- for screenshots

    /// EKORN_VIS=<screen> opens one screen or dialog once the state is there, for the
    /// screenshots in CI (scripts/demo-mapper.sh makes folders for them).
    private void Demo()
    {
        var want = Environment.GetEnvironmentVariable("EKORN_VIS");
        if (string.IsNullOrEmpty(want)) return;
        (AppWindow.Presenter as Microsoft.UI.Windowing.OverlappedPresenter)?.Maximize();
        var year = State["oversikt"].A("aar").FirstOrDefault()?.I("aar") ?? 0;
        void Dialog(JsonObject a) => Run("dialog", a, r => { if (r.B("ok")) _ = ShowDialog(r["result"]!); });
        switch (want)
        {
            case "veiviser" or "bilag" or "gjennomgang" or "send": Show(want, year); break;
            case "logg" or "lagring": Show(want); break;
            case "skjema" or "innstillinger" or "bytt_selskap" or "brev": Dialog(Args(("hva", want))); break;
            case "protokoll" or "laas" or "tallgrunnlag": Run("knapp", Args(("knapp", want), ("aar", year))); break;
            case "send-dialog": Run("vis", Args(("skjerm", "send"), ("aar", year)), _ => Dialog(Args(("hva", "send"), ("aar", year), ("dokument", "aarsregnskap")))); break;
            case "til-produksjon": Run("vis", Args(("skjerm", "send"), ("aar", year)), _ => Run("send_miljo", Args(("miljo", "produksjon")))); break;
            case "kommandoer": _ = Palette(); break;
            case "kalender": Calendar(); break;
        }
    }
}
