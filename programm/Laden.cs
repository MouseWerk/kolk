// Downloads über curl.exe (gehört zu Windows), Proxy, Prüfsummen und Offline-Pakete.
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Net;
using System.Runtime.InteropServices;
using System.Security.Cryptography;
using System.Text;
using System.Text.RegularExpressions;
using System.Threading;

namespace Kolk {
    /// Reihenfolge: eigene Angabe oder HTTPS_PROXY/ALL_PROXY, sonst die Windows-Einstellung (auch PAC-Skript und automatische Suche).
    /// Die Anmeldung läuft ohne Angabe über das Windows-Konto. Firmen-Zertifikate kennt curl.exe aus dem Windows-Speicher.
    static class Proxy {
        public static Func<Uri, string> Windows = u => { try { var p = WebRequest.GetSystemWebProxy().GetProxy(u); return p != null && p.Authority != u.Authority ? p.AbsoluteUri : null; } catch { return null; } };
        public static string Own { get => Environment.GetEnvironmentVariable("HTTPS_PROXY") ?? ""; set => Environment.SetEnvironmentVariable("HTTPS_PROXY", value); }
        public static string[] Args(string url) {
            string own = Own != "" ? Own : Environment.GetEnvironmentVariable("ALL_PROXY") ?? "";
            // Die Adresse liest curl selbst aus der Umgebung. So steht ein Passwort nicht in der Prozessliste.
            if (own != "") return own.StartsWith("socks") ? new string[0] : own.Contains("@") ? new[] { "--proxy-anyauth" } : new[] { "--proxy-anyauth", "--proxy-user", ":" };
            string p = Windows(new Uri(url)); return p == null ? new string[0] : new[] { "--proxy", p, "--proxy-anyauth", "--proxy-user", ":" };
        }
        public static string Hide(string s) => Regex.Replace(s ?? "", "(://)[^/@]*@", "$1");
        public static void Set(string text) {
            string t = (text ?? "").Trim(); if (t == "") return; if (!Regex.IsMatch(t, "^[a-zA-Z0-9]+://")) t = "http://" + t;
            if (Regex.IsMatch(t, "\\s|\"") || !Uri.TryCreate(t, UriKind.Absolute, out var u) || u.Host == "" || !new[] { "http", "https", "socks4", "socks4a", "socks5", "socks5h" }.Contains(u.Scheme)) throw new Exception("Der Proxy muss so aussehen: proxy.firma.de:8080");
            Own = t.TrimEnd('/');
        }
        // Gemerkt wird nur die Adresse, nie ein Passwort.
        public static void Save(string root) { if (Own != "") Util.Write(Path.Combine(root, @"state\proxy.txt"), Hide(Own)); }
        public static void Restore(string root) { if (Own == "") try { Set(Util.ReadTrim(Path.Combine(root, @"state\proxy.txt"))); } catch { } }
    }

    sealed class NotFound : Exception { public NotFound(string url) : base("Nicht gefunden oder gesperrt: " + url) { } }

