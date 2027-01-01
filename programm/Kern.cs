// Gemeinsame Grundlagen: JSON, Fortschritt, Hardware, Modellwahl, Speicherplanung.
using System;
using System.Collections;
using System.Collections.Generic;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Management;
using System.Runtime.InteropServices;
using System.Text;
using System.Text.RegularExpressions;
using System.Web.Script.Serialization;
using Microsoft.Win32;

namespace Kolk {
    /// Dünne Hülle um JSON, damit sich Werte ohne Typwechsel lesen lassen. Fehlende Werte sind leer statt ein Fehler.
    sealed class J {
        public readonly object V;
        public J(object v) { V = v; }
        static JavaScriptSerializer Ser() => new JavaScriptSerializer { MaxJsonLength = int.MaxValue, RecursionLimit = 64 };
        public static J Parse(string s) => new J(Ser().DeserializeObject(s));
        public static J Load(string path) => Parse(File.ReadAllText(path, Encoding.UTF8));
        public static J Try(string path) { try { return File.Exists(path) ? Load(path) : null; } catch { return null; } }
        public static J Obj(params object[] kv) { var d = new Dictionary<string, object>(); for (int i = 0; i < kv.Length; i += 2) d[(string)kv[i]] = Raw(kv[i + 1]); return new J(d); }
        public static object[] Arr(params object[] x) => x.Select(Raw).ToArray();
        static object Raw(object o) => o is J j ? j.V : o;
        public Dictionary<string, object> D => V as Dictionary<string, object>;
        public bool Has(string k) => D != null && D.TryGetValue(k, out var x) && x != null;
        public J this[string k] { get => new J(Has(k) ? D[k] : null); set => D[k] = value?.V; }
        public void Set(string k, object v) => D[k] = Raw(v);
        public string S => V == null ? "" : Convert.ToString(V, CultureInfo.InvariantCulture);
        public double N => V == null || V as string == "" ? 0 : Convert.ToDouble(V, CultureInfo.InvariantCulture);
        public long L => (long)N;
        public int I => (int)N;
        public bool B => V is bool b && b;
        public bool None => V == null;
        public List<J> List => V is IEnumerable e && !(V is string) && D == null ? e.Cast<object>().Select(x => new J(x)).ToList() : new List<J>();
        public IEnumerable<KeyValuePair<string, J>> Props => D == null ? Enumerable.Empty<KeyValuePair<string, J>>() : D.Select(x => new KeyValuePair<string, J>(x.Key, new J(x.Value)));
        public J Copy() => Parse(ToString());
        public override string ToString() => Ser().Serialize(V);
        public void Save(string path) => Util.Write(path, ToString());
    }

    class Canceled : Exception { public Canceled() : base("Abgebrochen.") { } }

    /// Fortschritt der laufenden Arbeit. Das Fenster liest ihn regelmäßig aus, ohne Fenster landet er im Protokoll.
    static class Work {
        public sealed class Load { public string Name; public long Done, Size; public double Speed; }
        public static volatile string Text = ""; public static volatile bool Cancel; public static volatile int Phase; public static volatile Load Current;
        static double pct = -1; public static double Pct => pct;
        public static Action<string> Log;
        public static void Reset() { Text = "Wird vorbereitet"; Cancel = false; Phase = 0; Current = null; pct = -1; }
        public static void Report(string text, double percent = -1, Load load = null) {
            if (Cancel) throw new Canceled();
            if (percent < 0 && text != Text) Log?.Invoke("> " + text);
            Text = text; pct = percent; Current = load;
        }
    }

