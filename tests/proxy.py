"""Startet kleine Testproxys auf diesem PC und lädt darüber echte Dateien. Aufruf: python tests/proxy.py"""
import base64, os, pathlib, select, socket, subprocess, sys, tempfile, threading

EXE = pathlib.Path(__file__).resolve().parent.parent / "fertig" / "Kolk-Test.exe"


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


def run(*args, **env):
    clean = {k: v for k, v in os.environ.items() if k.upper() not in ("HTTPS_PROXY", "ALL_PROXY", "HTTP_PROXY", "NO_PROXY")}
    r = subprocess.run([EXE, *args], capture_output=True, stdin=subprocess.DEVNULL, env=clean | env, timeout=150)
    return r.stdout.decode("utf-8", "replace") + r.stderr.decode("utf-8", "replace")


bad = 0


def check(name, ok, out=""):
    global bad
    bad += not ok
    print("OK     " if ok else "FEHLER ", name, "" if ok else out[:400])


with tempfile.TemporaryDirectory() as tmp:
    offen, log1 = proxy()
    zu, log2 = proxy("max:geheim")
    o = run("lade", tmp + r"\a", HTTPS_PROXY=f"http://127.0.0.1:{offen}")
    check("HTTPS_PROXY", "Hash True" in o and any("200" in x for x in log1), o)
    log1.clear()
    o = run("lade", tmp + r"\b", TEST_WINDOWS_PROXY=f"http://127.0.0.1:{offen}/")
    check("Proxy aus Windows", "Hash True" in o and any("200" in x for x in log1), o)
    o = run("setze", f"127.0.0.1:{zu}", "lade", tmp + r"\c")
    check("Anmeldung fehlt: verständliche Meldung", "verlangt eine Anmeldung" in o and not any("200" in x for x in log2), o)
    o = run("setze", f"http://max:geheim@127.0.0.1:{zu}", "lade", tmp + r"\e", "merke", tmp)
    check("Anmeldung mit Name und Passwort", "Hash True" in o and any("200" in x for x in log2), o)
    check("Passwort wird nicht gespeichert", "geheim" not in o and f"127.0.0.1:{zu}" in o, o)
    log1.clear()
    o = run("modell", "https://registry.ollama.ai/v2/library/nemotron-3.5-bolt/blobs/sha256:c8af2b8aea10a690a1d9491db744a9446660173cb38fc489612b556615a69612", HTTPS_PROXY=f"http://127.0.0.1:{offen}")
    check("Modellquelle Ollama über Proxy", "GGUF True" in o and len(log1) >= 2, o)
    o = run("setze", "http://127.0.0.1:9", "lade", tmp + r"\f", "setze", "quatsch mit leer")
    check("toter Proxy wird gemeldet", "Keine Verbindung" in o, o)
    check("falsche Eingabe wird abgelehnt", "muss so aussehen" in o, o)
sys.exit(bad > 0)
