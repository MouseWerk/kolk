"""Erzeugt opencode/fenster: ein leeres Browserprofil, in dem für Kolk Code schon das dunkelblaue Thema gewählt ist.
Aufruf: python tools/fensterprofil.py   (braucht Edge oder Chrome, die Ports 18140 bis 18159 müssen frei sein)"""
import http.server, json, os, pathlib, shutil, subprocess, tempfile, threading, time

ZIEL = pathlib.Path(__file__).resolve().parent.parent / "opencode" / "fenster"
PORTS = range(18140, 18160)
WERT = json.dumps({"theme": "nightowl", "appearance": "dark"})
fertig = threading.Event()


class Seite(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        port = self.server.server_address[1]
        if self.path != "/":
            self.send_response(404); self.end_headers(); return
        weiter = f"location.replace('http://127.0.0.1:{port + 1}/')" if port + 1 in PORTS else "fetch('/fertig')"
        html = f"<script>localStorage.setItem('opencode.global.dat:rune.settings',{json.dumps(WERT)});setTimeout(()=>{weiter},150)</script>"
        self.send_response(200); self.send_header("Content-Type", "text/html"); self.end_headers(); self.wfile.write(html.encode())

    def log_request(self, *a):
        if self.path == "/fertig":
            fertig.set()

    def log_message(self, *a): pass


for p in PORTS:
    threading.Thread(target=http.server.ThreadingHTTPServer(("127.0.0.1", p), Seite).serve_forever, daemon=True).start()
orte = [pathlib.Path(os.environ[v]) / t for v in ("ProgramFiles(x86)", "ProgramFiles") for t in ("Microsoft/Edge/Application/msedge.exe", "Google/Chrome/Application/chrome.exe")]
with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
    b = subprocess.Popen([next(o for o in orte if o.exists()), "--headless=new", "--no-first-run", f"--user-data-dir={tmp}", "http://127.0.0.1:18140/"])
    ok = fertig.wait(40); time.sleep(7)  # der Browser schreibt verzögert auf die Platte
    subprocess.run(["taskkill", "/PID", str(b.pid), "/T", "/F"], capture_output=True); time.sleep(1)
    shutil.rmtree(ZIEL, ignore_errors=True); ZIEL.mkdir(parents=True)
    for f in (pathlib.Path(tmp) / "Default/Local Storage/leveldb").iterdir():
        if f.name not in ("LOCK", "LOG", "LOG.old"):
            shutil.copy(f, ZIEL)
print("fertig" if ok else "FEHLER", [(f.name, f.stat().st_size) for f in ZIEL.iterdir()])
