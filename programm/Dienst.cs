// Startet und überwacht den lokalen KI-Server und den Coding-Agenten.
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Net;
using System.Net.Sockets;
using System.Security.Cryptography;
using System.Text;
using System.Threading;

namespace Kolk {
    /// Eine Installation: Ordner, aktive Version und Zustand.
    sealed class Root {
        public readonly string Dir; public Root(string dir) { Dir = Path.GetFullPath(dir).TrimEnd('\\'); }
        public static string Default => Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Kolk");
        public string P(string rel) => Path.Combine(Dir, rel);
        public string Exe => P("Kolk.exe");
        public string Version => Util.ReadTrim(P(@"app\aktuell.txt"));
        public bool Installed => Version != "" && File.Exists(Path.Combine(App, "install.json"));
        public string App => P(@"app\" + Version);
        public J Install { get { var j = J.Try(Path.Combine(App, "install.json")); if (j == null) throw new Exception("Kolk ist noch nicht installiert. Bitte zuerst das Setup starten."); return j; } }
        public J State => J.Try(P(@"state\server.json"));
        /// Der Schlüssel macht Sperren je Installation eindeutig, auch wenn mehrere Ordner benutzt werden.
        public string Key { get { using (var h = SHA256.Create()) return BitConverter.ToString(h.ComputeHash(Encoding.UTF8.GetBytes(Dir.ToLowerInvariant()))).Replace("-", "").Substring(0, 12); } }
        /// Zuletzt benutzte Projekte, das neueste zuerst. ordner.txt stammt aus älteren Versionen und bleibt für "Vorherige Version" erhalten.
        public List<J> Projects { get { var l = J.Try(P(@"state\projekte.json"))?["projekte"].List; if (l != null) return l; string d = Util.ReadTrim(P(@"state\ordner.txt")); return d == "" ? new List<J>() : new List<J> { J.Obj("path", d, "used", File.GetLastWriteTime(P(@"state\ordner.txt")).ToString("s")) }; } }
        void SaveProjects(IEnumerable<J> l) => J.Obj("projekte", l.Select(x => x.V).ToArray()).Save(P(@"state\projekte.json"));
        static bool Same(J p, string dir) => string.Equals(p["path"].S.TrimEnd('\\'), dir.TrimEnd('\\'), StringComparison.OrdinalIgnoreCase);
        public void Used(string dir) { SaveProjects(new[] { J.Obj("path", dir, "used", DateTime.Now.ToString("s")) }.Concat(Projects.Where(p => !Same(p, dir))).Take(30)); Util.Write(P(@"state\ordner.txt"), dir); }
        public void Forget(string dir) { SaveProjects(Projects.Where(p => !Same(p, dir))); if (Same(J.Obj("path", Util.ReadTrim(P(@"state\ordner.txt"))), dir)) Util.Del(P(@"state\ordner.txt")); }
        public string LastFolder { get { string d = Projects.FirstOrDefault()?["path"].S; return !string.IsNullOrEmpty(d) && Directory.Exists(d) ? d : null; } }
        /// Kolk Code startet ohne Rückfrage: im letzten Projekt, sonst in Dokumente\Kolk. Wechseln geht jederzeit im Fenster oder in Kolk.
        public string WorkFolder() {
            string last = LastFolder; if (last != null && Unfit(last) == "") return last;
            string docs = Environment.GetFolderPath(Environment.SpecialFolder.MyDocuments); string d = Path.Combine(docs != "" ? docs : Environment.GetFolderPath(Environment.SpecialFolder.UserProfile), "Kolk"); Directory.CreateDirectory(d); return d;
        }
        /// Warum sich ein Ordner nicht als Projekt eignet, oder leer.
        public static string Unfit(string dir) {
            string d = Path.GetFullPath(dir).TrimEnd('\\'), home = Environment.GetFolderPath(Environment.SpecialFolder.UserProfile), win = Environment.GetFolderPath(Environment.SpecialFolder.Windows);
            if (!Directory.Exists(dir)) return "Den Ordner gibt es nicht mehr: " + dir;
            if (Path.GetPathRoot(d + "\\").TrimEnd('\\').Equals(d, StringComparison.OrdinalIgnoreCase) && !d.StartsWith(@"\\")) return "Ein ganzes Laufwerk ist zu groß. Wähle bitte den Ordner deines Projekts.";
            if (d.Equals(home, StringComparison.OrdinalIgnoreCase)) return "Das ist dein ganzer Benutzerordner. Wähle bitte den Ordner deines Projekts.";
            if ((d + "\\").StartsWith(win + "\\", StringComparison.OrdinalIgnoreCase)) return "Der Windows-Ordner geht nicht. Wähle bitte den Ordner deines Projekts."; return "";
        }
    }

