"""Legt Modelle in Teilen als GitHub-Release ab. Daraus entsteht das Offline-Paket zum Herunterladen.
Der Installer nimmt dieselben Teile auch als letzte Quelle, wenn Hugging Face und Ollama gesperrt sind.
Aufruf: python tools/modelle-spiegeln.py glimmer    (braucht gh, läuft sonst über die Action "Modelle bereitstellen")"""
import hashlib, json, math, os, subprocess, sys, time, urllib.request

m = json.load(open("manifest.json", encoding="utf8"))
p = next(x for x in m["profiles"] if x["id"] == sys.argv[1])
tag, repo, size = m["mirrorTag"], m["repo"], m["partSize"]

def gh(*a):
    return subprocess.run(["gh", *a, "--repo", repo], check=True, capture_output=True, text=True).stdout

def load(url, start, end, out, h):
    """Lädt einen Bereich und setzt nach Abbrüchen an derselben Stelle fort."""
    pos, tries = start, 0
    while pos < end:
        try:
            r = urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "kolk", "Range": f"bytes={pos}-{end - 1}"}), timeout=60)
            if r.status != 206:
                sys.exit(f"Quelle liefert keine Teilbereiche: {r.status}")
            while b := r.read(1 << 22):
                out.write(b); h.update(b); pos += len(b)
        except OSError as e:
            tries += 1
            if tries > 20:
                raise
            print("neuer Versuch:", e, flush=True); time.sleep(5)

have = {a["name"]: a["size"] for a in json.loads(gh("release", "view", tag, "--json", "assets"))["assets"] if a["state"] == "uploaded"}
for f in p["files"] + ([p["draft"]] if p.get("draft") else []):
    n = math.ceil(f["size"] / size)
    parts = [(f"{f['paket']}-{i + 1}-von-{n}.kolk", i * size, min(f["size"], (i + 1) * size)) for i in range(n)]
    if all(have.get(a) == e - s for a, s, e in parts):
        print(f["name"], "ist schon da"); continue
    h = hashlib.sha256()
    for name, s, e in parts:
        with open(name, "wb") as o:
            load(f["url"], s, e, o, h)
        gh("release", "upload", tag, name, "--clobber"); os.remove(name); print(name, "hochgeladen", flush=True)
    if h.hexdigest() != f["sha256"]:
        for name, _, _ in parts:
            gh("release", "delete-asset", tag, name, "--yes")
        sys.exit("Prüfsumme falsch: " + f["name"])
    print(f["name"], "Prüfsumme stimmt", flush=True)
