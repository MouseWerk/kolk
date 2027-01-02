"""Startet kleine Testproxys auf diesem PC und lädt darüber echte Dateien. Aufruf: python tests/proxy.py"""
import base64, os, pathlib, select, shutil, socket, ssl, subprocess, sys, tempfile, threading

EXE = pathlib.Path(__file__).resolve().parent.parent / "fertig" / "Kolk-Test.exe"


def pump(c, up):
    while True:
        wait = [s for s in (c, up) if isinstance(s, ssl.SSLSocket) and s.pending()] or select.select([c, up], [], [], 60)[0]
        if not wait:
            return
        for s in wait:
            data = s.recv(65536)
            if not data:
                return
            (up if s is c else c).sendall(data)


def serve(handle, tls=None):
    srv = socket.create_server(("127.0.0.1", 0))

    def one(c):
        try:
            with (tls.wrap_socket(c, server_side=True) if tls else c) as s:
                handle(s)
        except OSError:
            pass

    def loop():
        while True:
            threading.Thread(target=one, args=(srv.accept()[0],), daemon=True).start()

    threading.Thread(target=loop, daemon=True).start()
    return srv.getsockname()[1]


def proxy(login=None, tls=None):
    """HTTP-Proxy, mit tls ein HTTPS-Proxy. Kann Tunnel (CONNECT) und einfache http-Seiten."""
    log = []

    def handle(c):
        head = b""
        while b"\r\n\r\n" not in head:
            part = c.recv(4096)
            if not part:
                return
            head += part
        verb, target, _ = head.split(b"\r\n")[0].decode().split(" ")
        if login and b"Basic " + base64.b64encode(login.encode()) not in head:
            log.append("407 " + target)
            c.sendall(b'HTTP/1.1 407 Proxy Authentication Required\r\nProxy-Authenticate: Basic realm="Firma"\r\nContent-Length: 0\r\nConnection: close\r\n\r\n')
            return
        log.append("200 " + target)
        host, _, port = (target if verb == "CONNECT" else target.split("/")[2]).partition(":")
        with socket.create_connection((host, int(port or 80)), timeout=20) as up:
            if verb == "CONNECT":
                c.sendall(b"HTTP/1.1 200 OK\r\n\r\n")
            else:
                lines = [x for x in head.split(b"\r\n") if not x.lower().startswith((b"proxy-", b"connection:"))]
                lines[0] = f"{verb} /{target.split('/', 3)[3]} HTTP/1.1".encode()
                up.sendall(b"\r\n".join([lines[0], b"Connection: close", *lines[1:]]))
            pump(c, up)

    return serve(handle, tls), log


def socks(login):
    log = []

    def handle(c):
        f = c.makefile("rb")
        _, n = f.read(2)
        if 2 not in f.read(n):
            c.sendall(b"\x05\xff")
            return
        c.sendall(b"\x05\x02")
        f.read(1)
        name = f.read(f.read(1)[0])
        word = f.read(f.read(1)[0])
        good = (name + b":" + word).decode() == login
        c.sendall(b"\x01\x00" if good else b"\x01\x01")
        if not good:
            log.append("407")
            return
        kind = f.read(4)[3]
        host = socket.inet_ntoa(f.read(4)) if kind == 1 else f.read(f.read(1)[0]).decode()
        port = int.from_bytes(f.read(2), "big")
        log.append(f"200 {host}:{port}")
        with socket.create_connection((host, port), timeout=20) as up:
            c.sendall(b"\x05\x00\x00\x01" + bytes(6))
            pump(c, up)

    return serve(handle), log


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

    # HTTPS-Proxy: eigenes Zertifikat nur für diesen Test, es kommt nicht in den Windows-Speicher.
    key, pem = tmp + r"\key.pem", tmp + r"\cert.pem"
    openssl = shutil.which("openssl") or r"C:\Program Files\Git\usr\bin\openssl.exe"
    subprocess.run([openssl, "req", "-x509", "-newkey", "rsa:2048", "-nodes", "-days", "2", "-subj", "/CN=localhost", "-addext", "subjectAltName=DNS:localhost", "-keyout", key, "-out", pem], check=True, capture_output=True)
    ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    ctx.load_cert_chain(pem, key)
    pathlib.Path(tmp, ".curlrc").write_text('proxy-cacert = "' + pem.replace("\\", "/") + '"\n')
    sicher, log3 = proxy(tls=ctx)
    sicherzu, log4 = proxy("max:ge@heim", ctx)
    sock, log5 = socks("max:ge@heim")
    seiten = ("https://example.com/", "http://example.com/")
    o = run("setze", f"https://localhost:{sicher}", "lade", tmp + r"\g", CURL_HOME=tmp)
    check("HTTPS-Proxy: Download", "Hash True" in o and any("200" in x for x in log3), o)
    o = run("setze", f"https://localhost:{sicher}", "lies", seiten[0])
    check("HTTPS-Proxy mit fremdem Zertifikat wird abgelehnt", "Zertifikat" in o and "Zeichen" not in o, o)
    for name, url, log, env in (
        ("HTTP-Proxy", f"http://127.0.0.1:{offen}", log1, {}),
        ("HTTP-Proxy mit Anmeldung", f"http://max:geheim@127.0.0.1:{zu}", log2, {}),
        ("HTTPS-Proxy mit Anmeldung", f"https://max:ge%40heim@localhost:{sicherzu}", log4, {"CURL_HOME": tmp}),
        ("SOCKS5 mit Anmeldung", f"socks5h://max:ge%40heim@127.0.0.1:{sock}", log5, {}),
    ):
        for s in seiten:
            log.clear()
            o = run("setze", url, "lies", s, **env)
            check(f"{name}: {s} lesen", "Zeichen" in o and any("200" in x for x in log), o + str(log))
            if "Anmeldung" in name:
                log.clear()
                o = run("setze", url, "zertifikat", pem, "vermittelt", s, **env)
                check(f"{name}: {s} im Browser (Vermittler)", "Antwort 200" in o and any("200" in x for x in log) and not any("407" in x for x in log), o + str(log))
    o = run("setze", f"http://max:falsch@127.0.0.1:{zu}", "vermittelt", seiten[0])
    check("Vermittler: falsches Passwort kommt nicht durch", "407" in o and "Antwort 200" not in o, o)
sys.exit(bad > 0)