    static class Local {
        static HttpWebRequest Req(int port, string path, int ms) { var r = (HttpWebRequest)WebRequest.Create($"http://127.0.0.1:{port}{path}"); r.Proxy = null; r.Timeout = r.ReadWriteTimeout = ms; return r; }
        public static bool Ok(int port, string path) { try { using (var x = (HttpWebResponse)Req(port, path, 2500).GetResponse()) return x.StatusCode == HttpStatusCode.OK; } catch { return false; } }
        public static string Send(string method, int port, string path, string login, J body = null) {
            var r = Req(port, path, 4000); r.Method = method; r.Headers["Authorization"] = "Basic " + Convert.ToBase64String(Encoding.UTF8.GetBytes(login)); if (body != null) { r.ContentType = "application/json"; var b = Encoding.UTF8.GetBytes(body.ToString()); using (var o = r.GetRequestStream()) o.Write(b, 0, b.Length); }
            using (var x = r.GetResponse()) using (var s = new StreamReader(x.GetResponseStream(), Encoding.UTF8)) return s.ReadToEnd();
        }
        public static J Call(int port, string path, J body = null, int seconds = 600) {
            var r = Req(port, path, seconds * 1000);
            if (body != null) { r.Method = "POST"; r.ContentType = "application/json"; var b = Encoding.UTF8.GetBytes(body.ToString()); using (var s = r.GetRequestStream()) s.Write(b, 0, b.Length); }
            using (var x = r.GetResponse()) using (var s = new StreamReader(x.GetResponseStream(), Encoding.UTF8)) return J.Parse(s.ReadToEnd());
        }
        public static int FreePort(int from, int to) { for (int p = from; p <= to; p++) try { var l = new TcpListener(IPAddress.Loopback, p); l.Start(); l.Stop(); return p; } catch (SocketException) { } throw new Exception($"Kein freier Port zwischen {from} und {to}."); }
        /// Nur Prozesse aus dem eigenen Ordner, nie fremde mit gleichem Namen.
        public static Process Ours(Root r, int id, string name) {
            if (id == 0) return null;
            try { var p = Process.GetProcessById(id); return p.ProcessName.Equals(name, StringComparison.OrdinalIgnoreCase) && p.MainModule.FileName.StartsWith(r.Dir + "\\", StringComparison.OrdinalIgnoreCase) ? p : null; } catch { return null; }
        }
        // Ein Prozess kann sich im selben Moment selbst beenden, dann meldet Windows "Zugriff verweigert".
        public static void Stop(Process p) { if (p == null) return; try { p.Kill(); } catch { } bool gone = true; try { gone = p.WaitForExit(15000); } catch { } if (!gone) throw new Exception("Der KI-Server lässt sich nicht beenden. Bitte den PC neu starten."); }
    }

