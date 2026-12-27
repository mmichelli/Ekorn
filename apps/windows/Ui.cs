using System.Text.Json.Nodes;
using Microsoft.UI.Text;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Documents;
using Microsoft.UI.Xaml.Media;
using Microsoft.UI.Xaml.Shapes;
using Windows.Foundation;

namespace Ekorn;

/// Reading the state: a missing field is empty, never an exception.
internal static class J
{
    public static string S(this JsonNode? n, string key) => n?[key] is JsonValue v && v.TryGetValue<string>(out var s) ? s : "";
    public static string? Maybe(this JsonNode? n, string key) => n?[key] is JsonValue v && v.TryGetValue<string>(out var s) && s.Length > 0 ? s : null;
    public static bool B(this JsonNode? n, string key) => n?[key] is JsonValue v && v.TryGetValue<bool>(out var b) && b;
    public static int I(this JsonNode? n, string key)
    {
        if (n?[key] is not JsonValue v) return 0;
        if (v.TryGetValue<int>(out var i)) return i;
        return v.TryGetValue<double>(out var d) ? (int)d : 0;
    }
    public static double D(this JsonNode? n, string key) => n?[key] is JsonValue v && v.TryGetValue<double>(out var d) ? d : 0;
    public static IEnumerable<JsonNode> A(this JsonNode? n, string key) => n?[key] is JsonArray a ? a.Where(x => x is not null).Select(x => x!) : Enumerable.Empty<JsonNode>();
    public static IEnumerable<string> Strings(this JsonNode? n, string key) => n.A(key).Select(x => x is JsonValue v && v.TryGetValue<string>(out var s) ? s : "");
    public static bool Has(this JsonNode? n, string key) => n?[key] is not null;

    /// Every text in a node, to see whether an error already stands in the state.
    public static IEnumerable<string> Texts(JsonNode? n)
    {
        switch (n)
        {
            case JsonValue v when v.TryGetValue<string>(out var s): yield return s; break;
            case JsonObject o: foreach (var (_, c) in o) foreach (var t in Texts(c)) yield return t; break;
            case JsonArray a: foreach (var c in a) foreach (var t in Texts(c)) yield return t; break;
        }
    }
}

/// The pieces every page is built from, sized by the owner's look.json.
internal static class Ui
{
    /// Body text size in WinUI's pixels: Ekorn's 17 is Windows' 14.
    public static double Base = 14;
    public static double Scale = 1.2;
    public static double Line = 1.5;
    public static double Air = 1;
    public static FontFamily? Font;

    public static double Px(double n) => Math.Round(n * Air);

    public static Style St(string key) => (Style)Application.Current.Resources[key];

    public static TextBlock Text(string text, string? style = null, double? size = null, bool select = true)
    {
        var t = new TextBlock { Text = text, TextWrapping = TextWrapping.Wrap, FontSize = size ?? Base, IsTextSelectionEnabled = select };
        if (Font is not null) t.FontFamily = Font;
        if (style is not null) t.Style = St(style);
        return t;
    }

    /// Running text, with the owner's line height.
    public static TextBlock Para(string text, string? style = null)
    {
        var t = Text(text, style);
        t.LineHeight = Math.Round(Base * Line);
        t.LineStackingStrategy = LineStackingStrategy.BlockLineHeight;
        return t;
    }

    public static TextBlock Small(string text, string? style = "EkornDim") => Text(text, style, Math.Round(Base * 0.86));

    public static TextBlock H1(string text) => Heading(text, Math.Pow(Scale, 3) * 1.15, FontWeights.SemiBold);
    public static TextBlock H2(string text) => Heading(text, Math.Pow(Scale, 2), FontWeights.SemiBold);
    public static TextBlock H3(string text) => Heading(text, Scale, FontWeights.SemiBold);
    public static TextBlock Label(string text) => Heading(text, 1, FontWeights.SemiBold);

    private static TextBlock Heading(string text, double times, Windows.UI.Text.FontWeight weight)
    {
        var t = Text(text, null, Math.Round(Base * times));
        t.FontWeight = weight;
        return t;
    }