    static class Util {
        public static void Write(string path, string text) {
            string tmp = path + ".tmp"; File.WriteAllText(tmp, text, new UTF8Encoding(false));
            if (File.Exists(path)) File.Delete(path); File.Move(tmp, path);
        }
        public static string ReadTrim(string path) { try { return File.Exists(path) ? File.ReadAllText(path).Trim() : ""; } catch { return ""; } }
        public static void Del(string path) { if (File.Exists(path)) File.Delete(path); }
        /// Git und OpenCode legen schreibgeschützte Dateien an, die Windows sonst nicht löscht. Verknüpfte Ordner werden nicht betreten.
        public static void DelDir(string path) { if (!Directory.Exists(path)) return; Unlock(new DirectoryInfo(path)); Directory.Delete(path, true); }
        static void Unlock(DirectoryInfo d) {
            foreach (var e in d.EnumerateFileSystemInfos()) {
                if ((e.Attributes & FileAttributes.ReparsePoint) != 0) continue;
                if ((e.Attributes & FileAttributes.ReadOnly) != 0) e.Attributes &= ~FileAttributes.ReadOnly;
                if (e is DirectoryInfo sub) Unlock(sub);
            }
        }
        public static string System32(string exe) => Path.Combine(Environment.SystemDirectory, exe);
        public static string Quote(string s) {
            if (s.Length > 0 && s.IndexOfAny(new[] { ' ', '\t', '"' }) < 0) return s;
            var b = new StringBuilder("\""); int bs = 0;
            foreach (char c in s) { if (c == '\\') { bs++; continue; } b.Append('\\', c == '"' ? bs * 2 + 1 : bs); bs = 0; b.Append(c); }
            return b.Append('\\', bs * 2).Append('"').ToString();
        }
        public static Process Start(string exe, IEnumerable<string> args, string dir = null, bool hidden = true, IDictionary<string, string> env = null) {
            var i = new ProcessStartInfo(exe, string.Join(" ", args.Select(Quote))) { UseShellExecute = false, CreateNoWindow = hidden, WorkingDirectory = dir ?? Path.GetDirectoryName(exe) };
            if (env != null) foreach (var e in env) i.EnvironmentVariables[e.Key] = e.Value;
            return Process.Start(i);
        }
        /// Führt ein Hilfsprogramm aus und liefert Ausgabe und Fehlertext zusammen.
        public static string Run(string exe, string args, out int code, int seconds = 60, IDictionary<string, string> env = null) {
            var i = new ProcessStartInfo(exe, args) { UseShellExecute = false, CreateNoWindow = true, RedirectStandardOutput = true, RedirectStandardError = true };
            if (env != null) foreach (var e in env) i.EnvironmentVariables[e.Key] = e.Value;
            var b = new StringBuilder();
            using (var p = new Process { StartInfo = i }) {
                DataReceivedEventHandler h = (s, e) => { if (e.Data != null) lock (b) b.AppendLine(e.Data); };
                p.OutputDataReceived += h; p.ErrorDataReceived += h; p.Start(); p.BeginOutputReadLine(); p.BeginErrorReadLine();
                if (!p.WaitForExit(seconds * 1000)) { try { p.Kill(); } catch { } code = -1; } else { p.WaitForExit(); code = p.ExitCode; }
            }
            lock (b) return b.ToString();
        }
        public static IEnumerable<ManagementObject> Wmi(string query) { using (var s = new ManagementObjectSearcher(query)) foreach (ManagementObject o in s.Get()) yield return o; }
    }

