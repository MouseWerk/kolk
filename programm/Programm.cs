// Kolk.exe ist Setup und Programm in einem. Liegt sie in einer Installation, öffnet sich Kolk, sonst das Setup.
using System;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Runtime.CompilerServices;
using System.Runtime.Versioning;
using System.Text;
using System.Windows;
[assembly: AssemblyTitle("Kolk")]
[assembly: AssemblyProduct("Kolk")]
[assembly: AssemblyCompany("MouseWerk")]
[assembly: AssemblyCopyright("MouseWerk, MIT-Lizenz")]
[assembly: TargetFramework(".NETFramework,Version=v4.7.2")]

namespace Kolk {
    static class Programm {
        static string Opt(string[] a, string name) { int i = Array.FindIndex(a, x => x.Equals(name, StringComparison.OrdinalIgnoreCase)); return i >= 0 && i + 1 < a.Length ? a[i + 1] : ""; }
        static bool Flag(string[] a, string name) => a.Any(x => x.Equals(name, StringComparison.OrdinalIgnoreCase));
        [STAThread] static int Main(string[] args) {
            // Die WebView2-Bibliotheken stecken in der EXE.
            string here = Path.GetDirectoryName(Attached.Exe), ver = Util.ReadTrim(Path.Combine(here, @"app\aktuell.txt"));
            var known = new System.Collections.Generic.Dictionary<string, Assembly>(); AppDomain.CurrentDomain.AssemblyResolve += (s, e) => { if (known.TryGetValue(e.Name, out var got)) return got; string n = new AssemblyName(e.Name).Name + ".dll"; using (var r = Assembly.GetExecutingAssembly().GetManifestResourceStream(n)) { if (r == null) return null; var b = new MemoryStream(); r.CopyTo(b); return known[e.Name] = Assembly.Load(b.ToArray()); } };
            return Start(args, here, ver);
        }
        [MethodImpl(MethodImplOptions.NoInlining)] static int Start(string[] args, string here, string ver) {
            bool still = Flag(args, "/S"), installed = ver != ""; string cmd = args.Length > 0 && !args[0].StartsWith("-") && !args[0].StartsWith("/") ? args[0].ToLowerInvariant() : "", dir = Opt(args, "-Root"), picture = Opt(args, "-Bild");
            var root = new Root(dir != "" ? dir : installed ? here : Root.Default); string log = Path.Combine(Path.GetTempPath(), "Kolk-Setup.log");
            try {
                Proxy.Set(Opt(args, "-Proxy"));
                if (cmd == "serve") { Server.Supervise(root); return 0; }
                if (cmd == "stop") { Agent.Stop(root); Server.Stop(root); return 0; }
                if (cmd == "deinstallieren") {
                    if (!still && MessageBox.Show($"Gelöscht wird der ganze Ordner {root.Dir} samt Modellen und Chatverläufen des Coding-Agenten. Deine Projektordner bleiben.\n\nKolk wirklich entfernen?", "Kolk entfernen", MessageBoxButton.YesNo, MessageBoxImage.Warning, MessageBoxResult.No) != MessageBoxResult.Yes) return 0;
                    string copy = Path.Combine(Path.GetTempPath(), "Kolk-Entfernen.exe"); Attached.CopyBare(copy); Util.Start(copy, new[] { "entfernen", "-Root", root.Dir }.Concat(still ? new[] { "/S" } : new string[0]), Path.GetTempPath()).Dispose(); return 0;
                }
                if (cmd == "entfernen") {
                    try { Setup.Uninstall(root); if (!still) MessageBox.Show("Kolk ist entfernt.", "Kolk", MessageBoxButton.OK, MessageBoxImage.Information); }
                    finally { // Die Kopie im Temp-Ordner räumt sich kurz nach dem Ende selbst weg.
                        System.Diagnostics.Process.Start(new System.Diagnostics.ProcessStartInfo(Util.System32("cmd.exe"), $"/c ping -n 3 127.0.0.1 >nul & del \"{Attached.Exe}\"") { UseShellExecute = false, CreateNoWindow = true }).Dispose();
                    }
                    return 0;
                }
                if (still) {
                    var b = new StringBuilder(); Work.Log = s => { b.AppendLine(s); File.WriteAllText(log, b.ToString(), Encoding.UTF8); };
                    var r = Setup.Install(root, Opt(args, "-Modell"), !Flag(args, "-Offline"), !Flag(args, "-OhneVerknuepfungen")); Work.Log($"Fertig: {r.Model}\r\n  Kontext {r.Ctx} Token, {r.Speed} Token/s, Laufzeit {r.Runtime}\r\n  Ordner: {root.Dir}"); return 0;
                }
                var mode = cmd == "aktualisieren" ? Mode.Update : installed ? Mode.Manage : Mode.Setup; if (root.Installed) Microsoft.Web.WebView2.Core.CoreWebView2Environment.SetLoaderDllFolderPath(root.App);
                if (mode == Mode.Manage && cmd != "terminal" && picture == "" && Win.Activate(root, cmd)) return 0;
                var app = new Application { ShutdownMode = ShutdownMode.OnLastWindowClose }; app.DispatcherUnhandledException += (s, e) => { e.Handled = true; MessageBox.Show(e.Exception.Message, "Kolk", MessageBoxButton.OK, MessageBoxImage.Error); };
                var w = new Hauptfenster(mode, root, cmd, Flag(args, "-Offline"), picture != ""); if (picture != "") { w.Picture(Path.GetFullPath(picture), cmd == "einstellungen"); return 0; } app.Run(w.W); return 0;
            } catch (Exception e) {
                if (still) File.AppendAllText(log, "Fehler: " + e.Message + "\r\n", Encoding.UTF8); else if (cmd != "serve" && cmd != "stop") MessageBox.Show(e.Message, "Kolk", MessageBoxButton.OK, MessageBoxImage.Error); return 1;
            }
        }
    }
}