    public static StackPanel Stack(double spacing, params UIElement?[] children)
    {
        var s = new StackPanel { Spacing = Px(spacing) };
        foreach (var c in children) if (c is not null) s.Children.Add(c);
        return s;
    }

    public static StackPanel Row(double spacing, params UIElement?[] children)
    {
        var s = new StackPanel { Orientation = Orientation.Horizontal, Spacing = spacing };
        foreach (var c in children) if (c is not null) s.Children.Add(c);
        return s;
    }

    public static Border Card(UIElement child, double padding = 20) => new() { Style = St("EkornCard"), Padding = new Thickness(Px(padding)), Child = child };

    public static Border Rule() => new() { Style = St("EkornRule"), Margin = new Thickness(0, Px(4), 0, Px(4)) };

    /// A small label in a coloured box: klasse is success, warning, error, accent or dim.
    public static Border Badge(string text, string klasse)
    {
        var (box, ink) = klasse switch
        {
            "success" => ("EkornBadgeSuccess", "EkornSuccess"),
            "warning" => ("EkornBadgeWarning", "EkornWarning"),
            "error" => ("EkornBadgeError", "EkornError"),
            "accent" => ("EkornBadgeAccent", "EkornOnAccent"),
            _ => ("EkornBadgeDim", "EkornDim"),
        };
        var t = Text(text, ink, Math.Round(Base * 0.86), false);
        t.FontWeight = FontWeights.SemiBold;
        t.TextWrapping = TextWrapping.NoWrap;
        return new Border { Style = St(box), Padding = new Thickness(8, 2, 8, 3), Child = t, VerticalAlignment = VerticalAlignment.Center, HorizontalAlignment = HorizontalAlignment.Left };
    }

    public static Ellipse Dot(string klasse, double size = 10) => new()
    {
        Width = size, Height = size, VerticalAlignment = VerticalAlignment.Center,
        Style = St(klasse switch { "success" => "EkornDotSuccess", "warning" => "EkornDotWarning", "error" => "EkornDotError", "accent" => "EkornDotAccent", _ => "EkornDotWaiting" }),
    };

    /// A message that stays until the next reply: the last thing that happened.
    public static InfoBar? Note(JsonNode? m, bool closable = false)
    {
        if (m is null || m.S("tekst") is not { Length: > 0 } text) return null;
        return Bar(text, m.B("feil") ? InfoBarSeverity.Error : InfoBarSeverity.Success, closable: closable);
    }

    public static InfoBar Bar(string text, InfoBarSeverity severity, string? title = null, bool closable = false) => new()
    {
        IsOpen = true, IsClosable = closable, Severity = severity, Title = title ?? "", Message = text,
    };

    /// A button with the owner's text.  The help is its tooltip, and the key stands beside the text.
    public static Button Button(string label, Action run, bool accent = false, string? help = null, string? key = null)
    {
        var b = new Button { FontSize = Base };
        if (key is { Length: > 0 } && Keys.Shown)
        {
            var t = Text(Keys.Display(key), null, Math.Round(Base * 0.8), false);
            t.Opacity = 0.7; t.VerticalAlignment = VerticalAlignment.Center;
            b.Content = Row(10, Text(label, null, Base, false), t);
        }
        else b.Content = label;
        if (accent) b.Style = St("AccentButtonStyle");
        if (help is { Length: > 0 }) ToolTipService.SetToolTip(b, help);
        b.Click += (_, _) => run();
        return b;
    }

    /// The button that warns: a send to the authorities for real.
    public static Button Danger(Button b)
    {
        b.Style = St("AccentButtonStyle");
        var red = new SolidColorBrush(Theme.Rgb(0xC42B1C));
        var dark = new SolidColorBrush(Theme.Rgb(0xA42316));
        var white = new SolidColorBrush(Microsoft.UI.Colors.White);
        foreach (var k in new[] { "AccentButtonBackground", "AccentButtonBorderBrush" }) b.Resources[k] = red;
        foreach (var k in new[] { "AccentButtonBackgroundPointerOver", "AccentButtonBackgroundPressed", "AccentButtonBorderBrushPointerOver", "AccentButtonBorderBrushPressed" }) b.Resources[k] = dark;
        foreach (var k in new[] { "AccentButtonForeground", "AccentButtonForegroundPointerOver", "AccentButtonForegroundPressed" }) b.Resources[k] = white;
        return b;
    }

