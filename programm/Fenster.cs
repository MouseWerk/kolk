// Das Kolk-Fenster: einrichten, und danach Chat, Code, Projekte und Einstellungen mit einer Seitenleiste.
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Automation;
using System.Windows.Controls;
using System.Windows.Controls.Primitives;
using System.Windows.Interop;
using System.Windows.Markup;
using System.Windows.Media;
using System.Windows.Media.Animation;
using System.Windows.Media.Imaging;
using System.Windows.Threading;
using Microsoft.Web.WebView2.Core;
using Microsoft.Web.WebView2.Wpf;

namespace Kolk {
    static class Win {
        [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr FindWindowEx(IntPtr parent, IntPtr after, string cls, string title);
        [DllImport("user32.dll")] static extern int GetWindowThreadProcessId(IntPtr h, out int pid);
        [DllImport("user32.dll")] static extern bool SetForegroundWindow(IntPtr h);
        [DllImport("user32.dll")] static extern bool ShowWindow(IntPtr h, int cmd);
        [DllImport("user32.dll")] static extern bool IsIconic(IntPtr h);
        [DllImport("dwmapi.dll")] static extern int DwmSetWindowAttribute(IntPtr h, int a, ref int v, int size);
        [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int RegisterWindowMessage(string name);
        [DllImport("user32.dll")] static extern bool PostMessage(IntPtr h, int msg, IntPtr w, IntPtr l);
        public static readonly int Switch = RegisterWindowMessage("Kolk.Seite"); public static readonly string[] Views = { "", "chat", "code" };
        /// Kolk läuft nur einmal je Installation. Ein zweiter Start holt das offene Fenster nach vorn und schaltet dort auf die gewünschte Seite.
        public static bool Activate(Root r, string view) {
            for (IntPtr h = IntPtr.Zero; (h = FindWindowEx(IntPtr.Zero, h, null, "Kolk")) != IntPtr.Zero;) {
                GetWindowThreadProcessId(h, out int id); if (id == Process.GetCurrentProcess().Id || Local.Ours(r, id, "Kolk") == null) continue; if (IsIconic(h)) ShowWindow(h, 9); SetForegroundWindow(h); PostMessage(h, Switch, (IntPtr)Math.Max(0, Array.IndexOf(Views, view)), IntPtr.Zero); return true;
            }
            return false;
        }
        public static void Dark(Window w) { var h = new WindowInteropHelper(w).EnsureHandle(); int on = 1, color = 0x331D00, text = 0xFBF7F2; DwmSetWindowAttribute(h, 20, ref on, 4); DwmSetWindowAttribute(h, 35, ref color, 4); DwmSetWindowAttribute(h, 36, ref text, 4); }
        static List<BitmapFrame> icons; static List<BitmapFrame> Icons { get { if (icons == null) using (var s = Assembly.GetExecutingAssembly().GetManifestResourceStream("kolk.ico")) icons = BitmapDecoder.Create(s, BitmapCreateOptions.None, BitmapCacheOption.OnLoad).Frames.OrderBy(f => f.PixelWidth).ToList(); return icons; } }
        public static BitmapFrame Small => Icons.First(f => f.PixelWidth >= 32); public static BitmapFrame Large => Icons.Last();
        public static void Open(string url) { try { Process.Start(new ProcessStartInfo(url) { UseShellExecute = true }); } catch { } }
/// Der normale Windows-Dialog mit Adresszeile, Schnellzugriff und "Neuer Ordner".
        public static string PickFolder(Window owner, string title, string button, string start = null) {
            var d = (IFileDialog)new FileOpenDialog();
            try {
                d.SetOptions(0x20 | 0x40 | 0x800); d.SetTitle(title); d.SetOkButtonLabel(button); var id = typeof(IShellItem).GUID;
                if (start != null && Directory.Exists(start) && SHCreateItemFromParsingName(start, IntPtr.Zero, ref id, out var item) == 0) d.SetFolder(item);
                if (d.Show(owner == null ? IntPtr.Zero : new WindowInteropHelper(owner).Handle) != 0) return null;
                d.GetResult(out var r); r.GetDisplayName(0x80058000, out string path); return path;
            } finally { Marshal.ReleaseComObject(d); }
        }
        [DllImport("shell32.dll", CharSet = CharSet.Unicode)] static extern int SHCreateItemFromParsingName(string path, IntPtr ctx, ref Guid id, out IShellItem item);
        [ComImport, Guid("DC1C5A9C-E88A-4dde-A5A1-60F82A20AEF7")] class FileOpenDialog { }
        [ComImport, Guid("43826D1E-E718-42EE-BC55-A1E261C37BFE"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
        interface IShellItem { void BindToHandler(IntPtr a, ref Guid b, ref Guid c, out IntPtr d); void GetParent(out IShellItem p); void GetDisplayName(uint kind, [MarshalAs(UnmanagedType.LPWStr)] out string name); }
        [ComImport, Guid("42f85136-db7e-439c-85f1-e4075d135fc8"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
        interface IFileDialog {
            [PreserveSig] int Show(IntPtr owner); void SetFileTypes(uint n, IntPtr f); void SetFileTypeIndex(uint i); void GetFileTypeIndex(out uint i); void Advise(IntPtr e, out uint c); void Unadvise(uint c); void SetOptions(uint o); void GetOptions(out uint o);
            void SetDefaultFolder(IShellItem i); void SetFolder(IShellItem i); void GetFolder(out IShellItem i); void GetCurrentSelection(out IShellItem i); void SetFileName([MarshalAs(UnmanagedType.LPWStr)] string n); void GetFileName([MarshalAs(UnmanagedType.LPWStr)] out string n);
            void SetTitle([MarshalAs(UnmanagedType.LPWStr)] string t); void SetOkButtonLabel([MarshalAs(UnmanagedType.LPWStr)] string t); void SetFileNameLabel([MarshalAs(UnmanagedType.LPWStr)] string t); void GetResult(out IShellItem i);
        }
    }

    /// Eigenes Fenster für Chat oder Code. Es zeigt nur Seiten von diesem PC, alles andere geht in den normalen Browser.
    /// Chat oder Code als Seite im Kolk-Fenster.
    sealed class WebSeite : IDisposable {
        static Task<CoreWebView2Environment> env; public readonly WebView2 View = new WebView2 { DefaultBackgroundColor = System.Drawing.Color.FromArgb(0, 22, 38) }; public readonly int Service, Port; readonly string token; public Action<J> Message; public Action Moved;
        public WebSeite(int port, int service, string token) { Port = port; Service = service; this.token = token; }
        /// Der offene Chat oder die offene Sitzung, oder leer.
        public string Id { get { string u = View.Source?.ToString() ?? ""; var m = System.Text.RegularExpressions.Regex.Match(u, Service == 0 ? @"#/chat/([\w-]+)" : @"[?&]session=(\w+)"); return m.Success ? m.Groups[1].Value : ""; } }
        public string Url(string path) => $"http://127.0.0.1:{Port}/{path}" + (Service == 0 ? "" : "#token=" + token);
        public void Go(string path) { if (View.CoreWebView2 != null) { View.CoreWebView2.Navigate(Url(path)); View.Focus(); } else first = path; }
        string first; public Task<string> Script(string js) => View.CoreWebView2 == null ? Task.FromResult("") : View.ExecuteScriptAsync(js);
        public void Dispose() => View.Dispose();
        public async Task Load(Root root, string path) {
            if (env == null) env = CoreWebView2Environment.CreateAsync(null, root.P(@"agent-daten\webview"), new CoreWebView2EnvironmentOptions("--no-proxy-server --disable-background-networking") { Language = "de-DE", AreBrowserExtensionsEnabled = false });
            await View.EnsureCoreWebView2Async(await env);
            var c = View.CoreWebView2; c.Settings.IsReputationCheckingRequired = false; c.Settings.IsStatusBarEnabled = false; c.Settings.IsPasswordAutosaveEnabled = false; c.Settings.IsGeneralAutofillEnabled = false;
            string host = $"http://127.0.0.1:{Port}/";
            c.NavigationStarting += (s, e) => { if (!e.Uri.StartsWith(host) && !e.Uri.StartsWith("blob:") && e.Uri != "about:blank") { e.Cancel = true; if (e.Uri.StartsWith("http")) Win.Open(e.Uri); } };
            c.NewWindowRequested += (s, e) => { e.Handled = true; if (e.Uri.StartsWith(host)) c.Navigate(e.Uri); else if (e.Uri.StartsWith("http")) Win.Open(e.Uri); };
            // code.js und chat.js bringen Kolk-Farben, deutsche Texte und den Kolk-Schriftzug mit.
            foreach (string n in Service != 0 ? new[] { "code.js" } : new[] { "opencode/office/office.js", "chat.js" }) using (var j = new StreamReader(Assembly.GetExecutingAssembly().GetManifestResourceStream(n))) await c.AddScriptToExecuteOnDocumentCreatedAsync(j.ReadToEnd());
            c.Profile.PreferredColorScheme = CoreWebView2PreferredColorScheme.Dark; c.WebMessageReceived += (s, e) => { try { if (e.Source.StartsWith(host)) Message?.Invoke(J.Parse(e.WebMessageAsJson)); } catch { } }; c.SourceChanged += (s, e) => Moved?.Invoke(); c.Navigate(Url(first ?? path)); View.Focus();
        }
        public static bool Available() { try { return !string.IsNullOrEmpty(CoreWebView2Environment.GetAvailableBrowserVersionString()); } catch { return false; } }
    }

    enum Mode { Setup, Manage, Update }

    sealed class Hauptfenster {
        public readonly Window W; readonly Dictionary<string, FrameworkElement> el = new Dictionary<string, FrameworkElement>(); readonly Mode mode; Root root; readonly string start; readonly bool offline, still; Hardware hw; Task job; Action done; string proxyShown; WebSeite chat, code; int ticks; List<J> sessions = new List<J>(), chats = new List<J>(); J side; bool asking, editing; string drawn; readonly DispatcherTimer tick = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(200) };
        T E<T>(string n) where T : FrameworkElement { if (!el.TryGetValue(n, out var x)) el[n] = x = (FrameworkElement)W.FindName(n); return (T)x; }
        TextBlock T(string n) => E<TextBlock>(n); Button B(string n) => E<Button>(n); TextBox X(string n) => E<TextBox>(n); void See(string n, bool on) => E<FrameworkElement>(n).Visibility = on ? Visibility.Visible : Visibility.Collapsed;
        static SolidColorBrush C(string s) => (SolidColorBrush)new BrushConverter().ConvertFromString(s);

        public Hauptfenster(Mode mode, Root root, string start, bool offline, bool still = false) {
            this.mode = mode; this.root = root; this.start = start; this.offline = offline; this.still = still; using (var s = Assembly.GetExecutingAssembly().GetManifestResourceStream("Fenster.xaml")) W = (Window)XamlReader.Load(s);
            W.Icon = Win.Large; E<Image>("Logo").Source = Win.Small; T("Ver").Text = "Version " + Setup.Manifest["version"].S; X("Path").Text = root.Dir; Proxy.Restore(root.Dir); X("Proxy").Text = proxyShown = Proxy.Hide(Proxy.Own);
            B("Close").Click += (s, e) => W.Close(); B("Min").Click += (s, e) => W.WindowState = WindowState.Minimized; B("Go").Click += (s, e) => Go(); B("Stop").Click += (s, e) => { Work.Cancel = true; B("Stop").IsEnabled = false; }; B("Back").Click += (s, e) => { if (mode == Mode.Setup) Page(1); else if (mode == Mode.Update) Restart(); else Manage(); };
            B("Max").Click += (s, e) => W.WindowState = W.WindowState == WindowState.Maximized ? WindowState.Normal : WindowState.Maximized; W.StateChanged += (s, e) => { bool m = W.WindowState == WindowState.Maximized; E<Grid>("All").Margin = new Thickness(m ? 7 : 0); B("Max").Content = m ? "\uE923" : "\uE922"; B("Max").ToolTip = m ? "Verkleinern" : "Maximieren"; };
            B("Browse").Click += (s, e) => { string d = Win.PickFolder(W, "Wohin soll Kolk installiert werden?", "Hier installieren"); if (d != null) X("Path").Text = Path.Combine(d, "Kolk"); }; B("Pack").Click += (s, e) => Pack(); E<ListBox>("Model").SelectionChanged += (s, e) => Hint();
            Nav("NChat", () => Chat()); Nav("NCode", () => Open("code")); Nav("NProj", () => Manage()); Nav("NSet", Settings); B("Folder").Click += (s, e) => PickProject(); B("Fold").Click += (s, e) => Fold(); B("ChatSet").Click += (s, e) => { settings = true; Chat(); if (chat?.View.CoreWebView2 != null) ShowChatSettings(); }; B("Logs").Click += (s, e) => Win.Open(root.P("logs")); B("Free").Click += (s, e) => Halt("Speicher wird freigegeben", "", () => { Agent.Stop(root); Server.Stop(root); }, () => Manage());
            B("Tune").Click += (s, e) => Halt("Neue Anpassung", "Schließe vorher Spiele und andere große Programme, dann wird das Ergebnis am besten.", () => Setup.Retune(root), () => Manage()); B("Upd").Click += (s, e) => Update(); B("Old").Click += (s, e) => Halt("Vorherige Version", "", () => Setup.GoBack(root), Restart);
            W.KeyDown += (s, e) => { if (e.Key == System.Windows.Input.Key.B && System.Windows.Input.Keyboard.Modifiers == System.Windows.Input.ModifierKeys.Control && mode == Mode.Manage) { Fold(); e.Handled = true; } if (e.Key == System.Windows.Input.Key.O && System.Windows.Input.Keyboard.Modifiers == System.Windows.Input.ModifierKeys.Control && Home) PickProject(); };
            W.AllowDrop = true; W.DragOver += (s, e) => { bool ok = Home && Dropped(e) != null; e.Effects = ok ? DragDropEffects.Link : DragDropEffects.None; See("Drop", ok); e.Handled = true; }; W.DragLeave += (s, e) => See("Drop", false); W.Drop += (s, e) => { See("Drop", false); string d = Dropped(e); if (Home && d != null) Code(d); };
            B("Chg").Click += (s, e) => { X("Path").IsEnabled = B("Browse").IsEnabled = false; B("Go").Content = "Wechseln"; T("SetH").Text = "Modell wechseln"; Choose(); };
            W.Closing += (s, e) => { if (job != null) { e.Cancel = true; Work.Cancel = true; B("Stop").IsEnabled = false; T("WorkP").Text = "Wird abgebrochen. Danach kannst du das Fenster schließen."; } else if (!Free("Kolk beenden?")) e.Cancel = true; };
            W.Closed += (s, e) => { bool agent = code != null; ClosePages(); if (agent) try { Agent.Stop(root); } catch { } };
            tick.Tick += (s, e) => Tick(); tick.Start(); if (mode == Mode.Setup) Choose(); else { E<FrameworkElement>("Steps").Visibility = Visibility.Hidden; if (mode == Mode.Manage) { See("Side", true); See("Fold", true); side = J.Try(SideFile) ?? J.Obj("zu", new object[0], "schmal", false); chats = J.Try(ChatFile)?["chats"].List ?? chats; Narrow(); RestoreSize(); Manage(start == "willkommen" ? "Kolk ist bereit. Links findest du den Chat und Kolk Code. Für ein eigenes Projekt klicke auf Ordner öffnen oder ziehe den Ordner hierher." : null); } else Page(2); }
            W.SourceInitialized += (s, e) => { Win.Dark(W); HwndSource.FromHwnd(new WindowInteropHelper(W).Handle).AddHook((IntPtr h, int msg, IntPtr wp, IntPtr lp, ref bool handled) => { if (msg == Win.Switch && job == null && mode == Mode.Manage) Open(Win.Views[(int)wp]); return IntPtr.Zero; }); };
            W.ContentRendered += (s, e) => { if (mode == Mode.Update) Install(root.Install["profile"]["id"].S, "Update auf " + Setup.Manifest["version"].S); else if (start == "terminal") Terminal(); else Open(start); };
        }
        void Open(string view) { if (view == "chat") Chat(); else if (view == "code") Code(null); }
        string SizeFile => root.P(@"state\fenster-kolk.txt");
        void RestoreSize() {
            var z = Util.ReadTrim(SizeFile).Split(' '); var area = SystemParameters.WorkArea; if (z.Length == 3 && double.TryParse(z[0], out double w) && double.TryParse(z[1], out double h)) { W.Width = w; W.Height = h; if (z[2] == "max" && !still) W.WindowState = WindowState.Maximized; }
            W.Width = Math.Min(area.Width, W.Width); W.Height = Math.Min(area.Height, W.Height); W.Closing += (s, e) => { var b = W.RestoreBounds; if (!e.Cancel && !b.IsEmpty && !still) try { Util.Write(SizeFile, $"{(int)b.Width} {(int)b.Height} {(W.WindowState == WindowState.Maximized ? "max" : "normal")}"); } catch { } };
        }
        /// 1 Modell wählen, 2 Fortschritt, 3 Projekte, 4 Einstellungen, 0 Chat oder Code
        void Page(int n) {
            for (int i = 1; i <= 4; i++) See("P" + i, i == n); See("Pages", n > 0); See("Web", n == 0);
            for (int i = 1; i <= 2; i++) { T("S" + i).Foreground = i == n ? Brushes.White : C("#7FA3BD"); T("S" + i).FontWeight = i == n ? FontWeights.SemiBold : FontWeights.Normal; }
            if (n == 3) Mark("NProj"); else if (n == 1 || n == 4) Mark("NSet");
            if (n > 0 && !still && SystemParameters.ClientAreaAnimation) E<FrameworkElement>("P" + n).BeginAnimation(UIElement.OpacityProperty, new DoubleAnimation(0, 1, TimeSpan.FromMilliseconds(160)));
        }
        bool marking; void Mark(string nav) { marking = true; E<RadioButton>(nav).IsChecked = true; marking = false; }
        /// Checked reagiert auf Tastatur und Vorlesehilfen, Click auf einen zweiten Klick nach einem Fehler.
        void Nav(string nav, Action open) { var b = E<RadioButton>(nav); bool fresh = false; b.Checked += (s, e) => { if (!marking) { fresh = true; open(); } }; b.Click += (s, e) => { if (!fresh) open(); fresh = false; }; }
        void Show(WebSeite p, string nav) { foreach (UIElement v in E<Grid>("Web").Children) v.Visibility = v == p.View ? Visibility.Visible : Visibility.Collapsed; Page(0); Mark(nav); p.View.Focus(); Status(); ShowSide(); }
        void Drop(ref WebSeite p) { if (p == null) return; E<Grid>("Web").Children.Remove(p.View); p.Dispose(); p = null; }
        void ClosePages() { Drop(ref chat); Drop(ref code); }
        /// Arbeitet der Agent gerade, fragt Kolk nach, bevor etwas ihn beendet.
        bool Free(string question) => code == null || !Agent.Busy(root) || MessageBox.Show(W, "Kolk Code arbeitet gerade an einer Aufgabe. Sie wird dabei abgebrochen, der Verlauf bleibt erhalten.\n\n" + question, "Kolk Code arbeitet noch", MessageBoxButton.YesNo, MessageBoxImage.Question, MessageBoxResult.No) == MessageBoxResult.Yes;
        /// Arbeit, für die Chat und Code vorher schließen müssen.
        void Halt(string title, string info, Action work, Action then) { if (job != null || !Free("Trotzdem fortfahren?")) return; ClosePages(); Run(title, info, () => { Agent.Stop(root); work(); }, then); }
        static TextBlock Add(DockPanel p, string text, string color, double size, Dock dock, double left) { var t = new TextBlock { Text = text, Foreground = C(color), FontSize = size, VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(left, 0, 0, 0) }; DockPanel.SetDock(t, dock); p.Children.Add(t); return t; }
        void Choose() {
            if (hw == null) hw = Hardware.Detect(); var man = Setup.Manifest; var g = hw.Gpus.FirstOrDefault(); T("HwGpu").Text = g == null ? "keine erkannt" : $"{g.Name} ({Math.Round(g.VramMiB / 1024.0)} GB)"; T("HwRam").Text = Math.Round(hw.RamGiB) + " GB"; T("HwCpu").Text = hw.Cpu;
            var best = Catalog.Select(man, hw); var list = E<ListBox>("Model"); list.Items.Clear(); var none = new string[0]; string take = best?["id"].S;
            // Was schon installiert ist, bleibt gewählt. Liegt ein passendes Modell neben der Setup-Datei, ist es gemeint. Sonst die Empfehlung.
            if (root.Installed && Catalog.ById(man, root.Install["profile"]["id"].S) != null) take = root.Install["profile"]["id"].S; else if (best != null && !Assets.Ready(best, none, man)) take = man["profiles"].List.FirstOrDefault(p => Catalog.Fits(p, hw) && Assets.Ready(p, none, man))?["id"].S ?? take;
            foreach (var p in man["profiles"].List.Where(p => p["minRamGiB"].N <= hw.RamGiB)) {
                string size = Catalog.SizeGB(p) + " GB"; bool top = p["id"].S == best?["id"].S; var row = new DockPanel(); var a = Add(row, size, "#F2F7FB", 14, Dock.Right, 16); a.Width = 44; a.TextAlignment = TextAlignment.Right;
                Add(row, top ? "Empfohlen für diesen PC" : p["hint"].S, top ? "#9AD3FA" : "#A9C4D8", 13, Dock.Right, 16); Add(row, p["title"].S, "#F2F7FB", 15, Dock.Left, 0).FontWeight = FontWeights.SemiBold;
                var i = new ListBoxItem { Tag = p, Content = row }; AutomationProperties.SetName(i, $"{p["title"].S}, {size}, {p["hint"].S}"); list.Items.Add(i); if (p["id"].S == take) list.SelectedItem = i;
            }
            if (best == null) { B("Go").IsEnabled = false; T("Err1").Text = "Dieser PC hat zu wenig Arbeitsspeicher. Nötig sind mindestens 8 GB RAM."; } Page(1);
        }
        J Chosen => (E<ListBox>("Model").SelectedItem as ListBoxItem)?.Tag as J;
        void Hint() {
            var p = Chosen; if (p == null) return; var dirs = new[] { Path.Combine(X("Path").Text, "models") }; var alt = Catalog.Ollama(p); bool there = Assets.Ready(p, dirs, Setup.Manifest) || alt != null && Assets.Ready(alt, dirs, Setup.Manifest);
            T("ModelHint").Text = there ? "Das Modell liegt schon bereit, Internet ist nicht nötig." : "Das Modell wird von Hugging Face geladen, oder von Ollama, falls das gesperrt ist. Admin-Rechte sind nicht nötig.";
        }
        static string Rest(double s) => s < 60 ? "noch unter 1 Minute" : s < 5400 ? $"noch etwa {Math.Ceiling(s / 60)} Min." : $"noch etwa {s / 3600:N1} Std.";
        void Progress() {
            double p = Math.Min(100, Work.Pct); E<ProgressBar>("Bar").Value = Math.Max(0, p); T("Big").Text = p >= 0 ? Math.Floor(p) + " %" : " "; var l = Work.Current;
            if (l != null) { T("Now").Text = l.Name; T("Stats").Text = $"{l.Done / 1e9:N1} von {l.Size / 1e9:N1} GB, {l.Speed:N0} MB/s" + (l.Speed > 0.05 ? ", " + Rest((l.Size - l.Done) / 1048576.0 / l.Speed) : ""); } else { T("Now").Text = Work.Text; T("Stats").Text = ""; }
            See("Phases", Work.Phase > 0); string[] n = { "", "Programme", "Modell", "Start und Messung" }; for (int i = 1; i <= 3; i++) { var f = T("F" + i); f.Text = (i < Work.Phase ? "\u2713  " : "") + n[i]; f.Foreground = C(i == Work.Phase ? "#FFFFFF" : i < Work.Phase ? "#9AD3FA" : "#7FA3BD"); f.FontWeight = i == Work.Phase ? FontWeights.SemiBold : FontWeights.Normal; }
        }
        /// Lange Arbeit läuft im Hintergrund, damit das Fenster bedienbar bleibt.
        void Run(string title, string info, Action work, Action then) {
            if (job != null) return; T("WorkH").Text = title; T("WorkP").Text = info; See("ErrBox", false); See("Back", false); See("Stop", true); B("Stop").IsEnabled = true; See("Prog", true); Work.Reset(); Progress(); Page(2); E<FrameworkElement>("Side").IsEnabled = false; done = then; job = Task.Run(work);
        }
        void Tick() {
            if (++ticks % 10 == 0 && mode == Mode.Manage && job == null) Watch(); if (job == null) return; Progress(); if (!job.IsCompleted) return; var j = job; job = null; E<FrameworkElement>("Side").IsEnabled = true; if (j.Exception == null) { done(); return; }
            var e = j.Exception.GetBaseException(); bool stop = e is Canceled; T("WorkH").Text = stop ? "Abgebrochen" : "Das hat nicht geklappt"; T("WorkP").Text = stop ? "Schon geladene Teile bleiben erhalten. Beim nächsten Mal geht es dort weiter." : ""; X("ErrBox").Text = e.Message; See("ErrBox", !stop); See("Prog", false); See("Stop", false); See("Back", true);
        }
        bool Home => job == null && E<FrameworkElement>("P3").Visibility == Visibility.Visible;
        static string Dropped(DragEventArgs e) { var f = e.Data.GetData(DataFormats.FileDrop) as string[]; return f?.Length == 1 ? Directory.Exists(f[0]) ? f[0] : Path.GetDirectoryName(f[0]) : null; }
        void Note(string text) { T("DoneP").Text = text; See("Note", text != ""); }
        /// Alle zwei Sekunden: Anzeige links auffrischen und merken, wenn der Agent von außen beendet wurde.
        void Watch() { Status(); Refresh(); if (code == null || Local.Ours(root, code.Service, "opencode") != null) return; bool seen = E<Grid>("Web").Visibility == Visibility.Visible && code.View.Visibility == Visibility.Visible; Drop(ref code); if (seen) Manage("Kolk Code wurde beendet. Klicke links auf Code, um weiterzumachen. Der Verlauf ist gespeichert."); }
        void Status() {
            var i = root.Install; var s = root.State; if (i == null) return; bool on = s?["status"].S == "bereit"; T("RModel").Text = i["profile"]["title"].S;
            T("RState").Text = on ? $"{i["speed"].N:N0} Token/s, {s["ctx"].I:N0} Token Kontext" : "Startet, sobald du sie brauchst"; See("Free", on);
        }
        void Manage(string text = null) {
            var s = root.State; T("Ver").Text = "Version " + root.Version; Status();
            // Belegen andere Programme viel Grafikspeicher, wird die KI langsamer. Das soll man sehen.
            Note(text ?? (s?["status"].S == "bereit" && s["knapp"].B ? "Andere Programme belegen gerade viel Grafikspeicher, deshalb läuft die KI langsamer oder mit kleinerem Gedächtnis. Schließe sie und klicke links unten auf \"Speicher freigeben\", dann startet sie wieder mit voller Leistung." : "")); ShowProjects(); Refresh(); ShowSide(); Page(3);
        }
        string SideFile => root.P(@"state\leiste.json"); string ChatFile => root.P(@"state\chats.json");
        /// Schmal bleiben nur die Symbole.
        void Narrow() { bool n = side["schmal"].B; E<FrameworkElement>("Side").Width = n ? 44 : 256; See("Tree", !n); See("Box", !n); foreach (string b in new[] { "NChat", "NCode", "NProj", "NSet" }) E<RadioButton>(b).ToolTip = n ? E<RadioButton>(b).Content : null; }
        void Fold() { side.Set("schmal", !side["schmal"].B); Narrow(); SaveSide(); }
        void SaveSide() { try { side.Save(SideFile); } catch { } }
        bool Shut(string key) => side["zu"].List.Any(x => x.S.Equals(key, StringComparison.OrdinalIgnoreCase));
        void Flip(string key) { var l = side["zu"].List.Select(x => x.S).ToList(); if (l.RemoveAll(x => x.Equals(key, StringComparison.OrdinalIgnoreCase)) == 0) l.Add(key); side.Set("zu", l.Cast<object>().ToArray()); SaveSide(); ShowSide(); }
        /// Sitzungen im Hintergrund holen, damit das Fenster nie wartet.
        void Refresh() { if (asking || mode != Mode.Manage) return; asking = true; Task.Run(() => { try { return Agent.Sessions(root); } catch { return null; } }).ContinueWith(t => W.Dispatcher.BeginInvoke(new Action(() => { asking = false; if (t.Result == null) return; sessions = t.Result; ShowSide(); }))); }
        void ShowSide() {
            if (editing || side == null) return; bool web = E<Grid>("Web").Visibility == Visibility.Visible; string cur = !web ? "" : chat != null && chat.View.Visibility == Visibility.Visible ? "c" + chat.Id : code != null ? "s" + code.Id : ""; var projects = root.Projects.Take(20).ToList();
            string sign = cur + side + string.Join("|", chats.Concat(sessions).Concat(projects).Select(x => x.ToString())); if (sign == drawn) return; drawn = sign; var list = E<StackPanel>("Recent"); list.Children.Clear();
            Head("Chats", "chats", "Neuer Chat", () => Chat("#/"));
            if (!Shut("chats")) { foreach (var c in Some(chats, "chats")) { string id = c["id"].S; Item(c["name"].S, 12, cur == "c" + id, false, () => Chat("#/chat/" + id), chat == null ? null : (Action<string>)(n => chat.Script($"kolk.rename({Js(id)},{Js(n)})")), chat == null ? null : (Action)(() => chat.Script($"kolk.remove({Js(id)})"))); } if (chats.Count == 0) Empty("Noch keine Chats", 12); More("chats", chats.Count, 12); }
            Head("Code", "code", "Ordner öffnen", PickProject);
            if (!Shut("code")) {
                foreach (var p in projects) {
                    string dir = p["path"].S, name = Path.GetFileName(dir.TrimEnd('\\')); var mine = sessions.Where(x => string.Equals(x["dir"].S, dir, StringComparison.OrdinalIgnoreCase)).ToList(); Group(name == "" ? dir : name, dir, () => Code(dir, null, true)); if (Shut(dir)) continue;
                    foreach (var x in Some(mine, dir)) { string id = x["id"].S; bool live = code != null; Item(x["title"].S, 30, cur == "s" + id, x["run"].B, () => Code(dir, id), !live ? null : (Action<string>)(n => Later(() => Agent.Rename(root, id, n))), !live ? null : (Action)(() => { bool here = code?.Id == id; Later(() => Agent.Delete(root, id), () => { if (here && code != null) Code(dir, null, true); }); })); }
                    if (mine.Count == 0) Empty("Noch keine Sitzungen", 30); More(dir, mine.Count, 30);
                }
                if (projects.Count == 0) Empty("Noch keine Projekte", 12);
            }
        }
        static string Js(string s) => new J(s).ToString();
        async void Later(Action work, Action then = null) { try { await Task.Run(work); } catch (Exception e) { MessageBox.Show(W, e.Message, "Kolk", MessageBoxButton.OK, MessageBoxImage.Error); } then?.Invoke(); Refresh(); }
        readonly HashSet<string> full = new HashSet<string>();
        IEnumerable<J> Some(List<J> l, string key) { return full.Contains(key) ? l : l.Take(6); }
        void More(string key, int count, double left) { if (count <= 6) return; bool all = full.Contains(key); var b = Row(all ? "Weniger anzeigen" : $"Alle {count} anzeigen", left, 13, "#7CC4F5", () => { if (!full.Remove(key)) full.Add(key); drawn = null; ShowSide(); }); E<StackPanel>("Recent").Children.Add(b); }
        void Empty(string text, double left) => E<StackPanel>("Recent").Children.Add(new TextBlock { Text = text, Foreground = C("#7FA3BD"), FontSize = 13, Margin = new Thickness(left, 5, 0, 7) });
        Button Row(string text, double left, double size, string color, Action click) { var b = new Button { Content = new TextBlock { Text = text, FontSize = size, TextTrimming = TextTrimming.CharacterEllipsis }, Height = 30, Padding = new Thickness(left, 0, 30, 0), HorizontalContentAlignment = HorizontalAlignment.Left, Background = Brushes.Transparent, Foreground = C(color) }; AutomationProperties.SetName(b, text); b.Click += (s, e) => click(); return b; }
        Button Small(string icon, string tip, Action click) { var b = new Button { Content = icon, FontFamily = (FontFamily)W.FindResource("Ico"), FontSize = 12, Width = 26, Height = 26, Padding = new Thickness(0), Background = Brushes.Transparent, Foreground = C("#A9C4D8"), HorizontalAlignment = HorizontalAlignment.Right, Margin = new Thickness(0, 0, 2, 0), ToolTip = tip }; AutomationProperties.SetName(b, tip); b.Click += (s, e) => click(); return b; }
        void Fan(string text, string key, double size, string color, double top, FontWeight weight, string tip, Button add) {
            bool shut = Shut(key); var line = new StackPanel { Orientation = Orientation.Horizontal }; line.Children.Add(new TextBlock { Text = shut ? "\uE76C" : "\uE70D", FontFamily = (FontFamily)W.FindResource("Ico"), FontSize = 9, Width = 18, VerticalAlignment = VerticalAlignment.Center, Foreground = C("#7FA3BD") }); line.Children.Add(new TextBlock { Text = text, FontSize = size, FontWeight = weight, MaxWidth = 180, TextTrimming = TextTrimming.CharacterEllipsis });
            var b = Row(text, 12, size, color, () => Flip(key)); b.Content = line; b.ToolTip = tip; AutomationProperties.SetName(b, text + (shut ? " aufklappen" : " zuklappen")); var g = new Grid { Margin = new Thickness(0, top, 0, 0) }; g.Children.Add(b); g.Children.Add(add); E<StackPanel>("Recent").Children.Add(g);
        }
        void Head(string text, string key, string tip, Action add) => Fan(text, key, 12.5, "#7FA3BD", key == "chats" ? 0 : 14, FontWeights.SemiBold, null, Small("\uE710", tip, add));
        void Group(string text, string dir, Action add) => Fan(text, dir, 14, "#DCE9F3", 0, FontWeights.Normal, dir, Small("\uE710", "Neue Sitzung in " + text, add));
        void Item(string text, double left, bool on, bool run, Action open, Action<string> rename, Action remove) {
            if (text == "") text = "Ohne Titel"; var b = Row(text, left, 13.5, on ? "#FFFFFF" : "#C9DCEA", open); b.ToolTip = text; if (on) b.Background = C("#00406E"); var g = new Grid { Margin = new Thickness(0, 0, 0, 1) }; g.Children.Add(b); E<StackPanel>("Recent").Children.Add(g);
            FrameworkElement dot = null; if (run) { dot = new System.Windows.Shapes.Ellipse { Width = 7, Height = 7, Fill = C("#7CC4F5"), HorizontalAlignment = HorizontalAlignment.Right, Margin = new Thickness(0, 0, 11, 0), ToolTip = "Arbeitet gerade" }; g.Children.Add(dot); }
            if (rename == null) return; var menu = new ContextMenu(); void Entry(string t, Action a) { var m = new MenuItem { Header = t }; m.Click += (s, e) => a(); menu.Items.Add(m); }
            Entry("Umbenennen", () => {
                editing = true; var x = new TextBox { Text = text, Height = 30, FontSize = 13.5, Padding = new Thickness(left - 4, 0, 6, 0), VerticalContentAlignment = VerticalAlignment.Center }; g.Children.Clear(); g.Children.Add(x); W.Dispatcher.BeginInvoke(new Action(() => { x.Focus(); x.SelectAll(); }), DispatcherPriority.Input); bool over = false;
                void End(bool save) { if (over) return; over = true; editing = false; drawn = null; string n = x.Text.Trim(); if (save && n != "" && n != text) rename(n); ShowSide(); } x.LostKeyboardFocus += (s, e) => End(true); x.KeyDown += (s, e) => { if (e.Key == System.Windows.Input.Key.Enter) End(true); else if (e.Key == System.Windows.Input.Key.Escape) End(false); };
            });
            Entry("Löschen", () => { if (MessageBox.Show(W, $"\"{text}\" wirklich löschen? Das lässt sich nicht rückgängig machen.", "Löschen", MessageBoxButton.YesNo, MessageBoxImage.Warning, MessageBoxResult.No) == MessageBoxResult.Yes) remove(); });
            b.ContextMenu = menu; var dots = Small("\uE712", "Mehr", () => { menu.PlacementTarget = b; menu.IsOpen = true; }); dots.Opacity = 0; g.Children.Add(dots); g.MouseEnter += (s, e) => { dots.Opacity = 1; if (dot != null) dot.Opacity = 0; }; g.MouseLeave += (s, e) => { dots.Opacity = 0; if (dot != null) dot.Opacity = 1; }; dots.GotKeyboardFocus += (s, e) => dots.Opacity = 1; dots.LostKeyboardFocus += (s, e) => dots.Opacity = 0;
        }
        static string Ago(string when) { if (!DateTime.TryParse(when, out var t)) return ""; int d = (DateTime.Today - t.Date).Days; return d <= 0 ? "Heute" : d == 1 ? "Gestern" : d < 7 ? $"vor {d} Tagen" : t.ToString("d. MMM yyyy", new System.Globalization.CultureInfo("de-DE")); }
        static string Branch(string dir) { try { string h = Util.ReadTrim(Path.Combine(dir, @".git\HEAD")); return h.StartsWith("ref: refs/heads/") ? h.Substring(16) : ""; } catch { return ""; } }
        void ShowProjects() {
            var list = E<StackPanel>("List"); list.Children.Clear(); var all = root.Projects; string open = code == null ? null : sessions.FirstOrDefault(x => x["id"].S == code.Id)?["dir"].S; See("Empty", all.Count == 0); See("Scroll", all.Count > 0);
            foreach (var p in all) {
                string dir = p["path"].S, name = Path.GetFileName(dir.TrimEnd('\\')); bool running = string.Equals(dir, open, StringComparison.OrdinalIgnoreCase); if (name == "") name = dir; var line = new DockPanel();
                var icon = Add(line, "\uE8B7", "#7CC4F5", 20, Dock.Left, 0); icon.FontFamily = (FontFamily)W.FindResource("Ico"); icon.Margin = new Thickness(0, 0, 16, 0);
                Add(line, running ? "Geöffnet" : Ago(p["used"].S), running ? "#9AD3FA" : "#A9C4D8", 13, Dock.Right, 16).Margin = new Thickness(16, 0, 34, 0);
                var text = new StackPanel { VerticalAlignment = VerticalAlignment.Center }; var head = new StackPanel { Orientation = Orientation.Horizontal }; head.Children.Add(new TextBlock { Text = name, FontSize = 16, FontWeight = FontWeights.SemiBold, MaxWidth = 340, TextTrimming = TextTrimming.CharacterEllipsis }); var git = new TextBlock { Foreground = C("#9AD3FA"), FontSize = 12.5, Margin = new Thickness(12, 0, 0, 1), VerticalAlignment = VerticalAlignment.Bottom, MaxWidth = 130, TextTrimming = TextTrimming.CharacterEllipsis }; head.Children.Add(git);
                var path = new TextBlock { Text = Short(dir), Foreground = C("#A9C4D8"), FontSize = 12.5, Margin = new Thickness(0, 2, 0, 0), TextTrimming = TextTrimming.CharacterEllipsis }; text.Children.Add(head); text.Children.Add(path); line.Children.Add(text);
                var b = new Button { Content = line, Height = 66, Padding = new Thickness(18, 0, 12, 0), HorizontalContentAlignment = HorizontalAlignment.Stretch, Background = C("#002A49"), ToolTip = dir }; AutomationProperties.SetName(b, "Projekt " + name); b.Click += (s, e) => Code(dir);
                var x = new Button { Content = "\uE8BB", FontFamily = icon.FontFamily, FontSize = 9, Width = 30, Height = 30, Padding = new Thickness(0), Background = Brushes.Transparent, HorizontalAlignment = HorizontalAlignment.Right, VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(0, 0, 10, 0), ToolTip = "Aus der Liste nehmen. Der Ordner bleibt." }; AutomationProperties.SetName(x, name + " aus der Liste nehmen"); x.Click += (s, e) => { root.Forget(dir); ShowProjects(); ShowSide(); };
                var g = new Grid { Margin = new Thickness(0, 0, 0, 8) }; g.Children.Add(b); g.Children.Add(x); list.Children.Add(g);
                // Netzlaufwerke können hängen. Deshalb im Hintergrund nachsehen, ob es den Ordner noch gibt.
                Task.Run(() => { bool ok = Directory.Exists(dir); string br = ok ? Branch(dir) : ""; W.Dispatcher.BeginInvoke(new Action(() => { git.Text = br; if (!ok) { b.IsEnabled = false; path.Text = "Nicht gefunden: " + Short(dir); } })); });
            }
        }
        static string Short(string dir) { string h = Environment.GetFolderPath(Environment.SpecialFolder.UserProfile) + "\\"; return dir.StartsWith(h, StringComparison.OrdinalIgnoreCase) ? dir.Substring(h.Length).Replace("\\", " \u203A ") : dir; }
        void PickProject() { string last = root.LastFolder, d = Win.PickFolder(W, "Projektordner öffnen", "Ordner öffnen", last == null ? null : Path.GetDirectoryName(last)); if (d != null) Code(d); }
        void Settings() {
            bool back = Setup.CanGoBack(root); string old = Util.ReadTrim(root.P(@"app\vorher.txt")); T("ChgP").Text = root.Install["profile"]["title"].S; T("UpdP").Text = "Installiert ist Version " + root.Version + "."; T("OldP").Text = back ? $"Geht zurück auf {old}, falls die neue Version Probleme macht." : "Es gibt keine frühere Version auf diesem PC."; B("Old").IsEnabled = back; Page(4);
        }
        void Go() {
            string t = X("Path").Text.Trim(); T("Err1").Text = ""; if (Chosen == null) return;
            try {
                if (!Path.IsPathRooted(t)) throw new Exception("Bitte einen vollständigen Ordnerpfad angeben."); if (Directory.Exists(t) && Directory.EnumerateFileSystemEntries(t).Any() && !Directory.Exists(Path.Combine(t, "app"))) throw new Exception("Dieser Ordner enthält schon andere Dateien. Bitte einen leeren Ordner wählen.");
                if (X("Proxy").Text.Trim() != proxyShown) { Proxy.Own = null; Util.Del(Path.Combine(t, @"state\proxy.txt")); Proxy.Set(X("Proxy").Text); proxyShown = X("Proxy").Text.Trim(); } root = new Root(t);
            } catch (Exception e) { T("Err1").Text = e.Message; return; }
            Install(Chosen["id"].S, mode == Mode.Manage ? "Modell wird gewechselt" : "Installation läuft");
        }
        void Install(string id, string title) => Halt(title, "Du kannst nebenbei weiterarbeiten. Ein abgebrochener Download geht später an derselben Stelle weiter.", () => Setup.Install(root, id, !offline, true), () => { if (mode == Mode.Setup) Launch("willkommen"); else if (mode == Mode.Update) Restart(); else Manage(); });
        void Pack() {
            string d = Win.PickFolder(W, "USB-Stick oder Ordner für das Offline-Paket wählen", "Hier speichern"); if (d == null) return; var p = Chosen; string to = Path.Combine(d, "Kolk Offline");
            Run("Offline-Paket wird erstellt", "Das Paket enthält Kolk, alle Programme und das gewählte Modell.", () => Setup.Package(to, p, root), () => { T("WorkH").Text = "Das Offline-Paket ist fertig"; T("WorkP").Text = "Nimm den Ordner \"Kolk Offline\" mit zum anderen PC und starte dort Kolk-Setup.exe. Internet und Admin-Rechte sind nicht nötig."; See("Prog", false); See("Stop", false); See("Back", true); });
        }
        void Update() { string exe = null; Run("Updates", "", () => exe = Setup.Update(root), () => { if (exe == null) { Manage("Alles ist aktuell."); return; } Util.Start(exe, new[] { "aktualisieren", "-Root", root.Dir }).Dispose(); W.Close(); }); }
        void Restart() => Launch(null);
        void Launch(string what) { W.Title = "Kolk wird beendet"; Util.Start(root.Exe, what == null ? new string[0] : new[] { what }, root.Dir).Dispose(); W.Close(); }
        const string First = "Beim ersten Mal lädt das Modell in den Speicher. Das dauert meist unter einer Minute.";
        /// Ohne WebView2 (fehlt auf manchen Windows-10-PCs) öffnet sich die Seite im normalen Browser.
        async void Load(WebSeite p, string nav, string path) {
            p.Moved = ShowSide; p.Message = m => { if (settings && p == chat) ShowChatSettings(); if (!m.Has("chats")) return; chats = m["chats"].List; try { J.Obj("chats", chats.Select(x => x.V).ToArray()).Save(ChatFile); } catch { } ShowSide(); };
            E<Grid>("Web").Children.Add(p.View); Show(p, nav); try { await p.Load(root, path); } catch (Exception x) { if (p == chat) Drop(ref chat); else if (p == code) Drop(ref code); else return; Manage("Die Seite lässt sich nicht öffnen. " + x.Message); }
        }
        bool settings; void ShowChatSettings() { settings = false; chat.Script("kolk.settings()"); }
        /// Ohne Pfad bleibt die Seite, wie sie ist.
        void Chat(string path = null) {
            if (job != null) return; J s = root.State; if (chat != null && s?["status"].S == "bereit" && s["port"].I == chat.Port) { if (path != null) chat.Go(path); Show(chat, "NChat"); return; }
            Mark("NChat"); Run("Chat wird gestartet", First, () => s = Server.Ensure(root), () => {
                if (chat != null && chat.Port == s["port"].I) { if (path != null) chat.Go(path); Show(chat, "NChat"); return; } Drop(ref chat); var p = new WebSeite(s["port"].I, 0, null); if (!WebSeite.Available()) { Win.Open(p.Url(path ?? "")); Manage("Der Chat ist im Browser offen."); return; } chat = p; Load(p, "NChat", path ?? "");
            });
        }
        /// dir leer: zurück zur offenen Sitzung, sonst letztes Projekt. Ein Dienst bedient alle Projekte, deshalb läuft eine begonnene Aufgabe beim Wechseln weiter.
        void Code(string dir, string id = null, bool fresh = false) {
            if (job != null) return; var w = Agent.Running(root); var st = root.State; bool up = code != null && w?["pid"].I == code.Service && st?["status"].S == "bereit" && st["port"].I == w["llm"].I && st["ctx"].I == w["ctx"].I;
            if (dir == null) { if (up) { Show(code, "NCode"); return; } dir = root.WorkFolder(); } string bad = Root.Unfit(dir); if (bad != "") { Manage(bad); return; } root.Used(dir);
            if (up) { if (id != null) { code.Go("?session=" + id); Show(code, "NCode"); return; } string got = null; Later(() => got = Agent.Pick(root, dir, fresh), () => { if (got == null || code == null) return; code.Go("?session=" + got); Show(code, "NCode"); }); return; }
            J a = null; Mark("NCode"); Run("Kolk Code wird gestartet", First, () => { a = Agent.Serve(root, dir); if (id == null) id = Agent.Pick(root, dir, fresh); }, () => {
                if (code != null && code.Service == a["pid"].I) { code.Go("?session=" + id); Show(code, "NCode"); return; } Drop(ref code); var p = new WebSeite(a["port"].I, a["pid"].I, a["password"].S); if (!WebSeite.Available()) { Win.Open(p.Url("?session=" + id)); Manage("Kolk Code ist im Browser offen."); return; } code = p; Load(p, "NCode", "?session=" + id);
            });
        }
        void Terminal() { string dir = root.WorkFolder(); root.Used(dir); Run("Kolk Code wird gestartet", First, () => Agent.Terminal(root, dir), () => W.Close()); }
        /// Nur für Bilder und Tests: Seite als PNG speichern.
        public void Picture(string file, bool settings) {
            if (settings) Settings();
            W.ShowInTaskbar = false; W.WindowStartupLocation = WindowStartupLocation.Manual; W.Left = -3000; W.Show(); W.UpdateLayout(); W.Dispatcher.Invoke(() => { }, DispatcherPriority.ApplicationIdle); var c = (FrameworkElement)W.Content; var b = new RenderTargetBitmap((int)c.ActualWidth, (int)c.ActualHeight, 96, 96, PixelFormats.Pbgra32); var v = new DrawingVisual();
            using (var d = v.RenderOpen()) d.DrawRectangle(W.Background, null, new Rect(0, 0, c.ActualWidth, c.ActualHeight)); b.Render(v); b.Render(c); var n = new PngBitmapEncoder(); n.Frames.Add(BitmapFrame.Create(b)); using (var s = File.Create(file)) n.Save(s); W.Close();
        }
    }
}
