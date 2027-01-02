//! Prüft Modellwahl, Speicherplanung und Dateien. Ohne Angabe laufen alle Tests, die übrigen Befehle nutzt tests/proxy.py.
use kolk::{dienst::*, einrichten::newer, kern::*, laden::*, netz};
use serde_json::json;
use std::{fs, path::{Path, PathBuf}, sync::atomic::{AtomicI32, Ordering::SeqCst}, time::Instant};

static BAD: AtomicI32 = AtomicI32::new(0);
fn check(n: &str, ok: bool, info: impl AsRef<str>) { if !ok { BAD.fetch_add(1, SeqCst); } println!("{}{n:<36} {}", if ok { "OK     " } else { "FEHLER " }, info.as_ref()); }
fn why<T>(r: Res<T>) -> String { r.err().map(|e| e.to_string()).unwrap_or_default() }
fn g(v: &str, n: &str, mb: i64) -> Gpu { Gpu { vendor: v.into(), name: n.into(), vram: mb } }

fn choice() {
    let man = manifest(); let iris = || g("Intel", "Iris Xe", 128);
    let cases: Vec<(&str, Vec<Gpu>, f64, &str, &str)> = vec![
        ("RTX 5090", vec![g("NVIDIA", "RTX 5090", 32607)], 63.8, "glimmer-max", "cuda"), ("RTX 5080", vec![g("NVIDIA", "RTX 5080", 16303)], 31.9, "glimmer", "cuda"), ("RTX 4070 12 GB", vec![g("NVIDIA", "RTX 4070", 12282)], 31.8, "glimmer-12gb", "cuda"),
        ("RX 9070 XT", vec![g("AMD", "RX 9070 XT", 16304)], 31.8, "glimmer", "vulkan"), ("Laptop RTX 8 GB, 32 GB", vec![g("NVIDIA", "RTX 2000 Ada", 8188), iris()], 31.6, "qwen4", "cuda"), ("Laptop T500 4 GB, 16 GB", vec![g("NVIDIA", "T500", 4096)], 15.7, "minicpm", "cuda"),
        ("Büro-Laptop 32 GB", vec![iris()], 31.6, "qwen4", "cpu"), ("Büro-Laptop 16 GB", vec![iris()], 15.7, "minicpm", "cpu"), ("Büro-PC 8 GB", vec![iris()], 7.8, "bolt", "cpu"), ("Virtueller PC ohne Karte", vec![], 15.9, "minicpm", "cpu"), ("4 GB RAM", vec![], 3.9, "", "cpu")];
    for (n, gpus, ram, id, rt) in cases { for src in ["HF", "Ollama"] {
        let hw = Hardware { gpus: gpus.clone(), ram, cpu: String::new() }; let mut p = katalog::select(man, &hw).cloned(); if src == "Ollama" { p = p.and_then(|p| katalog::ollama(&p)); if p.is_none() { continue; } } let got = katalog::runtimes(&hw)[0]; let (mut ok, mut info) = (p.as_ref().map(|p| p.s("id")).unwrap_or("") == id && got == rt, String::new());
        if let Some(p) = p {
            let (vram, mem) = (if got == "cpu" { 0 } else { (gpus[0].vram as f64 * 0.92) as i64 }, (ram * 1024.0 * 0.6) as i64); let (mut last, mut lv, mut n, mut draft) = (i64::MAX, 0, 0, true);
            loop { let x = Plan::make(&p, vram, mem, lv, draft, 0); if n == 0 { info = format!("{:<13}{src:<7}{got:<7}Kontext {}{}, {}", p.s("id"), x.ctx, if x.draft { " + Turbo" } else { "" }, if x.on_gpu { "ganz auf GPU" } else if x.cpu_only { "Prozessor" } else { "geteilt" }); } if x.ctx > last || x.ctx < 16384 { ok = false; } last = x.ctx; lv = if x.draft { x.step } else { x.step + 1 }; if x.draft { draft = false; } n += 1; if x.give_up { break; } if n >= 20 { ok = false; break; } }
            // Ein früherer Speicherfehler darf nicht zum Aufgeben führen, nur weil später weniger Speicher frei ist.
            let x = Plan::make(&p, 0, mem, 4, false, 0); if x.give_up || x.ctx < 32768 { ok = false; }
        } check(n, ok, info);
    } }
    let gl = katalog::by_id(man, "glimmer").unwrap(); let (free, busy) = (Plan::make(gl, 15000, 20000, 0, false, 0), Plan::make(gl, 11900, 12000, 0, false, 800)); check("Spiel läuft nebenher", free.ctx == 131072 && busy.on_gpu && busy.ctx == 32768, format!("Kontext {} -> {}, bleibt ganz auf GPU", free.ctx, busy.ctx));
    let mut all: Vec<J> = katalog::programs(man).into_iter().cloned().collect(); for p in man.list("profiles") { all.extend(katalog::files(p).into_iter().cloned()); if let Some(a) = katalog::ollama(p) { all.extend(katalog::files(&a).into_iter().cloned()); } } check("Katalog vollständig", all.len() > 15 && all.iter().all(|f| f.s("sha256").len() == 64 && f.s("sha256").bytes().all(|c| c.is_ascii_hexdigit()) && f.i("size") > 0 && f.s("url").starts_with("https://")), format!("{} Dateien", all.len()));
    check("Grafikspeicher auslesen", Vram::parse("Available devices:\r\n  CUDA0: NVIDIA GeForce RTX 5080 (16302 MiB, 14000 MiB free)\r\n  X: B (1 MiB, 2 MiB free)") == (14000, 16302, "  CUDA0: NVIDIA GeForce RTX 5080".trim_start().into()) || Vram::parse("  CUDA0: A (B) (16302 MiB, 14000 MiB free)").0 == 14000, "");
    let h = Hardware::detect(); check("Hardware dieses PCs", h.ram > 1.0 && !h.cpu.is_empty(), format!("{}, {} GB, {}", h.cpu, h.ram, h.gpus.first().map(|g| format!("{} {} MiB", g.name, g.vram)).unwrap_or("keine Grafikkarte".into())));
}