    public static HyperlinkButton Link(string label, Action run, string? help = null)
    {
        var b = new HyperlinkButton { Content = label, FontSize = Base, Padding = new Thickness(0) };
        if (help is { Length: > 0 }) ToolTipService.SetToolTip(b, help);
        b.Click += (_, _) => run();
        return b;
    }

    public static Wrap Buttons(params UIElement?[] buttons)
    {
        var w = new Wrap { Spacing = 8 };
        foreach (var b in buttons) if (b is not null) w.Children.Add(b);
        return w;
    }

    /// A glyph from Segoe Fluent Icons.
    public static FontIcon Icon(string glyph, double size = 16) => new() { Glyph = glyph, FontSize = size, FontFamily = new FontFamily("Segoe Fluent Icons,Segoe MDL2 Assets") };

    /// The document from the core, already split into lines of styled bits.
    public static RichTextBlock Document(JsonNode? lines)
    {
        var doc = new RichTextBlock { IsTextSelectionEnabled = true, TextWrapping = TextWrapping.Wrap, FontSize = Base, LineHeight = Math.Round(Base * Line), LineStackingStrategy = LineStackingStrategy.MaxHeight };
        if (Font is not null) doc.FontFamily = Font;
        if (lines is not JsonArray all) return doc;
        foreach (var line in all.OfType<JsonArray>())
        {
            var bits = line.Where(b => b is not null).Select(b => b!).ToList();
            var styles = bits.SelectMany(b => b.Strings("stiler")).ToHashSet();
            var p = new Paragraph();
            if (styles.Contains("gap")) { p.FontSize = Math.Round(Base * 0.5); p.Inlines.Add(new Run { Text = " " }); doc.Blocks.Add(p); continue; }
            if (styles.Contains("h1")) { p.FontSize = Math.Round(Base * Math.Pow(Scale, 3)); p.FontWeight = FontWeights.SemiBold; p.Margin = new Thickness(0, Px(8), 0, 0); }
            else if (styles.Contains("h2")) { p.FontSize = Math.Round(Base * Math.Pow(Scale, 2)); p.FontWeight = FontWeights.SemiBold; p.Margin = new Thickness(0, Px(8), 0, 0); }
            else if (styles.Contains("h3")) { p.FontSize = Math.Round(Base * Scale); p.FontWeight = FontWeights.SemiBold; }
            if (styles.Contains("quote")) { p.Margin = new Thickness(18, 0, 0, 0); p.FontStyle = Windows.UI.Text.FontStyle.Italic; }
            if (styles.Contains("list")) { p.Margin = new Thickness(22, 0, 0, 0); p.TextIndent = -16; }
            if (styles.Contains("table")) { p.FontFamily = Mono; p.FontSize = Math.Round(Base * 0.9); }
            foreach (var b in bits)
            {
                var text = b.S("tekst");
                var s = b.Strings("stiler").ToHashSet();
                if (s.Contains("list") && text == "•\t") text = "•  ";
                var run = new Run { Text = text };
                if (s.Contains("bold")) run.FontWeight = FontWeights.SemiBold;
                if (s.Contains("italic")) run.FontStyle = Windows.UI.Text.FontStyle.Italic;
                if (s.Contains("code")) { run.FontFamily = Mono; run.FontSize = Math.Round(Base * 0.92); }
                p.Inlines.Add(run);
            }
            doc.Blocks.Add(p);
        }
        return doc;
    }

    public static readonly FontFamily Mono = new("Cascadia Mono,Consolas");