    static class Download {
        static string Hint(int code, string detail) {
            if (Regex.IsMatch(detail, @"\b407\b")) return "Der Firmen-Proxy verlangt eine Anmeldung und lehnt das Windows-Konto ab. Trage ihn im Feld \"Proxy\" so ein: http://name:passwort@proxy.firma.de:8080";
            switch (code) {
                case 5: return "Der eingetragene Proxy wurde nicht gefunden.";
                case 6: return "Die Adresse wurde nicht gefunden. Kein Internet, gesperrt, oder es fehlt ein Proxy.";
                case 7: return "Keine Verbindung zum Server oder Proxy.";
                case 28: return "Zeitüberschreitung. Gesperrt, oder es fehlt ein Proxy.";
                case 35: case 60: return "Die gesicherte Verbindung wurde abgelehnt. Prüft die Firma HTTPS, muss ihr Zertifikat in Windows installiert sein.";
                default: return detail.Trim();
            }
        }
        static long Len(string p) => File.Exists(p) ? new FileInfo(p).Length : 0;
        public static void Get(string url, string dest, long size, string label) {
            string curl = Util.System32("curl.exe"), err = Path.GetTempFileName(), hint = ""; int code = 0;
            if (!File.Exists(curl)) throw new Exception("curl.exe fehlt (Windows 10 Version 1803 oder neuer nötig).");
            try {
                for (int t = 1; t <= 8; t++) {
                    if (size > 0 && Len(dest) > size) File.Delete(dest); if (size > 0 && Len(dest) == size) return;
                    // Manche Verbindungen bleiben zäh hängen. Die ersten Versuche brechen dann ab und machen mit einer frischen Verbindung weiter.
                    var a = new List<string> { "-sSL", "--fail", "--ssl-revoke-best-effort", "--stderr", err, "--connect-timeout", "20", "--speed-limit", t <= 3 ? "1500000" : "1000", "--speed-time", "60", "-C", "-", "-o", dest };
                    a.AddRange(Proxy.Args(url)); a.Add(url); var t0 = DateTime.UtcNow; long b0 = Len(dest);
                    using (var p = Util.Start(curl, a)) {
                        try { while (!p.WaitForExit(500)) { long b = Len(dest); double mbs = (b - b0) / 1048576.0 / Math.Max(0.5, (DateTime.UtcNow - t0).TotalSeconds); Work.Report(label + " wird geladen", size > 0 ? 100.0 * b / size : 0, size > 0 ? new Work.Load { Name = label, Done = b, Size = size, Speed = mbs } : null); } }
                        finally { if (!p.HasExited) p.Kill(); }
                        code = p.ExitCode;
                    }
                    if (code == 0) return; hint = Hint(code, File.ReadAllText(err));
                    if (hint.Contains("verlangt eine Anmeldung")) throw new Exception(hint); if (code == 22) throw new NotFound(url);
                    // Kam noch gar nichts an, ist die Seite meist gesperrt. Dann schnell zur nächsten Quelle.
                    if (Len(dest) == 0 && t >= 2) break; Thread.Sleep(1000 * Math.Min(30, 3 * t));
                }
            } finally { try { File.Delete(err); } catch { } }
            throw new Exception($"Download fehlgeschlagen (curl-Fehler {code}). {hint}\n{url}");
        }
        /// Holt nur die ersten vier Bytes. Eine Sperrseite der Firma fällt so auch dann auf, wenn sie als normale Seite ankommt.
        public static bool IsModel(string url) {
            string t = Path.GetTempFileName();
            try {
                var a = new List<string> { "-sL", "--fail", "--ssl-revoke-best-effort", "--connect-timeout", "8", "--max-time", "20", "--max-filesize", "100000", "-r", "0-3", "-o", t }; a.AddRange(Proxy.Args(url)); a.Add(url);
                using (var p = Util.Start(Util.System32("curl.exe"), a)) { p.WaitForExit(); var b = File.ReadAllBytes(t); return p.ExitCode == 0 && b.Length >= 4 && Encoding.ASCII.GetString(b, 0, 4) == "GGUF"; }
            } catch { return false; } finally { try { File.Delete(t); } catch { } }
        }
    }

    /// Ausschnitt einer Datei als eigener Stream: so lässt sich das ZIP hinten in der Setup-Datei direkt lesen.
    sealed class Slice : Stream {
        readonly Stream s; readonly long start, len; long pos;
        public Slice(Stream s, long start, long len) { this.s = s; this.start = start; this.len = len; }
        public override bool CanRead => true; public override bool CanSeek => true; public override bool CanWrite => false; public override long Length => len;
        public override long Position { get => pos; set => pos = value; }
        public override int Read(byte[] b, int o, int n) { n = (int)Math.Min(n, len - pos); if (n <= 0) return 0; s.Position = start + pos; n = s.Read(b, o, n); pos += n; return n; }
        public override long Seek(long o, SeekOrigin w) => pos = w == SeekOrigin.Begin ? o : w == SeekOrigin.Current ? pos + o : len + o;
        public override void Flush() { } public override void SetLength(long v) => throw new NotSupportedException(); public override void Write(byte[] b, int o, int n) => throw new NotSupportedException();
        protected override void Dispose(bool d) { if (d) s.Dispose(); base.Dispose(d); }
    }
    /// Kolk-Setup-Offline.exe trägt hinten ein ZIP mit allen Programmen: Daten, 8 Byte Länge, Kennung "KOLKZIP1".
    static class Attached {
        public static string Exe = System.Reflection.Assembly.GetExecutingAssembly().Location; static long start = -1, len;
        static void Look() {
            if (start >= 0) return;
            using (var s = File.OpenRead(Exe)) { var b = new byte[16]; s.Position = s.Length - 16; s.Read(b, 0, 16); start = s.Length; if (Encoding.ASCII.GetString(b, 8, 8) == "KOLKZIP1") { len = BitConverter.ToInt64(b, 0); start = s.Length - 16 - len; } }
        }
        static ZipArchive Open() => new ZipArchive(new Slice(new FileStream(Exe, FileMode.Open, FileAccess.Read, FileShare.Read, 1 << 20), start, len), ZipArchiveMode.Read);
        public static bool Has(string name) { Look(); if (len == 0) return false; using (var z = Open()) return z.GetEntry(name) != null; }
        public static void Read(string name, Action<Stream> use) { using (var z = Open()) using (var s = z.GetEntry(name).Open()) use(s); }
        /// Nur das Programm selbst, ohne den Anhang.
        public static void CopyBare(string dest) { Look(); using (var i = new Slice(File.OpenRead(Exe), 0, start)) using (var o = File.Create(dest)) i.CopyTo(o, 1 << 20); }
    }

