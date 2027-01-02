//! Downloads über curl.exe (gehört zu Windows), Proxy, Prüfsummen und Offline-Pakete.
use crate::kern::*;
use sha2::{Digest, Sha256};
use std::{fs::{self, File}, io::{self, Read, Seek, SeekFrom, Write}, path::{Path, PathBuf}, sync::OnceLock, time::{Duration, Instant}};
use windows::{Win32::{Foundation::*, Networking::WinHttp::*, Storage::FileSystem::*}, core::*};

/// Reihenfolge: eigene Angabe oder HTTPS_PROXY/ALL_PROXY, sonst die Windows-Einstellung (auch PAC-Skript und automatische Suche).
/// Die Anmeldung läuft ohne Angabe über das Windows-Konto. Firmen-Zertifikate kennt curl.exe aus dem Windows-Speicher.
pub mod proxy {
    use super::*;
    pub fn own() -> String { env("HTTPS_PROXY") }
    pub fn clear() { unsafe { for k in ["HTTPS_PROXY", "HTTP_PROXY"] { std::env::remove_var(k); } } }
    fn take(p: PWSTR) -> String { if p.is_null() { return String::new(); } unsafe { let s = p.to_string().unwrap_or_default(); let _ = GlobalFree(Some(HGLOBAL(p.0 as _))); s } }
    /// Aus "http=a:1;https=b:2" oder "a:1" die Angabe für HTTPS.
    pub fn for_https(list: &str) -> Option<String> { pick(list, "https=") }
    pub fn pick(list: &str, art: &str) -> Option<String> {
        let parts: Vec<&str> = list.split([';', ' ']).filter(|x| !x.is_empty()).collect(); let pick = parts.iter().find_map(|x| x.strip_prefix(art)).or_else(|| parts.iter().find(|x| !x.contains('=')).copied()).or_else(|| parts.iter().find_map(|x| x.strip_prefix("socks=")).map(|_| ""))?;
        if pick.is_empty() { return parts.iter().find_map(|x| x.strip_prefix("socks=")).map(|x| format!("socks5h://{x}")); } Some(if pick.contains("://") { pick.into() } else { format!("http://{pick}") })
    }
    pub fn bypassed(list: &str, host: &str) -> bool { list.split([';', ' ']).any(|p| { let p = p.trim().to_lowercase(); if p == "<local>" { return !host.contains('.'); } let p = p.rsplit("://").next().unwrap_or(""); !p.is_empty() && match p.split_once('*') { None => p == host, Some((a, b)) => host.len() >= a.len() + b.len() && host.starts_with(a) && host.ends_with(b) } }) }
    pub fn windows(url: &str) -> Option<String> {
        let t = env("TEST_WINDOWS_PROXY"); if !t.is_empty() { return Some(t); } let art = if url.starts_with("http://") { "http=" } else { "https=" }; let host = url.split("://").nth(1)?.split(['/', ':']).next()?.to_lowercase();
        unsafe {
            let mut c = WINHTTP_CURRENT_USER_IE_PROXY_CONFIG::default(); if WinHttpGetIEProxyConfigForCurrentUser(&mut c).is_err() { c.fAutoDetect = true.into(); } let (pac, list, skip) = (take(c.lpszAutoConfigUrl), take(c.lpszProxy), take(c.lpszProxyBypass));
            if c.fAutoDetect.as_bool() || !pac.is_empty() {
                let h = WinHttpOpen(w!("Kolk"), WINHTTP_ACCESS_TYPE_NO_PROXY, None, None, 0); if !h.is_null() {
                    let _ = WinHttpSetTimeouts(h, 5000, 5000, 5000, 8000); let wp = HSTRING::from(&pac); let mut found = None;
                    for auto in [false, true] { if (auto && !c.fAutoDetect.as_bool()) || (!auto && pac.is_empty()) { continue; } let mut o = WINHTTP_AUTOPROXY_OPTIONS { fAutoLogonIfChallenged: true.into(), ..Default::default() }; if auto { o.dwFlags = WINHTTP_AUTOPROXY_AUTO_DETECT; o.dwAutoDetectFlags = WINHTTP_AUTO_DETECT_TYPE_DHCP | WINHTTP_AUTO_DETECT_TYPE_DNS_A; } else { o.dwFlags = WINHTTP_AUTOPROXY_CONFIG_URL; o.lpszAutoConfigUrl = PCWSTR(wp.as_ptr()); }
                        let mut i = WINHTTP_PROXY_INFO::default(); if WinHttpGetProxyForUrl(h, &HSTRING::from(url), &mut o, &mut i).is_ok() { let (p, by) = (take(i.lpszProxy), take(i.lpszProxyBypass)); found = Some(if i.dwAccessType == WINHTTP_ACCESS_TYPE_NAMED_PROXY && !bypassed(&by, &host) { pick(&p, art) } else { None }); break; } }
                    let _ = WinHttpCloseHandle(h); if let Some(f) = found { return f; }
                }
            }
            if list.is_empty() || bypassed(&skip, &host) { None } else { pick(&list, art) }
        }
    }
    pub fn args(url: &str) -> Vec<String> {
        let own = Some(own()).filter(|x| !x.is_empty()).unwrap_or_else(|| env("ALL_PROXY")); let v = |x: &[&str]| x.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        if !own.is_empty() && direkt(url) { return v(&["--noproxy", "*"]); }
        // Die Adresse liest curl selbst aus der Umgebung. So steht ein Passwort nicht in der Prozessliste.
        if !own.is_empty() { return if own.starts_with("socks") { vec![] } else if own.contains('@') { v(&["--proxy-anyauth"]) } else { v(&["--proxy-anyauth", "--proxy-user", ":"]) }; }
        match windows(url) { None => vec![], Some(p) => v(&["--proxy", &p, "--proxy-anyauth", "--proxy-user", ":"]) }
    }
    /// Dieser PC, Namen ohne Punkt und die Ausnahmen aus Windows laufen auch bei einem eigenen Proxy direkt.
    pub fn direkt(url: &str) -> bool { let h = url.split("://").nth(1).unwrap_or("").split(['/', '?', '#']).next().unwrap_or("").to_lowercase(); if h.starts_with("[::1]") { return true; } if h.starts_with('[') { return false; } let h = h.split(':').next().unwrap_or(""); !h.contains('.') || h.ends_with(".localhost") || h.starts_with("127.") || for_tools().1.iter().any(|n| h == n.as_str() || (n.starts_with('.') && h.ends_with(n.as_str()))) }
    /// Proxy-Angaben für Programme, die Kolk Code startet: npm, pip, git und andere lesen sie aus der Umgebung. Der zweite Wert sind Adressen ohne Proxy.
    pub fn for_tools() -> (String, Vec<String>) {
        let own = Some(own()).filter(|x| !x.is_empty()).unwrap_or_else(|| env("ALL_PROXY")); let p = if own.is_empty() { windows("https://registry.npmjs.org/").unwrap_or_default() } else { own }; if p.is_empty() { return (p, vec![]); }
        let mut c = WINHTTP_CURRENT_USER_IE_PROXY_CONFIG::default(); let mut no = vec![]; if unsafe { WinHttpGetIEProxyConfigForCurrentUser(&mut c) }.is_ok() { take(c.lpszAutoConfigUrl); take(c.lpszProxy); no = no_proxy(&take(c.lpszProxyBypass)); } let d = env("USERDNSDOMAIN").to_lowercase(); if !d.is_empty() { no.push(format!(".{d}")); } (p, no)
    }
    /// Aus der Windows-Ausnahmeliste wird die Schreibweise von NO_PROXY: "*.firma.de" heißt dort ".firma.de".
    pub fn no_proxy(list: &str) -> Vec<String> { list.split([';', ' ']).map(|p| p.trim().rsplit("://").next().unwrap_or("").trim_start_matches('*').to_lowercase()).filter(|p| !p.is_empty() && !p.contains(['*', '<', ','])).collect() }
    /// Der eigene Proxy in der Schreibweise von Chromium, ohne Name und Passwort. Mit Anmeldung ist es der Vermittler von Kolk. Leer heißt: wie in Windows eingestellt. Dazu die Ausnahmen.
    pub fn for_browser() -> (String, String) {
        let mut p = own(); if p.contains('@') && !p.starts_with("socks4") && let Some(n) = crate::vermittler::port(None) { p = format!("http://127.0.0.1:{n}"); } let p = match p.split_once("://") { Some((a, r)) => format!("{}://{}", if a.starts_with("socks4") { "socks4" } else if a.starts_with("socks") { "socks5" } else { a }, r.rsplit('@').next().unwrap_or(r)), None => p.rsplit('@').next().unwrap_or("").to_string() };
        let p = p.trim_end_matches('/').to_string(); if p.is_empty() || p.contains([' ', '"']) { return Default::default(); } let mut aus = vec!["<local>".to_string()]; aus.extend(for_tools().1.into_iter().filter(|x| !x.contains([' ', '"', ';']))); (p, aus.join(";"))
    }
    pub fn hide(s: &str) -> String { match s.split_once("://") { Some((a, b)) => { let end = b.find('/').unwrap_or(b.len()); match b[..end].rfind('@') { Some(i) => format!("{a}://{}", &b[i + 1..]), None => s.into() } } None => s.into() } }
    pub fn set(text: &str) -> Res<()> {
        let t = text.trim(); let beide = |t: &str| unsafe { std::env::set_var("HTTPS_PROXY", t); std::env::set_var("HTTP_PROXY", t); }; if t.is_empty() { if !own().is_empty() && env("HTTP_PROXY").is_empty() { beide(&own()); } return Ok(()); } let t = if t.contains("://") { t.to_string() } else { format!("http://{t}") }; let (scheme, rest) = t.split_once("://").unwrap(); let host = rest.trim_end_matches('/').rsplit('@').next().unwrap_or(""); let port = if host.ends_with(']') { None } else { host.rsplit_once(':').map(|x| x.1) };
        if t.contains(char::is_whitespace) || t.contains('"') || host.is_empty() || host.starts_with(':') || host.contains('/') || port.is_some_and(|p| p.parse::<u16>().is_err()) || !["http", "https", "socks4", "socks4a", "socks5", "socks5h"].contains(&scheme.to_lowercase().as_str()) { return fail("Der Proxy muss so aussehen: proxy.firma.de:8080"); }
        // Ohne Port nähme curl bei http 1080, Browser aber 80.
        let (kl, t) = (scheme.to_lowercase(), t.trim_end_matches('/')); let t = format!("{kl}{}{}", &t[scheme.len()..], if port.is_some() { "" } else if kl == "http" { ":80" } else if kl == "https" { ":443" } else { ":1080" }); beide(&t); Ok(())
    }
    /// Ändert den Proxy im laufenden Programm. Leer heißt wieder: wie in Windows. Bei einem Fehler bleibt der alte.
    pub fn change(root: &Path, text: &str) -> Res<()> { let alt = own(); clear(); if let Err(e) = set(text) { let _ = set(&alt); return Err(e); } if own().is_empty() { del(&root.join(r"state\proxy.txt")); } else { save(root); } Ok(()) }
    // Gemerkt wird nur die Adresse, nie ein Passwort.
    pub fn save(root: &Path) { if !own().is_empty() { let _ = write(&root.join(r"state\proxy.txt"), &hide(&own())); } }
    pub fn restore(root: &Path) { if own().is_empty() { let _ = set(&read_trim(&root.join(r"state\proxy.txt"))); } }
}

