// Installation, Update, Deinstallation und Offline-Paket. Alles landet in einem Ordner im Benutzerprofil.
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Reflection;
using System.Security.Cryptography;
using System.Text.RegularExpressions;
using System.Threading;
using Microsoft.Win32;

namespace Kolk {
    static class Setup {
        const string AppKey = @"Software\Microsoft\Windows\CurrentVersion\Uninstall\Kolk"; static readonly string[] Msvc = { "msvcp140.dll", "vcruntime140.dll", "vcruntime140_1.dll" };
        static Stream Res(string n) => Assembly.GetExecutingAssembly().GetManifestResourceStream(n);
        static J man; public static J Manifest { get { if (man == null) using (var s = new StreamReader(Res("manifest.json"))) man = J.Parse(s.ReadToEnd()); return man; } }

        static void Unpack(string target, string exe, List<J> files, Root r, string[] pkg, bool online, string label) {
            string mark = Path.Combine(target, ".fertig"), want = string.Join(",", files.Select(f => f["sha256"].S)), cache = r.P("cache"); if (Util.ReadTrim(mark) == want && File.Exists(Path.Combine(target, exe))) return;
            Util.DelDir(target); var zips = files.Select(f => Assets.Get(f, cache, pkg, Manifest, online)).ToList(); string msvc = null;
            // Die Microsoft-Laufzeit liegt bei PyPI. Ist das gesperrt, reicht meist die Fassung, die Windows schon hat.
            try { msvc = Assets.Get(Manifest["msvc"], cache, pkg, Manifest, online); } catch (Canceled) { throw; } catch { if (!Msvc.All(x => File.Exists(Util.System32(x)))) throw; }
            Work.Report(label + " wird entpackt"); foreach (string z in zips) Assets.Unzip(z, target);
            if (msvc != null) using (var a = ZipFile.OpenRead(msvc)) foreach (string n in Msvc) a.Entries.First(e => e.Name == n).ExtractToFile(Path.Combine(target, n), true);
            Util.Write(mark, want); foreach (string z in zips) { Util.Del(z); Util.Del(z + ".ok"); }
        }
        public sealed class Result { public string Model, Runtime; public int Ctx; public double Speed; }
        public static Result Install(Root r, string id, bool online, bool links) {
            if (!Environment.Is64BitOperatingSystem || Environment.GetEnvironmentVariable("PROCESSOR_ARCHITECTURE") != "AMD64") throw new Exception("Dieser PC hat einen ARM-Prozessor. Unterstützt wird bisher nur x64 (Intel/AMD).");
            Work.Report("Hardware wird geprüft"); var hw = Hardware.Detect(); var prof = string.IsNullOrEmpty(id) ? Catalog.Select(Manifest, hw) : Catalog.ById(Manifest, id);
            if (prof == null) throw new Exception(string.IsNullOrEmpty(id) ? "Dieser PC hat zu wenig Arbeitsspeicher. Nötig sind mindestens 8 GB RAM." : "Unbekanntes Modell: " + id);
            foreach (string d in new[] { "app", "runtime", "agent", "models", "state", "logs", "cache" }) Directory.CreateDirectory(r.P(d));
            Proxy.Restore(r.Dir); Proxy.Save(r.Dir); Agent.Stop(r); Server.Stop(r); var pkg = new string[0]; var why = new List<string>(); string load = "", rt = null, rtDir = null, agentDir = null; bool ran = false; Work.Phase = 1;
            foreach (string n in Catalog.Runtimes(hw)) {
                var x = Manifest["runtimes"][n]; string dir = r.P(@"runtime\" + x["dir"].S); try { Unpack(dir, "llama-server.exe", x["files"].List, r, pkg, online, x["title"].S); } catch (Canceled) { throw; } catch (Exception e) { load = e.Message; why.Add(n + ": " + load); continue; }
                ran = true; string o = Test(Path.Combine(dir, "llama-server.exe"), "--list-devices", null, out bool ok); if (ok && (n == "cpu" || o.Contains("MiB free"))) { rt = n; rtDir = x["dir"].S; break; } why.Add($"{n}: startet nicht oder findet keine Grafikkarte. {o.Trim()}");
            }
            if (rt == null) throw new Exception(!ran ? "Das KI-Programm ließ sich nicht laden.\n" + load : $"Kein KI-Programm ließ sich starten. Häufigster Grund: Die Firma erlaubt keine Programme aus dem Benutzerordner (AppLocker). Dann muss die IT den Ordner {r.Dir} freigeben.\n" + string.Join("\n", why));
            ran = false;
            foreach (string v in new[] { "standard", "baseline" }) {
                var a = Manifest["agent"][v]; string dir = r.P(@"agent\" + a["dir"].S); try { Unpack(dir, "opencode.exe", new List<J> { a }, r, pkg, online, Manifest["agent"]["title"].S); } catch (Canceled) { throw; } catch (Exception e) { load = e.Message; continue; }
                ran = true; string o = Test(Path.Combine(dir, "opencode.exe"), "--version", Agent.Env(r), out bool ok); if (ok) { agentDir = a["dir"].S; break; } why.Add($"OpenCode {v}: {o.Trim()}");
            }
            if (agentDir == null) throw new Exception(!ran ? "Der Coding-Agent ließ sich nicht laden.\n" + load : "Der Coding-Agent ließ sich nicht starten.\n" + string.Join("\n", why));
            Work.Phase = 2; string models = r.P("models"); prof = Assets.Resolve(prof, new[] { models }, Manifest, online); foreach (var f in Catalog.Files(prof)) Assets.Get(f, models, pkg, Manifest, online);

            Work.Phase = 3; Work.Report("Programmdateien werden eingerichtet"); string ver = Manifest["version"].S, cur = r.P(@"app\aktuell.txt"), prev = r.Version, app = r.P(@"app\" + ver), file = Path.Combine(app, "install.json"), backup = File.Exists(file) ? File.ReadAllText(file) : null, old = prev != "" && prev != ver && File.Exists(r.P($@"app\{prev}\Kolk.exe")) ? prev : null;
            Directory.CreateDirectory(app);
            foreach (string n in Assembly.GetExecutingAssembly().GetManifestResourceNames().Where(x => x != "Fenster.xaml" && x != "chat.js" && x != "code.js")) { string t = Path.Combine(app, n.Replace('/', '\\')); Directory.CreateDirectory(Path.GetDirectoryName(t)); try { using (var i = Res(n)) using (var o = File.Create(t)) i.CopyTo(o); } catch (IOException) when (File.Exists(t)) { } }
            byte[] before = File.Exists(r.Exe) ? File.ReadAllBytes(r.Exe) : null; string bare = Path.Combine(app, "Kolk.exe"); if (!Same(Attached.Exe, bare)) Attached.CopyBare(bare); Activate(r, bare);
            var info = J.Obj("version", ver, "installed", DateTime.Now.ToString("s"), "runtime", rt, "runtimeDir", rtDir, "agentDir", agentDir, "profile", prof, "hardware", hw.ToJson(), "notes", why.ToArray()); info.Save(file); Util.Write(cur, ver); Server.Forget(r); J s; double speed;
            try {
                Work.Report("Modell wird zum ersten Mal gestartet"); s = Server.Ensure(r); Work.Report("Geschwindigkeit wird gemessen"); speed = Server.Measure(s["port"].I);
                if (s["draft"].B) { // Das Turbo-Modell hilft nicht auf jedem PC. Nur behalten, wenn es wirklich schneller ist.
                    Server.Stop(r); Server.Tune(r, prof["id"].S, false); Work.Report("Vergleich ohne Turbo-Modell"); var s2 = Server.Ensure(r); double v2 = Server.Measure(s2["port"].I);
                    if (speed > v2 * 1.1) { Server.Stop(r); Server.Tune(r, prof["id"].S, true); s = Server.Ensure(r); } else { speed = v2; s = s2; }
                }
            } catch { // Zurück auf den Stand vorher, damit eine laufende Installation nie kaputtgeht.
                Server.Stop(r); if (backup != null) Util.Write(file, backup); else Util.Del(file);
                if (prev != "") { Util.Write(cur, prev); if (before != null) { string t = Path.Combine(r.P("cache"), "Kolk-vorher.exe"); File.WriteAllBytes(t, before); Activate(r, t); File.Delete(t); } } else Util.Del(cur); throw;
            }
            info.Set("speed", speed); info.Set("ctx", s["ctx"].I); info.Save(file); if (old != null) Util.Write(r.P(@"app\vorher.txt"), old); else if (prev != ver) Util.Del(r.P(@"app\vorher.txt"));
            CleanUp(r); try { Util.DelDir(r.P(@"agent-daten\fenster")); } catch { } // Browserprofil aus Versionen vor 2027.2
            foreach (string f in Directory.GetFiles(r.Dir, "Kolk*.cmd").Concat(new[] { r.P("kolk.ico") })) Util.Del(f); if (links) { Shortcuts(r); Register(r, ver); }
            Work.Report("Fertig", 100); return new Result { Model = prof["title"].S, Runtime = rt, Ctx = s["ctx"].I, Speed = speed };
        }
        static string Test(string exe, string arg, IDictionary<string, string> env, out bool ok) { try { string o = Util.Run(exe, arg, out int c, 120, env); ok = c == 0; return o; } catch (Exception e) { ok = false; return e.Message; } }
        static bool Same(string a, string b) => string.Equals(Path.GetFullPath(a), Path.GetFullPath(b), StringComparison.OrdinalIgnoreCase);
        /// Kolk.exe kann gerade laufen. Überschreiben geht dann nicht, umbenennen schon.
        static void Activate(Root r, string from) {
            foreach (string f in Directory.GetFiles(r.Dir, "Kolk.exe.alt*")) try { File.Delete(f); } catch { }
            if (File.Exists(r.Exe)) { if (File.ReadAllBytes(r.Exe).SequenceEqual(File.ReadAllBytes(from))) return; File.Move(r.Exe, r.Exe + ".alt" + DateTime.UtcNow.Ticks); } File.Copy(from, r.Exe);
        }
        static void CleanUp(Root r) {
            var keep = new HashSet<string>(StringComparer.OrdinalIgnoreCase); var versions = new[] { r.Version, Util.ReadTrim(r.P(@"app\vorher.txt")) }.Where(v => v != "").ToList();
            foreach (string v in versions) { var i = J.Try(r.P($@"app\{v}\install.json")); if (i == null) continue; keep.Add(r.P(@"runtime\" + i["runtimeDir"].S)); keep.Add(r.P(@"agent\" + i["agentDir"].S)); foreach (var f in Catalog.Files(i["profile"])) { keep.Add(r.P(@"models\" + f["name"].S)); keep.Add(r.P($@"models\{f["name"].S}.ok")); } keep.Add(r.P(@"app\" + v)); }
            foreach (string d in new[] { "runtime", "agent", "models", "app" }) foreach (string e in Directory.GetFileSystemEntries(r.P(d))) if (!keep.Contains(e) && !e.EndsWith(".part") && !e.EndsWith(".txt")) try { if (Directory.Exists(e)) Directory.Delete(e, true); else File.Delete(e); } catch { }
        }
        static readonly string Desk = Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory), Menu = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Programs), "Kolk");
        static void Shortcuts(Root r) {
            Directory.CreateDirectory(Menu); dynamic sh = Activator.CreateInstance(Type.GetTypeFromProgID("WScript.Shell")); // Ältere Versionen hatten eigene Symbole für Chat und Code. Jetzt steckt alles in einem Fenster.
            foreach (string n in new[] { "Kolk Chat", "Kolk Code" }) foreach (string d in new[] { Menu, Desk }) Util.Del(Path.Combine(d, n + ".lnk"));
            foreach (var i in new[] { new[] { "Kolk", "", r.Exe + ",0", "d" }, new[] { "Kolk Code im Terminal", "terminal", r.Exe + ",0", "" } })
                foreach (string d in i[3] == "d" ? new[] { Menu, Desk } : new[] { Menu }) { dynamic l = sh.CreateShortcut(Path.Combine(d, i[0] + ".lnk")); l.TargetPath = r.Exe; l.Arguments = i[1]; l.WorkingDirectory = r.Dir; l.IconLocation = i[2]; l.WindowStyle = 1; l.Save(); }
        }
        /// Eintrag unter Windows-Einstellungen > Apps, nur für diesen Benutzer.
        static void Register(Root r, string ver) {
            long kb = new DirectoryInfo(r.Dir).EnumerateFiles("*", SearchOption.AllDirectories).Sum(f => f.Length) >> 10;
            using (var k = Registry.CurrentUser.CreateSubKey(AppKey)) {
                foreach (var v in new Dictionary<string, string> { ["DisplayName"] = "Kolk", ["DisplayVersion"] = ver, ["Publisher"] = "MouseWerk", ["DisplayIcon"] = r.Exe, ["InstallLocation"] = r.Dir, ["URLInfoAbout"] = "https://github.com/" + Manifest["repo"].S, ["UninstallString"] = $"\"{r.Exe}\" deinstallieren", ["QuietUninstallString"] = $"\"{r.Exe}\" deinstallieren /S" }) k.SetValue(v.Key, v.Value);
                k.SetValue("NoModify", 1); k.SetValue("NoRepair", 1); k.SetValue("EstimatedSize", (int)Math.Min(int.MaxValue, kb));
            }
        }
        /// Läuft aus einer Kopie im Temp-Ordner, denn ein laufendes Programm kann sich nicht selbst löschen.
        public static void Uninstall(Root r) {
            if (r.Version == "") throw new Exception("In diesem Ordner ist Kolk nicht installiert: " + r.Dir); Agent.Stop(r); Server.Stop(r);
            foreach (var p in Process.GetProcessesByName("Kolk")) if (p.Id != Process.GetCurrentProcess().Id && Local.Ours(r, p.Id, "Kolk") != null) Local.Stop(p);
            using (var k = Registry.CurrentUser.OpenSubKey(AppKey)) if (string.Equals(k?.GetValue("InstallLocation") as string, r.Dir, StringComparison.OrdinalIgnoreCase)) {
                Registry.CurrentUser.DeleteSubKeyTree(AppKey, false); Util.DelDir(Menu); foreach (string n in new[] { "Kolk", "Kolk Chat", "Kolk Code" }) Util.Del(Path.Combine(Desk, n + ".lnk"));
            }
            for (int i = 1; ; i++) try { Util.DelDir(r.Dir); return; } catch when (i < 15) { Thread.Sleep(700); }
        }
        /// Lädt das neue Setup und prüft es. Gibt den Pfad zurück oder null, wenn alles aktuell ist.
        public static string Update(Root r) {
            var m = J.Load(Path.Combine(r.App, "manifest.json")); string dir = r.P(@"cache\update"), url = $"https://github.com/{m["repo"].S}/releases/latest/download/"; Util.DelDir(dir); Directory.CreateDirectory(dir); Proxy.Restore(r.Dir); Work.Report("Suche nach Updates");
            string mf = Path.Combine(dir, "manifest.json"), sums = Path.Combine(dir, "Pruefsummen.txt"), exe = Path.Combine(dir, "Kolk-Setup.exe"); Download.Get(url + "manifest.json", mf, 0, "Versionsliste");
            if (new Version(J.Load(mf)["version"].S) <= new Version(m["version"].S)) return null;
            Download.Get(url + "Pruefsummen.txt", sums, 0, "Prüfsummen"); Download.Get(url + "Kolk-Setup.exe", exe, 0, "Neue Version"); string have; using (var h = SHA256.Create()) using (var s = File.OpenRead(exe)) have = BitConverter.ToString(h.ComputeHash(s)).Replace("-", "").ToLowerInvariant();
            if (!Regex.IsMatch(File.ReadAllText(sums), "^" + have + @"\s+\*?Kolk-Setup\.exe\s*$", RegexOptions.Multiline)) throw new Exception("Das Update ist beschädigt angekommen. Bitte später noch einmal versuchen."); return exe;
        }
        public static bool CanGoBack(Root r) { string v = Util.ReadTrim(r.P(@"app\vorher.txt")); return v != "" && File.Exists(r.P($@"app\{v}\Kolk.exe")); }
        public static void GoBack(Root r) { Agent.Stop(r); Server.Stop(r); string v = Util.ReadTrim(r.P(@"app\vorher.txt")), c = r.Version; Activate(r, r.P($@"app\{v}\Kolk.exe")); Util.Write(r.P(@"app\aktuell.txt"), v); Util.Write(r.P(@"app\vorher.txt"), c); using (var k = Registry.CurrentUser.OpenSubKey(AppKey, true)) k?.SetValue("DisplayVersion", v); }
        public static void Retune(Root r) { Agent.Stop(r); Server.Stop(r); Server.Forget(r); var s = Server.Ensure(r); Work.Report("Geschwindigkeit wird gemessen"); var i = r.Install; i.Set("speed", Server.Measure(s["port"].I)); i.Set("ctx", s["ctx"].I); i.Save(Path.Combine(r.App, "install.json")); }
        /// Offline-Paket für einen anderen PC: diese Setup-Datei, alle Programme und das gewählte Modell.
        public static void Package(string target, J prof, Root r) {
            string rt = Path.Combine(target, @"payload\runtime"), md = Path.Combine(target, @"payload\models"); Directory.CreateDirectory(rt); Directory.CreateDirectory(md); Work.Phase = 1; Attached.CopyBare(Path.Combine(target, "Kolk-Setup.exe"));
            foreach (var f in Catalog.Programs(Manifest)) Assets.Get(f, rt, new string[0], Manifest); Work.Phase = 2; var have = new[] { r.P("models") }; prof = Assets.Resolve(prof, new[] { md }.Concat(have).ToArray(), Manifest, true);
            string drive = Path.GetPathRoot(target); bool fat = !drive.StartsWith(@"\\") && new DriveInfo(drive).DriveFormat == "FAT32";
            foreach (var f in Catalog.Files(prof)) if (fat && f["size"].N >= 4294967296.0) { string tmp = Path.Combine(Path.GetTempPath(), "Kolk-Paket"); Assets.Split(Assets.Get(f, tmp, have, Manifest), f, md, Manifest["partSize"].L); Util.DelDir(tmp); } else Assets.Get(f, md, have, Manifest); // FAT32 kann keine Dateien ab 4 GB.
        }
    }
}