    static class Assets {
        public static readonly string[] Near = NearDirs();
        /// Neben der Setup-Datei können Modelle liegen, einzeln oder im Ordner "payload".
        static string[] NearDirs() { string d = Path.GetDirectoryName(Attached.Exe); return new[] { d, Path.Combine(d, @"payload\models"), Path.Combine(d, @"payload\runtime") }; }
        public static List<string> Parts(J f, long size) {
            int n = (int)Math.Ceiling(f["size"].N / size);
            return Enumerable.Range(1, n).Select(i => f.Has("paket") ? $"{f["paket"].S}-{i}-von-{n}.kolk" : $"{f["sha256"].S.Substring(0, 16)}.{i:000}").ToList();
        }
        public static bool InDir(J f, IEnumerable<string> dirs, long part) => dirs.Concat(Near).Any(d => File.Exists(Path.Combine(d, f["name"].S)) || Parts(f, part).All(x => File.Exists(Path.Combine(d, x))));
        public static bool Ready(J p, IEnumerable<string> dirs, J man) => Catalog.Files(p).All(f => InDir(f, dirs, man["partSize"].L));
        /// Erst nehmen, was schon da ist. Sonst Hugging Face, und wenn das gesperrt ist, die passende Fassung von Ollama.
        public static J Resolve(J p, string[] dirs, J man, bool online) {
            var alt = Catalog.Ollama(p); if (alt == null || Ready(p, dirs, man)) return p; if (Ready(alt, dirs, man)) return alt; if (!online) return p;
            Work.Report("Modellquelle wird geprüft"); if (Download.IsModel(p["files"].List[0]["url"].S)) return p;
            Work.Report("Hugging Face ist nicht erreichbar, das Modell kommt von Ollama"); return alt;
        }
        /// Kopiert Streams hintereinander und prüft dabei die SHA-256-Summe. dest leer = nur prüfen.
        static bool Verified(IEnumerable<Func<Stream>> sources, string dest, J f) {
            long size = f["size"].L, done = 0; int n = 0; var buf = new byte[8 << 20]; string what = dest == null ? "prüfen" : "kopieren und prüfen", name = f["name"].S;
            using (var h = new SHA256CryptoServiceProvider()) using (var o = dest == null ? null : File.Create(dest)) {
                foreach (var open in sources) using (var i = open()) { int r; while ((r = i.Read(buf, 0, buf.Length)) > 0) { h.TransformBlock(buf, 0, r, null, 0); o?.Write(buf, 0, r); done += r; if (n++ % 8 == 0) Work.Report(name + ": " + what, 100.0 * done / size); } }
                h.TransformFinalBlock(buf, 0, 0); return BitConverter.ToString(h.Hash).Replace("-", "").ToLowerInvariant() == f["sha256"].S;
            }
        }
        static Func<Stream> Open(string p) => () => new FileStream(p, FileMode.Open, FileAccess.Read, FileShare.Read, 1 << 20, FileOptions.SequentialScan);
        public static void Split(string src, J f, string dir, long part) {
            Directory.CreateDirectory(dir); var buf = new byte[8 << 20]; long done = 0;
            using (var i = File.OpenRead(src)) foreach (string n in Parts(f, part)) using (var o = File.Create(Path.Combine(dir, n))) { long left = part; int r; while (left > 0 && (r = i.Read(buf, 0, (int)Math.Min(buf.Length, left))) > 0) { o.Write(buf, 0, r); left -= r; done += r; Work.Report(f["name"].S + ": in Teile zerlegen", 100.0 * done / f["size"].N); } }
        }
        static void NeedSpace(string dir, double need) {
            string root = Path.GetPathRoot(Path.GetFullPath(dir)); if (root.StartsWith(@"\\")) return; long free = new DriveInfo(root).AvailableFreeSpace;
            if (free < need + 2147483648.0) throw new Exception($"Zu wenig Platz auf {root}: {(need + 2147483648.0) / 1e9:N1} GB nötig, {free / 1e9:N1} GB frei.");
        }
        [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)] static extern bool CreateHardLink(string link, string target, IntPtr sec);
        /// Reihenfolge: schon installiert, in der Setup-Datei, Offline-Paket (ganz oder geteilt), Original-Quelle, Ollama, GitHub.
        public static string Get(J f, string dir, IEnumerable<string> packages, J man, bool online = true) {
            Directory.CreateDirectory(dir); string name = f["name"].S, sha = f["sha256"].S, dest = Path.Combine(dir, name), ok = dest + ".ok", part = dest + ".part"; long size = f["size"].L, ps = man["partSize"].L;
            string Done() { Util.Del(dest); File.Move(part, dest); Util.Write(ok, sha); return dest; }
            if (File.Exists(dest)) {
                if (new FileInfo(dest).Length == size && (Util.ReadTrim(ok) == sha || Verified(new[] { Open(dest) }, null, f))) { Util.Write(ok, sha); return dest; }
                File.Delete(dest);
            }
            if (Attached.Has(name)) {
                NeedSpace(dir, size); bool good = false; Attached.Read(name, s => good = Verified(new Func<Stream>[] { () => s }, part, f)); if (good) return Done();
                File.Delete(part); throw new Exception("Die Setup-Datei ist beschädigt. Bitte lade sie noch einmal herunter.");
            }
            foreach (string d in packages.Concat(Near)) {
                string whole = Path.Combine(d, name); var src = File.Exists(whole) ? new List<string> { whole } : Parts(f, ps).Select(x => Path.Combine(d, x)).ToList(); if (!src.All(File.Exists)) continue;
                Util.Del(part); bool linked = src.Count == 1 && CreateHardLink(part, src[0], IntPtr.Zero); if (!linked) NeedSpace(dir, size);
                if (linked ? Verified(new[] { Open(part) }, null, f) : Verified(src.Select(Open), part, f)) return Done();
                File.Delete(part); if (!online) throw new Exception("Datei im Offline-Paket ist beschädigt: " + name);
            }
            if (!online) throw new Exception("Fehlt im Offline-Paket: " + name);
            NeedSpace(dir, size - (File.Exists(part) ? new FileInfo(part).Length : 0)); var errors = new List<string>();
            foreach (string source in new[] { "original", "ollama", "GitHub" }) try {
                if (source == "original") Download.Get(f["url"].S, part, size, name);
                else if (source == "ollama") { if (!f.Has("ollama")) continue; Download.Get($"https://registry.ollama.ai/v2/{f["ollama"].S}/blobs/sha256:{sha}", part, size, name); }
                else {
                    if (!man.Has("repo") || !f.Has("paket")) continue; NeedSpace(dir, size * 2.0); var got = new List<string>();
                    foreach (string n in Parts(f, ps)) { string p = Path.Combine(dir, n); Download.Get($"https://github.com/{man["repo"].S}/releases/download/{man["mirrorTag"].S}/{n}", p, Math.Min(ps, size - got.Count * ps), $"{name}, Teil {got.Count + 1}"); got.Add(p); }
                    if (Verified(got.Select(Open), part, f)) { got.ForEach(File.Delete); return Done(); }
                }
                if (Verified(new[] { Open(part) }, null, f)) return Done(); File.Delete(part); errors.Add(source + ": Prüfsumme falsch");
            } catch (Canceled) { throw; } catch (Exception e) { errors.Add(source + ": " + e.Message); }
            throw new Exception(name + " konnte nicht geladen werden.\n" + string.Join("\n", errors));
        }
        public static void Unzip(string zip, string dir) {
            string root = Path.GetFullPath(dir).TrimEnd('\\') + "\\";
            using (var a = ZipFile.OpenRead(zip)) foreach (var e in a.Entries) {
                if (e.Name == "") continue; string t = Path.GetFullPath(Path.Combine(dir, e.FullName)); if (!t.StartsWith(root, StringComparison.OrdinalIgnoreCase)) throw new Exception("Unsicherer Pfad im Archiv: " + e.FullName);
                Directory.CreateDirectory(Path.GetDirectoryName(t)); e.ExtractToFile(t, true);
            }
        }
    }
}