    /// `{navn}` in a text from `tekster`, filled in.
    public static string Fill(string text, params (string Name, string Value)[] values)
    {
        foreach (var (n, v) in values) text = text.Replace("{" + n + "}", v);
        return text;
    }
}

/// Lays its children out left to right, and on to the next line when there is no room.
internal sealed class Wrap : Panel
{
    public double Spacing { get; set; } = 8;

    protected override Size MeasureOverride(Size available)
    {
        double x = 0, y = 0, line = 0, widest = 0;
        foreach (var c in Children)
        {
            c.Measure(new Size(available.Width, double.PositiveInfinity));
            var d = c.DesiredSize;
            if (x > 0 && x + d.Width > available.Width) { y += line + Spacing; x = 0; line = 0; }
            x += d.Width + Spacing;
            line = Math.Max(line, d.Height);
            widest = Math.Max(widest, x - Spacing);
        }
        return new Size(double.IsInfinity(available.Width) ? widest : Math.Min(widest, available.Width), y + line);
    }

    protected override Size ArrangeOverride(Size final)
    {
        double x = 0, y = 0, line = 0;
        foreach (var c in Children)
        {
            var d = c.DesiredSize;
            if (x > 0 && x + d.Width > final.Width) { y += line + Spacing; x = 0; line = 0; }
            c.Arrange(new Rect(x, y, Math.Min(d.Width, final.Width), d.Height));
            x += d.Width + Spacing;
            line = Math.Max(line, d.Height);
        }
        return final;
    }
}

/// The keys from the state's `taster`, as WinUI's accelerators.
internal static class Keys
{
    public static bool Shown = true;

    /// `Ctrl Shift P` as Windows writes it: `Ctrl+Shift+P`.
    public static string Display(string key) => key.Length <= 1 ? key : string.Join("+", key.Split(' ', StringSplitOptions.RemoveEmptyEntries));

    public static Microsoft.UI.Xaml.Input.KeyboardAccelerator? Parse(string key)
    {
        var parts = key.Split(' ', StringSplitOptions.RemoveEmptyEntries);
        if (parts.Length == 0) return null;
        var mods = Windows.System.VirtualKeyModifiers.None;
        foreach (var p in parts[..^1])
        {
            mods |= p.ToLowerInvariant() switch
            {
                "ctrl" or "cmd" => Windows.System.VirtualKeyModifiers.Control,
                "shift" => Windows.System.VirtualKeyModifiers.Shift,
                "alt" => Windows.System.VirtualKeyModifiers.Menu,
                _ => Windows.System.VirtualKeyModifiers.None,
            };
        }
        var last = parts[^1];
        Windows.System.VirtualKey? k = last.ToLowerInvariant() switch
        {
            "enter" or "return" => Windows.System.VirtualKey.Enter,
            "esc" or "escape" => Windows.System.VirtualKey.Escape,
            "tab" => Windows.System.VirtualKey.Tab,
            "space" => Windows.System.VirtualKey.Space,
            "," => (Windows.System.VirtualKey)188,
            "." => (Windows.System.VirtualKey)190,
            "-" => (Windows.System.VirtualKey)189,
            "+" => (Windows.System.VirtualKey)187,
            "/" => (Windows.System.VirtualKey)191,
            "delete" => Windows.System.VirtualKey.Delete,
            "backspace" => Windows.System.VirtualKey.Back,
            "up" => Windows.System.VirtualKey.Up,
            "down" => Windows.System.VirtualKey.Down,
            "left" => Windows.System.VirtualKey.Left,
            "right" => Windows.System.VirtualKey.Right,
            var s when s.Length == 1 && char.IsLetterOrDigit(s[0]) => (Windows.System.VirtualKey)char.ToUpperInvariant(s[0]),
            var s when s.Length >= 2 && s[0] == 'f' && int.TryParse(s[1..], out var n) && n is >= 1 and <= 24 => Windows.System.VirtualKey.F1 + (n - 1),
            _ => null,
        };
        return k is { } key2 ? new Microsoft.UI.Xaml.Input.KeyboardAccelerator { Key = key2, Modifiers = mods } : null;
    }
}
