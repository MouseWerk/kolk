// Von Kolk.exe und Kolk-Setup.exe genutzt: startet die Skripte ohne Konsolenfenster und merkt sich die Ausgabe für Fehlermeldungen.
using System;
using System.Diagnostics;
using System.IO;
using System.Text;
using System.Windows.Forms;

static class Skript {
    static readonly StringBuilder ausgabe = new StringBuilder();
    public static string Quote(string s) {
        if (s.Length > 0 && s.IndexOfAny(new[] { ' ', '\t', '"' }) < 0) return s;
        var b = new StringBuilder("\""); int bs = 0;
        foreach (char c in s) {
            if (c == '\\') { bs++; continue; }
            if (c == '"') b.Append('\\', bs * 2 + 1); else b.Append('\\', bs);
            bs = 0; b.Append(c);
        }
        return b.Append('\\', bs * 2).Append('"').ToString();
    }
    public static Process Start(string ki, string ordner, params string[] args) {
        var a = new StringBuilder("-NoProfile -STA -ExecutionPolicy Bypass -File " + Quote(ki));
        foreach (string x in args) a.Append(' ').Append(Quote(x));
        var i = new ProcessStartInfo(Path.Combine(Environment.SystemDirectory, @"WindowsPowerShell\v1.0\powershell.exe"), a.ToString());
        i.UseShellExecute = false; i.CreateNoWindow = true; i.WorkingDirectory = ordner;
        i.RedirectStandardOutput = true; i.RedirectStandardError = true;
        i.StandardOutputEncoding = Encoding.UTF8; i.StandardErrorEncoding = Encoding.UTF8;
        i.EnvironmentVariables["KOLK_GUI"] = "1";
        var p = new Process(); p.StartInfo = i;
        DataReceivedEventHandler h = delegate(object s, DataReceivedEventArgs e) { if (e.Data != null) lock (ausgabe) ausgabe.AppendLine(e.Data); };
        p.OutputDataReceived += h; p.ErrorDataReceived += h;
        p.Start(); p.BeginOutputReadLine(); p.BeginErrorReadLine(); return p;
    }
    // Bewusst mit Zeitgrenze: Ohne sie würde auch auf den Hintergrunddienst gewartet, der die Ausgabe erbt.
    public static int Wait(Process p) { while (!p.WaitForExit(300)) { } System.Threading.Thread.Sleep(200); return p.ExitCode; }
    public static string Text() { lock (ausgabe) return ausgabe.ToString().Trim(); }
    public static void Fehler(string titel) {
        string t = Text(); int i = t.LastIndexOf("Fehler: "); if (i >= 0) t = t.Substring(i + 8);
        if (t.Length > 1200) t = t.Substring(t.Length - 1200);
        if (t.Length == 0) t = "PowerShell ließ sich nicht starten. Möglicherweise sperrt eine Firmenrichtlinie Skripte.";
        MessageBox.Show(t, titel, MessageBoxButtons.OK, MessageBoxIcon.Error);
    }
}
