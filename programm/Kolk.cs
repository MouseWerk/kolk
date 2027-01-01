// Kolk.exe: startet die aktive Version. Ohne Angabe öffnet sich das Kolk-Fenster, "chat" und "code" starten direkt.
using System;
using System.IO;
using System.Reflection;
using System.Windows.Forms;
[assembly: AssemblyTitle("Kolk")]
[assembly: AssemblyProduct("Kolk")]
[assembly: AssemblyCompany("MouseWerk")]
[assembly: AssemblyCopyright("MouseWerk, MIT-Lizenz")]
[assembly: AssemblyVersion("1.0.0.0")]

static class Kolk {
    [STAThread] static int Main(string[] args) {
        try {
            string root = Path.GetDirectoryName(Assembly.GetExecutingAssembly().Location);
            string v = File.ReadAllText(Path.Combine(root, @"app\aktuell.txt")).Trim();
            string ki = Path.Combine(root, @"app\" + v + @"\scripts\ki.ps1");
            if (args.Length == 0) args = new[] { "verwaltung" };
            else if (args.Length == 1 && (args[0] == "chat" || args[0] == "code")) args = new[] { "verwaltung", "-Start", args[0] };
            // Beim Deinstallieren muss sich diese Datei selbst löschen lassen, also nicht warten.
            if (args[0] == "deinstallieren") { Skript.Start(ki, Path.GetTempPath(), args); return 0; }
            int code = Skript.Wait(Skript.Start(ki, root, args));
            if (code != 0) Skript.Fehler("Kolk");
            return code;
        } catch (Exception e) { MessageBox.Show(e.Message, "Kolk", MessageBoxButtons.OK, MessageBoxIcon.Error); return 1; }
    }
}
