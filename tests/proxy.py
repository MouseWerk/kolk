"""Startet kleine Testproxys auf diesem PC und lädt darüber echte Dateien. Aufruf: python tests/proxy.py"""
import base64, os, pathlib, select, socket, subprocess, sys, tempfile, threading

LIB = pathlib.Path(__file__).resolve().parent.parent / "scripts" / "lib.ps1"


def proxy(login=None):
    log, srv = [], socket.create_server(("127.0.0.1", 0))

    def handle(c):
        with c:
            head = b""
            while b"\r\n\r\n" not in head:
                part = c.recv(4096)
                if not part:
                    return
                head += part
            target = head.split()[1].decode()
            want = login and b"Basic " + base64.b64encode(login.encode())
            if want and want not in head:
                log.append("407 " + target)
                c.sendall(b'HTTP/1.1 407 Proxy Authentication Required\r\nProxy-Authenticate: Basic realm="Firma"\r\nContent-Length: 0\r\nConnection: close\r\n\r\n')
                return
            log.append("200 " + target)
            host, port = target.rsplit(":", 1)
            with socket.create_connection((host, int(port)), timeout=20) as up:
                c.sendall(b"HTTP/1.1 200 OK\r\n\r\n")
                while True:
                    for s in select.select([c, up], [], [], 60)[0]:
                        data = s.recv(65536)
                        if not data:
                            return
                        (up if s is c else c).sendall(data)

    def loop():
        while True:
            threading.Thread(target=handle, args=(srv.accept()[0],), daemon=True).start()

    threading.Thread(target=loop, daemon=True).start()
    return srv.getsockname()[1], log


def ps(code, tmp, **env):
    clean = {k: v for k, v in os.environ.items() if k.upper() not in ("HTTPS_PROXY", "ALL_PROXY", "HTTP_PROXY", "NO_PROXY")}
    script = pathlib.Path(tmp) / f"t{threading.get_ident()}.ps1"
    script.write_text(f". '{LIB}'\n$global:KI.Console=$false; $m=(Get-Content -Raw -Encoding UTF8 '{LIB.parent.parent / 'manifest.json'}' | ConvertFrom-Json); $d='{tmp}'\n[Console]::OutputEncoding=[Text.Encoding]::UTF8\n" + code, encoding="utf-8-sig")
    r = subprocess.run(["powershell.exe", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", str(script)], capture_output=True, stdin=subprocess.DEVNULL, env=clean | env, timeout=150)
    return r.stdout.decode("utf-8", "replace") + r.stderr.decode("utf-8", "replace")


GET = "try { Invoke-Download $m.msvc.url \"$d\\%s\" $m.msvc.size 'x'; \"Hash $((Get-FileHash \"$d\\%s\").Hash.ToLower() -eq $m.msvc.sha256)\" } catch { \"Fehler $_\" }\n"
bad = 0


def check(name, ok, out=""):
    global bad
    bad += not ok
    print("OK     " if ok else "FEHLER ", name, "" if ok else out[:400])


with tempfile.TemporaryDirectory() as tmp:
    offen, log1 = proxy()
    zu, log2 = proxy("max:geheim")
    o = ps(GET % ("a", "a"), tmp, HTTPS_PROXY=f"http://127.0.0.1:{offen}")
    check("HTTPS_PROXY", "Hash True" in o and any("200" in x for x in log1), o)
    log1.clear()
    o = ps(f"function Get-WindowsProxy($u) {{ 'http://127.0.0.1:{offen}/' }}\n" + GET % ("b", "b"), tmp)
    check("Proxy aus Windows", "Hash True" in o and any("200" in x for x in log1), o)
    o = ps(f"Set-Proxy '127.0.0.1:{zu}'\n" + GET % ("c", "c"), tmp)
    check("Anmeldung fehlt: verständliche Meldung", "verlangt eine Anmeldung" in o and not any("200" in x for x in log2), o)
    o = ps(f"$null=New-Item -ItemType Directory \"$d\\state\"; Set-Proxy 'http://max:geheim@127.0.0.1:{zu}'\n" + GET % ("e", "e") + "Save-Proxy $d; Get-Content \"$d\\state\\proxy.txt\"", tmp)
    check("Anmeldung mit Name und Passwort", "Hash True" in o and any("200" in x for x in log2), o)
    check("Passwort wird nicht gespeichert", "geheim" not in o and f"127.0.0.1:{zu}" in o, o)
    log1.clear()
    o = ps("\"GGUF $(Test-ModelUrl 'https://registry.ollama.ai/v2/library/nemotron-3.5-bolt/blobs/sha256:c8af2b8aea10a690a1d9491db744a9446660173cb38fc489612b556615a69612')\"", tmp, HTTPS_PROXY=f"http://127.0.0.1:{offen}")
    check("Modellquelle Ollama über Proxy", "GGUF True" in o and len(log1) >= 2, o)
    o = ps("Set-Proxy 'http://127.0.0.1:9'\n" + GET % ("f", "f") + "try { Set-Proxy 'quatsch mit leer'; 'angenommen' } catch { \"abgelehnt\" }", tmp)
    check("toter Proxy wird gemeldet", "Keine Verbindung" in o, o)
    check("falsche Eingabe wird abgelehnt", "abgelehnt" in o, o)
sys.exit(bad > 0)
