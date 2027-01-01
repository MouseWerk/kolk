// Kolk-Setup.exe: packt die angehängten Dateien in einen Temp-Ordner und öffnet den Einrichtungsassistenten.
// Ganz hinten in der EXE: ZIP, 8 Byte Länge, Kennung "KOLKZIP1". /S installiert ohne Fenster, Protokoll: %TEMP%\Kolk-Setup.log
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.IO;
using System.IO.Compression;
using System.Reflection;
using System.Text;
using System.Threading;
using System.Windows.Forms;
[assembly: AssemblyTitle("Kolk Setup")]
[assembly: AssemblyProduct("Kolk")]
[assembly: AssemblyCompany("MouseWerk")]
[assembly: AssemblyCopyright("MouseWerk, MIT-Lizenz")]

class Ausschnitt : Stream {
    readonly Stream s; readonly long start, len; long pos;
    public Ausschnitt(Stream s, long start, long len) { this.s = s; this.start = start; this.len = len; }
    public override bool CanRead { get { return true; } }
    public override bool CanSeek { get { return true; } }
    public override bool CanWrite { get { return false; } }
    public override long Length { get { return len; } }
    public override long Position { get { return pos; } set { pos = value; } }
    public override int Read(byte[] b, int o, int n) {
        n = (int)Math.Min(n, len - pos); if (n <= 0) return 0;
        s.Position = start + pos; n = s.Read(b, o, n); pos += n; return n;
    }
    public override long Seek(long o, SeekOrigin w) { pos = w == SeekOrigin.Begin ? o : w == SeekOrigin.Current ? pos + o : len + o; return pos; }
    public override void Flush() { }
    public override void SetLength(long v) { throw new NotSupportedException(); }
    public override void Write(byte[] b, int o, int n) { throw new NotSupportedException(); }
}
class Fenster : Form {
    public volatile int Prozent; readonly float z; readonly Image bild;
    public Fenster() {
        using (Graphics g = CreateGraphics()) z = g.DpiX / 96f;
        FormBorderStyle = FormBorderStyle.None; StartPosition = FormStartPosition.CenterScreen; AutoScaleMode = AutoScaleMode.None;
        ClientSize = new Size((int)(420 * z), (int)(132 * z)); BackColor = Color.FromArgb(0, 29, 51); DoubleBuffered = true; Text = "Kolk Setup";
        Icon = Icon.ExtractAssociatedIcon(Application.ExecutablePath); bild = new Icon(Icon, 48, 48).ToBitmap();
        var t = new System.Windows.Forms.Timer(); t.Interval = 100; t.Tick += delegate { Invalidate(); }; t.Start();
    }
    protected override void OnPaint(PaintEventArgs e) {
        Graphics g = e.Graphics; g.InterpolationMode = System.Drawing.Drawing2D.InterpolationMode.HighQualityBicubic;
        g.DrawImage(bild, 28 * z, 28 * z, 44 * z, 44 * z);
        using (var f = new Font("Segoe UI Semibold", 13f)) TextRenderer.DrawText(g, "Kolk wird vorbereitet", f, new Point((int)(88 * z), (int)(36 * z)), Color.FromArgb(242, 247, 251));
        using (var b = new SolidBrush(Color.FromArgb(0, 54, 92))) g.FillRectangle(b, 28 * z, 96 * z, 364 * z, 6 * z);
        using (var b = new SolidBrush(Color.FromArgb(74, 168, 232))) g.FillRectangle(b, 28 * z, 96 * z, 364 * z * Prozent / 100f, 6 * z);
    }
}
static class Setup {
    static void Auspacken(string exe, string ziel, Fenster f) {
        using (var s = new FileStream(exe, FileMode.Open, FileAccess.Read, FileShare.Read, 1 << 20)) {
            var ende = new byte[16]; s.Position = s.Length - 16; if (s.Read(ende, 0, 16) != 16 || Encoding.ASCII.GetString(ende, 8, 8) != "KOLKZIP1") throw new Exception("Die Setup-Datei ist unvollständig. Bitte lade sie noch einmal herunter.");
            long len = BitConverter.ToInt64(ende, 0), start = s.Length - 16 - len, fertig = 0, alles = 1;
            string basis = Path.GetFullPath(ziel).TrimEnd('\\') + "\\"; var buf = new byte[1 << 20];
            using (var z = new ZipArchive(new Ausschnitt(s, start, len), ZipArchiveMode.Read)) {
                foreach (var e in z.Entries) alles += e.Length;
                var d = new DriveInfo(Path.GetPathRoot(basis)); if (d.AvailableFreeSpace < alles + (200L << 20)) throw new Exception("Auf Laufwerk " + d.Name + " ist zu wenig Platz zum Entpacken.");
                foreach (var e in z.Entries) {
                    if (e.Name.Length == 0) continue;
                    string p = Path.GetFullPath(Path.Combine(ziel, e.FullName)); if (!p.StartsWith(basis, StringComparison.OrdinalIgnoreCase)) throw new Exception("Unsicherer Pfad in der Setup-Datei.");
                    Directory.CreateDirectory(Path.GetDirectoryName(p));
                    using (var i = e.Open()) using (var o = File.Create(p)) { int n; while ((n = i.Read(buf, 0, buf.Length)) > 0) { o.Write(buf, 0, n); fertig += n; if (f != null) f.Prozent = (int)(100 * fertig / alles); } }
                }
            }
        }
    }
    [STAThread] static int Main(string[] args) {
        Application.EnableVisualStyles();
        string exe = Application.ExecutablePath, tmp = Path.Combine(Path.GetTempPath(), "Kolk-Setup-" + Guid.NewGuid().ToString("N").Substring(0, 8));
        var rest = new List<string>(args); bool still = rest.RemoveAll(delegate(string a) { return a.ToUpperInvariant() == "/S"; }) > 0;
        Fenster f = null; int code = 1;
        try {
            // Reste eines abgebrochenen Setups wegräumen, aber kein laufendes stören.
            foreach (string d in Directory.GetDirectories(Path.GetTempPath(), "Kolk-Setup-????????")) if (Directory.GetCreationTimeUtc(d) < DateTime.UtcNow.AddDays(-1)) try { Directory.Delete(d, true); } catch { }
            if (!still) { f = new Fenster(); f.Show(); }
            Exception fehler = null; Process p = null;
            var t = new Thread(delegate() {
                try {
                    Auspacken(exe, tmp, f);
                    Environment.SetEnvironmentVariable("KOLK_PAKET", Path.GetDirectoryName(exe)); Environment.SetEnvironmentVariable("KOLK_SETUP", exe);
                    rest.Insert(0, "installieren"); if (still) rest.Add("-Konsole");
                    p = Skript.Start(Path.Combine(tmp, @"scripts\ki.ps1"), tmp, rest.ToArray());
                    if (!still) for (int i = 0; i < 300 && !p.HasExited; i++) { p.Refresh(); if (p.MainWindowHandle != IntPtr.Zero) break; Thread.Sleep(100); }
                } catch (Exception e) { fehler = e; }
            });
            t.IsBackground = true; t.Start(); while (t.IsAlive) { Application.DoEvents(); Thread.Sleep(20); }
            if (f != null) f.Close(); if (fehler != null) throw fehler;
            code = Skript.Wait(p); if (still) File.WriteAllText(Path.Combine(Path.GetTempPath(), "Kolk-Setup.log"), Skript.Text()); else if (code != 0) Skript.Fehler("Kolk Setup");
        } catch (Exception e) {
            if (f != null) f.Close();
            if (still) File.WriteAllText(Path.Combine(Path.GetTempPath(), "Kolk-Setup.log"), e.ToString()); else MessageBox.Show(e.Message, "Kolk Setup", MessageBoxButtons.OK, MessageBoxIcon.Error);
        } finally { for (int i = 0; i < 5 && Directory.Exists(tmp); i++) try { Directory.Delete(tmp, true); } catch { Thread.Sleep(500); } }
        return code;
    }
}