    sealed class Gpu { public string Name = "", Vendor = ""; public int VramMiB; }
    sealed class Hardware {
        public List<Gpu> Gpus = new List<Gpu>(); public double RamGiB; public string Cpu = "";
        [StructLayout(LayoutKind.Sequential)] struct Mem { public uint len, load; public ulong total, free, pageTotal, pageFree, virtTotal, virtFree, ext; }
        [DllImport("kernel32.dll")] static extern bool GlobalMemoryStatusEx(ref Mem m);
        static Mem Memory() { var m = new Mem { len = (uint)Marshal.SizeOf(typeof(Mem)) }; GlobalMemoryStatusEx(ref m); return m; }
        public static int FreeRamMiB() => (int)(Memory().free >> 20);
        /// Ab 3,5 GB eigenem Speicher zählt eine Karte. Kleinere Chips (Office-Grafik) bremsen eher.
        public Gpu Main => Gpus.FirstOrDefault(g => g.VramMiB >= 3500);
        public J ToJson() => J.Obj("Gpus", J.Arr(Gpus.Select(g => (object)J.Obj("Name", g.Name, "Vendor", g.Vendor, "VramMiB", g.VramMiB)).ToArray()), "RamGiB", RamGiB, "Cpu", Cpu);
        public static Hardware Detect() {
            var h = new Hardware { RamGiB = Math.Round(Memory().total / 1073741824.0, 1) };
            using (var k = Registry.LocalMachine.OpenSubKey(@"HARDWARE\DESCRIPTION\System\CentralProcessor\0")) h.Cpu = Convert.ToString(k?.GetValue("ProcessorNameString")).Trim();
            using (var c = Registry.LocalMachine.OpenSubKey(@"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}"))
                foreach (string n in c?.GetSubKeyNames() ?? new string[0]) try { using (var k = c.OpenSubKey(n)) {
                    var m = Regex.Match(Convert.ToString(k.GetValue("MatchingDeviceId")), @"^pci\\ven_([0-9a-f]{4})", RegexOptions.IgnoreCase); string name = k.GetValue("DriverDesc") as string;
                    if (!m.Success || name == null) continue;
                    object q = k.GetValue("HardwareInformation.qwMemorySize"); long mem = q is byte[] b && b.Length >= 8 ? BitConverter.ToInt64(b, 0) : q == null || q is byte[] ? 0 : Convert.ToInt64(q);
                    string id = m.Groups[1].Value.ToLowerInvariant();
                    h.Gpus.Add(new Gpu { Name = name, Vendor = id == "10de" ? "NVIDIA" : id == "1002" ? "AMD" : id == "8086" ? "Intel" : "Andere", VramMiB = (int)(mem >> 20) });
                } } catch (System.Security.SecurityException) { }
            string smi = Util.System32("nvidia-smi.exe");
            if (File.Exists(smi)) try {
                string o = Util.Run(smi, "--query-gpu=name,memory.total --format=csv,noheader,nounits", out int code, 20);
                var rows = o.Split('\n').Select(x => x.Split(',')).Where(x => x.Length == 2).ToList();
                if (code == 0 && rows.Count > 0) { h.Gpus.RemoveAll(g => g.Vendor == "NVIDIA"); foreach (var r in rows) h.Gpus.Add(new Gpu { Name = r[0].Trim(), Vendor = "NVIDIA", VramMiB = int.Parse(r[1].Trim()) }); }
            } catch { }
            h.Gpus = h.Gpus.OrderByDescending(g => g.VramMiB).ToList(); return h;
        }
    }

    sealed class Vram {
        public int Free, Hidden, Total;
        /// Nutzen andere Programme die Karte mit, schwankt ihr Bedarf. Mit zu wenig Reserve lagert Windows aus. Gemessen mit einem Spiel nebenher: 39 statt 11 Token/s.
        public int Spare => Hidden > 1000 ? 800 : 0;
        /// Windows meldet den KI-Programmen auch Speicher als frei, den andere Programme gerade nutzen. Wird der belegt,
        /// lagert Windows aus und alles wird extrem langsam. Deshalb zählt der kleinere Wert aus Meldung und echter Belegung.
        public static Vram Detect(string runtimeDir) {
            string o = Util.Run(Path.Combine(runtimeDir, "llama-server.exe"), "--list-devices", out _, 60); int seen = 0, total = 0; string name = "";
            foreach (Match m in Regex.Matches(o, @":\s*(.+?) \((\d+) MiB, (\d+) MiB free\)")) { int f = int.Parse(m.Groups[3].Value); if (f > seen) { seen = f; total = int.Parse(m.Groups[2].Value); name = m.Groups[1].Value; } }
            int real = seen; string smi = Util.System32("nvidia-smi.exe");
            try {
                if (name.Contains("NVIDIA") && File.Exists(smi)) {
                    var v = Util.Run(smi, "--query-gpu=memory.free --format=csv,noheader,nounits", out _, 20).Split('\n').Select(x => int.TryParse(x.Trim(), out int n) ? n : -1).Where(n => n >= 0).ToList(); if (v.Count > 0) real = v.Max();
                } else if (seen > 0) {
                    double used = Util.Wmi("SELECT DedicatedUsage FROM Win32_PerfFormattedData_GPUPerformanceCounters_GPUAdapterMemory").Select(x => Convert.ToDouble(x["DedicatedUsage"])).DefaultIfEmpty(0).Max() / 1048576; if (used < total) real = (int)(total - used);
                }
            } catch { }
            return new Vram { Free = Math.Max(0, Math.Min(seen, real)), Hidden = Math.Max(0, seen - real), Total = total };
        }
    }

