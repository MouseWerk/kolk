"""Baut Kolk. Aufruf: python tools/bauen.py [--offline] [--tests]
Ergebnis in fertig/: Kolk-Setup.exe (Setup und Programm in einem), mit --offline auch Kolk-Setup-Offline.exe, mit --tests Kolk-Test.exe.
Gebraucht werden Python und der C#-Compiler aus Visual Studio oder den kostenlosen Build Tools."""
import glob, hashlib, io, json, os, pathlib, shutil, subprocess, sys, tempfile, urllib.request, zipfile

REPO = pathlib.Path(__file__).resolve().parent.parent
OUT, SRC, PAY = REPO / "fertig", REPO / "programm", REPO / "payload" / "runtime"
WEBVIEW = ("1.0.4443.33", "a570cb0767db31c525040c4f889aa32cedbd71ff92d5fc2e0e98b85f9530d44b")
m = json.load(open(REPO / "manifest.json", encoding="utf8"))


def fetch(url, sha, path):
    if not path.exists() or hashlib.sha256(path.read_bytes()).hexdigest() != sha:
        path.parent.mkdir(parents=True, exist_ok=True)
        data = urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "kolk"}), timeout=120).read()
        if hashlib.sha256(data).hexdigest() != sha:
            sys.exit("Prüfsumme falsch: " + url)
        path.write_bytes(data)
    return path


def compiler():
    where = pathlib.Path(os.environ["ProgramFiles(x86)"]) / "Microsoft Visual Studio/Installer/vswhere.exe"
    out = subprocess.run([where, "-latest", "-products", "*", "-find", r"MSBuild\**\Bin\Roslyn\csc.exe"], capture_output=True, text=True).stdout.split("\n")
    if not out[0].strip():
        sys.exit("C#-Compiler fehlt. Bitte die Visual Studio Build Tools installieren.")
    return out[0].strip()


def build(out, tmp, tests=False):
    fw = pathlib.Path(os.environ["SystemRoot"]) / "Microsoft.NET/Framework64/v4.0.30319"
    res = {"manifest.json": REPO / "manifest.json", "LICENSE": REPO / "LICENSE", "LIZENZEN.md": REPO / "LIZENZEN.md", "kolk.ico": SRC / "kolk.ico", "Fenster.xaml": SRC / "Fenster.xaml", "chat.js": SRC / "chat.js", "code.js": SRC / "code.js"}
    res |= {f.relative_to(REPO).as_posix(): f for f in (REPO / "opencode").rglob("*") if f.is_file()}
    with zipfile.ZipFile(fetch(f"https://api.nuget.org/v3-flatcontainer/microsoft.web.webview2/{WEBVIEW[0]}/microsoft.web.webview2.{WEBVIEW[0]}.nupkg", WEBVIEW[1], REPO / "payload/bau/webview2.zip")) as z:
        for n in ("lib/net462/Microsoft.Web.WebView2.Core.dll", "lib/net462/Microsoft.Web.WebView2.Wpf.dll", "runtimes/win-x64/native/WebView2Loader.dll"):
            f = tmp / n.split("/")[-1]; f.write_bytes(z.read(n)); res[f.name] = f
        (tmp / "webview2.txt").write_bytes(z.read("LICENSE.txt")); res["WebView2-Lizenz.txt"] = tmp / "webview2.txt"
    (tmp / "version.cs").write_text(f'[assembly: System.Reflection.AssemblyVersion("{m["version"]}.0")]', encoding="utf8")
    libs = [fw / f"{n}.dll" for n in ("System", "System.Core", "System.Xml", "System.Web.Extensions", "System.Management", "System.Windows.Forms", "System.Drawing", "System.IO.Compression", "System.IO.Compression.FileSystem", "System.Xaml", "Microsoft.CSharp", "netstandard")]
    libs += [fw / "WPF" / f"{n}.dll" for n in ("PresentationFramework", "PresentationCore", "WindowsBase", "UIAutomationProvider", "UIAutomationTypes")] + [tmp / "Microsoft.Web.WebView2.Core.dll", tmp / "Microsoft.Web.WebView2.Wpf.dll"]
    args = ["/nologo", "/langversion:latest", "/platform:x64", "/optimize+", "/deterministic", "/codepage:65001", "/nowarn:1701,1702", f"/target:{'exe' if tests else 'winexe'}", f"/win32icon:{SRC / 'kolk.ico'}", f"/win32manifest:{SRC / 'app.manifest'}", f"/out:{out}", "/main:Kolk." + ("Tests" if tests else "Programm")]
    args += [f"/r:{x}" for x in libs if x.exists()] + [f"/resource:{p},{n}" for n, p in res.items()] + [str(x) for x in SRC.glob("*.cs")] + [str(tmp / "version.cs")] + ([str(REPO / "tests/Tests.cs")] if tests else [])
    (tmp / "args.rsp").write_text("\n".join(f'"{a}"' if " " in a or "," in a else a for a in args), encoding="utf8")
    r = subprocess.run([compiler(), "/noconfig", f"@{tmp / 'args.rsp'}"], capture_output=True, text=True, encoding="utf8", errors="replace")
    if r.returncode:
        sys.exit(r.stdout + r.stderr)
    print(out.name, f"{out.stat().st_size / 1e6:.1f} MB")


def offline(setup, out):
    files = [f for r in m["runtimes"].values() for f in r["files"]] + [m["msvc"], m["agent"]["standard"], m["agent"]["baseline"]]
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
    with tempfile.TemporaryDirectory() as t:
        build(OUT / "Kolk-Setup.exe", pathlib.Path(t))
        if "--tests" in sys.argv:
            build(OUT / "Kolk-Test.exe", pathlib.Path(t), True)
    if "--offline" in sys.argv:
        offline(OUT / "Kolk-Setup.exe", OUT / "Kolk-Setup-Offline.exe")