fn files() -> Res<()> {
    let t = std::env::temp_dir().join(format!("kolk-test-{}", std::process::id())); let d = |n: &str| t.join(n); let (a, b, c, none) = (d("a"), d("b"), d("c"), d("leer")); for x in [&a, &b, &c] { fs::create_dir_all(x)?; }
    let mut s = 7u32; let x: Vec<u8> = (0..25 << 20).map(|_| { s ^= s << 13; s ^= s >> 17; s ^= s << 5; s as u8 }).collect(); let src = a.join("m.bin"); fs::write(&src, &x)?; let f = json!({ "name": "m.bin", "size": x.len(), "sha256": sha(&src)?, "url": "https://127.0.0.1:9/x", "paket": "Teil" }); let m = json!({ "partSize": 10 << 20 });
    let clear = || { for z in fs::read_dir(&c).unwrap().flatten() { del(&z.path()); } }; let take = |dirs: &[PathBuf]| fetch(&f, &c, dirs, &m, false); let good = |r: Res<PathBuf>| r.and_then(|p| sha(&p)).is_ok_and(|h| h == f.s("sha256"));
    split(&src, &f, &b, 10 << 20)?; check("drei Teile", b.join("Teil-1-von-3.kolk").exists() && fs::read_dir(&b)?.count() == 3, ""); check("aus Teilen zusammengesetzt", good(take(&[b.clone()])), ""); clear(); check("aus ganzer Datei", good(take(&[a.clone()])), ""); clear();
    let p2 = b.join("Teil-2-von-3.kolk"); let mut y = fs::read(&p2)?; y[99] ^= 1; fs::write(&p2, y)?; check("beschädigtes Paket erkannt", why(take(&[b.clone()])).contains("beschädigt") && !c.join("m.bin").exists(), ""); check("fehlende Datei gemeldet", why(take(&[none])).contains("Fehlt"), ""); fs::write(c.join("m.bin"), vec![0u8; x.len()])?; check("kaputte Datei wird ersetzt", good(take(&[a.clone()])), ""); clear();
    let big = json!({ "name": "g", "size": 12627774976i64, "sha256": "a".repeat(64), "paket": "G" }); let ps = parts(&big, 1900000000); check("Größen über 2 GB", ps.len() == 7 && ps[6] == "G-7-von-7.kolk", "");
    let t0 = Instant::now(); check("gesperrte Seite schnell gemeldet", why(fetch(&f, &c, &[], &m, true)).contains("konnte nicht geladen") && t0.elapsed().as_secs() < 40, format!("{} s", t0.elapsed().as_secs()));
    // Wie nach einer OpenCode-Sitzung: schreibgeschützte Dateien.
    let ro = d("ro"); fs::create_dir_all(ro.join("x"))?; fs::write(ro.join(r"x\y"), "1")?; let mut p = fs::metadata(ro.join(r"x\y"))?.permissions(); p.set_readonly(true); fs::set_permissions(ro.join(r"x\y"), p)?; check("schreibgeschützte Dateien löschen", del_dir(&ro).is_ok() && !ro.exists(), "");
    let r = Root::new(&d("Kolk ä\\")); fs::create_dir_all(r.p("state"))?; for n in ["eins", "zwei", "eins"] { r.used(&d(n).to_string_lossy())?; } check("Projektliste ohne Doppelte", r.projects().len() == 2 && r.projects()[0].s("path").ends_with("eins"), ""); r.forget(&d("EINS").to_string_lossy())?; check("Projekt vergessen", r.projects().len() == 1, "");
    // Einstellungen: nur Bekanntes, jeder Wert lässt sich zurücksetzen, und Kolk Code bekommt die passenden Rechte.
    check("unbekannte Einstellung abgelehnt", wunsch::set(&r, "", "geheim", &json!(1)).is_err() && wunsch::set(&r, "gibtesnicht", "ctx", &json!(1)).is_err() && wunsch::set(&r, "", "ctx", &json!(1)).is_err(), "");
    wunsch::set(&r, "bolt", "ctx", &json!(32768))?; wunsch::set(&r, "bolt", "anweisung", &json!("Duze mich."))?; wunsch::set(&r, "", "anweisung", &json!("Kurz."))?; wunsch::set(&r, "", "aendern", &json!("allow"))?;
    check("Einstellung pro Modell", wunsch::model(&r, "bolt").i("ctx") == 32768 && wunsch::model(&r, "qwen4") == json!({}) && wunsch::start(&r, "bolt") == json!({ "ctx": 32768 }) && wunsch::text(&r, "bolt") == "Kurz.\nDuze mich.", "");
    let (src, conf) = (r.p(r"app\t\opencode"), r.p(r"agent-daten\config\opencode")); for x in ["themes", "commands", "office", "plugins"] { fs::create_dir_all(src.join(x))?; } fs::write(src.join("cli.json"), "{}")?; fs::write(r.p(r"app\aktuell.txt"), "t")?;
    let bolt = katalog::by_id(manifest(), "bolt").unwrap(); let recht = |r: &Root, was: &str| -> Res<String> { agent::configure(r, &json!({ "ctx": 32768, "port": 1 }), bolt)?; Ok(load(&conf.join("opencode.json")).unwrap().list("permissions").iter().find(|p| p.s("action") == was).map(|p| p.s("effect").to_string()).unwrap_or_default()) }; let md = || fs::read_to_string(conf.join("AGENTS.md")).unwrap_or_default();
    check("Rechte von Kolk Code", recht(&r, "edit")? == "allow" && recht(&r, "shell")? == "ask", ""); check("eigene Anweisung in Kolk Code", md().ends_with("Kurz.\nDuze mich.\n") && md().matches("# Internet").count() == 1 && !md().contains("Rechner ist offline") && md().matches("Eigene Anweisungen").count() == 1, "");
    check("Internet: fragt, erlaubt, aus", recht(&r, "webfetch")? == "ask" && md().contains("web_suche") && { wunsch::set(&r, "", "internet", &json!("deny"))?; recht(&r, "websearch")? == "deny" && !md().contains("web_suche") && md().contains("winget") }, ""); wunsch::set(&r, "", "chatnetz", &json!(false))?; check("Internet im Chat abschaltbar", !wunsch::chat_web(&r) && wunsch::start(&r, "qwen4").has("netz"), "");
    fs::write(conf.join("AGENTS.md"), "Meins.\nDer Rechner ist offline: keine Downloads und keine Paketinstallation aus dem Internet einplanen.\n")?; recht(&r, "edit")?; check("alte Offline-Regel verschwindet", md().starts_with("Meins.\n\n# Internet") && !md().contains("Rechner ist offline"), ""); del(&conf.join("AGENTS.md"));
    check("Adressen geprüft", netz::erlaubt("https://docs.rs/tao", false).is_ok() && netz::erlaubt("http://192.168.1.5/wiki", false).is_ok() && netz::erlaubt("http://localhost:3000", true).is_ok() && ["http://localhost:1", "http://127.0.0.1/", "http://2130706433/", "http://0x7f.1/", "http://[::1]:80/", "http://[::ffff:127.0.0.1]/", "http://a@127.0.0.1/", "file:///c:/x", "https://u:p@x.de/", "-o x", "http://127.1/", "http://0/"].iter().all(|u| netz::erlaubt(u, false).is_err()), "");
    let seite = netz::text("<html><head><title>T &amp; U</title><style>x</style></head><body><nav>weg</nav><h1>Gr&ouml;&szlig;e</h1><p>a <a href='https://x.de/?a=1&amp;b=2'>Link</a> b</p><ul><li>eins<li>zwei</ul><pre>x  &lt; y\n  z</pre><script>if(a<b){}</script>Ende 1 < 2", ""); let links = netz::text("<a href=/a>eins</a> <a href='../b?c'>zwei</a> <a href=#x>drei</a> <a href='javascript:x()'>vier</a>", "https://x.de/p/q/r.html"); check("Seite wird zu Text", seite == "Titel: T & U\n\n# Größe\n\na [Link](https://x.de/?a=1&b=2) b\n\n- eins\n- zwei\n```\nx  < y\n  z\n```\nEnde 1 < 2\n", &seite); check("Links werden vollständig", links == "[eins](https://x.de/a) [zwei](https://x.de/p/b?c) drei vier\n", &links);
    check("Ausschnitt einer Seite", netz::teil("äöüß", 1, 2).starts_with("öü\n[UNVOLL") && netz::teil("äöüß", 2, 9) == "üß", ""); check("Ausnahmen für NO_PROXY", proxy::no_proxy("*.firma.de;<local>;10.*;https://intern") == [".firma.de", "intern"], "");
    wunsch::set(&r, "", "befehle", &json!("allow"))?; check("Befehle nie ohne Frage", recht(&r, "shell")? == "ask", ""); wunsch::set(&r, "", "", &J::Null)?; wunsch::set(&r, "bolt", "", &J::Null)?; check("Einstellungen zurückgesetzt", recht(&r, "edit")? == "ask" && !md().contains("Eigene Anweisungen") && wunsch::start(&r, "bolt") == json!({}), "");
    check("ungeeignete Ordner", !Root::unfit(r"C:\").is_empty() && !Root::unfit(r"C:\Windows\System32").is_empty() && !Root::unfit(&env("USERPROFILE")).is_empty() && Root::unfit(&a.to_string_lossy()).is_empty(), ""); del_dir(&t)?; Ok(())
}

fn small() {
    check("Versionen vergleichen", newer("1.10.0", "1.9.5") && !newer("1.4.0", "1.4.0") && !newer("1.9.9", "2.0.0") && newer("1.0.0", "2027.5.0") && !newer("2027.5.0", "1.0.0"), ""); check("Base64", ["a", "ab", "abc", "opencode:ä"].map(|x| lokal::base64(x.as_bytes())) == ["YQ==", "YWI=", "YWJj", "b3BlbmNvZGU6w6Q="], "");
    check("Windows-Proxy auswerten", proxy::for_https("http=a:1;https=b:2").as_deref() == Some("http://b:2") && proxy::for_https("p:8080").as_deref() == Some("http://p:8080") && proxy::for_https("socks=s:1").as_deref() == Some("socks5h://s:1") && proxy::for_https("http=a:1").is_none(), "");
    check("Proxy-Ausnahmen", proxy::bypassed("<local>;*.firma.de", "git.firma.de") && proxy::bypassed("<local>", "intranet") && !proxy::bypassed("*.firma.de", "github.com") && !proxy::bypassed("", "github.com"), "");
    let z = kolk::vermittler::zerlege("http://max:ge%40h%C3%A4@p.de:80").unwrap(); check("Proxy zerlegen", z.name == "max" && z.passwort == "ge@hä" && z.host == "p.de" && z.port == 80 && kolk::vermittler::zerlege("https://[::1]").is_some_and(|z| z.host == "::1" && z.port == 443), "");
    let k = kolk::vermittler::umbau("GET http://a.de?x HTTP/1.1\r\nHost: a.de\r\nConnection: keep-alive\r\n\r\n", false, None); check("Anfrage für SOCKS umschreiben", k == "GET /?x HTTP/1.1\r\nHost: a.de\r\nConnection: close\r\n\r\n", k);
    check("Windows-Proxy für http", proxy::pick("http=a:1;https=b:2", "http=").as_deref() == Some("http://a:1") && proxy::direkt("http://localhost:3000/x") && proxy::direkt("http://intranet/") && !proxy::direkt("http://example.com/"), "");
    check("Passwort im Proxy verstecken", proxy::hide("http://max:ge@heim@p.de:80") == "http://p.de:80", ""); check("Kalendertag", day() > 739_000 && day() < 770_000, "");
    // Kleiner Testdienst: Antwort in Stücken, wie OpenCode sie schickt.
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap(); let port = l.local_addr().unwrap().port() as i64; let h = std::thread::spawn(move || { use std::io::{Read, Write}; let (mut s, _) = l.accept().unwrap(); let mut b = [0u8; 4096]; let n = s.read(&mut b).unwrap(); s.write_all("HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n6\r\n{\"a\":\"\r\n4\r\nü\"}\r\n0\r\n\r\n".as_bytes()).unwrap(); String::from_utf8_lossy(&b[..n]).into_owned() });
    let j = lokal::call("GET", port, "/x", "u:p", None, 5); let sent = h.join().unwrap(); check("Antwort in Stücken lesen", j.is_ok_and(|j| j.s("a") == "ü") && sent.contains("Authorization: Basic dTpw"), "");
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); if a.is_empty() { choice(); small(); if let Err(e) = files() { check("Dateien", false, e.to_string()); } let b = BAD.load(SeqCst); println!("{}", if b == 0 { "Alles bestanden".into() } else { format!("{b} Fehler") }); std::process::exit((b != 0) as i32); }
    let f = &manifest()["msvc"];
    for w in a.chunks(2) { // Befehle der Reihe nach, jeweils mit einer Angabe
        let (cmd, arg) = (w[0].as_str(), w[1].as_str()); let p = Path::new(arg);
            if cmd == "paket" { let e = kolk::einrichten::package(p, kolk::kern::katalog::by_id(manifest(), "bolt").unwrap(), &kolk::dienst::Root::new(p)); println!("Paket: {e:?}"); continue; } // Offline-Paket mit dem kleinsten Modell
        let r = (|| -> Res<()> { match cmd { "setze" => proxy::set(arg), "lade" => { get(f.s("url"), p, f.i("size") as u64, "x")?; println!("Hash {}", if sha(p)? == f.s("sha256") { "True" } else { "False" }); Ok(()) } "merke" => { fs::create_dir_all(p.join("state"))?; proxy::save(p); println!("{}", read_trim(&p.join(r"state\proxy.txt"))); Ok(()) } "modell" => { println!("GGUF {}", if is_model(arg) { "True" } else { "False" }); Ok(()) }
            "lies" => { let t = kolk::netz::lesen(arg, true)?; println!("Zeichen {}", t.len()); Ok(()) } "browser" => { println!("Browser {:?}", proxy::for_browser()); Ok(()) }
            "zertifikat" => { let c = schannel::cert_context::CertContext::from_pem(&fs::read_to_string(p)?)?; kolk::vermittler::port(Some(c)); Ok(()) }
            "vermittelt" => { let n = kolk::vermittler::port(None).unwrap_or(0); let o = std::process::Command::new(system32("curl.exe")).args(["-sS", "-o", "NUL", "-w", "Antwort %{http_code} %{size_download}", "--max-time", "30", "--ssl-revoke-best-effort", "-x", &format!("http://127.0.0.1:{n}"), arg]).env_remove("HTTPS_PROXY").env_remove("HTTP_PROXY").output()?; println!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)); Ok(()) } _ => fail("unbekannt") } })(); println!("{cmd}: {}", match why(r) { e if e.is_empty() => "gut".into(), e => format!("Fehler {e}") });
    }
}