    /// Modell aus dem Katalog (manifest.json).
    static class Catalog {
        public static J Select(J man, Hardware hw) => man["profiles"].List.FirstOrDefault(p => Fits(p, hw));
        public static bool Fits(J p, Hardware hw) => p["minVramMiB"].N <= (hw.Main?.VramMiB ?? 0) && p["minRamGiB"].N <= hw.RamGiB;
        public static J ById(J man, string id) => man["profiles"].List.FirstOrDefault(p => p["id"].S == id);
        public static List<J> Files(J p) { var l = p["files"].List; if (p.Has("draft")) l.Add(p["draft"]); return l; }
        public static List<J> Programs(J man) => man["runtimes"].Props.SelectMany(r => r.Value["files"].List).Concat(new[] { man["msvc"], man["agent"]["standard"], man["agent"]["baseline"] }).ToList();
        public static int SizeGB(J p) => (int)Math.Round(Files(p).Sum(f => f["size"].N) / 1e9);
        public static J Ollama(J p) {
            if (p == null || !p.Has("ollama")) return null;
            var v = p.Copy(); foreach (var x in v["ollama"].Props.ToList()) v[x.Key] = x.Value; v.D.Remove("ollama"); return v;
        }
        public static string[] Runtimes(Hardware hw) => hw.Main == null ? new[] { "cpu" } : hw.Main.Vendor == "NVIDIA" ? new[] { "cuda", "vulkan", "cpu" } : new[] { "vulkan", "cpu" };
    }

    /// level ist die kleinste erlaubte Stufe der Leiter. 0 = nur der freie Speicher entscheidet. Nach einem Speicherfehler fällt erst das
    /// Turbo-Modell weg, dann geht es von der benutzten Stufe aus eine tiefer. Stufe 7 rechnet nur mit dem Prozessor, danach ist Schluss.
    sealed class Plan {
        static readonly int[] Ladder = { 131072, 98304, 65536, 49152, 32768, 24576, 16384 };
        public int Ctx, Step; public bool Draft, OnGpu, CpuOnly, GiveUp;
        public static Plan Make(J p, int vram, int ram, int level, bool draftWanted, int spare = 0) {
            double max = p.Has("maxCtx") ? p["maxCtx"].N : Ladder[0], gpu = p["gpuMiB"].N, kv = p["kvBytes"].N; bool onGpu = vram >= gpu + 1200;
            // Passt das Modell nicht ganz auf die Karte, teilen sich Grafik- und Arbeitsspeicher die Last.
            double avail = onGpu ? vram - gpu - 1200 - spare : ram - p["ramMiB"].N - 1500 + Math.Max(0, vram - 1200); bool draft = false; int i = 0;
            if (onGpu && draftWanted && p.Has("draft") && (avail - p["draftMiB"].N) * 1048576 >= 65536 * kv) { avail -= p["draftMiB"].N; draft = true; }
            // 32768 ist der kleinste Startwert. Darunter reicht es für den Coding-Agenten kaum, und gespart wären nur etwa 200 MB. Kleiner wird es erst nach einem Speicherfehler.
            while (i < 4 && (Ladder[i] > max || Ladder[i] * kv > avail * 1048576)) i++;
            int t = Math.Max(i, level); return new Plan { Step = t, Ctx = Ladder[Math.Min(t, Ladder.Length - 1)], Draft = draft, OnGpu = onGpu, CpuOnly = vram <= 0 || t > Ladder.Length - 1, GiveUp = t > Ladder.Length };
        }
    }
}
