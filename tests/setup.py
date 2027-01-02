"""Installiert mit der echten Setup-Datei ohne Fenster in einen Testordner, startet das Modell und deinstalliert wieder.
Aufruf: python tests/setup.py fertig/Kolk-Setup-Offline.exe [--offline] [--modell bolt]"""
import json, os, pathlib, subprocess, sys, tempfile, time, urllib.request, winreg

exe = pathlib.Path(sys.argv[1]).resolve(); temp = pathlib.Path(tempfile.gettempdir()); root = temp / "Kolk Test ä"
modell = sys.argv[sys.argv.index("--modell") + 1] if "--modell" in sys.argv else "bolt"; bad = 0


def check(name, ok, info=""):
    global bad
    bad += not ok
    print("OK     " if ok else "FEHLER ", name, info, flush=True)


def entry():
    try:
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Kolk") as k:
            return winreg.QueryValueEx(k, "InstallLocation")[0]
    except OSError:
        return None


def servers():
    o = subprocess.run(["tasklist", "/fi", "imagename eq llama-server.exe", "/fo", "csv", "/nh"], capture_output=True, text=True, errors="replace").stdout
    return o.count("llama-server.exe")


if root.exists():
    sys.exit(f"{root} gibt es schon.")
links = "-OhneVerknuepfungen" if entry() else ""  # Eine echte Installation auf diesem PC bleibt unberührt.
before, t = servers(), time.time()
p = subprocess.run([exe, "/S", "-Modell", modell, "-Root", str(root)] + [x for x in (links, "-Offline" if "--offline" in sys.argv else "") if x], stdin=subprocess.DEVNULL)
print((temp / "Kolk-Setup.log").read_text("utf-8-sig"))
check("Setup beendet", p.returncode == 0, f"nach {time.time() - t:.0f} s")
if p.returncode:
    sys.exit(1)
app = root / "Kolk.exe"; state = json.loads((root / "state/server.json").read_text("utf8"))
body = json.dumps({"messages": [{"role": "user", "content": "Antworte nur mit dem Wort Hallo."}], "max_tokens": 300}).encode()
r = json.load(urllib.request.build_opener(urllib.request.ProxyHandler({})).open(urllib.request.Request(f"http://127.0.0.1:{state['port']}/v1/chat/completions", body, {"Content-Type": "application/json"}), timeout=300))
check("Modell antwortet", r["usage"]["completion_tokens"] > 0, r["choices"][0]["message"]["content"].strip())
check("Kolk.exe ohne Anhang", app.stat().st_size < 5e6, f"{app.stat().st_size / 1e6:.1f} MB")
check("OpenCode-Erweiterung installiert", len(list((root / "app").rglob("opencode/plugins/kolk.js"))) == 1)
desk = root / "agent" / json.load(open(pathlib.Path(__file__).parent.parent / "manifest.json", encoding="utf8"))["desktop"]["dir"] / "opencode-desktop.exe"; eng = list((root / "agent-daten/desktop/state").rglob("opencode-browser-engine.exe"))
check("OpenCode Desktop mit Browser installiert", desk.exists() and len(eng) == 1 and not (desk.parent / "opencode-cli.exe").exists() and not list((root / "cache").glob("opencode-desktop*")))
check("keine Skripte installiert", not list((root / "app").rglob("*.ps1")) and not list(root.glob("*.cmd")))
check("Eintrag in den Windows-Apps", os.path.samefile(entry() or ".", root)) if not links else None
subprocess.run([app, "stop"], stdin=subprocess.DEVNULL)
check("stop beendet den Dienst", servers() == before and not (root / "state/server.json").exists())
# Wie nach echter Nutzung: OpenCode legt schreibgeschützte Git-Dateien ab.
locked = root / "agent-daten/data/opencode/snapshot/objekt"
locked.parent.mkdir(parents=True, exist_ok=True); locked.write_text("x"); locked.chmod(0o444)
subprocess.run([app, "deinstallieren", "/S"], stdin=subprocess.DEVNULL)
for _ in range(60):
    if not root.exists():
        break
    time.sleep(0.5)
check("Deinstallation entfernt alles", not root.exists() and (bool(links) or entry() is None))
time.sleep(5)
check("keine Reste im Temp-Ordner", not (temp / "Kolk-Entfernen.exe").exists())
sys.exit(bad > 0)