pub fn hint(code: i32, detail: &str) -> String {
    if detail.split(|c: char| !c.is_ascii_digit()).any(|x| x == "407") { return "Der Firmen-Proxy verlangt eine Anmeldung und lehnt das Windows-Konto ab. Trage ihn im Feld „Proxy“ so ein: http://name:passwort@proxy.firma.de:8080".into(); }
    if [35, 60].contains(&code) && proxy::own().starts_with("https://") { return "Der Proxy lehnt die gesicherte Verbindung ab. Viele Firmen-Proxys werden mit http:// eingetragen, auch für https-Seiten. Ist https:// richtig, muss sein Zertifikat in Windows installiert sein.".into(); }
    match code { 5 => "Der eingetragene Proxy wurde nicht gefunden.", 6 => "Die Adresse wurde nicht gefunden. Kein Internet, gesperrt, oder es fehlt ein Proxy.", 7 => "Keine Verbindung zum Server oder Proxy.", 28 => "Zeitüberschreitung. Gesperrt, oder es fehlt ein Proxy.", 35 | 60 => "Die gesicherte Verbindung wurde abgelehnt. Prüft die Firma HTTPS, muss ihr Zertifikat in Windows installiert sein.", _ => detail.trim() }.into()
}
fn len(p: &Path) -> u64 { fs::metadata(p).map(|m| m.len()).unwrap_or(0) }
pub fn temp(ext: &str) -> PathBuf { use std::sync::atomic::*; static N: AtomicU32 = AtomicU32::new(0); std::env::temp_dir().join(format!("kolk-{}-{}.{ext}", std::process::id(), N.fetch_add(1, Ordering::SeqCst))) }
pub fn get(url: &str, dest: &Path, size: u64, label: &str) -> Res<()> {
    let (curl, err) = (system32("curl.exe"), temp("txt")); if !curl.exists() { return fail("curl.exe fehlt (Windows 10 Version 1803 oder neuer nötig)."); }
    struct Weg(PathBuf); impl Drop for Weg { fn drop(&mut self) { del(&self.0) } } let _weg = Weg(err.clone()); let (mut why, mut code) = (String::new(), 0);
    for t in 1..=8u64 {
        if size > 0 && len(dest) > size { del(dest); } if size > 0 && len(dest) == size { return Ok(()); }
        // Manche Verbindungen bleiben zäh hängen. Die ersten Versuche brechen dann ab und machen mit einer frischen Verbindung weiter.
        let (e, d) = (err.to_string_lossy().to_string(), dest.to_string_lossy().to_string()); let mut a: Vec<String> = ["-sSL", "--fail", "--ssl-revoke-best-effort", "--stderr", &e, "--connect-timeout", "20", "--speed-limit", if t <= 3 { "1500000" } else { "1000" }, "--speed-time", "60", "-C", "-", "-o", &d].map(String::from).to_vec();
        a.extend(proxy::args(url)); a.push(url.into()); let (t0, b0) = (Instant::now(), len(dest)); let mut p = start(&curl, &a, None, true, None)?;
        code = loop {
            if let Some(s) = p.try_wait()? { break s.code().unwrap_or(-1); } let b = len(dest); let speed = b.saturating_sub(b0) as f64 / 1048576.0 / t0.elapsed().as_secs_f64().max(0.5);
            if let Err(x) = progress(&format!("{label} wird geladen"), if size > 0 { 100.0 * b as f64 / size as f64 } else { 0.0 }, (size > 0).then(|| Load { name: label.into(), done: b, size, speed })) { let _ = p.kill(); let _ = p.wait(); return Err(x); } std::thread::sleep(Duration::from_millis(250));
        };
        if code == 0 { return Ok(()); } why = hint(code, &String::from_utf8_lossy(&fs::read(&err).unwrap_or_default())); if why.contains("verlangt eine Anmeldung") { return fail(why); } if code == 22 { return Err(Err::NotFound(url.into())); }
        // Kam noch gar nichts an, ist die Seite meist gesperrt. Dann schnell zur nächsten Quelle.
        if len(dest) == 0 && t >= 2 { break; } std::thread::sleep(Duration::from_secs((3 * t).min(30)));
    }
    fail(format!("Download fehlgeschlagen (curl-Fehler {code}). {why}\n{url}"))
}
/// Holt nur die ersten vier Bytes. Eine Sperrseite der Firma fällt so auch dann auf, wenn sie als normale Seite ankommt.
pub fn is_model(url: &str) -> bool {
    let t = temp("bin"); let f = t.to_string_lossy().to_string(); let mut a: Vec<String> = ["-sL", "--fail", "--ssl-revoke-best-effort", "--connect-timeout", "8", "--max-time", "20", "--max-filesize", "100000", "-r", "0-3", "-o", &f].map(String::from).to_vec(); a.extend(proxy::args(url)); a.push(url.into());
    let ok = start(&system32("curl.exe"), &a, None, true, None).ok().and_then(|mut p| p.wait().ok()).is_some_and(|s| s.success()) && fs::read(&t).is_ok_and(|b| b.starts_with(b"GGUF")); del(&t); ok
}

