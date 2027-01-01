// Das Kolk-Fenster (Einrichten, Starten, Verwalten) und die eigenen Fenster für Chat und Code.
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
        /// Holt ein schon offenes Kolk-Fenster nach vorn.
        public static bool Activate(string title) {
            for (IntPtr h = IntPtr.Zero; (h = FindWindowEx(IntPtr.Zero, h, null, title)) != IntPtr.Zero;) { GetWindowThreadProcessId(h, out int id); try { if (Process.GetProcessById(id).ProcessName != "Kolk") continue; } catch { continue; } if (IsIconic(h)) ShowWindow(h, 9); SetForegroundWindow(h); return true; }
            return false;
        }
        public static void Dark(Window w) { var h = new WindowInteropHelper(w).EnsureHandle(); int on = 1, color = 0x331D00, text = 0xFBF7F2; DwmSetWindowAttribute(h, 20, ref on, 4); DwmSetWindowAttribute(h, 35, ref color, 4); DwmSetWindowAttribute(h, 36, ref text, 4); }
        static List<BitmapFrame> icons; static List<BitmapFrame> Icons { get { if (icons == null) using (var s = Assembly.GetExecutingAssembly().GetManifestResourceStream("kolk.ico")) icons = BitmapDecoder.Create(s, BitmapCreateOptions.None, BitmapCacheOption.OnLoad).Frames.OrderBy(f => f.PixelWidth).ToList(); return icons; } }
        public static BitmapFrame Small => Icons.First(f => f.PixelWidth >= 32); public static BitmapFrame Large => Icons.Last();
        public static void Open(string url) { try { Process.Start(new ProcessStartInfo(url) { UseShellExecute = true }); } catch { } }
        public static string PickFolder(string text) { using (var d = new System.Windows.Forms.FolderBrowserDialog { Description = text }) return d.ShowDialog() == System.Windows.Forms.DialogResult.OK ? d.SelectedPath : null; }
    }

    /// Eigenes Fenster für Chat oder Code. Es zeigt nur Seiten von diesem PC, alles andere geht in den normalen Browser.
    sealed class WebFenster : Window {
        readonly Root root; readonly string sizeFile; readonly int service; readonly WebView2 view = new WebView2 { DefaultBackgroundColor = System.Drawing.Color.FromArgb(0, 22, 38) };
        WebFenster(Root r, string title, string url, int service) {
            root = r; this.service = service; Title = title; Icon = Win.Large; Background = new SolidColorBrush(Color.FromRgb(0, 22, 38)); WindowStartupLocation = WindowStartupLocation.CenterScreen; Content = view; MinWidth = 480; MinHeight = 400;
            sizeFile = r.P(@"state\fenster-" + (service == 0 ? "chat" : "code") + ".txt"); var z = Util.ReadTrim(sizeFile).Split(' '); var area = SystemParameters.WorkArea;
            Width = Math.Min(area.Width, z.Length == 3 && double.TryParse(z[0], out double w) ? w : 1280); Height = Math.Min(area.Height, z.Length == 3 && double.TryParse(z[1], out double h) ? h : 860); if (z.Length == 3 && z[2] == "max") WindowState = WindowState.Maximized;
            SourceInitialized += (s, e) => Win.Dark(this); Loaded += async (s, e) => { try { await Load(url); } catch (Exception x) { MessageBox.Show(this, "Das Fenster lässt sich nicht öffnen. " + x.Message, title); Close(); } };
            Closing += (s, e) => { var b = RestoreBounds; if (!b.IsEmpty) try { Util.Write(sizeFile, $"{(int)b.Width} {(int)b.Height} {(WindowState == WindowState.Maximized ? "max" : "normal")}"); } catch { } };
            Closed += (s, e) => { view.Dispose(); if (service != 0 && (J.Try(r.P(@"state\fenster.json"))?["pid"].I ?? 0) == service) try { Agent.Stop(r); } catch { } };
            if (service != 0) { // Endet der Dienst dahinter, etwa beim Wechsel des Ordners, ist auch das Fenster überflüssig.
                var t = new DispatcherTimer { Interval = TimeSpan.FromSeconds(2) }; t.Tick += (s, e) => { if (Local.Ours(r, service, "opencode") == null) { t.Stop(); Close(); } }; t.Start(); Closed += (s, e) => t.Stop();
            }
        }
        async Task Load(string url) {
            var o = new CoreWebView2EnvironmentOptions("--no-proxy-server --disable-background-networking") { Language = "de-DE", AreBrowserExtensionsEnabled = false }; await view.EnsureCoreWebView2Async(await CoreWebView2Environment.CreateAsync(null, root.P(@"agent-daten\webview"), o));
            var c = view.CoreWebView2; c.Settings.IsReputationCheckingRequired = false; c.Settings.IsStatusBarEnabled = false; c.Settings.IsPasswordAutosaveEnabled = false; c.Settings.IsGeneralAutofillEnabled = false;
            string host = "http://127.0.0.1:" + new Uri(url).Port + "/";
            c.NavigationStarting += (s, e) => { if (!e.Uri.StartsWith(host) && !e.Uri.StartsWith("blob:") && e.Uri != "about:blank") { e.Cancel = true; if (e.Uri.StartsWith("http")) Win.Open(e.Uri); } };
            c.NewWindowRequested += (s, e) => { e.Handled = true; if (e.Uri.StartsWith(host)) c.Navigate(e.Uri); else if (e.Uri.StartsWith("http")) Win.Open(e.Uri); };
            // Beim ersten Mal ist das dunkelblaue Thema gewählt. In den Einstellungen lässt es sich ändern.
            if (service != 0) await c.AddScriptToExecuteOnDocumentCreatedAsync("try{const k='opencode.global.dat:rune.settings';if(!localStorage[k])localStorage[k]=JSON.stringify({theme:'nightowl',appearance:'dark'})}catch(e){}");
            else using (var j = new StreamReader(Assembly.GetExecutingAssembly().GetManifestResourceStream("chat.js"))) await c.AddScriptToExecuteOnDocumentCreatedAsync(j.ReadToEnd());
            c.Profile.PreferredColorScheme = CoreWebView2PreferredColorScheme.Dark; c.Navigate(url); view.Focus();
        }
        static bool HasWebView() { try { return !string.IsNullOrEmpty(CoreWebView2Environment.GetAvailableBrowserVersionString()); } catch { return false; } }
        /// Ohne WebView2 (fehlt auf manchen Windows-10-PCs) öffnet sich die Seite im normalen Browser.
        public static Window Show(Root r, string title, string url, int service) { if (!HasWebView()) { Win.Open(url); return null; } var w = new WebFenster(r, title, url, service); w.Show(); w.Activate(); return w; }
    }

    enum Mode { Setup, Manage, Update }

    sealed class Hauptfenster {
        public readonly Window W; readonly Dictionary<string, FrameworkElement> el = new Dictionary<string, FrameworkElement>(); readonly Mode mode; Root root; readonly string start; readonly bool offline, still; Hardware hw; Task job; Action done; string proxyShown; readonly DispatcherTimer tick = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(200) };
        T E<T>(string n) where T : FrameworkElement { if (!el.TryGetValue(n, out var x)) el[n] = x = (FrameworkElement)W.FindName(n); return (T)x; }
        TextBlock T(string n) => E<TextBlock>(n); Button B(string n) => E<Button>(n); TextBox X(string n) => E<TextBox>(n); void See(string n, bool on) => E<FrameworkElement>(n).Visibility = on ? Visibility.Visible : Visibility.Collapsed;
        static SolidColorBrush C(string s) => (SolidColorBrush)new BrushConverter().ConvertFromString(s);

        public Hauptfenster(Mode mode, Root root, string start, bool offline, bool still = false) {
            this.mode = mode; this.root = root; this.start = start; this.offline = offline; this.still = still; using (var s = Assembly.GetExecutingAssembly().GetManifestResourceStream("Fenster.xaml")) W = (Window)XamlReader.Load(s);
            W.Icon = Win.Large; E<Image>("Logo").Source = Win.Small; T("Ver").Text = "Version " + Setup.Manifest["version"].S; X("Path").Text = root.Dir; Proxy.Restore(root.Dir); X("Proxy").Text = proxyShown = Proxy.Hide(Proxy.Own);
            B("Close").Click += (s, e) => W.Close(); B("Min").Click += (s, e) => W.WindowState = WindowState.Minimized; B("Go").Click += (s, e) => Go(); B("Stop").Click += (s, e) => { Work.Cancel = true; B("Stop").IsEnabled = false; }; B("Back").Click += (s, e) => { if (mode == Mode.Setup && !root.Installed) Page(1); else Manage(); };
            B("Browse").Click += (s, e) => { string d = Win.PickFolder("Wohin soll Kolk installiert werden?"); if (d != null) X("Path").Text = Path.Combine(d, "Kolk"); }; B("Pack").Click += (s, e) => Pack(); E<ListBox>("Model").SelectionChanged += (s, e) => Hint();
            B("Chat").Click += (s, e) => Chat(); B("Code").Click += (s, e) => Code(root.LastFolder); B("Folder").Click += (s, e) => Code(null); B("Free").Click += (s, e) => Run("Speicher wird freigegeben", "", () => { Agent.Stop(root); Server.Stop(root); }, () => Manage());
            B("Tune").Click += (s, e) => Run("Neue Anpassung", "Schließe vorher Spiele und andere große Programme, dann wird das Ergebnis am besten.", () => Setup.Retune(root), () => Manage()); B("Upd").Click += (s, e) => Update(); B("Old").Click += (s, e) => { if (!Setup.CanGoBack(root)) T("DoneP").Text = "Es gibt keine frühere Version."; else Run("Vorherige Version", "", () => Setup.GoBack(root), Restart); };
            B("Chg").Click += (s, e) => { X("Path").IsEnabled = B("Browse").IsEnabled = false; B("Go").Content = "Wechseln"; T("SetH").Text = "Modell wechseln"; Choose(); };
            W.Closing += (s, e) => { if (job != null) { e.Cancel = true; Work.Cancel = true; B("Stop").IsEnabled = false; T("WorkP").Text = "Wird abgebrochen. Danach kannst du das Fenster schließen."; } };
            tick.Tick += (s, e) => Tick(); tick.Start(); if (mode == Mode.Setup) Choose(); else { E<FrameworkElement>("Steps").Visibility = Visibility.Hidden; if (mode == Mode.Manage) Manage(); else Page(2); }
            W.ContentRendered += (s, e) => { if (mode == Mode.Update) Install(root.Install["profile"]["id"].S, "Update auf " + Setup.Manifest["version"].S); else if (start == "chat") Chat(); else if (start == "code") Code(root.LastFolder); else if (start == "terminal") Terminal(); };
        }
        void Page(int n) {
            for (int i = 1; i <= 3; i++) { See("P" + i, i == n); T("S" + i).Foreground = i == n ? Brushes.White : C("#7FA3BD"); T("S" + i).FontWeight = i == n ? FontWeights.SemiBold : FontWeights.Normal; }
            if (!still && SystemParameters.ClientAreaAnimation) E<FrameworkElement>("P" + n).BeginAnimation(UIElement.OpacityProperty, new DoubleAnimation(0, 1, TimeSpan.FromMilliseconds(160)));
        }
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
            if (job != null) return; T("WorkH").Text = title; T("WorkP").Text = info; See("ErrBox", false); See("Back", false); See("Stop", true); B("Stop").IsEnabled = true; See("Prog", true); Work.Reset(); Progress(); Page(2); done = then; job = Task.Run(work);
        }
        void Tick() {
            if (job == null) return; Progress(); if (!job.IsCompleted) return; var j = job; job = null; if (j.Exception == null) { done(); return; }
            var e = j.Exception.GetBaseException(); bool stop = e is Canceled; T("WorkH").Text = stop ? "Abgebrochen" : "Das hat nicht geklappt"; T("WorkP").Text = stop ? "Schon geladene Teile bleiben erhalten. Beim nächsten Mal geht es dort weiter." : ""; X("ErrBox").Text = e.Message; See("ErrBox", !stop); See("Prog", false); See("Stop", false); See("Back", true);
        }
        void ShowDone(string head, string text, bool manage) { var i = root.Install; T("RModel").Text = i["profile"]["title"].S; T("RSpeed").Text = $"{i["speed"].N:N0} Token pro Sekunde"; T("RCtx").Text = $"{i["ctx"].I:N0} Token"; T("DoneH").Text = head; T("DoneP").Text = text; See("Manage", manage); string d = root.LastFolder; T("Proj").Text = d == null ? "Projektordner wählen und loslegen" : "Weiter in " + d; B("Folder").Visibility = d == null ? Visibility.Hidden : Visibility.Visible; Page(3); }
        void Manage(string text = null) {
            // Belegen andere Programme so viel Grafikspeicher, dass das Modell nicht mehr ganz auf die Karte passt, wird es langsam. Das soll man sehen.
            T("Ver").Text = "Version " + root.Version; if (text == null) text = root.State?["knapp"].B == true ? "Andere Programme belegen gerade viel Grafikspeicher, deshalb läuft die KI langsamer oder mit kleinerem Gedächtnis. Schließe sie und klicke auf \"Speicher freigeben\", dann startet sie wieder mit voller Leistung." : "Alles läuft nur auf diesem PC."; ShowDone("Was möchtest du machen?", text, true);
        }
        void Go() {
            string t = X("Path").Text.Trim(); T("Err1").Text = ""; if (Chosen == null) return;
            try {
                if (!Path.IsPathRooted(t)) throw new Exception("Bitte einen vollständigen Ordnerpfad angeben."); if (Directory.Exists(t) && Directory.EnumerateFileSystemEntries(t).Any() && !Directory.Exists(Path.Combine(t, "app"))) throw new Exception("Dieser Ordner enthält schon andere Dateien. Bitte einen leeren Ordner wählen.");
                if (X("Proxy").Text.Trim() != proxyShown) { Proxy.Own = null; Util.Del(Path.Combine(t, @"state\proxy.txt")); Proxy.Set(X("Proxy").Text); proxyShown = X("Proxy").Text.Trim(); } root = new Root(t);
            } catch (Exception e) { T("Err1").Text = e.Message; return; }
            Install(Chosen["id"].S, mode == Mode.Manage ? "Modell wird gewechselt" : "Installation läuft");
        }
        void Install(string id, string title) => Run(title, "Du kannst nebenbei weiterarbeiten. Ein abgebrochener Download geht später an derselben Stelle weiter.", () => Setup.Install(root, id, !offline, true), () => { if (mode == Mode.Setup) ShowDone("Deine KI ist bereit", "Auf dem Desktop findest du jetzt \"Kolk\", \"Kolk Chat\" und \"Kolk Code\".", false); else if (mode == Mode.Update) Restart(); else Manage(); });
        void Pack() {
            string d = Win.PickFolder("USB-Stick oder Ordner für das Offline-Paket wählen"); if (d == null) return; var p = Chosen; string to = Path.Combine(d, "Kolk Offline");
            Run("Offline-Paket wird erstellt", "Das Paket enthält Kolk, alle Programme und das gewählte Modell.", () => Setup.Package(to, p, root), () => { T("WorkH").Text = "Das Offline-Paket ist fertig"; T("WorkP").Text = "Nimm den Ordner \"Kolk Offline\" mit zum anderen PC und starte dort Kolk-Setup.exe. Internet und Admin-Rechte sind nicht nötig."; See("Prog", false); See("Stop", false); See("Back", true); });
        }
        void Update() { string exe = null; Run("Updates", "", () => exe = Setup.Update(root), () => { if (exe == null) { Manage("Alles ist aktuell."); return; } Util.Start(exe, new[] { "aktualisieren", "-Root", root.Dir }).Dispose(); W.Close(); }); }
        void Restart() => Launch(null);
        void Launch(string what) { Util.Start(root.Exe, what == null ? new string[0] : new[] { what }, root.Dir).Dispose(); W.Close(); }
        /// Aus dem Setup heraus startet immer das installierte Programm.
        bool Handed(string what) { if (mode == Mode.Manage) return false; Launch(what); return true; }
        const string First = "Beim ersten Mal lädt das Modell in den Speicher. Das dauert meist unter einer Minute.";
        void Chat() { if (Handed("chat")) return; if (Win.Activate("Kolk Chat") && root.State?["status"].S == "bereit") { W.Close(); return; } J s = null; Run("Kolk Chat wird gestartet", First, () => s = Server.Ensure(root), () => { WebFenster.Show(root, "Kolk Chat", $"http://127.0.0.1:{s["port"].I}/", 0); W.Close(); }); }
        void Code(string dir) {
            if (Handed("code")) return; if (dir == null && (dir = Win.PickFolder("In welchem Projektordner soll die KI arbeiten?")) == null) return; root.LastFolder = dir; int before = J.Try(root.P(@"state\fenster.json"))?["pid"].I ?? 0; J a = null;
            Run("Kolk Code wird gestartet", First, () => a = Agent.Serve(root, dir), () => { if (a["pid"].I != before || !Win.Activate("Kolk Code")) WebFenster.Show(root, "Kolk Code", $"http://127.0.0.1:{a["port"].I}/#token={a["password"].S}", a["pid"].I); W.Close(); });
        }
        void Terminal() { string dir = Win.PickFolder("In welchem Projektordner soll die KI arbeiten?"); if (dir == null) { W.Close(); return; } Run("Kolk Code wird gestartet", First, () => Agent.Terminal(root, dir), () => W.Close()); }
        /// Nur für Bilder und Tests: Seite als PNG speichern.
        public void Picture(string file) {
            W.ShowInTaskbar = false; W.WindowStartupLocation = WindowStartupLocation.Manual; W.Left = -3000; W.Show(); W.UpdateLayout(); W.Dispatcher.Invoke(() => { }, DispatcherPriority.ApplicationIdle); var c = (FrameworkElement)W.Content; var b = new RenderTargetBitmap((int)c.ActualWidth, (int)c.ActualHeight, 96, 96, PixelFormats.Pbgra32); var v = new DrawingVisual();
            using (var d = v.RenderOpen()) d.DrawRectangle(W.Background, null, new Rect(0, 0, c.ActualWidth, c.ActualHeight)); b.Render(v); b.Render(c); var n = new PngBitmapEncoder(); n.Frames.Add(BitmapFrame.Create(b)); using (var s = File.Create(file)) n.Save(s); W.Close();
        }
    }
}
