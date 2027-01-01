// Prüft Modellwahl, Speicherplanung und Dateien. Ohne Angabe laufen alle Tests, die übrigen Befehle nutzt tests/proxy.py.
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Security.Cryptography;
using System.Text.RegularExpressions;

namespace Kolk {
    static class Tests {
        static int bad; static void Check(string n, bool ok, string info = "") { if (!ok) bad++; Console.WriteLine($"{(ok ? "OK     " : "FEHLER ")}{n,-34} {info}"); }
        static string Sha(string f) { using (var h = SHA256.Create()) using (var s = File.OpenRead(f)) return BitConverter.ToString(h.ComputeHash(s)).Replace("-", "").ToLowerInvariant(); }
        static string Try(Action a) { try { a(); return ""; } catch (Exception e) { return e.Message; } }
        static Gpu G(string v, string n, int mb) => new Gpu { Vendor = v, Name = n, VramMiB = mb };
        static void Choice() {
            var man = Setup.Manifest; var none = new Gpu[0]; var iris = G("Intel", "Iris Xe", 128);
            var cases = new (string n, Gpu[] g, double ram, string id, string rt)[] {
                ("RTX 5090", new[] { G("NVIDIA", "RTX 5090", 32607) }, 63.8, "glimmer-max", "cuda"), ("RTX 5080", new[] { G("NVIDIA", "RTX 5080", 16303) }, 31.9, "glimmer", "cuda"), ("RTX 4070 12 GB", new[] { G("NVIDIA", "RTX 4070", 12282) }, 31.8, "glimmer-12gb", "cuda"),
                ("RX 9070 XT", new[] { G("AMD", "RX 9070 XT", 16304) }, 31.8, "glimmer", "vulkan"), ("Laptop RTX 8 GB, 32 GB", new[] { G("NVIDIA", "RTX 2000 Ada", 8188), iris }, 31.6, "qwen4", "cuda"), ("Laptop T500 4 GB, 16 GB", new[] { G("NVIDIA", "T500", 4096) }, 15.7, "minicpm", "cuda"),
                ("Büro-Laptop 32 GB", new[] { iris }, 31.6, "qwen4", "cpu"), ("Büro-Laptop 16 GB", new[] { iris }, 15.7, "minicpm", "cpu"), ("Büro-PC 8 GB", new[] { iris }, 7.8, "bolt", "cpu"), ("Virtueller PC ohne Karte", none, 15.9, "minicpm", "cpu"), ("4 GB RAM", none, 3.9, null, "cpu") };
            foreach (var c in cases) foreach (string src in new[] { "HF", "Ollama" }) {
                var hw = new Hardware { Gpus = c.g.ToList(), RamGiB = c.ram }; var p = Catalog.Select(man, hw); if (src == "Ollama" && (p = Catalog.Ollama(p)) == null) continue; string rt = Catalog.Runtimes(hw)[0], info = ""; bool ok = p?["id"].S == c.id && rt == c.rt;
                if (p != null) {
                    int vram = rt == "cpu" ? 0 : (int)(c.g[0].VramMiB * 0.92), ram = (int)(c.ram * 1024 * 0.6), last = int.MaxValue, lv = 0, n = 0; bool draft = true; Plan x;
                    do { x = Plan.Make(p, vram, ram, lv, draft); if (n == 0) info = $"{p["id"].S,-13}{src,-7}{rt,-7}Kontext {x.Ctx}{(x.Draft ? " + Turbo" : "")}, {(x.OnGpu ? "ganz auf GPU" : x.CpuOnly ? "Prozessor" : "geteilt")}"; if (x.Ctx > last || x.Ctx < 16384) ok = false; last = x.Ctx; lv = x.Draft ? x.Step : x.Step + 1; if (x.Draft) draft = false; } while (!x.GiveUp && ++n < 20);
                    if (n >= 20) ok = false;
                    // Ein früherer Speicherfehler darf nicht zum Aufgeben führen, nur weil später weniger Speicher frei ist.
                    x = Plan.Make(p, 0, ram, 4, false); if (x.GiveUp || x.Ctx < 32768) ok = false;
                }
                Check(c.n, ok, info);
            }
            var gl = Catalog.ById(man, "glimmer"); Plan free = Plan.Make(gl, 15000, 20000, 0, false), busy = Plan.Make(gl, 11900, 12000, 0, false, 800);
            Check("Spiel läuft nebenher", free.Ctx == 131072 && busy.OnGpu && busy.Ctx == 32768, $"Kontext {free.Ctx} -> {busy.Ctx}, bleibt ganz auf GPU");
            var all = man["profiles"].List.SelectMany(p => { var a = Catalog.Ollama(p); return Catalog.Files(p).Concat(a == null ? new List<J>() : Catalog.Files(a)); }).Concat(Catalog.Programs(man)).ToList();
            Check("Katalog vollständig", all.Count > 15 && all.All(f => Regex.IsMatch(f["sha256"].S, "^[0-9a-f]{64}$") && f["size"].L > 0 && f["url"].S.StartsWith("https://")), all.Count + " Dateien");
        }
        static void Files() {
            string t = Path.Combine(Path.GetTempPath(), "kolk-test-" + Guid.NewGuid().ToString("N")), a = t + @"\a", b = t + @"\b", c = t + @"\c", none = t + @"\leer"; foreach (string d in new[] { a, b, c }) Directory.CreateDirectory(d);
            try {
                var x = new byte[25 << 20]; new Random(7).NextBytes(x); File.WriteAllBytes(a + @"\m.bin", x); var f = J.Obj("name", "m.bin", "size", x.Length, "sha256", Sha(a + @"\m.bin"), "url", "https://127.0.0.1:9/x", "paket", "Teil"); var m = J.Obj("partSize", 10 << 20); void Clear() { foreach (string z in Directory.GetFiles(c)) File.Delete(z); }
                Assets.Split(a + @"\m.bin", f, b, 10 << 20); Check("drei Teile", File.Exists(b + @"\Teil-1-von-3.kolk") && Directory.GetFiles(b).Length == 3);
                Check("aus Teilen zusammengesetzt", Sha(Assets.Get(f, c, new[] { b }, m, false)) == f["sha256"].S); Clear(); Check("aus ganzer Datei", Sha(Assets.Get(f, c, new[] { a }, m, false)) == f["sha256"].S); Clear();
                string p2 = b + @"\Teil-2-von-3.kolk"; var y = File.ReadAllBytes(p2); y[99] ^= 1; File.WriteAllBytes(p2, y); Check("beschädigtes Paket erkannt", Try(() => Assets.Get(f, c, new[] { b }, m, false)).Contains("beschädigt") && !File.Exists(c + @"\m.bin"));
                Check("fehlende Datei gemeldet", Try(() => Assets.Get(f, c, new[] { none }, m, false)).Contains("Fehlt")); File.WriteAllBytes(c + @"\m.bin", new byte[x.Length]); Check("kaputte Datei wird ersetzt", Sha(Assets.Get(f, c, new[] { a }, m, false)) == f["sha256"].S); Clear();
                var big = J.Obj("name", "g", "size", 12627774976L, "sha256", new string('a', 64), "paket", "G"); Check("Größen über 2 GB", J.Parse(big.ToString())["size"].L == 12627774976L && Assets.Parts(big, 1900000000).Count == 7 && Assets.Parts(big, 1900000000)[6] == "G-7-von-7.kolk");
                var t0 = DateTime.UtcNow; Check("gesperrte Seite schnell gemeldet", Try(() => Assets.Get(f, c, new string[0], m)).Contains("konnte nicht geladen") && (DateTime.UtcNow - t0).TotalSeconds < 40);
                Check("Anführungszeichen für Windows", Util.Quote(@"C:\a b\") == "\"C:\\a b\\\\\"" && Util.Quote("a\"b") == "\"a\\\"b\"" && Util.Quote("ab") == "ab");
            } finally { Directory.Delete(t, true); }
        }
        static int Main(string[] a) {
            Console.OutputEncoding = new System.Text.UTF8Encoding(false); if (a.Length == 0) { Choice(); Files(); Console.WriteLine(bad == 0 ? "Alles bestanden" : bad + " Fehler"); return bad == 0 ? 0 : 1; }
            string windows = Environment.GetEnvironmentVariable("TEST_WINDOWS_PROXY"); if (!string.IsNullOrEmpty(windows)) Proxy.Windows = u => windows; var f = Setup.Manifest["msvc"];
            for (int i = 0; i < a.Length; i++) { // Befehle der Reihe nach, jeweils mit einer Angabe
                string arg = a[++i]; Console.WriteLine(a[i - 1] + ": " + (Try(() => { switch (a[i - 1]) { case "setze": Proxy.Set(arg); break; case "lade": Download.Get(f["url"].S, arg, f["size"].L, "x"); Console.WriteLine("Hash " + (Sha(arg) == f["sha256"].S)); break; case "merke": Directory.CreateDirectory(arg + @"\state"); Proxy.Save(arg); Console.WriteLine(File.ReadAllText(arg + @"\state\proxy.txt")); break; case "modell": Console.WriteLine("GGUF " + Download.IsModel(arg)); break; } }) is string e && e != "" ? "Fehler " + e : "gut"));
            }
            return 0;
        }
    }
}