/// Ausschnitt einer Datei: so lässt sich das ZIP hinten in der Setup-Datei direkt lesen.
struct Slice { f: File, start: u64, len: u64, pos: u64 }
impl Read for Slice { fn read(&mut self, b: &mut [u8]) -> io::Result<usize> { let n = (b.len() as u64).min(self.len.saturating_sub(self.pos)) as usize; if n == 0 { return Ok(0); } self.f.seek(SeekFrom::Start(self.start + self.pos))?; let n = self.f.read(&mut b[..n])?; self.pos += n as u64; Ok(n) } }
impl Seek for Slice { fn seek(&mut self, s: SeekFrom) -> io::Result<u64> { let p = match s { SeekFrom::Start(x) => x as i64, SeekFrom::Current(x) => self.pos as i64 + x, SeekFrom::End(x) => self.len as i64 + x }; if p < 0 { return Err(io::ErrorKind::InvalidInput.into()); } self.pos = p as u64; Ok(self.pos) } }
/// Kolk-Setup-Offline.exe trägt hinten ein ZIP mit allen Programmen: Daten, 8 Byte Länge, Kennung "KOLKZIP1".
pub mod attached {
    use super::*;
    pub fn exe() -> &'static Path { static E: OnceLock<PathBuf> = OnceLock::new(); E.get_or_init(|| std::env::current_exe().unwrap()) }
    fn look() -> (u64, u64) { static L: OnceLock<(u64, u64)> = OnceLock::new(); *L.get_or_init(|| (|| -> io::Result<(u64, u64)> { let mut f = File::open(exe())?; let n = f.metadata()?.len(); let mut b = [0u8; 16]; f.seek(SeekFrom::End(-16))?; f.read_exact(&mut b)?; if &b[8..] != b"KOLKZIP1" { return Ok((n, 0)); } let l = u64::from_le_bytes(b[..8].try_into().unwrap()); Ok((n - 16 - l, l)) })().unwrap_or((0, 0))) }
    type Zip = zip::ZipArchive<io::BufReader<Slice>>;
    fn open() -> Option<Zip> { let (start, len) = look(); if len == 0 { return None; } zip::ZipArchive::new(io::BufReader::with_capacity(1 << 20, Slice { f: File::open(exe()).ok()?, start, len, pos: 0 })).ok() }
    pub fn has(name: &str) -> bool { open().is_some_and(|z| z.file_names().any(|n| n.is_ok_and(|n| n == name))) }
    pub fn read(name: &str, f: impl FnOnce(&mut dyn Read) -> Res<bool>) -> Res<bool> { let mut z = open().ok_or(Err::Msg("Kein Anhang".into()))?; let mut e = z.by_name(name)?; f(&mut e) }
    /// Nur das Programm selbst, ohne den Anhang.
    pub fn copy_bare(dest: &Path) -> Res<()> { io::copy(&mut File::open(exe())?.take(look().0), &mut File::create(dest)?)?; Ok(()) }
}