    static class Server {
        static string StopFile(Root r) => r.P(@"state\stop"); static string StateFile(Root r) => r.P(@"state\server.json"); static string TuneFile(Root r) => r.P(@"state\tuning.json");
        public static void Forget(Root r) => Util.Del(TuneFile(r));
        public static void Tune(Root r, string profile, bool draft) => J.Obj("level", 0, "draft", draft, "profile", profile).Save(TuneFile(r));
        static Process Launch(Root r, J inst, Plan plan, int port, double ramGiB, int reserve) {
            var p = inst["profile"]; string log = r.P(@"logs\server.log");
            // Relative Pfade: so stören weder Leerzeichen noch Umlaute im Benutzernamen.
            var a = new List<string> { "-m", "models/" + p["files"].List[0]["name"].S, "--alias", "ki", "--host", "127.0.0.1", "--port", "" + port, "-c", "" + plan.Ctx, "-np", "1", "--fit", "on", "--fit-target", "" + reserve,
                "--cache-ram", "" + (int)Math.Min(4096, ramGiB * 1024 / 8), "--ctx-checkpoints", "8", "--cors-origins", "localhost", "--sleep-idle-seconds", "1200", "--offline", "--log-file", "logs/server.log" };
            if (p.Has("cacheType")) a.AddRange(new[] { "-ctk", p["cacheType"].S, "-ctv", p["cacheType"].S });
            if (plan.CpuOnly) a.AddRange(new[] { "--device", "none" });
            if (plan.Draft) a.AddRange(new[] { "--model-draft", "models/" + p["draft"]["name"].S, "-ngld", "99", "--spec-type", "draft-dflash", "--spec-draft-n-max", "8" });
            if (p["effort"].S != "") a.AddRange(new[] { "--reasoning-effort", p["effort"].S });
            // Bei kleinem Kontext darf das Nachdenken nicht den ganzen Platz für die Antwort verbrauchen.
            if (plan.Ctx < 65536) a.AddRange(new[] { "--reasoning-budget", "" + plan.Ctx / 8, "--reasoning-budget-message", "\nIch antworte jetzt." });
            if (File.Exists(log)) { Util.Del(log + ".alt"); File.Move(log, log + ".alt"); }
            return Util.Start(r.P($@"runtime\{inst["runtimeDir"].S}\llama-server.exe"), a, r.Dir);
        }
        /// Läuft unsichtbar im Hintergrund. Stürzt der Server ab, startet er mit kleineren Werten neu.
        public static void Supervise(Root r) {
            using (var mutex = new Mutex(false, @"Local\Kolk-" + r.Key)) {
                try { if (!mutex.WaitOne(0)) return; } catch (AbandonedMutexException) { }
                int me = Process.GetCurrentProcess().Id; string stop = StopFile(r);
                try {
                    Util.Del(stop); var inst = r.Install; var prof = inst["profile"]; var hw = Hardware.Detect(); var t = J.Try(TuneFile(r)) ?? J.Obj("level", 0, "draft", true, "profile", "");
                    // Ein Speicherfehler kann an einem Spiel oder anderen Programm gelegen haben. Nach einer Woche wird wieder der Bestwert versucht.
                    if (t["profile"].S != prof["id"].S || t["level"].I > 0 && t["day"].N < DateTime.UtcNow.Ticks / TimeSpan.TicksPerDay - 7) { t.Set("level", 0); t.Set("profile", prof["id"].S); }
                    Local.Stop(Local.Ours(r, r.State?["pid"].I ?? 0, "llama-server")); int port = Local.FreePort(18080, 18099), crashes = 0;
                    while (!File.Exists(stop)) {
                        var v = inst["runtime"].S == "cpu" ? new Vram() : Vram.Detect(r.P(@"runtime\" + inst["runtimeDir"].S)); var plan = Plan.Make(prof, v.Free, Hardware.FreeRamMiB(), t["level"].I, t["draft"].B, v.Spare);
                        if (plan.GiveUp || crashes >= 10) throw new Exception("Das Modell passt nicht in den freien Speicher. Bitte andere Programme schließen oder in Kolk ein kleineres Modell wählen.");
                        J.Obj("status", "laedt", "supervisor", me, "port", port, "ctx", plan.Ctx).Save(StateFile(r));
                        using (var p = Launch(r, inst, plan, port, hw.RamGiB, 700 + v.Spare + v.Hidden)) {
                            bool up = false; var end = DateTime.UtcNow.AddMinutes(15);
                            while (!up && DateTime.UtcNow < end && !File.Exists(stop) && !p.WaitForExit(500)) up = Local.Ok(port, "/health");
                            if (!up) Local.Stop(p);
                            else {
                                int ctx = plan.Ctx; try { ctx = Local.Call(port, "/props", null, 20)["default_generation_settings"]["n_ctx"].I; } catch { }
                                t.Save(TuneFile(r)); bool tight = v.Total >= prof["gpuMiB"].N + 1200 && (!plan.OnGpu || Plan.Make(prof, v.Total - 1000, 0, t["level"].I, t["draft"].B).Ctx > plan.Ctx);
                                var ready = J.Obj("status", "bereit", "supervisor", me, "pid", p.Id, "port", port, "ctx", ctx, "level", t["level"].I, "draft", plan.Draft, "knapp", tight, "model", prof["title"].S, "since", DateTime.Now.ToString("s")); ready.Save(StateFile(r));
                                // Ein offenes Kolk Code erfährt die neue Kontextgröße sofort, OpenCode liest die Datei von selbst neu ein.
                                if (File.Exists(r.P(@"state\fenster.json"))) try { Agent.Configure(r, ready, prof); } catch (IOException) { }
                                var since = DateTime.UtcNow; while (!p.WaitForExit(700)) if (File.Exists(stop)) { Local.Stop(p); break; }
                                if (!File.Exists(stop) && (DateTime.UtcNow - since).TotalMinutes > 60) crashes = 0;
                            }
                            if (File.Exists(stop)) break;
                            // Ein einzelner Absturz im Betrieb kann Zufall sein. Erst beim zweiten Mal wird gespart.
                            if (!up || crashes > 0) { t.Set("level", plan.Draft ? plan.Step : plan.Step + 1); if (plan.Draft) t.Set("draft", false); t.Set("day", DateTime.UtcNow.Ticks / TimeSpan.TicksPerDay); t.Save(TuneFile(r)); }
                            crashes++;
                            File.AppendAllText(r.P(@"logs\ueberwachung.log"), $"{DateTime.Now:s} Server beendet (Code {p.ExitCode}), neuer Versuch mit Stufe {t["level"].I}\r\n");
                        }
                        Thread.Sleep(1500);
                    }
                    Util.Del(StateFile(r));
                } catch (Exception e) { J.Obj("status", "fehler", "supervisor", me, "message", e.Message).Save(StateFile(r)); }
                finally { try { Util.Del(stop); } catch { } mutex.ReleaseMutex(); }
            }
        }
        static J Ready(Root r) { var s = r.State; return s != null && s["status"].S == "bereit" && Local.Ours(r, s["pid"].I, "llama-server") != null && Local.Ok(s["port"].I, "/health") ? s : null; }
        public static J Ensure(Root r) {
            var s = Ready(r); if (s != null) return s; if (r.State?["status"].S == "fehler") Util.Del(StateFile(r));
            Util.Start(r.Exe, new[] { "serve" }, r.Dir).Dispose(); var t0 = DateTime.UtcNow; bool seen = false;
            while (true) {
                Thread.Sleep(400); double sec = (DateTime.UtcNow - t0).TotalSeconds; s = r.State; if (s != null) seen = true;
                if (s?["status"].S == "fehler") throw new Exception(s["message"].S); if ((s = Ready(r)) != null) return s;
                if (!seen && sec > 60) throw new Exception("Der Hintergrunddienst startet nicht. Möglicherweise sperrt eine Firmenrichtlinie Programme aus dem Benutzerordner.");
                if (sec > 1200) throw new Exception(@"Der KI-Server wurde nicht rechtzeitig bereit. Details: logs\server.log"); Work.Report("Modell wird in den Speicher geladen", Math.Min(95, sec * 4));
            }
        }
        public static void Stop(Root r) {
            var s = r.State; if (s == null) return; File.WriteAllText(StopFile(r), "1"); for (int i = 0; i < 60 && r.State != null && r.State["status"].S != "fehler"; i++) Thread.Sleep(300);
            Local.Stop(Local.Ours(r, s["pid"].I, "llama-server")); Util.Del(StopFile(r)); Util.Del(StateFile(r));
        }
        public static double Measure(int port) {
            double v = 0; // Erst ein kurzer Probelauf. Nur wenn der PC schnell genug ist, folgt die genauere Messung.
            foreach (int n in new[] { 30, 300 }) {
                v = Math.Round(Local.Call(port, "/v1/chat/completions", J.Obj("model", "ki", "max_tokens", n, "messages", J.Arr(J.Obj("role", "user", "content", "Schreibe eine Python-Klasse LRUCache mit get und put und erkläre sie danach in zwei Sätzen auf Deutsch."))))["timings"]["predicted_per_second"].N, 1); if (v < 10) break;
            }
            return v;
        }
    }

    /// Richtet OpenCode so ein, dass es nur das lokale Modell benutzt, und startet es.
    static class Agent {
        static object Rule(string a, string r, string e) => J.Obj("action", a, "resource", r, "effect", e);
        public static void Configure(Root r, J state, J prof) {
            int ctx = state["ctx"].I, reply = Math.Min(16384, ctx / 4);
            var model = J.Obj("name", prof["title"].S, "modelID", "ki", "capabilities", J.Obj("tools", true, "input", J.Arr("text"), "output", J.Arr("text")), "limit", J.Obj("context", ctx, "input", ctx - reply, "output", reply));
            // Der automatische Sitzungstitel würde ein großes Modell lange blockieren, bevor die eigentliche Arbeit beginnt.
            var agents = J.Obj("title", J.Obj("disabled", true));
            // Zusammenfassen geht ohne langes Nachdenken, sonst bleibt bei kleinem Kontext kein Platz für die Zusammenfassung selbst.
            var efforts = prof["efforts"].List.Select(x => x.S).ToList();
            if (efforts.Count > 0) { model.Set("variants", efforts.Select(x => J.Obj("id", x, "body", J.Obj("reasoning_effort", x)).V).ToArray()); agents.Set("compaction", J.Obj("model", "lokal/ki#low")); }
            var perm = new List<object> { Rule("edit", "*", "ask"), Rule("shell", "*", "ask"), Rule("shell", "git status *", "allow"), Rule("shell", "git diff *", "allow"), Rule("shell", "git log *", "allow"), Rule("external_directory", "*", "ask"), Rule("webfetch", "*", "deny") };
            // Helfer-Agenten brauchen ein eigenes Gedächtnis. Bei wenig Platz bremsen sie nur.
            if (ctx < 65536) perm.Add(Rule("subagent", "*", "deny"));
            var cfg = J.Obj("$schema", "https://opencode.ai/config.json", "model", "lokal/ki", "update", "disable", "websearch", false, "share", "disabled", "automations", false, "warming", false, "experimental", J.Obj("subagent_depth", 1),
                "providers", J.Obj("lokal", J.Obj("name", "Kolk", "package", "@opencode/ai/providers/openai-compatible",
                    // Ohne Grafikkarte kann das Einlesen großer Dateien lange dauern. Zu kurze Grenzen würden die Anfrage doppelt stellen.
                    "settings", J.Obj("baseURL", $"http://127.0.0.1:{state["port"].I}/v1", "apiKey", "lokal", "headerTimeout", 3600000, "chunkTimeout", 3600000), "models", J.Obj("ki", model))),
                "agents", agents, "policies", J.Arr(Rule("provider.use", "*", "deny"), Rule("provider.use", "lokal", "allow"), Rule("websearch.use", "*", "deny"), Rule("experimental.server.pair", "*", "deny")), "permissions", J.Arr(perm.ToArray()),
                "compaction", J.Obj("auto", true, "background", false, "keep", J.Obj("tokens", Math.Min(15000, ctx / 8)), "buffer", ctx <= 32768 ? "10%" : "15%"), "tool_output", J.Obj("max_lines", 1500, "max_bytes", (int)Math.Min(51200, ctx * 0.6)));
            string dir = r.P(@"agent-daten\config\opencode"), src = Path.Combine(r.App, "opencode"), cli = Path.Combine(dir, "cli.json"), md = Path.Combine(dir, "AGENTS.md"); Directory.CreateDirectory(dir); cfg.Save(Path.Combine(dir, "opencode.json"));
            // Farbschema und Befehle kommen mit. Eine eigene cli.json bleibt unangetastet.
            foreach (string sub in new[] { "themes", "commands", "office", "plugins" }) { Directory.CreateDirectory(Path.Combine(dir, sub)); foreach (string f in Directory.GetFiles(Path.Combine(src, sub))) File.Copy(f, Path.Combine(dir, sub, Path.GetFileName(f)), true); }
            if (!File.Exists(cli)) File.Copy(Path.Combine(src, "cli.json"), cli);
            // Eine selbst geänderte Anweisung bleibt, die mitgelieferte alte wird ersetzt.
            const string office = "Word, Excel, PowerPoint und PDF liest du mit office_read, erstellst sie mit office_create und änderst sie mit office_edit, nie mit edit, write oder einem Skript. Vor dem Ändern immer erst lesen.\n", rules = "Antworte auf Deutsch, außer der Nutzer schreibt in einer anderen Sprache.\nDer Rechner ist offline: keine Downloads und keine Paketinstallation aus dem Internet einplanen.\nLies große Dateien abschnittsweise und suche gezielt, statt alles auf einmal zu laden.\n", more = "Nach einer Zusammenfassung des Gesprächs gilt immer die letzte Nachricht des Nutzers. Erledigtes nicht wiederholen und schon gelesene Dateien nicht noch einmal komplett lesen.\nNeue Funktionen mit edit ans Ende einer Datei setzen, nie eine große Datei komplett neu schreiben.\n", who = "Du bist Kolk Code, ein Coding-Agent, der nur auf diesem PC läuft. Nenne dich auch so, wenn dich jemand fragt.\n";
            string own = File.Exists(md) ? File.ReadAllText(md).Replace("\r\n", "\n") : rules; if (own == rules || own == rules + more || own == who + rules + more) Util.Write(md, who + rules + more + office);
        }
        public static Dictionary<string, string> Env(Root r) {
            string d = r.P("agent-daten"), no = Environment.GetEnvironmentVariable("NO_PROXY") ?? "";
            return new Dictionary<string, string> { ["XDG_CONFIG_HOME"] = d + @"\config", ["XDG_DATA_HOME"] = d + @"\data", ["XDG_CACHE_HOME"] = d + @"\cache", ["XDG_STATE_HOME"] = d + @"\state", ["OPENCODE_DISABLE_MODELS_FETCH"] = "1", ["OPENCODE_DISABLE_AUTOUPDATE"] = "1",
                ["OPENCODE_DISABLE_FREE_MODELS"] = "1", ["OPENCODE_DISABLE_CLAUDE_CODE"] = "1", ["NO_PROXY"] = string.Join(",", new[] { "127.0.0.1", "localhost" }.Concat(no.Split(',')).Where(x => x != "").Distinct()) };
        }
        static string Exe(Root r) => r.P($@"agent\{r.Install["agentDir"].S}\opencode.exe");
        static string WinFile(Root r) => r.P(@"state\fenster.json");
        public static J Running(Root r) { var w = J.Try(WinFile(r)); return w != null && Local.Ours(r, w["pid"].I, "opencode") != null ? w : null; }
        public static void Stop(Root r) { var w = Running(r); if (w != null) Local.Stop(Local.Ours(r, w["pid"].I, "opencode")); Util.Del(WinFile(r)); }
        /// Arbeitet der Agent gerade an einer Aufgabe?
        public static bool Busy(Root r) { var w = Running(r); if (w == null) return false; try { return Api(w, "GET", "/active")["data"].Props.Any(); } catch { return false; } }
        static J Api(J w, string method, string path, J body = null) { string t = Local.Send(method, w["port"].I, "/api/session" + path, "opencode:" + w["password"].S, body); return t == "" ? null : J.Parse(t); }
        static string SessionFile(Root r) => r.P(@"state\sitzungen.json");
        /// Die Sitzungen aller Projekte, neueste zuerst: id, title, dir, run. Läuft der Dienst nicht, gilt der letzte Stand.
        public static List<J> Sessions(Root r) {
            var w = Running(r); if (w == null) return J.Try(SessionFile(r))?["data"].List ?? new List<J>();
            var active = Api(w, "GET", "/active")["data"]; var res = new List<J>();
            foreach (var s in Api(w, "GET", "?parentID=null&archived=false&order=desc&limit=200")["data"].List) {
                string id = s["id"].S, title = s["title"].S.Trim(); bool run = active.Has(id);
                // Ein Titel vom Modell würde die Arbeit bremsen. Die erste Nachricht tut es auch.
                if (title == "") {
                    if (!run && s["tokens"]["output"].N == 0) continue; var first = Api(w, "GET", $"/{id}/message?limit=1&order=asc")["data"].List.FirstOrDefault(); title = System.Text.RegularExpressions.Regex.Replace(first?["text"].S ?? "", @"\s+", " ").Trim();
                    if (title == "") title = "Neue Sitzung"; else { if (title.Length > 60) title = title.Substring(0, 57).TrimEnd() + " …"; Rename(r, id, title); }
                }
                res.Add(J.Obj("id", id, "title", title, "dir", s["location"]["directory"].S, "run", run));
            }
            string now = J.Obj("data", res.Select(x => J.Obj("id", x["id"].S, "title", x["title"].S, "dir", x["dir"].S).V).ToArray()).ToString(); if (now != Util.ReadTrim(SessionFile(r))) Util.Write(SessionFile(r), now); return res;
        }
        public static void Rename(Root r, string id, string title) { var w = Running(r); if (w != null) Api(w, "PATCH", "/" + id, J.Obj("title", title)); }
        public static void Delete(Root r, string id) { var w = Running(r); if (w != null) Api(w, "DELETE", "/" + id); }
        /// Die Sitzung, die sich für einen Ordner öffnet: die neueste, oder eine leere. Eine schon vorhandene leere wird wiederverwendet.
        public static string Pick(Root r, string dir, bool fresh) {
            var w = Running(r); var all = Api(w, "GET", "?parentID=null&archived=false&order=desc&limit=200")["data"].List.Where(s => string.Equals(s["location"]["directory"].S, dir, StringComparison.OrdinalIgnoreCase)).ToList(); var active = Api(w, "GET", "/active")["data"];
            var hit = all.FirstOrDefault(s => !fresh || s["title"].S == "" && s["tokens"]["output"].N == 0 && !active.Has(s["id"].S)); return hit != null ? hit["id"].S : Api(w, "POST", "", J.Obj("location", J.Obj("directory", dir)))["data"]["id"].S;
        }
        /// Die Oberfläche von OpenCode läuft nur auf 127.0.0.1 und ist mit einem zufälligen Passwort geschützt.
        public static J Serve(Root r, string folder) {
            var s = Server.Ensure(r); var w = Running(r); if (w != null && w["llm"].I == s["port"].I && w["ctx"].I == s["ctx"].I) return w; Stop(r);
            Work.Report("Oberfläche wird gestartet"); Configure(r, s, r.Install["profile"]); var b = new byte[24]; using (var g = RandomNumberGenerator.Create()) g.GetBytes(b); string pw = BitConverter.ToString(b).Replace("-", "").ToLowerInvariant();
            int port = Local.FreePort(18140, 18159); var env = Env(r); env["OPENCODE_SERVER_PASSWORD"] = pw; var p = Util.Start(Exe(r), new[] { "serve", "--hostname", "127.0.0.1", "--port", "" + port }, folder, true, env); var end = DateTime.UtcNow.AddSeconds(90);
            while (!Local.Ok(port, "/")) { if (Work.Cancel || p.HasExited || DateTime.UtcNow > end) { Local.Stop(p); if (Work.Cancel) throw new Canceled(); throw new Exception("Die Oberfläche des Coding-Agenten startet nicht. \"Kolk Code im Terminal\" im Startmenü geht trotzdem."); } Thread.Sleep(200); }
            w = J.Obj("pid", p.Id, "port", port, "password", pw, "llm", s["port"].I, "ctx", s["ctx"].I, "folder", folder); w.Save(WinFile(r)); return w;
        }
        public static void Terminal(Root r, string folder) { Configure(r, Server.Ensure(r), r.Install["profile"]); Util.Start(Exe(r), new[] { "--standalone" }, folder, false, Env(r)).Dispose(); }
    }
}
