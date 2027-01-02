"""Baut Kolk. Aufruf: python tools/bauen.py [--offline] [--tests] [--lizenzen]
Ergebnis in fertig/: Kolk-Setup.exe (Setup und Programm in einem), mit --offline auch Kolk-Setup-Offline.exe, mit --tests Kolk-Test.exe.
Gebraucht werden Python, Rust und die kostenlosen Visual Studio Build Tools. --lizenzen nach jeder Änderung an den Rust-Paketen mitgeben."""
import hashlib, json, os, pathlib, shutil, subprocess, sys, tempfile, urllib.request, zipfile

REPO = pathlib.Path(__file__).resolve().parent.parent
OUT, SRC, PAY = REPO / "fertig", REPO / "programm", REPO / "payload" / "runtime"
m = json.load(open(REPO / "manifest.json", encoding="utf8"))


def fetch(url, sha, path):
    if not path.exists() or hashlib.sha256(path.read_bytes()).hexdigest() != sha:
        path.parent.mkdir(parents=True, exist_ok=True)
        data = urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "kolk"}), timeout=120).read()
        if hashlib.sha256(data).hexdigest() != sha:
            sys.exit("Prüfsumme falsch: " + url)
        path.write_bytes(data)
    return path


def build(tests):
    """Der Bauordner liegt im Temp-Ordner, denn der Linker von Microsoft kommt mit sehr langen Pfaden nicht zurecht."""
    target = pathlib.Path(os.environ.get("CARGO_TARGET_DIR") or pathlib.Path(tempfile.gettempdir()) / "kolk-bau")
    if not shutil.which("cargo"):
        sys.exit("Rust fehlt. Bitte von https://rustup.rs installieren, dazu die Visual Studio Build Tools.")
    if subprocess.run(["cargo", "build", "--release", "--locked"], cwd=SRC, env=os.environ | {"CARGO_TARGET_DIR": str(target)}).returncode:
        sys.exit("Der Bau ist fehlgeschlagen.")
    for src, name in [("Kolk.exe", "Kolk-Setup.exe")] + ([("Kolk-Test.exe", "Kolk-Test.exe")] if tests else []):
        shutil.copyfile(target / "release" / src, OUT / name); print(name, f"{(OUT / name).stat().st_size / 1e6:.1f} MB")


def licenses():
    """Sammelt die Lizenztexte aller Rust-Pakete, die im Programm stecken."""
    run = lambda *a: subprocess.run(["cargo", *a], cwd=SRC, capture_output=True, text=True, encoding="utf8", check=True).stdout
    used = {tuple(x.split()[:2]) for x in run("tree", "-e", "normal", "--prefix", "none", "--target", "x86_64-pc-windows-msvc").splitlines() if x.strip()}
    texts = {}
    for p in json.loads(run("metadata", "--format-version", "1", "--locked"))["packages"]:
        if (p["name"], "v" + p["version"]) not in used or p["name"] == "kolk":
            continue
        d = pathlib.Path(p["manifest_path"]).parent; name = f'{p["name"]} {p["version"]} ({p["license"]})'
        files = sorted(f for f in d.iterdir() if f.is_file() and f.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "NOTICE", "UNLICENSE")))
        for t in {"\n".join(x.rstrip() for x in f.read_text("utf8", "replace").strip().splitlines()) for f in files} or {"Lizenztext siehe " + (p["repository"] or p["name"])}:
            texts.setdefault(t, []).append(name)
    out = "Rust-Pakete in Kolk und ihre Lizenztexte\n" + "".join("\n" + "=" * 80 + "\n" + "\n".join(sorted(n)) + "\n\n" + t + "\n" for t, n in sorted(texts.items(), key=lambda x: sorted(x[1])))
    (SRC / "RUST-LIZENZEN.txt").write_text(out, "utf8", newline="\n"); print("RUST-LIZENZEN.txt", len(used) - 1, "Pakete")


def offline(setup, out):
    files = [f for r in m["runtimes"].values() for f in r["files"]] + [m["msvc"], m["agent"]["standard"], m["agent"]["baseline"], m["desktop"]["app"], *m["desktop"]["browser"]]
    with open(out, "wb") as o, tempfile.TemporaryFile() as t:
        with zipfile.ZipFile(t, "w", zipfile.ZIP_STORED) as z:
            for f in files:
                z.write(fetch(f["url"], f["sha256"], PAY / f["name"]), f["name"])
        size = t.tell(); t.seek(0); o.write(setup.read_bytes()); shutil.copyfileobj(t, o, 1 << 22); o.write(size.to_bytes(8, "little") + b"KOLKZIP1")
    if out.stat().st_size >= 2 << 30:
        sys.exit("Zu groß für GitHub (2 GB).")
    print(out.name, f"{out.stat().st_size / 1e6:.0f} MB")


if __name__ == "__main__":
    OUT.mkdir(exist_ok=True)
    if "--lizenzen" in sys.argv:
        licenses()
    build("--tests" in sys.argv)
    if "--offline" in sys.argv:
        offline(OUT / "Kolk-Setup.exe", OUT / "Kolk-Setup-Offline.exe")