pub fn parts(f: &J, size: u64) -> Vec<String> { let n = (f.n("size") / size as f64).ceil() as u64; (1..=n).map(|i| if f.has("paket") { format!("{}-{i}-von-{n}.kolk", f.s("paket")) } else { format!("{}.{i:03}", &f.s("sha256")[..16]) }).collect() }
/// Neben der Setup-Datei können Modelle liegen, einzeln oder im Ordner "payload".
pub fn near() -> Vec<PathBuf> { let d = attached::exe().parent().unwrap(); vec![d.into(), d.join(r"payload\models"), d.join(r"payload\runtime")] }
pub fn in_dir(f: &J, dirs: &[PathBuf], part: u64) -> bool { dirs.iter().cloned().chain(near()).any(|d| d.join(f.s("name")).exists() || parts(f, part).iter().all(|x| d.join(x).exists())) }
pub fn ready(p: &J, dirs: &[PathBuf], man: &J) -> bool { katalog::files(p).iter().all(|f| in_dir(f, dirs, man.i("partSize") as u64)) }
/// Erst nehmen, was schon da ist. Sonst Hugging Face, und wenn das gesperrt ist, die passende Fassung von Ollama.
pub fn resolve(p: &J, dirs: &[PathBuf], man: &J, online: bool) -> Res<J> {
    let Some(alt) = katalog::ollama(p) else { return Ok(p.clone()) }; if ready(p, dirs, man) { return Ok(p.clone()); } if ready(&alt, dirs, man) { return Ok(alt); } if !online { return Ok(p.clone()); }
    report("Modellquelle wird geprüft")?; if is_model(p["files"][0].s("url")) { return Ok(p.clone()); } report("Hugging Face ist nicht erreichbar, das Modell kommt von Ollama")?; Ok(alt)
}
type Quelle<'a> = Box<dyn FnMut() -> io::Result<Box<dyn Read + 'a>> + 'a>;
fn open<'a>(p: PathBuf) -> Quelle<'a> { Box::new(move || Ok(Box::new(File::open(&p)?))) }
/// Kopiert Quellen hintereinander und prüft dabei die SHA-256-Summe. Ohne Ziel wird nur geprüft.
fn verified(sources: Vec<Quelle>, dest: Option<&Path>, f: &J) -> Res<bool> {
    let (size, name, what) = (f.n("size"), f.s("name"), if dest.is_none() { "prüfen" } else { "kopieren und prüfen" }); let mut out = dest.map(File::create).transpose()?; let (mut h, mut buf, mut done, mut n) = (Sha256::new(), vec![0u8; 4 << 20], 0u64, 0);
    for mut s in sources { let mut i = s()?; loop { let r = i.read(&mut buf)?; if r == 0 { break; } h.update(&buf[..r]); if let Some(o) = &mut out { o.write_all(&buf[..r])?; } done += r as u64; n += 1; if n % 16 == 1 { progress(&format!("{name}: {what}"), 100.0 * done as f64 / size, None)?; } } }
    Ok(hex(&h.finalize()) == f.s("sha256"))
}
pub fn hex(b: &[u8]) -> String { b.iter().map(|x| format!("{x:02x}")).collect() }
pub fn sha(p: &Path) -> Res<String> { let mut h = Sha256::new(); let mut f = File::open(p)?; let mut b = vec![0u8; 1 << 20]; loop { let n = f.read(&mut b)?; if n == 0 { return Ok(hex(&h.finalize())); } h.update(&b[..n]); } }
pub fn split(src: &Path, f: &J, dir: &Path, part: u64) -> Res<()> {
    fs::create_dir_all(dir)?; let mut i = File::open(src)?; let (mut b, mut done) = (vec![0u8; 4 << 20], 0u64);
    for n in parts(f, part) { let mut o = File::create(dir.join(n))?; let mut left = part; while left > 0 { let k = (b.len() as u64).min(left) as usize; let r = i.read(&mut b[..k])?; if r == 0 { break; } o.write_all(&b[..r])?; left -= r as u64; done += r as u64; progress(&format!("{}: in Teile zerlegen", f.s("name")), 100.0 * done as f64 / f.n("size"), None)?; } } Ok(())
}
pub fn volume(dir: &Path) -> String { let mut b = [0u16; 261]; let w = HSTRING::from(dir.as_os_str()); if unsafe { GetVolumePathNameW(&w, &mut b) }.is_err() { return String::new(); } String::from_utf16_lossy(&b).trim_end_matches('\0').to_string() }
fn need_space(dir: &Path, need: f64) -> Res<()> {
    let v = volume(dir); let mut free = 0u64; if v.starts_with(r"\\") || unsafe { GetDiskFreeSpaceExW(&HSTRING::from(&v), Some(&mut free), None, None) }.is_err() { return Ok(()); } let need = need + 2147483648.0;
    if (free as f64) < need { return fail(format!("Zu wenig Platz auf {v}: {} GB nötig, {} GB frei.", komma(need / 1e9), komma(free as f64 / 1e9))); } Ok(())
}
pub fn komma(x: f64) -> String { format!("{x:.1}").replace('.', ",") }
/// Reihenfolge: schon installiert, in der Setup-Datei, Offline-Paket (ganz oder geteilt), Original-Quelle, Ollama, GitHub.
pub fn fetch(f: &J, dir: &Path, packages: &[PathBuf], man: &J, online: bool) -> Res<PathBuf> {
    fs::create_dir_all(dir)?; let (name, sum, size, ps) = (f.s("name"), f.s("sha256"), f.i("size") as u64, man.i("partSize") as u64); let dest = dir.join(name); let (ok, part) = (dir.join(format!("{name}.ok")), dir.join(format!("{name}.part")));
    let done = || -> Res<PathBuf> { del(&dest); fs::rename(&part, &dest)?; write(&ok, sum)?; Ok(dest.clone()) };
    if dest.exists() { if len(&dest) == size && (read_trim(&ok) == sum || verified(vec![open(dest.clone())], None, f)?) { write(&ok, sum)?; return Ok(dest); } fs::remove_file(&dest)?; }
    if attached::has(name) {
        need_space(dir, size as f64)?; if attached::read(name, |r| { let mut once = Some(r); verified(vec![Box::new(move || Ok(Box::new(once.take().unwrap()) as Box<dyn Read>))], Some(&part), f) })? { return done(); }
        del(&part); return fail("Die Setup-Datei ist beschädigt. Bitte lade sie noch einmal herunter.");
    }
    for d in packages.iter().cloned().chain(near()) {
        let whole = d.join(name); let src = if whole.exists() { vec![whole] } else { parts(f, ps).iter().map(|x| d.join(x)).collect() }; if src.is_empty() || !src.iter().all(|x| x.exists()) { continue; }
        del(&part); let linked = src.len() == 1 && fs::hard_link(&src[0], &part).is_ok(); if !linked { need_space(dir, size as f64)?; }
        if if linked { verified(vec![open(part.clone())], None, f)? } else { verified(src.into_iter().map(open).collect(), Some(&part), f)? } { return done(); }
        del(&part); if !online { return fail(format!("Datei im Offline-Paket ist beschädigt: {name}")); }
    }
    if !online { return fail(format!("Fehlt im Offline-Paket: {name}")); } need_space(dir, size as f64 - len(&part) as f64)?; let mut errors = vec![];
    for source in ["original", "ollama", "GitHub"] {
        let r = (|| -> Res<Option<bool>> {
            match source {
                "original" => get(f.s("url"), &part, size, name)?,
                "ollama" => { if !f.has("ollama") { return Ok(None); } get(&format!("https://registry.ollama.ai/v2/{}/blobs/sha256:{sum}", f.s("ollama")), &part, size, name)? }
                _ => {
                    if !man.has("repo") || !f.has("paket") { return Ok(None); } need_space(dir, size as f64 * 2.0)?; let mut got: Vec<PathBuf> = vec![];
                    for n in parts(f, ps) { let p = dir.join(&n); get(&format!("https://github.com/{}/releases/download/{}/{n}", man.s("repo"), man.s("mirrorTag")), &p, ps.min(size - got.len() as u64 * ps), &format!("{name}, Teil {}", got.len() + 1))?; got.push(p); }
                    let good = verified(got.iter().cloned().map(open).collect(), Some(&part), f)?; if good { got.iter().for_each(|p| del(p)); } return Ok(Some(good));
                }
            }
            Ok(Some(verified(vec![open(part.clone())], None, f)?))
        })();
        match r { Ok(None) => {} Ok(Some(true)) => return done(), Ok(Some(false)) => { del(&part); errors.push(format!("{source}: Prüfsumme falsch")); } Err(Err::Canceled) => return Err(Err::Canceled), Err(e) => errors.push(format!("{source}: {e}")) }
    }
    fail(format!("{name} konnte nicht geladen werden.\n{}", errors.join("\n")))
}
/// Entpackt ein ZIP. only leer = alles, sonst nur diese Dateinamen, ohne Unterordner.
pub fn unzip(zip: &Path, dir: &Path, only: &[&str], text: &str) -> Res<()> {
    let mut z = zip::ZipArchive::new(io::BufReader::new(File::open(zip)?))?; let all = z.decompressed_size().unwrap_or(0).max(1) as f64; let (mut done, mut buf) = (0u64, vec![0u8; 1 << 20]);
    for i in 0..z.len() {
        let mut e = z.by_index(i)?; if e.is_dir() { continue; } let Some(rel) = e.enclosed_name() else { return fail("Unsicherer Pfad im Archiv.") };
        let t = if only.is_empty() { dir.join(rel) } else { let n = rel.file_name().unwrap().to_string_lossy().to_string(); if !only.contains(&n.as_str()) { continue; } dir.join(n) }; fs::create_dir_all(t.parent().unwrap())?; let mut o = File::create(&t)?;
        loop { let n = e.read(&mut buf)?; if n == 0 { break; } o.write_all(&buf[..n])?; done += n as u64; progress(text, (100.0 * done as f64 / all).min(100.0), None)?; }
    } Ok(())
}
/// Entpackt ein .tar.zst, das in der Datei bei ab beginnt. So steckt auch das Programm in der Setup-Datei von OpenCode Desktop.
pub fn untar(src: &Path, ab: u64, dir: &Path, ohne: &[&str], text: &str) -> Res<()> {
    let all = len(src).saturating_sub(ab).max(1); let pos = std::rc::Rc::new(std::cell::Cell::new(0u64));
    struct Zaehlt<R>(R, std::rc::Rc<std::cell::Cell<u64>>); impl<R: Read> Read for Zaehlt<R> { fn read(&mut self, b: &mut [u8]) -> io::Result<usize> { let n = self.0.read(b)?; self.1.set(self.1.get() + n as u64); Ok(n) } }
    let teil = Slice { f: File::open(src)?, start: ab, len: all, pos: 0 }; let z = ruzstd::decoding::StreamingDecoder::new(io::BufReader::with_capacity(1 << 20, Zaehlt(teil, pos.clone()))).map_err(|e| Err::Msg(format!("Das Archiv ist nicht lesbar: {e}")))?;
    let mut t = tar::Archive::new(z); let mut buf = vec![0u8; 1 << 20];
    for e in t.entries()? {
        let mut e = e?; if !e.header().entry_type().is_file() { continue; } let rel = e.path()?.into_owned(); if !rel.components().all(|c| matches!(c, std::path::Component::Normal(_))) { return fail("Unsicherer Pfad im Archiv."); }
        if ohne.iter().any(|o| rel == Path::new(o)) { continue; } let t = dir.join(rel); fs::create_dir_all(t.parent().unwrap())?; let mut o = File::create(&t)?;
        loop { let n = e.read(&mut buf)?; if n == 0 { break; } o.write_all(&buf[..n])?; progress(text, (100.0 * pos.get() as f64 / all as f64).min(100.0), None)?; }
    } Ok(())
}
